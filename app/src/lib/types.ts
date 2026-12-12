// Shapes returned by the engine. The recipe mirrors lf-core's `Recipe` (serde JSON).

export type Lang = 'fr' | 'en';
export interface I18n { fr: string; en: string }

export interface Palette {
  background: string; surface: string; foreground: string; muted: string;
  accent: string; accent2: string; urgent: string; terminal?: string[];
}

export interface Widget {
  id: string; kind: string; x: number; y: number; w: number; h: number;
  style: string; options: Record<string, string>;
}

/** One choice of a widget setting. */
export interface OptChoice { value: string; fr: string; en: string }
/** One widget setting, as the engine describes it (lf-core widgets.rs). */
export interface WidgetOpt {
  key: string;
  type: 'bool' | 'int' | 'float' | 'choice' | 'multi' | 'text' | 'long_text' | 'font' | 'color' | 'image' | 'apps';
  min?: number; max?: number; step?: number;
  choices?: OptChoice[];
  /** Value when unset; empty: the theme's. */
  default: string;
  fr: string; en: string;
  hint_fr?: string; hint_en?: string;
}
export interface WidgetSchema {
  kinds: Record<string, { options: WidgetOpt[]; size: [number, number] }>;
  /** The card's settings, shared by every widget. */
  common: WidgetOpt[];
  /** Font families installed with the desktop. */
  fonts?: string[];
}

export interface StartupApp {
  command: string; terminal: boolean; keep_shell: boolean; workspace: number;
  placement: 'tile' | 'float'; x: number; y: number; w: number; h: number;
}

export interface User {
  name: string; full_name: string; password?: string | null; password_hash?: string | null;
  admin: boolean; shell?: string | null; autologin: boolean;
}

export interface Recipe {
  meta: { schema: number; name: string; version: string; author: string; description: string };
  base: { distro: string; release: string; arch: string; kernel: string; hostname: string; locale: string; keymap: string; timezone: string; microcode: boolean };
  users: User[];
  disk: {
    filesystem: string; encryption: boolean; bootloader: string; secure_boot: boolean; snapshots: boolean; swap: string;
    swap_size_gb: number; size_gb: number; esp_size_mb: number; home_partition: boolean; home_size_gb: number;
    subvolumes: string[]; mount_options: string;
  };
  system: SystemConfig;
  desktop: {
    environment: string; display_manager: string; terminal: string; shell: string; prompt: string; launcher: string;
    notifications: string; file_manager: string; lock_screen: string;
    idle: { enabled: boolean; lock_after_min: number; screen_off_after_min: number };
  };
  appearance: {
    theme: string; wallpaper: string; palette_from_wallpaper: boolean; dark: boolean; colors: Palette;
    fonts: { ui: string; mono: string; ui_size: number; mono_size: number };
    windows: {
      layout: string; gaps_in: number; gaps_out: number; border_width: number; rounding: number;
      border_active: string[]; border_inactive: string; border_angle: number; opacity_active: number; opacity_inactive: number;
      blur: boolean; blur_size: number; blur_passes: number; shadow: boolean; shadow_range: number; dim_inactive: boolean;
      snap: boolean;
    };
    animations: Animations;
    effects: Effects;
    background: Background;
    icons: { icon_theme: string; cursor_theme: string; cursor_size: number; gtk_theme: string };
    terminal: { opacity: number; padding: number; fastfetch_logo: string; fastfetch_style: string; fastfetch_image: string; fastfetch_text: string; fetch_on_open: boolean };
    boot: { plymouth: boolean; plymouth_theme: string; quiet: boolean };
    lock: { layout: string; blur: number; brightness: number; avatar: string };
  };
  bar: {
    enabled: boolean; engine: string; position: string; style: string; height: number; margin: number;
    opacity: number; frame: number; texture: string; texture_strength: number;
    left: string[]; center: string[]; right: string[]; weather_city: string; clock_24h: boolean;
  };
  dock: { enabled: boolean; position: string; icon_size: number; autohide: boolean; apps: string[] };
  widgets: Widget[];
  startup: StartupApp[];
  keybinds: { modifier: string; keyboard_layout: string; custom: { keys: string; action: string }[] };
  packages: { packs: string[]; apps: string[]; extra: Record<string, string[]>; flatpak: string[]; pipx: string[]; enable_flathub: boolean };
  security: {
    profile: string;
    firewall: { backend: string; allow_incoming: number[] };
    dns: { provider: string; protocol: string; dnssec: string; servers: string[]; nextdns_id: string };
    apparmor: boolean; fail2ban: boolean; mac_randomization: boolean; kernel_hardening: boolean; usbguard: boolean;
    firejail: boolean; auto_updates: boolean; ssh_server: boolean; wireguard: boolean; tor: boolean;
  };
  installer: { enabled: boolean; mode: string; ask_disk: boolean; ask_network: boolean; ask_user: boolean; ask_locale: boolean };
  output: {
    target: string;
    image_format: string;
    vm: { memory_mb: number; cpus: number; gl: boolean };
    iso: { label: string; ram_entry: boolean };
    usb: { mode: string; grow: boolean };
    install: { boot_entry: string };
  };
  extras: { factory_tool: boolean; firstboot_commands: string[] };
  dotfiles?: DotFile[];
}

export interface SystemConfig {
  kernel: { initramfs: string; cmdline: string[]; modules: string[]; blacklist: string[]; sysctl: Record<string, string> };
  boot: { timeout: number };
  network: { manager: string; wifi: string; ipv6: boolean; hosts: string[] };
  audio: { server: string; low_latency: boolean; bluetooth: boolean };
  graphics: { drivers: string[] };
  services: { enable: string[]; disable: string[]; mask: string[] };
  journal: { persistent: boolean; max_use_mb: number };
  privilege: string;
  ntp: boolean;
  oomd: boolean;
  environment: Record<string, string>;
  package_manager: { parallel_downloads: number; nonfree: boolean; multilib: boolean; aur_helper: string };
}

/** Architecture layers computed by the engine (`stack`). */
export type RiskLevel = 'safe' | 'low' | 'medium' | 'high' | 'critical';
export interface Risk { level: RiskLevel; breaks: I18n; recover: I18n }
export interface KnobChoice { value: string; label: I18n; risk: RiskLevel; why: I18n }
/** A quick option of an architecture component (see lf-core `knobs`). */
export interface Knob {
  id: string; label: I18n; help: I18n;
  kind: 'key' | 'cmdline' | 'sysctl' | 'member';
  target: string; item?: string; ty: 'bool' | 'number' | 'choice';
  choices: KnobChoice[]; min: number; max: number;
  value: string; default: string; risk: RiskLevel; why: I18n;
}
export interface StackNode {
  id: string; title: I18n; value: string; detail: I18n; section: string; keys: string[];
  packages: string[]; units: string[]; files: string[]; off: boolean;
  risk: Risk; knobs: Knob[];
}
export interface StackLayer { id: string; title: I18n; zone: 'user' | 'kernel' | 'boot' | 'storage' | 'hardware'; risk: RiskLevel; nodes: StackNode[] }
export interface Stack {
  name: string; distro: string; release: string; arch: string; layers: StackLayer[];
  totals: { packages: number; first_boot: number; units: number; files: number };
}

export type SourceSpec = string | string[] | null | undefined;
export interface AppInfo {
  name: string; category: string; hidden: boolean; desc: I18n;
  all?: SourceSpec; arch?: SourceSpec; debian?: SourceSpec; ubuntu?: SourceSpec; fedora?: SourceSpec;
  flatpak?: string | null; pipx?: string | null; script?: string | null; command?: string | null; icon?: string | null;
  terminal: boolean; multilib: boolean;
}
export interface GalleryEntry { id: string; name: I18n; desc: I18n; author: string; tags: string[]; file: string; preview: string[]; installed: boolean }
export interface DotfilesApp { id: string; name: string; files: number; bytes: number; skipped: number; replaces_generated: boolean }
export interface DotFile { path: string; text?: string; base64?: string; executable?: boolean }
export interface Pack { category: string; name: I18n; desc: I18n; apps: string[] }
export interface Theme {
  theme: { id: string; name: I18n; desc: I18n; author?: string; inspired_by: string; tags: string[]; suggested_packs: string[]; origin?: string; distro?: string };
  appearance: Recipe['appearance']; bar: Recipe['bar']; dock: Recipe['dock']; widgets: Widget[]; startup: StartupApp[];
}
export interface DistroInfo {
  name: string; logo: string; package_manager: string; default_release: string;
  releases: { id: string; name: string }[]; desc: I18n; kernels: Record<string, string[]>;
  admin_group: string; bootloaders: Record<string, string[]>; base: string[];
  /** ARM (aarch64) builds: renamed and x86-only packages; absent when the distribution has none. */
  aarch64?: { rename: Record<string, string>; drop: string[] } | null;
}
export interface Catalog {
  distros: Record<string, DistroInfo>;
  apps: Record<string, AppInfo>;
  categories: Record<string, { fr: string; en: string; icon: string }>;
  packs: Record<string, Pack>;
  themes: Theme[];
  wallpapers: { id: string; name: string; license: string }[];
}

export interface Issue { level: 'error' | 'warning' | 'info'; code: string; path: string; fr: string; en: string }
export interface PreviewFile { path: string; mode: number; size: number; text: string | null }
export interface Preview {
  ok: boolean; error?: string; image_id?: string; files?: PreviewFile[]; issues: Issue[];
  palette?: Palette; terminal?: string[]; components?: any; resolved?: any; stack?: Stack;
}
/** A disk as seen by the USB writer; `refused` says why it cannot be written. */
export interface UsbDevice {
  path: string; id: string; model: string; size: number; bus: string;
  removable: boolean; system: boolean; read_only: boolean; mounts: string[];
  refused: { fr: string; en: string } | null;
}

export interface BuildState {
  id: number; state: 'running' | 'done' | 'failed'; lines: string[]; next: number;
  dir: string; artifact: string | null; error: string | null;
}

export type Selection =
  | { kind: 'widget'; id: string }
  | { kind: 'window'; index: number }
  | { kind: 'bar' }
  | { kind: 'dock' }
  | null;

/** A custom animation curve: bezier (`points`) or spring. */
export interface Curve { name: string; kind: 'bezier' | 'spring'; points: [number, number, number, number]; mass: number; stiffness: number; damping: number }
/** One Hyprland animation set by hand. */
export interface AnimEvent { leaf: string; enabled: boolean; duration_ms: number; curve: string; style: string }
export interface Animations {
  enabled: boolean; preset: string; speed: number; window: string; workspace: string; layers: string;
  border_loop: boolean; border_loop_seconds: number; curves: Curve[]; events: AnimEvent[];
}
export interface Effects {
  blur_style: string; blur_speed: number; blur_intensity: number; blur_noise: number; blur_contrast: number;
  blur_brightness: number; blur_vibrancy: number; blur_xray: boolean; blur_popups: boolean; blur_layers: string[];
  rounding_power: number; shadow_color: string; shadow_offset: [number, number]; shadow_power: number; dim_strength: number;
  glow: boolean; glow_range: number; glow_color: string; wobble: boolean; wobble_intensity: number; motion_blur: boolean;
}
/** How the wallpaper moves: a still image, a slideshow, an animated scene or video, or effects reacting to the sound. */
export interface Background {
  mode: 'image' | 'slideshow' | 'animated' | 'reactive';
  slides: string[]; interval_min: number; shuffle: boolean; transition: 'fade' | 'slide' | 'zoom' | 'none'; transition_ms: number;
  video: string; scene: 'aurora' | 'waves' | 'particles' | 'gradient' | 'orbs'; speed: number;
  reactive: 'bars' | 'wave' | 'pulse' | 'glow'; sensitivity: number; fps: number; pause_fullscreen: boolean;
}
