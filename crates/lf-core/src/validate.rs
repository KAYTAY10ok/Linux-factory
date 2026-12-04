//! Recipe validation: errors block the build, warnings explain adjustments,
//! infos describe what will happen. Messages are bilingual.

use crate::catalog::{Catalog, Lang};
use crate::color::Rgba;
use crate::recipe::*;
use crate::resolve::{components, resolve, startup_app_id};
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
    if recipe.base.arch == CpuArch::Aarch64 {
        r.error(
            "arch.aarch64",
            "base.arch",
            "ARM (aarch64) arrivera quand la version x86_64 sera stable.",
            "ARM (aarch64) will come once the x86_64 version is stable.",
        );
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
            for m in all.iter().filter(|m| {
                matches!(
                    m,
                    Temperature
                        | Disk
                        | Backlight
                        | KeyboardLayout
                        | IdleInhibitor
                        | Bluetooth
                        | Notifications
                        | Weather
                )
            }) {
                r.info(
                    "bar.qs_module",
                    "bar",
                    format!("Le module « {m} » n'existe pas encore dans la barre Quickshell ; il sera ignoré."),
                    format!("Module “{m}” is not yet available in the Quickshell bar; it will be skipped."),
                );
            }
        }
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
        if w.kind == WidgetKind::Image && w.options.get("path").is_none_or(|p| p.is_empty()) {
            r.warn(
                "widget.image",
                &format!("widgets[{i}]"),
                "Widget image sans fichier.",
                "Image widget without a file.",
            );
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
        let name = catalog.app(id).map(|a| a.name.as_str()).unwrap_or(id);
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
    let target = recipe.output.target;
    if disk.size_gb < 8 {
        r.error("disk.size", "disk.size_gb", "Image trop petite (8 Go minimum).", "Image too small (8 GB minimum).");
    }
    if disk.bootloader == Bootloader::Limine && target == OutputTarget::Vm {
        r.warn(
            "boot.limine",
            "disk.bootloader",
            "Limine n'est pas encore géré pour les images VM : systemd-boot utilisé.",
            "Limine is not yet supported for VM images: using systemd-boot.",
        );
    }
    if disk.secure_boot {
        r.warn(
            "boot.secureboot",
            "disk.secure_boot",
            "Secure Boot n'est pas encore géré dans la v0.1 (désactive-le dans le firmware).",
            "Secure Boot is not supported yet in v0.1 (disable it in firmware).",
        );
    }
    if disk.encryption && target == OutputTarget::Vm {
        r.warn(
            "disk.encryption_vm",
            "disk.encryption",
            "Le chiffrement LUKS sera appliqué par l'installeur ; l'image VM de test n'est pas chiffrée.",
            "LUKS encryption is applied by the installer; the test VM image is not encrypted.",
        );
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

    // ── Output ──
    if target != OutputTarget::Vm {
        r.error(
            "output.planned",
            "output.target",
            format!("La sortie « {target} » arrive dans une prochaine version ; la v0.1 produit des images VM."),
            format!("Output “{target}” is coming in a later version; v0.1 produces VM images."),
        );
    }
    let mut out = r.0;
    out.sort_by_key(|i| i.level);
    out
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
}
