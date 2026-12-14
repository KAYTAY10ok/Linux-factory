//! Generators: compile a recipe into a build context (mkosi project + system
//! configuration + dotfiles) that can be built into a bootable image.

pub mod desktop;
pub mod hyprland;
pub mod live;
pub mod mkosi;
pub mod quickshell;
pub mod shell;
pub mod system;
pub mod terminal;
pub mod waybar;

use crate::catalog::Catalog;
use crate::color::{self, Rgba};
use crate::recipe::*;
use crate::resolve::{components, resolve, Components, Resolved};
use crate::validate::{has_errors, validate, Issue, Level};
use crate::wallpaper;
use serde::Serialize;
use std::collections::BTreeMap;

/// Root of the image filesystem inside the build context.
pub const ROOT: &str = "mkosi.extra";
/// Per-user defaults copied to every new home directory.
pub const SKEL: &str = "mkosi.extra/etc/skel";
pub const LF_LIB: &str = "/usr/local/lib/linux-factory";
pub const LF_SHARE: &str = "/usr/share/linux-factory";
pub const WALLPAPER_DIR: &str = "/usr/share/backgrounds/linux-factory";

#[derive(Debug, Clone, Serialize)]
pub struct GeneratedFile {
    /// Path relative to the build context directory.
    pub path: String,
    #[serde(skip)]
    pub content: Vec<u8>,
    pub mode: u32,
}
impl GeneratedFile {
    pub fn text(&self) -> Option<&str> {
        std::str::from_utf8(&self.content).ok()
    }
}

#[derive(Debug, Clone)]
pub struct RenderOptions {
    pub width: u32,
    pub height: u32,
    /// Skip expensive binary assets (wallpaper rasterization) — for live previews.
    pub preview: bool,
    /// Render even if validation reports errors.
    pub allow_errors: bool,
}
impl Default for RenderOptions {
    fn default() -> Self {
        RenderOptions { width: 1920, height: 1080, preview: false, allow_errors: false }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum RenderError {
    #[error("the recipe has errors")]
    Invalid(Vec<Issue>),
    #[error(transparent)]
    Wallpaper(#[from] wallpaper::WallpaperError),
    #[error("password hashing failed: {0}")]
    Password(String),
    #[error("i/o error: {0}")]
    Io(#[from] std::io::Error),
}

/// Rendered build context.
#[derive(Debug, Clone)]
pub struct BuildContext {
    pub image_id: String,
    pub files: Vec<GeneratedFile>,
    pub resolved: Resolved,
    pub components: Components,
    pub issues: Vec<Issue>,
    pub palette: Palette,
}

impl BuildContext {
    pub fn file(&self, path: &str) -> Option<&GeneratedFile> {
        self.files.iter().find(|f| f.path == path)
    }

    /// Write the build context to `dir` (created if needed). Existing generated
    /// files are overwritten; build caches/outputs are kept.
    pub fn write_to(&self, dir: &std::path::Path) -> std::io::Result<()> {
        // Clean previously generated trees so removed files do not linger.
        for sub in [ROOT, "mkosi.repart", "mkosi.sandbox", "mkosi.skeleton", "mkosi.conf.d"] {
            let p = dir.join(sub);
            if p.exists() {
                std::fs::remove_dir_all(&p)?;
            }
        }
        for f in &self.files {
            let path = dir.join(&f.path);
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::write(&path, &f.content)?;
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                std::fs::set_permissions(&path, std::fs::Permissions::from_mode(f.mode))?;
            }
        }
        for d in ["mkosi.cache", "mkosi.output"] {
            std::fs::create_dir_all(dir.join(d))?;
        }
        Ok(())
    }
}

/// Everything generators need.
pub struct Ctx<'a> {
    pub recipe: &'a Recipe,
    pub catalog: &'a Catalog,
    pub comps: &'a Components,
    pub res: &'a Resolved,
    pub distro: Distro,
    pub release: String,
    /// Effective palette (may come from the wallpaper).
    pub palette: Palette,
    pub term: Vec<String>,
    /// Wallpaper path inside the image.
    pub wallpaper: String,
    /// Slideshow images inside the image, the wallpaper first.
    pub slides: Vec<String>,
    /// The animated wallpaper's video (or GIF) inside the image.
    pub video: Option<String>,
    /// fastfetch logo image path inside the image, if any.
    pub fastfetch_image: Option<String>,
    /// The lock screen dashboard's picture inside the image, if any.
    pub lock_avatar: Option<String>,
    /// Image files of widget options inside the image, by (widget index, option key).
    pub widget_files: BTreeMap<(usize, &'static str), String>,
}

impl Ctx<'_> {
    pub fn c(&self, s: &str) -> Rgba {
        color::parse_or(s, Rgba::rgb(128, 128, 128))
    }
    pub fn bg(&self) -> Rgba {
        self.c(&self.palette.background)
    }
    pub fn surface(&self) -> Rgba {
        self.c(&self.palette.surface)
    }
    pub fn fg(&self) -> Rgba {
        self.c(&self.palette.foreground)
    }
    pub fn muted(&self) -> Rgba {
        self.c(&self.palette.muted)
    }
    pub fn accent(&self) -> Rgba {
        self.c(&self.palette.accent)
    }
    pub fn accent2(&self) -> Rgba {
        self.c(&self.palette.accent2)
    }
    pub fn urgent(&self) -> Rgba {
        self.c(&self.palette.urgent)
    }
    pub fn header(&self, comment: &str) -> String {
        format!(
            "{comment} Generated by Linux Factory from recipe \"{}\" — edit the recipe and re-render instead.\n",
            self.recipe.meta.name
        )
    }
    /// Command for a terminal emulator running `cmd` with a window class.
    pub fn term_exec(&self, class: &str, cmd: &str) -> String {
        match self.recipe.desktop.terminal {
            Terminal::Kitty => format!("kitty --class {class} -e {cmd}"),
            Terminal::Alacritty => format!("alacritty --class {class} -e {cmd}"),
            Terminal::Foot => format!("foot --app-id {class} {cmd}"),
            Terminal::Wezterm => format!("wezterm start --class {class} -- {cmd}"),
        }
    }
    /// Catalog id behind a dock or launcher entry (`terminal`, `files` and `browser` are aliases).
    pub fn app_real(&self, id: &str) -> String {
        match id {
            "terminal" => self.recipe.desktop.terminal.as_str().to_string(),
            "files" => self.recipe.desktop.file_manager.as_str().to_string(),
            "browser" => {
                let apps = self.catalog.expand_apps(&self.recipe.packages);
                ["firefox", "librewolf", "brave", "chromium"]
                    .into_iter()
                    .find(|b| apps.iter().any(|a| a == b))
                    .unwrap_or("firefox")
                    .to_string()
            }
            other => other.to_string(),
        }
    }
    pub fn app_cmd(&self, id: &str) -> String {
        match id {
            "terminal" => self.comps.terminal_cmd.clone(),
            "files" => self.comps.file_manager_cmd.clone(),
            "browser" => self.comps.browser_cmd.clone(),
            other => self
                .catalog
                .app(other)
                .map(|a| a.launch_command(other, self.distro))
                .unwrap_or_else(|| other.to_string()),
        }
    }
}

pub struct Files(pub Vec<GeneratedFile>);
impl Files {
    pub fn add(&mut self, path: impl Into<String>, content: impl Into<Vec<u8>>) {
        self.add_mode(path, content, 0o644)
    }
    pub fn exec(&mut self, path: impl Into<String>, content: impl Into<Vec<u8>>) {
        self.add_mode(path, content, 0o755)
    }
    pub fn add_mode(&mut self, path: impl Into<String>, content: impl Into<Vec<u8>>, mode: u32) {
        let path = path.into();
        self.0.retain(|f| f.path != path);
        self.0.push(GeneratedFile { path, content: content.into(), mode });
    }
    /// File in the image root (`/etc/...`).
    pub fn root(&mut self, abs: &str, content: impl Into<Vec<u8>>) {
        self.add(format!("{ROOT}{abs}"), content)
    }
    pub fn root_exec(&mut self, abs: &str, content: impl Into<Vec<u8>>) {
        self.exec(format!("{ROOT}{abs}"), content)
    }
    /// File in every user's home (`~/.config/...` → `rel = ".config/..."`).
    pub fn home(&mut self, rel: &str, content: impl Into<Vec<u8>>) {
        self.add(format!("{SKEL}/{rel}"), content)
    }
    pub fn home_exec(&mut self, rel: &str, content: impl Into<Vec<u8>>) {
        self.exec(format!("{SKEL}/{rel}"), content)
    }
}

/// Compile a recipe into a build context.
pub fn render(recipe: &Recipe, catalog: &Catalog, opts: &RenderOptions) -> Result<BuildContext, RenderError> {
    let mut recipe = recipe.clone();
    recipe.normalize();
    let mut issues = validate(&recipe, catalog);
    if has_errors(&issues) && !opts.allow_errors {
        return Err(RenderError::Invalid(issues));
    }
    let comps = components(&recipe, catalog);
    let res = resolve(&recipe, catalog);
    let a = &recipe.appearance;

    let mut palette = a.colors.clone();
    if a.palette_from_wallpaper {
        match wallpaper::palette_from_wallpaper(&a.wallpaper, a.dark) {
            Ok(p) => palette = p,
            Err(e) => issues.push(Issue {
                level: Level::Warning,
                code: "palette.wallpaper".into(),
                path: "appearance.palette_from_wallpaper".into(),
                fr: format!("Impossible d'extraire les couleurs du fond d'écran ({e}) ; palette manuelle utilisée."),
                en: format!("Could not extract colors from the wallpaper ({e}); using the manual palette."),
            }),
        }
    }
    let term = color::terminal_colors(&palette, a.dark);

    let mut files = Files(Vec::new());

    // Wallpaper, slideshow images, the animated wallpaper's video and the fastfetch logo.
    let image_ext = |src: &str| {
        if src.starts_with("builtin:") || src.to_ascii_lowercase().ends_with(".svg") {
            "png".to_string()
        } else {
            match std::path::Path::new(src)
                .extension()
                .and_then(|e| e.to_str())
                .map(|e| e.to_ascii_lowercase())
                .as_deref()
            {
                Some("jpg") | Some("jpeg") => "jpg".to_string(),
                Some("webp") => "webp".to_string(),
                _ => "png".to_string(),
            }
        }
    };
    let wallpaper_path = format!("{WALLPAPER_DIR}/wallpaper.{}", image_ext(&a.wallpaper));
    if !opts.preview && !a.wallpaper.is_empty() {
        let (bytes, _) = wallpaper::wallpaper_file(&a.wallpaper, opts.width, opts.height)?;
        files.root(&wallpaper_path, bytes);
    }
    let bg = &a.background;
    let mut slides = vec![wallpaper_path.clone()];
    if bg.mode == WallpaperMode::Slideshow {
        for (i, src) in bg.slides.iter().enumerate() {
            let path = format!("{WALLPAPER_DIR}/slides/{:02}.{}", i + 1, image_ext(src));
            if !opts.preview {
                let (bytes, _) = wallpaper::wallpaper_file(src, opts.width, opts.height)?;
                files.root(&path, bytes);
            }
            slides.push(path);
        }
    }
    let video = if comps.live_wallpaper && bg.mode == WallpaperMode::Animated && !bg.video.trim().is_empty() {
        let src = bg.video.trim();
        let ext = std::path::Path::new(src)
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase())
            .filter(|e| e.chars().all(|c| c.is_ascii_alphanumeric()))
            .unwrap_or_else(|| "mp4".into());
        let path = format!("{WALLPAPER_DIR}/live.{ext}");
        if !opts.preview {
            let bytes = std::fs::read(src).map_err(|e| wallpaper::WallpaperError::Io(src.to_string(), e))?;
            files.root(&path, bytes);
        }
        Some(path)
    } else {
        None
    };
    let fastfetch_image = if a.terminal.fastfetch_logo == FastfetchLogo::Image {
        let src = if a.terminal.fastfetch_image.is_empty() {
            a.wallpaper.clone()
        } else {
            a.terminal.fastfetch_image.clone()
        };
        let path = format!("{LF_SHARE}/fastfetch-logo.png");
        if !opts.preview {
            let (bytes, _) = wallpaper::wallpaper_file(&src, 420, 420)?;
            files.root(&path, bytes);
        }
        Some(path)
    } else {
        None
    };

    let lock = &a.lock;
    let lock_avatar = if lock.layout == LockLayout::Dashboard && !lock.avatar.trim().is_empty() {
        let path = format!("{LF_SHARE}/lock-avatar.png");
        if !opts.preview {
            let (bytes, _) = wallpaper::wallpaper_file(lock.avatar.trim(), 320, 320)?;
            files.root(&path, bytes);
        }
        Some(path)
    } else {
        None
    };

    // Images picked in widget options (pictures, avatars).
    let mut widget_files = BTreeMap::new();
    for (i, w) in recipe.widgets.iter().enumerate() {
        for sp in crate::widgets::all_options(w.kind) {
            if !matches!(sp.kind, crate::widgets::OptKind::Image) {
                continue;
            }
            let src = crate::widgets::value(w, sp);
            if src.is_empty() {
                continue;
            }
            let path = format!("{LF_SHARE}/widgets/{i}-{}.{}", sp.key, image_ext(src));
            if !opts.preview {
                let (bytes, _) = wallpaper::wallpaper_file(src, 1024, 1024)?;
                files.root(&path, bytes);
            }
            widget_files.insert((i, sp.key), path);
        }
    }

    let release = catalog.release_for(&recipe.base).to_string();
    let ctx = Ctx {
        recipe: &recipe,
        catalog,
        comps: &comps,
        res: &res,
        distro: recipe.base.distro,
        release,
        palette: palette.clone(),
        term,
        wallpaper: wallpaper_path,
        slides,
        video,
        fastfetch_image,
        lock_avatar,
        widget_files,
    };

    if comps.hyprland {
        hyprland::generate(&ctx, &mut files);
        if comps.bar_engine == Some(BarEngine::Waybar) {
            waybar::generate(&ctx, &mut files);
        }
        if comps.quickshell {
            quickshell::generate(&ctx, &mut files);
        }
        desktop::generate(&ctx, &mut files);
    }
    if recipe.desktop.environment != Environment::None {
        terminal::generate(&ctx, &mut files);
        desktop::generate_common(&ctx, &mut files);
    }
    shell::generate(&ctx, &mut files);
    system::generate(&ctx, &mut files)?;
    mkosi::generate(&ctx, &mut files)?;
    live::generate(&ctx, &mut files);

    // Imported dotfiles go last: they replace the generated files at the same path.
    for d in recipe.dotfiles.iter().filter(|d| crate::dotfiles::valid_path(&d.path)) {
        let Some(bytes) = d.bytes() else { continue };
        if d.executable {
            files.home_exec(&d.path, bytes);
        } else {
            files.home(&d.path, bytes);
        }
    }

    // The normalized recipe travels with the build context.
    let mut stored = recipe.clone();
    for u in &mut stored.users {
        if u.password.is_some() {
            u.password = Some("********".into());
        }
    }
    if let Ok(t) = stored.to_toml() {
        files.add("recipe.lf.toml", t);
    }

    let mut out = files.0;
    out.sort_by(|a, b| a.path.cmp(&b.path));
    issues.sort_by_key(|i| i.level);
    Ok(BuildContext { image_id: recipe.image_id(), files: out, resolved: res, components: comps, issues, palette })
}

/// Escape a string for inclusion inside double quotes in JSON/QML/CSS.
pub fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n").replace('\r', "").replace('\t', "\\t")
}

/// Quote for POSIX shell.
pub fn sh_quote(s: &str) -> String {
    if !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || "-_./:=@%+,".contains(c)) {
        s.to_string()
    } else {
        format!("'{}'", s.replace('\'', "'\\''"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rec(theme: &str, distro: Distro) -> Recipe {
        let mut r = Recipe::from_theme(theme);
        r.base.distro = distro;
        if distro == Distro::Ubuntu {
            r.base.release = "resolute".into();
        }
        r.users[0].password = Some("test".into());
        r
    }

    #[test]
    fn lock_dashboard_runs_its_commands() {
        let c = Catalog::get();
        let ctx = render(&rec("tiktok-ref", Distro::Arch), c, &RenderOptions { preview: true, ..Default::default() })
            .unwrap();
        let conf = ctx.file(&format!("{SKEL}/.config/hypr/hyprlock.conf")).and_then(|f| f.text()).unwrap();
        let mut commands = 0;
        for line in conf.lines().map(str::trim) {
            if let Some(text) = line.strip_prefix("text = ") {
                // hyprlock only runs a command at the very start of the text.
                assert!(!text.contains("cmd[") || text.starts_with("cmd["), "{line}");
                commands += usize::from(text.starts_with("cmd["));
            }
        }
        assert!(commands > 10, "{commands} commands");
        assert!(conf.contains("echo \"<b>$(date +%I)</b>\""), "the bold hour runs as a command");
    }

    #[test]
    fn textures_and_activity_files() {
        let c = Catalog::get();
        let opts = RenderOptions { preview: true, ..Default::default() };
        let mut r = rec("nord", Distro::Arch);
        r.bar.engine = BarEngine::Quickshell;
        r.bar.texture = Texture::Scanlines;
        r.widgets = vec![
            Widget {
                id: "a".into(),
                kind: WidgetKind::Activity,
                options: [("texture".to_string(), "paper".to_string())].into(),
                ..Default::default()
            },
            Widget { id: "b".into(), kind: WidgetKind::Clock, ..Default::default() },
        ];
        let ctx = render(&r, c, &opts).unwrap();
        let qs = format!("{SKEL}/.config/quickshell");
        let script = ctx.file(&format!("{qs}/activity.sh")).expect("activity script");
        assert_eq!(script.mode, 0o755);
        for t in ["paper", "scanlines"] {
            let png = ctx.file(&format!("{qs}/textures/{t}.png")).unwrap_or_else(|| panic!("{t} tile"));
            assert!(png.content.starts_with(b"\x89PNG"));
        }
        assert!(ctx.file(&format!("{qs}/textures/grain.png")).is_none(), "only the textures in use");
        let shell = ctx.file(&format!("{qs}/shell.qml")).and_then(|f| f.text()).unwrap();
        assert!(shell.contains("texture: \"scanlines\""), "the bar's texture");
        assert!(shell.contains("texture: \"paper\""), "the widget's texture");

        // Waybar: the tile baked into its own file, under the style sheet.
        r.bar.engine = BarEngine::Waybar;
        r.bar.style = BarStyle::Islands;
        r.widgets.clear();
        let ctx = render(&r, c, &opts).unwrap();
        let css = ctx.file(&format!("{SKEL}/.config/waybar/style.css")).and_then(|f| f.text()).unwrap();
        assert!(css.contains(".modules-left, .modules-center, .modules-right {\n    background-image: url(\"textures/bar-scanlines.png\")"), "{css}");
        assert!(ctx.file(&format!("{SKEL}/.config/waybar/textures/bar-scanlines.png")).is_some());
        assert!(ctx.file(&format!("{SKEL}/.config/quickshell/activity.sh")).is_none());
        r.bar.style = BarStyle::Minimal;
        let ctx = render(&r, c, &opts).unwrap();
        assert!(ctx.file(&format!("{SKEL}/.config/waybar/textures/bar-scanlines.png")).is_none());
    }

    #[test]
    fn renders_all_themes_on_all_distros() {
        let c = Catalog::get();
        let opts = RenderOptions { preview: true, ..Default::default() };
        for t in &c.themes {
            for d in Distro::ALL {
                let ctx =
                    render(&rec(&t.theme.id, *d), c, &opts).unwrap_or_else(|e| panic!("{} on {d}: {e:?}", t.theme.id));
                assert!(ctx.file("mkosi.conf").is_some());
                assert!(ctx.file("mkosi.postinst.chroot").is_some());
                assert!(ctx.file(&format!("{SKEL}/.config/hypr/hyprland.conf")).is_some());
                assert!(ctx.file(&format!("{SKEL}/.config/hypr/hyprland.lua")).is_some());
                for f in &ctx.files {
                    if let Some(t) = f.text() {
                        assert!(!t.contains("{{"), "{}: unrendered template marker", f.path);
                    }
                }
            }
        }
    }

    #[test]
    fn full_render_includes_wallpaper() {
        let c = Catalog::get();
        let ctx =
            render(&rec("crimson", Distro::Arch), c, &RenderOptions { width: 320, height: 180, ..Default::default() })
                .unwrap();
        let wp = ctx.file(&format!("{ROOT}{WALLPAPER_DIR}/wallpaper.png")).expect("wallpaper");
        assert!(wp.content.starts_with(b"\x89PNG"));
        assert!(ctx.file(&format!("{ROOT}{LF_SHARE}/fastfetch-logo.png")).is_some());
    }

    #[test]
    fn password_never_stored_in_clear() {
        let c = Catalog::get();
        let mut r = rec("nord", Distro::Fedora);
        r.users[0].password = Some("hunter2-secret".into());
        let ctx = render(&r, c, &RenderOptions { preview: true, ..Default::default() }).unwrap();
        for f in &ctx.files {
            if let Some(t) = f.text() {
                assert!(!t.contains("hunter2-secret"), "{} leaks the password", f.path);
            }
        }
    }

    #[test]
    fn architecture_options_render() {
        let c = Catalog::get();
        let mut r = rec("nord", Distro::Arch);
        r.base.kernel = Kernel::Lts;
        let sys = &mut r.system;
        sys.network.manager = NetManager::Networkd;
        sys.network.wifi = WifiBackend::Iwd;
        sys.network.ipv6 = false;
        sys.network.hosts = vec!["192.168.1.10 nas nas.lan".into()];
        sys.privilege = Privilege::Doas;
        sys.kernel.initramfs = Initramfs::Dracut;
        sys.kernel.cmdline = vec!["nowatchdog".into()];
        sys.kernel.modules = vec!["vfio-pci".into()];
        sys.kernel.blacklist = vec!["pcspkr".into()];
        sys.kernel.sysctl.insert("vm.swappiness".into(), "10".into());
        sys.graphics.drivers = vec![GpuDriver::Nvidia, GpuDriver::Vm];
        sys.audio.low_latency = true;
        sys.audio.bluetooth = false;
        sys.services.enable = vec!["sshd.service".into()];
        sys.services.mask = vec!["systemd-oomd.service".into()];
        sys.environment.insert("EDITOR".into(), "nvim".into());
        sys.package_manager.aur_helper = AurHelper::Paru;
        r.disk.home_partition = true;
        r.disk.home_size_gb = 6;
        r.disk.swap = Swap::Partition;
        r.disk.swap_size_gb = 2;
        r.disk.size_gb = 32;
        let issues = validate(&r, c);
        assert!(!has_errors(&issues), "{issues:#?}");
        let ctx = render(&r, c, &RenderOptions { preview: true, ..Default::default() }).unwrap();
        let text = |p: &str| ctx.file(p).and_then(|f| f.text()).unwrap_or_else(|| panic!("missing {p}")).to_string();
        let conf = text("mkosi.conf");
        assert!(
            conf.contains("ipv6.disable=1") && conf.contains("nowatchdog") && conf.contains("nvidia_drm.modeset=1")
        );
        assert!(conf.contains("module_blacklist=pcspkr") && conf.contains("rootflags=compress=zstd:1,noatime"));
        assert!(conf.contains("nvidia-open-dkms") && conf.contains("linux-lts-headers") && conf.contains("dracut"));
        assert!(conf.contains("opendoas") && !conf.contains("    sudo\n") && !conf.contains("networkmanager"));
        assert!(conf.contains("    iwd\n") && !conf.contains("bluez"));
        assert!(text("mkosi.repart/10-root.conf").contains("ExcludeFilesTarget=/home/"));
        for part in ["10-root", "30-home"] {
            let conf = text(&format!("mkosi.repart/{part}.conf"));
            assert!(
                conf.contains("Minimize=guess") && conf.contains("GrowFileSystem=yes"),
                "{part}: grows to fit its content"
            );
        }
        assert!(text("mkosi.repart/05-swap.conf").contains("SizeMinBytes=2G"));
        assert!(text("mkosi.repart/30-home.conf").contains("Type=home"));
        assert!(!text("mkosi.repart/10-root.conf").contains("Subvolumes=/home"));
        assert!(text(&format!("{ROOT}/etc/doas.conf")).contains("permit persist :wheel"));
        assert!(text(&format!("{ROOT}/etc/systemd/network/20-wired.network")).contains("IPv6AcceptRA=no"));
        assert!(text(&format!("{ROOT}/etc/iwd/main.conf")).contains("EnableNetworkConfiguration=false"));
        assert!(text(&format!("{ROOT}/etc/modules-load.d/linux-factory.conf")).contains("vfio-pci"));
        assert!(text(&format!("{ROOT}/etc/sysctl.d/99-linux-factory.conf")).contains("vm.swappiness = 10"));
        assert!(text(&format!("{ROOT}/etc/dracut.conf.d/90-linux-factory.conf")).contains("force_drivers"));
        assert!(
            text(&format!("{ROOT}/etc/pipewire/pipewire.conf.d/90-linux-factory-lowlatency.conf")).contains("quantum")
        );
        assert!(text(&format!("{SKEL}/.config/hypr/hyprland.conf")).contains("env = EDITOR,nvim"));
        assert!(!text(&format!("{SKEL}/.config/hypr/hyprland.conf")).contains("nm-applet"));
        assert!(text(&format!("{SKEL}/.config/hypr/hyprland.lua")).contains("hl.env(\"EDITOR\", \"nvim\")"));
        assert!(!text(&format!("{SKEL}/.config/hypr/hyprland.lua")).contains("nm-applet"));
        let post = text("mkosi.postinst.chroot");
        assert!(
            post.contains("systemctl enable systemd-networkd.service")
                && post.contains("systemctl enable sshd.service")
        );
        assert!(post.contains("systemctl mask systemd-oomd.service") && !post.contains("enable systemd-oomd.service"));
        assert!(post.contains("192.168.1.10 nas nas.lan") && post.contains("ParallelDownloads = 5"));
        // The other network stack stays off, presets included (first boot).
        let preset = text(&format!("{ROOT}/etc/systemd/system-preset/00-linux-factory.preset"));
        assert!(preset.contains("disable NetworkManager-wait-online.service") && !preset.contains("networkd"));
        assert!(post.contains("systemctl disable NetworkManager.service"));
        assert!(text(&format!("{ROOT}{LF_LIB}/firstboot.sh")).contains("paru-bin"));
    }

    #[test]
    fn unsafe_values_are_rejected() {
        let c = Catalog::get();
        let mut r = rec("nord", Distro::Fedora);
        r.system.privilege = Privilege::Doas;
        r.system.kernel.cmdline = vec!["quiet; rm -rf /".into()];
        r.system.services.enable = vec!["evil$(id).service".into()];
        r.system.environment.insert("BAD KEY".into(), "x".into());
        r.system.network.hosts = vec!["not-an-ip host".into()];
        r.disk.subvolumes = vec!["relative".into()];
        let codes: Vec<String> =
            validate(&r, c).into_iter().filter(|i| i.level == Level::Error).map(|i| i.code).collect();
        for code in ["privilege.doas", "kernel.cmdline", "services.name", "env.var", "net.hosts", "disk.subvolume"] {
            assert!(codes.iter().any(|c| c == code), "missing {code} in {codes:?}");
        }
    }

    /// Every generated shell script must at least parse. Unix only: on
    /// Windows `bash` is often the WSL launcher, with no Linux inside.
    fn syntax_ok(ctx: &BuildContext) {
        if !cfg!(unix) {
            return;
        }
        for f in &ctx.files {
            let Some(text) = f.text() else { continue };
            let shell = match text.lines().next() {
                Some("#!/bin/sh") => "sh",
                Some("#!/bin/bash") => "bash",
                _ => continue,
            };
            if crate::host::which(shell).is_none() {
                continue;
            }
            let mut child = std::process::Command::new(shell)
                .arg("-n")
                .stdin(std::process::Stdio::piped())
                .stderr(std::process::Stdio::piped())
                .spawn()
                .unwrap();
            use std::io::Write as _;
            child.stdin.take().unwrap().write_all(text.as_bytes()).unwrap();
            let out = child.wait_with_output().unwrap();
            assert!(out.status.success(), "{}: {}", f.path, String::from_utf8_lossy(&out.stderr));
        }
    }

    #[test]
    fn iso_target_renders_live_media() {
        let c = Catalog::get();
        for d in Distro::ALL {
            let mut r = rec("crimson", *d);
            r.output.target = OutputTarget::Iso;
            r.meta.name = "Mon OS 2026".into();
            let ctx = render(&r, c, &RenderOptions::default()).unwrap_or_else(|e| panic!("{d}: {e:?}"));
            let text =
                |p: &str| ctx.file(p).and_then(|f| f.text()).unwrap_or_else(|| panic!("{d}: missing {p}")).to_string();
            let fin = ctx.file("mkosi.finalize").unwrap();
            assert_eq!(fin.mode, 0o755);
            assert!(text("mkosi.finalize").contains("mksquashfs \"$BUILDROOT\""));
            let iso = text("build-iso.sh");
            assert!(iso.contains("root=live:CDLABEL=MON_OS_2026 rd.live.image"), "{iso}");
            assert!(iso.contains("install/system.raw.zst") && iso.contains("rd.live.ram=1"));
            assert!(!iso.contains(" rw ") && !iso.contains("rootflags="), "live entries must not mount a disk root");
            let post = text("mkosi.postinst.chroot");
            assert!(post.contains("--add dmsquash-live"));
            assert!(text(&format!("{ROOT}{}", live::INSTALLER)).contains("chpasswd -R"));
            assert!(text(&format!("{ROOT}{LF_LIB}/firstboot.sh")).contains("lf_grow"));
            assert!(text(&format!("{ROOT}/etc/systemd/system/linux-factory-firstboot.service"))
                .contains("ConditionKernelCommandLine=!rd.live.image"));
            assert!(text("build.sh").contains("build-iso.sh"));
            let live_pkgs = &c.distro(*d).live.packages;
            assert!(live_pkgs.iter().all(|p| ctx.resolved.native.contains(p)), "{d}: live packages");
            syntax_ok(&ctx);
        }
    }

    #[test]
    fn usb_and_vm_targets() {
        let c = Catalog::get();
        let mut r = rec("nord", Distro::Debian);
        r.output.target = OutputTarget::Usb;
        let ctx = render(&r, c, &RenderOptions::default()).unwrap();
        assert!(ctx.file("build-iso.sh").is_none(), "a persistent stick is the disk image itself");
        assert!(ctx.file(&format!("{ROOT}{}", live::INSTALLER)).is_none());
        let fb = ctx.file(&format!("{ROOT}{LF_LIB}/firstboot.sh")).unwrap().text().unwrap().to_string();
        assert!(fb.contains("lf_grow") && ctx.resolved.native.contains("fdisk"));
        syntax_ok(&ctx);

        r.output.usb.mode = UsbMode::Live;
        let ctx = render(&r, c, &RenderOptions::default()).unwrap();
        assert!(ctx.file("build-iso.sh").is_some());

        let r = rec("nord", Distro::Arch);
        let ctx = render(&r, c, &RenderOptions::default()).unwrap();
        assert!(ctx.file("mkosi.finalize").is_none());
        let fb = ctx.file(&format!("{ROOT}{LF_LIB}/firstboot.sh")).unwrap().text().unwrap().to_string();
        assert!(!fb.contains("lf_grow"), "a VM disk does not grow");
        syntax_ok(&ctx);
    }

    #[test]
    fn secure_boot_signing() {
        let c = Catalog::get();
        for d in Distro::ALL {
            let mut r = rec("nord", *d);
            r.disk.secure_boot = true;
            let ctx = render(&r, c, &RenderOptions::default()).unwrap_or_else(|e| panic!("{d}: {e:?}"));
            let text = |p: &str| ctx.file(p).and_then(|f| f.text()).unwrap().to_string();
            assert!(text("mkosi.conf").contains("[Validation]\nSecureBoot=yes\nSecureBootAutoEnroll=yes"), "{d}");
            assert!(text("build.sh").contains("--secure-boot-key=\"$SB/db.key\""));
            r.output.target = OutputTarget::Iso;
            let ctx = render(&r, c, &RenderOptions::default()).unwrap();
            let iso = ctx.file("build-iso.sh").and_then(|f| f.text()).unwrap().to_string();
            assert!(iso.contains("SB=${1:?"), "the keys folder is required");
            assert!(iso.contains("sbsign --key \"$SB/db.key\""));
            assert!(iso.contains("::/loader/keys/auto/"));
            // Signed without APPEND_WRITE (sbvarsign's default), or the firmware refuses PK.
            assert!(iso.contains("sbvarsign --attrs NON_VOLATILE,BOOTSERVICE_ACCESS,RUNTIME_ACCESS,TIME_BASED_AUTHENTICATED_WRITE_ACCESS"));
            assert!(iso.contains("secure-boot-enroll if-safe"));
            assert!(iso.contains(crate::secureboot::OWNER_GUID));
            assert!(ctx.files.iter().all(|f| !f.path.ends_with(".key")), "no private key in a build context");
            syntax_ok(&ctx);
        }
        // Without Secure Boot, nothing is signed.
        let mut r = rec("nord", Distro::Arch);
        r.output.target = OutputTarget::Iso;
        let ctx = render(&r, c, &RenderOptions::default()).unwrap();
        let iso = ctx.file("build-iso.sh").and_then(|f| f.text()).unwrap().to_string();
        assert!(!iso.contains("sbsign") && !iso.contains("secure-boot-enroll"));
        assert!(!ctx.file("mkosi.conf").unwrap().text().unwrap().contains("SecureBoot"));
    }

    #[test]
    fn debian_family_logs_in_and_keeps_one_network_stack() {
        let c = Catalog::get();
        for d in [Distro::Debian, Distro::Ubuntu] {
            let r = rec("nord", d);
            assert_eq!(r.system.network.manager, NetManager::NetworkManager);
            let ctx = render(&r, c, &RenderOptions::default()).unwrap_or_else(|e| panic!("{d}: {e:?}"));
            let text = |p: &str| ctx.file(p).and_then(|f| f.text()).unwrap().to_string();
            // /etc/pam.d/login: console logins and greetd.
            assert!(text("mkosi.conf").contains("    login\n"), "{d}");
            // systemd-networkd, enabled by its Debian package, made every boot
            // wait two minutes for the network next to NetworkManager.
            let preset = text(&format!("{ROOT}/etc/systemd/system-preset/00-linux-factory.preset"));
            assert!(preset.contains("disable systemd-networkd-wait-online.service"), "{d}");
            assert!(text("mkosi.postinst.chroot").contains("systemctl disable systemd-networkd.service"), "{d}");
        }
    }

    #[test]
    fn debian_tools_tree_comes_from_unstable() {
        // Debian testing has no dnf5 (#1153262): a Debian or Ubuntu host could
        // not build mkosi's tools tree, whatever the image's distribution.
        let c = Catalog::get();
        for d in Distro::ALL {
            let ctx = render(&rec("nord", *d), c, &RenderOptions::default()).unwrap_or_else(|e| panic!("{d}: {e:?}"));
            let conf = ctx.file("mkosi.conf.d/00-tools-tree.conf").and_then(|f| f.text()).unwrap().to_string();
            assert!(conf.contains("[Match]\nToolsTreeDistribution=debian\n"), "{d}");
            assert!(conf.contains("[Build]\nToolsTreeRelease=unstable\n"), "{d}");
            // systemd-hwdb, so mkosi builds the hardware database into the image.
            assert!(conf.contains("\nToolsTreePackages=udev\n"), "{d}");
        }
    }

    #[test]
    fn aarch64_images() {
        let c = Catalog::get();
        for d in [Distro::Debian, Distro::Ubuntu, Distro::Fedora] {
            let mut r = rec("nord", d);
            r.base.arch = CpuArch::Aarch64;
            r.output.target = OutputTarget::Iso;
            r.system.graphics.drivers = vec![GpuDriver::Intel, GpuDriver::Amd, GpuDriver::Vm];
            r.packages.apps.push("steam".into());
            let issues = crate::validate::validate(&r, c);
            assert!(!crate::validate::has_errors(&issues), "{d}: {issues:?}");
            assert!(issues.iter().any(|i| i.code == "app.x86_only"), "{d}: Steam has no ARM build");
            let ctx = render(&r, c, &RenderOptions::default()).unwrap_or_else(|e| panic!("{d}: {e:?}"));
            let text = |p: &str| ctx.file(p).and_then(|f| f.text()).unwrap().to_string();
            let conf = text("mkosi.conf");
            assert!(conf.contains("Architecture=arm64"), "{d}");
            for x86 in ["microcode", "intel-media", "linux-image-amd64", "grub-efi-amd64"] {
                assert!(!conf.contains(x86), "{d}: {x86} in an ARM image");
            }
            assert!(!ctx.resolved.flatpak.contains("com.valvesoftware.Steam"), "{d}");
            if d == Distro::Debian {
                assert!(conf.contains("linux-image-arm64"));
            }
            let post = text("mkosi.postinst.chroot");
            assert!(
                post.contains("systemd-bootaa64.efi") && post.contains("BOOTAA64.EFI") && post.contains("gzip -dc")
            );
            assert!(text("mkosi.finalize").contains("BOOTAA64.EFI"));
            let iso = text("build-iso.sh");
            assert!(iso.contains("::/EFI/BOOT/BOOTAA64.EFI") && !iso.contains("X64"), "{d}");
            let inst = text(&format!("{ROOT}{}", live::INSTALLER));
            assert!(inst.contains("ROOT_TYPE=b921b045-1df0-41c3-af44-4c6f280d3fae"), "{d}");
            syntax_ok(&ctx);
        }
        // x86_64 keeps its own names.
        let ctx = render(&rec("nord", Distro::Debian), c, &RenderOptions::default()).unwrap();
        assert!(ctx.file("mkosi.conf").unwrap().text().unwrap().contains("Architecture=x86-64"));
        // Arch Linux has no ARM build.
        let mut r = rec("nord", Distro::Arch);
        r.base.arch = CpuArch::Aarch64;
        assert!(crate::validate::validate(&r, c).iter().any(|i| i.code == "arch.unsupported"));
    }

    #[test]
    fn luks_encryption() {
        let c = Catalog::get();
        for d in Distro::ALL {
            // VM / persistent stick: mkosi encrypts the image itself.
            let mut r = rec("nord", *d);
            r.disk.encryption = true;
            r.disk.home_partition = true;
            let ctx = render(&r, c, &RenderOptions::default()).unwrap_or_else(|e| panic!("{d}: {e:?}"));
            let text = |p: &str| ctx.file(p).and_then(|f| f.text()).unwrap().to_string();
            assert!(text("mkosi.repart/10-root.conf").contains("Encrypt=key-file"), "{d}");
            assert!(text("mkosi.repart/30-home.conf").contains("Encrypt=key-file"), "{d}");
            assert!(!text("mkosi.repart/00-esp.conf").contains("Encrypt"), "the ESP stays in clear");
            let conf = text("mkosi.conf");
            let initrd = &c.distro(*d).luks.initrd;
            assert!(
                !initrd.is_empty() && conf.contains(&format!("InitrdPackages={}", initrd.join(" "))),
                "{d}: {conf}"
            );
            assert!(ctx.resolved.native.contains("cryptsetup"));
            assert!(text("build.sh").contains("--passphrase=mkosi.passphrase"));
            assert!(ctx.files.iter().all(|f| !f.path.contains("passphrase")), "no passphrase is ever rendered");

            // ISO: the image stays clear, the installer encrypts the disk it writes.
            r.output.target = OutputTarget::Iso;
            let ctx = render(&r, c, &RenderOptions::default()).unwrap();
            let text = |p: &str| ctx.file(p).and_then(|f| f.text()).unwrap().to_string();
            assert!(!text("mkosi.repart/10-root.conf").contains("Encrypt"), "{d}");
            assert!(text("mkosi.conf").contains("InitrdPackages="), "the installed system unlocks its disk");
            let inst = text(&format!("{ROOT}{}", live::INSTALLER));
            assert!(inst.contains("ENCRYPT=1") && inst.contains("cryptsetup reencrypt --encrypt --type luks2"));
            assert!(inst.contains("--passphrase-file"));
            let fb = text(&format!("{ROOT}{LF_LIB}/firstboot.sh"));
            assert!(fb.contains("cryptsetup resize"), "growth follows the LUKS device");
            syntax_ok(&ctx);
        }
        // Debian 12 has systemd-cryptsetup inside systemd.
        let mut r = rec("nord", Distro::Debian);
        r.base.release = "bookworm".into();
        r.desktop.environment = Environment::Gnome;
        r.disk.encryption = true;
        let ctx = render(&r, c, &RenderOptions::default()).unwrap();
        assert!(!ctx.resolved.native.contains("systemd-cryptsetup"));
        assert!(!ctx.file("mkosi.conf").unwrap().text().unwrap().contains("InitrdPackages=systemd-cryptsetup"));
    }

    #[test]
    fn wallpaper_modes() {
        let c = Catalog::get();
        let preview = RenderOptions { preview: true, ..Default::default() };
        let text = |ctx: &BuildContext, path: &str| -> String {
            ctx.file(path).unwrap_or_else(|| panic!("{path} missing")).text().unwrap().to_string()
        };
        let qs = format!("{SKEL}/.config/quickshell");
        let script = format!("{ROOT}{LF_LIB}/wallpaper-slideshow");

        // Arch: a live scene in Quickshell, on the background layer.
        let mut r = rec("nord", Distro::Arch);
        r.appearance.background.mode = WallpaperMode::Animated;
        r.appearance.background.scene = Scene::Waves;
        let ctx = render(&r, c, &preview).unwrap();
        assert!(ctx.components.live_wallpaper && ctx.components.quickshell);
        for f in [
            "Wallpaper.qml",
            "WallpaperScene.qml",
            "WallpaperSlideshow.qml",
            "WallpaperReactive.qml",
            "WallpaperVideo.qml",
        ] {
            assert!(ctx.file(&format!("{qs}/{f}")).is_some(), "{f}");
        }
        let shell = text(&ctx, &format!("{qs}/shell.qml"));
        assert!(shell.contains("Wallpaper {") && shell.contains("scene: \"waves\""));
        let lua = text(&ctx, &format!("{SKEL}/.config/hypr/hyprland.lua"));
        // swaybg stays underneath: shown at once, and if Quickshell stops.
        assert!(lua.contains("lf-wallpaper") && lua.contains("swaybg") && !lua.contains("wallpaper-slideshow"));
        assert!(ctx.file(&format!("{SKEL}/.config/cava/lf-wallpaper.conf")).is_none());

        // Reactive: cava, with its own configuration.
        r.appearance.background.mode = WallpaperMode::Reactive;
        r.appearance.background.fps = 120;
        let ctx = render(&r, c, &preview).unwrap();
        assert!(ctx.resolved.native.contains("cava"));
        let cava = text(&ctx, &format!("{SKEL}/.config/cava/lf-wallpaper.conf"));
        assert!(cava.contains("framerate = 60") && cava.contains("bars = 64"));

        // Slideshow on Arch: Quickshell does the transitions.
        r.appearance.background.mode = WallpaperMode::Slideshow;
        r.appearance.background.slides = vec!["builtin:gruvbox".into(), "builtin:crimson".into()];
        let ctx = render(&r, c, &preview).unwrap();
        let shell = text(&ctx, &format!("{qs}/shell.qml"));
        assert!(shell.contains(&format!("{WALLPAPER_DIR}/slides/02.png")));
        assert!(ctx.file(&script).is_none());

        // Debian has no Quickshell: a plain swaybg slideshow, a still image otherwise.
        r.base.distro = Distro::Debian;
        let ctx = render(&r, c, &preview).unwrap();
        assert!(!ctx.components.live_wallpaper);
        assert!(ctx.file(&format!("{qs}/Wallpaper.qml")).is_none());
        let sh = text(&ctx, &script);
        assert!(sh.contains(&format!("{WALLPAPER_DIR}/wallpaper.png {WALLPAPER_DIR}/slides/01.png")));
        assert!(text(&ctx, &format!("{SKEL}/.config/hypr/hyprland.lua")).contains("wallpaper-slideshow"));
        r.appearance.background.mode = WallpaperMode::Animated;
        let ctx = render(&r, c, &preview).unwrap();
        assert!(ctx.file(&script).is_none());
        assert!(text(&ctx, &format!("{SKEL}/.config/hypr/hyprland.lua")).contains("swaybg"));
    }

    #[test]
    fn wallpaper_files_are_copied() {
        let c = Catalog::get();
        let dir = std::env::temp_dir().join(format!("lf-video-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let video = dir.join("loop.webm");
        std::fs::write(&video, b"not really a video").unwrap();
        let opts = RenderOptions { width: 320, height: 180, ..Default::default() };

        let mut r = rec("nord", Distro::Fedora);
        r.appearance.background.mode = WallpaperMode::Slideshow;
        r.appearance.background.slides = vec!["builtin:gruvbox".into()];
        let ctx = render(&r, c, &opts).unwrap();
        let slide = ctx.file(&format!("{ROOT}{WALLPAPER_DIR}/slides/01.png")).expect("slide");
        assert!(slide.content.starts_with(b"\x89PNG"));

        r.appearance.background.mode = WallpaperMode::Animated;
        r.appearance.background.video = video.to_string_lossy().into_owned();
        let ctx = render(&r, c, &opts).unwrap();
        let live = ctx.file(&format!("{ROOT}{WALLPAPER_DIR}/live.webm")).expect("video");
        assert_eq!(live.content, b"not really a video");
        assert!(ctx.file(&format!("{ROOT}{WALLPAPER_DIR}/slides/01.png")).is_none());
        assert!(ctx.resolved.native.contains("qt6-qtmultimedia"));
        assert!(text_of(&ctx, &format!("{SKEL}/.config/quickshell/shell.qml")).contains("live.webm"));

        // Without Quickshell the video would never play: it is left out.
        r.base.distro = Distro::Debian;
        let ctx = render(&r, c, &opts).unwrap();
        assert!(ctx.file(&format!("{ROOT}{WALLPAPER_DIR}/live.webm")).is_none());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn widgets_carry_their_settings() {
        let c = Catalog::get();
        let opts = RenderOptions { width: 320, height: 180, ..Default::default() };
        let mut r = rec("nord", Distro::Arch);
        let w = |kind: WidgetKind, options: &[(&str, &str)]| Widget {
            id: kind.to_string(),
            kind,
            x: 0.1,
            y: 0.1,
            w: 0.2,
            h: 0.2,
            style: WidgetStyle::Glass,
            options: options.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(),
        };
        r.widgets = vec![
            w(WidgetKind::Clock, &[("layout", "analog"), ("accent", "#ff00aa80"), ("seconds", "true")]),
            w(WidgetKind::Sysmon, &[("metrics", "cpu, temp"), ("interval", "")]),
            w(WidgetKind::Visualizer, &[("bars", "48")]),
            w(WidgetKind::Notes, &[("text", "Line \"one\"\nLine two")]),
            w(WidgetKind::Image, &[("path", "builtin:gruvbox"), ("circle", "true")]),
            w(WidgetKind::Launcher, &[("apps", "terminal,browser,files")]),
            w(WidgetKind::Battery, &[]),
            w(WidgetKind::Profile, &[("avatar", "builtin:nord")]),
        ];
        let ctx = render(&r, c, &opts).unwrap();
        let qml = text_of(&ctx, &format!("{SKEL}/.config/quickshell/shell.qml"));
        for want in [
            "layout: \"analog\"",
            "accent: \"#80ff00aa\"",
            "seconds: true",
            "metrics: [\"cpu\", \"temp\"]",
            "text: \"Line \\\"one\\\"\\nLine two\"",
            "circle: true",
            "source: \"/usr/share/linux-factory/widgets/4-path.png\"",
            "avatar: \"/usr/share/linux-factory/widgets/7-avatar.png\"",
            "configName: \"lf-widget-2\"",
            "{ icon: \"kitty\", cmd: \"kitty\", name: \"kitty\" }",
        ] {
            assert!(qml.contains(want), "{want} missing in:\n{qml}");
        }
        // An empty value is left to the component's default.
        assert!(!qml.contains("interval:"));
        for path in ["4-path.png", "7-avatar.png"] {
            let f = ctx.file(&format!("{ROOT}{LF_SHARE}/widgets/{path}")).expect(path);
            assert!(f.content.starts_with(b"\x89PNG"));
        }
        let cava = text_of(&ctx, &format!("{SKEL}/.config/cava/lf-widget-2.conf"));
        assert!(cava.contains("bars = 48"));
        assert!(ctx.resolved.native.contains("upower") && ctx.resolved.native.contains("cava"));
        assert!(text_of(&ctx, &format!("{SKEL}/.config/hypr/hyprland.lua")).contains("QS_ICON_THEME"));
        for name in ["Card.qml", "Ring.qml", "RoundedImage.qml", "LauncherWidget.qml", "ProfileWidget.qml"] {
            assert!(ctx.file(&format!("{SKEL}/.config/quickshell/{name}")).is_some(), "{name}");
        }

        // In a preview, nothing is copied but the paths stay.
        let ctx = render(&r, c, &RenderOptions { preview: true, ..opts }).unwrap();
        assert!(ctx.file(&format!("{ROOT}{LF_SHARE}/widgets/4-path.png")).is_none());
        assert!(text_of(&ctx, &format!("{SKEL}/.config/quickshell/shell.qml")).contains("4-path.png"));
    }

    fn text_of(ctx: &BuildContext, path: &str) -> String {
        ctx.file(path).unwrap_or_else(|| panic!("{path} missing")).text().unwrap().to_string()
    }
}
