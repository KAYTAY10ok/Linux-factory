//! `lf wizard`: an interactive, bilingual assistant that builds a recipe step
//! by step. "Quick" mode asks the essentials (distribution, theme, tools, user);
//! "complete" mode exposes every option, like a manual Arch install, but guided.

use crate::ui::{self, t};
use anyhow::{bail, Result};
use inquire::error::InquireError;
use inquire::{Confirm, CustomType, MultiSelect, Password, PasswordDisplayMode, Select, Text};
use lf_core::catalog::Source;
use lf_core::recipe::*;
use lf_core::validate::{self, has_errors};
use lf_core::{Catalog, Lang};
use std::fmt;
use std::path::PathBuf;

/// A labelled choice.
#[derive(Clone)]
struct Opt<T> {
    label: String,
    value: T,
}
impl<T> fmt::Display for Opt<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.label)
    }
}
fn opt<T>(label: impl Into<String>, value: T) -> Opt<T> {
    Opt { label: label.into(), value }
}

fn cancelled<T>(r: Result<T, InquireError>) -> Result<T> {
    match r {
        Ok(v) => Ok(v),
        Err(InquireError::OperationCanceled | InquireError::OperationInterrupted) => {
            bail!("{}", t("assistant annulé", "wizard cancelled"))
        }
        Err(e) => Err(e.into()),
    }
}

fn select<T: Clone>(msg: &str, opts: Vec<Opt<T>>, cursor: usize) -> Result<T> {
    let cursor = cursor.min(opts.len().saturating_sub(1));
    Ok(cancelled(Select::new(msg, opts).with_starting_cursor(cursor).with_page_size(12).prompt())?.value)
}

/// Select among enum values, with an optional description per value.
fn pick<E: Copy + PartialEq + fmt::Display>(
    msg: &str,
    all: &[E],
    current: E,
    describe: impl Fn(E) -> &'static str,
) -> Result<E> {
    let opts: Vec<Opt<E>> = all
        .iter()
        .map(|&v| {
            let d = describe(v);
            opt(if d.is_empty() { v.to_string() } else { format!("{v:<14} {}", ui::dim(d)) }, v)
        })
        .collect();
    let cursor = all.iter().position(|&v| v == current).unwrap_or(0);
    select(msg, opts, cursor)
}

fn none(_: impl Sized) -> &'static str {
    ""
}

fn text(msg: &str, default: &str) -> Result<String> {
    Ok(cancelled(Text::new(msg).with_default(default).prompt())?.trim().to_string())
}

fn confirm(msg: &str, default: bool) -> Result<bool> {
    cancelled(Confirm::new(msg).with_default(default).prompt())
}

fn number(msg: &str, default: u32) -> Result<u32> {
    cancelled(
        CustomType::<u32>::new(msg)
            .with_default(default)
            .with_error_message(t("nombre attendu", "number expected"))
            .prompt(),
    )
}

/// Common locales: (locale, keymap, timezone, label).
const LOCALES: &[(&str, &str, &str, &str)] = &[
    ("fr_FR.UTF-8", "fr", "Europe/Paris", "Français (France)"),
    ("fr_BE.UTF-8", "be", "Europe/Brussels", "Français (Belgique)"),
    ("fr_CH.UTF-8", "ch-fr", "Europe/Zurich", "Français (Suisse)"),
    ("fr_CA.UTF-8", "ca", "America/Toronto", "Français (Canada)"),
    ("en_US.UTF-8", "us", "America/New_York", "English (US)"),
    ("en_GB.UTF-8", "uk", "Europe/London", "English (UK)"),
    ("de_DE.UTF-8", "de", "Europe/Berlin", "Deutsch"),
    ("es_ES.UTF-8", "es", "Europe/Madrid", "Español"),
    ("it_IT.UTF-8", "it", "Europe/Rome", "Italiano"),
    ("pt_BR.UTF-8", "br-abnt2", "America/Sao_Paulo", "Português (Brasil)"),
];

fn words(s: &str) -> Vec<String> {
    s.split([' ', ',']).map(str::trim).filter(|w| !w.is_empty()).map(String::from).collect()
}

/// Expert step: the low-level architecture (kernel, boot, network, audio, drivers…).
fn architecture(r: &mut Recipe, cat: &Catalog) -> Result<()> {
    let d = r.base.distro;
    let info = cat.distro(d);
    let available = |id: &str| cat.app(id).is_some_and(|a| a.source(d).is_available());
    ui::title(t("Architecture du système", "System architecture"));

    if info.supports(CpuArch::Aarch64) {
        r.base.arch = pick(t("Processeur", "Processor"), CpuArch::ALL, r.base.arch, |a| match a {
            CpuArch::X86_64 => t("PC Intel ou AMD", "Intel or AMD PC"),
            CpuArch::Aarch64 => {
                t("ARM avec UEFI : serveurs, PC portables ARM, VM", "ARM with UEFI: servers, ARM laptops, VMs")
            }
        })?;
    }
    let kernels: Vec<Kernel> = Kernel::ALL.iter().copied().filter(|k| info.kernels.contains_key(k.as_str())).collect();
    if kernels.len() > 1 {
        r.base.kernel = pick(t("Noyau", "Kernel"), &kernels, r.base.kernel, |k| match k {
            Kernel::Default => t("noyau standard de la distribution", "distribution's standard kernel"),
            Kernel::Lts => t("support long terme, très stable", "long-term support, very stable"),
            Kernel::Hardened => t("durci pour la sécurité", "hardened for security"),
            Kernel::Zen => t("réactif, pour le bureau et les jeux", "responsive, for desktop and gaming"),
            Kernel::Lowlatency => t("faible latence, pour l’audio", "low latency, for audio"),
        })?;
    }
    let initramfs: Vec<Initramfs> =
        Initramfs::ALL.iter().copied().filter(|i| *i == Initramfs::Auto || available(i.as_str())).collect();
    let sys = &mut r.system;
    sys.kernel.initramfs =
        pick(t("Générateur d’initramfs", "Initramfs generator"), &initramfs, sys.kernel.initramfs, |i| match i {
            Initramfs::Auto => t("celui de la distribution", "the distribution's default"),
            Initramfs::Mkinitcpio => t("standard d’Arch", "Arch standard"),
            Initramfs::Dracut => t("modulaire, standard de Fedora", "modular, Fedora standard"),
            Initramfs::Booster => t("très rapide", "very fast"),
            Initramfs::InitramfsTools => t("standard de Debian/Ubuntu", "Debian/Ubuntu standard"),
        })?;
    sys.kernel.cmdline = words(&text(
        t(
            "Paramètres noyau en plus (ex. : nowatchdog mitigations=auto)",
            "Extra kernel parameters (e.g. nowatchdog mitigations=auto)",
        ),
        &sys.kernel.cmdline.join(" "),
    )?);
    sys.kernel.modules =
        words(&text(t("Modules à charger au démarrage", "Modules loaded at boot"), &sys.kernel.modules.join(" "))?);
    sys.kernel.blacklist = words(&text(t("Modules à bloquer", "Modules to block"), &sys.kernel.blacklist.join(" "))?);
    sys.boot.timeout = number(t("Délai du menu de démarrage (s)", "Boot menu timeout (s)"), sys.boot.timeout)?;

    sys.network.manager =
        pick(t("Gestionnaire réseau", "Network manager"), NetManager::ALL, sys.network.manager, |m| match m {
            NetManager::NetworkManager => {
                t("complet, applet graphique (recommandé)", "full-featured, graphical applet (recommended)")
            }
            NetManager::Networkd => t("léger, intégré à systemd", "lightweight, built into systemd"),
            NetManager::None => t("aucun (configuration manuelle)", "none (manual setup)"),
        })?;
    sys.network.wifi = pick("Wi-Fi", WifiBackend::ALL, sys.network.wifi, |w| match w {
        WifiBackend::WpaSupplicant => t("classique", "classic"),
        WifiBackend::Iwd => t("moderne et rapide (Intel)", "modern and fast (Intel)"),
        WifiBackend::None => t("pas de Wi-Fi", "no Wi-Fi"),
    })?;
    sys.network.ipv6 = confirm("IPv6 ?", sys.network.ipv6)?;

    sys.audio.server = pick(t("Serveur audio", "Sound server"), AudioServer::ALL, sys.audio.server, |a| match a {
        AudioServer::Pipewire => t("moderne, audio + vidéo (recommandé)", "modern, audio + video (recommended)"),
        AudioServer::Pulseaudio => t("historique", "legacy"),
        AudioServer::None => t("aucun", "none"),
    })?;
    if sys.audio.server == AudioServer::Pipewire {
        sys.audio.low_latency =
            confirm(t("Faible latence (MAO, musique) ?", "Low latency (music production)?"), sys.audio.low_latency)?;
    }
    sys.audio.bluetooth = confirm("Bluetooth ?", sys.audio.bluetooth)?;

    let gpus: Vec<Opt<GpuDriver>> = GpuDriver::ALL
        .iter()
        .map(|g| {
            let label = match g {
                GpuDriver::Amd => "AMD (Mesa, Vulkan)",
                GpuDriver::Intel => "Intel (Mesa, Vulkan, VA-API)",
                GpuDriver::Nvidia => {
                    t("NVIDIA (pilote propriétaire, modules ouverts)", "NVIDIA (proprietary driver, open modules)")
                }
                GpuDriver::Vm => t("Machines virtuelles (QEMU, SPICE)", "Virtual machines (QEMU, SPICE)"),
            };
            opt(label, *g)
        })
        .collect();
    let defaults: Vec<usize> =
        GpuDriver::ALL.iter().enumerate().filter(|(_, g)| sys.graphics.drivers.contains(g)).map(|(i, _)| i).collect();
    sys.graphics.drivers = cancelled(
        MultiSelect::new(t("Pilotes graphiques à inclure", "Graphics drivers to include"), gpus)
            .with_default(&defaults)
            .prompt(),
    )?
    .into_iter()
    .map(|o| o.value)
    .collect();

    let privileges: Vec<Privilege> =
        Privilege::ALL.iter().copied().filter(|p| *p != Privilege::Doas || available("doas")).collect();
    sys.privilege = pick(t("Élévation de privilèges", "Privilege elevation"), &privileges, sys.privilege, |p| match p
    {
        Privilege::Sudo => t("classique", "classic"),
        Privilege::Doas => t("minimaliste (OpenBSD)", "minimalist (OpenBSD)"),
        Privilege::Run0 => t("intégré à systemd 256+", "built into systemd 256+"),
    })?;

    sys.ntp = confirm(t("Synchroniser l’heure (NTP) ?", "Synchronize time (NTP)?"), sys.ntp)?;
    sys.oomd = confirm(
        t(
            "systemd-oomd (évite les gels quand la mémoire est pleine) ?",
            "systemd-oomd (avoid freezes when memory is full)?",
        ),
        sys.oomd,
    )?;
    sys.journal.persistent =
        confirm(t("Garder les journaux après redémarrage ?", "Keep logs across reboots?"), sys.journal.persistent)?;
    sys.services.enable = words(&text(
        t("Services systemd à activer en plus", "Extra systemd units to enable"),
        &sys.services.enable.join(" "),
    )?);

    let pm = &mut sys.package_manager;
    if matches!(d, Distro::Arch | Distro::Fedora) {
        pm.parallel_downloads = number(t("Téléchargements parallèles", "Parallel downloads"), pm.parallel_downloads)?;
    }
    if d != Distro::Arch {
        pm.nonfree = confirm(
            t(
                "Composants non libres (micrologiciels, pilotes, RPM Fusion) ?",
                "Non-free components (firmware, drivers, RPM Fusion)?",
            ),
            pm.nonfree,
        )?;
    } else {
        pm.multilib =
            confirm(t("Dépôt multilib (32 bits, jeux) ?", "multilib repository (32-bit, games)?"), pm.multilib)?;
        pm.aur_helper = pick(t("Assistant AUR", "AUR helper"), AurHelper::ALL, pm.aur_helper, |h| match h {
            AurHelper::None => t("aucun", "none"),
            AurHelper::Paru => t("en Rust", "written in Rust"),
            AurHelper::Yay => t("en Go", "written in Go"),
        })?;
    }
    Ok(())
}

pub fn run(output: Option<PathBuf>) -> Result<()> {
    let cat = Catalog::get();
    println!(
        "\n{}\n{}",
        ui::bold(&ui::cyan("  ╭─ Linux Factory ─────────────────────────────╮")),
        ui::dim("  Construis ta distribution Linux · Build your own Linux")
    );

    // Language.
    let cur = if ui::lang() == Lang::En { 1 } else { 0 };
    let lang = select("Langue / Language", vec![opt("Français", Lang::Fr), opt("English", Lang::En)], cur)?;
    ui::set_lang(lang);

    let expert = select(
        t("Mode", "Mode"),
        vec![
            opt(
                t("Rapide — distribution, thème, outils, utilisateur", "Quick — distribution, theme, tools, user"),
                false,
            ),
            opt(
                t(
                    "Complet — chaque détail (disque, bureau, sécurité…)",
                    "Complete — every detail (disk, desktop, security…)",
                ),
                true,
            ),
        ],
        0,
    )?;

    // ---------------------------------------------------------- base system
    ui::title(t("Système de base", "Base system"));
    let distros: Vec<Opt<Distro>> = Distro::ALL
        .iter()
        .map(|&d| {
            let info = cat.distro(d);
            opt(format!("{:<8} {}", info.name, ui::dim(info.desc.get(lang))), d)
        })
        .collect();
    let distro = select(t("Distribution", "Distribution"), distros, 0)?;
    let info = cat.distro(distro);
    let release = if info.releases.len() > 1 {
        let opts: Vec<Opt<String>> = info
            .releases
            .iter()
            .map(|r| {
                let mark = if r.id == info.default_release { t(" (recommandé)", " (recommended)") } else { "" };
                opt(format!("{}{mark}", r.name), r.id.clone())
            })
            .collect();
        let cursor = info.releases.iter().position(|r| r.id == info.default_release).unwrap_or(0);
        select(t("Version", "Release"), opts, cursor)?
    } else {
        String::new()
    };

    // ---------------------------------------------------------- theme
    ui::title(t("Apparence", "Look"));
    let themes: Vec<Opt<String>> = cat
        .themes
        .iter()
        .map(|th| {
            opt(format!("{:<22} {}", th.theme.name.get(lang), ui::dim(th.theme.desc.get(lang))), th.theme.id.clone())
        })
        .collect();
    let theme_id =
        select(t("Thème de départ (tout reste modifiable)", "Starting theme (everything stays editable)"), themes, 0)?;
    let mut r = Recipe::from_theme(&theme_id);
    r.base.distro = distro;
    r.base.release = release;
    r.packages.packs.clear();
    let suggested = cat.theme(&theme_id).map(|th| th.theme.suggested_packs.clone()).unwrap_or_default();

    r.meta.name = text(t("Nom de ton système", "Name of your system"), &format!("{theme_id}-{}", distro))?;

    // ---------------------------------------------------------- tools
    ui::title(t("Outils et applications", "Tools and apps"));
    let packs: Vec<Opt<String>> = cat
        .packs
        .iter()
        .map(|(id, p)| {
            let catname = cat
                .categories
                .get(&p.category)
                .map(|c| if lang == Lang::Fr { c.fr.as_str() } else { c.en.as_str() })
                .unwrap_or("");
            opt(
                format!(
                    "{:<28} {} {}",
                    p.name.get(lang),
                    ui::dim(&format!("[{catname}]")),
                    ui::dim(&p.apps.join(", "))
                ),
                id.clone(),
            )
        })
        .collect();
    let defaults: Vec<usize> =
        cat.packs.keys().enumerate().filter(|(_, id)| suggested.contains(id)).map(|(i, _)| i).collect();
    let chosen = cancelled(
        MultiSelect::new(
            t("Packs d'outils (espace = cocher, entrée = valider)", "Tool packs (space = toggle, enter = confirm)"),
            packs,
        )
        .with_default(&defaults)
        .with_page_size(14)
        .prompt(),
    )?;
    r.packages.packs = chosen.into_iter().map(|o| o.value).collect();

    if expert || confirm(t("Ajouter des applications une par une ?", "Add individual apps?"), false)? {
        let in_packs = cat.expand_apps(&r.packages);
        let apps: Vec<Opt<String>> = cat
            .apps
            .iter()
            .filter(|(id, a)| !a.hidden && !in_packs.contains(id))
            .map(|(id, a)| {
                let src = match a.source(distro) {
                    Source::Native { .. } => String::new(),
                    Source::Unavailable => ui::red(t(" [indisponible]", " [unavailable]")),
                    s => ui::yellow(&format!(" [{}]", s.label())),
                };
                opt(format!("{:<20} {}{src}", a.name, ui::dim(a.desc.get(lang))), id.clone())
            })
            .collect();
        let extra = cancelled(
            MultiSelect::new(t("Applications (tape pour filtrer)", "Apps (type to filter)"), apps)
                .with_page_size(14)
                .prompt(),
        )?;
        r.packages.apps = extra.into_iter().map(|o| o.value).collect();
    }

    // ---------------------------------------------------------- user & locale
    ui::title(t("Utilisateur et langue", "User and language"));
    let username = cancelled(
        Text::new(t("Nom d'utilisateur", "User name"))
            .with_default("user")
            .with_validator(|s: &str| {
                let ok = !s.is_empty()
                    && s.len() <= 32
                    && s.starts_with(|c: char| c.is_ascii_lowercase() || c == '_')
                    && s.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-');
                Ok(if ok {
                    inquire::validator::Validation::Valid
                } else {
                    inquire::validator::Validation::Invalid("a-z, 0-9, _ -".into())
                })
            })
            .prompt(),
    )?;
    r.users[0].name = username;
    if expert {
        r.users[0].full_name = text(t("Nom complet (optionnel)", "Full name (optional)"), "")?;
    }
    let pw = cancelled(
        Password::new(t("Mot de passe", "Password"))
            .with_display_mode(PasswordDisplayMode::Masked)
            .with_custom_confirmation_message(t("Confirme le mot de passe", "Confirm password"))
            .with_help_message(t(
                "vide = « factory » (à changer au premier démarrage)",
                "empty = \"factory\" (change it after first boot)",
            ))
            .prompt(),
    )?;
    r.users[0].password = Some(pw).filter(|p| !p.is_empty());
    r.users[0].autologin = confirm(t("Connexion automatique ?", "Automatic login?"), false)?;

    let mut locs: Vec<Opt<Option<usize>>> = LOCALES.iter().enumerate().map(|(i, l)| opt(l.3, Some(i))).collect();
    locs.push(opt(t("Autre…", "Other…"), None));
    let start = if lang == Lang::En { 4 } else { 0 };
    match select(t("Langue du système", "System language"), locs, start)? {
        Some(i) => {
            let (locale, keymap, tz, _) = LOCALES[i];
            r.base.locale = locale.into();
            r.base.keymap = keymap.into();
            r.base.timezone = tz.into();
            if expert {
                r.base.keymap = text(t("Disposition du clavier", "Keyboard layout"), keymap)?;
                r.base.timezone = text(t("Fuseau horaire", "Time zone"), tz)?;
            }
        }
        None => {
            r.base.locale = text("Locale", "en_US.UTF-8")?;
            r.base.keymap = text(t("Disposition du clavier", "Keyboard layout"), "us")?;
            r.base.timezone = text(t("Fuseau horaire", "Time zone"), "UTC")?;
        }
    }
    r.keybinds.keyboard_layout = r.base.keymap.split('-').next().unwrap_or("us").to_string();
    if expert {
        r.base.hostname = text(t("Nom de la machine", "Hostname"), &r.image_id())?;
    } else {
        r.base.hostname = r.image_id();
    }

    // ---------------------------------------------------------- desktop details
    if expert {
        ui::title(t("Bureau", "Desktop"));
        let d = &mut r.desktop;
        d.terminal = pick(t("Terminal", "Terminal"), Terminal::ALL, d.terminal, none)?;
        d.shell = pick("Shell", Shell::ALL, d.shell, |s| match s {
            Shell::Zsh => t("auto-complétion, plugins", "completion, plugins"),
            Shell::Fish => t("convivial, prêt à l'emploi", "friendly, works out of the box"),
            Shell::Bash => t("classique", "classic"),
        })?;
        d.launcher = pick(t("Lanceur d'applications", "App launcher"), Launcher::ALL, d.launcher, none)?;
        d.file_manager = pick(t("Gestionnaire de fichiers", "File manager"), FileManager::ALL, d.file_manager, none)?;
        d.notifications = pick("Notifications", Notifications::ALL, d.notifications, none)?;

        let b = &mut r.bar;
        b.enabled = confirm(t("Barre de statut ?", "Status bar?"), b.enabled)?;
        if b.enabled {
            b.engine = pick(t("Moteur de barre", "Bar engine"), BarEngine::ALL, b.engine, |e| match e {
                BarEngine::Waybar => t("léger, optimisé", "light, optimized"),
                BarEngine::Quickshell => t("riche, animé (QML)", "rich, animated (QML)"),
            })?;
            b.position = pick(t("Position", "Position"), &[Edge::Top, Edge::Bottom], b.position, none)?;
            b.style = pick(t("Style", "Style"), BarStyle::ALL, b.style, |s| match s {
                BarStyle::Pills => t("modules en pastilles", "pill-shaped modules"),
                BarStyle::Solid => t("bande pleine", "solid strip"),
                BarStyle::Floating => t("flottante, détachée des bords", "floating, detached"),
                BarStyle::Minimal => t("texte seul", "text only"),
                BarStyle::Islands => t("îlots flottants par groupe", "a floating island per group"),
                BarStyle::Frame => t("cadre autour de l’écran (Quickshell)", "frame around the screen (Quickshell)"),
            })?;
        }
        let w = &mut r.appearance.windows;
        w.rounding =
            number(t("Arrondi des fenêtres en px (0 = carré)", "Window corner radius in px (0 = square)"), w.rounding)?;
        w.gaps_out = number(t("Espace autour des fenêtres (px)", "Gaps around windows (px)"), w.gaps_out)?;
        w.border_width = number(t("Épaisseur des bordures (px)", "Border width (px)"), w.border_width)?;
        r.appearance.animations.preset =
            pick(t("Animations", "Animations"), AnimPreset::ALL, r.appearance.animations.preset, |a| match a {
                AnimPreset::Smooth => t("douces", "smooth"),
                AnimPreset::Snappy => t("rapides", "fast"),
                AnimPreset::Bouncy => t("rebond", "bouncy"),
                AnimPreset::Slide => t("glissement", "slide"),
                AnimPreset::Fade => t("fondu", "fade"),
                AnimPreset::None => t("aucune (performances)", "none (performance)"),
            })?;
        let mut walls: Vec<Opt<String>> =
            cat.wallpapers.iter().map(|w| opt(w.name.clone(), format!("builtin:{}", w.id))).collect();
        walls.push(opt(t("Mon image…", "My image…"), String::new()));
        let cur = walls.iter().position(|o| o.value == r.appearance.wallpaper).unwrap_or(0);
        let mut wall = select(t("Fond d'écran", "Wallpaper"), walls, cur)?;
        if wall.is_empty() {
            wall = text(t("Chemin de l'image", "Image path"), "")?;
        }
        r.appearance.wallpaper = wall;
        r.appearance.palette_from_wallpaper = confirm(
            t("Couleurs extraites du fond d'écran (style pywal) ?", "Colors from the wallpaper (pywal style)?"),
            r.appearance.palette_from_wallpaper,
        )?;
        r.appearance.terminal.fastfetch_style =
            pick("fastfetch", FastfetchStyle::ALL, r.appearance.terminal.fastfetch_style, none)?;
    }

    // ---------------------------------------------------------- disk
    if expert {
        ui::title(t("Disque", "Disk"));
        let d = &mut r.disk;
        d.size_gb = number(t("Taille du disque (Go)", "Disk size (GB)"), d.size_gb)?;
        d.filesystem = pick(t("Système de fichiers", "File system"), Filesystem::ALL, d.filesystem, |f| match f {
            Filesystem::Btrfs => t("instantanés, compression", "snapshots, compression"),
            Filesystem::Ext4 => t("simple, éprouvé", "simple, proven"),
            Filesystem::Xfs => t("performant sur gros fichiers", "fast with large files"),
        })?;
        if d.filesystem == Filesystem::Btrfs {
            d.snapshots =
                confirm(t("Instantanés automatiques (snapper) ?", "Automatic snapshots (snapper)?"), d.snapshots)?;
        }
        d.encryption = confirm(t("Chiffrer le disque (LUKS) ?", "Encrypt the disk (LUKS)?"), d.encryption)?;
        d.bootloader = pick(
            t("Chargeur de démarrage", "Boot loader"),
            &[Bootloader::SystemdBoot, Bootloader::Grub],
            d.bootloader,
            none,
        )?;
        d.swap = pick("Swap", Swap::ALL, d.swap, |s| match s {
            Swap::Zram => t("compressé en mémoire (recommandé)", "compressed in RAM (recommended)"),
            Swap::File => t("fichier sur disque", "file on disk"),
            Swap::Partition => t("partition dédiée", "dedicated partition"),
            Swap::None => t("aucun", "none"),
        })?;
        if matches!(d.swap, Swap::File | Swap::Partition) {
            d.swap_size_gb = number(t("Taille du swap (Go)", "Swap size (GB)"), d.swap_size_gb)?;
        }
        d.esp_size_mb = number(t("Partition EFI (Mo)", "EFI partition (MB)"), d.esp_size_mb)?;
        d.home_partition = confirm(t("Partition /home séparée ?", "Separate /home partition?"), d.home_partition)?;
        if d.home_partition {
            d.home_size_gb = number(t("Taille de /home (Go)", "/home size (GB)"), d.home_size_gb)?;
        }
        if d.filesystem == Filesystem::Btrfs {
            d.subvolumes = words(&text(
                t("Sous-volumes Btrfs (séparés par des espaces)", "Btrfs subvolumes (space separated)"),
                &d.subvolumes.join(" "),
            )?);
        }
    }

    // ---------------------------------------------------------- architecture
    if expert {
        architecture(&mut r, cat)?;
    }

    // ---------------------------------------------------------- security
    ui::title(t("Sécurité et réseau", "Security and network"));
    let profile =
        pick(t("Profil de sécurité", "Security profile"), SecProfile::ALL, r.security.profile, |p| match p {
            SecProfile::Standard => t("pare-feu, AppArmor — usage quotidien", "firewall, AppArmor — everyday use"),
            SecProfile::Hardened => t(
                "+ DNS chiffré Cloudflare, fail2ban, MAC aléatoire, noyau durci",
                "+ encrypted Cloudflare DNS, fail2ban, random MAC, hardened kernel",
            ),
            SecProfile::Paranoid => {
                t("+ Quad9 DNSSEC, USBGuard, Firejail, Tor", "+ Quad9 DNSSEC, USBGuard, Firejail, Tor")
            }
            SecProfile::Custom => t("je choisis chaque option", "I choose every option"),
        })?;
    r.security = Security::preset(profile);
    if expert || profile == SecProfile::Custom {
        let s = &mut r.security;
        s.firewall.backend = pick(t("Pare-feu", "Firewall"), FirewallBackend::ALL, s.firewall.backend, none)?;
        s.dns.provider = pick("DNS", DnsProvider::ALL, s.dns.provider, |p| match p {
            DnsProvider::System => t("celui du réseau (box, FAI)", "the network's (router, ISP)"),
            DnsProvider::Cloudflare => "1.1.1.1",
            DnsProvider::CloudflareFamily => {
                t("1.1.1.3 — bloque malware et contenus adultes", "1.1.1.3 — blocks malware and adult content")
            }
            DnsProvider::Quad9 => t("9.9.9.9 — bloque les domaines malveillants", "9.9.9.9 — blocks malicious domains"),
            DnsProvider::Adguard => t("bloque les publicités", "blocks ads"),
            _ => "",
        })?;
        if s.dns.provider == DnsProvider::Custom {
            let servers =
                text(t("Serveurs DNS (séparés par des espaces)", "DNS servers (space separated)"), "1.1.1.1 9.9.9.9")?;
            s.dns.servers = servers.split_whitespace().map(str::to_string).collect();
        }
        if s.dns.provider == DnsProvider::Nextdns {
            s.dns.nextdns_id = text("NextDNS ID", "")?;
        }
        if s.dns.provider != DnsProvider::System {
            s.dns.protocol =
                pick(t("Chiffrement DNS", "DNS encryption"), DnsProtocol::ALL, s.dns.protocol, |p| match p {
                    DnsProtocol::Plain => t("non chiffré", "unencrypted"),
                    DnsProtocol::Dot => "DNS-over-TLS",
                    DnsProtocol::Doh => "DNS-over-HTTPS",
                })?;
        }
        let toggles: [(&str, &str, bool); 10] = [
            ("AppArmor", "AppArmor", s.apparmor),
            ("fail2ban", "fail2ban", s.fail2ban),
            ("Adresse MAC aléatoire", "Random MAC address", s.mac_randomization),
            ("Noyau durci (sysctl, cmdline)", "Kernel hardening (sysctl, cmdline)", s.kernel_hardening),
            ("USBGuard", "USBGuard", s.usbguard),
            ("Firejail (bac à sable)", "Firejail (sandbox)", s.firejail),
            ("Mises à jour automatiques", "Automatic updates", s.auto_updates),
            ("Serveur SSH", "SSH server", s.ssh_server),
            ("WireGuard (VPN)", "WireGuard (VPN)", s.wireguard),
            ("Tor", "Tor", s.tor),
        ];
        let opts: Vec<Opt<usize>> = toggles.iter().enumerate().map(|(i, (fr, en, _))| opt(t(fr, en), i)).collect();
        let defaults: Vec<usize> = toggles.iter().enumerate().filter(|(_, x)| x.2).map(|(i, _)| i).collect();
        let on: Vec<usize> =
            cancelled(MultiSelect::new(t("Options", "Options"), opts).with_default(&defaults).prompt())?
                .into_iter()
                .map(|o| o.value)
                .collect();
        let has = |i: usize| on.contains(&i);
        s.apparmor = has(0);
        s.fail2ban = has(1);
        s.mac_randomization = has(2);
        s.kernel_hardening = has(3);
        s.usbguard = has(4);
        s.firejail = has(5);
        s.auto_updates = has(6);
        s.ssh_server = has(7);
        s.wireguard = has(8);
        s.tor = has(9);
        if profile != SecProfile::Custom && *s != Security::preset(profile) {
            s.profile = SecProfile::Custom;
        }
    }

    // ---------------------------------------------------------- output
    ui::title(t("Sortie", "Output"));
    let targets = [OutputTarget::Vm, OutputTarget::Iso, OutputTarget::Usb, OutputTarget::Install];
    r.output.target = pick(t("Que construire ?", "What to build?"), &targets, r.output.target, |o| match o {
        OutputTarget::Iso => t("ISO live + installeur (DVD, VM, clé)", "live ISO + installer (DVD, VM, stick)"),
        OutputTarget::Usb => t("clé USB bootable", "bootable USB stick"),
        OutputTarget::Install => t("installer sur un autre disque de ce PC", "install on another disk of this PC"),
        _ => t("machine virtuelle de test", "test virtual machine"),
    })?;
    match r.output.target {
        OutputTarget::Vm => {
            r.output.image_format = pick(
                t("Format de l'image VM", "VM image format"),
                ImageFormat::ALL,
                r.output.image_format,
                |f| match f {
                    ImageFormat::Qcow2 => "QEMU / virt-manager / GNOME Boxes",
                    ImageFormat::Raw => t("brut (dd)", "raw (dd)"),
                    ImageFormat::Vmdk => "VMware",
                    ImageFormat::Vdi => "VirtualBox",
                },
            )?
        }
        OutputTarget::Usb => {
            r.output.usb.mode = pick(t("Type de clé", "Stick type"), UsbMode::ALL, r.output.usb.mode, |m| match m {
                UsbMode::Persistent => t(
                    "persistante : le système complet, garde les modifications",
                    "persistent: the whole system, keeps changes",
                ),
                UsbMode::Live => {
                    t("live : l'ISO, repart à zéro à chaque démarrage", "live: the ISO, starts fresh on every boot")
                }
            })?;
            if r.output.usb.mode == UsbMode::Persistent && r.disk.size_gb > 24 {
                r.disk.size_gb = 16;
                println!(
                    "{}",
                    ui::dim(t(
                        "Image ramenée à 16 Go : elle s'agrandit ensuite à la taille de la clé.",
                        "Image reduced to 16 GB: it then grows to the size of the stick."
                    ))
                );
            }
        }
        OutputTarget::Install => {
            r.output.install.boot_entry = pick(
                t("Démarrage du nouveau système", "Starting the new system"),
                BootEntry::ALL,
                r.output.install.boot_entry,
                |e| match e {
                    BootEntry::Next => t(
                        "une fois, au prochain démarrage (le système actuel reste par défaut)",
                        "once, at the next start (the current system stays the default)",
                    ),
                    BootEntry::First => t("par défaut", "by default"),
                    BootEntry::None => t("depuis le menu de démarrage du firmware", "from the firmware boot menu"),
                },
            )?;
        }
        _ => {}
    }
    if r.output.is_live() {
        r.installer.enabled = confirm(
            t(
                "Mettre l'installeur sur le support (installer ensuite sur un PC) ?",
                "Put the installer on the medium (install on a PC later)?",
            ),
            true,
        )?;
    }
    if expert {
        r.output.vm.memory_mb =
            number(t("Mémoire de la VM de test (Mio)", "Test VM memory (MiB)"), r.output.vm.memory_mb)?;
        r.output.vm.cpus = number(t("Processeurs de la VM", "VM CPUs"), r.output.vm.cpus)?;
    }
    r.extras.factory_tool = confirm(
        t(
            "Installer l'outil Linux Factory dans le système (réappliquer des thèmes plus tard) ?",
            "Install the Linux Factory helper in the system (re-apply themes later)?",
        ),
        false,
    )?;
    r.normalize();

    // ---------------------------------------------------------- summary
    ui::title(t("Résumé", "Summary"));
    let res = lf_core::resolve::resolve(&r, cat);
    println!("  {:<14} {} {}", t("Système", "System"), cat.distro(r.base.distro).name, cat.release_for(&r.base));
    println!("  {:<14} {}", t("Thème", "Theme"), r.appearance.theme);
    println!(
        "  {:<14} {}",
        "Packs",
        if r.packages.packs.is_empty() { "—".into() } else { r.packages.packs.join(", ") }
    );
    println!(
        "  {:<14} {} native, {} Flatpak, {} pipx",
        t("Paquets", "Packages"),
        res.native.len() + res.backports.len(),
        res.flatpak.len(),
        res.pipx.len()
    );
    println!("  {:<14} {} ({})", t("Sécurité", "Security"), r.security.profile, r.security.dns.provider);
    let issues = validate::validate(&r, cat);
    ui::print_issues(&issues);

    let default_out = output.unwrap_or_else(|| crate::default_output(&r));
    let out = PathBuf::from(text(
        t("Enregistrer la recette sous", "Save the recipe as"),
        &default_out.display().to_string(),
    )?);
    if out.exists()
        && !confirm(&format!("{} {}", out.display(), t("existe. Remplacer ?", "exists. Overwrite?")), false)?
    {
        bail!("{}", t("rien n'a été écrit", "nothing was written"));
    }
    crate::save(&r, &out)?;
    ui::ok(&format!("{} {}", t("Recette enregistrée :", "Recipe saved:"), out.display()));

    if has_errors(&issues) {
        println!(
            "{}",
            ui::yellow(t(
                "Corrige les erreurs puis lance : lf build <recette>",
                "Fix the errors, then run: lf build <recipe>"
            ))
        );
        return Ok(());
    }
    if confirm(t("Construire l'image maintenant ?", "Build the image now?"), true)? {
        let run = confirm(t("La démarrer en VM ensuite ?", "Boot it in a VM afterwards?"), true)?;
        crate::build_cmd(&out, None, lf_core::build::Runner::Auto, None, false, run)?;
    } else {
        println!("{} lf build {}", ui::dim(t("Plus tard :", "Later:")), out.display());
        println!("{} lf gui", ui::dim(t("Éditeur visuel :", "Visual editor:")));
    }
    Ok(())
}
