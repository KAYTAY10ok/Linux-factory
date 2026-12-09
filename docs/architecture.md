# Architecture

```
crates/lf-core      engine: recipe, catalog, validation, resolution, generators, build, VM, USB, JSON API
crates/lf-cli       `lf`: wizard, script mode, build/run, local HTTP server
app/                Svelte 5 editor (web) + app/src-tauri (Tauri 2 desktop shell)
catalog/            distributions, apps, packs, themes, wallpapers (embedded at compile time)
builder/Dockerfile  container used to run mkosi (and assemble ISOs) on Windows/macOS
```

## Pipeline

1. **Recipe** (`recipe.rs`) — the serde model of `*.lf.toml`. `normalize()`
   clamps values and fixes ids.
2. **Catalog** (`catalog.rs`) — TOML files embedded in the binary. Each app
   declares a source per distribution: a package list, or `flatpak`, `pipx`,
   `script`, `aur:<pkg>`, `copr:<owner/project>:<pkg>`,
   `backports:<pkgs>`, `none`. Missing entries fall back to `all`, then Flatpak.
   A distribution's `[distros.<id>.aarch64]` table renames and drops packages
   for ARM; apps marked `x86_only` are skipped there.
3. **Validation** (`validate.rs`) — bilingual errors, warnings and infos (for
   example Hyprland unavailable on Debian 12, Quickshell missing on Debian/Ubuntu,
   AppArmor vs SELinux on Fedora).
4. **Resolution** (`resolve.rs`) — chooses components (display manager, lock
   screen, bar engine fallback) and groups every package by install method.
5. **Generation** (`gen/`) — produces a [mkosi](https://github.com/systemd/mkosi)
   project:
   - `mkosi.conf` (distribution, packages, boot), `mkosi.repart/` (ESP, root,
     optional swap and `/home`),
     `mkosi.postinst.chroot` (users, locales, services), `mkosi.sandbox/`
     (Debian backports during the build);
   - `mkosi.extra/` copied into the image: `/etc` (firewall, DNS, sysctl,
     greetd, NetworkManager…), `/usr/share/backgrounds/linux-factory`,
     `/usr/local/lib/linux-factory` (first-boot script, helpers) and
     `/etc/skel` (Hyprland, Waybar or Quickshell QML, terminal, shell,
     Starship, fastfetch, btop, cava, GTK, notifications, launcher).
   Wallpapers are rasterized with resvg; palettes come from k-means on the
   wallpaper pixels.
   For live media (`gen/live.rs`), the post-install script also builds a
   dracut `dmsquash-live` initramfs and copies the kernel and systemd-boot;
   `mkosi.finalize` makes `LiveOS/squashfs.img` from the image tree (without
   the installer), and `build-iso.sh` assembles the hybrid ISO with xorriso:
   El Torito UEFI pointing at an appended FAT ESP (systemd-boot + loader
   entries), GPT for USB. With the installer, the raw disk is compressed into
   `install/system.raw.zst` and `lf-install` (bash) is added to the live system.
   Boot file names and the root partition type follow `base.arch`
   (`BOOTX64.EFI` or `BOOTAA64.EFI`; on ARM a gzip-compressed kernel is
   unpacked so that systemd-boot can start it).
   Imported dotfiles (`[[dotfiles]]`) are written to `/etc/skel` last, over the
   generated files.
6. **Build** (`build.rs`) — runs mkosi natively (Linux, with sudo or pkexec)
   or in the `linux-factory-builder` container (Docker/Podman, privileged, with
   a persistent package cache volume), then converts the raw disk with
   `qemu-img`; for an ISO it runs `build-iso.sh` (natively when xorriso, mtools,
   dosfstools and zstd are there, else in the container).
7. **First boot** — `linux-factory-firstboot.service` installs what needs the
   network (Flatpak, pipx, AUR through a temporary build user, COPR, vendor
   scripts), enables the firewall and snapshots, then disables itself.
   Building for the other processor needs QEMU user emulation (binfmt_misc),
   checked before the build (`build::check_arch`).
8. **VM** (`vm.rs`) — QEMU with UEFI firmware (OVMF/edk2, or AAVMF on the ARM
   `virt` machine), KVM/HVF/WHPX acceleration when the image matches the
   host's processor, else emulation; virtio GPU with OpenGL for Hyprland. An
   ISO boots as a CD-ROM with a blank 64 GB disk to try the installer.
9. **USB** (`usb.rs`) — lists disks (`lsblk`, `diskutil`, PowerShell
   `Get-Disk`), refuses the system disk, internal disks, read-only media and
   sticks smaller than the image, and needs the device name typed again. The
   engine checks everything again against a fresh listing right before
   writing: `dd` with sudo or pkexec (Linux), `diskutil` + `dd` with sudo or
   an administrator prompt (macOS), diskpart + a raw write through an elevated
   PowerShell (Windows, partition table written last).
   The same module installs on another disk of this PC (`Purpose::Install`):
   internal disks are allowed, the running system's disk and mounted disks are
   not, the image must match the PC's processor (read from the root partition
   type in its GPT), the backup GPT is moved to the end of the disk and a UEFI
   entry is added with `efibootmgr` (Linux).
10. **Themes and dotfiles** — `gallery.rs`: the user's theme library
   (`~/LinuxFactory/themes`), export of a recipe's look, import from a file or
   an https address, and the community index (`gallery/index.toml` in this
   repository, `LF_GALLERY_INDEX` to use another). A shared theme is checked
   before it is saved: startup commands must start with a catalog app, no image
   path, the wallpaper is built in or sits next to the theme, and the look must
   pass validation. `dotfiles.rs`: scans the home folder for the configuration
   of known apps (private files are never read), with size limits, and turns it
   into `[[dotfiles]]` entries.

## The system as layers

`stack.rs` turns a rendered recipe into the architecture of the image, from the
top to the bottom: applications, graphical session, users and access, systemd
services, Linux kernel, boot, storage, hardware. Each component (bootloader,
initramfs, network stack, compositor, firewall…) lists the recipe keys that
drive it, the packages it installs, the units it enables and the files it
writes, so both front ends can explain *why* something is in the image.
`lf stack` prints it; the editor draws it as its architecture diagram.

Every layer has a zone (`user`, `kernel`, `boot`, `storage`, `hardware`):
the editor draws the system-call boundary between user space and the kernel,
and the firmware boundary under the hardware layer. The kernel layer is split
into subsystems (image, scheduler, virtual memory, network stack, drivers,
sysctl, security).

`knobs.rs` gives each node a **risk** (`safe` → `critical`, with what can
break and how to recover) and **quick options**: a recipe key, a kernel
parameter, a sysctl setting or a list member, each with its choices and the
risk of every value. The editor shows them inline, keeps the low zones locked
until the user has read the warning, and asks for confirmation before a high
or critical value; `lf stack -v` lists them and `lf set` prints the warning.
`validate.rs` adds matching checks (`mitigations=off`, `nomodeset` with a
desktop, `init=`/`root=` overrides, blacklisted storage or root file system
drivers, `lockdown` with NVIDIA).

`path.rs` holds the dotted-path `get` / `set` used by `lf get`, `lf set` and
the editor's terminal (`=`, `+=`, `-=`; free-form tables such as
`system.kernel.sysctl` keep dots inside their keys).

## One API for both front ends

`lf_core::api::dispatch(command, json)` serves every editor action:
`catalog`, `default_recipe`, `apply_theme`, `validate`, `render_preview`,
`palette_from_wallpaper`, `wallpaper_image`, `save_recipe`, `load_recipe`,
`stack`, `get`, `set`, `build_start`, `build_status`, `vm_start`, `usb_devices`,
`usb_image`, `usb_write_start` (polled with `build_status`)…

- In the desktop app it is a Tauri command (`invoke('api', …)`), in-process.
- In a browser, `lf serve` exposes it as `POST /api/<command>` on
  `127.0.0.1` and refuses requests from other origins.

The editor keeps the recipe as reactive state; each change re-renders a preview
(the same generators as a real build, minus the wallpaper rasterization) to
refresh issues, generated files, the architecture and the wallpaper palette.

## Editor layout

A workbench in the spirit of code editors and creative suites
(`app/src/components/shell`):

- menu bar and options bar (base distribution, release, target, kernel,
  session, theme, checks, build);
- activity bar and side bar: system explorer (every section and component),
  desktop layers, library (themes, wallpapers, widgets, bar modules), resolved
  packages, generated files;
- editor tabs: architecture (`arch/`: a user mode / kernel mode diagram,
  an isometric 3D stack or a list, sharing one detail panel), live desktop
  (`canvas/`), the
  recipe as editable TOML and any generated file (`code/`);
- inspector with the properties of the selected section (`panels/`);
- bottom panel: problems, build output and a terminal that runs `lf`
  commands on the open recipe (`lib/console.ts`) — changes made with the
  mouse are echoed there as `lf set` lines;
- status bar and command palette (`Ctrl+Shift+P`).

## Secrets

Plain passwords exist only in memory. They are replaced by SHA-512 crypt hashes
when a recipe is saved, exported or autosaved, and only hashes reach the image
(`chpasswd -e`). Root is locked.

## Adding things

- **An app**: add `[apps.<id>]` to `catalog/apps.toml` (name, category,
  description, sources). Tests check that every pack references known apps and
  every source keyword is valid.
- **A theme**: add `catalog/themes/<id>.toml` (copy an existing one) and list it
  in `embedded_themes!` in `catalog.rs`. Tests render every theme on every
  distribution.
- **A wallpaper**: add an SVG to `catalog/wallpapers/` and to
  `embedded_wallpapers!`.
- **A community theme**: add its file to `gallery/themes/` and an entry to
  `gallery/index.toml` (see [gallery/README.md](../gallery/README.md)). A test
  checks that every gallery theme passes the import checks.

## Continuous integration and releases

- `ci.yml`, on every push and pull request: formatting, clippy and tests on
  Linux, macOS and Windows; the Svelte editor and the Tauri app; every example
  rendered for every target and distribution, with ShellCheck on every
  generated script.
- `image.yml`, when the generators or the builder change, on `main` and every
  week: a real mkosi build of the ISO for each distribution (and LUKS2, Secure
  Boot and ARM variants), booted live in a UEFI VM, installed on a blank disk
  with `lf-install`, then booted again (`.github/scripts/image-test.sh`).
- `release.yml`, on a `vX.Y.Z` tag: checks that `Cargo.toml`,
  `tauri.conf.json`, `package.json` and the tag agree; builds `lf` (static on
  Linux) with the web editor beside it in `web/`, and the desktop app (`.deb`,
  `.rpm`, `.AppImage`, universal `.dmg`, `.msi`, NSIS installer); then
  publishes them with `SHA256SUMS.txt` and the tag's section of
  [CHANGELOG.md](../CHANGELOG.md) as the release notes. A pull request that
  touches the workflow builds everything without publishing.

To release: bump the version in those three files, add its section to
`CHANGELOG.md`, merge, then push the tag `vX.Y.Z` on `main`.
