#!/usr/bin/env bash
# End-to-end test of a real image, as a user would get it:
#   1. build a live ISO with mkosi (`lf build`),
#   2. boot the ISO in a UEFI VM (systemd-boot, live root) up to the login prompt,
#   3. install it on a blank disk with `lf-install` (unattended),
#   4. boot the installed disk up to the login prompt.
# Needs root (mkosi), KVM, qemu-system-x86_64 and OVMF; for an ARM image
# (base.arch=aarch64, on an ARM runner) qemu-system-aarch64 and AAVMF.
# Usage: sudo image-test.sh <lf binary> <distro> <work dir> [lf set assignments...]
set -euo pipefail

LF=$(realpath "$1")
DISTRO=$2
WORK=$(realpath -m "$3")
shift 3
ARCH=x86_64
for a in "$@"; do [ "$a" = base.arch=aarch64 ] && ARCH=aarch64; done
if [ "$ARCH" = aarch64 ]; then
  QEMU=qemu-system-aarch64
  CONSOLE=ttyAMA0
  OVMF_CODE=${OVMF_CODE:-/usr/share/AAVMF/AAVMF_CODE.fd}
  OVMF_VARS=${OVMF_VARS:-/usr/share/AAVMF/AAVMF_VARS.fd}
else
  QEMU=qemu-system-x86_64
  CONSOLE=ttyS0
  OVMF_CODE=${OVMF_CODE:-/usr/share/OVMF/OVMF_CODE_4M.fd}
  OVMF_VARS=${OVMF_VARS:-/usr/share/OVMF/OVMF_VARS_4M.fd}
fi
# Hardware virtualization when the runner offers it, else emulation (slower:
# longer waits).
if [ -w /dev/kvm ]; then
  ACCEL=(-accel kvm -cpu host)
  SLOW=1
elif [ "$ARCH" = aarch64 ]; then
  # Pointer authentication with QEMU's own algorithm: the architected one is
  # much slower to emulate.
  ACCEL=(-accel tcg,thread=multi -cpu max,pauth-impdef=on)
  SLOW=4
else
  ACCEL=(-accel tcg,thread=multi -cpu max)
  SLOW=4
fi
# An emulated VM on a busy runner can stall for a minute or more, long enough
# for systemd to give up on a device or a service (90 s by default) that is
# merely late: the serial console then never gets its getty. Give it room.
# systemd-boot (the live ISO's entries) and systemd-stub (the installed UKI)
# append these SMBIOS strings to the kernel command line; the installer boots
# with -append.
SLACK=""
SLACK_SMBIOS=()
if [ "$SLOW" -gt 1 ]; then
  SLACK="systemd.default_device_timeout_sec=600 systemd.default_timeout_start_sec=600"
  SLACK_SMBIOS=(-smbios "type=11,value=io.systemd.boot.kernel-cmdline-extra=$SLACK"
    -smbios "type=11,value=io.systemd.stub.kernel-cmdline-extra=$SLACK")
fi
LOGS=$WORK/logs
mkdir -p "$WORK" "$LOGS"
cd "$WORK"

step() { printf '\n\033[1;35m==> %s\033[0m\n' "$*"; }

step "recipe ($DISTRO)"
RECIPE=$WORK/ci-$DISTRO.lf.toml
"$LF" init --force --lang en -o "$RECIPE" --name "ci-$DISTRO" --distro "$DISTRO" \
  --user ci --password ci-password --no-suggested --target iso --size 12 \
  --kernel-param "console=$CONSOLE,115200"
# Boot messages on the serial console, to see what failed.
"$LF" set "$RECIPE" appearance.boot.quiet=false appearance.boot.plymouth=false
if [ $# -gt 0 ]; then "$LF" set "$RECIPE" "$@"; fi
"$LF" validate "$RECIPE"
# Encrypted disk: the passphrase reaches the VMs as systemd credentials
# (SMBIOS), as a person would type it.
LUKS=$("$LF" get "$RECIPE" disk.encryption)
PASS=ci-luks-passphrase
echo "encryption: $LUKS"
# Secure Boot: firmware that enforces it, variables empty (Setup Mode), so
# systemd-boot enrolls the keys the image carries, then reboots.
SB=$("$LF" get "$RECIPE" disk.secure_boot)
echo "secure boot: $SB"
if [ "$SB" = true ]; then
  # The kernel reports the Secure Boot state at info level, below the
  # console's default level on some distributions (Arch).
  "$LF" set "$RECIPE" system.kernel.cmdline+=loglevel=7
fi
if [ "$ARCH" = aarch64 ]; then
  # ARM firmware checks signatures without SMM.
  FW_MACHINE=(-machine virt -no-reboot)
elif [ "$SB" = true ]; then
  OVMF_CODE=${OVMF_SECBOOT_CODE:-/usr/share/OVMF/OVMF_CODE_4M.secboot.fd}
  FW_MACHINE=(-machine q35,smm=on -global driver=cfi.pflash01,property=secure,value=on)
else
  FW_MACHINE=(-machine q35 -no-reboot)
fi

step "build (mkosi + ISO)"
"$LF" build "$RECIPE" --runner native --workdir "$WORK" 2>&1 | tee "$LOGS/build.log"
OUT=$WORK/ci-$DISTRO/mkosi.output
ISO=$OUT/ci-$DISTRO.iso
[ -f "$ISO" ] || { echo "!! no ISO at $ISO" >&2; ls -la "$OUT" >&2 || true; exit 1; }
# Without it, a distribution that keeps the database in /etc (Fedora) rebuilds it
# at every live boot, and udev waits for that before creating any device.
if grep -aq 'systemd-hwdb is not installed' "$LOGS/build.log"; then
  echo "!! mkosi did not build the hardware database (no systemd-hwdb in its tools tree)" >&2
  exit 1
fi
ls -lh "$OUT"
LABEL=$(blkid -o value -s LABEL "$ISO")
echo "ISO label: $LABEL"

QPID=
vm() { # serial log, then QEMU arguments (a -machine of their own, or the plain one)
  local log=$1
  shift
  : >"$log"
  local machine=(-machine q35 -no-reboot)
  [ "$ARCH" = aarch64 ] && machine=(-machine virt -no-reboot)
  if [ "$1" = -machine ]; then machine=(); fi
  "$QEMU" "${machine[@]}" "${ACCEL[@]}" -m 4096 -smp 4 \
    -display none -monitor none -serial "file:$log" \
    -netdev user,id=net0 -device virtio-net-pci,netdev=net0,romfile= "${SLACK_SMBIOS[@]}" "$@" &
  QPID=$!
}
slack_applied() { # serial log: did the emulation slack reach the kernel?
  [ -n "$SLACK" ] || return 0
  if grep -aq 'Kernel command line:.*systemd.default_device_timeout_sec=600' "$1"; then
    echo "emulation slack: on the kernel command line"
  else
    echo "::warning::emulation slack missing from the kernel command line ($(basename "$1"))"
  fi
}
secure_boot_on() { # serial log
  [ "$SB" = true ] || return 0
  if ! grep -aq 'Secure boot enabled' "$1"; then
    show "$1"
    echo "!! the system booted, but not with Secure Boot enforced" >&2
    exit 1
  fi
  echo "secure boot: enforced"
}
dvd() { # the ISO as a DVD (the ARM `virt` machine has no IDE: SCSI)
  if [ "$ARCH" = aarch64 ]; then
    printf '%s\n' -device virtio-scsi-pci,id=scsi -drive "if=none,id=dvd,file=$ISO,media=cdrom,readonly=on,format=raw" -device scsi-cd,drive=dvd,bus=scsi.0
  else
    printf '%s\n' -drive "file=$ISO,media=cdrom,readonly=on"
  fi
}
mapfile -t DVD < <(dvd)
uefi() { # vars file → firmware arguments
  cp "$OVMF_VARS" "$1"
  printf '%s\n' -drive "if=pflash,format=raw,readonly=on,file=$OVMF_CODE" -drive "if=pflash,format=raw,file=$1"
}
stop_vm() { [ -n "$QPID" ] && kill "$QPID" 2>/dev/null && wait "$QPID" 2>/dev/null; QPID=; true; }
trap stop_vm EXIT
# Boot failures that no amount of waiting fixes: stop at once instead of timing out.
FATAL='Dependency failed for .*Serial Getty|You are in emergency mode|Kernel panic'
wait_for() { # serial log, pattern, seconds
  local log=$1 pat=$2 limit=$3 t=0
  while [ $t -lt "$limit" ]; do
    grep -aqE -- "$pat" "$log" && return 0
    if grep -aqE -- "$FATAL" "$log"; then
      grep -aE -- "$FATAL" "$log" | tr -d '\r' | head -3 >&2
      return 3
    fi
    kill -0 "$QPID" 2>/dev/null || { grep -aqE -- "$pat" "$log" && return 0; return 2; }
    sleep 5
    t=$((t + 5))
  done
  return 1
}
show() { echo "---- last lines of $1"; tail -n 80 "$1" | tr -d '\r'; echo "----"; }

step "boot the ISO (UEFI, systemd-boot, live root)"
mapfile -t FW < <(uefi "$WORK/vars-live.fd")
vm "$LOGS/live.log" "${FW_MACHINE[@]}" "${FW[@]}" "${DVD[@]}"
if ! wait_for "$LOGS/live.log" ' login: ' $((900 * SLOW)); then
  show "$LOGS/live.log"
  echo "!! the live system did not reach the login prompt" >&2
  exit 1
fi
grep -aE 'Failed to start|FAILED' "$LOGS/live.log" | tr -d '\r' || true
secure_boot_on "$LOGS/live.log"
slack_applied "$LOGS/live.log"
stop_vm
echo "live boot: OK"

step "install with lf-install (unattended) on a blank disk"
qemu-img create -q -f qcow2 "$WORK/disk.qcow2" 20G
# Direct kernel boot of the live kernel: same system as the ISO, with the
# installer started from the kernel command line.
mkdir -p "$WORK/live"
cp "$OUT/ci-$DISTRO.live.vmlinuz" "$WORK/live/vmlinuz"
cp "$OUT/ci-$DISTRO.live.initrd" "$WORK/live/initrd"
# An EFI zboot kernel (Fedora on ARM) unpacks itself under UEFI, but QEMU's
# direct kernel boot only unpacks the gzip ones: unpack it here. Header:
# "zimg" at 4, payload offset at 8, payload size at 12, compression at 24.
unzboot() { # kernel
  [ "$(head -c 8 "$1" | tail -c 4)" = zimg ] || return 0
  local off size comp
  off=$(od -An -tu4 -j8 -N4 "$1" | tr -d ' ')
  size=$(od -An -tu4 -j12 -N4 "$1" | tr -d ' ')
  comp=$(dd if="$1" bs=1 skip=24 count=8 status=none | tr -d '\0')
  local payload=(dd if="$1" bs=64K iflag=skip_bytes,count_bytes skip="$off" count="$size" status=none)
  case $comp in
    gzip) "${payload[@]}" | gzip -dc >"$1.raw" ;;
    zstd*) "${payload[@]}" | zstd -dcq >"$1.raw" ;;
    *) echo "zboot kernel compressed with $comp: left as is" >&2; return 0 ;;
  esac
  mv "$1.raw" "$1"
  echo "kernel: EFI zboot ($comp) unpacked for direct boot"
}
unzboot "$WORK/live/vmlinuz"
# No $ in the command (systemd would expand it); the result markers are
# printed in lower case so that the command line echoed by the kernel does not
# match them.
EXTRA=""
CRED=()
if [ "$LUKS" = true ]; then
  EXTRA=" --passphrase-file /run/credentials/@system/lf.passphrase"
  CRED=(-smbios "type=11,value=io.systemd.credential:lf.passphrase=$PASS")
fi
# systemd-run-generator points default.target at its own target, but from
# /run, below the image's /etc/systemd/system/default.target (graphical): on
# Debian and Ubuntu the command never ran. systemd.wants= adds it to the boot
# whatever the default target and the systemd version.
# The marker also goes to /dev/kmsg: a kernel message can cut a line that
# journald forwards to the console in two, never another kernel message.
RUN="systemd.run=\"/bin/sh -c 'lf-install --disk /dev/vda --yes$EXTRA && echo LF_INSTALL_OK | tr A-Z a-z | tee /dev/kmsg || echo LF_INSTALL_FAILED | tr A-Z a-z | tee /dev/kmsg'\" systemd.wants=kernel-command-line.service"
vm "$LOGS/install.log" -kernel "$WORK/live/vmlinuz" -initrd "$WORK/live/initrd" \
  -append "root=live:CDLABEL=$LABEL rd.live.image rd.live.overlay.overlayfs=1 console=$CONSOLE,115200 systemd.journald.forward_to_console=1 $SLACK $RUN systemd.run_success_action=poweroff systemd.run_failure_action=poweroff" \
  "${DVD[@]}" \
  -drive "file=$WORK/disk.qcow2,if=virtio,format=qcow2,detect-zeroes=on" "${CRED[@]}"
wait_for "$LOGS/install.log" 'lf_install_(ok|failed)' $((1800 * SLOW)) || true
# The VM powers itself off after the installer: give it two minutes, never
# wait for it forever (an installer that did not start left it running).
for _ in $(seq 60); do kill -0 "$QPID" 2>/dev/null || break; sleep 2; done
stop_vm
if ! grep -aq 'lf_install_ok' "$LOGS/install.log"; then
  show "$LOGS/install.log"
  echo "!! lf-install failed" >&2
  exit 1
fi
echo "install: OK"

step "boot the installed system"
mapfile -t FW < <(uefi "$WORK/vars-disk.fd")
CRED=()
[ "$LUKS" = true ] && CRED=(-smbios "type=11,value=io.systemd.credential:cryptsetup.passphrase=$PASS")
vm "$LOGS/installed.log" "${FW_MACHINE[@]}" "${FW[@]}" -drive "file=$WORK/disk.qcow2,if=virtio,format=qcow2" "${CRED[@]}"
if ! wait_for "$LOGS/installed.log" ' login: ' $((900 * SLOW)); then
  show "$LOGS/installed.log"
  echo "!! the installed system did not reach the login prompt" >&2
  exit 1
fi
grep -aE 'Failed to start|FAILED' "$LOGS/installed.log" | tr -d '\r' || true
secure_boot_on "$LOGS/installed.log"
slack_applied "$LOGS/installed.log"
if [ "$LUKS" = true ] && ! grep -aqiE 'cryptsetup|Cryptography Setup' "$LOGS/installed.log"; then
  show "$LOGS/installed.log"
  echo "!! the installed system booted, but its disk was not unlocked by systemd-cryptsetup" >&2
  exit 1
fi
stop_vm
echo "installed boot: OK"
