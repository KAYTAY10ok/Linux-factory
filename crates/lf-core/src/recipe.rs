//! The recipe: a complete, declarative description of a customized Linux system.
//!
//! A recipe is stored as TOML (`*.lf.toml`), edited by the GUI or the CLI wizard,
//! validated against the catalog and compiled into a build context.
//! Every field has a sensible default so partial recipes are valid.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const SCHEMA_VERSION: u32 = 1;

macro_rules! string_enum {
    ($(#[$m:meta])* $name:ident { $($variant:ident = $s:literal),+ $(,)? } default $def:ident) => {
        $(#[$m])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
        pub enum $name { $( #[serde(rename = $s)] $variant ),+ }
        impl $name {
            pub const ALL: &'static [$name] = &[$($name::$variant),+];
            pub fn as_str(&self) -> &'static str { match self { $($name::$variant => $s),+ } }
        }
        impl Default for $name { fn default() -> Self { $name::$def } }
        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str(self.as_str()) }
        }
        impl std::str::FromStr for $name {
            type Err = String;
            fn from_str(s: &str) -> Result<Self, String> {
                match s { $($s => Ok($name::$variant),)+ _ => Err(format!("unknown {}: {s}", stringify!($name))) }
            }
        }
    };
}

string_enum!(Distro { Arch = "arch", Debian = "debian", Ubuntu = "ubuntu", Fedora = "fedora" } default Arch);
string_enum!(CpuArch { X86_64 = "x86_64", Aarch64 = "aarch64" } default X86_64);
string_enum!(Kernel { Default = "default", Lts = "lts", Hardened = "hardened", Zen = "zen", Lowlatency = "lowlatency" } default Default);
string_enum!(Environment { Hyprland = "hyprland", Plasma = "plasma", Gnome = "gnome", None = "none" } default Hyprland);
string_enum!(DisplayManager { Auto = "auto", Sddm = "sddm", Gdm = "gdm", Greetd = "greetd", Ly = "ly", None = "none" } default Auto);
string_enum!(Terminal { Kitty = "kitty", Alacritty = "alacritty", Foot = "foot", Wezterm = "wezterm" } default Kitty);
string_enum!(Shell { Bash = "bash", Zsh = "zsh", Fish = "fish" } default Zsh);
string_enum!(Prompt { Default = "default", Starship = "starship" } default Starship);
string_enum!(Launcher { Fuzzel = "fuzzel", Rofi = "rofi", Wofi = "wofi" } default Fuzzel);
string_enum!(Notifications { Mako = "mako", Swaync = "swaync", Dunst = "dunst" } default Mako);
string_enum!(FileManager { Thunar = "thunar", Nautilus = "nautilus", Dolphin = "dolphin", Nemo = "nemo", Yazi = "yazi" } default Thunar);
string_enum!(LockScreen { Auto = "auto", Hyprlock = "hyprlock", Swaylock = "swaylock", None = "none" } default Auto);
string_enum!(Layout { Dwindle = "dwindle", Master = "master" } default Dwindle);
string_enum!(AnimPreset { Smooth = "smooth", Snappy = "snappy", Bouncy = "bouncy", Slide = "slide", Fade = "fade", None = "none" } default Smooth);
string_enum!(WindowAnim { Popin = "popin", Slide = "slide", Fade = "fade", Gnomed = "gnomed" } default Popin);
string_enum!(WorkspaceAnim { Slide = "slide", SlideVert = "slidevert", Fade = "fade", SlideFade = "slidefade" } default Slide);
string_enum!(FastfetchLogo { Distro = "distro", Small = "small", Image = "image", None = "none" } default Distro);
string_enum!(FastfetchStyle { Classic = "classic", Icons = "icons", Tree = "tree", Boxed = "boxed", Minimal = "minimal" } default Icons);
string_enum!(BarEngine { Waybar = "waybar", Quickshell = "quickshell" } default Waybar);
string_enum!(Edge { Top = "top", Bottom = "bottom", Left = "left", Right = "right" } default Top);
string_enum!(BarStyle { Pills = "pills", Solid = "solid", Floating = "floating", Minimal = "minimal" } default Pills);
string_enum!(BarModule {
    Launcher = "launcher", Workspaces = "workspaces", WindowTitle = "window-title", Media = "media",
    Clock = "clock", Date = "date", Weather = "weather", Cpu = "cpu", Memory = "memory",
    Temperature = "temperature", Disk = "disk", Network = "network", Bluetooth = "bluetooth",
    Volume = "volume", Battery = "battery", Backlight = "backlight", Tray = "tray",
    Notifications = "notifications", KeyboardLayout = "keyboard-layout", IdleInhibitor = "idle-inhibitor",
    Power = "power",
} default Clock);
string_enum!(WidgetKind {
    Clock = "clock", Weather = "weather", Music = "music", Sysmon = "sysmon", Calendar = "calendar",
    Visualizer = "visualizer", Notes = "notes", Quote = "quote", Image = "image",
} default Clock);
string_enum!(WidgetStyle { Glass = "glass", Solid = "solid", Transparent = "transparent" } default Glass);
string_enum!(Placement { Tile = "tile", Float = "float" } default Tile);
string_enum!(Filesystem { Ext4 = "ext4", Btrfs = "btrfs", Xfs = "xfs" } default Btrfs);
string_enum!(Bootloader { SystemdBoot = "systemd-boot", Grub = "grub", Limine = "limine" } default SystemdBoot);
string_enum!(Swap { None = "none", Zram = "zram", File = "file" } default Zram);
string_enum!(SecProfile { Standard = "standard", Hardened = "hardened", Paranoid = "paranoid", Custom = "custom" } default Standard);
string_enum!(FirewallBackend { Nftables = "nftables", Ufw = "ufw", Firewalld = "firewalld", None = "none" } default Nftables);
string_enum!(DnsProvider {
    System = "system", Cloudflare = "cloudflare", CloudflareFamily = "cloudflare-family", Quad9 = "quad9",
    Google = "google", Adguard = "adguard", Mullvad = "mullvad", Nextdns = "nextdns", Custom = "custom",
} default System);
string_enum!(DnsProtocol { Plain = "plain", Dot = "dot", Doh = "doh" } default Dot);
string_enum!(Dnssec { No = "no", AllowDowngrade = "allow-downgrade", Yes = "yes" } default AllowDowngrade);
string_enum!(OutputTarget { Vm = "vm", Iso = "iso", Usb = "usb", Install = "install" } default Vm);
string_enum!(ImageFormat { Qcow2 = "qcow2", Raw = "raw", Vmdk = "vmdk", Vdi = "vdi" } default Qcow2);
string_enum!(InstallerMode { Guided = "guided", Automatic = "automatic" } default Guided);

/// Complete recipe.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Recipe {
    pub meta: Meta,
    pub base: Base,
    pub users: Vec<User>,
    pub disk: Disk,
    pub desktop: Desktop,
    pub appearance: Appearance,
    pub bar: Bar,
    pub dock: Dock,
    pub widgets: Vec<Widget>,
    pub startup: Vec<StartupApp>,
    pub keybinds: Keybinds,
    pub packages: Packages,
    pub security: Security,
    pub installer: Installer,
    pub output: Output,
    pub extras: Extras,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Meta {
    pub schema: u32,
    pub name: String,
    pub version: String,
    pub author: String,
    pub description: String,
}
impl Default for Meta {
    fn default() -> Self {
        Meta {
            schema: SCHEMA_VERSION,
            name: "factory-os".into(),
            version: "0.1.0".into(),
            author: String::new(),
            description: String::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Base {
    pub distro: Distro,
    /// Release id from the catalog (`rolling`, `trixie`, `resolute`, `44`…). Empty = catalog default.
    pub release: String,
    pub arch: CpuArch,
    pub kernel: Kernel,
    pub hostname: String,
    pub locale: String,
    pub keymap: String,
    pub timezone: String,
    pub microcode: bool,
}
impl Default for Base {
    fn default() -> Self {
        Base {
            distro: Distro::Arch,
            release: String::new(),
            arch: CpuArch::X86_64,
            kernel: Kernel::Default,
            hostname: "factory".into(),
            locale: "fr_FR.UTF-8".into(),
            keymap: "fr".into(),
            timezone: "Europe/Paris".into(),
            microcode: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct User {
    pub name: String,
    pub full_name: String,
    /// Plain password: hashed (SHA-512 crypt) at render time, never written to the image.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub password: Option<String>,
    /// Pre-hashed password (crypt format). Takes precedence over `password`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub password_hash: Option<String>,
    pub admin: bool,
    /// Overrides `desktop.shell` for this user.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shell: Option<Shell>,
    pub autologin: bool,
}
impl Default for User {
    fn default() -> Self {
        User {
            name: "user".into(),
            full_name: String::new(),
            password: None,
            password_hash: None,
            admin: true,
            shell: None,
            autologin: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Disk {
    pub filesystem: Filesystem,
    pub encryption: bool,
    pub bootloader: Bootloader,
    pub secure_boot: bool,
    pub snapshots: bool,
    pub swap: Swap,
    pub swap_size_gb: u32,
    /// Size of the generated disk image (VM).
    pub size_gb: u32,
}
impl Default for Disk {
    fn default() -> Self {
        Disk {
            filesystem: Filesystem::Btrfs,
            encryption: false,
            bootloader: Bootloader::SystemdBoot,
            secure_boot: false,
            snapshots: true,
            swap: Swap::Zram,
            swap_size_gb: 4,
            size_gb: 24,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Desktop {
    pub environment: Environment,
    pub display_manager: DisplayManager,
    pub terminal: Terminal,
    pub shell: Shell,
    pub prompt: Prompt,
    pub launcher: Launcher,
    pub notifications: Notifications,
    pub file_manager: FileManager,
    pub lock_screen: LockScreen,
    pub idle: Idle,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Idle {
    pub enabled: bool,
    /// Minutes before locking.
    pub lock_after_min: u32,
    /// Minutes before turning screens off.
    pub screen_off_after_min: u32,
}
impl Default for Idle {
    fn default() -> Self {
        Idle { enabled: true, lock_after_min: 10, screen_off_after_min: 15 }
    }
}

/// UI palette. All colors are `#rrggbb` or `#rrggbbaa`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Palette {
    pub background: String,
    pub surface: String,
    pub foreground: String,
    pub muted: String,
    pub accent: String,
    pub accent2: String,
    pub urgent: String,
    /// 16 ANSI colors for terminals. Empty = derived from the palette.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub terminal: Vec<String>,
}
impl Default for Palette {
    fn default() -> Self {
        Palette {
            background: "#1e1e2e".into(),
            surface: "#313244".into(),
            foreground: "#cdd6f4".into(),
            muted: "#7f849c".into(),
            accent: "#cba6f7".into(),
            accent2: "#89b4fa".into(),
            urgent: "#f38ba8".into(),
            terminal: vec![],
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Fonts {
    pub ui: String,
    pub mono: String,
    pub ui_size: u32,
    pub mono_size: u32,
}
impl Default for Fonts {
    fn default() -> Self {
        Fonts { ui: "Inter".into(), mono: "JetBrainsMono Nerd Font".into(), ui_size: 11, mono_size: 11 }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WindowStyle {
    pub layout: Layout,
    pub gaps_in: u32,
    pub gaps_out: u32,
    pub border_width: u32,
    /// Corner radius in px (0 = square).
    pub rounding: u32,
    /// One color, or several for a gradient.
    pub border_active: Vec<String>,
    pub border_inactive: String,
    pub border_angle: u32,
    pub opacity_active: f32,
    pub opacity_inactive: f32,
    pub blur: bool,
    pub blur_size: u32,
    pub blur_passes: u32,
    pub shadow: bool,
    pub shadow_range: u32,
    pub dim_inactive: bool,
}
impl Default for WindowStyle {
    fn default() -> Self {
        WindowStyle {
            layout: Layout::Dwindle,
            gaps_in: 5,
            gaps_out: 12,
            border_width: 2,
            rounding: 10,
            border_active: vec!["#cba6f7".into(), "#89b4fa".into()],
            border_inactive: "#45475a".into(),
            border_angle: 45,
            opacity_active: 1.0,
            opacity_inactive: 0.92,
            blur: true,
            blur_size: 8,
            blur_passes: 2,
            shadow: true,
            shadow_range: 18,
            dim_inactive: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Animations {
    pub enabled: bool,
    pub preset: AnimPreset,
    /// Speed multiplier (1.0 = normal, 2.0 = twice as fast).
    pub speed: f32,
    pub window: WindowAnim,
    pub workspace: WorkspaceAnim,
}
impl Default for Animations {
    fn default() -> Self {
        Animations {
            enabled: true,
            preset: AnimPreset::Smooth,
            speed: 1.0,
            window: WindowAnim::Popin,
            workspace: WorkspaceAnim::Slide,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Icons {
    pub icon_theme: String,
    pub cursor_theme: String,
    pub cursor_size: u32,
    pub gtk_theme: String,
}
impl Default for Icons {
    fn default() -> Self {
        Icons {
            icon_theme: "Papirus-Dark".into(),
            cursor_theme: "breeze_cursors".into(),
            cursor_size: 24,
            gtk_theme: "Adwaita-dark".into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TerminalStyle {
    pub opacity: f32,
    pub padding: u32,
    pub fastfetch_logo: FastfetchLogo,
    pub fastfetch_style: FastfetchStyle,
    /// Image shown by fastfetch when `fastfetch_logo = "image"` (path on the build host or `builtin:<wallpaper>`).
    pub fastfetch_image: String,
    /// Run fastfetch when opening a terminal.
    pub fetch_on_open: bool,
}
impl Default for TerminalStyle {
    fn default() -> Self {
        TerminalStyle {
            opacity: 0.88,
            padding: 14,
            fastfetch_logo: FastfetchLogo::Distro,
            fastfetch_style: FastfetchStyle::Icons,
            fastfetch_image: String::new(),
            fetch_on_open: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BootStyle {
    pub plymouth: bool,
    pub plymouth_theme: String,
    pub quiet: bool,
}
impl Default for BootStyle {
    fn default() -> Self {
        BootStyle { plymouth: true, plymouth_theme: "spinner".into(), quiet: true }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Appearance {
    /// Theme preset id this appearance was derived from (informational).
    pub theme: String,
    /// `builtin:<id>` (catalog wallpaper) or a path to a PNG/JPEG/WebP/SVG file.
    pub wallpaper: String,
    /// Recompute `colors` from the wallpaper at render time.
    pub palette_from_wallpaper: bool,
    pub dark: bool,
    pub colors: Palette,
    pub fonts: Fonts,
    pub windows: WindowStyle,
    pub animations: Animations,
    pub icons: Icons,
    pub terminal: TerminalStyle,
    pub boot: BootStyle,
}
impl Default for Appearance {
    fn default() -> Self {
        Appearance {
            theme: "catppuccin".into(),
            wallpaper: "builtin:catppuccin".into(),
            palette_from_wallpaper: false,
            dark: true,
            colors: Palette::default(),
            fonts: Fonts::default(),
            windows: WindowStyle::default(),
            animations: Animations::default(),
            icons: Icons::default(),
            terminal: TerminalStyle::default(),
            boot: BootStyle::default(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Bar {
    pub enabled: bool,
    pub engine: BarEngine,
    pub position: Edge,
    pub style: BarStyle,
    pub height: u32,
    pub margin: u32,
    pub left: Vec<BarModule>,
    pub center: Vec<BarModule>,
    pub right: Vec<BarModule>,
    /// City for the weather module/widget (empty = geolocated by wttr.in).
    pub weather_city: String,
    pub clock_24h: bool,
}
impl Default for Bar {
    fn default() -> Self {
        use BarModule::*;
        Bar {
            enabled: true,
            engine: BarEngine::Waybar,
            position: Edge::Top,
            style: BarStyle::Pills,
            height: 34,
            margin: 6,
            left: vec![Launcher, Workspaces, Media],
            center: vec![Clock, Weather],
            right: vec![Tray, Network, Bluetooth, Volume, Battery, Power],
            weather_city: String::new(),
            clock_24h: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Dock {
    pub enabled: bool,
    pub position: Edge,
    pub icon_size: u32,
    pub autohide: bool,
    /// App ids from the catalog, or `terminal`, `files`, `browser`.
    pub apps: Vec<String>,
}
impl Default for Dock {
    fn default() -> Self {
        Dock {
            enabled: false,
            position: Edge::Bottom,
            icon_size: 44,
            autohide: false,
            apps: vec!["files".into(), "browser".into(), "terminal".into()],
        }
    }
}

/// A desktop widget. Position and size are fractions (0..1) of the screen so
/// layouts adapt to any resolution.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Widget {
    pub id: String,
    pub kind: WidgetKind,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub style: WidgetStyle,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub options: BTreeMap<String, String>,
}
impl Default for Widget {
    fn default() -> Self {
        Widget {
            id: String::new(),
            kind: WidgetKind::Clock,
            x: 0.05,
            y: 0.08,
            w: 0.18,
            h: 0.16,
            style: WidgetStyle::Glass,
            options: BTreeMap::new(),
        }
    }
}

/// An application opened automatically at login (the "startup scene").
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct StartupApp {
    /// Catalog app id (`btop`, `firefox`…) or a raw command.
    pub command: String,
    /// Run inside the terminal emulator.
    pub terminal: bool,
    /// Keep an interactive shell after the command ends (fastfetch…).
    pub keep_shell: bool,
    pub workspace: u32,
    pub placement: Placement,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}
impl Default for StartupApp {
    fn default() -> Self {
        StartupApp {
            command: "fastfetch".into(),
            terminal: true,
            keep_shell: true,
            workspace: 1,
            placement: Placement::Tile,
            x: 0.25,
            y: 0.2,
            w: 0.5,
            h: 0.6,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Keybinds {
    pub modifier: String,
    pub keyboard_layout: String,
    pub custom: Vec<Keybind>,
}
impl Default for Keybinds {
    fn default() -> Self {
        Keybinds { modifier: "SUPER".into(), keyboard_layout: String::new(), custom: vec![] }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Keybind {
    /// e.g. `SUPER SHIFT, S`
    pub keys: String,
    /// Hyprland dispatcher + args, e.g. `exec, grim -g "$(slurp)"`
    pub action: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Packages {
    pub packs: Vec<String>,
    pub apps: Vec<String>,
    /// Raw distro package names, keyed by distro id.
    pub extra: BTreeMap<String, Vec<String>>,
    pub flatpak: Vec<String>,
    pub pipx: Vec<String>,
    pub enable_flathub: bool,
}
impl Default for Packages {
    fn default() -> Self {
        Packages {
            packs: vec!["web-essentials".into(), "ricing".into()],
            apps: vec![],
            extra: BTreeMap::new(),
            flatpak: vec![],
            pipx: vec![],
            enable_flathub: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Firewall {
    pub backend: FirewallBackend,
    pub allow_incoming: Vec<u16>,
}
impl Default for Firewall {
    fn default() -> Self {
        Firewall { backend: FirewallBackend::Nftables, allow_incoming: vec![] }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Dns {
    pub provider: DnsProvider,
    pub protocol: DnsProtocol,
    pub dnssec: Dnssec,
    /// For `custom`: `ip#tls-hostname` entries.
    pub servers: Vec<String>,
    pub nextdns_id: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Security {
    pub profile: SecProfile,
    pub firewall: Firewall,
    pub dns: Dns,
    pub apparmor: bool,
    pub fail2ban: bool,
    pub mac_randomization: bool,
    pub kernel_hardening: bool,
    pub usbguard: bool,
    pub firejail: bool,
    pub auto_updates: bool,
    pub ssh_server: bool,
    pub wireguard: bool,
    pub tor: bool,
}
impl Default for Security {
    fn default() -> Self {
        Security::preset(SecProfile::Standard)
    }
}
impl Security {
    /// Security settings for a profile. `Custom` returns the standard baseline.
    pub fn preset(profile: SecProfile) -> Security {
        let mut s = Security {
            profile,
            firewall: Firewall::default(),
            dns: Dns::default(),
            apparmor: true,
            fail2ban: false,
            mac_randomization: false,
            kernel_hardening: false,
            usbguard: false,
            firejail: false,
            auto_updates: false,
            ssh_server: false,
            wireguard: false,
            tor: false,
        };
        match profile {
            SecProfile::Standard | SecProfile::Custom => {}
            SecProfile::Hardened => {
                s.dns = Dns { provider: DnsProvider::Cloudflare, protocol: DnsProtocol::Dot, ..Dns::default() };
                s.fail2ban = true;
                s.mac_randomization = true;
                s.kernel_hardening = true;
                s.auto_updates = true;
                s.wireguard = true;
            }
            SecProfile::Paranoid => {
                s.dns = Dns {
                    provider: DnsProvider::Quad9,
                    protocol: DnsProtocol::Dot,
                    dnssec: Dnssec::Yes,
                    ..Dns::default()
                };
                s.fail2ban = true;
                s.mac_randomization = true;
                s.kernel_hardening = true;
                s.usbguard = true;
                s.firejail = true;
                s.auto_updates = true;
                s.wireguard = true;
                s.tor = true;
            }
        }
        s
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Installer {
    pub mode: InstallerMode,
    pub ask_disk: bool,
    pub ask_network: bool,
    pub ask_user: bool,
    pub ask_locale: bool,
}
impl Default for Installer {
    fn default() -> Self {
        Installer { mode: InstallerMode::Guided, ask_disk: true, ask_network: true, ask_user: true, ask_locale: true }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct VmSettings {
    pub memory_mb: u32,
    pub cpus: u32,
    pub gl: bool,
}
impl Default for VmSettings {
    fn default() -> Self {
        VmSettings { memory_mb: 4096, cpus: 4, gl: true }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Output {
    pub target: OutputTarget,
    pub image_format: ImageFormat,
    pub vm: VmSettings,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Extras {
    /// Install the `linux-factory` helper inside the OS (re-apply themes later).
    pub factory_tool: bool,
    /// Commands run at the end of the first boot (as root).
    pub firstboot_commands: Vec<String>,
}

#[derive(Debug, thiserror::Error)]
pub enum RecipeError {
    #[error("invalid TOML recipe: {0}")]
    Parse(#[from] toml::de::Error),
    #[error("cannot serialize recipe: {0}")]
    Serialize(#[from] toml::ser::Error),
}

impl Recipe {
    pub fn from_toml(text: &str) -> Result<Recipe, RecipeError> {
        Ok(toml::from_str(text)?)
    }

    pub fn to_toml(&self) -> Result<String, RecipeError> {
        let body = toml::to_string_pretty(self)?;
        Ok(format!(
            "# Linux Factory recipe — https://github.com/KAYTAY10ok/Linux-factory\n\
             # Build:  lf build {id}.lf.toml   |   Edit: lf gui\n\n{body}",
            id = self.image_id()
        ))
    }

    /// Image id safe for file names.
    pub fn image_id(&self) -> String {
        let mut id: String = self
            .meta
            .name
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' })
            .collect();
        while id.contains("--") {
            id = id.replace("--", "-");
        }
        let id = id.trim_matches('-').to_string();
        if id.is_empty() {
            "factory-os".into()
        } else {
            id
        }
    }

    /// Ensure every widget has a unique id.
    pub fn normalize(&mut self) {
        let mut seen = std::collections::BTreeSet::new();
        for (i, w) in self.widgets.iter_mut().enumerate() {
            if w.id.is_empty() || seen.contains(&w.id) {
                w.id = format!("{}-{}", w.kind, i + 1);
            }
            seen.insert(w.id.clone());
            w.x = w.x.clamp(0.0, 1.0);
            w.y = w.y.clamp(0.0, 1.0);
            w.w = w.w.clamp(0.02, 1.0);
            w.h = w.h.clamp(0.02, 1.0);
        }
        if self.users.is_empty() {
            self.users.push(User::default());
        }
        self.appearance.animations.speed = self.appearance.animations.speed.clamp(0.1, 5.0);
        self.appearance.windows.opacity_active = self.appearance.windows.opacity_active.clamp(0.1, 1.0);
        self.appearance.windows.opacity_inactive = self.appearance.windows.opacity_inactive.clamp(0.1, 1.0);
        self.appearance.terminal.opacity = self.appearance.terminal.opacity.clamp(0.1, 1.0);
    }
}
