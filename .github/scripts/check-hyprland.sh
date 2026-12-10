#!/usr/bin/env bash
# Checks the Hyprland configurations Linux Factory generates with the real
# Hyprland of each distribution (`Hyprland --verify-config`): hyprland.lua
# with 0.57 (Arch) and 0.55 (Debian trixie-backports), hyprland.conf with 0.53
# (Ubuntu 26.04). Needs Docker.
# Usage: .github/scripts/check-hyprland.sh <rendered output dir> [arch|debian|ubuntu]...
# LF_HYPR_IMAGE_<distro>=<image> uses a prepared image (Hyprland installed)
# instead of installing Hyprland in a fresh container.
set -euo pipefail
OUT=$(realpath "$1")
shift
distros=("$@")
[ ${#distros[@]} -gt 0 ] || distros=(arch debian ubuntu)

# Every configuration directory, as a path relative to $OUT.
mapfile -t all < <(cd "$OUT" && find . -path '*/etc/skel/.config/hypr' -type d | sort)
[ ${#all[@]} -gt 0 ] || { echo "!! no Hyprland configuration under $OUT" >&2; exit 1; }
# Many renders share one configuration: check each distinct one once.
declare -A seen=()
dirs=()
for d in "${all[@]}"; do
  sum=$(cd "$OUT/$d" && cat hyprland.lua hyprland.conf 2>/dev/null | sha256sum | cut -d' ' -f1)
  [ -z "${seen[$sum]:-}" ] || continue
  seen[$sum]=1
  dirs+=("$d")
done
echo "${#all[@]} Hyprland configurations, ${#dirs[@]} distinct"

# Runs in the container, as an unprivileged user: Hyprland refuses root.
read -r -d '' VERIFY <<'SH' || true
fail=0
for d in "$@"; do
  for f in hyprland.lua hyprland.conf; do
    case "$FILES" in *"$f"*) ;; *) continue ;; esac
    [ -f "/out/$d/$f" ] || continue
    # ~/.config/hypr is the generated one, for `source` and user.lua.
    home=$(mktemp -d); mkdir -p "$home/.config"; ln -s "/out/$d" "$home/.config/hypr"
    res=$(HOME=$home XDG_RUNTIME_DIR=$home Hyprland --verify-config -c "$home/.config/hypr/$f" 2>&1 | sed -n '/Config parsing result/,$p' | sed '1,2d')
    if [ "$res" = "config ok" ]; then
      printf 'ok %s/%s\n' "$d" "$f"
    else
      printf '!! %s/%s\n%s\n' "$d" "$f" "$res"
      fail=1
    fi
  done
done
exit $fail
SH

status=0
for distro in "${distros[@]}"; do
  case $distro in
    arch) image=archlinux:latest files=hyprland.lua
      install='pacman -Syu --noconfirm --needed hyprland >/dev/null' ;;
    debian) image=debian:trixie files=hyprland.lua
      install='echo "deb http://deb.debian.org/debian trixie-backports main" >/etc/apt/sources.list.d/bpo.list
        apt-get update -qq && DEBIAN_FRONTEND=noninteractive apt-get install -y -qq -t trixie-backports hyprland >/dev/null' ;;
    ubuntu) image=ubuntu:resolute files=hyprland.conf
      install='apt-get update -qq && DEBIAN_FRONTEND=noninteractive apt-get install -y -qq hyprland >/dev/null' ;;
    *) echo "unknown distribution: $distro" >&2; exit 2 ;;
  esac
  var=LF_HYPR_IMAGE_$distro
  if [ -n "${!var:-}" ]; then image=${!var}; install=true; fi
  echo "== $distro ($image): $files"
  # Hyprland has the cap_sys_nice file capability on Debian and Ubuntu.
  if ! docker run --rm --cap-add SYS_NICE -v "$OUT:/out:ro" -e FILES="$files" "$image" sh -c "
      set -e
      $install
      XDG_RUNTIME_DIR=/tmp Hyprland --version | head -n1
      useradd -m lfcheck 2>/dev/null || true
      runuser -u lfcheck -- env FILES=\"$files\" sh -s -- \"\$@\" <<'EOS'
$VERIFY
EOS
    " sh "${dirs[@]}"; then
    status=1
  fi
done
[ $status = 0 ] && echo "all Hyprland configurations are valid"
exit $status
