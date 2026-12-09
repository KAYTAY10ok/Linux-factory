//! Live media and installation: the bootable ISO (UEFI, hybrid: it also boots
//! once written to a USB stick), the installer it carries (`lf-install`), and
//! growing a written system so it fills its disk.
//!
//! Pipeline for live targets:
//! 1. `mkosi.postinst.chroot` (inside the image): builds a second initrd with
//!    dracut's `dmsquash-live` module, able to boot from the ISO.
//! 2. `mkosi.finalize` (build host, mkosi tools tree): packs the finished
//!    system into a squashfs and keeps the live boot files, then removes them
//!    from the tree, so the installable disk image stays clean.
//! 3. mkosi writes the installable disk image (`<id>.raw`).
//! 4. `build-iso.sh` (builder container or host): EFI boot image with
//!    systemd-boot, then the ISO with xorriso.

use super::{sh_quote, system, Ctx, Files};
use crate::recipe::*;
use std::fmt::Write;

/// Where the live boot files wait inside the image tree until `mkosi.finalize`.
pub const LIVE_DIR: &str = "/usr/lib/linux-factory/live";
pub const INSTALLER: &str = "/usr/local/sbin/lf-install";
const INSTALLER_DESKTOP: &str = "/usr/share/applications/lf-install.desktop";
const LIVE_ISSUE: &str = "/etc/issue.d/linux-factory-live.issue";
/// GPT type of a /home partition.
pub const HOME_TYPE: &str = "933ac7e1-2eb4-4f13-b844-0e14e2aef915";

/// ISO 9660 volume label: A–Z, 0–9 and `_`, at most 32 characters.
pub fn iso_label(r: &Recipe) -> String {
    let src = if r.output.iso.label.trim().is_empty() { r.image_id() } else { r.output.iso.label.clone() };
    let mut l: String =
        src.trim().chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_uppercase() } else { '_' }).collect();
    l.truncate(32);
    let l = l.trim_matches('_').to_string();
    if l.is_empty() {
        "LINUX_FACTORY".into()
    } else {
        l
    }
}

/// Whether the live media carry the installer.
pub fn has_installer(r: &Recipe) -> bool {
    r.output.is_live() && r.installer.enabled
}

/// Whether mkosi encrypts the disk image itself (LUKS2, with the passphrase
/// given at build time): VM, persistent USB stick. Live media stay clear and
/// the installer encrypts the disk it installs to, with the passphrase typed
/// during the installation.
pub fn encrypted_image(r: &Recipe) -> bool {
    r.disk.encryption && !r.output.is_live()
}

/// Whether the system grows to fill its disk at first boot: a persistent USB
/// stick, a disk of this PC written by `lf install`, or a PC installed from
/// the live media.
pub fn grows(r: &Recipe) -> bool {
    (r.output.target == OutputTarget::Usb && r.output.usb.mode == UsbMode::Persistent && r.output.usb.grow)
        || r.output.target == OutputTarget::Install
        || has_installer(r)
}

/// First-boot step: move the backup GPT to the end of the disk, extend the last
/// partition (root or /home) and grow its file system. Harmless when the
/// partition already fills the disk.
pub const GROW_STEP: &str = r#"step 'growing the system to fill its disk'
lf_grow() {
  src=$(findmnt -no SOURCE / | sed 's/\[.*//')
  [ -b "$src" ] || return 0
  part=$src
  # Encrypted root: the partition is the parent of the dm-crypt device.
  if [ "$(lsblk -dno TYPE "$src")" = crypt ]; then part=/dev/$(lsblk -dno PKNAME "$src" | head -n1); fi
  disk=$(lsblk -dno PKNAME "$part" | head -n1)
  [ -n "$disk" ] || return 0
  disk=/dev/$disk
  sfdisk --relocate gpt-bak-std "$disk" >/dev/null 2>&1 || true
  last=$(sfdisk -d "$disk" 2>/dev/null | sed -n 's|^\(/dev/[^ ]*\) :.*|\1|p' | tail -n1)
  [ -n "$last" ] || return 0
  dev=$last
  crypt=$(lsblk -lnpo NAME,TYPE "$last" | awk '$2 == "crypt" { print $1; exit }')
  [ -n "$crypt" ] && dev=$crypt
  mp=$(findmnt -no TARGET -S "$dev" | head -n1)
  [ -n "$mp" ] || return 0
  n=$(printf '%s' "$last" | grep -o '[0-9]*$')
  echo ', +' | sfdisk --no-reread --force -N "$n" "$disk" >/dev/null 2>&1 || true
  partx -u "$disk" 2>/dev/null || true
  # LUKS2: the volume key is in the kernel keyring, no passphrase needed.
  if [ -n "$crypt" ]; then cryptsetup resize "$(basename "$crypt")" </dev/null || return 1; fi
  case "$(findmnt -no FSTYPE "$mp" | head -n1)" in
    btrfs) btrfs filesystem resize max "$mp" ;;
    ext2|ext3|ext4) resize2fs "$dev" ;;
    xfs) xfs_growfs "$mp" ;;
  esac
}
lf_grow || fail 'grow'

"#;

/// Kernel command line of the live entries: the system's own options, minus
/// those about the installed root file system.
fn live_cmdline(ctx: &Ctx) -> String {
    let label = iso_label(ctx.recipe);
    let mut args =
        vec![format!("root=live:CDLABEL={label}"), "rd.live.image".into(), "rd.live.overlay.overlayfs=1".into()];
    args.extend(
        system::kernel_cmdline(ctx).into_iter().filter(|a| {
            a != "rw" && !a.starts_with("rootflags=") && !a.starts_with("root=") && !a.starts_with("resume=")
        }),
    );
    args.join(" ")
}

/// Appended to `mkosi.postinst.chroot`: the live initrd, kernel and boot loader.
pub fn postinst_block(ctx: &Ctx) -> String {
    if !ctx.recipe.output.is_live() {
        return String::new();
    }
    let arch = ctx.recipe.base.arch;
    let efi = arch.efi_fallback();
    let sfx = arch.efi_suffix();
    // systemd-boot starts the kernel as an EFI program: on ARM, a
    // gzip-compressed Image (Debian, Ubuntu) is unpacked first.
    let unpack = if arch == CpuArch::Aarch64 {
        "if [ \"$(od -An -tx1 -N2 \"$LIVE/vmlinuz\" | tr -d ' ')\" = 1f8b ]; then\n  gzip -dc <\"$LIVE/vmlinuz\" >\"$LIVE/vmlinuz.efi\" && mv \"$LIVE/vmlinuz.efi\" \"$LIVE/vmlinuz\"\nfi\n"
    } else {
        ""
    };
    format!(
        r#"
# ── Live media: initrd that boots from the ISO (dracut dmsquash-live) ──
LIVE={LIVE_DIR}
mkdir -p "$LIVE"
KVER=
for d in /usr/lib/modules/*/; do
  k=$(basename "$d")
  if [ -f "$d/vmlinuz" ] || [ -f "/boot/vmlinuz-$k" ]; then KVER=$k; fi
done
[ -n "$KVER" ] || {{ echo "linux-factory: no kernel found for the live system" >&2; exit 1; }}
if [ -f "/usr/lib/modules/$KVER/vmlinuz" ]; then cp "/usr/lib/modules/$KVER/vmlinuz" "$LIVE/vmlinuz"; else cp "/boot/vmlinuz-$KVER" "$LIVE/vmlinuz"; fi
{unpack}echo "linux-factory: live initrd for $KVER"
dracut --force --no-hostonly --no-hostonly-cmdline --add dmsquash-live --compress zstd --kver "$KVER" "$LIVE/initrd.img"
for f in /usr/lib/systemd/boot/efi/systemd-boot{sfx}.efi /usr/lib/systemd/boot/efi/systemd-boot{sfx}.efi.signed; do
  [ -f "$f" ] && cp "$f" "$LIVE/{efi}" && break
done
[ -f "$LIVE/{efi}" ] || {{ echo "linux-factory: systemd-boot EFI binary not found" >&2; exit 1; }}
"#
    )
}

fn finalize(ctx: &Ctx) -> String {
    format!(
        r#"#!/bin/sh
{header}# Runs on the build host (mkosi tools tree) once the system tree is complete:
# packs the live system into a squashfs and keeps its boot files for
# build-iso.sh. The installable disk image is written afterwards, without them.
set -eu
LIVE="$BUILDROOT{LIVE_DIR}"
[ -f "$LIVE/initrd.img" ] || {{ echo "linux-factory: live initrd missing" >&2; exit 1; }}
echo "==> live system: squashfs (zstd), this takes a few minutes"
rm -f "$OUTPUTDIR/$IMAGE_ID.live.squashfs"
mksquashfs "$BUILDROOT" "$OUTPUTDIR/$IMAGE_ID.live.squashfs" -noappend -comp zstd -Xcompression-level 15 -b 1M -e {live_rel}
cp "$LIVE/vmlinuz" "$OUTPUTDIR/$IMAGE_ID.live.vmlinuz"
cp "$LIVE/initrd.img" "$OUTPUTDIR/$IMAGE_ID.live.initrd"
cp "$LIVE/{efi}" "$OUTPUTDIR/$IMAGE_ID.live.efi"
# Live-only parts stay out of the installed system.
rm -rf "$LIVE" "$BUILDROOT{INSTALLER}" "$BUILDROOT{INSTALLER_DESKTOP}" "$BUILDROOT{LIVE_ISSUE}"
"#,
        header = ctx.header("#"),
        live_rel = LIVE_DIR.trim_start_matches('/'),
        efi = ctx.recipe.base.arch.efi_fallback(),
    )
}

/// build-iso.sh, Secure Boot: the folder of the user's keys is its argument.
const SB_CHECK: &str = r#"# Secure Boot: signed with the keys of the folder given as argument
# (db.key, db.crt, db.cer: `lf build` creates them once).
SB=${1:?usage: build-iso.sh <secure boot keys folder>}
for f in db.key db.crt db.cer; do
  [ -f "$SB/$f" ] || { echo "!! $SB/$f missing (lf build creates the keys)" >&2; exit 1; }
done
for t in sbsign sbattach sbsiglist sbvarsign; do
  command -v "$t" >/dev/null || { echo "!! $t is required to sign the ISO (sbsigntools), or use: lf build --runner docker" >&2; exit 1; }
done"#;

const SB_SIGN: &str = r#"echo "==> Secure Boot: signing the boot loader and the kernel"
for f in "{efi}:$BOOT_EFI" "vmlinuz:$KERNEL"; do
  name=${f%%:*}
  cp "${f#*:}" "$TMP/$name.unsigned"
  # Distribution signatures make way for the user's own.
  sbattach --remove "$TMP/$name.unsigned" >/dev/null 2>&1 || true
  sbsign --key "$SB/db.key" --cert "$SB/db.crt" --output "$TMP/$name" "$TMP/$name.unsigned" >/dev/null
  rm -f "$TMP/$name.unsigned"
done
BOOT_EFI=$TMP/{efi}
KERNEL=$TMP/vmlinuz
# Enrollment files: the user's certificate as platform key, key exchange key and db.
# Signed with the attributes systemd-boot writes them with: sbvarsign adds
# APPEND_WRITE by default, and the firmware then refuses the platform key.
sbsiglist --owner {owner} --type x509 --output "$TMP/db.esl" "$SB/db.cer"
for v in PK KEK db; do
  sbvarsign --attrs NON_VOLATILE,BOOTSERVICE_ACCESS,RUNTIME_ACCESS,TIME_BASED_AUTHENTICATED_WRITE_ACCESS \
    --key "$SB/db.key" --cert "$SB/db.crt" --output "$TMP/$v.auth" "$v" "$TMP/db.esl" >/dev/null
done"#;

fn build_iso(ctx: &Ctx) -> String {
    let r = ctx.recipe;
    let sb = r.disk.secure_boot;
    let id = r.image_id();
    let label = iso_label(r);
    let title = r.meta.name.replace(['\n', '\r'], " ");
    let cmdline = live_cmdline(ctx);
    let timeout = r.system.boot.timeout.max(3);
    let mut entries = String::new();
    let mut entry = |file: &str, suffix: &str, extra: &str| {
        let opts = if extra.is_empty() { cmdline.clone() } else { format!("{cmdline} {extra}") };
        let _ = writeln!(
            entries,
            "printf '%s\\n' {} {} {} {} {} > \"$TMP/{file}\"\nmcopy -i \"$EFI\" \"$TMP/{file}\" ::/loader/entries/{file}",
            sh_quote(&format!("title   {title}{suffix}")),
            // systemd-boot lists entries without a sort key newest-first: keep the menu order.
            sh_quote(&format!("sort-key lf-{}", &file[..2])),
            sh_quote("linux   /live/vmlinuz"),
            sh_quote("initrd  /live/initrd.img"),
            sh_quote(&format!("options {opts}")),
        );
    };
    entry("01-live.conf", " (live)", "");
    if r.output.iso.ram_entry {
        entry("02-live-ram.conf", " (live, en mémoire / in RAM)", "rd.live.ram=1");
    }
    entry("03-live-safe.conf", " (live, affichage de secours / safe graphics)", "nomodeset");
    let installer = if has_installer(r) {
        format!(
            r#"if [ ! -f "$OUT/{id}.raw" ]; then
  echo "!! $OUT/{id}.raw missing: the installer needs the disk image" >&2; exit 1
fi
mkdir -p "$STAGE/install"
echo "==> installer: compressing the disk image (zstd)"
zstd -T0 -6 -q -f "$OUT/{id}.raw" -o "$STAGE/install/system.raw.zst"
stat -c %s "$OUT/{id}.raw" > "$STAGE/install/system.size"
"#
        )
    } else {
        String::new()
    };
    format!(
        r#"#!/bin/sh
{header}# Assembles the bootable ISO from the mkosi output (run `mkosi build` first).
# UEFI {arch_label}; the same file boots from a DVD, a VM or a USB stick.
# Needs: xorriso, mtools, dosfstools (mkfs.fat){zstd_note}{sb_note}. `lf build` runs it for you.
set -eu
cd "$(dirname "$0")"
OUT=mkosi.output
ID={id}
LABEL={label}
{sb_check}
for f in live.squashfs live.vmlinuz live.initrd live.efi; do
  [ -f "$OUT/$ID.$f" ] || {{ echo "!! $OUT/$ID.$f missing: run mkosi build first" >&2; exit 1; }}
done
for t in xorriso mkfs.fat mcopy{zstd_tool}; do
  command -v "$t" >/dev/null || {{ echo "!! $t is required (or use: lf build --runner docker)" >&2; exit 1; }}
done
STAGE="$OUT/iso.d"
EFI="$OUT/efiboot.img"
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT
rm -rf "$STAGE" "$EFI" "$OUT/$ID.iso"
mkdir -p "$STAGE/LiveOS"
ln "$OUT/$ID.live.squashfs" "$STAGE/LiveOS/squashfs.img" 2>/dev/null || cp "$OUT/$ID.live.squashfs" "$STAGE/LiveOS/squashfs.img"
[ -f recipe.lf.toml ] && cp recipe.lf.toml "$STAGE/recipe.lf.toml"
{installer}
BOOT_EFI=$OUT/$ID.live.efi
KERNEL=$OUT/$ID.live.vmlinuz
{sb_sign}
echo "==> EFI boot image (systemd-boot)"
KB=$(du -kc "$KERNEL" "$OUT/$ID.live.initrd" "$BOOT_EFI" | tail -n1 | cut -f1)
mkfs.fat -C -n LF_BOOT "$EFI" $((KB + KB / 8 + 8192)) >/dev/null
export MTOOLS_SKIP_CHECK=1
mmd -i "$EFI" ::/EFI ::/EFI/BOOT ::/loader ::/loader/entries ::/live
mcopy -i "$EFI" "$BOOT_EFI" ::/EFI/BOOT/{efi}
mcopy -i "$EFI" "$KERNEL" ::/live/vmlinuz
mcopy -i "$EFI" "$OUT/$ID.live.initrd" ::/live/initrd.img
printf 'timeout {timeout}\ndefault 01-live.conf\n{sb_loader}' > "$TMP/loader.conf"
mcopy -i "$EFI" "$TMP/loader.conf" ::/loader/loader.conf
{sb_keys}
{entries}
echo "==> ISO (xorriso)"
xorriso -as mkisofs -o "$OUT/$ID.iso" \
  -iso-level 3 -full-iso9660-filenames -joliet -joliet-long -rational-rock \
  -volid "$LABEL" -appid "Linux Factory" -publisher "Linux Factory" \
  -partition_offset 16 \
  -append_partition 2 C12A7328-F81F-11D2-BA4B-00A0C93EC93B "$EFI" \
  -appended_part_as_gpt \
  -c boot.catalog \
  -eltorito-alt-boot -e --interval:appended_partition_2:all:: -no-emul-boot \
  "$STAGE"
rm -rf "$STAGE" "$EFI"
echo "==> $OUT/$ID.iso"
"#,
        header = ctx.header("#"),
        id = sh_quote(&id),
        zstd_note = if has_installer(r) { ", zstd" } else { "" },
        zstd_tool = if has_installer(r) { " zstd" } else { "" },
        sb_note = if sb { ", sbsigntools" } else { "" },
        sb_check = if sb { SB_CHECK } else { "" },
        sb_sign = if sb {
            SB_SIGN.replace("{owner}", crate::secureboot::OWNER_GUID).replace("{efi}", r.base.arch.efi_fallback())
        } else {
            String::new()
        },
        efi = r.base.arch.efi_fallback(),
        arch_label = r.base.arch.label(),
        // systemd-boot enrolls the keys of `/loader/keys/auto` by itself in a
        // VM, and offers it from its menu on a PC whose firmware is in Setup Mode.
        sb_loader = if sb { "secure-boot-enroll if-safe\\n" } else { "" },
        sb_keys = if sb {
            "mmd -i \"$EFI\" ::/loader/keys ::/loader/keys/auto\nfor v in PK KEK db; do mcopy -i \"$EFI\" \"$TMP/$v.auth\" \"::/loader/keys/auto/$v.auth\"; done"
        } else {
            ""
        },
    )
}

fn installer(ctx: &Ctx) -> String {
    let r = ctx.recipe;
    let i = &r.installer;
    let b = |v: bool| if v { "1" } else { "0" };
    let fr = r.base.locale.starts_with("fr");
    let main_user = r.users.first().map(|u| u.name.clone()).unwrap_or_else(|| "user".into());
    format!(
        r#"#!/bin/bash
{header}# Linux Factory installer: writes this system to a disk of this PC.
# Usage: sudo lf-install [--disk DEVICE [--yes]] [--passphrase-file FILE]
#   --disk DEVICE           install on this disk instead of asking
#   --yes                   unattended: no questions, no typed confirmation
#                           (needs --disk; the recipe's settings are kept)
#   --passphrase-file FILE  LUKS passphrase, when the recipe encrypts the disk
set -uo pipefail

NAME={name}
LABEL={label}
FR={fr}
AUTO={auto}
ASK_USER={ask_user}
ASK_LOCALE={ask_locale}
ASK_NETWORK={ask_network}
MAIN_USER={main_user}
HOST_DEFAULT={host}
TZ_DEFAULT={tz}
# systemd-boot finds the root partition by its type; GRUB entries name its PARTUUID.
NEW_PARTUUIDS={partuuids}
ROOT_TYPE={root_type}
HOME_TYPE={HOME_TYPE}
# Encrypt root and /home (LUKS2) with a passphrase typed now.
ENCRYPT={encrypt}
WORK=/run/lf-install
TARGET=$WORK/target

t() {{ if [ "$FR" = 1 ]; then printf '%s\n' "$1"; else printf '%s\n' "$2"; fi; }}
p() {{ if [ "$FR" = 1 ]; then printf '%s' "$1"; else printf '%s' "$2"; fi; }}
cleanup() {{
  mountpoint -q "$TARGET" 2>/dev/null && umount -R "$TARGET"
  for m in lf-root lf-home; do [ -e "/dev/mapper/$m" ] && cryptsetup close "$m"; done
  true
}}
die() {{ echo; t "✖ $1" "✖ $2" >&2; cleanup; exit 1; }}
ask() {{ local a; read -r -p "$1" a </dev/tty || a=""; printf '%s' "$a"; }}
trap cleanup EXIT

usage() {{
  cat <<'USAGE'
Usage: sudo lf-install [--disk DEVICE [--yes]] [--passphrase-file FILE]
  --disk DEVICE           install on this disk instead of asking
  --yes                   unattended: no questions, no typed confirmation (needs --disk)
  --passphrase-file FILE  LUKS passphrase, when the system encrypts its disk
USAGE
}}
ARG_DISK=""; YES=0; PASS_FILE=""
while [ $# -gt 0 ]; do
  case "$1" in
    --disk) ARG_DISK=${{2:-}}; shift 2 || shift ;;
    --disk=*) ARG_DISK=${{1#--disk=}}; shift ;;
    --yes|-y) YES=1; shift ;;
    --passphrase-file) PASS_FILE=${{2:-}}; shift 2 || shift ;;
    --passphrase-file=*) PASS_FILE=${{1#--passphrase-file=}}; shift ;;
    -h|--help) usage; exit 0 ;;
    *) t "Option inconnue : $1 (voir lf-install --help)" "Unknown option: $1 (see lf-install --help)"; exit 2 ;;
  esac
done
if [ "$YES" = 1 ]; then
  [ -n "$ARG_DISK" ] || {{ t "--yes demande --disk." "--yes needs --disk."; exit 2; }}
  ASK_USER=0; ASK_LOCALE=0; ASK_NETWORK=0
fi

[ "$(id -u)" = 0 ] || {{ t "Lance l'installeur en administrateur : sudo lf-install" "Run the installer as administrator: sudo lf-install"; exit 1; }}
grep -qw rd.live.image /proc/cmdline || die "l'installeur ne fonctionne que depuis le système live (ISO ou clé live)." "the installer only runs from the live system (ISO or live USB)."
mkdir -p "$WORK"

# The live medium. It is unmounted when the system was copied to RAM: mount it again.
MEDIUM=/run/initramfs/live
if [ ! -f "$MEDIUM/install/system.raw.zst" ]; then
  MEDIUM=$WORK/medium
  mkdir -p "$MEDIUM"
  mountpoint -q "$MEDIUM" || mount -o ro "/dev/disk/by-label/$LABEL" "$MEDIUM" 2>/dev/null || true
fi
IMG=$MEDIUM/install/system.raw.zst
[ -f "$IMG" ] || die "image d'installation introuvable : rebranche le support live." "installation image not found: plug the live medium back in."
NEED=$(cat "$MEDIUM/install/system.size" 2>/dev/null || echo 0)
LIVE_DEV=$(findmnt -no SOURCE "$MEDIUM" 2>/dev/null | head -n1)
LIVE_DISK=""
if [ -n "$LIVE_DEV" ]; then
  LIVE_DISK=$(lsblk -no PKNAME "$LIVE_DEV" 2>/dev/null | head -n1)
  [ -n "$LIVE_DISK" ] || LIVE_DISK=$(basename "$LIVE_DEV")
fi

echo
t "  Installation de $NAME" "  Installing $NAME"
t "  Le système est copié tel quel sur le disque choisi, qui est entièrement effacé." "  The system is copied as is to the chosen disk, which is completely erased."
echo

# Candidates: whole writable disks, large enough, never the live medium.
DISKS=()
while read -r dname dsize dtype dro; do
  [ "$dtype" = disk ] && [ "$dro" = 0 ] || continue
  case "$dname" in /dev/zram*|/dev/loop*|/dev/sr*|/dev/ram*) continue ;; esac
  [ "$(basename "$dname")" = "$LIVE_DISK" ] && continue
  [ "$dsize" -ge "$NEED" ] || continue
  DISKS+=("$dname")
done < <(lsblk -dpnbo NAME,SIZE,TYPE,RO)
GB=$((NEED / 1073741824 + 1))
[ ${{#DISKS[@]}} -gt 0 ] || die "aucun disque utilisable (il faut au moins $GB Go)." "no usable disk (at least $GB GB needed)."
describe() {{ lsblk -dno SIZE,MODEL,TRAN "$1" | sed 's/  */ /g; s/^ //'; }}

DEV=""
if [ -n "$ARG_DISK" ]; then
  want=$(readlink -f "$ARG_DISK")
  for d in "${{DISKS[@]}}"; do [ "$(readlink -f "$d")" = "$want" ] && DEV=$d; done
  [ -n "$DEV" ] || die "$ARG_DISK n'est pas un disque utilisable (voir la liste sans --disk)." "$ARG_DISK is not a usable disk (see the list without --disk)."
  t "Disque choisi : $DEV ($(describe "$DEV"))" "Disk picked: $DEV ($(describe "$DEV"))"
elif [ "$AUTO" = 1 ] && [ ${{#DISKS[@]}} -eq 1 ]; then
  DEV=${{DISKS[0]}}
  t "Disque choisi : $DEV ($(describe "$DEV"))" "Disk picked: $DEV ($(describe "$DEV"))"
else
  t "Disques disponibles :" "Available disks:"
  i=1
  for d in "${{DISKS[@]}}"; do printf '  %d) %s  %s\n' "$i" "$d" "$(describe "$d")"; i=$((i + 1)); done
  n=$(ask "$(p "Numéro du disque : " "Disk number: ")")
  case "$n" in ''|*[!0-9]*) die "choix invalide." "invalid choice." ;; esac
  {{ [ "$n" -ge 1 ] && [ "$n" -le ${{#DISKS[@]}} ]; }} || die "choix invalide." "invalid choice."
  DEV=${{DISKS[$((n - 1))]}}
fi

NEW_HOST=""; NEW_TZ=""; NEW_PW=""; COPY_NET=0
if [ "$ASK_LOCALE" = 1 ]; then
  NEW_HOST=$(ask "$(p "Nom de la machine [$HOST_DEFAULT] : " "Computer name [$HOST_DEFAULT]: ")")
  if [ -n "$NEW_HOST" ] && ! printf '%s' "$NEW_HOST" | grep -Eq '^[A-Za-z0-9][A-Za-z0-9-]{{0,62}}$'; then
    t "  nom ignoré (lettres, chiffres et - uniquement)" "  name ignored (letters, digits and - only)"; NEW_HOST=""
  fi
  NEW_TZ=$(ask "$(p "Fuseau horaire [$TZ_DEFAULT] : " "Time zone [$TZ_DEFAULT]: ")")
  case "$NEW_TZ" in *..*) NEW_TZ="" ;; esac
  if [ -n "$NEW_TZ" ] && [ ! -f "/usr/share/zoneinfo/$NEW_TZ" ]; then
    t "  fuseau inconnu, $TZ_DEFAULT conservé" "  unknown time zone, keeping $TZ_DEFAULT"; NEW_TZ=""
  fi
fi
if [ "$ASK_USER" = 1 ]; then
  t "Nouveau mot de passe de $MAIN_USER (vide : garder celui de la recette)" "New password for $MAIN_USER (empty: keep the recipe's)"
  read -r -s -p "> " a </dev/tty || a=""; echo
  if [ -n "$a" ]; then
    read -r -s -p "$(p "Confirme : " "Confirm: ")" c </dev/tty || c=""; echo
    [ "$a" = "$c" ] || die "les mots de passe ne correspondent pas." "passwords do not match."
    NEW_PW=$a
  fi
fi
if [ "$ASK_NETWORK" = 1 ] && {{ ls /etc/NetworkManager/system-connections/* >/dev/null 2>&1 || ls /var/lib/iwd/* >/dev/null 2>&1; }}; then
  a=$(ask "$(p "Garder les réseaux configurés dans cette session ? [O/n] " "Keep the networks set up in this session? [Y/n] ")")
  case "$a" in [nN]*) ;; *) COPY_NET=1 ;; esac
fi

PW_LUKS=""
if [ "$ENCRYPT" = 1 ]; then
  command -v cryptsetup >/dev/null || die "cryptsetup manque dans le système live." "cryptsetup is missing from the live system."
  if [ -n "$PASS_FILE" ]; then
    [ -r "$PASS_FILE" ] || die "fichier de phrase de passe illisible : $PASS_FILE" "cannot read the passphrase file: $PASS_FILE"
    PW_LUKS=$(cat "$PASS_FILE")
  elif [ "$YES" = 1 ]; then
    die "ce système chiffre son disque : donne la phrase de passe avec --passphrase-file." "this system encrypts its disk: give the passphrase with --passphrase-file."
  else
    echo
    t "Le disque sera chiffré (LUKS2). Choisis la phrase de passe demandée à chaque démarrage." "The disk will be encrypted (LUKS2). Choose the passphrase asked at every boot."
    t "  Sans elle, les données sont perdues : personne ne peut la retrouver." "  Without it the data is lost: nobody can recover it."
    while :; do
      read -r -s -p "$(p "Phrase de passe : " "Passphrase: ")" a </dev/tty || die "annulé." "cancelled."
      echo
      if [ ${{#a}} -lt 8 ]; then t "  au moins 8 caractères" "  at least 8 characters"; continue; fi
      read -r -s -p "$(p "Confirme : " "Confirm: ")" c </dev/tty || die "annulé." "cancelled."
      echo
      [ "$a" = "$c" ] && break
      t "  les deux saisies diffèrent, recommence" "  the two entries differ, try again"
    done
    PW_LUKS=$a
  fi
  [ -n "$PW_LUKS" ] || die "phrase de passe vide." "empty passphrase."
fi

echo
t "⚠  TOUT le contenu de $DEV ($(describe "$DEV")) va être effacé définitivement :" "⚠  EVERYTHING on $DEV ($(describe "$DEV")) will be erased for good:"
lsblk -po NAME,SIZE,FSTYPE,LABEL,MOUNTPOINT "$DEV" | sed 's/^/   /'
if [ "$YES" = 1 ]; then
  t "  (--yes : confirmation donnée en ligne de commande)" "  (--yes: confirmed on the command line)"
else
  c=$(ask "$(p "Pour confirmer, tape le nom du disque ($(basename "$DEV")) : " "To confirm, type the disk name ($(basename "$DEV")): ")")
  [ "$c" = "$(basename "$DEV")" ] || die "annulé, rien n'a été modifié." "cancelled, nothing was changed."
fi

for part in $(lsblk -lnpo NAME "$DEV"); do
  swapoff "$part" 2>/dev/null || true
  if grep -q "^$part " /proc/mounts; then umount -A "$part" || die "impossible de démonter $part." "cannot unmount $part."; fi
done

t "==> Écriture du système sur $DEV (ne retire pas le support live)" "==> Writing the system to $DEV (do not remove the live medium)"
wipefs -aq "$DEV" 2>/dev/null || true
zstd -dc "$IMG" | dd of="$DEV" bs=4M iflag=fullblock oflag=direct conv=fsync status=progress || die "échec de l'écriture." "write failed."
sync

t "==> Partitions" "==> Partitions"
sfdisk --relocate gpt-bak-std "$DEV" >/dev/null 2>&1 || true
sfdisk --disk-id "$DEV" "$(cat /proc/sys/kernel/random/uuid)" >/dev/null 2>&1 || true
if [ "$NEW_PARTUUIDS" = 1 ]; then
  for n in $(sfdisk -d "$DEV" | sed -n 's|^/dev/[^ ]*[^0-9]\([0-9][0-9]*\) :.*|\1|p'); do
    sfdisk --part-uuid "$DEV" "$n" "$(cat /proc/sys/kernel/random/uuid)" >/dev/null 2>&1 || true
  done
fi
LAST=$(sfdisk -d "$DEV" | sed -n 's|^\(/dev/[^ ]*\) :.*|\1|p' | tail -n1)
LASTN=$(printf '%s' "$LAST" | grep -o '[0-9]*$')
extend_last() {{
  if [ -n "$LASTN" ]; then echo ', +' | sfdisk --no-reread --force -N "$LASTN" "$DEV" >/dev/null 2>&1 || true; fi
  partx -u "$DEV" 2>/dev/null || blockdev --rereadpt "$DEV" 2>/dev/null || true
  udevadm settle 2>/dev/null || sleep 2
}}
# An encrypted disk grows after the encryption: only the system's own size is encrypted in place.
if [ "$ENCRYPT" = 1 ]; then
  partx -u "$DEV" 2>/dev/null || blockdev --rereadpt "$DEV" 2>/dev/null || true
  udevadm settle 2>/dev/null || sleep 2
else
  extend_last
fi

# Fresh file system identifiers: the same image may be written to several disks.
for part in $(lsblk -lnpo NAME "$DEV" | tail -n +2); do
  case "$(blkid -o value -s TYPE "$part" 2>/dev/null)" in
    btrfs) btrfstune -m "$part" >/dev/null 2>&1 || true ;;
    ext2|ext3|ext4) {{ e2fsck -fy "$part" && tune2fs -U random "$part"; }} >/dev/null 2>&1 || true ;;
    xfs) xfs_admin -U generate "$part" >/dev/null 2>&1 || true ;;
  esac
done

ROOT=$(lsblk -lnpo NAME,PARTTYPE "$DEV" | awk -v t="$ROOT_TYPE" 'tolower($2) == t {{ print $1; exit }}')
ROOT_FS=$ROOT

# File system of a partition or mapped device, grown to fill it.
grow_fs() {{
  local dev=$1 mnt=$WORK/grow
  case "$(blkid -o value -s TYPE "$dev" 2>/dev/null)" in
    ext2|ext3|ext4) resize2fs "$dev" >/dev/null 2>&1 ;;
    btrfs) mkdir -p "$mnt" && mount "$dev" "$mnt" && {{ btrfs filesystem resize max "$mnt" >/dev/null; umount "$mnt"; }} ;;
    xfs) mkdir -p "$mnt" && mount "$dev" "$mnt" && {{ xfs_growfs "$mnt" >/dev/null; umount "$mnt"; }} ;;
  esac
}}

# In-place LUKS2 encryption: the file system first leaves 64 MiB free at the
# end of its partition (the header takes 32 MiB), then cryptsetup encrypts
# what is there and the device is opened under /dev/mapper/<name>.
lf_luks() {{
  local part=$1 name=$2 fs psize keep mnt=$WORK/shrink
  fs=$(blkid -o value -s TYPE "$part")
  psize=$(blockdev --getsize64 "$part")
  keep=$(( psize / 1048576 - 64 ))
  case "$fs" in
    ext2|ext3|ext4)
      e2fsck -fy "$part" >/dev/null 2>&1
      resize2fs "$part" "${{keep}}M" >/dev/null || return 1 ;;
    btrfs)
      mkdir -p "$mnt" && mount "$part" "$mnt" || return 1
      if ! btrfs filesystem resize "${{keep}}m" "$mnt" >/dev/null; then umount "$mnt"; return 1; fi
      umount "$mnt" ;;
    *) return 2 ;;
  esac
  printf '%s' "$PW_LUKS" | cryptsetup reencrypt --encrypt --type luks2 --reduce-device-size 32M --batch-mode --key-file - "$part" || return 1
  printf '%s' "$PW_LUKS" | cryptsetup open --key-file - "$part" "$name" || return 1
}}

if [ "$ENCRYPT" = 1 ]; then
  t "==> Chiffrement du disque (LUKS2), quelques minutes" "==> Encrypting the disk (LUKS2), a few minutes"
  [ -n "$ROOT" ] || die "partition racine introuvable." "root partition not found."
  HOME_PART=$(lsblk -lnpo NAME,PARTTYPE "$DEV" | awk -v t="$HOME_TYPE" 'tolower($2) == t {{ print $1; exit }}')
  for pair in "$ROOT:lf-root" "$HOME_PART:lf-home"; do
    part=${{pair%%:*}}
    name=${{pair##*:}}
    [ -n "$part" ] || continue
    lf_luks "$part" "$name"
    case $? in
      0) t "  $part chiffrée" "  $part encrypted" ;;
      2) die "$part : ce système de fichiers ne peut pas être réduit pour le chiffrement (choisis ext4 ou Btrfs)." "$part: this file system cannot shrink for encryption (choose ext4 or Btrfs)." ;;
      *) die "échec du chiffrement de $part." "encrypting $part failed." ;;
    esac
  done
  # Now the last partition fills the disk, then its LUKS device and file system.
  extend_last
  for name in lf-root lf-home; do
    [ -e "/dev/mapper/$name" ] || continue
    printf '%s' "$PW_LUKS" | cryptsetup resize --key-file - "$name" || true
    grow_fs "/dev/mapper/$name"
  done
  [ -e /dev/mapper/lf-home ] && cryptsetup close lf-home
  ROOT_FS=/dev/mapper/lf-root
fi

if [ -n "$ROOT" ] && {{ [ -n "$NEW_HOST$NEW_TZ$NEW_PW" ] || [ "$COPY_NET" = 1 ]; }}; then
  t "==> Réglages" "==> Settings"
  mkdir -p "$TARGET"
  mount "$ROOT_FS" "$TARGET" || die "impossible de monter $ROOT." "cannot mount $ROOT."
  [ -n "$NEW_HOST" ] && printf '%s\n' "$NEW_HOST" > "$TARGET/etc/hostname"
  [ -n "$NEW_TZ" ] && ln -sf "../usr/share/zoneinfo/$NEW_TZ" "$TARGET/etc/localtime"
  if [ -n "$NEW_PW" ]; then
    printf '%s:%s\n' "$MAIN_USER" "$NEW_PW" | chpasswd -R "$TARGET" || t "  ⚠ mot de passe non modifié" "  ⚠ password not changed"
  fi
  if [ "$COPY_NET" = 1 ]; then
    if [ -d /etc/NetworkManager/system-connections ] && [ -d "$TARGET/etc/NetworkManager" ]; then
      mkdir -p "$TARGET/etc/NetworkManager/system-connections"
      cp -a /etc/NetworkManager/system-connections/. "$TARGET/etc/NetworkManager/system-connections/"
    fi
    if [ -d /var/lib/iwd ]; then mkdir -p "$TARGET/var/lib/iwd" && cp -a /var/lib/iwd/. "$TARGET/var/lib/iwd/"; fi
  fi
  umount "$TARGET"
fi
[ -e /dev/mapper/lf-root ] && cryptsetup close lf-root
sync
echo
t "✔ Installation terminée. Redémarre, puis retire le support live." "✔ Installation complete. Reboot, then remove the live medium."
if [ "$ENCRYPT" = 1 ]; then
  t "  La phrase de passe est demandée à chaque démarrage." "  The passphrase is asked at every boot."
else
  t "  Au premier démarrage, le système s'agrandit pour occuper tout le disque." "  On first boot, the system grows to fill the whole disk."
fi
"#,
        header = ctx.header("#"),
        name = sh_quote(&r.meta.name),
        label = sh_quote(&iso_label(r)),
        fr = b(fr),
        auto = b(i.mode == InstallerMode::Automatic),
        ask_user = b(i.ask_user),
        ask_locale = b(i.ask_locale),
        ask_network = b(i.ask_network),
        main_user = sh_quote(&main_user),
        host = sh_quote(&r.base.hostname),
        tz = sh_quote(&r.base.timezone),
        partuuids = b(r.disk.bootloader != Bootloader::Grub),
        encrypt = b(r.disk.encryption),
        root_type = r.base.arch.root_gpt_type(),
    )
}

fn installer_desktop(r: &Recipe) -> String {
    let elevate = match r.system.privilege {
        Privilege::Sudo => "sudo",
        Privilege::Doas => "doas",
        Privilege::Run0 => "run0",
    };
    let fr = r.base.locale.starts_with("fr");
    format!(
        "[Desktop Entry]\nType=Application\nName={}\nComment={}\nExec={elevate} {INSTALLER}\nIcon=drive-harddisk\nTerminal=true\nCategories=System;\n",
        if fr { format!("Installer {}", r.meta.name) } else { format!("Install {}", r.meta.name) },
        if fr { "Copier ce système sur un disque de ce PC" } else { "Copy this system to a disk of this PC" },
    )
}

pub fn generate(ctx: &Ctx, files: &mut Files) {
    let r = ctx.recipe;
    if !r.output.is_live() {
        return;
    }
    files.exec("mkosi.finalize", finalize(ctx));
    files.exec("build-iso.sh", build_iso(ctx));
    let fr = r.base.locale.starts_with("fr");
    let mut issue = format!("\n  {} — ", r.meta.name);
    if has_installer(r) {
        files.root_exec(INSTALLER, installer(ctx));
        files.root(INSTALLER_DESKTOP, installer_desktop(r));
        issue.push_str(if fr {
            "session live. Pour installer sur ce PC : sudo lf-install\n\n"
        } else {
            "live session. To install on this PC: sudo lf-install\n\n"
        });
    } else {
        issue.push_str(if fr {
            "session live (rien n'est conservé)\n\n"
        } else {
            "live session (nothing is kept)\n\n"
        });
    }
    files.root(LIVE_ISSUE, issue);
}
