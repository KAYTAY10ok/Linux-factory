//! Embedded catalog: distributions, applications, packs, themes and wallpapers.

use crate::recipe::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::OnceLock;

/// Bilingual text.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct I18n {
    pub fr: String,
    pub en: String,
}
impl I18n {
    pub fn new(fr: &str, en: &str) -> I18n {
        I18n { fr: fr.into(), en: en.into() }
    }
    pub fn get(&self, lang: Lang) -> &str {
        match lang {
            Lang::Fr if !self.fr.is_empty() => &self.fr,
            _ if !self.en.is_empty() => &self.en,
            _ => &self.fr,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    #[default]
    Fr,
    En,
}
impl Lang {
    /// Detect from `LANG`/`LC_ALL`-like strings.
    pub fn detect(env: Option<&str>) -> Lang {
        match env {
            Some(v) if v.to_ascii_lowercase().starts_with("en") => Lang::En,
            Some(v) if v.to_ascii_lowercase().starts_with("fr") => Lang::Fr,
            Some(v) if !v.is_empty() && v != "C" && v != "POSIX" && !v.starts_with("C.") => Lang::En,
            _ => Lang::Fr,
        }
    }
}
impl std::str::FromStr for Lang {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, String> {
        match s {
            "fr" => Ok(Lang::Fr),
            "en" => Ok(Lang::En),
            _ => Err(format!("unknown language {s} (fr|en)")),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Release {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DistroInfo {
    pub name: String,
    pub logo: String,
    pub mkosi: String,
    pub package_manager: String,
    pub admin_group: String,
    pub default_release: String,
    pub releases: Vec<Release>,
    #[serde(default)]
    pub repositories: Vec<String>,
    #[serde(default)]
    pub multilib_repository: Option<String>,
    pub base: Vec<String>,
    #[serde(default)]
    pub microcode: Vec<String>,
    #[serde(default)]
    pub locale_packages: Vec<String>,
    pub kernels: BTreeMap<String, Vec<String>>,
    pub bootloaders: BTreeMap<String, Vec<String>>,
    /// Extra packages for live media (ISO, live USB).
    #[serde(default)]
    pub live: LiveInfo,
    /// Encrypted disk (LUKS2).
    #[serde(default)]
    pub luks: LuksInfo,
    /// ARM (aarch64) builds; `None` when the distribution has none.
    #[serde(default)]
    pub aarch64: Option<ArchVariant>,
    #[serde(default)]
    pub desc: I18n,
}

/// What changes in the package list on another processor architecture.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ArchVariant {
    /// x86_64 package name → its name on this architecture.
    #[serde(default)]
    pub rename: BTreeMap<String, String>,
    /// Packages that do not exist on this architecture.
    #[serde(default)]
    pub drop: Vec<String>,
}

impl DistroInfo {
    /// Whether images of this distribution can be built for `arch`.
    pub fn supports(&self, arch: CpuArch) -> bool {
        arch == CpuArch::X86_64 || self.aarch64.is_some()
    }

    /// The name of an (x86_64) package on `arch`, `None` when it does not exist there.
    pub fn package_for(&self, arch: CpuArch, name: &str) -> Option<String> {
        match (arch, &self.aarch64) {
            (CpuArch::Aarch64, Some(v)) => {
                if v.drop.iter().any(|d| d == name) {
                    None
                } else {
                    Some(v.rename.get(name).cloned().unwrap_or_else(|| name.to_string()))
                }
            }
            _ => Some(name.to_string()),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LuksInfo {
    /// Packages the boot initrd needs to unlock the disk (systemd-cryptsetup).
    #[serde(default)]
    pub initrd: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LiveInfo {
    #[serde(default)]
    pub packages: Vec<String>,
}

/// How an app is provided on a distro, as written in the catalog.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum SourceSpec {
    List(Vec<String>),
    Word(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct AppInfo {
    pub name: String,
    pub category: String,
    pub hidden: bool,
    pub desc: I18n,
    pub all: Option<SourceSpec>,
    pub arch: Option<SourceSpec>,
    pub debian: Option<SourceSpec>,
    pub ubuntu: Option<SourceSpec>,
    pub fedora: Option<SourceSpec>,
    pub flatpak: Option<String>,
    pub pipx: Option<String>,
    pub script: Option<String>,
    pub command: Option<String>,
    pub icon: Option<String>,
    pub terminal: bool,
    pub multilib: bool,
    /// No ARM (aarch64) build exists.
    pub x86_only: bool,
}

/// Concrete provisioning method for an app on a given distro.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Source {
    Native { packages: Vec<String> },
    Backports { packages: Vec<String> },
    Flatpak { id: String },
    Pipx { name: String },
    Script { id: String },
    Aur { packages: Vec<String> },
    Copr { repo: String, packages: Vec<String> },
    Unavailable,
}
impl Source {
    pub fn is_available(&self) -> bool {
        !matches!(self, Source::Unavailable)
    }
    /// Installed during the image build (vs. at first boot).
    pub fn is_build_time(&self) -> bool {
        matches!(self, Source::Native { .. } | Source::Backports { .. })
    }
    pub fn label(&self) -> &'static str {
        match self {
            Source::Native { .. } => "native",
            Source::Backports { .. } => "backports",
            Source::Flatpak { .. } => "flatpak",
            Source::Pipx { .. } => "pipx",
            Source::Script { .. } => "script",
            Source::Aur { .. } => "aur",
            Source::Copr { .. } => "copr",
            Source::Unavailable => "unavailable",
        }
    }
}

impl AppInfo {
    fn spec_for(&self, distro: Distro) -> Option<&SourceSpec> {
        let specific = match distro {
            Distro::Arch => self.arch.as_ref(),
            Distro::Debian => self.debian.as_ref(),
            Distro::Ubuntu => self.ubuntu.as_ref(),
            Distro::Fedora => self.fedora.as_ref(),
        };
        specific.or(self.all.as_ref())
    }

    pub fn source(&self, distro: Distro) -> Source {
        let words = |s: &str| s.split_whitespace().map(str::to_string).collect::<Vec<_>>();
        match self.spec_for(distro) {
            Some(SourceSpec::List(v)) => Source::Native { packages: v.clone() },
            Some(SourceSpec::Word(w)) => {
                let w = w.trim();
                if w == "flatpak" {
                    self.flatpak.clone().map(|id| Source::Flatpak { id }).unwrap_or(Source::Unavailable)
                } else if w == "pipx" {
                    self.pipx.clone().map(|name| Source::Pipx { name }).unwrap_or(Source::Unavailable)
                } else if w == "script" {
                    self.script.clone().map(|id| Source::Script { id }).unwrap_or(Source::Unavailable)
                } else if let Some(rest) = w.strip_prefix("aur:") {
                    Source::Aur { packages: words(rest) }
                } else if let Some(rest) = w.strip_prefix("backports:") {
                    Source::Backports { packages: words(rest) }
                } else if let Some(rest) = w.strip_prefix("copr:") {
                    match rest.split_once(':') {
                        Some((repo, pkgs)) => Source::Copr { repo: repo.to_string(), packages: words(pkgs) },
                        None => Source::Unavailable,
                    }
                } else {
                    Source::Unavailable
                }
            }
            None => self.flatpak.clone().map(|id| Source::Flatpak { id }).unwrap_or(Source::Unavailable),
        }
    }

    /// Command used to launch the app (dock, startup scene).
    pub fn launch_command(&self, id: &str, distro: Distro) -> String {
        if let Some(c) = &self.command {
            if let Source::Flatpak { id: fid } = self.source(distro) {
                if !c.starts_with("flatpak ") {
                    return format!("flatpak run {fid}");
                }
            }
            return c.clone();
        }
        match self.source(distro) {
            Source::Flatpak { id } => format!("flatpak run {id}"),
            _ => id.to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Category {
    pub fr: String,
    pub en: String,
    pub icon: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pack {
    pub category: String,
    pub name: I18n,
    #[serde(default)]
    pub desc: I18n,
    pub apps: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct ThemeMeta {
    pub id: String,
    pub name: I18n,
    pub desc: I18n,
    /// Who made it (shared themes).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub author: String,
    pub inspired_by: String,
    pub tags: Vec<String>,
    pub suggested_packs: Vec<String>,
    /// Distribution the theme was made on (picked with it for a new system).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub distro: String,
    /// Where it comes from, filled when listed: `builtin` or `user` (library).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub origin: String,
}

/// A theme preset: appearance + layout (bar, dock, widgets, startup scene).
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Theme {
    pub theme: ThemeMeta,
    pub appearance: Appearance,
    pub bar: Bar,
    pub dock: Dock,
    pub widgets: Vec<Widget>,
    pub startup: Vec<StartupApp>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WallpaperInfo {
    pub id: String,
    pub name: String,
    pub license: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct DistrosFile {
    distros: BTreeMap<String, DistroInfo>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
struct AppsFile {
    apps: BTreeMap<String, AppInfo>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
struct PacksFile {
    categories: BTreeMap<String, Category>,
    packs: BTreeMap<String, Pack>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Catalog {
    pub distros: BTreeMap<String, DistroInfo>,
    pub apps: BTreeMap<String, AppInfo>,
    pub categories: BTreeMap<String, Category>,
    pub packs: BTreeMap<String, Pack>,
    pub themes: Vec<Theme>,
    pub wallpapers: Vec<WallpaperInfo>,
}

macro_rules! embedded_themes {
    ($($file:literal),+ $(,)?) => { &[$( ($file, include_str!(concat!("../../../catalog/themes/", $file, ".toml"))) ),+] };
}
macro_rules! embedded_wallpapers {
    ($($id:literal : $name:literal),+ $(,)?) => {
        &[$( ($id, $name, include_str!(concat!("../../../catalog/wallpapers/", $id, ".svg"))) ),+]
    };
}

const THEMES: &[(&str, &str)] = embedded_themes!(
    "minimal-sand",
    "crimson",
    "mono-hacker",
    "glass-mac",
    "catppuccin",
    "tokyo-night",
    "nord",
    "gruvbox",
    "kali-dark",
    "tiktok-ref",
);

pub(crate) const WALLPAPERS: &[(&str, &str, &str)] = embedded_wallpapers!(
    "sand-waves": "Sand Waves",
    "crimson": "Crimson Haze",
    "mono-grain": "Monochrome Grain",
    "lavender-dusk": "Lavender Dusk",
    "catppuccin": "Catppuccin Hills",
    "tokyo-night": "Tokyo Night",
    "nord": "Nord Aurora",
    "gruvbox": "Gruvbox Dunes",
    "kali-dark": "Dark Signal",
    "torii-mist": "Torii in the Mist",
);

static CATALOG: OnceLock<Catalog> = OnceLock::new();

impl Catalog {
    /// The embedded catalog (parsed once).
    pub fn get() -> &'static Catalog {
        CATALOG.get_or_init(|| Catalog::load().expect("embedded catalog is invalid"))
    }

    fn load() -> Result<Catalog, String> {
        let distros: DistrosFile =
            toml::from_str(include_str!("../../../catalog/distros.toml")).map_err(|e| format!("distros.toml: {e}"))?;
        let apps: AppsFile =
            toml::from_str(include_str!("../../../catalog/apps.toml")).map_err(|e| format!("apps.toml: {e}"))?;
        let packs: PacksFile =
            toml::from_str(include_str!("../../../catalog/packs.toml")).map_err(|e| format!("packs.toml: {e}"))?;
        let mut themes = Vec::new();
        for (file, text) in THEMES {
            let mut t: Theme = toml::from_str(text).map_err(|e| format!("themes/{file}.toml: {e}"))?;
            if t.theme.id.is_empty() {
                t.theme.id = file.to_string();
            }
            t.appearance.theme = t.theme.id.clone();
            themes.push(t);
        }
        let wallpapers = WALLPAPERS
            .iter()
            .map(|(id, name, _)| WallpaperInfo {
                id: id.to_string(),
                name: name.to_string(),
                license: "CC0-1.0".into(),
            })
            .collect();
        Ok(Catalog {
            distros: distros.distros,
            apps: apps.apps,
            categories: packs.categories,
            packs: packs.packs,
            themes,
            wallpapers,
        })
    }

    pub fn distro(&self, d: Distro) -> &DistroInfo {
        self.distros.get(d.as_str()).expect("every Distro variant has a catalog entry")
    }

    pub fn release_for<'a>(&'a self, base: &'a Base) -> &'a str {
        if base.release.is_empty() {
            &self.distro(base.distro).default_release
        } else {
            &base.release
        }
    }

    pub fn theme(&self, id: &str) -> Option<&Theme> {
        self.themes.iter().find(|t| t.theme.id == id)
    }

    pub fn app(&self, id: &str) -> Option<&AppInfo> {
        self.apps.get(id)
    }

    pub fn wallpaper_svg(&self, id: &str) -> Option<&'static str> {
        WALLPAPERS.iter().find(|(wid, _, _)| *wid == id).map(|(_, _, svg)| *svg)
    }

    /// Expand packs + explicit apps into a deduplicated, ordered list of app ids.
    pub fn expand_apps(&self, packages: &Packages) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        let mut push = |id: &str| {
            if !out.iter().any(|x| x == id) {
                out.push(id.to_string());
            }
        };
        for p in &packages.packs {
            if let Some(pack) = self.packs.get(p) {
                for a in &pack.apps {
                    push(a);
                }
            }
        }
        for a in &packages.apps {
            push(a);
        }
        out
    }
}

impl Recipe {
    /// A new recipe based on a theme preset.
    pub fn from_theme(theme_id: &str) -> Recipe {
        let mut r = Recipe::default();
        if let Some(t) = crate::gallery::find_theme(theme_id) {
            // A theme made on a distribution starts there.
            if let Ok(d) = t.theme.distro.parse::<Distro>() {
                r.base.distro = d;
            }
            r.apply_theme(&t);
        }
        r.normalize();
        r
    }

    /// Replace appearance and layout with a theme preset, keeping system settings.
    pub fn apply_theme(&mut self, theme: &Theme) {
        self.appearance = theme.appearance.clone();
        self.appearance.theme = theme.theme.id.clone();
        self.bar = theme.bar.clone();
        self.dock = theme.dock.clone();
        self.widgets = theme.widgets.clone();
        self.startup = theme.startup.clone();
        for p in &theme.theme.suggested_packs {
            if !self.packages.packs.contains(p) {
                self.packages.packs.push(p.clone());
            }
        }
        self.normalize();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_loads() {
        let c = Catalog::get();
        assert_eq!(c.distros.len(), 4);
        assert!(c.apps.len() > 80);
        assert!(c.themes.len() >= 9);
        for d in Distro::ALL {
            let info = c.distro(*d);
            assert!(info.kernels.contains_key("default"), "{d} has no default kernel");
            assert!(info.releases.iter().any(|r| r.id == info.default_release));
        }
    }

    #[test]
    fn packs_reference_existing_apps() {
        let c = Catalog::get();
        for (id, pack) in &c.packs {
            assert!(c.categories.contains_key(&pack.category), "pack {id}: unknown category");
            for a in &pack.apps {
                assert!(c.apps.contains_key(a), "pack {id} references unknown app {a}");
            }
        }
    }

    #[test]
    fn apps_have_valid_sources() {
        let c = Catalog::get();
        for (id, app) in &c.apps {
            for d in Distro::ALL {
                if let Some(SourceSpec::Word(w)) = app.spec_for(*d) {
                    let ok = ["flatpak", "pipx", "script", "none"].contains(&w.as_str())
                        || w.starts_with("aur:")
                        || w.starts_with("copr:")
                        || w.starts_with("backports:");
                    assert!(ok, "app {id} on {d}: bad source keyword {w}");
                    if w == "flatpak" {
                        assert!(app.flatpak.is_some(), "app {id}: flatpak keyword without id");
                    }
                    if w == "pipx" {
                        assert!(app.pipx.is_some(), "app {id}: pipx keyword without name");
                    }
                    if w == "script" {
                        assert!(app.script.is_some(), "app {id}: script keyword without id");
                    }
                }
            }
        }
    }

    #[test]
    fn themes_reference_valid_things() {
        let c = Catalog::get();
        for t in &c.themes {
            let wp = t.appearance.wallpaper.strip_prefix("builtin:").expect("themes use builtin wallpapers");
            assert!(c.wallpaper_svg(wp).is_some(), "theme {}: unknown wallpaper {wp}", t.theme.id);
            for p in &t.theme.suggested_packs {
                assert!(c.packs.contains_key(p), "theme {}: unknown pack {p}", t.theme.id);
            }
            assert!(!t.theme.name.fr.is_empty() && !t.theme.name.en.is_empty());
        }
    }

    #[test]
    fn source_resolution() {
        let c = Catalog::get();
        let ff = c.app("firefox").unwrap();
        assert_eq!(ff.source(Distro::Arch), Source::Native { packages: vec!["firefox".into()] });
        assert_eq!(ff.source(Distro::Ubuntu), Source::Flatpak { id: "org.mozilla.firefox".into() });
        let qs = c.app("quickshell").unwrap();
        assert_eq!(qs.source(Distro::Debian), Source::Unavailable);
        assert!(matches!(qs.source(Distro::Fedora), Source::Copr { .. }));
        let brave = c.app("brave").unwrap();
        assert!(matches!(brave.source(Distro::Arch), Source::Flatpak { .. }));
    }
}
