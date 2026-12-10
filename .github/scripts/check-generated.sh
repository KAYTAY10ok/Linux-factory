#!/usr/bin/env bash
# Renders every example recipe for each output target (plus a few variants of
# the low layers) and checks every shell script Linux Factory generates:
# syntax with bash/dash, then ShellCheck when it is installed.
# Usage: .github/scripts/check-generated.sh [lf binary] [output dir]
set -euo pipefail
LF=${1:-target/debug/lf}
OUT=${2:-$(mktemp -d)}
mkdir -p "$OUT"

render() { # name recipe assignments...
  local name=$1 src=$2
  shift 2
  cp "$src" "$OUT/$name.lf.toml"
  if [ $# -gt 0 ]; then "$LF" set "$OUT/$name.lf.toml" "$@" >/dev/null; fi
  "$LF" validate "$OUT/$name.lf.toml" >"$OUT/$name.validate.txt" || {
    cat "$OUT/$name.validate.txt"
    echo "!! $name: invalid recipe" >&2
    return 1
  }
  "$LF" render "$OUT/$name.lf.toml" -o "$OUT/$name" >/dev/null
  echo "rendered $name"
}

for r in examples/*.lf.toml; do
  base=$(basename "$r" .lf.toml)
  for t in vm iso usb; do render "$base-$t" "$r" "output.target=$t"; done
done
# Variants of the low layers, on one recipe of each distribution.
for d in arch debian ubuntu fedora; do
  render "variant-$d-iso" examples/live-iso.lf.toml "base.distro=$d" base.release= output.target=iso
  render "variant-$d-grub" examples/live-iso.lf.toml "base.distro=$d" base.release= disk.bootloader=grub output.target=iso
  render "variant-$d-ext4" examples/live-iso.lf.toml "base.distro=$d" base.release= disk.filesystem=ext4 disk.swap=partition disk.home_partition=true output.target=usb
  render "variant-$d-luks" examples/live-iso.lf.toml "base.distro=$d" base.release= disk.encryption=true output.target=iso
  render "variant-$d-sb" examples/live-iso.lf.toml "base.distro=$d" base.release= disk.secure_boot=true output.target=iso
done
render variant-usb-live examples/live-iso.lf.toml output.target=usb output.usb.mode=live
render variant-install examples/live-iso.lf.toml output.target=install output.install.boot_entry=first disk.encryption=true
render variant-arm64-fedora examples/live-iso.lf.toml base.distro=fedora base.release= base.arch=aarch64 output.target=iso
render variant-arm64-debian examples/live-iso.lf.toml base.distro=debian base.release= base.arch=aarch64 output.target=usb output.usb.mode=persistent
# A partial JSON recipe, imported over a theme, then the round trip TOML → JSON.
"$LF" import examples/quick-start.lf.json --theme glass-mac -o "$OUT/json-src.lf.toml" --force >/dev/null
render json-import "$OUT/json-src.lf.toml"
"$LF" export "$OUT/json-import.lf.toml" --format json -o "$OUT/json-export.json" >/dev/null
"$LF" validate "$OUT/json-export.json" >/dev/null
cmp <("$LF" get "$OUT/json-import.lf.toml") <("$LF" get "$OUT/json-export.json") || {
  echo "!! JSON export differs from the TOML recipe" >&2
  exit 1
}
# Every effect, custom curves and per-event animations, on each distribution.
"$LF" import examples/effects-showcase.lf.json --theme glass-mac -o "$OUT/fx-src.lf.toml" --force >/dev/null
for d in arch debian ubuntu fedora; do
  render "effects-$d" "$OUT/fx-src.lf.toml" "base.distro=$d" base.release=
done
# Live wallpapers: in Quickshell on Arch and Fedora, a swaybg slideshow on Debian and Ubuntu.
for d in arch fedora; do
  render "wall-scene-$d" examples/live-iso.lf.toml "base.distro=$d" base.release= appearance.background.mode=animated appearance.background.scene=particles
  render "wall-reactive-$d" examples/live-iso.lf.toml "base.distro=$d" base.release= appearance.background.mode=reactive
done
for d in arch debian ubuntu fedora; do
  render "wall-slides-$d" examples/live-iso.lf.toml "base.distro=$d" base.release= appearance.background.mode=slideshow \
    'appearance.background.slides=["builtin:nord","builtin:gruvbox"]' appearance.background.shuffle=true
done

mapfile -t scripts < <(find "$OUT" -type f ! -name '*.lf.toml' -print0 |
  xargs -0 -I{} sh -c 'head -n1 "$1" | grep -qE "^#!.*(/|env )(ba|da)?sh( |$)" && printf "%s\n" "$1"' _ {} | sort)
echo "${#scripts[@]} shell scripts generated"
[ ${#scripts[@]} -gt 0 ] || { echo "!! no script found" >&2; exit 1; }

fail=0
for s in "${scripts[@]}"; do
  if head -n1 "$s" | grep -q bash; then shell=bash; else shell=sh; fi
  if [ $shell = sh ] && command -v dash >/dev/null; then checker=dash; else checker=$shell; fi
  if ! "$checker" -n "$s"; then
    echo "!! syntax: $s" >&2
    fail=1
  fi
done
if command -v shellcheck >/dev/null; then
  # One run per distinct script: the variants share most of them.
  declare -A seen=()
  for s in "${scripts[@]}"; do
    sum=$(sha256sum "$s" | cut -d' ' -f1)
    [ -z "${seen[$sum]:-}" ] || continue
    seen[$sum]=1
    if head -n1 "$s" | grep -q bash; then shell=bash; else shell=sh; fi
    shellcheck -S warning -s "$shell" "$s" || fail=1
  done
else
  echo "shellcheck not installed: syntax checks only"
fi
exit $fail
