//! JSON command API shared by the desktop app (Tauri `invoke`) and
//! `lf serve` (HTTP `POST /api/<cmd>`). Every command takes a JSON object and
//! returns JSON, so both front ends behave identically.

use crate::build::{self, Runner};
use crate::catalog::Catalog;
use crate::gen::{self, RenderOptions};
use crate::recipe::*;
use crate::{host, resolve, validate, vm, wallpaper};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};

pub type ApiResult = Result<Value, String>;

/// Names of all commands, for documentation and `lf serve`.
pub const COMMANDS: &[&str] = &[
    "catalog",
    "default_recipe",
    "apply_theme",
    "security_preset",
    "validate",
    "resolve",
    "render_preview",
    "render_context",
    "stack",
    "get",
    "set",
    "palette_from_wallpaper",
    "wallpaper_image",
    "outline_text",
    "textures",
    "media_list",
    "media_import",
    "media_poster",
    "media_remove",
    "recipe_to_toml",
    "recipe_to_json",
    "recipe_from_toml",
    "recipe_parse",
    "schema",
    "save_recipe",
    "load_recipe",
    "doctor",
    "build_start",
    "build_status",
    "list_images",
    "vm_start",
    "usb_devices",
    "usb_image",
    "usb_write_start",
    "themes",
    "theme_save",
    "theme_import",
    "theme_remove",
    "gallery",
    "gallery_install",
    "dotfiles_scan",
    "dotfiles_import",
    "dotfiles_remove",
];

/// Run one API command.
pub fn dispatch(cmd: &str, args: Value) -> ApiResult {
    let args = if args.is_null() { json!({}) } else { args };
    match cmd {
        "catalog" => catalog(),
        "default_recipe" => {
            let theme = str_arg(&args, "theme").unwrap_or("catppuccin");
            to_value(&Recipe::from_theme(theme))
        }
        "apply_theme" => {
            let mut r = recipe_arg(&args)?;
            let id = str_arg(&args, "theme").ok_or("missing `theme`")?;
            let t = crate::gallery::find_theme(id).ok_or_else(|| format!("unknown theme `{id}`"))?;
            r.apply_theme(&t);
            to_value(&r)
        }
        "security_preset" => {
            let p: SecProfile = str_arg(&args, "profile").unwrap_or("standard").parse()?;
            to_value(&Security::preset(p))
        }
        "validate" => to_value(&validate::validate(&recipe_arg(&args)?, Catalog::get())),
        "resolve" => {
            let r = recipe_arg(&args)?;
            let c = Catalog::get();
            Ok(json!({ "resolved": resolve::resolve(&r, c), "components": resolve::components(&r, c) }))
        }
        "render_preview" => render_preview(&args),
        "stack" => {
            let r = recipe_arg(&args)?;
            let opts = RenderOptions { preview: true, allow_errors: true, ..RenderOptions::default() };
            let ctx = gen::render(&r, Catalog::get(), &opts).map_err(|e| e.to_string())?;
            to_value(&crate::stack::stack(&r, Catalog::get(), &ctx))
        }
        "get" => {
            let r = recipe_arg(&args)?;
            crate::path::get(&r, str_arg(&args, "key"), lang_arg(&args))
        }
        "set" => {
            let r = recipe_arg(&args)?;
            let list: Vec<String> = match args.get("assignments") {
                Some(Value::Array(a)) => a.iter().filter_map(|v| v.as_str().map(String::from)).collect(),
                Some(Value::String(s)) => vec![s.clone()],
                _ => return Err("missing `assignments`".into()),
            };
            to_value(&crate::path::apply(&r, &list, lang_arg(&args))?)
        }
        "render_context" => render_context(&args),
        "palette_from_wallpaper" => {
            let src = str_arg(&args, "source").ok_or("missing `source`")?;
            let dark = args.get("dark").and_then(Value::as_bool).unwrap_or(true);
            let mut p = wallpaper::palette_from_wallpaper(src, dark).map_err(|e| e.to_string())?;
            p.terminal = crate::color::terminal_colors(&p, dark);
            to_value(&p)
        }
        "palette_from_pixels" => {
            // RGB bytes of a small picture (the editor's reference layer).
            let rgb: Vec<u8> = args
                .get("rgb")
                .and_then(Value::as_array)
                .ok_or("missing `rgb`")?
                .iter()
                .map(|v| v.as_u64().unwrap_or(0).min(255) as u8)
                .collect();
            if rgb.len() < 3 || rgb.len() > 3 * 512 * 512 {
                return Err("`rgb` must hold between 1 and 262144 pixels".into());
            }
            let px: Vec<[u8; 3]> = rgb.as_chunks::<3>().0.to_vec();
            let dark = args.get("dark").and_then(Value::as_bool).unwrap_or(true);
            let mut p = crate::color::palette_from_pixels(&px, dark);
            p.terminal = crate::color::terminal_colors(&p, dark);
            to_value(&p)
        }
        "wallpaper_image" => wallpaper_image(&args),
        "outline_text" => {
            let word = args.get("word").and_then(Value::as_str).unwrap_or_default();
            Ok(json!({ "text": crate::gen::terminal::outline_text(word) }))
        }
        "textures" => {
            // Each texture's tile as a data URL, its size and whether the
            // text color tints it.
            let mut out = serde_json::Map::new();
            for t in crate::recipe::Texture::ALL {
                if let Some(img) = crate::texture::tile(*t) {
                    let png = crate::texture::png(*t).unwrap_or_default();
                    out.insert(
                        t.as_str().into(),
                        json!({
                            "url": format!("data:image/png;base64,{}", base64(&png)),
                            "size": img.width(),
                            "tinted": t.tinted(),
                        }),
                    );
                }
            }
            Ok(Value::Object(out))
        }
        "media_list" => {
            let dir = crate::media::media_dir();
            Ok(json!({ "dir": dir.to_string_lossy(), "items": crate::media::list(&dir) }))
        }
        "media_import" => {
            let name = str_arg(&args, "name").ok_or("missing `name`")?;
            let data = unbase64(str_arg(&args, "data").ok_or("missing `data`")?)?;
            to_value(&crate::media::import_bytes(&crate::media::media_dir(), name, &data).map_err(|e| e.to_string())?)
        }
        "media_poster" => {
            let video = path_arg(&args, "path")?;
            let data = unbase64(str_arg(&args, "data").ok_or("missing `data`")?)?;
            let poster =
                crate::media::save_poster(&crate::media::media_dir(), &video, &data).map_err(|e| e.to_string())?;
            Ok(json!({ "poster": poster }))
        }
        "media_remove" => {
            crate::media::remove(&crate::media::media_dir(), &path_arg(&args, "path")?).map_err(|e| e.to_string())?;
            Ok(Value::Null)
        }
        "recipe_to_toml" => {
            let mut r = recipe_arg(&args)?;
            if args.get("seal").and_then(Value::as_bool).unwrap_or(true) {
                seal_passwords(&mut r)?;
            }
            Ok(Value::String(r.to_toml().map_err(|e| e.to_string())?))
        }
        "recipe_to_json" => {
            let mut r = recipe_arg(&args)?;
            if args.get("seal").and_then(Value::as_bool).unwrap_or(true) {
                seal_passwords(&mut r)?;
            }
            Ok(Value::String(r.to_json().map_err(|e| e.to_string())?))
        }
        // TOML or JSON alike (the name is kept for the editors of 0.1).
        "recipe_from_toml" => {
            let text = str_arg(&args, "toml").ok_or("missing `toml`")?;
            let mut r = Recipe::parse(text).map_err(|e| e.to_string())?;
            r.normalize();
            to_value(&r)
        }
        "recipe_parse" => recipe_parse(&args),
        "schema" => Ok(crate::recipe::json_schema()),
        "save_recipe" => {
            let mut r = recipe_arg(&args)?;
            let path = path_arg(&args, "path")?;
            seal_passwords(&mut r)?;
            if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
                std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            let text = r.to_format(Format::of_path(&path)).map_err(|e| e.to_string())?;
            std::fs::write(&path, text).map_err(|e| e.to_string())?;
            Ok(json!({ "path": path.display().to_string() }))
        }
        "load_recipe" => {
            let path = path_arg(&args, "path")?;
            let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            let mut r = Recipe::parse(&text).map_err(|e| format!("{}: {e}", path.display()))?;
            r.normalize();
            to_value(&r)
        }
        "doctor" => Ok(json!({
            "host": host::detect(),
            "workdir": workdir(&args).display().to_string(),
            "mkosi_version": gen::mkosi::MKOSI_VERSION,
            "version": env!("CARGO_PKG_VERSION"),
        })),
        "build_start" => build_start(&args),
        "build_status" => build_status(&args),
        "list_images" => list_images(&args),
        "vm_start" => vm_start(&args),
        "usb_devices" => usb_devices(&args),
        "usb_image" => {
            // The image a recipe builds, or a file the user picked (`path`).
            let path = match str_arg(&args, "path") {
                Some(p) if !p.trim().is_empty() => expand_home(p.trim()),
                _ => crate::usb::recipe_image(&recipe_arg(&args)?, &workdir(&args)),
            };
            let (size, problem) = match crate::usb::writable_image(&path, purpose_arg(&args)) {
                Ok(n) => (n, None),
                Err(e) => (0, Some(e)),
            };
            Ok(json!({
                "path": path.display().to_string(),
                "exists": path.is_file(),
                "size": size,
                "problem": problem,
            }))
        }
        "usb_write_start" => usb_write_start(&args),
        "themes" | "theme_save" | "theme_import" | "theme_remove" | "gallery" | "gallery_install" => {
            themes_api(cmd, &args)
        }
        "dotfiles_scan" | "dotfiles_import" | "dotfiles_remove" => dotfiles_api(cmd, &args),
        other => Err(format!("unknown command `{other}`")),
    }
}

/// Replace plain passwords by SHA-512 crypt hashes, so recipes saved to disk
/// never contain clear-text secrets.
pub fn seal_passwords(r: &mut Recipe) -> Result<(), String> {
    for u in &mut r.users {
        if u.password.as_deref().is_some_and(|p| !p.is_empty()) {
            u.password_hash = Some(gen::system::hash_password(u).map_err(|e| e.to_string())?);
        }
        u.password = None;
    }
    Ok(())
}

// ---------------------------------------------------------------- helpers

fn to_value<T: serde::Serialize>(v: &T) -> ApiResult {
    serde_json::to_value(v).map_err(|e| e.to_string())
}

/// Read a recipe written in TOML or JSON, whole or partial (`text`, or a
/// `path`, or an `https://` `url`). With `theme`, on top of that theme: a short
/// JSON (a distribution, some apps) gets a complete desktop. Returns the recipe
/// with the keys that were not understood (`unknown`) and its validation.
fn recipe_parse(args: &Value) -> ApiResult {
    let text = match (str_arg(args, "text"), str_arg(args, "path"), str_arg(args, "url")) {
        (Some(t), _, _) => t.to_string(),
        (None, Some(p), _) => {
            let path = expand_home(p);
            std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?
        }
        (None, None, Some(url)) => crate::gallery::fetch_text(url).map_err(|e| e.get(lang_arg(args)).to_string())?,
        _ => return Err("missing `text`, `path` or `url`".into()),
    };
    let base = match str_arg(args, "theme") {
        Some(id) => {
            crate::gallery::find_theme(id).ok_or_else(|| format!("unknown theme `{id}`"))?;
            Recipe::from_theme(id)
        }
        None => Recipe::default(),
    };
    let parsed = Recipe::parse_over(&base, &text).map_err(|e| e.to_string())?;
    let mut r = parsed.recipe;
    r.normalize();
    Ok(json!({
        "format": match Format::sniff(&text) { Format::Json => "json", Format::Toml => "toml" },
        "unknown": parsed.unknown,
        "issues": validate::validate(&r, Catalog::get()),
        "recipe": to_value(&r)?,
    }))
}

fn str_arg<'a>(args: &'a Value, key: &str) -> Option<&'a str> {
    args.get(key).and_then(Value::as_str).filter(|s| !s.is_empty())
}

fn path_arg(args: &Value, key: &str) -> Result<PathBuf, String> {
    str_arg(args, key).map(expand_home).ok_or_else(|| format!("missing `{key}`"))
}

fn expand_home(p: &str) -> PathBuf {
    if let Some(rest) = p.strip_prefix("~/").or_else(|| p.strip_prefix("~\\")) {
        if let Some(home) = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")) {
            return PathBuf::from(home).join(rest);
        }
    }
    PathBuf::from(p)
}

fn workdir(args: &Value) -> PathBuf {
    str_arg(args, "workdir").map(expand_home).unwrap_or_else(host::default_workdir)
}

fn recipe_arg(args: &Value) -> Result<Recipe, String> {
    let v = args.get("recipe").ok_or("missing `recipe`")?;
    let mut r = Recipe::deserialize(v).map_err(|e| format!("invalid recipe: {e}"))?;
    r.normalize();
    Ok(r)
}

macro_rules! enum_values {
    ($($t:ident),+ $(,)?) => {{
        let mut m: BTreeMap<&'static str, Vec<&'static str>> = BTreeMap::new();
        $( m.insert(stringify!($t), $t::ALL.iter().map(|v| v.as_str()).collect()); )+
        m
    }};
}

fn catalog() -> ApiResult {
    let enums = enum_values!(
        Distro,
        CpuArch,
        Kernel,
        Environment,
        DisplayManager,
        Terminal,
        Shell,
        Prompt,
        Launcher,
        Notifications,
        FileManager,
        LockScreen,
        Layout,
        AnimPreset,
        WindowAnim,
        WorkspaceAnim,
        LayerAnim,
        CurveKind,
        AnimLeaf,
        BlurStyle,
        LayerKind,
        WallpaperMode,
        Scene,
        SlideTransition,
        ReactiveStyle,
        FastfetchLogo,
        LockLayout,
        FastfetchStyle,
        BarEngine,
        Edge,
        BarStyle,
        BarModule,
        WidgetKind,
        WidgetStyle,
        Texture,
        Placement,
        Filesystem,
        Bootloader,
        Swap,
        SecProfile,
        FirewallBackend,
        DnsProvider,
        DnsProtocol,
        Dnssec,
        OutputTarget,
        ImageFormat,
        InstallerMode,
        UsbMode,
        Initramfs,
        NetManager,
        WifiBackend,
        AudioServer,
        GpuDriver,
        Privilege,
        AurHelper,
    );
    // Built-in themes and the user's library, each with its origin.
    let mut catalog = serde_json::to_value(Catalog::get()).map_err(|e| e.to_string())?;
    catalog["themes"] = serde_json::to_value(crate::gallery::all_themes()).map_err(|e| e.to_string())?;
    // Each widget kind's settings and size on a new desktop; the card's are shared.
    let widgets: BTreeMap<&str, Value> = WidgetKind::ALL
        .iter()
        .map(|k| {
            let (w, h) = crate::widgets::default_size(*k);
            (k.as_str(), json!({ "options": crate::widgets::options(*k), "size": [w, h] }))
        })
        .collect();
    Ok(json!({
        "catalog": catalog,
        "enums": enums,
        "widgets": { "kinds": widgets, "common": crate::widgets::COMMON, "fonts": crate::widgets::FONTS },
        "version": env!("CARGO_PKG_VERSION"),
        "commands": COMMANDS,
    }))
}

fn file_entries(ctx: &gen::BuildContext, with_text: bool) -> Vec<Value> {
    ctx.files
        .iter()
        .map(|f| {
            let text = if with_text && f.content.len() <= 256 * 1024 { f.text() } else { None };
            json!({ "path": f.path, "mode": f.mode, "size": f.content.len(), "text": text })
        })
        .collect()
}

fn lang_arg(args: &Value) -> crate::Lang {
    str_arg(args, "lang").and_then(|l| l.parse().ok()).unwrap_or_default()
}

fn render_preview(args: &Value) -> ApiResult {
    let r = recipe_arg(args)?;
    let opts = RenderOptions { preview: true, allow_errors: true, ..RenderOptions::default() };
    match gen::render(&r, Catalog::get(), &opts) {
        Ok(ctx) => Ok(json!({
            "ok": true,
            "image_id": ctx.image_id,
            "files": file_entries(&ctx, true),
            "issues": ctx.issues,
            "palette": ctx.palette,
            "terminal": crate::color::terminal_colors(&ctx.palette, r.appearance.dark),
            "components": ctx.components,
            "resolved": ctx.resolved,
            "stack": crate::stack::stack(&r, Catalog::get(), &ctx),
        })),
        Err(e) => Ok(json!({
            "ok": false,
            "error": e.to_string(),
            "issues": validate::validate(&r, Catalog::get()),
        })),
    }
}

/// Render and write the build context (plus the sealed recipe) into
/// `dir_override`, or `base/<image id>`; returns the directory.
pub fn write_context(
    r: &Recipe,
    dir_override: Option<PathBuf>,
    base: &Path,
) -> Result<(PathBuf, gen::BuildContext), String> {
    let ctx = gen::render(r, Catalog::get(), &RenderOptions::default()).map_err(|e| match e {
        gen::RenderError::Invalid(issues) => {
            let msgs: Vec<String> = issues
                .iter()
                .filter(|i| i.level == validate::Level::Error)
                .map(|i| format!("{}: {}", i.path, i.en))
                .collect();
            format!("the recipe has errors: {}", msgs.join("; "))
        }
        other => other.to_string(),
    })?;
    let dir = dir_override.unwrap_or_else(|| base.join(&ctx.image_id));
    ctx.write_to(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut stored = r.clone();
    seal_passwords(&mut stored)?;
    std::fs::write(dir.join("recipe.lf.toml"), stored.to_toml().map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    Ok((dir, ctx))
}

fn render_context(args: &Value) -> ApiResult {
    let r = recipe_arg(args)?;
    let dir = str_arg(args, "dir").map(expand_home);
    let (dir, ctx) = write_context(&r, dir, &workdir(args))?;
    Ok(json!({ "dir": dir.display().to_string(), "files": ctx.files.len(), "image_id": ctx.image_id }))
}

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// Decode standard base64 (a `data:` URL prefix is skipped).
pub fn unbase64(text: &str) -> Result<Vec<u8>, String> {
    let text = text.split_once("base64,").map_or(text, |(_, b)| b);
    let mut out = Vec::with_capacity(text.len() / 4 * 3);
    let (mut acc, mut bits) = (0u32, 0u32);
    for c in text.bytes() {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            b'=' | b'\n' | b'\r' | b' ' => continue,
            _ => return Err("invalid base64 data".into()),
        };
        acc = (acc << 6) | u32::from(v);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
        }
    }
    Ok(out)
}

pub fn base64(data: &[u8]) -> String {
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(B64[((n >> (18 - 6 * i)) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// A wallpaper as a data URL for the editor canvas.
fn wallpaper_image(args: &Value) -> ApiResult {
    let src = str_arg(args, "source").ok_or("missing `source`")?;
    if let Some(id) = src.strip_prefix("builtin:") {
        let svg = Catalog::get().wallpaper_svg(id).ok_or_else(|| format!("unknown wallpaper `{id}`"))?;
        return Ok(Value::String(format!("data:image/svg+xml;base64,{}", base64(svg.as_bytes()))));
    }
    let path = expand_home(src);
    let bytes = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mime = match path.extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase).as_deref() {
        Some("jpg") | Some("jpeg") => "image/jpeg",
        Some("webp") => "image/webp",
        Some("svg") => "image/svg+xml",
        Some("gif") => "image/gif",
        _ => "image/png",
    };
    Ok(Value::String(format!("data:{mime};base64,{}", base64(&bytes))))
}

// ---------------------------------------------------------------- builds

#[derive(Debug, Default)]
struct Job {
    state: &'static str,
    lines: Vec<String>,
    dir: String,
    artifact: Option<String>,
    error: Option<String>,
}

fn jobs() -> &'static Mutex<BTreeMap<u64, Job>> {
    static JOBS: OnceLock<Mutex<BTreeMap<u64, Job>>> = OnceLock::new();
    JOBS.get_or_init(|| Mutex::new(BTreeMap::new()))
}
static NEXT_JOB: AtomicU64 = AtomicU64::new(1);

fn with_job(id: u64, f: impl FnOnce(&mut Job)) {
    if let Some(j) = jobs().lock().unwrap_or_else(|e| e.into_inner()).get_mut(&id) {
        f(j);
    }
}

/// Run `work` in the background as a job polled with `build_status`. It
/// returns the artifact path and the line announcing it.
fn start_job<F>(dir: String, work: F) -> u64
where
    F: FnOnce(&mut dyn FnMut(&str)) -> Result<(String, String), String> + Send + 'static,
{
    let id = NEXT_JOB.fetch_add(1, Ordering::Relaxed);
    jobs().lock().unwrap_or_else(|e| e.into_inner()).insert(id, Job { state: "running", dir, ..Job::default() });
    std::thread::spawn(move || {
        let mut log = |line: &str| with_job(id, |j| j.lines.push(line.to_string()));
        let result = work(&mut log);
        with_job(id, |j| match result {
            Ok((artifact, line)) => {
                j.state = "done";
                j.lines.push(line);
                j.artifact = Some(artifact);
            }
            Err(e) => {
                j.state = "failed";
                j.lines.push(format!("!! {e}"));
                j.error = Some(e);
            }
        });
    });
    id
}

fn build_start(args: &Value) -> ApiResult {
    let r = recipe_arg(args)?;
    let runner: Runner = str_arg(args, "runner").unwrap_or("auto").parse()?;
    // An image encrypted at build time needs its passphrase now; it is never
    // stored in the recipe.
    let passphrase = if gen::live::encrypted_image(&r) {
        let p = str_arg(args, "passphrase").unwrap_or("").to_string();
        build::check_passphrase(&p).map_err(|e| e.get(lang_arg(args)).to_string())?;
        Some(p)
    } else {
        None
    };
    let (dir, ctx) = write_context(&r, None, &workdir(args))?;
    let output = r.output.clone();
    let secure_boot = r.disk.secure_boot;
    let image_id = ctx.image_id.clone();
    let dir_s = dir.display().to_string();
    let id = start_job(dir_s.clone(), move |log| {
        log(&format!("==> build context written to {}", dir.display()));
        let path =
            build::build_context_dir(&dir, &image_id, &output, runner, passphrase.as_deref(), secure_boot, |l| log(l))
                .map_err(|e| e.to_string())?;
        Ok((path.display().to_string(), format!("==> image ready: {}", path.display())))
    });
    Ok(json!({ "id": id, "dir": dir_s }))
}

/// Theme library and community gallery.
fn themes_api(cmd: &str, args: &Value) -> ApiResult {
    use crate::gallery as g;
    let lang = lang_arg(args);
    let dir = g::themes_dir();
    let index = str_arg(args, "index").map(String::from).unwrap_or_else(g::index_url);
    let err = |e: crate::catalog::I18n| e.get(lang).to_string();
    let done = |(t, notes): (crate::catalog::Theme, Vec<crate::catalog::I18n>)| json!({ "theme": t, "notes": notes });
    match cmd {
        "themes" => to_value(&g::all_themes()),
        "theme_save" => {
            let r = recipe_arg(args)?;
            let tags: Vec<String> = args
                .get("tags")
                .and_then(Value::as_array)
                .map(|a| a.iter().filter_map(Value::as_str).map(String::from).collect())
                .unwrap_or_default();
            let ex =
                g::export_theme(&r, str_arg(args, "name").unwrap_or(""), str_arg(args, "desc").unwrap_or(""), &tags)
                    .map_err(err)?;
            // Saved through the same checks as any shared theme.
            let (t, _, _) = g::parse_shared(&ex.toml).map_err(err)?;
            let path = g::save_user_theme(&dir, t, ex.wallpaper.as_ref().map(|(n, b)| (n.as_str(), b.as_slice())))
                .map_err(err)?;
            Ok(json!({ "id": ex.id, "path": path.display().to_string(), "dir": dir.display().to_string() }))
        }
        "theme_import" => {
            let src = str_arg(args, "source").ok_or("missing `source`")?;
            let r = if src.starts_with("https://") {
                g::import_url(&dir, src)
            } else {
                g::import_file(&dir, &expand_home(src))
            };
            Ok(done(r.map_err(err)?))
        }
        "theme_remove" => {
            g::remove_user_theme(&dir, str_arg(args, "id").ok_or("missing `id`")?).map_err(err)?;
            Ok(json!({ "ok": true }))
        }
        "gallery" => Ok(json!({ "index": index, "themes": g::gallery(&index).map_err(err)? })),
        "gallery_install" => {
            let id = str_arg(args, "id").ok_or("missing `id`")?;
            Ok(done(g::install_from_gallery(&dir, &index, id).map_err(err)?))
        }
        _ => unreachable!(),
    }
}

/// Dotfiles of this computer's user, imported into a recipe.
fn dotfiles_api(cmd: &str, args: &Value) -> ApiResult {
    use crate::dotfiles as d;
    let home = str_arg(args, "home").map(expand_home).unwrap_or_else(host::home_dir);
    match cmd {
        "dotfiles_scan" => Ok(json!({ "home": home.display().to_string(), "apps": d::scan(&home) })),
        "dotfiles_import" => {
            let mut r = recipe_arg(args)?;
            let apps: Vec<String> = args
                .get("apps")
                .and_then(Value::as_array)
                .map(|a| a.iter().filter_map(Value::as_str).map(String::from).collect())
                .unwrap_or_default();
            let rep = d::import(&mut r, Catalog::get(), &home, &apps).map_err(|e| e.get(lang_arg(args)).to_string())?;
            Ok(json!({ "recipe": r, "report": rep }))
        }
        "dotfiles_remove" => {
            let mut r = recipe_arg(args)?;
            let removed = d::remove(&mut r, str_arg(args, "app").ok_or("missing `app`")?);
            Ok(json!({ "recipe": r, "removed": removed }))
        }
        _ => unreachable!(),
    }
}

/// `purpose`: `stick` (default) or `install` (a disk of this PC).
fn purpose_arg(args: &Value) -> crate::usb::Purpose {
    crate::usb::Purpose::parse(str_arg(args, "purpose").unwrap_or(""))
}

fn usb_devices(args: &Value) -> ApiResult {
    let os = std::env::consts::OS;
    let boot_entry = crate::usb::boot_entry_supported();
    match crate::usb::list(purpose_arg(args)) {
        Ok(d) => Ok(json!({ "os": os, "devices": d, "boot_entry": boot_entry })),
        Err(e) => Ok(json!({ "os": os, "devices": [], "error": e, "boot_entry": boot_entry })),
    }
}

/// Write an image to a USB stick, or install it on a disk of this PC
/// (`purpose: install`, with `label` and `boot_entry`). Every safety rule is
/// checked again here, against a fresh listing, whatever the editor showed.
fn usb_write_start(args: &Value) -> ApiResult {
    let lang = lang_arg(args);
    let purpose = purpose_arg(args);
    let image = path_arg(args, "image")?;
    let target = str_arg(args, "device").ok_or("missing `device`")?;
    let confirm = str_arg(args, "confirm").unwrap_or("");
    let size = crate::usb::writable_image(&image, purpose).map_err(|e| e.get(lang).to_string())?;
    let devices = crate::usb::list(purpose)?;
    let dev = crate::usb::check(&devices, target, size, confirm).map_err(|e| e.get(lang).to_string())?;
    let boot = (purpose == crate::usb::Purpose::Install).then(|| crate::usb::Boot {
        label: crate::usb::boot_label(str_arg(args, "label").unwrap_or("")),
        entry: str_arg(args, "boot_entry").and_then(|e| e.parse().ok()).unwrap_or_default(),
        loader: crate::usb::image_loader(&image),
    });
    let steps = crate::usb::write_plan(&dev, &image, boot.as_ref())?;
    let id = start_job(dev.path.clone(), move |log| {
        log(&format!("==> {} → {} ({}, {:.1} GB)", image.display(), dev.path, dev.model, dev.size as f64 / 1e9));
        build::run_plan(&steps, |l| log(l)).map_err(|e| e.to_string())?;
        let done = match boot {
            Some(_) => format!("==> installed on {}: restart the computer to start the new system", dev.path),
            None => format!("==> stick ready: {} — safe to remove", dev.path),
        };
        Ok((dev.path.clone(), done))
    });
    Ok(json!({ "id": id }))
}

fn build_status(args: &Value) -> ApiResult {
    let id = args.get("id").and_then(Value::as_u64).ok_or("missing `id`")?;
    let since = args.get("since").and_then(Value::as_u64).unwrap_or(0) as usize;
    let jobs = jobs().lock().unwrap_or_else(|e| e.into_inner());
    let j = jobs.get(&id).ok_or_else(|| format!("unknown build {id}"))?;
    let lines: Vec<&String> = j.lines.iter().skip(since).collect();
    Ok(json!({
        "id": id,
        "state": j.state,
        "lines": lines,
        "next": j.lines.len(),
        "dir": j.dir,
        "artifact": j.artifact,
        "error": j.error,
    }))
}

fn list_images(args: &Value) -> ApiResult {
    let base = workdir(args);
    let mut out = Vec::new();
    if let Ok(entries) = std::fs::read_dir(&base) {
        for e in entries.flatten() {
            let outdir = e.path().join("mkosi.output");
            let Ok(files) = std::fs::read_dir(&outdir) else { continue };
            for f in files.flatten() {
                let p = f.path();
                let ext = p.extension().and_then(|x| x.to_str()).unwrap_or("");
                if ext == "iso" || ImageFormat::ALL.iter().any(|fmt| fmt.as_str() == ext) {
                    let size = f.metadata().map(|m| m.len()).unwrap_or(0);
                    out.push(json!({ "path": p.display().to_string(), "size": size, "format": ext }));
                }
            }
        }
    }
    Ok(json!({ "workdir": base.display().to_string(), "images": out }))
}

fn vm_start(args: &Value) -> ApiResult {
    let path = path_arg(args, "path")?;
    if !path.is_file() {
        return Err(format!("image not found: {}", path.display()));
    }
    let mut opts = vm::VmOptions::default();
    if let Some(v) = args.get("vm") {
        let s = VmSettings::deserialize(v).map_err(|e| e.to_string())?;
        opts.memory_mb = s.memory_mb;
        opts.cpus = s.cpus;
        opts.gl = s.gl;
    }
    opts.snapshot = args.get("snapshot").and_then(Value::as_bool).unwrap_or(false);
    opts.secure_boot = vm::built_for_secure_boot(&path);
    opts.arch = vm::image_arch(&path);
    if vm::is_iso(&path) {
        opts.disks.extend(vm::install_test_disk(&path));
    }
    let child = vm::launch(&path, &opts)?;
    Ok(json!({ "pid": child.id() }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_matches_reference() {
        assert_eq!(base64(b""), "");
        assert_eq!(base64(b"f"), "Zg==");
        assert_eq!(base64(b"fo"), "Zm8=");
        assert_eq!(base64(b"foo"), "Zm9v");
        assert_eq!(base64(b"foobar"), "Zm9vYmFy");
        for s in [&b""[..], b"f", b"fo", b"foo", b"foobar", b"\x00\xff\x10 binary"] {
            assert_eq!(unbase64(&base64(s)).unwrap(), s);
        }
        assert_eq!(unbase64("data:image/png;base64,Zm9v").unwrap(), b"foo");
        assert!(unbase64("Zm9v!").is_err());
    }

    #[test]
    fn catalog_and_recipe_roundtrip() {
        let cat = dispatch("catalog", Value::Null).unwrap();
        assert!(cat["enums"]["BarModule"].as_array().unwrap().len() > 10);
        assert!(cat["catalog"]["themes"].as_array().unwrap().len() >= 9);

        let recipe = dispatch("default_recipe", json!({ "theme": "crimson" })).unwrap();
        let toml = dispatch("recipe_to_toml", json!({ "recipe": recipe })).unwrap();
        let back = dispatch("recipe_from_toml", json!({ "toml": toml })).unwrap();
        assert_eq!(back["appearance"]["theme"], "crimson");

        let themed = dispatch("apply_theme", json!({ "recipe": back, "theme": "nord" })).unwrap();
        assert_eq!(themed["appearance"]["theme"], "nord");
    }

    #[test]
    fn palette_from_reference_pixels() {
        // A dark picture with a bright orange spot.
        let mut rgb = Vec::new();
        for i in 0..400 {
            rgb.extend_from_slice(if i % 5 == 0 { &[240u8, 140, 40] } else { &[18u8, 20, 28] });
        }
        let p = dispatch("palette_from_pixels", json!({ "rgb": rgb, "dark": true })).unwrap();
        let bg = p["background"].as_str().unwrap();
        assert!(bg.starts_with('#') && bg.len() == 7, "{p}");
        assert_eq!(p["terminal"].as_array().unwrap().len(), 16);
        assert!(dispatch("palette_from_pixels", json!({ "rgb": [] })).is_err());
    }

    #[test]
    fn preview_renders_files() {
        let recipe = dispatch("default_recipe", json!({ "theme": "glass-mac" })).unwrap();
        let out = dispatch("render_preview", json!({ "recipe": recipe })).unwrap();
        assert_eq!(out["ok"], true, "{out}");
        let files = out["files"].as_array().unwrap();
        assert!(files.iter().any(|f| f["path"] == "mkosi.conf" && f["text"].is_string()));
    }

    #[test]
    fn passwords_are_sealed() {
        let mut recipe: Value = dispatch("default_recipe", Value::Null).unwrap();
        recipe["users"][0]["password"] = json!("hunter2");
        let toml = dispatch("recipe_to_toml", json!({ "recipe": recipe })).unwrap();
        let t = toml.as_str().unwrap();
        assert!(!t.contains("hunter2"));
        assert!(t.contains("$6$"));
    }

    #[test]
    fn wallpaper_data_url() {
        let v = dispatch("wallpaper_image", json!({ "source": "builtin:nord" })).unwrap();
        assert!(v.as_str().unwrap().starts_with("data:image/svg+xml;base64,"));
        let p = dispatch("palette_from_wallpaper", json!({ "source": "builtin:gruvbox" })).unwrap();
        assert_eq!(p["terminal"].as_array().unwrap().len(), 16);
    }

    #[test]
    fn json_recipes() {
        let recipe = dispatch("default_recipe", json!({ "theme": "glass-mac" })).unwrap();
        let mut with_pw = recipe.clone();
        with_pw["users"][0]["password"] = json!("hunter2");
        let text = dispatch("recipe_to_json", json!({ "recipe": with_pw })).unwrap();
        let t = text.as_str().unwrap();
        assert!(t.contains("\"$schema\"") && !t.contains("hunter2") && t.contains("$6$"));

        // A short JSON over a theme gets the theme's desktop.
        let short = r#"{"meta": {"name": "Short"}, "base": {"distro": "debian"}, "bogus": 1}"#;
        let p = dispatch("recipe_parse", json!({ "text": short, "theme": "glass-mac" })).unwrap();
        assert_eq!(p["format"], "json");
        assert_eq!(p["unknown"], json!(["bogus"]));
        assert_eq!(p["recipe"]["meta"]["name"], "Short");
        assert_eq!(p["recipe"]["base"]["distro"], "debian");
        assert_eq!(p["recipe"]["widgets"], recipe["widgets"]);
        assert!(p["issues"].is_array());
        assert!(dispatch("recipe_parse", json!({ "text": short, "theme": "nope" })).is_err());
        assert!(dispatch("recipe_parse", json!({ "url": "http://example.com/a.json" })).is_err());

        // Saved and loaded in the format of the file name.
        let dir = std::env::temp_dir().join(format!("lf-api-json-{}", std::process::id()));
        let path = dir.join("os.json");
        dispatch("save_recipe", json!({ "recipe": recipe, "path": path.display().to_string() })).unwrap();
        assert!(std::fs::read_to_string(&path).unwrap().starts_with('{'));
        let back = dispatch("load_recipe", json!({ "path": path.display().to_string() })).unwrap();
        assert_eq!(back, recipe);
        let p = dispatch("recipe_parse", json!({ "path": path.display().to_string() })).unwrap();
        assert_eq!(p["recipe"], recipe);
        let _ = std::fs::remove_dir_all(dir);

        let schema = dispatch("schema", Value::Null).unwrap();
        assert!(schema["properties"]["appearance"].is_object());
    }

    #[test]
    fn unknown_command_is_an_error() {
        assert!(dispatch("nope", Value::Null).is_err());
    }
}
