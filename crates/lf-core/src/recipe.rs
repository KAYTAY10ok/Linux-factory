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
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, schemars::JsonSchema)]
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
impl CpuArch {
    /// The architecture this program runs on, when images can be built for it.
    pub fn host() -> Option<CpuArch> {
        match std::env::consts::ARCH {
            "x86_64" => Some(CpuArch::X86_64),
            "aarch64" => Some(CpuArch::Aarch64),
            _ => None,
        }
    }
    /// mkosi's name (`Architecture=`).
    pub fn mkosi(self) -> &'static str {
        match self {
            CpuArch::X86_64 => "x86-64",
            CpuArch::Aarch64 => "arm64",
        }
    }
    /// EFI file name suffix: `systemd-boot<x64>.efi`.
    pub fn efi_suffix(self) -> &'static str {
        match self {
            CpuArch::X86_64 => "x64",
            CpuArch::Aarch64 => "aa64",
        }
    }
    /// The firmware's fallback boot loader on removable media and disks: `\EFI\BOOT\<name>`.
    pub fn efi_fallback(self) -> &'static str {
        match self {
            CpuArch::X86_64 => "BOOTX64.EFI",
            CpuArch::Aarch64 => "BOOTAA64.EFI",
        }
    }
    /// GPT type of a root partition (Discoverable Partitions Specification).
    pub fn root_gpt_type(self) -> &'static str {
        match self {
            CpuArch::X86_64 => "4f68bce3-e8cd-4db1-96e7-fbcaf984b709",
            CpuArch::Aarch64 => "b921b045-1df0-41c3-af44-4c6f280d3fae",
        }
    }
    /// QEMU system emulator.
    pub fn qemu(self) -> &'static str {
        match self {
            CpuArch::X86_64 => "qemu-system-x86_64",
            CpuArch::Aarch64 => "qemu-system-aarch64",
        }
    }
    /// The first serial port, as the kernel names it.
    pub fn serial_console(self) -> &'static str {
        match self {
            CpuArch::X86_64 => "ttyS0",
            CpuArch::Aarch64 => "ttyAMA0",
        }
    }
    /// Debian multiarch triplet (`/usr/lib/<triplet>`).
    pub fn triplet(self) -> &'static str {
        match self {
            CpuArch::X86_64 => "x86_64-linux-gnu",
            CpuArch::Aarch64 => "aarch64-linux-gnu",
        }
    }
    /// Human name.
    pub fn label(self) -> &'static str {
        match self {
            CpuArch::X86_64 => "x86-64",
            CpuArch::Aarch64 => "ARM64",
        }
    }
}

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
string_enum!(WorkspaceAnim { Slide = "slide", SlideVert = "slidevert", Fade = "fade", SlideFade = "slidefade", SlideFadeVert = "slidefadevert" } default Slide);
string_enum!(
    /// How the bar, the dock, the widgets, the launcher and the notifications appear.
    LayerAnim { Fade = "fade", Slide = "slide", Popin = "popin" } default Fade
);
string_enum!(CurveKind { Bezier = "bezier", Spring = "spring" } default Bezier);
string_enum!(
    /// One Hyprland animation (a leaf of its animation tree).
    AnimLeaf {
        WindowsIn = "windowsIn", WindowsOut = "windowsOut", WindowsMove = "windowsMove",
        FadeIn = "fadeIn", FadeOut = "fadeOut", FadeSwitch = "fadeSwitch", FadeShadow = "fadeShadow", FadeDim = "fadeDim",
        Border = "border", BorderAngle = "borderangle",
        Workspaces = "workspaces", WorkspacesIn = "workspacesIn", WorkspacesOut = "workspacesOut", SpecialWorkspace = "specialWorkspace",
        LayersIn = "layersIn", LayersOut = "layersOut", FadeLayersIn = "fadeLayersIn", FadeLayersOut = "fadeLayersOut",
        ZoomFactor = "zoomFactor",
    } default WindowsIn
);
string_enum!(
    /// Look of the blur behind transparent windows and panels. Hyprland 0.57 and
    /// later; earlier versions keep the classic blur.
    BlurStyle {
        Classic = "classic", Frost = "frost", Prism = "prism", Acrylic = "acrylic", Aurora = "aurora", Haze = "haze",
        Ripple = "ripple", Drops = "drops", Water = "water", HeatShimmer = "heat_shimmer", FluidJar = "fluid_jar",
    } default Classic
);
string_enum!(
    /// A desktop surface drawn above the wallpaper.
    LayerKind { Bar = "bar", Dock = "dock", Widgets = "widgets", Launcher = "launcher", Notifications = "notifications" } default Bar
);
string_enum!(
    /// fastfetch logo. `text`: a word in big outlined letters, above the information.
    FastfetchLogo { Distro = "distro", Small = "small", Image = "image", Text = "text", None = "none" } default Distro
);
string_enum!(
    /// Layout of the lock screen (hyprlock). `dashboard`: a glass card with the
    /// weather, a big clock, your picture, the password and the machine's state.
    LockLayout { Classic = "classic", Dashboard = "dashboard" } default Classic
);
string_enum!(FastfetchStyle { Classic = "classic", Icons = "icons", Tree = "tree", Boxed = "boxed", Minimal = "minimal" } default Icons);
string_enum!(BarEngine { Waybar = "waybar", Quickshell = "quickshell" } default Waybar);
string_enum!(Edge { Top = "top", Bottom = "bottom", Left = "left", Right = "right" } default Top);
string_enum!(
    /// Look of the bar. `islands`: one floating pill per group of modules.
    /// `frame`: the bar goes on as a thin border around the screen (Quickshell).
    BarStyle { Pills = "pills", Solid = "solid", Floating = "floating", Minimal = "minimal", Islands = "islands", Frame = "frame" } default Pills
);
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
    Launcher = "launcher", Battery = "battery", Sysinfo = "sysinfo", Workspaces = "workspaces", Profile = "profile",
    Activity = "activity",
} default Clock);
string_enum!(WidgetStyle { Glass = "glass", Solid = "solid", Transparent = "transparent" } default Glass);
string_enum!(
    /// A pattern repeated over a surface: widget cards, the bar.
    Texture { None = "none", Grain = "grain", Paper = "paper", Scanlines = "scanlines", Dots = "dots", Lines = "lines", Grid = "grid" } default None
);
string_enum!(
    /// How the wallpaper is shown.
    WallpaperMode { Image = "image", Slideshow = "slideshow", Animated = "animated", Reactive = "reactive" } default Image
);
string_enum!(
    /// A built-in animated wallpaper, drawn live in the wallpaper's colors.
    Scene { Aurora = "aurora", Waves = "waves", Particles = "particles", Gradient = "gradient", Orbs = "orbs" } default Aurora
);
string_enum!(
    /// Change from one slideshow image to the next.
    SlideTransition { Fade = "fade", Slide = "slide", Zoom = "zoom", None = "none" } default Fade
);
string_enum!(
    /// What a reactive wallpaper draws with the sound playing.
    ReactiveStyle { Bars = "bars", Wave = "wave", Pulse = "pulse", Glow = "glow" } default Bars
);

string_enum!(Placement { Tile = "tile", Float = "float" } default Tile);
string_enum!(Filesystem { Ext4 = "ext4", Btrfs = "btrfs", Xfs = "xfs" } default Btrfs);
string_enum!(Bootloader { SystemdBoot = "systemd-boot", Grub = "grub", Limine = "limine" } default SystemdBoot);
string_enum!(Swap { None = "none", Zram = "zram", File = "file", Partition = "partition" } default Zram);
string_enum!(Initramfs { Auto = "auto", Mkinitcpio = "mkinitcpio", Dracut = "dracut", Booster = "booster", InitramfsTools = "initramfs-tools" } default Auto);
string_enum!(NetManager { NetworkManager = "networkmanager", Networkd = "networkd", None = "none" } default NetworkManager);
string_enum!(WifiBackend { WpaSupplicant = "wpa_supplicant", Iwd = "iwd", None = "none" } default WpaSupplicant);
string_enum!(AudioServer { Pipewire = "pipewire", Pulseaudio = "pulseaudio", None = "none" } default Pipewire);
string_enum!(GpuDriver { Amd = "amd", Intel = "intel", Nvidia = "nvidia", Vm = "vm" } default Amd);
string_enum!(Privilege { Sudo = "sudo", Doas = "doas", Run0 = "run0" } default Sudo);
string_enum!(AurHelper { None = "none", Paru = "paru", Yay = "yay" } default None);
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
string_enum!(UsbMode { Persistent = "persistent", Live = "live" } default Persistent);
string_enum!(BootEntry { Next = "next", First = "first", None = "none" } default Next);

/// Complete recipe.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default, schemars::JsonSchema)]
#[serde(default)]
pub struct Recipe {
    pub meta: Meta,
    pub base: Base,
    pub users: Vec<User>,
    pub disk: Disk,
    /// Low-level architecture: kernel, boot, network, audio, drivers, services…
    pub system: System,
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
    /// Imported dotfiles (`lf dotfiles import`), copied into every new
    /// user's home, over the generated configuration.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub dotfiles: Vec<DotFile>,
}

/// One imported dotfile.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(default)]
pub struct DotFile {
    /// Relative to the home directory: `.config/kitty/kitty.conf`.
    pub path: String,
    /// Text content…
    #[serde(skip_serializing_if = "String::is_empty")]
    pub text: String,
    /// …or binary content, base64.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub base64: String,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub executable: bool,
}

impl DotFile {
    pub fn bytes(&self) -> Option<Vec<u8>> {
        if self.base64.is_empty() {
            Some(self.text.as_bytes().to_vec())
        } else {
            crate::dotfiles::b64_decode(&self.base64)
        }
    }
    /// Size of the content.
    pub fn len(&self) -> usize {
        if self.base64.is_empty() {
            self.text.len()
        } else {
            self.base64.len() / 4 * 3
        }
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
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
    /// EFI system partition size in MiB.
    pub esp_size_mb: u32,
    /// Separate `/home` partition.
    pub home_partition: bool,
    pub home_size_gb: u32,
    /// Btrfs subvolumes created inside the root file system.
    pub subvolumes: Vec<String>,
    /// Root mount options. Empty = automatic (`compress=zstd:1,noatime` on Btrfs, `noatime` otherwise).
    pub mount_options: String,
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
            esp_size_mb: 1024,
            home_partition: false,
            home_size_gb: 8,
            subvolumes: vec!["/home".into(), "/var/log".into(), "/var/cache".into()],
            mount_options: String::new(),
        }
    }
}

/// Low-level architecture of the system, from drivers to services.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(default)]
pub struct System {
    pub kernel: KernelConfig,
    pub boot: BootConfig,
    pub network: NetworkConfig,
    pub audio: AudioConfig,
    pub graphics: GraphicsConfig,
    pub services: ServicesConfig,
    pub journal: JournalConfig,
    /// How administrators get root: `sudo`, `doas` or systemd's `run0`.
    pub privilege: Privilege,
    /// Network time synchronization (systemd-timesyncd, chrony on Fedora).
    pub ntp: bool,
    /// systemd-oomd: kills runaway processes before the system freezes.
    pub oomd: bool,
    /// Environment variables for every session (`/etc/environment.d`, Hyprland `env`).
    pub environment: BTreeMap<String, String>,
    pub package_manager: PackageManagerConfig,
}
impl Default for System {
    fn default() -> Self {
        System {
            kernel: KernelConfig::default(),
            boot: BootConfig::default(),
            network: NetworkConfig::default(),
            audio: AudioConfig::default(),
            graphics: GraphicsConfig::default(),
            services: ServicesConfig::default(),
            journal: JournalConfig::default(),
            privilege: Privilege::Sudo,
            ntp: true,
            oomd: true,
            environment: BTreeMap::new(),
            package_manager: PackageManagerConfig::default(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default, schemars::JsonSchema)]
#[serde(default)]
pub struct KernelConfig {
    /// Initramfs generator used by the installed system (`auto` = the distribution's default).
    pub initramfs: Initramfs,
    /// Extra kernel command line parameters.
    pub cmdline: Vec<String>,
    /// Modules loaded at boot (`/etc/modules-load.d`).
    pub modules: Vec<String>,
    /// Modules never loaded (`/etc/modprobe.d`, `module_blacklist=`).
    pub blacklist: Vec<String>,
    /// Extra sysctl settings (`/etc/sysctl.d`).
    pub sysctl: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(default)]
pub struct BootConfig {
    /// Seconds the boot menu waits (0 = hidden).
    pub timeout: u32,
}
impl Default for BootConfig {
    fn default() -> Self {
        BootConfig { timeout: 3 }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(default)]
pub struct NetworkConfig {
    pub manager: NetManager,
    pub wifi: WifiBackend,
    pub ipv6: bool,
    /// Extra `/etc/hosts` lines (`10.0.0.2 nas`).
    pub hosts: Vec<String>,
}
impl Default for NetworkConfig {
    fn default() -> Self {
        NetworkConfig {
            manager: NetManager::NetworkManager,
            wifi: WifiBackend::WpaSupplicant,
            ipv6: true,
            hosts: vec![],
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(default)]
pub struct AudioConfig {
    pub server: AudioServer,
    /// Smaller PipeWire buffers for music production and live audio.
    pub low_latency: bool,
    pub bluetooth: bool,
}
impl Default for AudioConfig {
    fn default() -> Self {
        AudioConfig { server: AudioServer::Pipewire, low_latency: false, bluetooth: true }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(default)]
pub struct GraphicsConfig {
    /// GPU drivers to include. The default image runs on AMD, Intel and virtual machines.
    pub drivers: Vec<GpuDriver>,
}
impl Default for GraphicsConfig {
    fn default() -> Self {
        GraphicsConfig { drivers: vec![GpuDriver::Amd, GpuDriver::Intel, GpuDriver::Vm] }
    }
}

/// systemd units changed on top of what the recipe enables.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default, schemars::JsonSchema)]
#[serde(default)]
pub struct ServicesConfig {
    pub enable: Vec<String>,
    pub disable: Vec<String>,
    pub mask: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(default)]
pub struct JournalConfig {
    /// Keep logs across reboots.
    pub persistent: bool,
    pub max_use_mb: u32,
}
impl Default for JournalConfig {
    fn default() -> Self {
        JournalConfig { persistent: true, max_use_mb: 256 }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(default)]
pub struct PackageManagerConfig {
    /// Parallel downloads (pacman, dnf).
    pub parallel_downloads: u32,
    /// Non-free components: Debian non-free firmware, Ubuntu restricted/multiverse, Fedora RPM Fusion.
    pub nonfree: bool,
    /// Arch multilib repository (32-bit libraries), also enabled automatically for Steam.
    pub multilib: bool,
    /// AUR helper installed at first boot (Arch).
    pub aur_helper: AurHelper,
}
impl Default for PackageManagerConfig {
    fn default() -> Self {
        PackageManagerConfig { parallel_downloads: 5, nonfree: true, multilib: false, aur_helper: AurHelper::None }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default, schemars::JsonSchema)]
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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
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
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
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
    /// Floating windows snap to each other and to the screen edges.
    pub snap: bool,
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
            snap: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(default)]
pub struct Animations {
    pub enabled: bool,
    pub preset: AnimPreset,
    /// Speed multiplier (1.0 = normal, 2.0 = twice as fast).
    pub speed: f32,
    pub window: WindowAnim,
    pub workspace: WorkspaceAnim,
    /// Bar, dock, widgets, launcher and notifications.
    pub layers: LayerAnim,
    /// The gradient of the active window's border turns continuously.
    pub border_loop: bool,
    /// Seconds for one turn of the border gradient.
    pub border_loop_seconds: f32,
    /// Your own curves, used by `events` (by name).
    pub curves: Vec<Curve>,
    /// Settings for one kind of animation each, over the preset.
    pub events: Vec<AnimEvent>,
}
impl Default for Animations {
    fn default() -> Self {
        Animations {
            enabled: true,
            preset: AnimPreset::Smooth,
            speed: 1.0,
            window: WindowAnim::Popin,
            workspace: WorkspaceAnim::Slide,
            layers: LayerAnim::Fade,
            border_loop: false,
            border_loop_seconds: 6.0,
            curves: vec![],
            events: vec![],
        }
    }
}

/// An animation curve: a cubic Bézier (`points` = x1, y1, x2, y2) or a spring.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(default)]
pub struct Curve {
    /// Letters, digits and `_` (used by `events[].curve`).
    pub name: String,
    pub kind: CurveKind,
    /// Bézier control points x1, y1, x2, y2 (x in 0–1, y may overshoot).
    pub points: [f32; 4],
    /// Spring: mass, stiffness and damping (Hyprland 0.55 and later; earlier
    /// versions use `points`).
    pub mass: f32,
    pub stiffness: f32,
    pub damping: f32,
}
impl Default for Curve {
    fn default() -> Self {
        Curve {
            name: "myCurve".into(),
            kind: CurveKind::Bezier,
            points: [0.16, 1.0, 0.3, 1.0],
            mass: 1.0,
            stiffness: 200.0,
            damping: 20.0,
        }
    }
}

/// One kind of animation (windows opening, workspaces switching…) set by hand.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(default)]
pub struct AnimEvent {
    pub leaf: AnimLeaf,
    pub enabled: bool,
    /// Duration in milliseconds.
    pub duration_ms: u32,
    /// A curve of `curves`, a built-in one (`easeOutQuint`, `easeInOutCubic`,
    /// `easeOutBack`, `easeOutExpo`, `snappy`, `linear`, `spring`) or empty for
    /// the preset's.
    pub curve: String,
    /// Hyprland style: `popin 80%`, `slide`, `slide top`, `gnomed` (windows),
    /// `slidevert`, `slidefade 20%` (workspaces), `loop` (border angle)… Empty:
    /// the preset's.
    pub style: String,
}
impl Default for AnimEvent {
    fn default() -> Self {
        AnimEvent {
            leaf: AnimLeaf::WindowsIn,
            enabled: true,
            duration_ms: 400,
            curve: String::new(),
            style: String::new(),
        }
    }
}

/// Effects of the compositor: blur style, glow, shadows, dimming, wobbly
/// windows… Some need a recent Hyprland: they are left out where it is older.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(default)]
pub struct Effects {
    /// Look of the blur (Hyprland 0.57 and later; `classic` elsewhere).
    pub blur_style: BlurStyle,
    /// Speed of animated blur styles (aurora, drops, water, heat shimmer, fluid
    /// jar): 1.0 = normal.
    pub blur_speed: f32,
    /// Strength of the blur style's effect: 1.0 = normal.
    pub blur_intensity: f32,
    pub blur_noise: f32,
    pub blur_contrast: f32,
    pub blur_brightness: f32,
    pub blur_vibrancy: f32,
    /// Floating windows show the wallpaper through, not the windows below.
    pub blur_xray: bool,
    /// Blur behind menus and popups too.
    pub blur_popups: bool,
    /// Surfaces with a blurred background (when `windows.blur` is on).
    pub blur_layers: Vec<LayerKind>,
    /// Corner shape: 2 = round, 3–4 = squircle (smoother, like phones).
    pub rounding_power: f32,
    /// Shadow color. Empty: the palette's background.
    pub shadow_color: String,
    /// Shadow offset in px (x, y).
    pub shadow_offset: [i32; 2],
    /// Shadow falloff, 1 (soft) to 4 (hard).
    pub shadow_power: u32,
    /// How dark inactive windows get, with `windows.dim_inactive`.
    pub dim_strength: f32,
    /// Inner glow on windows (Hyprland 0.55 and later).
    pub glow: bool,
    pub glow_range: u32,
    /// Glow color. Empty: the palette's accent.
    pub glow_color: String,
    /// Windows wobble like jelly when moved (Hyprland 0.57 and later).
    pub wobble: bool,
    /// Wobble strength: 0.2 = Hyprland's default.
    pub wobble_intensity: f32,
    /// Motion blur on moving windows (Hyprland 0.57 and later).
    pub motion_blur: bool,
}
impl Default for Effects {
    fn default() -> Self {
        Effects {
            blur_style: BlurStyle::Classic,
            blur_speed: 1.0,
            blur_intensity: 1.0,
            blur_noise: 0.0117,
            blur_contrast: 0.8916,
            blur_brightness: 0.8172,
            blur_vibrancy: 0.17,
            blur_xray: false,
            blur_popups: true,
            blur_layers: vec![
                LayerKind::Bar,
                LayerKind::Dock,
                LayerKind::Widgets,
                LayerKind::Launcher,
                LayerKind::Notifications,
            ],
            rounding_power: 2.0,
            shadow_color: String::new(),
            shadow_offset: [0, 4],
            shadow_power: 3,
            dim_strength: 0.15,
            glow: false,
            glow_range: 10,
            glow_color: String::new(),
            wobble: false,
            wobble_intensity: 0.2,
            motion_blur: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(default)]
pub struct TerminalStyle {
    pub opacity: f32,
    pub padding: u32,
    pub fastfetch_logo: FastfetchLogo,
    pub fastfetch_style: FastfetchStyle,
    /// Image shown by fastfetch when `fastfetch_logo = "image"` (path on the build host or `builtin:<wallpaper>`).
    pub fastfetch_image: String,
    /// Word drawn when `fastfetch_logo = "text"` (empty: the distribution's name).
    pub fastfetch_text: String,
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
            fastfetch_text: String::new(),
            fetch_on_open: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(default)]
pub struct LockStyle {
    pub layout: LockLayout,
    /// Blur of the wallpaper behind it (0: sharp).
    pub blur: u32,
    /// Brightness of the wallpaper behind it, 1.0 = unchanged.
    pub brightness: f32,
    /// Your picture on the dashboard (path or `builtin:<wallpaper>`); empty: a silhouette.
    pub avatar: String,
}
impl Default for LockStyle {
    fn default() -> Self {
        LockStyle { layout: LockLayout::Classic, blur: 8, brightness: 0.7, avatar: String::new() }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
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
    pub effects: Effects,
    /// Still image, slideshow, animated or reacting to the sound.
    pub background: Background,
    pub icons: Icons,
    pub terminal: TerminalStyle,
    pub boot: BootStyle,
    /// The lock screen (Hyprland with hyprlock).
    pub lock: LockStyle,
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
            effects: Effects::default(),
            background: Background::default(),
            icons: Icons::default(),
            terminal: TerminalStyle::default(),
            boot: BootStyle::default(),
            lock: LockStyle::default(),
        }
    }
}

/// How the wallpaper (`appearance.wallpaper`) is shown. Slideshows, animated
/// and reactive wallpapers are drawn by Quickshell (Arch, Fedora); elsewhere
/// a slideshow switches images without a transition and the others stay still.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(default)]
pub struct Background {
    pub mode: WallpaperMode,
    /// Slideshow: more images (`builtin:<id>` or paths), after the wallpaper.
    pub slides: Vec<String>,
    /// Slideshow: minutes per image.
    pub interval_min: u32,
    pub shuffle: bool,
    pub transition: SlideTransition,
    pub transition_ms: u32,
    /// Animated: a video (MP4, WebM, MKV) or GIF file. Empty: the built-in `scene`.
    pub video: String,
    pub scene: Scene,
    /// Animated and reactive: speed of the motion, 1.0 = normal.
    pub speed: f32,
    /// Reactive: what reacts to the sound, drawn over the wallpaper.
    pub reactive: ReactiveStyle,
    /// Reactive: how strongly it reacts, 1.0 = normal.
    pub sensitivity: f32,
    /// Frames per second of scenes and reactive effects (lower saves battery).
    pub fps: u32,
    /// Stop moving while a window is fullscreen.
    pub pause_fullscreen: bool,
}
impl Default for Background {
    fn default() -> Self {
        Background {
            mode: WallpaperMode::Image,
            slides: vec![],
            interval_min: 10,
            shuffle: false,
            transition: SlideTransition::Fade,
            transition_ms: 900,
            video: String::new(),
            scene: Scene::Aurora,
            speed: 1.0,
            reactive: ReactiveStyle::Bars,
            sensitivity: 1.0,
            fps: 30,
            pause_fullscreen: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(default)]
pub struct Bar {
    pub enabled: bool,
    pub engine: BarEngine,
    pub position: Edge,
    pub style: BarStyle,
    pub height: u32,
    pub margin: u32,
    /// Opacity of the bar's background (solid, floating, islands, frame).
    pub opacity: f32,
    /// Frame style: thickness of the border around the screen, in pixels.
    pub frame: u32,
    /// Pattern over the bar's background.
    pub texture: Texture,
    /// How much the texture shows, 0 to 1.
    pub texture_strength: f32,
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
            opacity: 0.85,
            frame: 10,
            texture: Texture::None,
            texture_strength: 0.3,
            left: vec![Launcher, Workspaces, Media],
            center: vec![Clock, Weather],
            right: vec![Tray, Network, Bluetooth, Volume, Battery, Power],
            weather_city: String::new(),
            clock_24h: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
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
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(default)]
pub struct Widget {
    pub id: String,
    pub kind: WidgetKind,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub style: WidgetStyle,
    /// The widget's settings (see `lf list widgets` and docs/recipe.md):
    /// text, `true`/`false`, numbers, or lists written `"cpu,mem"` or `["cpu", "mem"]`.
    #[serde(skip_serializing_if = "BTreeMap::is_empty", deserialize_with = "de_options")]
    #[schemars(with = "BTreeMap<String, OptionValue>")]
    pub options: BTreeMap<String, String>,
}

/// A widget setting as written in a recipe (kept as text).
#[derive(Deserialize, schemars::JsonSchema)]
#[serde(untagged)]
#[allow(dead_code)]
enum OptionValue {
    Text(String),
    Bool(bool),
    Int(i64),
    Number(f64),
    List(Vec<String>),
}

fn de_options<'de, D: serde::Deserializer<'de>>(d: D) -> Result<BTreeMap<String, String>, D::Error> {
    let raw = BTreeMap::<String, OptionValue>::deserialize(d)?;
    Ok(raw
        .into_iter()
        .map(|(k, v)| {
            let v = match v {
                OptionValue::Text(s) => s,
                OptionValue::Bool(b) => b.to_string(),
                OptionValue::Int(n) => n.to_string(),
                OptionValue::Number(n) => format!("{n}"),
                OptionValue::List(l) => l.join(","),
            };
            (k, v)
        })
        .collect())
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
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default, schemars::JsonSchema)]
#[serde(default)]
pub struct Keybind {
    /// e.g. `SUPER SHIFT, S`
    pub keys: String,
    /// Hyprland dispatcher + args, e.g. `exec, grim -g "$(slurp)"`
    pub action: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default, schemars::JsonSchema)]
#[serde(default)]
pub struct Dns {
    pub provider: DnsProvider,
    pub protocol: DnsProtocol,
    pub dnssec: Dnssec,
    /// For `custom`: `ip#tls-hostname` entries.
    pub servers: Vec<String>,
    pub nextdns_id: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(default)]
pub struct Installer {
    /// Put the installer (`lf-install`) and the installable disk image on live media.
    pub enabled: bool,
    pub mode: InstallerMode,
    pub ask_disk: bool,
    pub ask_network: bool,
    pub ask_user: bool,
    pub ask_locale: bool,
}
impl Default for Installer {
    fn default() -> Self {
        Installer {
            enabled: true,
            mode: InstallerMode::Guided,
            ask_disk: true,
            ask_network: true,
            ask_user: true,
            ask_locale: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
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

/// Bootable ISO (UEFI, hybrid: also bootable once written to a USB stick).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(default)]
pub struct IsoSettings {
    /// Volume label (A–Z, 0–9, `_`, at most 32). Empty: derived from the name.
    pub label: String,
    /// Boot menu entry that copies the whole system to RAM (the medium can then be removed).
    pub ram_entry: bool,
}
impl Default for IsoSettings {
    fn default() -> Self {
        IsoSettings { label: String::new(), ram_entry: true }
    }
}

/// Bootable USB stick.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(default)]
pub struct UsbSettings {
    /// `persistent`: the installed system itself, changes are kept.
    /// `live`: the ISO written to the stick, every boot starts fresh.
    pub mode: UsbMode,
    /// Persistent mode: grow the system to fill the whole stick at first boot.
    pub grow: bool,
}
impl Default for UsbSettings {
    fn default() -> Self {
        UsbSettings { mode: UsbMode::Persistent, grow: true }
    }
}

/// Install on a disk of this computer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default, schemars::JsonSchema)]
#[serde(default)]
pub struct InstallSettings {
    /// UEFI boot entry added for the new system (Linux hosts, efibootmgr):
    /// `next` boots it once and keeps the current system as the default,
    /// `first` makes it the default, `none` leaves the firmware alone.
    pub boot_entry: BootEntry,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default, schemars::JsonSchema)]
#[serde(default)]
pub struct Output {
    pub target: OutputTarget,
    pub image_format: ImageFormat,
    pub vm: VmSettings,
    pub iso: IsoSettings,
    pub usb: UsbSettings,
    pub install: InstallSettings,
}

impl Output {
    /// Live media: the ISO, or the ISO written to a USB stick.
    pub fn is_live(&self) -> bool {
        self.target == OutputTarget::Iso || (self.target == OutputTarget::Usb && self.usb.mode == UsbMode::Live)
    }
    /// File extension of the final artifact.
    pub fn artifact_ext(&self) -> &'static str {
        match self.target {
            _ if self.is_live() => "iso",
            OutputTarget::Usb | OutputTarget::Install => "raw",
            _ => self.image_format.as_str(),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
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
    #[error("invalid JSON recipe: {0}")]
    Json(#[from] serde_json::Error),
    #[error("cannot serialize recipe: {0}")]
    Serialize(#[from] toml::ser::Error),
}

/// The recipe JSON Schema, published with the repository: JSON recipes point
/// to it with `"$schema"`, so editors complete and check them.
pub const SCHEMA_URL: &str = "https://raw.githubusercontent.com/KAYTAY10ok/Linux-factory/main/docs/recipe.schema.json";

/// How a recipe is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Toml,
    Json,
}

impl Format {
    /// From a file name: `*.json` is JSON, anything else TOML.
    pub fn of_path(path: &std::path::Path) -> Format {
        match path.extension().and_then(|e| e.to_str()) {
            Some(e) if e.eq_ignore_ascii_case("json") => Format::Json,
            _ => Format::Toml,
        }
    }
    /// From the content: a JSON recipe is an object, `{ … }`.
    pub fn sniff(text: &str) -> Format {
        if text.trim_start_matches('\u{feff}').trim_start().starts_with('{') {
            Format::Json
        } else {
            Format::Toml
        }
    }
}

/// A recipe read from text, with the keys it did not know.
#[derive(Debug, Clone)]
pub struct Parsed {
    pub recipe: Recipe,
    /// Keys of the text that are not recipe keys (a typo, an option of another
    /// version): ignored, as `base.distor` or `widgets[2].colour`.
    pub unknown: Vec<String>,
}

impl Recipe {
    pub fn from_toml(text: &str) -> Result<Recipe, RecipeError> {
        Ok(toml::from_str(text)?)
    }

    pub fn from_json(text: &str) -> Result<Recipe, RecipeError> {
        Ok(serde_json::from_str(text.trim_start_matches('\u{feff}'))?)
    }

    /// Read a recipe written in TOML or JSON (told apart by the content).
    /// Every key is optional: a missing one keeps its default value.
    pub fn parse(text: &str) -> Result<Recipe, RecipeError> {
        Ok(Recipe::parse_over(&Recipe::default(), text)?.recipe)
    }

    /// Read a recipe in TOML or JSON on top of `base`: the keys of the text
    /// replace those of `base` (tables merge key by key, lists are replaced),
    /// the others keep `base`'s values. `base` is usually a new recipe with a
    /// theme applied, so a short JSON (a distribution, a few apps) gets a
    /// complete desktop.
    pub fn parse_over(base: &Recipe, text: &str) -> Result<Parsed, RecipeError> {
        // Parsing the text alone gives errors with a line and a column…
        let (alone, input): (Recipe, serde_json::Value) = match Format::sniff(text) {
            Format::Json => (Recipe::from_json(text)?, serde_json::from_str(text.trim_start_matches('\u{feff}'))?),
            Format::Toml => (Recipe::from_toml(text)?, toml::from_str(text)?),
        };
        let unknown = unknown_keys(&input, &serde_json::to_value(&alone)?);
        // …and on top of a base that is not the default one, a merge.
        let recipe = if *base == Recipe::default() {
            alone
        } else {
            let mut merged = serde_json::to_value(base)?;
            merge(&mut merged, input);
            serde_json::from_value(merged)?
        };
        Ok(Parsed { recipe, unknown })
    }

    /// JSON, with the `$schema` that editors use to complete and check it.
    pub fn to_json(&self) -> Result<String, RecipeError> {
        let body = serde_json::to_string_pretty(self)?;
        Ok(format!("{{\n  \"$schema\": \"{SCHEMA_URL}\",{}\n", &body[1..]))
    }

    /// In the format of a file name (`*.json` or TOML).
    pub fn to_format(&self, format: Format) -> Result<String, RecipeError> {
        match format {
            Format::Json => self.to_json(),
            Format::Toml => self.to_toml(),
        }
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
        let an = &mut self.appearance.animations;
        an.speed = an.speed.clamp(0.1, 5.0);
        an.border_loop_seconds = an.border_loop_seconds.clamp(0.5, 120.0);
        for c in &mut an.curves {
            c.name.retain(|ch| ch.is_ascii_alphanumeric() || ch == '_');
            c.points[0] = c.points[0].clamp(0.0, 1.0);
            c.points[2] = c.points[2].clamp(0.0, 1.0);
            c.points[1] = c.points[1].clamp(-2.0, 3.0);
            c.points[3] = c.points[3].clamp(-2.0, 3.0);
            c.mass = c.mass.clamp(0.01, 100.0);
            c.stiffness = c.stiffness.clamp(1.0, 2000.0);
            c.damping = c.damping.clamp(0.1, 200.0);
        }
        for e in &mut an.events {
            e.duration_ms = e.duration_ms.clamp(10, 10_000);
        }
        let bg = &mut self.appearance.background;
        bg.interval_min = bg.interval_min.clamp(1, 24 * 60);
        bg.transition_ms = bg.transition_ms.min(10_000);
        bg.speed = bg.speed.clamp(0.05, 10.0);
        bg.sensitivity = bg.sensitivity.clamp(0.1, 5.0);
        bg.fps = bg.fps.clamp(5, 144);
        bg.slides.retain(|s| !s.trim().is_empty());
        let fx = &mut self.appearance.effects;
        fx.rounding_power = fx.rounding_power.clamp(1.0, 10.0);
        fx.shadow_power = fx.shadow_power.clamp(1, 4);
        fx.dim_strength = fx.dim_strength.clamp(0.0, 1.0);
        fx.blur_speed = fx.blur_speed.clamp(0.05, 10.0);
        fx.blur_intensity = fx.blur_intensity.clamp(0.0, 4.0);
        fx.wobble_intensity = fx.wobble_intensity.clamp(0.0, 2.0);
        self.appearance.windows.opacity_active = self.appearance.windows.opacity_active.clamp(0.1, 1.0);
        self.appearance.windows.opacity_inactive = self.appearance.windows.opacity_inactive.clamp(0.1, 1.0);
        self.appearance.terminal.opacity = self.appearance.terminal.opacity.clamp(0.1, 1.0);
    }
}

/// The keys of `input` that `known` (the recipe it gave, serialized again) does
/// not have, as paths: `base.distor`, `widgets[2].colour`. Values that do not
/// serialize (empty, false, null) are not reported, nor `$schema`.
fn unknown_keys(input: &serde_json::Value, known: &serde_json::Value) -> Vec<String> {
    fn blank(v: &serde_json::Value) -> bool {
        match v {
            serde_json::Value::Null => true,
            serde_json::Value::Bool(b) => !b,
            serde_json::Value::String(s) => s.is_empty(),
            serde_json::Value::Array(a) => a.is_empty(),
            serde_json::Value::Object(o) => o.values().all(blank),
            serde_json::Value::Number(_) => false,
        }
    }
    fn walk(path: &str, input: &serde_json::Value, known: &serde_json::Value, out: &mut Vec<String>) {
        match (input, known) {
            (serde_json::Value::Object(i), serde_json::Value::Object(k)) => {
                for (key, value) in i {
                    if path.is_empty() && key == "$schema" {
                        continue;
                    }
                    let p = if path.is_empty() { key.clone() } else { format!("{path}.{key}") };
                    match k.get(key) {
                        Some(known) => walk(&p, value, known, out),
                        None if blank(value) => {}
                        None => out.push(p),
                    }
                }
            }
            (serde_json::Value::Array(i), serde_json::Value::Array(k)) => {
                for (n, (value, known)) in i.iter().zip(k).enumerate() {
                    walk(&format!("{path}[{n}]"), value, known, out);
                }
            }
            _ => {}
        }
    }
    let mut out = Vec::new();
    walk("", input, known, &mut out);
    out
}

/// Put `top` over `base`: objects merge key by key, anything else replaces.
fn merge(base: &mut serde_json::Value, top: serde_json::Value) {
    match (base, top) {
        (serde_json::Value::Object(b), serde_json::Value::Object(t)) => {
            for (key, value) in t {
                if key == "$schema" {
                    continue;
                }
                match b.get_mut(&key) {
                    Some(slot) => merge(slot, value),
                    None => {
                        b.insert(key, value);
                    }
                }
            }
        }
        (slot, value) => *slot = value,
    }
}

/// The JSON Schema of a recipe (`docs/recipe.schema.json`): every key, its
/// type, its documentation and its default value.
pub fn json_schema() -> serde_json::Value {
    let mut schema = serde_json::to_value(schemars::schema_for!(Recipe)).unwrap_or_default();
    if let Some(o) = schema.as_object_mut() {
        o.insert("$id".into(), SCHEMA_URL.into());
        o.insert("title".into(), "Linux Factory recipe".into());
        if let Some(props) = o.get_mut("properties").and_then(|p| p.as_object_mut()) {
            props.insert(
                "$schema".into(),
                serde_json::json!({ "type": "string", "description": "URL of this schema, for editors." }),
            );
        }
    }
    schema
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_round_trip() {
        let mut r = Recipe::default();
        r.meta.name = "Json OS".into();
        r.widgets.push(Widget::default());
        r.normalize();
        let text = r.to_json().unwrap();
        assert!(text.starts_with("{\n  \"$schema\": \""), "{text}");
        let back = Recipe::parse(&text).unwrap();
        assert_eq!(back, r);
        let parsed = Recipe::parse_over(&Recipe::default(), &text).unwrap();
        assert!(parsed.unknown.is_empty(), "{:?}", parsed.unknown);
    }

    #[test]
    fn toml_and_json_are_told_apart() {
        assert_eq!(Format::sniff("  {\"meta\":{}}"), Format::Json);
        assert_eq!(Format::sniff("\u{feff}{}"), Format::Json);
        assert_eq!(Format::sniff("[meta]\nname = \"x\""), Format::Toml);
        assert_eq!(Format::of_path(std::path::Path::new("a/b.JSON")), Format::Json);
        assert_eq!(Format::of_path(std::path::Path::new("b.lf.toml")), Format::Toml);
        let r = Recipe::parse("[meta]\nname = \"T\"\n").unwrap();
        assert_eq!(r.meta.name, "T");
        let r = Recipe::parse(r#"{"meta": {"name": "J"}}"#).unwrap();
        assert_eq!(r.meta.name, "J");
    }

    #[test]
    fn partial_json_keeps_defaults_and_reports_unknown_keys() {
        let text = r#"{
            "$schema": "x",
            "meta": { "name": "Partial", "colour": "red" },
            "dotfiles": [],
            "widgetz": [1],
            "widgets": [ { "kind": "clock", "sise": 3 } ]
        }"#;
        let p = Recipe::parse_over(&Recipe::default(), text).unwrap();
        assert_eq!(p.recipe.meta.name, "Partial");
        assert_eq!(p.recipe.base, Base::default());
        assert_eq!(p.unknown, vec!["meta.colour", "widgets[0].sise", "widgetz"]);
    }

    #[test]
    fn parse_over_merges_on_the_base() {
        let mut base = Recipe::default();
        base.meta.name = "Base".into();
        base.meta.version = "9".into();
        base.widgets.push(Widget::default());
        let p = Recipe::parse_over(&base, r#"{"meta": {"name": "Top"}, "widgets": []}"#).unwrap();
        assert_eq!(p.recipe.meta.name, "Top");
        assert_eq!(p.recipe.meta.version, "9");
        assert!(p.recipe.widgets.is_empty(), "lists are replaced");
        let p = Recipe::parse_over(&base, "[meta]\nname = \"Toml\"\n").unwrap();
        assert_eq!(p.recipe.meta.name, "Toml");
        assert_eq!(p.recipe.widgets.len(), 1);
    }

    #[test]
    fn bad_json_says_where() {
        let e = Recipe::parse("{\n  \"meta\": {\"name\": 3}\n}").unwrap_err().to_string();
        assert!(e.contains("line 2"), "{e}");
    }

    #[test]
    fn committed_schema_is_up_to_date() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/recipe.schema.json");
        let fresh = serde_json::to_string_pretty(&json_schema()).unwrap() + "\n";
        if std::env::var_os("LF_BLESS").is_some() {
            std::fs::write(&path, &fresh).unwrap();
        }
        // Git on Windows may check the file out with CRLF line endings.
        let committed = std::fs::read_to_string(&path).unwrap_or_default().replace("\r\n", "\n");
        assert!(
            committed == fresh,
            "docs/recipe.schema.json is stale: run `LF_BLESS=1 cargo test -p lf-core committed_schema` (or `lf schema > docs/recipe.schema.json`)"
        );
    }
}
