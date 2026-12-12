# Recipe format / Format des recettes

A recipe (`*.lf.toml`) describes a whole system. Every field has a default, so a
recipe can be as short as:

```toml
[meta]
name = "my-os"

[appearance]
theme = "catppuccin"
```

The editor and `lf` only ever read and write this file. Values below show the
defaults. `lf get <recipe> [key]` prints any value as JSON; `lf set <recipe>
key=value` changes it (`list+=a,b` appends, `list-=a` removes). Keys of
free-form tables keep their dots: `lf set my.lf.toml
system.kernel.sysctl.vm.swappiness=10 system.environment.EDITOR=nvim`. The
editor's terminal accepts the same commands and prints every change made with
the mouse as the equivalent `lf set` line.

*Une recette décrit tout le système ; chaque champ a une valeur par défaut. Les
noms de champs sont en anglais, les messages de validation en français et en
anglais.*

## JSON

A recipe can also be written in JSON, with the same keys: `my-os.lf.json`
works everywhere a `.lf.toml` does (`lf build`, `lf run`, the editor's
*Open*), and saving to a `.json` name writes JSON. Like a browser's
configuration, a JSON recipe can be partial: missing keys keep their default
value. Keys that are not recipe keys (a typo, an option of another version) are
reported and ignored.

```json
{
  "$schema": "https://raw.githubusercontent.com/KAYTAY10ok/Linux-factory/main/docs/recipe.schema.json",
  "meta": { "name": "Quick Start" },
  "base": { "distro": "arch", "locale": "fr_FR.UTF-8", "keymap": "fr" },
  "packages": { "apps": ["firefox", "vscode", "obsidian"] },
  "appearance": { "windows": { "rounding": 14, "blur": true } }
}
```

- `lf import my-os.json [--theme glass-mac] [-o my-os.lf.toml]` reads a JSON
  or TOML recipe, from a file or an `https://` address, over the defaults or a
  theme (its colors, bar, dock and widgets), checks it and writes a complete
  recipe. In the editor: *File › Import a JSON / TOML recipe…*, or drop the
  file on the window.
- `lf export my-os.lf.toml --format json` prints the recipe as JSON (`-o` to
  write a file); *File › Download the recipe (.json)* in the editor. The
  *Recipe* tab edits either format.
- [`recipe.schema.json`](recipe.schema.json) (also `lf schema`) is the JSON
  Schema of every key, with its type, documentation and default: editors such
  as VS Code complete and check a recipe that names it in `"$schema"`.
  [`examples/quick-start.lf.json`](../examples/quick-start.lf.json) is a
  partial recipe to start from.

*Une recette peut aussi s'écrire en JSON, complète ou partielle : les clés
absentes gardent leur valeur par défaut. `lf import` la lit (fichier ou
adresse https://, éventuellement par-dessus un thème) et `lf export --format
json` l'écrit ; dans l'éditeur, Fichier › Importer une recette JSON / TOML.*

## `[meta]`

| Key | Default | |
| --- | --- | --- |
| `name` | `"factory-os"` | System name; also gives the image file name (`my-os.qcow2`). |
| `version`, `author`, `description` | | Free text. |
| `schema` | `1` | Format version. |

## `[base]`

| Key | Default | Values |
| --- | --- | --- |
| `distro` | `"arch"` | `arch`, `debian`, `ubuntu`, `fedora` |
| `release` | distro default | arch: `rolling` · debian: `bookworm`, `trixie`, `sid` · ubuntu: `noble`, `resolute` · fedora: `43`, `44`, `45`, `rawhide` |
| `arch` | `"x86_64"` | `x86_64`, `aarch64` (ARM with UEFI: Debian, Ubuntu, Fedora; Arch Linux is x86_64 only). Package names follow (`linux-image-arm64`, `grub-efi-arm64`…) and x86-only packages (microcode, Intel media driver, Steam, Discord, Spotify) are left out. Building on a PC of the other processor needs `qemu-user-static`. |
| `kernel` | `"default"` | `default`, `lts`, `hardened`, `zen`, `lowlatency` (depending on the distribution) |
| `hostname` | `"factory"` | |
| `locale`, `keymap`, `timezone` | `fr_FR.UTF-8`, `fr`, `Europe/Paris` | |
| `microcode` | `true` | Intel/AMD CPU microcode |

## `[[users]]`

| Key | Default | |
| --- | --- | --- |
| `name` | `"user"` | Login |
| `full_name` | `""` | |
| `password` | — | Plain password: **hashed before saving**, never written in clear. Empty means `factory`. |
| `password_hash` | — | SHA-512 crypt hash (`$6$…`), takes precedence. |
| `admin` | `true` | Member of `wheel` / `sudo` |
| `autologin` | `false` | |

## `[disk]`

The image is a GPT disk laid out by systemd-repart: ESP, root, then an optional
swap partition and an optional `/home`. `lf stack` and the editor's partition
bar show the result.

| Key | Default | |
| --- | --- | --- |
| `size_gb` | `24` | Image size, at least: the root partition grows past it when the system does not fit, and fills the real disk on first boot |
| `filesystem` | `"btrfs"` | `btrfs`, `ext4`, `xfs` |
| `subvolumes` | `["/home", "/var/log", "/var/cache"]` | Btrfs subvolumes created next to `@` |
| `mount_options` | `""` | Root mount options; empty = `compress=zstd:1,noatime` (Btrfs) or `noatime` |
| `snapshots` | `true` | snapper (Btrfs only) |
| `encryption` | `false` | LUKS2 on root and `/home`. VM and persistent stick: encrypted at build time (`lf build` asks the passphrase); ISO: the installer encrypts the disk it writes. Unlocked at boot by systemd-cryptsetup |
| `esp_size_mb` | `1024` | EFI system partition, 256–4096 |
| `home_partition`, `home_size_gb` | `false`, `8` | Separate `/home` partition |
| `swap`, `swap_size_gb` | `"zram"`, `4` | `zram`, `file` (created on first boot), `partition`, `none` |
| `bootloader` | `"systemd-boot"` | `systemd-boot`, `grub` |
| `secure_boot` | `false` | Sign the boot loader and kernels with your own keys (`~/LinuxFactory/secureboot`, created once). systemd-boot enrolls them by itself in a VM, and offers it from its menu on a PC whose firmware is in Setup Mode |

## `[system]`

The architecture of the image below the desktop. Every key is optional.
*L'architecture du système sous le bureau : noyau, démarrage, réseau, audio,
services… tout est modifiable ici, dans l'éditeur ou avec `lf set`.*

```toml
[system]
privilege = "sudo"          # sudo, doas, run0 (systemd ≥ 256)
ntp = true                  # systemd-timesyncd (chrony on Fedora)
oomd = true                 # systemd-oomd

[system.kernel]
initramfs = "auto"          # auto, mkinitcpio, dracut, booster, initramfs-tools
cmdline = ["nowatchdog"]    # added to the kernel command line
modules = ["i2c-dev"]       # /etc/modules-load.d
blacklist = ["pcspkr"]      # /etc/modprobe.d (blacklist + install /bin/false)

[system.kernel.sysctl]      # /etc/sysctl.d/99-linux-factory.conf (wins over the hardening profile)
"vm.swappiness" = "10"

[system.boot]
timeout = 3                 # boot menu, seconds

[system.network]
manager = "networkmanager"  # networkmanager, networkd, none
wifi = "wpa_supplicant"     # wpa_supplicant, iwd, none
ipv6 = true
hosts = ["192.168.1.10 nas nas.lan"]   # appended to /etc/hosts

[system.audio]
server = "pipewire"         # pipewire, pulseaudio, none
low_latency = false         # PipeWire quantum 64
bluetooth = true            # BlueZ + applet

[system.graphics]
drivers = ["amd", "intel", "vm"]       # amd, intel, nvidia, vm

[system.services]           # on top of what the components enable
enable = ["sshd.service"]
disable = []
mask = []

[system.journal]
persistent = true
max_use_mb = 256

[system.environment]        # environment.d, profile.d and Hyprland `env`
EDITOR = "nvim"

[system.package_manager]
parallel_downloads = 5      # pacman / dnf, 1–20
nonfree = true              # Debian contrib/non-free(-firmware), Ubuntu restricted/multiverse, Fedora RPM Fusion
multilib = false            # Arch only
aur_helper = "none"         # Arch only: none, paru, yay
```

Validation checks what each choice implies: an initramfs generator or `doas`
missing on the distribution, `run0` on Debian 12 / Ubuntu 24.04, NVIDIA without
non-free repositories, a critical unit masked, unsafe kernel parameters or module
names, a root partition left under 8 GB…

`lf stack <recipe>` prints the resulting architecture layer by layer (`-v` adds
packages, units and files for each component; `--json` for scripts).

## `[desktop]`

| Key | Default | Values |
| --- | --- | --- |
| `environment` | `hyprland` | `hyprland`, `plasma`, `gnome`, `none` |
| `display_manager` | `auto` | `auto` (greetd for Hyprland), `greetd`, `sddm`, `gdm`, `ly`, `none` |
| `terminal` | `kitty` | `kitty`, `alacritty`, `foot`, `wezterm` |
| `shell` / `prompt` | `zsh` / `starship` | `bash`, `zsh`, `fish` / `default`, `starship` |
| `launcher` | `fuzzel` | `fuzzel`, `rofi`, `wofi` |
| `notifications` | `mako` | `mako`, `swaync`, `dunst` |
| `file_manager` | `thunar` | `thunar`, `nautilus`, `dolphin`, `nemo`, `yazi` |
| `lock_screen` | `auto` | `auto`, `hyprlock`, `swaylock`, `none` |
| `idle` | | `enabled`, `lock_after_min`, `screen_off_after_min` |

## `[appearance]`

| Key | |
| --- | --- |
| `theme` | Theme preset the look came from (informative). |
| `wallpaper` | `builtin:<id>` (see `lf list wallpapers`) or a path to an image. |
| `palette_from_wallpaper` | Generate the colors from the wallpaper (pywal-like k-means). |
| `dark` | Dark or light palette. |
| `[appearance.colors]` | `background`, `surface`, `foreground`, `muted`, `accent`, `accent2`, `urgent` (`#rrggbb` or `#rrggbbaa`), optional `terminal` (16 ANSI colors, derived otherwise). |
| `[appearance.fonts]` | `ui`, `mono`, `ui_size`, `mono_size` |
| `[appearance.windows]` | `layout` (`dwindle`, `master`), `gaps_in`, `gaps_out`, `border_width`, `rounding` (0 = square), `border_active` (one color or a gradient list), `border_angle`, `border_inactive`, `opacity_active`, `opacity_inactive`, `blur`, `blur_size`, `blur_passes`, `shadow`, `shadow_range`, `dim_inactive`, `snap` (floating windows snap to each other and to the screen edges) |
| `[appearance.background]` | `mode` (`image`, `slideshow`, `animated`, `reactive`) and its settings: see [Live wallpapers](#live-wallpapers) |
| `[appearance.animations]` | `enabled`, `preset` (`smooth`, `snappy`, `bouncy`, `slide`, `fade`, `none`), `speed`, `window` (`popin`, `slide`, `fade`, `gnomed`), `workspace` (`slide`, `slidevert`, `fade`, `slidefade`, `slidefadevert`), `layers` (`fade`, `slide`, `popin`: bar, dock, widgets, launcher, notifications), `border_loop` + `border_loop_seconds` (the border gradient turns), `curves` and `events` (see [Effects and animations](#effects-and-animations)) |
| `[appearance.effects]` | `blur_style` (`classic`, `frost`, `prism`, `acrylic`, `aurora`, `haze`, `ripple`, `drops`, `water`, `heat_shimmer`, `fluid_jar`), `blur_speed`, `blur_intensity`, `blur_noise`, `blur_contrast`, `blur_brightness`, `blur_vibrancy`, `blur_xray`, `blur_popups`, `blur_layers` (`bar`, `dock`, `widgets`, `launcher`, `notifications`), `rounding_power` (2 round, 3–4 squircle), `shadow_color`, `shadow_offset` (`[x, y]`), `shadow_power` (1–4), `dim_strength`, `glow`, `glow_range`, `glow_color`, `wobble`, `wobble_intensity`, `motion_blur` |
| `[appearance.icons]` | `icon_theme`, `gtk_theme`, `cursor_theme`, `cursor_size` |
| `[appearance.terminal]` | `opacity`, `padding`, `fastfetch_logo` (`distro`, `small`, `image`, `text`, `none`), `fastfetch_style` (`classic`, `icons`, `tree`, `boxed`, `minimal`), `fastfetch_image`, `fastfetch_text` (the word drawn in outlined letters by the `text` logo, up to 16 letters; empty = the distro name), `fetch_on_open` |
| `[appearance.lock]` | `layout` (`classic`: a clock and a password field; `dashboard`: one glass card with weather, the time, an avatar, the password field, CPU / memory / disk and notifications), `blur`, `brightness`, `avatar` (a picture for the dashboard) |
| `[appearance.boot]` | `plymouth`, `plymouth_theme`, `quiet` |

### Live wallpapers

`[appearance.background]` sets how the wallpaper moves. `wallpaper` stays the
still image: the first image of a slideshow, the image under a scene or the
sound-reactive effects, and the one shown at once while the motion starts.

```toml
[appearance.background]
mode = "slideshow"          # image, slideshow, animated, reactive
slides = ["builtin:nord", "/home/me/Pictures/peaks.jpg"]   # after the wallpaper
interval_min = 10           # minutes per image (1–1440)
shuffle = false
transition = "fade"         # fade, slide, zoom, none
transition_ms = 900

# mode = "animated": a built-in scene, drawn in the theme's colors…
scene = "aurora"            # aurora, waves, particles, gradient, orbs
# …or a looped, muted video or GIF (MP4, WebM, MKV, MOV), copied into the image
video = ""
speed = 1.0                 # 0.05–10

# mode = "reactive": effects over the wallpaper that follow the sound (cava, PipeWire)
reactive = "bars"           # bars, wave, pulse, glow
sensitivity = 1.0           # 0.1–5

fps = 30                    # scenes and reactive effects (5–144); fewer saves battery
pause_fullscreen = true     # freeze while a window is fullscreen
```

The motion runs in Quickshell on Hyprland's background layer, so it needs
Hyprland and a distribution that packages Quickshell: Arch or Fedora. On
Debian and Ubuntu a slideshow still changes images (with swaybg, without a
transition), and animated or reactive wallpapers fall back to the still image;
`lf validate` says so.

### Effects and animations

The preset (`preset`, `speed`, `window`, `workspace`, `layers`) sets every
animation. `events` then sets some of them by hand, with your own `curves`:

```toml
[appearance.animations]
preset = "smooth"
border_loop = true          # needs a gradient: border_active = ["#ff4fd8", "#4fd8ff"]
border_loop_seconds = 5

[[appearance.animations.curves]]
name = "jelly"              # letters, digits and _
kind = "spring"             # spring: mass, stiffness, damping · bezier: points
mass = 1.0
stiffness = 170.0
damping = 13.0
points = [0.34, 1.56, 0.64, 1.0]   # used by Hyprland 0.53, which has no springs

[[appearance.animations.events]]
leaf = "windowsIn"          # windowsIn, windowsOut, windowsMove, fadeIn, fadeOut, fadeSwitch,
                            # fadeShadow, fadeDim, border, borderangle, workspaces, workspacesIn,
                            # workspacesOut, specialWorkspace, layersIn, layersOut,
                            # fadeLayersIn, fadeLayersOut, zoomFactor
enabled = true
duration_ms = 480
curve = "jelly"             # yours, or lfEase, linear, easeOutQuint, easeInOutCubic,
                            # easeOutBack, easeOutExpo, snappy, spring
style = "popin 70%"         # windows: slide [side], popin [N%], gnomed
                            # layers: slide [side], popin [N%], fade
                            # workspaces: slide, slidevert, fade, slidefade [N%], slidefadevert [N%]
                            # borderangle: loop, once

[appearance.effects]
blur_style = "aurora"
glow = true
wobble = true
motion_blur = true
rounding_power = 4.0
```

Hyprland changed its configuration language: 0.53 and 0.54 read
`hyprland.conf`, 0.55 and later read `hyprland.lua`. Linux Factory writes both
from the recipe, so the same recipe works with the Hyprland of every
distribution: 0.57 on Arch and Fedora (COPR) and Debian sid, 0.55 on Debian 13
(backports), 0.53 on Ubuntu 26.04. Effects a version does not have are left
out, and `lf validate` says which: blur styles, wobbly windows and motion blur
need 0.57, glow and springs 0.55.

## `[bar]`

`enabled`, `engine` (`waybar`, `quickshell`), `position` (`top`, `bottom`,
`left`, `right`: Quickshell stacks the modules in a column on the sides),
`style` (`pills`, `solid`, `floating`, `minimal`, `islands`: one floating pill
per group, `frame`: the bar goes on as a thin border around the screen with
rounded inner corners, Quickshell only), `height` (the width of a side bar),
`margin`, `frame` (the border thickness of the `frame` style), `opacity`,
`texture` (a pattern over the bar's background: `none`, `grain`, `paper`,
`scanlines`, `dots`, `lines`, `grid`; on the islands or the pills, on the
frame), `texture_strength` (0–1, `0.3`), `left` / `center` / `right` (module
lists), `weather_city`, `clock_24h`.

Modules: `launcher`, `workspaces`, `window-title`, `media`, `clock`, `date`,
`weather`, `cpu`, `memory`, `temperature`, `disk`, `network`, `bluetooth`,
`volume`, `battery`, `backlight`, `tray`, `notifications`, `keyboard-layout`,
`idle-inhibitor`, `power`.

## `[dock]`

`enabled`, `position` (`bottom`, `left`, `right`), `icon_size`, `autohide`,
`apps` (app ids, plus `files`, `browser`, `terminal`). Requires Quickshell.

## `[[widgets]]`

```toml
[[widgets]]
kind = "clock"        # clock, weather, music, sysmon, calendar, visualizer, notes, quote,
                      # image, launcher, battery, sysinfo, workspaces, profile, activity
x = 0.02              # position and size as fractions of the screen
y = 0.07
w = 0.13
h = 0.15
style = "glass"       # glass, solid, transparent

[widgets.options]     # every setting is optional
layout = "analog"
seconds = true
accent = "#ff6ac1"
```

Widgets are drawn by Quickshell on the background layer (Arch and Fedora).
Settings may be written as text, booleans, numbers or lists (`metrics =
["cpu", "mem"]` is the same as `metrics = "cpu,mem"`); an empty or missing
setting takes its default, and an empty default means "the theme's".
`lf validate` reports unknown settings (warning) and values out of range
(error); `lf list widgets` prints this table.

Pictures (`image.path`, `profile.avatar`) are copied into the system, under
`/usr/share/linux-factory/widgets/`. A theme exported to the gallery keeps
built-in pictures only, and a shared theme's widget settings are checked on
import.

`font` takes any installed family: Inter, JetBrainsMono Nerd Font, Noto Sans,
Noto Serif and Noto Sans Mono come with the desktop. Noto Sans CJK JP and Noto
Serif CJK JP are added to the image when a widget uses them, or shows Chinese,
Japanese or Korean text (handy with `vertical = true`).

Textures (`texture` on every card, and on the bar) are small tiles drawn by
Linux Factory itself: `grain` (film grain), `paper` (blotches and fibers),
`scanlines` (a screen's lines), `dots` (halftone), `lines` (diagonal hatching)
and `grid` (graph paper). The last four take the card's text color. Waybar
gets the tile already faded and tinted, as `~/.config/waybar/textures/`.

**`activity`**

A grid of contributions a day, one column a week, like a forge profile. The
`git` source counts the commits of the git repositories found under `folder`
(4 levels deep, hidden folders and `node_modules` skipped), by `author` (empty:
`git config user.email`); the `github` source reads a public profile's
calendar. Darker cells mean more contributions, in the accent color.

| Setting | Values | Default | |
|---|---|---|---|
| `source` | `git`, `github` | `git` | Source |
| `user` | text | — | GitHub account — GitHub source: the account name, public. |
| `folder` | text | `~` | Repositories folder — Git source: searched 4 levels deep. |
| `author` | text | — | Commit author — Git source. Empty: the git config email. |
| `weeks` | 4–53 | `18` | Weeks |
| `shape` | `square`, `round` | `square` | Cell shape |
| `title` | text | — | Title |
| `summary` | true/false | `true` | Total |
| `legend` | true/false | `false` | Legend |
| `refresh_min` | 5–720 | `30` | Refresh (min) |

**`battery`**

| Setting | Values | Default | |
|---|---|---|---|
| `layout` | `ring`, `bar`, `text` | `ring` | Layout |
| `time` | true/false | `true` | Time left |

**`calendar`**

| Setting | Values | Default | |
|---|---|---|---|
| `layout` | `month`, `week` | `month` | Layout — Week: the 7 days in a strip, today highlighted. |
| `first_day` | `monday`, `sunday` | `monday` | First day |
| `header` | true/false | `true` | Month and year |
| `weekends` | true/false | `true` | Colored weekends |
| `week_numbers` | true/false | `false` | Week numbers |

**`clock`**

| Setting | Values | Default | |
|---|---|---|---|
| `layout` | `digital`, `stacked`, `analog`, `minimal`, `greeting`, `pixel`, `date`, `segments` | `digital` | Layout — `segments`: seven-segment digits, hours, minutes and seconds apart. |
| `seconds` | true/false | `false` | Seconds |
| `hours` | `bar`, `24`, `12` | `bar` | Hour format |
| `date` | true/false | `true` | Date |
| `date_format` | text | `dddd d MMMM` | Date format — Qt codes: d, dd, ddd, dddd, M, MM, MMM, MMMM, yy, yyyy. |
| `name` | text | — | Name — Greeting layout. Empty: the account's. |

**`image`**

| Setting | Values | Default | |
|---|---|---|---|
| `path` | `builtin:<id>` or a path | — | Image |
| `fit` | `cover`, `contain`, `stretch` | `cover` | Fit |
| `circle` | true/false | `false` | Circle |

**`launcher`**

| Setting | Values | Default | |
|---|---|---|---|
| `apps` | app ids, plus `terminal`, `browser`, `files` | `terminal,browser,files` | Applications |
| `columns` | 1–10 | `3` | Columns |
| `icon_size` | 16–128 | `44` | Icon size |
| `labels` | true/false | `true` | Names |

**`music`**

| Setting | Values | Default | |
|---|---|---|---|
| `layout` | `row`, `card` | `row` | Layout |
| `player` | text | — | Preferred player — spotify, firefox, mpv… Empty: whichever plays. |
| `art` | true/false | `true` | Cover art |
| `art_shape` | `square`, `round`, `vinyl` | `square` | Cover shape — Vinyl: a record that spins while playing. |
| `controls` | true/false | `true` | Playback buttons |
| `progress` | true/false | `true` | Progress |

**`notes`**

| Setting | Values | Default | |
|---|---|---|---|
| `title` | text | — | Title |
| `text` | text (several lines) | — | Text |
| `align` | `left`, `center`, `right` | `left` | Alignment |
| `mono` | true/false | `false` | Monospace font |
| `vertical` | true/false | `false` | Vertical writing — Letters top to bottom, a column per line. |

**`profile`**

| Setting | Values | Default | |
|---|---|---|---|
| `avatar` | `builtin:<id>` or a path | — | Picture — Empty: the initials. |
| `name` | text | — | Shown name — Empty: the account's. |
| `subtitle` | `greeting`, `uptime`, `host`, `none` | `greeting` | Subtitle |
| `buttons` | true/false | `true` | Buttons — Lock the session and power off. |

**`quote`**

| Setting | Values | Default | |
|---|---|---|---|
| `text` | text (several lines) | — | Quote |
| `author` | text | — | Author |
| `more` | text (several lines) | — | More quotes — One per line, “text — author”: they take turns. |
| `every_min` | 1–1440 | `60` | Rotate (min) |
| `align` | `left`, `center`, `right` | `left` | Alignment |
| `vertical` | true/false | `false` | Vertical writing — Letters top to bottom, a column per line. |

**`sysinfo`**

| Setting | Values | Default | |
|---|---|---|---|
| `lines` | list of `os`, `kernel`, `uptime`, `packages`, `desktop`, `shell`, `host`, `user` | `os,kernel,uptime,packages` | Lines |
| `logo` | true/false | `true` | Logo |

**`sysmon`**

| Setting | Values | Default | |
|---|---|---|---|
| `metrics` | list of `cpu`, `mem`, `swap`, `disk`, `temp` | `cpu,mem` | Metrics |
| `layout` | `bars`, `rings`, `text`, `tiles`, `graph` | `bars` | Layout |
| `interval` | 1–30 | `2` | Refresh (s) |
| `disk` | text | `/` | Measured disk — A mount point: /, /home… |

**`visualizer`**

| Setting | Values | Default | |
|---|---|---|---|
| `style` | `bars`, `mirror`, `wave`, `dots`, `steps` | `bars` | Style |
| `symmetric` | true/false | `false` | Symmetric — Bass in the middle, treble at the edges. |
| `bars` | 8–96 | `24` | Number of bars |
| `gap` | 0–12 | `3` | Spacing |
| `sensitivity` | 0.2–3 | `1` | Sensitivity |

**`weather`**

| Setting | Values | Default | |
|---|---|---|---|
| `city` | text | — | City — Empty: found from the IP address. |
| `units` | `metric`, `imperial` | `metric` | Units |
| `details` | true/false | `false` | Humidity and wind |
| `place` | true/false | `true` | City name |
| `refresh_min` | 5–180 | `15` | Refresh (min) |

**`workspaces`**

| Setting | Values | Default | |
|---|---|---|---|
| `style` | `numbers`, `dots`, `pills` | `numbers` | Style |
| `count` | 1–10 | `5` | Count |
| `vertical` | true/false | `false` | Vertical |

**Every widget (its card)**

| Setting | Values | Default | |
|---|---|---|---|
| `radius` | 0–60 | — | Corner radius — Empty: the windows' one. |
| `opacity` | 0–1 | — | Background opacity — Glass style only. Empty: from the blur setting. |
| `accent` | `#rrggbb` | — | Accent color — Empty: the theme's. |
| `padding` | 0–48 | `14` | Padding |
| `text_scale` | 0.5–3 | `1` | Text size |
| `font` | a font family | — | Font — Empty: the theme's. |
| `color` | `#rrggbb` | — | Text color — Empty: the theme's. |
| `border` | true/false | `true` | Border |
| `shadow` | true/false | `false` | Drop shadow |
| `texture` | `none`, `grain`, `paper`, `scanlines`, `dots`, `lines`, `grid` | `none` | Texture — A pattern over the card's background (not with the transparent style). |
| `texture_strength` | 0–1 | `0.35` | Texture strength |

## `[[startup]]`

Windows opened at login (the "rice" scene):

```toml
[[startup]]
command = "btop"
terminal = true       # run inside the configured terminal
keep_shell = true     # keep a shell open when the program exits
workspace = 1
placement = "tile"    # tile, float
x = 0.25              # float only, fractions of the screen
y = 0.2
w = 0.5
h = 0.6
```

## `[keybinds]`

`modifier` (`SUPER`), `keyboard_layout` (defaults to `base.keymap`), and
`custom` entries `{ keys = "SUPER, B", action = "exec, firefox" }` in Hyprland
syntax (`$mod` is the modifier). A custom keybinding on the keys of a default
one replaces it.

Actions are written in the classic syntax and translated for `hyprland.lua`:
`exec`, `killactive`, `exit`, `togglefloating`, `fullscreen`, `pseudo`,
`togglesplit`, `movefocus`, `movewindow`, `workspace`, `movetoworkspace`,
`togglespecialworkspace`. Other dispatchers only go into `hyprland.conf`
(Hyprland 0.53/0.54); for 0.55 and later, write the action in Lua instead
(`action = "hl.dsp.window.pin()"`), which only goes into `hyprland.lua`.
`lf validate` warns about both.

## `[packages]`

| Key | |
| --- | --- |
| `packs` | Pack ids (`lf list packs`). |
| `apps` | App ids (`lf list apps --distro <d>` shows where each comes from). |
| `extra` | Native packages per distribution: `extra = { arch = ["htop"], debian = ["htop"] }` |
| `flatpak`, `pipx` | Extra Flatpak ids / pipx packages. |
| `enable_flathub` | Add Flathub (default `true`). |

## `[security]`

| Key | |
| --- | --- |
| `profile` | `standard`, `hardened`, `paranoid`, `custom` — a profile sets the options below. |
| `[security.firewall]` | `backend` (`nftables`, `ufw`, `firewalld`, `none`), `allow_incoming` (ports) |
| `[security.dns]` | `provider` (`system`, `cloudflare`, `cloudflare-family`, `quad9`, `google`, `adguard`, `mullvad`, `nextdns`, `custom`), `protocol` (`plain`, `dot`, `doh`), `dnssec` (`no`, `allow-downgrade`, `yes`), `servers` (custom), `nextdns_id` |
| toggles | `apparmor`, `fail2ban`, `mac_randomization`, `kernel_hardening`, `usbguard`, `firejail`, `auto_updates`, `ssh_server`, `wireguard`, `tor` |

## `[installer]`, `[output]`, `[extras]`

```toml
[output]
target = "iso"              # vm, iso, usb, install (another disk of this PC)
image_format = "qcow2"      # vm only: qcow2, raw, vmdk, vdi

[output.vm]                 # test VM (also used to boot an ISO)
memory_mb = 4096
cpus = 4
gl = true

[output.iso]                # live media (target iso, or usb with mode = "live")
label = ""                  # volume label, A–Z 0–9 _ (empty = from meta.name)
ram_entry = true            # extra boot entry that copies everything to RAM

[output.usb]
mode = "persistent"         # persistent (the whole system on the stick) or live (the ISO)
grow = true                 # persistent: grow the last partition to fill the stick on first boot

[output.install]            # target install: `lf install`, or "Install on this PC…"
boot_entry = "next"         # UEFI entry: next (start it once, this system stays the default), first, none

[installer]                 # lf-install, on live media
enabled = true              # put the installer and the compressed disk image on the ISO
mode = "guided"             # guided, automatic (single disk picked without asking)
ask_disk = true
ask_network = true          # copy the Wi-Fi set up in live
ask_user = true             # hostname and password
ask_locale = true           # time zone
```

- **vm** → `mkosi.output/<id>.<format>`, started with `lf run`.
- **iso** → `mkosi.output/<id>.iso`: a hybrid UEFI ISO (El Torito + GPT,
  systemd-boot) that boots from a DVD, a USB stick, Ventoy or a VM. Entries:
  live, live in RAM, safe graphics (`nomodeset`). With the installer, the disk
  image goes in `install/system.raw.zst`; `lf-install` writes it to the
  chosen disk (typed confirmation), fixes the GPT, gives new UUIDs, grows the
  last partition and applies hostname, password and time zone. UEFI only.
- **usb** → `persistent`: `mkosi.output/<id>.raw`, written as is (`lf usb write`);
  `live`: the ISO above. A persistent stick must be at least `disk.size_gb`.
- **install** → `mkosi.output/<id>.raw`, written to another disk of this PC
  (`lf install <recipe> <disk>`, or *Install on this PC…* in the editor). The
  running system's disk, mounted disks and an image built for another processor
  are refused; the backup GPT moves to the end of the disk, a UEFI entry is
  added as asked, and the system grows to fill the disk on first boot.
- The installer always erases the whole target disk: dual boot is not handled.
- Low-layer settings have risk levels and quick options: see `lf stack -v`
  and the editor's Architecture tab. `lf set` warns about risky values
  (`mitigations=off`, `base.arch=aarch64`, NVIDIA…).
- `[[dotfiles]]`: files copied into the home folder of every new user
  (`/etc/skel`), over the generated configuration. `lf dotfiles import` (or
  *Import my dotfiles…* in the editor) fills them from your own home folder;
  private files (keys, tokens, history, caches) are never read.

  ```toml
  [[dotfiles]]
  path = ".config/kitty/kitty.conf"   # relative to the home folder
  text = "font_size 12\n"             # or base64 = "…" for a binary file
  executable = false
  ```
- `extras`: `factory_tool` (install the recipe and the `lf-info` helper in the
  system), `firstboot_commands` (run once as root at the end of the first boot).
