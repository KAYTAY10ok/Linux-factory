//! Turns a recipe into concrete components and package lists for its distribution.

use crate::catalog::{Catalog, Source};
use crate::recipe::*;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

/// Concrete choices once `auto` values and distro availability are taken into account.
#[derive(Debug, Clone, Serialize)]
pub struct Components {
    pub display_manager: DisplayManager,
    pub lock_screen: LockScreen,
    /// `hypridle`, `swayidle` or empty.
    pub idle_daemon: String,
    /// Quickshell is needed (widgets, dock or quickshell bar) and available.
    pub quickshell: bool,
    /// Quickshell is wanted but not installable on this distro.
    pub quickshell_missing: bool,
    /// Quickshell draws the wallpaper (slideshow, animated or reactive).
    pub live_wallpaper: bool,
    pub bar_engine: Option<BarEngine>,
    pub terminal_cmd: String,
    pub launcher_cmd: String,
    pub file_manager_cmd: String,
    pub browser_cmd: String,
    pub hyprland: bool,
    /// Initramfs generator once `auto` is resolved.
    pub initramfs: Initramfs,
    /// Name of the NTP service (`systemd-timesyncd.service`, `chronyd.service`).
    pub ntp_service: String,
}

/// Initramfs generator a distribution uses by default.
pub fn default_initramfs(distro: Distro) -> Initramfs {
    match distro {
        Distro::Arch => Initramfs::Mkinitcpio,
        Distro::Fedora => Initramfs::Dracut,
        Distro::Debian | Distro::Ubuntu => Initramfs::InitramfsTools,
    }
}

/// Packages for the NVIDIA driver, or `None` when it is installed at first boot.
pub fn nvidia_packages(recipe: &Recipe, catalog: &Catalog) -> Option<Vec<String>> {
    let d = recipe.base.distro;
    match d {
        Distro::Arch => {
            if recipe.base.kernel == Kernel::Default {
                Some(vec!["nvidia-open".into(), "nvidia-utils".into()])
            } else {
                let kernel = catalog
                    .distro(d)
                    .kernels
                    .get(recipe.base.kernel.as_str())
                    .and_then(|k| k.first().cloned())
                    .unwrap_or_else(|| "linux".into());
                Some(vec!["nvidia-open-dkms".into(), "nvidia-utils".into(), format!("{kernel}-headers")])
            }
        }
        Distro::Debian if recipe.system.package_manager.nonfree => {
            Some(vec!["nvidia-driver".into(), "firmware-misc-nonfree".into(), "linux-headers-amd64".into()])
        }
        Distro::Ubuntu => Some(vec!["ubuntu-drivers-common".into()]),
        _ => None,
    }
}

/// Everything to install, grouped by method.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Resolved {
    pub native: BTreeSet<String>,
    pub backports: BTreeSet<String>,
    pub flatpak: BTreeSet<String>,
    pub pipx: BTreeSet<String>,
    pub scripts: BTreeSet<String>,
    pub aur: BTreeSet<String>,
    pub copr: BTreeMap<String, BTreeSet<String>>,
    /// App ids that cannot be installed on this distro.
    pub unavailable: Vec<String>,
    /// Where each requested app comes from (for UI badges).
    pub sources: BTreeMap<String, Source>,
    pub multilib: bool,
    /// Processor architecture the packages are resolved for.
    #[serde(skip)]
    pub arch: CpuArch,
}

impl Resolved {
    pub fn needs_firstboot_network(&self) -> bool {
        !(self.flatpak.is_empty()
            && self.pipx.is_empty()
            && self.scripts.is_empty()
            && self.aur.is_empty()
            && self.copr.is_empty())
    }

    fn add_source(&mut self, id: &str, src: &Source) {
        match src {
            Source::Native { packages } => self.native.extend(packages.iter().cloned()),
            Source::Backports { packages } => self.backports.extend(packages.iter().cloned()),
            Source::Flatpak { id } => {
                self.flatpak.insert(id.clone());
            }
            Source::Pipx { name } => {
                self.pipx.insert(name.clone());
            }
            Source::Script { id } => {
                self.scripts.insert(id.clone());
            }
            Source::Aur { packages } => self.aur.extend(packages.iter().cloned()),
            Source::Copr { repo, packages } => {
                self.copr.entry(repo.clone()).or_default().extend(packages.iter().cloned());
            }
            Source::Unavailable => {
                if !self.unavailable.iter().any(|u| u == id) {
                    self.unavailable.push(id.to_string());
                }
            }
        }
    }

    /// Add a catalog app. Returns its source.
    pub fn add_app(&mut self, catalog: &Catalog, id: &str, distro: Distro) -> Source {
        let Some(app) = catalog.app(id) else {
            let s = Source::Unavailable;
            self.add_source(id, &s);
            return s;
        };
        let src = if app.x86_only && self.arch != CpuArch::X86_64 { Source::Unavailable } else { app.source(distro) };
        if app.multilib && distro == Distro::Arch && src.is_build_time() {
            self.multilib = true;
        }
        self.add_source(id, &src);
        self.sources.insert(id.to_string(), src.clone());
        src
    }
}

fn available(catalog: &Catalog, id: &str, distro: Distro) -> bool {
    catalog.app(id).is_some_and(|a| a.source(distro).is_available())
}

pub fn components(recipe: &Recipe, catalog: &Catalog) -> Components {
    let d = recipe.base.distro;
    let env = recipe.desktop.environment;
    let hyprland = env == Environment::Hyprland;
    let display_manager = match recipe.desktop.display_manager {
        DisplayManager::Auto => match env {
            Environment::Gnome => DisplayManager::Gdm,
            Environment::None => DisplayManager::None,
            Environment::Plasma => DisplayManager::Sddm,
            // greetd + tuigreet: tiny, no X server needed, reliable in VMs.
            Environment::Hyprland => DisplayManager::Greetd,
        },
        DisplayManager::Ly if !available(catalog, "ly", d) => DisplayManager::Greetd,
        other => other,
    };
    let lock_screen = match recipe.desktop.lock_screen {
        LockScreen::Auto | LockScreen::Hyprlock if hyprland => {
            if available(catalog, "hyprlock", d) {
                LockScreen::Hyprlock
            } else {
                LockScreen::Swaylock
            }
        }
        LockScreen::Auto => LockScreen::None,
        other => other,
    };
    let idle_daemon = if !hyprland || !recipe.desktop.idle.enabled {
        String::new()
    } else if available(catalog, "hypridle", d) {
        "hypridle".into()
    } else {
        "swayidle".into()
    };
    let wants_qs = hyprland
        && ((recipe.bar.enabled && recipe.bar.engine == BarEngine::Quickshell)
            || !recipe.widgets.is_empty()
            || recipe.dock.enabled);
    let qs_ok = available(catalog, "quickshell", d);
    let live_wallpaper = hyprland && qs_ok && recipe.appearance.background.mode != WallpaperMode::Image;
    let bar_engine = if !hyprland || !recipe.bar.enabled {
        None
    } else if recipe.bar.engine == BarEngine::Quickshell && !qs_ok {
        Some(BarEngine::Waybar)
    } else {
        Some(recipe.bar.engine)
    };
    let terminal_cmd = recipe.desktop.terminal.as_str().to_string();
    let launcher_cmd = match recipe.desktop.launcher {
        Launcher::Fuzzel => "fuzzel".into(),
        Launcher::Rofi => "rofi -show drun".into(),
        Launcher::Wofi => "wofi --show drun".into(),
    };
    let file_manager_cmd = match recipe.desktop.file_manager {
        FileManager::Yazi => format!("{terminal_cmd} -e yazi"),
        fm => fm.as_str().to_string(),
    };
    let apps = catalog.expand_apps(&recipe.packages);
    let browser_cmd = ["firefox", "librewolf", "brave", "chromium"]
        .iter()
        .find(|b| apps.iter().any(|a| a == *b))
        .and_then(|b| catalog.app(b).map(|a| a.launch_command(b, d)))
        .unwrap_or_else(|| "xdg-open https://".into());
    let ntp_service = if d == Distro::Fedora { "chronyd.service" } else { "systemd-timesyncd.service" }.to_string();
    Components {
        initramfs: match recipe.system.kernel.initramfs {
            Initramfs::Auto => default_initramfs(d),
            other => other,
        },
        ntp_service,
        display_manager,
        lock_screen,
        idle_daemon,
        quickshell: (wants_qs && qs_ok) || live_wallpaper,
        quickshell_missing: wants_qs && !qs_ok,
        live_wallpaper,
        bar_engine,
        terminal_cmd,
        launcher_cmd,
        file_manager_cmd,
        browser_cmd,
        hyprland,
    }
}

/// A video file Quickshell plays with QtMultimedia (GIFs need nothing more).
pub fn is_video(path: &str) -> bool {
    let p = path.to_ascii_lowercase();
    [".mp4", ".webm", ".mkv", ".mov", ".m4v", ".avi"].iter().any(|e| p.ends_with(e))
}

/// First word of a startup command, if it names a catalog app.
pub fn startup_app_id<'a>(catalog: &Catalog, command: &'a str) -> Option<&'a str> {
    let first = command.split_whitespace().next()?;
    if catalog.app(first).is_some() {
        return Some(first);
    }
    // Known binary → app id aliases.
    match first {
        "nvim" => Some("neovim"),
        "obs" => Some("obs"),
        _ => None,
    }
}

/// Resolve every package needed by the recipe.
pub fn resolve(recipe: &Recipe, catalog: &Catalog) -> Resolved {
    let d = recipe.base.distro;
    let info = catalog.distro(d);
    let comps = components(recipe, catalog);
    let mut r = Resolved { arch: recipe.base.arch, ..Default::default() };

    // Base system, kernel, bootloader, microcode.
    r.native.extend(info.base.iter().cloned());
    let kernel = info.kernels.get(recipe.base.kernel.as_str()).or_else(|| info.kernels.get("default"));
    if let Some(k) = kernel {
        r.native.extend(k.iter().cloned());
    }
    let bl = match recipe.disk.bootloader {
        Bootloader::Grub => "grub",
        _ => "systemd-boot",
    };
    if let Some(b) = info.bootloaders.get(bl) {
        r.native.extend(b.iter().cloned());
    }
    if recipe.base.microcode {
        r.native.extend(info.microcode.iter().cloned());
    }
    r.native.extend(info.locale_packages.iter().cloned());
    if d == Distro::Fedora {
        let lang = recipe.base.locale.split(['_', '.']).next().unwrap_or("en");
        r.native.insert(format!("glibc-langpack-{lang}"));
        if lang != "en" {
            r.native.insert("glibc-langpack-en".into());
        }
    }

    let add = |id: &str, r: &mut Resolved| {
        r.add_app(catalog, id, d);
    };

    // System architecture.
    let sys = &recipe.system;
    match sys.privilege {
        Privilege::Sudo => add("sudo", &mut r),
        Privilege::Doas => add("doas", &mut r),
        Privilege::Run0 => {}
    }
    add(comps.initramfs.as_str(), &mut r);
    match sys.network.manager {
        NetManager::NetworkManager => add("networkmanager", &mut r),
        NetManager::Networkd => add("networkd", &mut r),
        NetManager::None => {}
    }
    match sys.network.wifi {
        WifiBackend::WpaSupplicant => add("wpa-supplicant", &mut r),
        WifiBackend::Iwd => add("iwd", &mut r),
        WifiBackend::None => {}
    }
    match sys.audio.server {
        AudioServer::Pipewire => add("audio", &mut r),
        AudioServer::Pulseaudio => add("pulseaudio", &mut r),
        AudioServer::None => {}
    }
    if sys.audio.bluetooth {
        add("bluetooth", &mut r);
    }
    if sys.ntp {
        add("timesync", &mut r);
    }
    if sys.oomd {
        add("oomd", &mut r);
    }
    for drv in &sys.graphics.drivers {
        match drv {
            GpuDriver::Amd => add("gpu-amd", &mut r),
            GpuDriver::Intel => add("gpu-intel", &mut r),
            GpuDriver::Vm => add("gpu-vm", &mut r),
            GpuDriver::Nvidia => {
                if let Some(p) = nvidia_packages(recipe, catalog) {
                    r.native.extend(p);
                }
            }
        }
    }
    if sys.package_manager.nonfree && d == Distro::Debian {
        add("firmware-nonfree", &mut r);
    }
    if d == Distro::Arch {
        match sys.package_manager.aur_helper {
            AurHelper::Paru => {
                r.aur.insert("paru-bin".into());
            }
            AurHelper::Yay => {
                r.aur.insert("yay-bin".into());
            }
            AurHelper::None => {}
        }
        if sys.package_manager.multilib {
            r.multilib = true;
        }
    }

    // Desktop.
    match recipe.desktop.environment {
        Environment::Hyprland => {
            for id in ["hyprland", "wayland-utils", "fonts", "nerd-font", "papirus", "breeze-cursor", "swaybg"] {
                add(id, &mut r);
            }
            if recipe.system.network.manager == NetManager::NetworkManager {
                add("nm-applet", &mut r);
            }
            if recipe.system.audio.bluetooth {
                add("blueman", &mut r);
            }
            if comps.bar_engine == Some(BarEngine::Waybar) {
                add("waybar", &mut r);
            }
            if comps.quickshell {
                add("quickshell", &mut r);
            }
            add(recipe.desktop.launcher.as_str(), &mut r);
            add(recipe.desktop.notifications.as_str(), &mut r);
            add(recipe.desktop.file_manager.as_str(), &mut r);
            match comps.lock_screen {
                LockScreen::Hyprlock => {
                    add("hyprlock", &mut r);
                    if recipe.appearance.lock.layout == LockLayout::Dashboard {
                        add("playerctl", &mut r);
                    }
                }
                LockScreen::Swaylock => add("swaylock", &mut r),
                _ => {}
            }
            if !comps.idle_daemon.is_empty() {
                add(&comps.idle_daemon.clone(), &mut r);
            }
        }
        Environment::Plasma => add("plasma", &mut r),
        Environment::Gnome => add("gnome", &mut r),
        Environment::None => {}
    }
    if recipe.desktop.environment != Environment::None {
        add(recipe.desktop.terminal.as_str(), &mut r);
        if recipe.desktop.environment != Environment::Hyprland {
            add("fonts", &mut r);
        }
    }
    match comps.display_manager {
        DisplayManager::Sddm => add("sddm", &mut r),
        DisplayManager::Gdm => add("gdm", &mut r),
        DisplayManager::Greetd => add("greetd", &mut r),
        DisplayManager::Ly => add("ly", &mut r),
        _ => {}
    }

    // Shells & prompt.
    add(recipe.desktop.shell.as_str(), &mut r);
    for u in &recipe.users {
        if let Some(s) = u.shell {
            add(s.as_str(), &mut r);
        }
    }
    if recipe.desktop.prompt == Prompt::Starship {
        add("starship", &mut r);
    }
    let fastfetch_used = recipe.appearance.terminal.fetch_on_open
        || recipe.startup.iter().any(|s| s.command.split_whitespace().next() == Some("fastfetch"));
    if fastfetch_used {
        add("fastfetch", &mut r);
    }
    if recipe.appearance.boot.plymouth {
        add("plymouth", &mut r);
    }
    let bg = &recipe.appearance.background;
    if comps.quickshell
        && (recipe.widgets.iter().any(|w| w.kind == WidgetKind::Visualizer)
            || (comps.live_wallpaper && bg.mode == WallpaperMode::Reactive))
    {
        add("cava", &mut r);
    }
    let quickshell_bar = comps.bar_engine == Some(BarEngine::Quickshell) && recipe.bar.enabled;
    if comps.quickshell
        && (recipe.widgets.iter().any(|w| w.kind == WidgetKind::Battery)
            || (quickshell_bar
                && [&recipe.bar.left, &recipe.bar.center, &recipe.bar.right]
                    .iter()
                    .any(|s| s.contains(&BarModule::Battery))))
    {
        add("upower", &mut r);
    }
    // Widgets showing Chinese, Japanese or Korean text, or set in a CJK font.
    if comps.quickshell
        && recipe
            .widgets
            .iter()
            .any(|w| w.options.iter().any(|(k, v)| (k == "font" && v.contains("CJK")) || v.chars().any(is_cjk)))
    {
        add("fonts-cjk", &mut r);
    }
    if comps.live_wallpaper && bg.mode == WallpaperMode::Animated && is_video(&bg.video) {
        add("qt-multimedia", &mut r);
    }

    // Storage.
    match recipe.disk.filesystem {
        Filesystem::Ext4 => {
            r.native.insert("e2fsprogs".into());
        }
        Filesystem::Xfs => {
            r.native.insert("xfsprogs".into());
        }
        _ => {}
    }
    // Live media and systems that grow to fill their disk (sfdisk is in `fdisk` on Debian).
    if recipe.output.is_live() {
        r.native.extend(info.live.packages.iter().cloned());
    }
    if (recipe.output.is_live() || crate::gen::live::grows(recipe)) && matches!(d, Distro::Debian | Distro::Ubuntu) {
        r.native.insert("fdisk".into());
    }
    if recipe.disk.filesystem == Filesystem::Btrfs {
        add("btrfs-progs", &mut r);
        if recipe.disk.snapshots {
            add("snapper", &mut r);
        }
    }
    if recipe.disk.swap == Swap::Zram {
        add("zram", &mut r);
    }
    if recipe.disk.encryption {
        add("cryptsetup", &mut r);
        // Debian 12 still ships systemd-cryptsetup inside systemd.
        if d == Distro::Debian && recipe.base.release == "bookworm" {
            r.native.remove("systemd-cryptsetup");
        }
    }

    // Security.
    let s = &recipe.security;
    match s.firewall.backend {
        FirewallBackend::Nftables => add("nftables", &mut r),
        FirewallBackend::Ufw => add("ufw", &mut r),
        FirewallBackend::Firewalld => add("firewalld", &mut r),
        FirewallBackend::None => {}
    }
    if s.dns.provider != DnsProvider::System {
        add("resolved", &mut r);
        if s.dns.protocol == DnsProtocol::Doh {
            add("dnscrypt-proxy", &mut r);
        }
    }
    if s.apparmor && d != Distro::Fedora {
        add("apparmor", &mut r);
    }
    if s.fail2ban {
        add("fail2ban", &mut r);
    }
    if s.usbguard {
        add("usbguard", &mut r);
    }
    if s.firejail {
        add("firejail", &mut r);
    }
    if s.wireguard {
        add("wireguard", &mut r);
    }
    if s.tor {
        add("tor", &mut r);
    }
    if s.ssh_server {
        add("openssh", &mut r);
    }
    if s.auto_updates && d != Distro::Arch {
        add("auto-updates", &mut r);
    }

    // User apps: packs, explicit apps, startup scene, dock.
    for id in catalog.expand_apps(&recipe.packages) {
        add(&id, &mut r);
    }
    for st in &recipe.startup {
        if let Some(id) = startup_app_id(catalog, &st.command) {
            add(id, &mut r);
        }
    }
    if recipe.dock.enabled {
        for a in &recipe.dock.apps {
            if catalog.app(a).is_some() {
                add(a, &mut r);
            }
        }
    }
    if let Some(extra) = recipe.packages.extra.get(d.as_str()) {
        r.native.extend(extra.iter().cloned());
    }
    r.flatpak.extend(recipe.packages.flatpak.iter().cloned());
    r.pipx.extend(recipe.packages.pipx.iter().cloned());

    // Installers needed for first-boot sources.
    if !r.flatpak.is_empty() {
        add("flatpak", &mut r);
    }
    if !r.pipx.is_empty() {
        add("pipx", &mut r);
    }
    if !r.aur.is_empty() {
        r.native.insert("base-devel".into());
        r.native.insert("git".into());
    }
    if d == Distro::Fedora && !r.copr.is_empty() {
        r.native.insert("dnf-plugins-core".into());
    }
    // Another processor: renamed packages, x86-only ones left out. The user's
    // own extra packages are kept as written.
    if recipe.base.arch != CpuArch::X86_64 {
        let user: BTreeSet<&String> = recipe.packages.extra.get(d.as_str()).into_iter().flatten().collect();
        r.native = std::mem::take(&mut r.native)
            .into_iter()
            .filter_map(|p| if user.contains(&p) { Some(p) } else { info.package_for(recipe.base.arch, &p) })
            .collect();
        r.backports = std::mem::take(&mut r.backports)
            .into_iter()
            .filter_map(|p| info.package_for(recipe.base.arch, &p))
            .collect();
    }
    r
}

/// Han, kana, hangul and full-width forms.
fn is_cjk(c: char) -> bool {
    matches!(c as u32, 0x3000..=0x30FF | 0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xAC00..=0xD7AF | 0xF900..=0xFAFF | 0xFF00..=0xFFEF)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_every_theme_on_every_distro() {
        let c = Catalog::get();
        for t in &c.themes {
            for d in Distro::ALL {
                let mut rec = Recipe::from_theme(&t.theme.id);
                rec.base.distro = *d;
                let res = resolve(&rec, c);
                assert!(!res.native.is_empty());
                assert!(res.native.iter().all(|p| !p.trim().is_empty()));
            }
        }
    }

    #[test]
    fn quickshell_falls_back_on_debian() {
        let c = Catalog::get();
        let mut rec = Recipe::from_theme("glass-mac");
        rec.base.distro = Distro::Debian;
        let comps = components(&rec, c);
        assert!(comps.quickshell_missing);
        assert_eq!(comps.bar_engine, Some(BarEngine::Waybar));
        rec.base.distro = Distro::Arch;
        let comps = components(&rec, c);
        assert!(comps.quickshell);
    }

    #[test]
    fn cjk_text_brings_its_fonts() {
        let c = Catalog::get();
        let mut rec = Recipe::from_theme("glass-mac");
        rec.base.distro = Distro::Arch;
        assert!(!resolve(&rec, c).native.contains("noto-fonts-cjk"));
        let mut w = crate::recipe::Widget { kind: WidgetKind::Notes, ..Default::default() };
        w.options.insert("title".into(), "夏の記憶".into());
        rec.widgets.push(w);
        assert!(resolve(&rec, c).native.contains("noto-fonts-cjk"));
        rec.base.distro = Distro::Fedora;
        assert!(resolve(&rec, c).native.contains("google-noto-sans-cjk-fonts"));
        // Or a CJK family for Latin text.
        rec.widgets[0].options.clear();
        rec.widgets[0].options.insert("font".into(), "Noto Serif CJK JP".into());
        assert!(resolve(&rec, c).native.contains("google-noto-serif-cjk-fonts"));
    }

    #[test]
    fn steam_enables_multilib_on_arch() {
        let c = Catalog::get();
        let mut rec = Recipe::default();
        rec.packages.packs.push("gaming".into());
        assert!(resolve(&rec, c).multilib);
        rec.base.distro = Distro::Ubuntu;
        let res = resolve(&rec, c);
        assert!(!res.multilib);
        assert!(res.flatpak.contains("com.valvesoftware.Steam"));
    }
}
