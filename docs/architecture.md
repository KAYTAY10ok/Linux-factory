# Architecture

```
crates/lf-core      engine: recipe, catalog, validation, resolution, generators, build, VM, JSON API
crates/lf-cli       `lf`: wizard, script mode, build/run, local HTTP server
app/                Svelte 5 editor (web) + app/src-tauri (Tauri 2 desktop shell)
catalog/            distributions, apps, packs, themes, wallpapers (embedded at compile time)
builder/Dockerfile  container used to run mkosi on Windows/macOS
```

## Pipeline

1. **Recipe** (`recipe.rs`) — the serde model of `*.lf.toml`. `normalize()`
   clamps values and fixes ids.
2. **Catalog** (`catalog.rs`) — TOML files embedded in the binary. Each app
   declares a source per distribution: a package list, or `flatpak`, `pipx`,
   `script`, `aur:<pkg>`, `copr:<owner/project>:<pkg>`,
   `backports:<pkgs>`, `none`. Missing entries fall back to `all`, then Flatpak.
3. **Validation** (`validate.rs`) — bilingual errors, warnings and infos (for
   example Hyprland unavailable on Debian 12, Quickshell missing on Debian/Ubuntu,
   AppArmor vs SELinux on Fedora).
4. **Resolution** (`resolve.rs`) — chooses components (display manager, lock
   screen, bar engine fallback) and groups every package by install method.
5. **Generation** (`gen/`) — produces a [mkosi](https://github.com/systemd/mkosi)
   project:
   - `mkosi.conf` (distribution, packages, boot), `mkosi.repart/` (ESP + root),
     `mkosi.postinst.chroot` (users, locales, services), `mkosi.sandbox/`
     (Debian backports during the build);
   - `mkosi.extra/` copied into the image: `/etc` (firewall, DNS, sysctl,
     greetd, NetworkManager…), `/usr/share/backgrounds/linux-factory`,
     `/usr/local/lib/linux-factory` (first-boot script, helpers) and
     `/etc/skel` (Hyprland, Waybar or Quickshell QML, terminal, shell,
     Starship, fastfetch, btop, cava, GTK, notifications, launcher).
   Wallpapers are rasterized with resvg; palettes come from k-means on the
   wallpaper pixels.
6. **Build** (`build.rs`) — runs mkosi natively (Linux, with sudo or pkexec)
   or in the `linux-factory-builder` container (Docker/Podman, privileged, with
   a persistent package cache volume), then converts the raw disk with
   `qemu-img`.
7. **First boot** — `linux-factory-firstboot.service` installs what needs the
   network (Flatpak, pipx, AUR through a temporary build user, COPR, vendor
   scripts), enables the firewall and snapshots, then disables itself.
8. **VM** (`vm.rs`) — QEMU with UEFI firmware (OVMF/edk2), KVM/HVF/WHPX
   acceleration when available, virtio GPU with OpenGL for Hyprland.

## One API for both front ends

`lf_core::api::dispatch(command, json)` serves every editor action:
`catalog`, `default_recipe`, `apply_theme`, `validate`, `render_preview`,
`palette_from_wallpaper`, `wallpaper_image`, `save_recipe`, `load_recipe`,
`build_start`, `build_status`, `vm_start`…

- In the desktop app it is a Tauri command (`invoke('api', …)`), in-process.
- In a browser, `lf serve` exposes it as `POST /api/<command>` on
  `127.0.0.1` and refuses requests from other origins.

The editor keeps the recipe as reactive state; each change re-renders a preview
(the same generators as a real build, minus the wallpaper rasterization) to
refresh issues, generated files and the wallpaper palette.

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
