//! Recipe validation: errors block the build, warnings explain adjustments,
//! infos describe what will happen. Messages are bilingual.

use crate::catalog::{Catalog, Lang};
use crate::color::Rgba;
use crate::recipe::*;
use crate::resolve::{components, is_video, resolve, startup_app_id, Components, Resolved};
use crate::widgets;
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    Error,
    Warning,
    Info,
}

#[derive(Debug, Clone, Serialize)]
pub struct Issue {
    pub level: Level,
    pub code: String,
    /// Recipe path the issue relates to (e.g. `desktop.environment`).
    pub path: String,
    pub fr: String,
    pub en: String,
}
impl Issue {
    pub fn message(&self, lang: Lang) -> &str {
        match lang {
            Lang::Fr => &self.fr,
            Lang::En => &self.en,
        }
    }
}

struct Report(Vec<Issue>);
impl Report {
    fn push(&mut self, level: Level, code: &str, path: &str, fr: impl Into<String>, en: impl Into<String>) {
        self.0.push(Issue { level, code: code.into(), path: path.into(), fr: fr.into(), en: en.into() });
    }
    fn error(&mut self, code: &str, path: &str, fr: impl Into<String>, en: impl Into<String>) {
        self.push(Level::Error, code, path, fr, en)
    }
    fn warn(&mut self, code: &str, path: &str, fr: impl Into<String>, en: impl Into<String>) {
        self.push(Level::Warning, code, path, fr, en)
    }
    fn info(&mut self, code: &str, path: &str, fr: impl Into<String>, en: impl Into<String>) {
        self.push(Level::Info, code, path, fr, en)
    }
}

pub fn has_errors(issues: &[Issue]) -> bool {
    issues.iter().any(|i| i.level == Level::Error)
}

fn valid_unix_name(s: &str) -> bool {
    let mut chars = s.chars();
    matches!(chars.next(), Some(c) if c.is_ascii_lowercase() || c == '_')
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-')
        && s.len() <= 32
}

fn valid_hostname(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 63
        && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
        && !s.starts_with('-')
        && !s.ends_with('-')
}

pub fn validate(recipe: &Recipe, catalog: &Catalog) -> Vec<Issue> {
    let mut r = Report(Vec::new());
    let d = recipe.base.distro;
    let info = catalog.distro(d);
    let release = catalog.release_for(&recipe.base).to_string();

    // ── Base ──
    if !info.releases.iter().any(|rel| rel.id == release) {
        let list = info.releases.iter().map(|r| r.id.as_str()).collect::<Vec<_>>().join(", ");
        r.error(
            "release.unknown",
            "base.release",
            format!("Version « {release} » inconnue pour {}. Choix : {list}.", info.name),
            format!("Unknown release “{release}” for {}. Choices: {list}.", info.name),
        );
    }
    if !info.supports(recipe.base.arch) {
        r.error(
            "arch.unsupported",
            "base.arch",
            format!(
                "{} n'existe qu'en x86_64 (Arch Linux ARM est un projet à part, non pris en charge). Pour ARM, choisis Debian, Ubuntu ou Fedora.",
                info.name
            ),
            format!(
                "{} only exists for x86_64 (Arch Linux ARM is a separate project, not supported). For ARM, pick Debian, Ubuntu or Fedora.",
                info.name
            ),
        );
    } else if recipe.base.arch == CpuArch::Aarch64 {
        r.info(
            "arch.aarch64",
            "base.arch",
            "Image ARM (aarch64) pour les machines ARM qui démarrent en UEFI : serveurs, VM, PC portables ARM. Un Raspberry Pi a besoin d'un firmware UEFI. Depuis un PC x86_64, la construction passe par l'émulation (qemu-user-static) : plus lente.",
            "ARM (aarch64) image for ARM machines that boot with UEFI: servers, VMs, ARM laptops. A Raspberry Pi needs a UEFI firmware. From an x86_64 PC, the build goes through emulation (qemu-user-static): slower.",
        );
        if recipe.base.microcode {
            r.info(
                "arch.microcode",
                "base.microcode",
                "Les mises à jour de microcode Intel/AMD ne concernent pas ARM : ignorées.",
                "Intel/AMD microcode updates do not apply to ARM: skipped.",
            );
        }
    }
    if !info.kernels.contains_key(recipe.base.kernel.as_str()) {
        let list = info.kernels.keys().cloned().collect::<Vec<_>>().join(", ");
        r.warn(
            "kernel.unavailable",
            "base.kernel",
            format!(
                "Le noyau « {} » n'existe pas sur {} ; noyau par défaut utilisé (disponibles : {list}).",
                recipe.base.kernel, info.name
            ),
            format!(
                "Kernel “{}” is not available on {}; using the default one (available: {list}).",
                recipe.base.kernel, info.name
            ),
        );
    }
    if !valid_hostname(&recipe.base.hostname) {
        r.error(
            "hostname.invalid",
            "base.hostname",
            "Nom de machine invalide (lettres, chiffres et tirets uniquement).",
            "Invalid hostname (letters, digits and dashes only).",
        );
    }
    if !recipe.base.locale.contains('_') {
        r.warn(
            "locale.format",
            "base.locale",
            "Locale attendue au format fr_FR.UTF-8.",
            "Locale expected as en_US.UTF-8.",
        );
    }

    // ── Users ──
    if recipe.users.is_empty() {
        r.error("users.none", "users", "Il faut au moins un utilisateur.", "At least one user is required.");
    }
    if !recipe.users.iter().any(|u| u.admin) {
        r.warn("users.no_admin", "users", "Aucun utilisateur administrateur (sudo).", "No administrator (sudo) user.");
    }
    for (i, u) in recipe.users.iter().enumerate() {
        let path = format!("users[{i}]");
        if !valid_unix_name(&u.name) || u.name == "root" {
            r.error(
                "user.name",
                &path,
                format!("Nom d'utilisateur « {} » invalide (minuscules, chiffres, - et _).", u.name),
                format!("Invalid user name “{}” (lowercase, digits, - and _).", u.name),
            );
        }
        if u.password.as_deref().unwrap_or("").is_empty() && u.password_hash.as_deref().unwrap_or("").is_empty() {
            r.warn(
                "user.password",
                &path,
                format!("Pas de mot de passe pour « {} » : « factory » sera utilisé, change-le après la première connexion.", u.name),
                format!("No password for “{}”: “factory” will be used, change it after first login.", u.name),
            );
        }
    }
    if recipe.users.iter().filter(|u| u.autologin).count() > 1 {
        r.warn(
            "user.autologin",
            "users",
            "Un seul utilisateur peut avoir la connexion automatique.",
            "Only one user can auto-login.",
        );
    }

    // ── Desktop ──
    let comps = components(recipe, catalog);
    let env = recipe.desktop.environment;
    if env == Environment::Hyprland {
        let hypr = catalog.app("hyprland").map(|a| a.source(d));
        let too_old = matches!((d, release.as_str()), (Distro::Debian, "bookworm") | (Distro::Ubuntu, "noble"));
        if too_old || !hypr.as_ref().is_some_and(|s| s.is_available()) {
            r.error(
                "hyprland.unavailable",
                "desktop.environment",
                format!("Hyprland n'est pas disponible sur {} {release}. Choisis Arch, Fedora, Debian trixie/sid ou Ubuntu 26.04.", info.name),
                format!("Hyprland is not available on {} {release}. Pick Arch, Fedora, Debian trixie/sid or Ubuntu 26.04.", info.name),
            );
        }
        if d == Distro::Fedora {
            r.info(
                "hyprland.copr",
                "desktop.environment",
                "Fedora a retiré Hyprland de ses dépôts officiels : il sera installé depuis le COPR communautaire nett00n/hyprland (signé), qui reste activé pour les mises à jour.",
                "Fedora dropped Hyprland from its official repositories: it will be installed from the community COPR nett00n/hyprland (signed), which stays enabled for updates.",
            );
        }
        if d == Distro::Debian && release == "trixie" {
            r.info(
                "hyprland.backports",
                "desktop.environment",
                "Hyprland sera installé depuis trixie-backports (version récente).",
                "Hyprland will be installed from trixie-backports (recent version).",
            );
        }
    } else if env != Environment::None
        && (recipe.bar.enabled || !recipe.widgets.is_empty() || recipe.dock.enabled || !recipe.startup.is_empty())
    {
        r.info(
            "desktop.rice_hyprland_only",
            "desktop.environment",
            "Barre, widgets, dock, animations et scène de démarrage s'appliquent à Hyprland uniquement pour l'instant.",
            "Bar, widgets, dock, animations and startup scene only apply to Hyprland for now.",
        );
    }
    if comps.quickshell_missing {
        r.warn(
            "quickshell.unavailable",
            "widgets",
            format!(
                "Quickshell n'est pas disponible sur {} : widgets et dock désactivés, barre Waybar utilisée.",
                info.name
            ),
            format!(
                "Quickshell is not available on {}: widgets and dock disabled, Waybar used for the bar.",
                info.name
            ),
        );
    }
    if recipe.desktop.lock_screen == LockScreen::Hyprlock && comps.lock_screen == LockScreen::Swaylock {
        r.warn(
            "lock.fallback",
            "desktop.lock_screen",
            "hyprlock indisponible : swaylock utilisé.",
            "hyprlock unavailable: using swaylock.",
        );
    }
    if recipe.desktop.display_manager == DisplayManager::Ly && comps.display_manager == DisplayManager::Greetd {
        r.warn(
            "dm.fallback",
            "desktop.display_manager",
            "ly indisponible : greetd utilisé.",
            "ly unavailable: using greetd.",
        );
    }

    // ── Appearance ──
    let a = &recipe.appearance;
    if let Some(id) = a.wallpaper.strip_prefix("builtin:") {
        if catalog.wallpaper_svg(id).is_none() {
            r.error(
                "wallpaper.unknown",
                "appearance.wallpaper",
                format!("Fond d'écran intégré « {id} » inconnu."),
                format!("Unknown builtin wallpaper “{id}”."),
            );
        }
    } else if !a.wallpaper.is_empty() && !std::path::Path::new(&a.wallpaper).exists() {
        r.error(
            "wallpaper.missing",
            "appearance.wallpaper",
            format!("Fichier de fond d'écran introuvable : {}", a.wallpaper),
            format!("Wallpaper file not found: {}", a.wallpaper),
        );
    }
    if is_video(&a.wallpaper) {
        r.error(
            "wallpaper.video",
            "appearance.wallpaper",
            "Une vidéo ne peut pas être une image fixe : mets-la dans appearance.background.video, en mode « animated ».",
            "A video cannot be a still wallpaper: put it in appearance.background.video, with the “animated” mode.",
        );
    } else if a.wallpaper.to_ascii_lowercase().ends_with(".gif") && a.background.mode != WallpaperMode::Animated {
        r.info(
            "wallpaper.gif_still",
            "appearance.wallpaper",
            "Un GIF en image fixe n’affiche que sa première image : le mode « animated » (appearance.background.video) le fait bouger.",
            "A GIF as a still wallpaper shows its first frame: the “animated” mode (appearance.background.video) plays it.",
        );
    }
    validate_background(recipe, catalog, &comps, &info.name, &mut r);
    let colors = [
        ("background", &a.colors.background),
        ("surface", &a.colors.surface),
        ("foreground", &a.colors.foreground),
        ("muted", &a.colors.muted),
        ("accent", &a.colors.accent),
        ("accent2", &a.colors.accent2),
        ("urgent", &a.colors.urgent),
        ("border_inactive", &a.windows.border_inactive),
    ];
    for (name, c) in colors {
        if Rgba::parse(c).is_none() {
            r.error(
                "color.invalid",
                &format!("appearance.colors.{name}"),
                format!("Couleur invalide : {c}"),
                format!("Invalid color: {c}"),
            );
        }
    }
    for c in a.windows.border_active.iter().chain(a.colors.terminal.iter()) {
        if Rgba::parse(c).is_none() {
            r.error("color.invalid", "appearance", format!("Couleur invalide : {c}"), format!("Invalid color: {c}"));
        }
    }
    if !a.colors.terminal.is_empty() && a.colors.terminal.len() != 16 {
        r.warn(
            "terminal.colors",
            "appearance.colors.terminal",
            "Il faut 16 couleurs de terminal ; elles seront générées automatiquement.",
            "16 terminal colors are required; they will be generated automatically.",
        );
    }
    if a.windows.border_active.is_empty() {
        r.error(
            "border.empty",
            "appearance.windows.border_active",
            "Couleur de bordure active manquante.",
            "Missing active border color.",
        );
    }
    if let (Some(fg), Some(bg)) = (Rgba::parse(&a.colors.foreground), Rgba::parse(&a.colors.background)) {
        if fg.contrast(&bg) < 3.0 {
            r.warn(
                "contrast.low",
                "appearance.colors",
                "Contraste texte/fond faible : le texte risque d'être illisible.",
                "Low text/background contrast: text may be hard to read.",
            );
        }
    }
    if a.terminal.fastfetch_logo == FastfetchLogo::Image
        && !matches!(recipe.desktop.terminal, Terminal::Kitty | Terminal::Wezterm)
    {
        r.warn(
            "fastfetch.image",
            "appearance.terminal.fastfetch_logo",
            "Le logo image de fastfetch nécessite kitty ou WezTerm (protocole d'images).",
            "fastfetch image logos need kitty or WezTerm (image protocol).",
        );
    }

    // ── Bar ──
    if comps.hyprland && recipe.bar.enabled {
        let all: Vec<_> = recipe.bar.left.iter().chain(&recipe.bar.center).chain(&recipe.bar.right).collect();
        for (i, m) in all.iter().enumerate() {
            if all[..i].contains(m) {
                r.warn(
                    "bar.duplicate",
                    "bar",
                    format!("Module « {m} » présent deux fois."),
                    format!("Module “{m}” appears twice."),
                );
            }
        }
        if all.is_empty() {
            r.warn("bar.empty", "bar", "La barre n'a aucun module.", "The bar has no modules.");
        }
        if comps.bar_engine == Some(BarEngine::Quickshell) {
            use BarModule::*;
            for m in all.iter().filter(|m| matches!(m, Backlight | KeyboardLayout | IdleInhibitor)) {
                r.info(
                    "bar.qs_module",
                    "bar",
                    format!("Le module « {m} » n'existe pas encore dans la barre Quickshell ; il sera ignoré."),
                    format!("Module “{m}” is not yet available in the Quickshell bar; it will be skipped."),
                );
            }
        }
    }

    if comps.hyprland
        && recipe.bar.enabled
        && recipe.bar.style == BarStyle::Frame
        && comps.bar_engine != Some(BarEngine::Quickshell)
    {
        r.info(
            "bar.frame_waybar",
            "bar.style",
            "Le cadre autour de l’écran est dessiné par Quickshell (moteur de barre « quickshell », Arch ou Fedora) : Waybar affiche une barre pleine.",
            "The frame around the screen is drawn by Quickshell (bar engine “quickshell”, Arch or Fedora): Waybar shows a solid bar.",
        );
    }

    // ── Widgets ──
    for (i, w) in recipe.widgets.iter().enumerate() {
        if w.x + w.w > 1.001 || w.y + w.h > 1.001 {
            r.warn(
                "widget.offscreen",
                &format!("widgets[{i}]"),
                format!("Le widget « {} » dépasse de l'écran.", w.kind),
                format!("Widget “{}” goes past the screen edge.", w.kind),
            );
        }
        if w.kind == WidgetKind::Image && w.options.get("path").is_none_or(|p| p.trim().is_empty()) {
            r.warn(
                "widget.image",
                &format!("widgets[{i}]"),
                "Widget image sans fichier.",
                "Image widget without a file.",
            );
        }
        if w.kind == WidgetKind::Activity
            && w.options.get("source").map(|s| s.trim()) == Some("github")
            && w.options.get("user").is_none_or(|u| u.trim().is_empty())
        {
            r.warn(
                "widget.activity_user",
                &format!("widgets[{i}].options.user"),
                "Widget activité : la source GitHub demande un nom de compte.",
                "Activity widget: the GitHub source needs an account name.",
            );
        }
        for (key, value) in &w.options {
            let path = format!("widgets[{i}].options.{key}");
            let Some(spec) = widgets::spec(w.kind, key) else {
                r.warn(
                    "widget.option_unknown",
                    &path,
                    format!("Le widget « {} » n'a pas de réglage « {key} » ; il sera ignoré.", w.kind),
                    format!("Widget “{}” has no “{key}” setting; it will be ignored.", w.kind),
                );
                continue;
            };
            if let Some((fr, en)) = widgets::check(spec, value) {
                r.error(
                    "widget.option_invalid",
                    &path,
                    format!("Widget « {} », réglage « {key} » : {fr}.", w.kind),
                    format!("Widget “{}”, setting “{key}”: {en}.", w.kind),
                );
                continue;
            }
            let v = value.trim();
            match spec.kind {
                widgets::OptKind::Image if !v.is_empty() => {
                    if let Some(id) = v.strip_prefix("builtin:") {
                        if catalog.wallpaper_svg(id).is_none() {
                            r.error(
                                "widget.image_unknown",
                                &path,
                                format!("Image intégrée « {id} » inconnue."),
                                format!("Unknown builtin image “{id}”."),
                            );
                        }
                    } else if !std::path::Path::new(v).exists() {
                        r.error(
                            "widget.image_missing",
                            &path,
                            format!("Image introuvable : {v}"),
                            format!("Image not found: {v}"),
                        );
                    }
                }
                widgets::OptKind::Apps => {
                    for id in widgets::list(v) {
                        if !matches!(id, "terminal" | "files" | "browser") && catalog.app(id).is_none() {
                            r.warn(
                                "widget.app_unknown",
                                &path,
                                format!("Application « {id} » inconnue du catalogue : elle sera lancée telle quelle."),
                                format!("Application “{id}” is not in the catalog: it will be run as is."),
                            );
                        }
                    }
                }
                _ => {}
            }
        }
    }

    // ── Startup scene ──
    for (i, s) in recipe.startup.iter().enumerate() {
        if s.command.trim().is_empty() {
            r.error("startup.empty", &format!("startup[{i}]"), "Commande de démarrage vide.", "Empty startup command.");
        } else if startup_app_id(catalog, &s.command).is_none() {
            r.info(
                "startup.raw",
                &format!("startup[{i}]"),
                format!("« {} » n'est pas dans le catalogue : la commande doit exister dans le système.", s.command),
                format!("“{}” is not in the catalog: the command must exist in the system.", s.command),
            );
        }
        if s.workspace == 0 || s.workspace > 10 {
            r.warn(
                "startup.workspace",
                &format!("startup[{i}]"),
                "Espace de travail entre 1 et 10.",
                "Workspace must be between 1 and 10.",
            );
        }
    }

    // ── Packages ──
    for p in &recipe.packages.packs {
        if !catalog.packs.contains_key(p) {
            r.error("pack.unknown", "packages.packs", format!("Pack inconnu : {p}"), format!("Unknown pack: {p}"));
        }
    }
    for a in &recipe.packages.apps {
        if catalog.app(a).is_none() {
            r.error("app.unknown", "packages.apps", format!("Application inconnue : {a}"), format!("Unknown app: {a}"));
        }
    }
    let res = resolve(recipe, catalog);
    for id in &res.unavailable {
        let app = catalog.app(id);
        let name = app.map(|a| a.name.as_str()).unwrap_or(id);
        if app.is_some_and(|a| a.x86_only) && recipe.base.arch != CpuArch::X86_64 {
            r.warn(
                "app.x86_only",
                "packages",
                format!("{name} n'existe pas pour ARM (aarch64) et sera ignoré."),
                format!("{name} has no ARM (aarch64) build and will be skipped."),
            );
            continue;
        }
        r.warn(
            "app.unavailable",
            "packages",
            format!("{name} n'est pas disponible sur {} et sera ignoré.", info.name),
            format!("{name} is not available on {} and will be skipped.", info.name),
        );
    }
    if res.multilib {
        r.info(
            "arch.multilib",
            "packages",
            "Le dépôt multilib sera activé (Steam, Wine).",
            "The multilib repository will be enabled (Steam, Wine).",
        );
    }
    if res.needs_firstboot_network() {
        let mut what = vec![];
        if !res.flatpak.is_empty() {
            what.push(format!("{} Flatpak", res.flatpak.len()));
        }
        if !res.pipx.is_empty() {
            what.push(format!("{} pipx", res.pipx.len()));
        }
        if !res.scripts.is_empty() {
            what.push(format!("{} script(s)", res.scripts.len()));
        }
        if !res.aur.is_empty() {
            what.push(format!("{} AUR", res.aur.len()));
        }
        if !res.copr.is_empty() {
            what.push(format!("{} COPR", res.copr.values().map(|v| v.len()).sum::<usize>()));
        }
        let what = what.join(", ");
        r.info(
            "firstboot.network",
            "packages",
            format!("Installés au premier démarrage (Internet requis) : {what}."),
            format!("Installed at first boot (Internet required): {what}."),
        );
    }

    // ── Disk ──
    let disk = &recipe.disk;
    if disk.size_gb < 8 {
        r.error("disk.size", "disk.size_gb", "Image trop petite (8 Go minimum).", "Image too small (8 GB minimum).");
    }
    if disk.bootloader == Bootloader::Limine {
        r.warn(
            "boot.limine",
            "disk.bootloader",
            "Limine n'est pas encore géré : systemd-boot utilisé.",
            "Limine is not supported yet: using systemd-boot.",
        );
    }
    if disk.secure_boot {
        if disk.bootloader == Bootloader::Grub {
            r.error(
                "boot.secureboot_grub",
                "disk.bootloader",
                "Secure Boot avec tes clés passe par systemd-boot (signé avec l'image noyau unifiée) : choisis systemd-boot.",
                "Secure Boot with your keys goes through systemd-boot (signed with the unified kernel image): pick systemd-boot.",
            );
        }
        r.info(
            "boot.secureboot",
            "disk.secure_boot",
            "Signée avec tes clés (créées une fois dans ~/LinuxFactory/secureboot ; garde-les et sauvegarde-les). Le PC les enrôle une fois, firmware en mode Setup : tout seul en VM, depuis le menu de démarrage sur un PC.",
            "Signed with your keys (created once in ~/LinuxFactory/secureboot; keep them and back them up). The PC enrolls them once, firmware in Setup Mode: by itself in a VM, from the boot menu on a PC.",
        );
        r.warn(
            "boot.secureboot_updates",
            "disk.secure_boot",
            "Une mise à jour du noyau installée sur la machine n'est pas signée par tes clés : reconstruis l'image, ou signe le nouveau noyau (sbsign) avant de redémarrer.",
            "A kernel update installed on the machine is not signed with your keys: rebuild the image, or sign the new kernel (sbsign) before rebooting.",
        );
    }
    if disk.encryption {
        // The boot initrd finds the encrypted root by its partition type
        // (systemd-gpt-auto-generator); GRUB entries name a partition instead.
        if disk.bootloader == Bootloader::Grub {
            r.error(
                "disk.encryption_grub",
                "disk.bootloader",
                "Le chiffrement LUKS passe par systemd-boot : choisis systemd-boot, ou désactive le chiffrement.",
                "LUKS encryption goes through systemd-boot: pick systemd-boot, or turn encryption off.",
            );
        }
        if crate::gen::live::has_installer(recipe) && disk.filesystem == Filesystem::Xfs {
            r.error(
                "disk.encryption_xfs",
                "disk.filesystem",
                "L'installeur chiffre le disque sur place, ce qui demande de réduire le système de fichiers : XFS ne se réduit pas. Choisis ext4 ou Btrfs.",
                "The installer encrypts the disk in place, which needs to shrink the file system: XFS cannot shrink. Pick ext4 or Btrfs.",
            );
        }
        if disk.swap == Swap::Partition {
            r.warn(
                "disk.encryption_swap",
                "disk.swap",
                "La partition d'échange n'est pas chiffrée : des données en mémoire peuvent s'y retrouver en clair. Préfère zram.",
                "The swap partition is not encrypted: data from memory can land there in clear. Prefer zram.",
            );
        }
        if crate::gen::live::encrypted_image(recipe) {
            r.info(
                "disk.encryption",
                "disk.encryption",
                "Disque chiffré (LUKS2) : la phrase de passe est demandée à la construction, puis à chaque démarrage. Elle n'est jamais enregistrée dans la recette.",
                "Encrypted disk (LUKS2): the passphrase is asked when building, then at every boot. It is never saved in the recipe.",
            );
        } else if crate::gen::live::has_installer(recipe) {
            r.info(
                "disk.encryption",
                "disk.encryption",
                "Le système live reste en clair ; l'installeur chiffre le disque (LUKS2) avec la phrase de passe choisie pendant l'installation.",
                "The live system stays in clear; the installer encrypts the disk (LUKS2) with the passphrase chosen during installation.",
            );
        } else {
            r.warn(
                "disk.encryption_live",
                "disk.encryption",
                "Sans installeur, un support live n'est jamais chiffré : le chiffrement ne s'applique qu'à une installation.",
                "Without the installer, live media are never encrypted: encryption only applies to an installation.",
            );
        }
    }
    if disk.snapshots && disk.filesystem != Filesystem::Btrfs {
        r.warn(
            "disk.snapshots",
            "disk.snapshots",
            "Les instantanés nécessitent Btrfs ; ils seront désactivés.",
            "Snapshots require Btrfs; they will be disabled.",
        );
    }

    // ── Security ──
    let s = &recipe.security;
    if s.firewall.backend == FirewallBackend::None {
        r.warn(
            "fw.none",
            "security.firewall",
            "Aucun pare-feu : toutes les connexions entrantes sont acceptées.",
            "No firewall: all incoming connections are accepted.",
        );
    }
    if s.apparmor && d == Distro::Fedora {
        r.info(
            "mac.selinux",
            "security.apparmor",
            "Fedora utilise SELinux (actif par défaut) à la place d'AppArmor.",
            "Fedora uses SELinux (enabled by default) instead of AppArmor.",
        );
    }
    if s.auto_updates && d == Distro::Arch {
        r.warn(
            "updates.arch",
            "security.auto_updates",
            "Les mises à jour automatiques sont déconseillées sur Arch ; ignoré.",
            "Automatic updates are not recommended on Arch; skipped.",
        );
    }
    if s.usbguard {
        r.warn(
            "usbguard",
            "security.usbguard",
            "USBGuard bloquera les périphériques USB branchés après le premier démarrage, sauf autorisation.",
            "USBGuard will block USB devices plugged after first boot unless allowed.",
        );
    }
    match s.dns.provider {
        DnsProvider::Custom if s.dns.servers.is_empty() => {
            r.error(
                "dns.custom",
                "security.dns.servers",
                "DNS personnalisé sans serveur.",
                "Custom DNS without servers.",
            );
        }
        DnsProvider::Nextdns if s.dns.nextdns_id.trim().is_empty() => {
            r.error("dns.nextdns", "security.dns.nextdns_id", "Identifiant NextDNS manquant.", "Missing NextDNS id.");
        }
        _ => {}
    }
    if s.dns.provider != DnsProvider::System && s.dns.protocol == DnsProtocol::Doh {
        r.info(
            "dns.doh",
            "security.dns.protocol",
            "DNS-over-HTTPS via dnscrypt-proxy.",
            "DNS-over-HTTPS through dnscrypt-proxy.",
        );
    }
    if s.ssh_server && s.firewall.backend != FirewallBackend::None && !s.firewall.allow_incoming.contains(&22) {
        r.info(
            "ssh.port",
            "security.ssh_server",
            "Le port 22 sera ouvert dans le pare-feu pour SSH.",
            "Port 22 will be opened in the firewall for SSH.",
        );
    }

    // ── Effects, animations and keybindings (Hyprland) ──
    if comps.hyprland {
        validate_hyprland(recipe, &comps, &release, &mut r);
    }

    // ── Imported dotfiles ──
    validate_dotfiles(recipe, &mut r);

    // ── System architecture ──
    validate_system(recipe, catalog, &release, &mut r);

    // ── Output ──
    validate_output(recipe, &res, &mut r);
    let mut out = r.0;
    out.sort_by_key(|i| i.level);
    out
}

/// Effects, animation curves and events, and custom keybindings, against the
/// Hyprland version the distribution installs.
/// Above this, a video wallpaper weighs on the image and its updates.
const VIDEO_WARN_BYTES: u64 = 200 * 1024 * 1024;

fn validate_background(recipe: &Recipe, catalog: &Catalog, comps: &Components, distro: &str, r: &mut Report) {
    let bg = &recipe.appearance.background;
    let missing = |src: &str| !src.starts_with("builtin:") && !std::path::Path::new(src).exists();
    match bg.mode {
        WallpaperMode::Image => return,
        WallpaperMode::Slideshow => {
            if bg.slides.is_empty() {
                r.warn(
                    "background.slides_empty",
                    "appearance.background.slides",
                    "Le diaporama n'a qu'une image : ajoute des images après le fond d'écran.",
                    "The slideshow has a single image: add images after the wallpaper.",
                );
            }
            for (i, src) in bg.slides.iter().enumerate() {
                let path = format!("appearance.background.slides[{i}]");
                if let Some(id) = src.strip_prefix("builtin:") {
                    if catalog.wallpaper_svg(id).is_none() {
                        r.error(
                            "background.slide_unknown",
                            &path,
                            format!("Fond d'écran intégré « {id} » inconnu."),
                            format!("Unknown builtin wallpaper “{id}”."),
                        );
                    }
                } else if missing(src) {
                    r.error(
                        "background.slide_missing",
                        &path,
                        format!("Image du diaporama introuvable : {src}"),
                        format!("Slideshow image not found: {src}"),
                    );
                }
            }
        }
        WallpaperMode::Animated => {
            let video = bg.video.trim();
            if !video.is_empty() {
                let gif = video.to_ascii_lowercase().ends_with(".gif");
                if !gif && !is_video(video) {
                    r.error(
                        "background.video_format",
                        "appearance.background.video",
                        "Format non pris en charge : choisis une vidéo MP4, WebM, MKV, MOV ou un GIF.",
                        "Unsupported format: pick an MP4, WebM, MKV or MOV video, or a GIF.",
                    );
                } else if let Ok(meta) = std::fs::metadata(video) {
                    if meta.len() > VIDEO_WARN_BYTES {
                        let mb = meta.len() / (1024 * 1024);
                        r.warn(
                            "background.video_large",
                            "appearance.background.video",
                            format!("La vidéo pèse {mb} Mo : elle est copiée dans l'image, qui grossit d'autant."),
                            format!("The video weighs {mb} MB: it is copied into the image, which grows by as much."),
                        );
                    }
                } else {
                    r.error(
                        "background.video_missing",
                        "appearance.background.video",
                        format!("Vidéo introuvable : {video}"),
                        format!("Video not found: {video}"),
                    );
                }
            }
        }
        WallpaperMode::Reactive => {}
    }
    let live = bg.mode != WallpaperMode::Slideshow;
    if !comps.hyprland {
        r.info(
            "background.hyprland_only",
            "appearance.background.mode",
            "Diaporama, fonds animés et réactifs s'appliquent à Hyprland uniquement : les autres bureaux gardent l'image fixe.",
            "Slideshows, animated and reactive wallpapers only apply to Hyprland: other desktops keep the still image.",
        );
    } else if live && !comps.live_wallpaper {
        r.warn(
            "background.live_unavailable",
            "appearance.background.mode",
            format!(
                "Les fonds animés et réactifs demandent Quickshell, absent de {distro} : l'image fixe sera utilisée."
            ),
            format!(
                "Animated and reactive wallpapers need Quickshell, which {distro} lacks: the still image will be used."
            ),
        );
    } else if !live && !comps.live_wallpaper && !bg.slides.is_empty() {
        r.info(
            "background.slideshow_basic",
            "appearance.background.transition",
            format!("Sans Quickshell sur {distro}, les images du diaporama changent sans transition."),
            format!("Without Quickshell on {distro}, the slideshow's images change without a transition."),
        );
    }
    if comps.live_wallpaper && bg.mode != WallpaperMode::Slideshow && bg.fps > 60 {
        r.info(
            "background.fps_high",
            "appearance.background.fps",
            "Plus de 60 images par seconde : animation plus fluide, mais plus de travail pour le processeur graphique et la batterie.",
            "Over 60 frames per second: smoother motion, but more work for the GPU and the battery.",
        );
    }
}

fn validate_hyprland(recipe: &Recipe, comps: &Components, release: &str, r: &mut Report) {
    use crate::gen::hyprland::{builtin_curve_names, keybind_notes, shipped_minor, style_choices, style_ok, KeyNote};
    let minor = shipped_minor(recipe.base.distro, release);
    let older = |v: u32| minor.is_some_and(|m| m < v);
    let an = &recipe.appearance.animations;
    let fx = &recipe.appearance.effects;

    // Curves.
    let builtin = builtin_curve_names();
    let mut names: Vec<&str> = vec![];
    for (i, c) in an.curves.iter().enumerate() {
        let path = format!("appearance.animations.curves[{i}].name");
        let n = c.name.as_str();
        if n.is_empty() || !n.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '_') {
            r.warn(
                "curve.name",
                &path,
                format!("Nom de courbe « {n} » invalide (lettres, chiffres et _) : courbe ignorée."),
                format!("Invalid curve name “{n}” (letters, digits and _): curve ignored."),
            );
        } else if builtin.iter().any(|b| b == n) || names.contains(&n) {
            r.warn(
                "curve.duplicate",
                &path,
                format!("La courbe « {n} » existe déjà : celle-ci est ignorée."),
                format!("Curve “{n}” already exists: this one is ignored."),
            );
        } else {
            names.push(n);
        }
        if c.kind == CurveKind::Spring && older(55) {
            r.info(
                "curve.spring_old",
                &path,
                format!("Hyprland 0.{} ne connaît pas les ressorts : la courbe de Bézier « points » de « {n} » est utilisée.", minor.unwrap_or(0)),
                format!("Hyprland 0.{} has no springs: the Bézier “points” of “{n}” are used instead.", minor.unwrap_or(0)),
            );
        }
    }

    // Animation events.
    if an.enabled && an.preset != AnimPreset::None {
        for (i, e) in an.events.iter().enumerate() {
            let leaf = e.leaf.as_str();
            if an.events[..i].iter().any(|o| o.leaf == e.leaf) {
                r.warn(
                    "anim.duplicate",
                    &format!("appearance.animations.events[{i}]"),
                    format!("« {leaf} » est réglé deux fois : le dernier réglage l'emporte."),
                    format!("“{leaf}” is set twice: the last setting wins."),
                );
            }
            if !style_ok(e.leaf, &e.style) {
                let choices = style_choices(e.leaf);
                r.warn(
                    "anim.style",
                    &format!("appearance.animations.events[{i}].style"),
                    format!(
                        "Style « {} » invalide pour « {leaf} » (choix : {choices}) : style du préréglage utilisé.",
                        e.style.trim()
                    ),
                    format!(
                        "Invalid style “{}” for “{leaf}” (choices: {choices}): the preset's style is used.",
                        e.style.trim()
                    ),
                );
            }
            let curve = e.curve.trim();
            if !curve.is_empty() && !builtin.iter().any(|b| b == curve) && !an.curves.iter().any(|c| c.name == curve) {
                r.warn(
                    "anim.curve",
                    &format!("appearance.animations.events[{i}].curve"),
                    format!("Courbe « {curve} » inconnue pour « {leaf} » : courbe du préréglage utilisée."),
                    format!("Unknown curve “{curve}” for “{leaf}”: the preset's curve is used."),
                );
            }
        }
    } else if !an.events.is_empty() || an.border_loop {
        r.info(
            "anim.off",
            "appearance.animations",
            "Animations désactivées : les réglages par animation et la bordure tournante sont ignorés.",
            "Animations are off: per-animation settings and the looping border are ignored.",
        );
    }
    let gradient = recipe.appearance.windows.border_active.len() > 1 || recipe.appearance.palette_from_wallpaper;
    if an.enabled && an.preset != AnimPreset::None && an.border_loop && !gradient {
        r.info(
            "anim.border_loop",
            "appearance.animations.border_loop",
            "La bordure tournante a besoin d'un dégradé : mets au moins deux couleurs de bordure active.",
            "The looping border needs a gradient: set at least two active border colors.",
        );
    }

    // Effects that need a recent Hyprland.
    if let Some(m) = minor {
        let mut fr = vec![];
        let mut en = vec![];
        if fx.blur_style != BlurStyle::Classic {
            fr.push(format!("flou « {} »", fx.blur_style.as_str()));
            en.push(format!("“{}” blur", fx.blur_style.as_str()));
        }
        if fx.wobble {
            fr.push("fenêtres élastiques".to_string());
            en.push("wobbly windows".to_string());
        }
        if fx.motion_blur {
            fr.push("flou de mouvement".to_string());
            en.push("motion blur".to_string());
        }
        if m < 57 && !fr.is_empty() {
            r.info(
                "fx.needs_057",
                "appearance.effects",
                format!(
                    "Hyprland 0.{m} (installé ici) ignore : {}. Ces effets demandent Hyprland 0.57 (Arch, Fedora, Debian sid).",
                    fr.join(", ")
                ),
                format!(
                    "Hyprland 0.{m} (installed here) ignores: {}. These effects need Hyprland 0.57 (Arch, Fedora, Debian sid).",
                    en.join(", ")
                ),
            );
        }
        if m < 55 && fx.glow {
            r.info(
                "fx.needs_055",
                "appearance.effects.glow",
                format!("Hyprland 0.{m} (installé ici) n'a pas la lueur des fenêtres (0.55 et plus)."),
                format!("Hyprland 0.{m} (installed here) has no window glow (0.55 and later)."),
            );
        }
    }

    // Custom keybindings.
    for (i, note) in keybind_notes(recipe, comps) {
        let k = &recipe.keybinds.custom[i];
        let path = format!("keybinds.custom[{i}]");
        let keys = k.keys.trim();
        match note {
            KeyNote::Empty => r.warn(
                "keybind.empty",
                &path,
                "Raccourci sans touche ou sans action : ignoré.",
                "Keybinding without a key or an action: ignored.",
            ),
            KeyNote::Replaces(default) => r.info(
                "keybind.replaces",
                &path,
                format!("« {keys} » remplace le raccourci par défaut ({default})."),
                format!("“{keys}” replaces the default keybinding ({default})."),
            ),
            KeyNote::SameKeys(j) => r.warn(
                "keybind.same_keys",
                &path,
                format!("« {keys} » est déjà utilisé par keybinds.custom[{j}] : les deux actions s'exécuteront."),
                format!("“{keys}” is already used by keybinds.custom[{j}]: both actions will run."),
            ),
            KeyNote::ClassicOnly if !older(55) => r.warn(
                "keybind.classic_only",
                &path,
                format!(
                    "L'action « {} » n'a pas d'équivalent connu en Lua : elle ne marche qu'avec Hyprland 0.53/0.54 (Ubuntu 26.04). Écris-la en Lua (hl.dsp.…) pour Hyprland 0.55 et plus.",
                    k.action.trim()
                ),
                format!(
                    "Action “{}” has no known Lua equivalent: it only works with Hyprland 0.53/0.54 (Ubuntu 26.04). Write it in Lua (hl.dsp.…) for Hyprland 0.55 and later.",
                    k.action.trim()
                ),
            ),
            KeyNote::LuaOnly if minor.is_none_or(|m| m < 55) => r.warn(
                "keybind.lua_only",
                &path,
                format!("L'action Lua « {} » ne marche qu'avec Hyprland 0.55 et plus.", k.action.trim()),
                format!("Lua action “{}” only works with Hyprland 0.55 and later.", k.action.trim()),
            ),
            _ => {}
        }
    }
}

fn validate_dotfiles(recipe: &Recipe, r: &mut Report) {
    use crate::dotfiles::{app_of, replaces_generated, valid_path, MAX_TOTAL};
    if recipe.dotfiles.is_empty() {
        return;
    }
    for d in &recipe.dotfiles {
        if !valid_path(&d.path) {
            r.error(
                "dotfiles.path",
                "dotfiles",
                format!("Chemin de dotfile refusé : « {} » (relatif au dossier personnel, sans ..)", d.path),
                format!("Dotfile path refused: “{}” (relative to the home folder, no ..)", d.path),
            );
        } else if d.bytes().is_none() {
            r.error(
                "dotfiles.base64",
                "dotfiles",
                format!("Contenu illisible : {}", d.path),
                format!("Unreadable content: {}", d.path),
            );
        }
    }
    let total: u64 = recipe.dotfiles.iter().map(|d| d.len() as u64).sum();
    if total > MAX_TOTAL {
        r.error(
            "dotfiles.size",
            "dotfiles",
            format!("Dotfiles trop volumineux : {} Mo (16 Mo max.).", total >> 20),
            format!("Dotfiles too large: {} MB (16 MB max).", total >> 20),
        );
    }
    let mut apps: Vec<&str> = recipe.dotfiles.iter().filter_map(|d| app_of(&d.path)).map(|a| a.name).collect();
    apps.dedup();
    r.info(
        "dotfiles.imported",
        "dotfiles",
        format!(
            "{} dotfile(s) importé(s) ({}) copiés dans le dossier personnel de chaque nouvel utilisateur.",
            recipe.dotfiles.len(),
            apps.join(", ")
        ),
        format!(
            "{} imported dotfile(s) ({}) copied into every new user's home.",
            recipe.dotfiles.len(),
            apps.join(", ")
        ),
    );
    let mut over: Vec<&str> = recipe
        .dotfiles
        .iter()
        .filter_map(|d| app_of(&d.path))
        .filter(|a| replaces_generated(a.id))
        .map(|a| a.name)
        .collect();
    over.dedup();
    if !over.is_empty() {
        r.warn(
            "dotfiles.override",
            "dotfiles",
            format!("Tes fichiers remplacent la configuration générée de : {}. Les réglages de l'éditeur pour ces applis (thème, barre, raccourcis…) ne s'y appliquent plus.", over.join(", ")),
            format!("Your files replace the generated configuration of: {}. The editor's settings for those apps (theme, bar, shortcuts…) no longer apply to them.", over.join(", ")),
        );
    }
}

fn validate_output(recipe: &Recipe, res: &Resolved, r: &mut Report) {
    let o = &recipe.output;
    let size = recipe.disk.size_gb;
    match o.target {
        OutputTarget::Install => {
            r.info(
                "output.install",
                "output.target",
                format!("Installation sur ce PC : le système ({size} Go) est écrit sur un autre disque de cet ordinateur, entièrement effacé après confirmation, puis s'agrandit à son premier démarrage. Le disque du système en cours et les disques montés sont toujours refusés : pour remplacer le système actuel, construis l'ISO et lance son installeur."),
                format!("Install on this PC: the system ({size} GB) is written to another disk of this computer, fully erased after confirmation, then grows at its first boot. The disk of the running system and mounted disks are always refused: to replace the current system, build the ISO and run its installer."),
            );
            match o.install.boot_entry {
                BootEntry::Next => r.info(
                    "install.boot_next",
                    "output.install.boot_entry",
                    "Entrée de démarrage UEFI ajoutée pour le prochain démarrage seulement : le système actuel reste celui par défaut (Linux, efibootmgr ; ailleurs, choisis le disque dans le menu de démarrage).",
                    "UEFI boot entry added for the next start only: the current system stays the default (Linux, efibootmgr; elsewhere, pick the disk from the boot menu).",
                ),
                BootEntry::First => r.warn(
                    "install.boot_first",
                    "output.install.boot_entry",
                    "Le nouveau système devient celui qui démarre par défaut. Le système actuel reste sur son disque : choisis-le dans le menu de démarrage du firmware (F12, F11, Échap ou F8).",
                    "The new system becomes the one that starts by default. The current system stays on its disk: pick it from the firmware boot menu (F12, F11, Esc or F8).",
                ),
                BootEntry::None => {}
            }
            if recipe.disk.secure_boot {
                r.info(
                    "install.secure_boot",
                    "disk.secure_boot",
                    "Avec Secure Boot actif sur ce PC, le nouveau système ne démarre qu'une fois tes clés enrôlées (firmware en mode Setup) ; sinon désactive Secure Boot.",
                    "With Secure Boot on in this PC, the new system only starts once your keys are enrolled (firmware in Setup Mode); otherwise turn Secure Boot off.",
                );
            }
        }
        OutputTarget::Usb if o.usb.mode == UsbMode::Persistent => {
            r.info(
                "usb.persistent",
                "output.usb.mode",
                format!("Clé persistante : le système complet est écrit sur la clé et garde tes modifications. Il faut une clé d'au moins {size} Go{}.", if o.usb.grow { " ; le système s'agrandit ensuite pour l'occuper entièrement" } else { "" }),
                format!("Persistent stick: the whole system is written to the stick and keeps your changes. The stick needs at least {size} GB{}.", if o.usb.grow { "; the system then grows to fill it" } else { "" }),
            );
            if size > 32 {
                r.warn(
                    "usb.size",
                    "disk.size_gb",
                    format!("Image de {size} Go : beaucoup de clés sont plus petites. 16 à 24 Go suffisent, le système s'agrandit au premier démarrage."),
                    format!("{size} GB image: many sticks are smaller. 16 to 24 GB is enough, the system grows on first boot."),
                );
            }
        }
        _ => {}
    }
    if o.is_live() {
        let a = recipe.base.arch.label();
        let x86 = recipe.base.arch == CpuArch::X86_64;
        let (tail_fr, tail_en) = match (recipe.disk.secure_boot, x86) {
            (true, true) => (
                "Les PC en BIOS ancien ne sont pas pris en charge ; avec Secure Boot actif, enrôle d'abord tes clés (mode Setup).",
                "Legacy BIOS PCs are not supported; with Secure Boot on, enroll your keys first (Setup Mode).",
            ),
            (true, false) => (
                "Avec Secure Boot actif, enrôle d'abord tes clés (mode Setup).",
                "With Secure Boot on, enroll your keys first (Setup Mode).",
            ),
            (false, true) => (
                "Les PC en BIOS ancien ne sont pas pris en charge ; désactive Secure Boot.",
                "Legacy BIOS PCs are not supported; disable Secure Boot.",
            ),
            (false, false) => ("Désactive Secure Boot.", "Disable Secure Boot."),
        };
        let signed =
            if recipe.disk.secure_boot { (", signée avec tes clés", ", signed with your keys") } else { ("", "") };
        let fr = format!("ISO hybride UEFI {a}{} : démarre depuis un DVD, une VM ou une clé USB. {tail_fr}", signed.0);
        let en = format!("Hybrid UEFI {a} ISO{}: boots from a DVD, a VM or a USB stick. {tail_en}", signed.1);
        r.info("iso.uefi", "output.target", fr, en);
        if res.needs_firstboot_network() {
            r.warn(
                "iso.firstboot",
                "output.target",
                "Les applications installées au premier démarrage (Flatpak, pipx, AUR, scripts) sont absentes de la session live ; elles s'installent après lf-install.",
                "Apps installed on first boot (Flatpak, pipx, AUR, scripts) are missing from the live session; they are installed after lf-install.",
            );
        }
        if recipe.installer.enabled {
            r.info(
                "iso.installer",
                "installer.enabled",
                "L'ISO contient l'installeur (sudo lf-install) et l'image du disque : elle est environ deux fois plus grosse.",
                "The ISO carries the installer (sudo lf-install) and the disk image: it is about twice as large.",
            );
        }
        let label = &o.iso.label;
        if !label.is_empty() && (label.len() > 32 || !label.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')) {
            r.info(
                "iso.label",
                "output.iso.label",
                format!(
                    "Étiquette ajustée : « {} » (A–Z, 0–9, _ ; 32 caractères au plus).",
                    crate::gen::live::iso_label(recipe)
                ),
                format!(
                    "Label adjusted to “{}” (A–Z, 0–9, _; at most 32 characters).",
                    crate::gen::live::iso_label(recipe)
                ),
            );
        }
    }
}

/// Characters allowed in values written to configuration files and scripts.
fn safe_token(s: &str, extra: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c) || extra.contains(c))
}

fn valid_unit(s: &str) -> bool {
    let kinds = [".service", ".timer", ".socket", ".mount", ".target", ".path", ".automount", ".swap"];
    safe_token(s, "@\\:") && kinds.iter().any(|k| s.ends_with(k) && s.len() > k.len())
}

fn validate_system(recipe: &Recipe, catalog: &Catalog, release: &str, r: &mut Report) {
    let d = recipe.base.distro;
    let sys = &recipe.system;
    let comps = components(recipe, catalog);
    let dname = &catalog.distro(d).name;
    let unavailable = |id: &str| catalog.app(id).is_none_or(|a| !a.source(d).is_available());

    // Kernel.
    if unavailable(comps.initramfs.as_str()) {
        r.error(
            "kernel.initramfs",
            "system.kernel.initramfs",
            format!("{} n’est pas disponible sur {dname}.", comps.initramfs),
            format!("{} is not available on {dname}.", comps.initramfs),
        );
    }
    for p in &sys.kernel.cmdline {
        if !safe_token(p, "=,:/+") || p.contains(char::is_whitespace) {
            r.error(
                "kernel.cmdline",
                "system.kernel.cmdline",
                format!("Paramètre noyau invalide : « {p} » (un paramètre par entrée, sans espace)."),
                format!("Invalid kernel parameter: “{p}” (one parameter per entry, no spaces)."),
            );
        }
    }
    // Parameters that can stop the image from booting, or open it up.
    let cl = &sys.kernel.cmdline;
    let param = |p: &str| crate::knobs::cmdline_value(cl, p);
    for p in ["root", "init", "rootflags", "rootfstype"] {
        if !param(p).is_empty() {
            r.warn(
                "kernel.cmdline_core",
                "system.kernel.cmdline",
                format!("« {p}= » remplace ce que Linux Factory règle lui-même : une valeur fausse empêche le système de démarrer."),
                format!("“{p}=” overrides what Linux Factory sets itself: a wrong value stops the system from booting."),
            );
        }
    }
    if param("mitigations") == "off" {
        r.warn(
            "kernel.mitigations_off",
            "system.kernel.cmdline",
            "mitigations=off retire les protections contre Spectre, Meltdown et les autres failles du processeur.",
            "mitigations=off removes the protections against Spectre, Meltdown and other processor flaws.",
        );
    }
    if !param("nomodeset").is_empty() && recipe.desktop.environment != Environment::None {
        r.warn(
            "kernel.nomodeset",
            "system.kernel.cmdline",
            "nomodeset désactive les pilotes graphiques : la session graphique ne démarrera pas. À réserver au dépannage, depuis le menu de démarrage.",
            "nomodeset turns graphics drivers off: the graphical session will not start. Keep it for troubleshooting, from the boot menu.",
        );
    }
    if !param("lockdown").is_empty() && sys.graphics.drivers.contains(&GpuDriver::Nvidia) {
        r.warn(
            "kernel.lockdown_nvidia",
            "system.kernel.cmdline",
            "Le verrouillage du noyau refuse les modules non signés : le pilote NVIDIA ne se chargera pas.",
            "Kernel lockdown refuses unsigned modules: the NVIDIA driver will not load.",
        );
    }
    // Drivers needed to find and mount the system disk.
    let root_fs = recipe.disk.filesystem.as_str();
    for m in &sys.kernel.blacklist {
        let m = m.replace('-', "_");
        if m == root_fs {
            r.error(
                "kernel.blacklist_rootfs",
                "system.kernel.blacklist",
                format!(
                    "Bloquer « {m} » empêche de monter le système de fichiers racine : le système ne démarrera pas."
                ),
                format!("Blocking “{m}” stops the root file system from mounting: the system will not boot."),
            );
        } else if [
            "nvme",
            "nvme_core",
            "ahci",
            "libahci",
            "sd_mod",
            "xhci_hcd",
            "xhci_pci",
            "usb_storage",
            "uas",
            "virtio_blk",
            "virtio_scsi",
            "dm_mod",
            "vfat",
            "fat",
        ]
        .contains(&m.as_str())
        {
            r.warn(
                "kernel.blacklist_storage",
                "system.kernel.blacklist",
                format!("Bloquer « {m} » peut empêcher de trouver le disque ou la clé USB au démarrage."),
                format!("Blocking “{m}” can stop the disk or the USB stick from being found at boot."),
            );
        }
    }
    for m in sys.kernel.modules.iter().chain(&sys.kernel.blacklist) {
        if !safe_token(m, "") {
            r.error(
                "kernel.module",
                "system.kernel.modules",
                format!("Nom de module invalide : « {m} »."),
                format!("Invalid module name: “{m}”."),
            );
        }
    }
    if let Some(m) = sys.kernel.modules.iter().find(|m| sys.kernel.blacklist.contains(m)) {
        r.warn(
            "kernel.module_conflict",
            "system.kernel.blacklist",
            format!("Le module « {m} » est à la fois chargé et bloqué : il sera bloqué."),
            format!("Module “{m}” is both loaded and blocked: it will be blocked."),
        );
    }
    for (k, v) in &sys.kernel.sysctl {
        if !safe_token(k, "/") || v.contains(['\n', '\r']) || v.trim().is_empty() {
            r.error(
                "kernel.sysctl",
                "system.kernel.sysctl",
                format!("Réglage sysctl invalide : « {k} = {v} »."),
                format!("Invalid sysctl setting: “{k} = {v}”."),
            );
        }
    }

    // Boot.
    if sys.boot.timeout > 60 {
        r.warn(
            "boot.timeout",
            "system.boot.timeout",
            "Délai du menu de démarrage très long (plus de 60 s).",
            "Very long boot menu timeout (over 60 s).",
        );
    }

    // Network.
    let net = &sys.network;
    if net.manager == NetManager::Networkd && net.wifi == WifiBackend::WpaSupplicant {
        r.warn(
            "net.networkd_wpa",
            "system.network.wifi",
            "Avec systemd-networkd, iwd est recommandé pour le Wi-Fi (wpa_supplicant demande une configuration manuelle).",
            "With systemd-networkd, iwd is recommended for Wi-Fi (wpa_supplicant needs manual setup).",
        );
    }
    if net.manager != NetManager::NetworkManager
        && matches!(recipe.desktop.environment, Environment::Plasma | Environment::Gnome)
    {
        r.warn(
            "net.de_needs_nm",
            "system.network.manager",
            "Plasma et GNOME gèrent le réseau avec NetworkManager : leurs réglages réseau ne fonctionneront pas sans lui.",
            "Plasma and GNOME manage the network with NetworkManager: their network settings will not work without it.",
        );
    }
    if net.manager == NetManager::None && net.wifi != WifiBackend::Iwd {
        r.warn(
            "net.none",
            "system.network.manager",
            "Aucun gestionnaire réseau : pas de connexion automatique (les installations du premier démarrage échoueront).",
            "No network manager: no automatic connection (first-boot installs will fail).",
        );
    }
    for h in &net.hosts {
        let mut parts = h.split_whitespace();
        let ip_ok = parts.next().is_some_and(|ip| ip.parse::<std::net::IpAddr>().is_ok());
        let names_ok = parts.clone().count() > 0 && parts.all(valid_hostname_or_fqdn);
        if !ip_ok || !names_ok || h.contains(['\n', '\r']) {
            r.error(
                "net.hosts",
                "system.network.hosts",
                format!("Ligne /etc/hosts invalide : « {h} » (attendu : « 192.168.1.10 nas »)."),
                format!("Invalid /etc/hosts line: “{h}” (expected “192.168.1.10 nas”)."),
            );
        }
    }

    // Audio.
    let audio = &sys.audio;
    let bar_modules = || recipe.bar.left.iter().chain(&recipe.bar.center).chain(&recipe.bar.right);
    if audio.server == AudioServer::None && recipe.desktop.environment != Environment::None {
        r.warn(
            "audio.none",
            "system.audio.server",
            "Pas de serveur audio : aucun son sur le bureau.",
            "No sound server: no sound on the desktop.",
        );
    }
    if audio.low_latency && audio.server != AudioServer::Pipewire {
        r.warn(
            "audio.lowlat",
            "system.audio.low_latency",
            "La faible latence est réglée pour PipeWire uniquement.",
            "Low latency is configured for PipeWire only.",
        );
    }
    if !audio.bluetooth && bar_modules().any(|m| *m == BarModule::Bluetooth) {
        r.warn(
            "audio.bt_module",
            "system.audio.bluetooth",
            "Le module Bluetooth de la barre restera vide : Bluetooth est désactivé.",
            "The bar Bluetooth module will stay empty: Bluetooth is disabled.",
        );
    }
    if net.manager == NetManager::None && bar_modules().any(|m| *m == BarModule::Network) {
        r.info(
            "net.bar_module",
            "system.network.manager",
            "Le module réseau de la barre n’affichera que l’état des interfaces.",
            "The bar network module will only show interface state.",
        );
    }

    // Graphics.
    let gpu = &sys.graphics.drivers;
    if gpu.is_empty() {
        r.warn(
            "gpu.none",
            "system.graphics.drivers",
            "Aucun pilote graphique : seul l’affichage de base (sans accélération) fonctionnera.",
            "No graphics driver: only basic, unaccelerated display will work.",
        );
    }
    if gpu.contains(&GpuDriver::Nvidia) {
        match d {
            Distro::Debian if !sys.package_manager.nonfree => r.error(
                "gpu.nvidia_nonfree",
                "system.package_manager.nonfree",
                "Le pilote NVIDIA de Debian est dans « non-free » : active les composants non libres.",
                "Debian's NVIDIA driver lives in “non-free”: enable non-free components.",
            ),
            Distro::Fedora if !sys.package_manager.nonfree => r.error(
                "gpu.nvidia_nonfree",
                "system.package_manager.nonfree",
                "Sur Fedora, le pilote NVIDIA vient de RPM Fusion : active les composants non libres.",
                "On Fedora the NVIDIA driver comes from RPM Fusion: enable non-free components.",
            ),
            Distro::Fedora | Distro::Ubuntu => r.info(
                "gpu.nvidia_firstboot",
                "system.graphics.drivers",
                "Le pilote NVIDIA sera installé au premier démarrage (Internet requis).",
                "The NVIDIA driver will be installed at first boot (Internet required).",
            ),
            _ => {}
        }
        if recipe.base.kernel != Kernel::Default && d == Distro::Arch {
            r.info(
                "gpu.nvidia_dkms",
                "system.graphics.drivers",
                "Noyau non standard : le pilote NVIDIA sera compilé avec DKMS.",
                "Non-default kernel: the NVIDIA driver will be built with DKMS.",
            );
        }
    }

    // Services.
    for u in sys.services.enable.iter().chain(&sys.services.disable).chain(&sys.services.mask) {
        if !valid_unit(u) {
            r.error(
                "services.name",
                "system.services",
                format!("Nom d’unité systemd invalide : « {u} » (ex. : sshd.service, fstrim.timer)."),
                format!("Invalid systemd unit name: “{u}” (e.g. sshd.service, fstrim.timer)."),
            );
        }
    }
    let critical = ["systemd-journald.service", "dbus.service", "systemd-logind.service", "systemd-udevd.service"];
    if let Some(u) = sys.services.mask.iter().find(|u| critical.contains(&u.as_str())) {
        r.error(
            "services.critical",
            "system.services.mask",
            format!("Masquer « {u} » empêcherait le système de démarrer."),
            format!("Masking “{u}” would stop the system from booting."),
        );
    }
    if sys.journal.max_use_mb < 16 {
        r.warn(
            "journal.size",
            "system.journal.max_use_mb",
            "Journal limité à moins de 16 Mo : les journaux seront vite effacés.",
            "Journal limited below 16 MB: logs will be rotated away quickly.",
        );
    }

    // Privilege.
    match sys.privilege {
        Privilege::Doas if unavailable("doas") => r.error(
            "privilege.doas",
            "system.privilege",
            format!("doas n’est pas disponible sur {dname} : utilise sudo ou run0."),
            format!("doas is not available on {dname}: use sudo or run0."),
        ),
        Privilege::Run0 if matches!((d, release), (Distro::Debian, "bookworm") | (Distro::Ubuntu, "noble")) => r.error(
            "privilege.run0",
            "system.privilege",
            "run0 demande systemd 256 ou plus récent (absent de Debian 12 et Ubuntu 24.04).",
            "run0 needs systemd 256 or newer (missing from Debian 12 and Ubuntu 24.04).",
        ),
        _ => {}
    }

    // Environment.
    for (k, v) in &sys.environment {
        let key_ok = k.chars().next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
            && k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
        if !key_ok || v.contains(['\n', '\r']) {
            r.error(
                "env.var",
                "system.environment",
                format!("Variable d’environnement invalide : « {k} »."),
                format!("Invalid environment variable: “{k}”."),
            );
        }
    }

    // Package manager.
    let pm = &sys.package_manager;
    if !(1..=20).contains(&pm.parallel_downloads) {
        r.error(
            "pm.parallel",
            "system.package_manager.parallel_downloads",
            "Téléchargements parallèles : entre 1 et 20.",
            "Parallel downloads: between 1 and 20.",
        );
    }
    if pm.aur_helper != AurHelper::None && d != Distro::Arch {
        r.info(
            "pm.aur_helper",
            "system.package_manager.aur_helper",
            "L’assistant AUR ne concerne qu’Arch Linux ; ignoré.",
            "The AUR helper only applies to Arch Linux; ignored.",
        );
    }
    if pm.multilib && d != Distro::Arch {
        r.info(
            "pm.multilib",
            "system.package_manager.multilib",
            "Le dépôt multilib ne concerne qu’Arch Linux ; ignoré.",
            "The multilib repository only applies to Arch Linux; ignored.",
        );
    }

    // Storage.
    let disk = &recipe.disk;
    if !(256..=4096).contains(&disk.esp_size_mb) {
        r.error(
            "disk.esp",
            "disk.esp_size_mb",
            "Partition EFI : entre 256 et 4096 Mo.",
            "EFI partition: between 256 and 4096 MB.",
        );
    }
    let swap = if disk.swap == Swap::Partition { disk.swap_size_gb } else { 0 };
    let home = if disk.home_partition { disk.home_size_gb } else { 0 };
    if disk.size_gb < disk.esp_size_mb.div_ceil(1024) + swap + home + 8 {
        r.error(
            "disk.layout",
            "disk.size_gb",
            "Partitions trop grandes pour le disque : il faut au moins 8 Go pour la racine.",
            "Partitions too large for the disk: the root needs at least 8 GB.",
        );
    }
    for v in &disk.subvolumes {
        if !v.starts_with('/') || v == "/" || !safe_token(v.trim_start_matches('/'), "/") {
            r.error(
                "disk.subvolume",
                "disk.subvolumes",
                format!("Sous-volume invalide : « {v} » (chemin absolu, ex. /var/log)."),
                format!("Invalid subvolume: “{v}” (absolute path, e.g. /var/log)."),
            );
        }
    }
    if !disk.subvolumes.is_empty() && disk.filesystem != Filesystem::Btrfs {
        r.info(
            "disk.subvolumes_fs",
            "disk.subvolumes",
            "Les sous-volumes ne concernent que Btrfs ; ignorés.",
            "Subvolumes only apply to Btrfs; ignored.",
        );
    }
    if !disk.mount_options.is_empty() && !safe_token(disk.mount_options.trim(), "=,:") {
        r.error(
            "disk.mount_options",
            "disk.mount_options",
            "Options de montage invalides (ex. : noatime,compress=zstd:3).",
            "Invalid mount options (e.g. noatime,compress=zstd:3).",
        );
    }
}

fn valid_hostname_or_fqdn(s: &str) -> bool {
    !s.is_empty() && s.len() <= 253 && s.split('.').all(valid_hostname)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_recipe_is_valid() {
        let c = Catalog::get();
        let mut rec = Recipe::from_theme("catppuccin");
        rec.users[0].password = Some("secret".into());
        let issues = validate(&rec, c);
        assert!(!has_errors(&issues), "{issues:#?}");
    }

    #[test]
    fn every_theme_is_valid_on_arch() {
        let c = Catalog::get();
        for t in &c.themes {
            let rec = Recipe::from_theme(&t.theme.id);
            let issues = validate(&rec, c);
            assert!(!has_errors(&issues), "theme {}: {issues:#?}", t.theme.id);
        }
    }

    #[test]
    fn catches_errors() {
        let c = Catalog::get();
        let mut rec = Recipe::from_theme("catppuccin");
        rec.base.distro = Distro::Ubuntu;
        rec.base.release = "noble".into();
        rec.users[0].name = "Bad Name".into();
        rec.appearance.colors.accent = "nope".into();
        let issues = validate(&rec, c);
        let codes: Vec<_> = issues.iter().filter(|i| i.level == Level::Error).map(|i| i.code.as_str()).collect();
        assert!(codes.contains(&"hyprland.unavailable"));
        assert!(codes.contains(&"user.name"));
        assert!(codes.contains(&"color.invalid"));
    }

    #[test]
    fn widget_settings() {
        let c = Catalog::get();
        let mut rec = Recipe::from_theme("nord");
        rec.users[0].password = Some("x".into());
        let opts = |pairs: &[(&str, &str)]| pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
        rec.widgets = vec![
            Widget {
                id: "a".into(),
                kind: WidgetKind::Sysmon,
                x: 0.1,
                y: 0.1,
                w: 0.2,
                h: 0.2,
                style: WidgetStyle::Glass,
                options: opts(&[("interval", "0"), ("colour", "red"), ("metrics", "cpu,gpu"), ("radius", "")]),
            },
            Widget {
                id: "b".into(),
                kind: WidgetKind::Launcher,
                x: 0.5,
                y: 0.1,
                w: 0.2,
                h: 0.2,
                style: WidgetStyle::Glass,
                options: opts(&[("apps", "terminal,nope-app"), ("accent", "#123456")]),
            },
            Widget {
                id: "c".into(),
                kind: WidgetKind::Profile,
                x: 0.1,
                y: 0.5,
                w: 0.2,
                h: 0.2,
                style: WidgetStyle::Glass,
                options: opts(&[("avatar", "/nowhere/me.png")]),
            },
            Widget {
                id: "d".into(),
                kind: WidgetKind::Image,
                x: 0.5,
                y: 0.5,
                w: 0.2,
                h: 0.2,
                style: WidgetStyle::Glass,
                options: opts(&[("path", "builtin:nope")]),
            },
            Widget {
                id: "e".into(),
                kind: WidgetKind::Activity,
                x: 0.7,
                y: 0.7,
                w: 0.2,
                h: 0.2,
                style: WidgetStyle::Glass,
                options: opts(&[("source", "github"), ("weeks", "60"), ("texture", "felt")]),
            },
        ];
        let issues = validate(&rec, c);
        let got: Vec<(Level, &str, &str)> = issues
            .iter()
            .filter(|i| i.code.starts_with("widget."))
            .map(|i| (i.level, i.code.as_str(), i.path.as_str()))
            .collect();
        let want = [
            (Level::Error, "widget.option_invalid", "widgets[0].options.interval"),
            (Level::Warning, "widget.option_unknown", "widgets[0].options.colour"),
            (Level::Error, "widget.option_invalid", "widgets[0].options.metrics"),
            (Level::Warning, "widget.app_unknown", "widgets[1].options.apps"),
            (Level::Error, "widget.image_missing", "widgets[2].options.avatar"),
            (Level::Error, "widget.image_unknown", "widgets[3].options.path"),
            (Level::Warning, "widget.activity_user", "widgets[4].options.user"),
            (Level::Error, "widget.option_invalid", "widgets[4].options.weeks"),
            (Level::Error, "widget.option_invalid", "widgets[4].options.texture"),
        ];
        for w in want {
            assert!(got.contains(&w), "{w:?} missing in {got:?}");
        }
        assert_eq!(got.len(), want.len(), "{got:?}");
    }

    #[test]
    fn warns_about_low_layer_risks() {
        let c = Catalog::get();
        let mut rec = Recipe::from_theme("catppuccin");
        rec.system.kernel.cmdline = ["mitigations=off", "nomodeset", "init=/bin/sh"].map(String::from).to_vec();
        rec.system.kernel.blacklist = vec!["btrfs".into(), "nvme".into()];
        let issues = validate(&rec, c);
        let code = |c: &str, l: Level| issues.iter().any(|i| i.code == c && i.level == l);
        assert!(code("kernel.mitigations_off", Level::Warning));
        assert!(code("kernel.nomodeset", Level::Warning));
        assert!(code("kernel.cmdline_core", Level::Warning));
        assert!(code("kernel.blacklist_rootfs", Level::Error), "btrfs is the root file system");
        assert!(code("kernel.blacklist_storage", Level::Warning));
    }

    #[test]
    fn effects_animations_and_keybindings() {
        let c = Catalog::get();
        let mut rec = Recipe::from_theme("catppuccin");
        rec.users[0].password = Some("secret".into());
        rec.base.distro = Distro::Ubuntu;
        rec.base.release = "resolute".into();
        rec.appearance.windows.border_active = vec!["#ffffff".into()];
        let an = &mut rec.appearance.animations;
        an.enabled = true;
        an.border_loop = true;
        an.curves = vec![Curve { name: "jelly".into(), kind: CurveKind::Spring, ..Default::default() }];
        an.events = vec![
            AnimEvent { leaf: AnimLeaf::WindowsIn, style: "fade".into(), curve: "nope".into(), ..Default::default() },
            AnimEvent { leaf: AnimLeaf::WindowsIn, curve: "jelly".into(), ..Default::default() },
        ];
        rec.appearance.effects.blur_style = BlurStyle::Aurora;
        rec.appearance.effects.glow = true;
        rec.keybinds.custom = vec![Keybind { keys: "$mod, Q".into(), action: "hl.dsp.window.pin()".into() }];
        let issues = validate(&rec, c);
        let codes: Vec<&str> = issues.iter().map(|i| i.code.as_str()).collect();
        for code in [
            "curve.spring_old",
            "anim.style",
            "anim.curve",
            "anim.duplicate",
            "anim.border_loop",
            "fx.needs_057",
            "fx.needs_055",
            "keybind.replaces",
            "keybind.lua_only",
        ] {
            assert!(codes.contains(&code), "{code} missing: {codes:?}");
        }
        assert!(!has_errors(&issues), "{issues:#?}");

        // On Arch (Hyprland 0.57), the same recipe needs none of the version notes.
        rec.base.distro = Distro::Arch;
        rec.base.release = String::new();
        let codes: Vec<String> = validate(&rec, c).into_iter().map(|i| i.code).collect();
        for code in ["curve.spring_old", "fx.needs_057", "fx.needs_055", "keybind.lua_only"] {
            assert!(!codes.iter().any(|c| c == code), "{code} on Arch: {codes:?}");
        }
    }

    #[test]
    fn wallpaper_modes() {
        let c = Catalog::get();
        let codes = |rec: &Recipe| -> Vec<String> { validate(rec, c).into_iter().map(|i| i.code).collect() };
        let mut rec = Recipe::from_theme("catppuccin");
        rec.users[0].password = Some("secret".into());
        let bg = &mut rec.appearance.background;
        bg.mode = WallpaperMode::Slideshow;
        let got = codes(&rec);
        assert!(got.contains(&"background.slides_empty".to_string()), "{got:?}");

        let bg = &mut rec.appearance.background;
        bg.slides = vec!["builtin:nope".into(), "/nowhere/slide.png".into(), "builtin:nord".into()];
        let issues = validate(&rec, c);
        let errors: Vec<_> =
            issues.iter().filter(|i| i.level == Level::Error).map(|i| (i.code.as_str(), i.path.as_str())).collect();
        assert!(errors.contains(&("background.slide_unknown", "appearance.background.slides[0]")), "{errors:?}");
        assert!(errors.contains(&("background.slide_missing", "appearance.background.slides[1]")), "{errors:?}");
        assert_eq!(errors.len(), 2, "{errors:?}");

        let bg = &mut rec.appearance.background;
        bg.mode = WallpaperMode::Animated;
        bg.video = "/nowhere/loop.mp4".into();
        assert!(codes(&rec).contains(&"background.video_missing".to_string()));
        rec.appearance.background.video = "/nowhere/loop.txt".into();
        assert!(codes(&rec).contains(&"background.video_format".to_string()));
        rec.appearance.background.video.clear();
        rec.appearance.background.fps = 120;
        let got = codes(&rec);
        assert!(got.contains(&"background.fps_high".to_string()), "{got:?}");
        assert!(!got.iter().any(|c| c == "background.live_unavailable"));

        // Debian has no Quickshell; Plasma has its own wallpapers.
        rec.base.distro = Distro::Debian;
        let got = codes(&rec);
        assert!(got.contains(&"background.live_unavailable".to_string()), "{got:?}");
        rec.appearance.background.mode = WallpaperMode::Slideshow;
        rec.appearance.background.slides = vec!["builtin:nord".into()];
        assert!(codes(&rec).contains(&"background.slideshow_basic".to_string()));
        rec.desktop.environment = Environment::Plasma;
        assert!(codes(&rec).contains(&"background.hyprland_only".to_string()));
    }
}
