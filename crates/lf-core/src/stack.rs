//! The system architecture as layers, from the hardware to the applications.
//!
//! Each node is one component of the image (bootloader, initramfs, network stack,
//! compositor…) with the recipe keys that drive it and what it produces:
//! packages, systemd units and generated files. `lf stack` prints it and the
//! editor draws it as an architecture diagram.

use crate::catalog::{Catalog, I18n, Source};
use crate::gen::{mkosi, system, BuildContext, Ctx};
use crate::knobs::{self, Knob, Level, Risk};
use crate::recipe::*;
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct Stack {
    pub name: String,
    pub distro: String,
    pub release: String,
    pub arch: String,
    /// Layers from the top (applications) to the bottom (hardware).
    pub layers: Vec<Layer>,
    pub totals: Totals,
}

#[derive(Debug, Clone, Serialize)]
pub struct Totals {
    pub packages: usize,
    pub first_boot: usize,
    pub units: usize,
    pub files: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct Layer {
    pub id: &'static str,
    pub title: I18n,
    /// `user` (user space), `kernel`, `boot`, `storage` or `hardware`.
    pub zone: &'static str,
    /// Highest risk of its components.
    pub risk: Level,
    pub nodes: Vec<Node>,
}

fn zone(layer: &str) -> &'static str {
    match layer {
        "kernel" => "kernel",
        "boot" => "boot",
        "storage" => "storage",
        "hardware" => "hardware",
        _ => "user",
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Node {
    pub id: &'static str,
    pub title: I18n,
    /// Main value, e.g. `systemd-boot`.
    pub value: String,
    /// Second line (bilingual).
    pub detail: I18n,
    /// Editor section holding its properties.
    pub section: &'static str,
    /// Recipe keys driving this component.
    pub keys: Vec<&'static str>,
    pub packages: Vec<String>,
    pub units: Vec<String>,
    pub files: Vec<String>,
    /// Component disabled.
    pub off: bool,
    /// How dangerous it is to change it.
    pub risk: Risk,
    /// Quick options, edited inline in the editor.
    pub knobs: Vec<Knob>,
}

fn i(fr: impl Into<String>, en: impl Into<String>) -> I18n {
    I18n { fr: fr.into(), en: en.into() }
}

struct B<'a> {
    cat: &'a Catalog,
    d: Distro,
    files: Vec<String>,
    units: Vec<String>,
}

impl B<'_> {
    /// Packages an app id brings on this distribution.
    fn pkgs(&self, ids: &[&str]) -> Vec<String> {
        let mut out = vec![];
        for id in ids {
            let Some(app) = self.cat.app(id) else { continue };
            match app.source(self.d) {
                Source::Native { packages } | Source::Backports { packages } => out.extend(packages),
                Source::Flatpak { id } => out.push(format!("flatpak:{id}")),
                Source::Pipx { name } => out.push(format!("pipx:{name}")),
                Source::Aur { packages } => out.extend(packages.into_iter().map(|p| format!("aur:{p}"))),
                Source::Copr { packages, .. } => out.extend(packages.into_iter().map(|p| format!("copr:{p}"))),
                Source::Script { id } => out.push(format!("script:{id}")),
                Source::Unavailable => {}
            }
        }
        out.dedup();
        out
    }
    /// Generated files whose path contains one of the patterns.
    fn files(&self, patterns: &[&str]) -> Vec<String> {
        self.files.iter().filter(|f| patterns.iter().any(|p| f.contains(p))).cloned().collect()
    }
    fn units(&self, patterns: &[&str]) -> Vec<String> {
        self.units.iter().filter(|u| patterns.iter().any(|p| u.starts_with(p))).cloned().collect()
    }
}

#[allow(clippy::too_many_arguments)]
fn node(
    id: &'static str,
    title: I18n,
    value: impl Into<String>,
    detail: I18n,
    section: &'static str,
    keys: &[&'static str],
    packages: Vec<String>,
    units: Vec<String>,
    files: Vec<String>,
) -> Node {
    Node {
        id,
        title,
        value: value.into(),
        detail,
        section,
        keys: keys.to_vec(),
        packages,
        units,
        files,
        off: false,
        risk: knobs::risk(id),
        knobs: vec![],
    }
}

fn on_off(v: bool) -> I18n {
    if v {
        i("activé", "enabled")
    } else {
        i("désactivé", "disabled")
    }
}

fn join<T: std::fmt::Display>(v: &[T], sep: &str) -> String {
    v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(sep)
}

/// Architecture of the image rendered in `bc` (a preview render is enough).
pub fn stack(recipe: &Recipe, catalog: &Catalog, bc: &BuildContext) -> Stack {
    let mut recipe = recipe.clone();
    recipe.normalize();
    let r = &recipe;
    let d = r.base.distro;
    let info = catalog.distro(d);
    let release = catalog.release_for(&r.base).to_string();
    let ctx = Ctx {
        recipe: r,
        catalog,
        comps: &bc.components,
        res: &bc.resolved,
        distro: d,
        release: release.clone(),
        palette: bc.palette.clone(),
        term: vec![],
        wallpaper: String::new(),
        slides: vec![],
        video: None,
        fastfetch_image: None,
        lock_avatar: None,
        widget_files: Default::default(),
    };
    let units = system::enabled_units(&ctx);
    let b = B { cat: catalog, d, files: bc.files.iter().map(|f| f.path.clone()).collect(), units: units.clone() };
    let comps = &bc.components;
    let res = &bc.resolved;
    let sys = &r.system;
    let sec = &r.security;

    // ── Applications ──
    let apps = catalog.expand_apps(&r.packages);
    let first_boot = res.flatpak.len()
        + res.pipx.len()
        + res.aur.len()
        + res.scripts.len()
        + res.copr.values().map(|v| v.len()).sum::<usize>();
    let mut sources = vec![];
    for (label, n) in [
        ("Flatpak", res.flatpak.len()),
        ("pipx", res.pipx.len()),
        ("AUR", res.aur.len()),
        ("COPR", res.copr.values().map(|v| v.len()).sum()),
        ("scripts", res.scripts.len()),
    ] {
        if n > 0 {
            sources.push(format!("{n} {label}"));
        }
    }
    let app_layer = Layer {
        id: "apps",
        title: i("Applications", "Applications"),
        zone: "user",
        risk: Level::Safe,
        nodes: vec![
            node(
                "packs",
                i("Packs & logiciels", "Packs & software"),
                format!("{} packs · {} apps", r.packages.packs.len(), apps.len()),
                i(r.packages.packs.join(", "), r.packages.packs.join(", ")),
                "apps",
                &["packages.packs", "packages.apps"],
                vec![],
                b.units(&["docker"]),
                vec![],
            ),
            node(
                "sources",
                i("Sources", "Sources"),
                format!("{} {}", res.native.len() + res.backports.len(), info.package_manager),
                i(
                    if sources.is_empty() {
                        "tout dans l’image".to_string()
                    } else {
                        format!("{} au 1er démarrage", sources.join(" · "))
                    },
                    if sources.is_empty() {
                        "all in the image".to_string()
                    } else {
                        format!("{} at first boot", sources.join(" · "))
                    },
                ),
                "packages",
                &["packages.extra", "packages.flatpak", "packages.pipx", "system.package_manager"],
                vec![],
                vec![],
                b.files(&["firstboot"]),
            ),
            node(
                "terminal",
                i("Terminal & shell", "Terminal & shell"),
                format!("{} · {}", r.desktop.terminal, r.desktop.shell),
                i(format!("invite {}", r.desktop.prompt), format!("{} prompt", r.desktop.prompt)),
                "desktop",
                &["desktop.terminal", "desktop.shell", "desktop.prompt"],
                b.pkgs(&[r.desktop.terminal.as_str(), r.desktop.shell.as_str()]),
                vec![],
                b.files(&[
                    "skel/.config/kitty",
                    "skel/.config/alacritty",
                    "skel/.config/foot",
                    "skel/.config/wezterm",
                    "skel/.zshrc",
                    "skel/.bashrc",
                    "skel/.config/fish",
                    "starship",
                ]),
            ),
            node(
                "startup",
                i("Scène de démarrage", "Startup scene"),
                format!("{}", r.startup.len()),
                i("fenêtres ouvertes à la connexion", "windows opened at login"),
                "startup",
                &["startup"],
                vec![],
                vec![],
                b.files(&["scene.sh"]),
            ),
        ],
    };

    // ── Session ──
    let env = r.desktop.environment;
    let mut session = vec![];
    let mut dm = node(
        "display-manager",
        i("Écran de connexion", "Login screen"),
        comps.display_manager.as_str(),
        i(
            if r.users.iter().any(|u| u.autologin) { "connexion automatique" } else { "mot de passe" },
            if r.users.iter().any(|u| u.autologin) { "autologin" } else { "password" },
        ),
        "desktop",
        &["desktop.display_manager"],
        b.pkgs(&[comps.display_manager.as_str()]),
        b.units(&["greetd", "sddm", "gdm", "ly"]),
        b.files(&["greetd", "sddm"]),
    );
    dm.off = comps.display_manager == DisplayManager::None;
    session.push(dm);
    let mut compositor = node(
        "compositor",
        i("Compositeur", "Compositor"),
        match env {
            Environment::Hyprland => "Hyprland",
            Environment::Plasma => "KDE Plasma",
            Environment::Gnome => "GNOME",
            Environment::None => "—",
        },
        i(
            format!("Wayland · {} · animations {}", r.appearance.windows.layout, r.appearance.animations.preset),
            format!("Wayland · {} · {} animations", r.appearance.windows.layout, r.appearance.animations.preset),
        ),
        "desktop",
        &["desktop.environment", "appearance.windows", "appearance.animations"],
        b.pkgs(&[env.as_str()]),
        vec![],
        b.files(&["hypr/hyprland.conf"]),
    );
    compositor.off = env == Environment::None;
    session.push(compositor);
    if comps.hyprland {
        let mut bar = node(
            "bar",
            i("Barre", "Bar"),
            comps.bar_engine.map(|e| e.as_str().to_string()).unwrap_or_else(|| "—".into()),
            i(
                format!(
                    "{} · {} · {} modules",
                    r.bar.position,
                    r.bar.style,
                    r.bar.left.len() + r.bar.center.len() + r.bar.right.len()
                ),
                format!(
                    "{} · {} · {} modules",
                    r.bar.position,
                    r.bar.style,
                    r.bar.left.len() + r.bar.center.len() + r.bar.right.len()
                ),
            ),
            "bar",
            &["bar"],
            b.pkgs(&[comps.bar_engine.map(|e| e.as_str()).unwrap_or("")]),
            vec![],
            b.files(&["waybar/", "quickshell/Bar"]),
        );
        bar.off = comps.bar_engine.is_none();
        session.push(bar);
        let mut shell = node(
            "shell-widgets",
            i("Widgets & dock", "Widgets & dock"),
            if comps.quickshell { "Quickshell" } else { "—" },
            i(
                format!("{} widgets · dock {}", r.widgets.len(), if r.dock.enabled { "oui" } else { "non" }),
                format!("{} widgets · dock {}", r.widgets.len(), if r.dock.enabled { "on" } else { "off" }),
            ),
            "widgets",
            &["widgets", "dock"],
            if comps.quickshell { b.pkgs(&["quickshell"]) } else { vec![] },
            vec![],
            b.files(&["quickshell/"]),
        );
        shell.off = !comps.quickshell;
        session.push(shell);
        session.push(node(
            "notifications",
            i("Notifications & lanceur", "Notifications & launcher"),
            format!("{} · {}", r.desktop.notifications, r.desktop.launcher),
            i(format!("fichiers : {}", r.desktop.file_manager), format!("files: {}", r.desktop.file_manager)),
            "desktop",
            &["desktop.notifications", "desktop.launcher", "desktop.file_manager"],
            b.pkgs(&[r.desktop.notifications.as_str(), r.desktop.launcher.as_str(), r.desktop.file_manager.as_str()]),
            vec![],
            b.files(&["mako", "swaync", "dunst", "fuzzel", "rofi", "wofi"]),
        ));
        let mut lock = node(
            "lock",
            i("Verrouillage & veille", "Lock & idle"),
            comps.lock_screen.as_str(),
            i(
                if comps.idle_daemon.is_empty() {
                    "pas de mise en veille".into()
                } else {
                    format!("{} · {} min", comps.idle_daemon, r.desktop.idle.lock_after_min)
                },
                if comps.idle_daemon.is_empty() {
                    "no idle".into()
                } else {
                    format!("{} · {} min", comps.idle_daemon, r.desktop.idle.lock_after_min)
                },
            ),
            "desktop",
            &["desktop.lock_screen", "desktop.idle"],
            b.pkgs(&[comps.lock_screen.as_str(), comps.idle_daemon.as_str()]),
            vec![],
            b.files(&["hyprlock", "hypridle", "swaylock"]),
        );
        lock.off = comps.lock_screen == LockScreen::None;
        session.push(lock);
    }
    session.push(node(
        "look",
        i("Apparence", "Look"),
        r.appearance.theme.clone(),
        i(
            format!(
                "arrondi {} px · {} · {}",
                r.appearance.windows.rounding, r.appearance.icons.icon_theme, r.appearance.fonts.ui
            ),
            format!(
                "rounding {} px · {} · {}",
                r.appearance.windows.rounding, r.appearance.icons.icon_theme, r.appearance.fonts.ui
            ),
        ),
        "appearance",
        &["appearance"],
        b.pkgs(&["fonts", "nerd-font", "papirus", "breeze-cursor"]),
        vec![],
        b.files(&["gtk-3.0", "gtk-4.0", "backgrounds"]),
    ));
    let session_layer = Layer {
        id: "session",
        title: i("Session graphique", "Graphical session"),
        zone: "user",
        risk: Level::Safe,
        nodes: session,
    };

    // ── Users & access ──
    let admins = r.users.iter().filter(|u| u.admin).count();
    let users_layer = Layer {
        id: "users",
        title: i("Utilisateurs & accès", "Users & access"),
        zone: "user",
        risk: Level::Safe,
        nodes: vec![
            node(
                "users",
                i("Comptes", "Accounts"),
                r.users.iter().map(|u| u.name.as_str()).collect::<Vec<_>>().join(", "),
                i(
                    format!("{admins} administrateur(s) · root verrouillé"),
                    format!("{admins} administrator(s) · root locked"),
                ),
                "users",
                &["users"],
                vec![],
                vec![],
                vec![],
            ),
            node(
                "privilege",
                i("Élévation", "Privilege"),
                sys.privilege.as_str(),
                i(format!("groupe {}", info.admin_group), format!("{} group", info.admin_group)),
                "users",
                &["system.privilege"],
                b.pkgs(&[match sys.privilege {
                    Privilege::Sudo => "sudo",
                    Privilege::Doas => "doas",
                    Privilege::Run0 => "",
                }]),
                vec![],
                b.files(&["sudoers", "doas.conf"]),
            ),
            node(
                "locale",
                i("Langue & région", "Language & region"),
                r.base.locale.clone(),
                i(
                    format!("clavier {} · {}", r.base.keymap, r.base.timezone),
                    format!("keyboard {} · {}", r.base.keymap, r.base.timezone),
                ),
                "locale",
                &["base.locale", "base.keymap", "base.timezone"],
                info.locale_packages.clone(),
                vec![],
                vec![],
            ),
            node(
                "security-profile",
                i("Profil de sécurité", "Security profile"),
                sec.profile.as_str(),
                i(
                    format!("{} protections actives", security_count(sec)),
                    format!("{} protections enabled", security_count(sec)),
                ),
                "security",
                &["security.profile"],
                b.pkgs(
                    &["fail2ban", "usbguard", "firejail"]
                        .iter()
                        .copied()
                        .filter(|id| match *id {
                            "fail2ban" => sec.fail2ban,
                            "usbguard" => sec.usbguard,
                            _ => sec.firejail,
                        })
                        .collect::<Vec<_>>(),
                ),
                b.units(&["fail2ban", "usbguard"]),
                b.files(&["fail2ban"]),
            ),
        ],
    };

    // ── System services ──
    let net = &sys.network;
    let mut network = node(
        "network",
        i("Réseau", "Network"),
        match net.manager {
            NetManager::NetworkManager => "NetworkManager",
            NetManager::Networkd => "systemd-networkd",
            NetManager::None => "—",
        },
        i(
            format!("Wi-Fi {} · IPv6 {}", net.wifi, if net.ipv6 { "oui" } else { "non" }),
            format!("Wi-Fi {} · IPv6 {}", net.wifi, if net.ipv6 { "on" } else { "off" }),
        ),
        "network",
        &["system.network"],
        b.pkgs(&[
            match net.manager {
                NetManager::NetworkManager => "networkmanager",
                NetManager::Networkd => "networkd",
                NetManager::None => "",
            },
            match net.wifi {
                WifiBackend::Iwd => "iwd",
                WifiBackend::WpaSupplicant => "wpa-supplicant",
                WifiBackend::None => "",
            },
        ]),
        b.units(&["NetworkManager", "systemd-networkd", "iwd"]),
        b.files(&["NetworkManager", "systemd/network", "iwd/"]),
    );
    network.off = net.manager == NetManager::None && net.wifi == WifiBackend::None;
    let mut dns = node(
        "dns",
        i("DNS", "DNS"),
        sec.dns.provider.as_str(),
        if sec.dns.provider == DnsProvider::System {
            i("fourni par le réseau", "provided by the network")
        } else {
            i(
                format!("{} · DNSSEC {}", sec.dns.protocol, sec.dns.dnssec),
                format!("{} · DNSSEC {}", sec.dns.protocol, sec.dns.dnssec),
            )
        },
        "network",
        &["security.dns"],
        if sec.dns.provider == DnsProvider::System {
            vec![]
        } else {
            b.pkgs(&["resolved", "dnscrypt-proxy"][..if sec.dns.protocol == DnsProtocol::Doh { 2 } else { 1 }])
        },
        b.units(&["systemd-resolved", "linux-factory-dnscrypt"]),
        b.files(&["resolved.conf", "dnscrypt"]),
    );
    dns.off = sec.dns.provider == DnsProvider::System;
    let mut fw = node(
        "firewall",
        i("Pare-feu", "Firewall"),
        sec.firewall.backend.as_str(),
        if sec.firewall.allow_incoming.is_empty() {
            i("tout entrant bloqué", "all incoming blocked")
        } else {
            i(
                format!("ports ouverts : {}", join(&sec.firewall.allow_incoming, ", ")),
                format!("open ports: {}", join(&sec.firewall.allow_incoming, ", ")),
            )
        },
        "security",
        &["security.firewall"],
        b.pkgs(&[sec.firewall.backend.as_str()]),
        b.units(&["nftables", "ufw", "firewalld"]),
        b.files(&["nftables"]),
    );
    fw.off = sec.firewall.backend == FirewallBackend::None;
    let audio = &sys.audio;
    let mut audio_node = node(
        "audio",
        i("Audio", "Audio"),
        audio.server.as_str(),
        i(
            format!(
                "{}{}",
                if audio.low_latency { "faible latence · " } else { "" },
                if audio.bluetooth { "Bluetooth" } else { "sans Bluetooth" }
            ),
            format!(
                "{}{}",
                if audio.low_latency { "low latency · " } else { "" },
                if audio.bluetooth { "Bluetooth" } else { "no Bluetooth" }
            ),
        ),
        "audio",
        &["system.audio"],
        b.pkgs(&[
            match audio.server {
                AudioServer::Pipewire => "audio",
                AudioServer::Pulseaudio => "pulseaudio",
                AudioServer::None => "",
            },
            if audio.bluetooth { "bluetooth" } else { "" },
        ]),
        b.units(&["bluetooth"]),
        b.files(&["pipewire"]),
    );
    audio_node.off = audio.server == AudioServer::None;
    let mut time = node(
        "time",
        i("Heure", "Time"),
        if sys.ntp { comps.ntp_service.trim_end_matches(".service").to_string() } else { "—".into() },
        i(r.base.timezone.clone(), r.base.timezone.clone()),
        "services",
        &["system.ntp", "base.timezone"],
        if sys.ntp { b.pkgs(&["timesync"]) } else { vec![] },
        b.units(&["systemd-timesyncd", "chronyd"]),
        vec![],
    );
    time.off = !sys.ntp;
    let services_layer = Layer {
        id: "services",
        title: i("Services système (systemd)", "System services (systemd)"),
        zone: "user",
        risk: Level::Safe,
        nodes: vec![
            node(
                "init",
                i("Init", "Init"),
                "systemd",
                i(format!("{} unités activées", units.len()), format!("{} units enabled", units.len())),
                "services",
                &["system.services"],
                vec![],
                units.clone(),
                b.files(&["mkosi.postinst.chroot", "firstboot.service"]),
            ),
            network,
            dns,
            fw,
            audio_node,
            time,
            node(
                "journal",
                i("Journaux", "Logs"),
                "journald",
                i(
                    format!(
                        "{} · {} Mo max",
                        if sys.journal.persistent { "persistants" } else { "en mémoire" },
                        sys.journal.max_use_mb
                    ),
                    format!(
                        "{} · {} MB max",
                        if sys.journal.persistent { "persistent" } else { "in memory" },
                        sys.journal.max_use_mb
                    ),
                ),
                "services",
                &["system.journal"],
                vec![],
                vec![],
                b.files(&["journald.conf.d"]),
            ),
            {
                let mut n = node(
                    "oomd",
                    i("Mémoire", "Memory"),
                    if sys.oomd { "systemd-oomd" } else { "—" },
                    i(format!("swap {}", r.disk.swap), format!("swap {}", r.disk.swap)),
                    "services",
                    &["system.oomd"],
                    if sys.oomd { b.pkgs(&["oomd"]) } else { vec![] },
                    b.units(&["systemd-oomd"]),
                    vec![],
                );
                n.off = !sys.oomd;
                n
            },
        ],
    };

    // ── Kernel ──
    let kernel_pkgs =
        info.kernels.get(r.base.kernel.as_str()).or_else(|| info.kernels.get("default")).cloned().unwrap_or_default();
    let k = &sys.kernel;
    let sysctl_count = k.sysctl.len() + if sec.kernel_hardening { 1 } else { 0 };
    let lsm = if d == Distro::Fedora {
        "SELinux"
    } else if sec.apparmor {
        "AppArmor"
    } else {
        "—"
    };
    let kernel_layer = Layer {
        id: "kernel",
        title: i("Noyau Linux", "Linux kernel"),
        zone: "user",
        risk: Level::Safe,
        nodes: vec![
            node(
                "kernel",
                i("Noyau", "Kernel"),
                kernel_pkgs.first().cloned().unwrap_or_else(|| r.base.kernel.to_string()),
                i(format!("variante {}", r.base.kernel), format!("{} flavor", r.base.kernel)),
                "kernel",
                &["base.kernel"],
                kernel_pkgs,
                vec![],
                vec![],
            ),
            node(
                "sched",
                i("Ordonnanceur", "Scheduler"),
                match knobs::cmdline_value(&k.cmdline, "preempt").as_str() {
                    "" => "preempt auto".to_string(),
                    p => format!("preempt={p}"),
                },
                i("partage le temps des processeurs entre les tâches", "shares processor time between tasks"),
                "kernel",
                &["system.kernel.sysctl"],
                vec![],
                vec![],
                vec![],
            ),
            node(
                "memory",
                i("Mémoire virtuelle", "Virtual memory"),
                match k.sysctl.get("vm.swappiness") {
                    Some(v) => format!("swappiness {v}"),
                    None => format!("swap {}", r.disk.swap),
                },
                i("pages, cache, swap et pages géantes", "pages, cache, swap and huge pages"),
                "kernel",
                &["system.kernel.sysctl", "disk.swap"],
                vec![],
                vec![],
                b.files(&["sysctl.d/99", "zram-generator"]),
            ),
            node(
                "netstack",
                i("Pile réseau", "Network stack"),
                k.sysctl.get("net.ipv4.tcp_congestion_control").cloned().unwrap_or_else(|| "TCP/IP".into()),
                i(
                    if sys.network.ipv6 {
                        "IPv4 + IPv6, files d’attente, routage"
                    } else {
                        "IPv4 seul, files d’attente, routage"
                    },
                    if sys.network.ipv6 {
                        "IPv4 + IPv6, queueing, forwarding"
                    } else {
                        "IPv4 only, queueing, forwarding"
                    },
                ),
                "kernel",
                &["system.kernel.sysctl", "system.network.ipv6"],
                vec![],
                vec![],
                vec![],
            ),
            node(
                "modules",
                i("Pilotes (modules)", "Drivers (modules)"),
                format!("{} / {}", k.modules.len(), k.blacklist.len()),
                i("chargés / bloqués", "loaded / blocked"),
                "kernel",
                &["system.kernel.modules", "system.kernel.blacklist"],
                vec![],
                vec![],
                b.files(&["modules-load.d", "modprobe.d"]),
            ),
            node(
                "sysctl",
                i("Paramètres (sysctl)", "Settings (sysctl)"),
                format!("{sysctl_count}"),
                i(
                    if sec.kernel_hardening { "durcissement + personnalisés" } else { "personnalisés" },
                    if sec.kernel_hardening { "hardening + custom" } else { "custom" },
                ),
                "kernel",
                &["system.kernel.sysctl", "security.kernel_hardening"],
                vec![],
                b.units(&["systemd-sysctl"]),
                b.files(&["sysctl.d"]),
            ),
            {
                let mut n = node(
                    "lsm",
                    i("Sécurité du noyau", "Kernel security"),
                    lsm,
                    {
                        let m = knobs::cmdline_value(&k.cmdline, "mitigations");
                        let m = if m.is_empty() { "auto".to_string() } else { m };
                        i(
                            format!("contrôle d’accès · protections CPU {m}"),
                            format!("access control · CPU mitigations {m}"),
                        )
                    },
                    "security",
                    &["security.apparmor"],
                    if lsm == "AppArmor" { b.pkgs(&["apparmor"]) } else { vec![] },
                    b.units(&["apparmor"]),
                    vec![],
                );
                n.off = lsm == "—" && knobs::cmdline_value(&k.cmdline, "lockdown").is_empty();
                n
            },
        ],
    };

    // ── Boot ──
    let cmdline = system::kernel_cmdline(&ctx);
    let bl = match r.disk.bootloader {
        Bootloader::Grub => "grub",
        _ => "systemd-boot",
    };
    let boot_layer = Layer {
        id: "boot",
        title: i("Démarrage", "Boot"),
        zone: "user",
        risk: Level::Safe,
        nodes: vec![
            node(
                "uefi",
                i("Micrologiciel", "Firmware"),
                "UEFI",
                i(
                    if r.disk.secure_boot { "Secure Boot activé" } else { "Secure Boot désactivé" },
                    if r.disk.secure_boot { "Secure Boot on" } else { "Secure Boot off" },
                ),
                "boot",
                &["disk.secure_boot"],
                vec![],
                vec![],
                vec![],
            ),
            node(
                "bootloader",
                i("Chargeur", "Bootloader"),
                bl,
                i(format!("menu {} s", sys.boot.timeout), format!("{} s menu", sys.boot.timeout)),
                "boot",
                &["disk.bootloader", "system.boot.timeout"],
                info.bootloaders.get(bl).cloned().unwrap_or_default(),
                vec![],
                b.files(&["loader/loader.conf"]),
            ),
            node(
                "initramfs",
                i("Initramfs", "Initramfs"),
                comps.initramfs.as_str(),
                i("généré à chaque mise à jour du noyau", "rebuilt on every kernel update"),
                "boot",
                &["system.kernel.initramfs"],
                b.pkgs(&[comps.initramfs.as_str()]),
                vec![],
                b.files(&["mkinitcpio", "dracut", "booster", "initramfs-tools"]),
            ),
            node(
                "cmdline",
                i("Ligne de commande", "Command line"),
                format!("{}", cmdline.len()),
                i(cmdline.join(" "), cmdline.join(" ")),
                "boot",
                &["system.kernel.cmdline"],
                vec![],
                vec![],
                b.files(&["mkosi.conf"]),
            ),
            {
                let mut n = node(
                    "splash",
                    i("Écran de démarrage", "Boot splash"),
                    if r.appearance.boot.plymouth { "Plymouth" } else { "—" },
                    i(r.appearance.boot.plymouth_theme.clone(), r.appearance.boot.plymouth_theme.clone()),
                    "boot",
                    &["appearance.boot"],
                    if r.appearance.boot.plymouth { b.pkgs(&["plymouth"]) } else { vec![] },
                    vec![],
                    vec![],
                );
                n.off = !r.appearance.boot.plymouth;
                n
            },
        ],
    };

    // ── Storage ──
    let disk = &r.disk;
    let (esp, root_gb, swap_gb, home_gb) = mkosi::layout(disk);
    let mut parts = vec![format!("ESP {esp}G"), format!("root {root_gb}G")];
    if swap_gb > 0 {
        parts.push(format!("swap {swap_gb}G"));
    }
    if home_gb > 0 {
        parts.push(format!("home {home_gb}G"));
    }
    let subvols = if disk.filesystem == Filesystem::Btrfs { disk.subvolumes.join(" ") } else { String::new() };
    let storage_layer = Layer {
        id: "storage",
        title: i("Stockage", "Storage"),
        zone: "user",
        risk: Level::Safe,
        nodes: vec![
            node(
                "disk",
                i("Disque (GPT)", "Disk (GPT)"),
                format!("{} Go", disk.size_gb),
                i(parts.join(" · "), parts.join(" · ")),
                "storage",
                &["disk.size_gb", "disk.esp_size_mb", "disk.home_partition", "disk.home_size_gb"],
                vec![],
                vec![],
                b.files(&["mkosi.repart/"]),
            ),
            node(
                "filesystem",
                i("Système de fichiers", "File system"),
                disk.filesystem.as_str(),
                i(
                    format!("{} {}", system::root_mount_options(disk), subvols).trim().to_string(),
                    format!("{} {}", system::root_mount_options(disk), subvols).trim().to_string(),
                ),
                "storage",
                &["disk.filesystem", "disk.subvolumes", "disk.mount_options"],
                if disk.filesystem == Filesystem::Btrfs { b.pkgs(&["btrfs-progs"]) } else { vec![] },
                b.units(&["fstrim"]),
                vec![],
            ),
            {
                let mut n = node(
                    "encryption",
                    i("Chiffrement", "Encryption"),
                    if disk.encryption { "LUKS2" } else { "—" },
                    on_off(disk.encryption),
                    "storage",
                    &["disk.encryption"],
                    if disk.encryption { b.pkgs(&["cryptsetup"]) } else { vec![] },
                    vec![],
                    vec![],
                );
                n.off = !disk.encryption;
                n
            },
            {
                let mut n = node(
                    "swap",
                    i("Swap", "Swap"),
                    disk.swap.as_str(),
                    match disk.swap {
                        Swap::Zram => i("compressé en RAM (zstd)", "compressed in RAM (zstd)"),
                        Swap::None => i("aucun", "none"),
                        _ => i(format!("{} Go", disk.swap_size_gb), format!("{} GB", disk.swap_size_gb)),
                    },
                    "storage",
                    &["disk.swap", "disk.swap_size_gb"],
                    if disk.swap == Swap::Zram { b.pkgs(&["zram"]) } else { vec![] },
                    vec![],
                    b.files(&["zram-generator", "05-swap"]),
                );
                n.off = disk.swap == Swap::None;
                n
            },
            {
                let on = disk.snapshots && disk.filesystem == Filesystem::Btrfs;
                let mut n = node(
                    "snapshots",
                    i("Instantanés", "Snapshots"),
                    if on { "snapper" } else { "—" },
                    on_off(on),
                    "storage",
                    &["disk.snapshots"],
                    if on { b.pkgs(&["snapper"]) } else { vec![] },
                    vec![],
                    vec![],
                );
                n.off = !on;
                n
            },
        ],
    };

    // ── Hardware ──
    let gpu_ids: Vec<&str> = sys
        .graphics
        .drivers
        .iter()
        .filter_map(|g| match g {
            GpuDriver::Amd => Some("gpu-amd"),
            GpuDriver::Intel => Some("gpu-intel"),
            GpuDriver::Vm => Some("gpu-vm"),
            GpuDriver::Nvidia => None,
        })
        .collect();
    let mut gpu_pkgs = b.pkgs(&gpu_ids);
    if sys.graphics.drivers.contains(&GpuDriver::Nvidia) {
        gpu_pkgs.extend(
            crate::resolve::nvidia_packages(r, catalog).unwrap_or_else(|| vec!["(1er démarrage / first boot)".into()]),
        );
    }
    let mut firmware: Vec<String> = info.base.iter().filter(|p| p.contains("firmware")).cloned().collect();
    if sys.package_manager.nonfree {
        firmware.extend(b.pkgs(&["firmware-nonfree"]));
    }
    let hardware_layer = Layer {
        id: "hardware",
        title: i("Matériel", "Hardware"),
        zone: "user",
        risk: Level::Safe,
        nodes: vec![
            node(
                "cpu",
                i("Processeur", "Processor"),
                r.base.arch.as_str(),
                if r.base.microcode {
                    i("microcode AMD + Intel", "AMD + Intel microcode")
                } else {
                    i("sans microcode", "no microcode")
                },
                "hardware",
                &["base.arch", "base.microcode"],
                if r.base.microcode { info.microcode.clone() } else { vec![] },
                vec![],
                vec![],
            ),
            node(
                "gpu",
                i("Graphique", "Graphics"),
                join(&sys.graphics.drivers, " · "),
                i("pilotes inclus dans l’image", "drivers included in the image"),
                "hardware",
                &["system.graphics.drivers"],
                gpu_pkgs,
                vec![],
                b.files(&["nvidia"]),
            ),
            node(
                "firmware",
                i("Micrologiciels", "Firmware"),
                format!("{}", firmware.len()),
                if sys.package_manager.nonfree {
                    i("libres + non libres", "free + non-free")
                } else {
                    i("libres uniquement", "free only")
                },
                "hardware",
                &["system.package_manager.nonfree"],
                firmware,
                vec![],
                vec![],
            ),
        ],
    };

    let packages = res.native.len() + res.backports.len();
    let mut layers = vec![
        app_layer,
        session_layer,
        users_layer,
        services_layer,
        kernel_layer,
        boot_layer,
        storage_layer,
        hardware_layer,
    ];
    for l in &mut layers {
        l.zone = zone(l.id);
        for n in &mut l.nodes {
            n.knobs = knobs::knobs(n.id, r, catalog);
        }
        l.risk = l.nodes.iter().map(|n| n.risk.level).max().unwrap_or(Level::Safe);
    }
    Stack {
        name: r.meta.name.clone(),
        distro: info.name.clone(),
        release,
        arch: r.base.arch.to_string(),
        layers,
        totals: Totals { packages, first_boot, units: units.len(), files: bc.files.len() },
    }
}

fn security_count(s: &Security) -> usize {
    [
        s.firewall.backend != FirewallBackend::None,
        s.dns.provider != DnsProvider::System,
        s.apparmor,
        s.fail2ban,
        s.mac_randomization,
        s.kernel_hardening,
        s.usbguard,
        s.firejail,
        s.auto_updates,
        s.wireguard,
        s.tor,
    ]
    .iter()
    .filter(|b| **b)
    .count()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gen::{render, RenderOptions};

    #[test]
    fn stack_has_every_layer() {
        let c = Catalog::get();
        for d in Distro::ALL {
            let mut rec = Recipe::from_theme("catppuccin");
            rec.base.distro = *d;
            let bc =
                render(&rec, c, &RenderOptions { preview: true, allow_errors: true, ..Default::default() }).unwrap();
            let s = stack(&rec, c, &bc);
            let ids: Vec<_> = s.layers.iter().map(|l| l.id).collect();
            assert_eq!(ids, ["apps", "session", "users", "services", "kernel", "boot", "storage", "hardware"]);
            let zones: Vec<_> = s.layers.iter().map(|l| l.zone).collect();
            assert_eq!(zones, ["user", "user", "user", "user", "kernel", "boot", "storage", "hardware"]);
            let kernel: Vec<_> = s.layers[4].nodes.iter().map(|n| n.id).collect();
            for sub in ["kernel", "sched", "memory", "netstack", "modules", "sysctl", "lsm"] {
                assert!(kernel.contains(&sub), "{d}: kernel subsystem {sub}");
            }
            assert_eq!(s.layers[7].risk, Level::Critical, "{d}: the CPU architecture is critical");
            assert!(s.layers[4].nodes.iter().all(|n| !n.knobs.is_empty()), "{d}: every kernel node has quick options");
            let net = s.layers[3].nodes.iter().find(|n| n.id == "network").unwrap();
            assert!(net.units.iter().any(|u| u == "NetworkManager.service"), "{d}");
            assert!(s.totals.packages > 20);
        }
    }
}
