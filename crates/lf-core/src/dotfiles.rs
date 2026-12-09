//! Importing existing dotfiles: the configuration of the apps a person
//! already uses (`~/.config/kitty`, `~/.zshrc`…) goes into the recipe, then
//! into every new user's home of the image (`/etc/skel`), over the files
//! Linux Factory generates.
//!
//! Only known app configurations are offered, and files that look private
//! (keys, tokens, history, caches, databases) are never read.

use crate::catalog::{Catalog, I18n};
use crate::recipe::{DotFile, Recipe};
use serde::Serialize;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// Largest file imported, and largest total.
pub const MAX_FILE: u64 = 1 << 20;
pub const MAX_TOTAL: u64 = 16 << 20;
const MAX_FILES_PER_APP: usize = 400;
const MAX_DEPTH: usize = 8;

/// A known app: id, display name, catalog app installed with it, paths (relative to home).
pub struct KnownApp {
    pub id: &'static str,
    pub name: &'static str,
    pub app: Option<&'static str>,
    pub paths: &'static [&'static str],
}

pub const KNOWN: &[KnownApp] = &[
    KnownApp { id: "hyprland", name: "Hyprland", app: None, paths: &[".config/hypr"] },
    KnownApp { id: "waybar", name: "Waybar", app: Some("waybar"), paths: &[".config/waybar"] },
    KnownApp { id: "quickshell", name: "Quickshell", app: None, paths: &[".config/quickshell"] },
    KnownApp { id: "kitty", name: "Kitty", app: Some("kitty"), paths: &[".config/kitty"] },
    KnownApp { id: "alacritty", name: "Alacritty", app: Some("alacritty"), paths: &[".config/alacritty"] },
    KnownApp { id: "foot", name: "Foot", app: Some("foot"), paths: &[".config/foot"] },
    KnownApp { id: "wezterm", name: "WezTerm", app: Some("wezterm"), paths: &[".config/wezterm", ".wezterm.lua"] },
    KnownApp { id: "ghostty", name: "Ghostty", app: None, paths: &[".config/ghostty"] },
    KnownApp { id: "rofi", name: "Rofi", app: Some("rofi"), paths: &[".config/rofi"] },
    KnownApp { id: "wofi", name: "Wofi", app: Some("wofi"), paths: &[".config/wofi"] },
    KnownApp { id: "fuzzel", name: "Fuzzel", app: Some("fuzzel"), paths: &[".config/fuzzel"] },
    KnownApp { id: "mako", name: "Mako", app: Some("mako"), paths: &[".config/mako"] },
    KnownApp { id: "dunst", name: "Dunst", app: Some("dunst"), paths: &[".config/dunst"] },
    KnownApp { id: "swaync", name: "SwayNC", app: Some("swaync"), paths: &[".config/swaync"] },
    KnownApp { id: "fastfetch", name: "fastfetch", app: Some("fastfetch"), paths: &[".config/fastfetch"] },
    KnownApp { id: "btop", name: "btop", app: Some("btop"), paths: &[".config/btop/btop.conf", ".config/btop/themes"] },
    KnownApp { id: "cava", name: "cava", app: Some("cava"), paths: &[".config/cava"] },
    KnownApp { id: "neovim", name: "Neovim", app: Some("neovim"), paths: &[".config/nvim"] },
    KnownApp { id: "helix", name: "Helix", app: None, paths: &[".config/helix"] },
    KnownApp { id: "yazi", name: "Yazi", app: Some("yazi"), paths: &[".config/yazi"] },
    KnownApp { id: "starship", name: "Starship", app: Some("starship"), paths: &[".config/starship.toml"] },
    KnownApp { id: "zsh", name: "Zsh", app: Some("zsh"), paths: &[".zshrc", ".p10k.zsh"] },
    KnownApp { id: "bash", name: "Bash", app: None, paths: &[".bashrc", ".bash_aliases"] },
    KnownApp {
        id: "fish",
        name: "Fish",
        app: Some("fish"),
        paths: &[".config/fish/config.fish", ".config/fish/functions", ".config/fish/conf.d"],
    },
    KnownApp { id: "tmux", name: "tmux", app: None, paths: &[".tmux.conf", ".config/tmux"] },
    KnownApp {
        id: "gtk",
        name: "GTK",
        app: None,
        paths: &[".config/gtk-3.0/settings.ini", ".config/gtk-4.0/settings.ini"],
    },
];

/// Generated configurations an imported app replaces.
pub fn replaces_generated(app: &str) -> bool {
    matches!(
        app,
        "hyprland"
            | "waybar"
            | "quickshell"
            | "kitty"
            | "alacritty"
            | "foot"
            | "fastfetch"
            | "rofi"
            | "fuzzel"
            | "wofi"
            | "mako"
            | "dunst"
            | "swaync"
            | "starship"
            | "zsh"
            | "fish"
            | "cava"
            | "btop"
    )
}

/// Names never read: secrets, history, caches, databases, VCS data.
fn private(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    let exact = [
        ".git",
        ".env",
        "node_modules",
        "__pycache__",
        "cache",
        ".cache",
        "plugged",
        "lazy",
        "site",
        "undo",
        "swap",
        "backup",
        "sessions",
        "shada",
    ];
    let parts = ["token", "secret", "passw", "credential", "history", "id_rsa", "id_ed25519", "cookie", "auth"];
    let exts = [
        ".key", ".pem", ".p12", ".pfx", ".gpg", ".asc", ".kdbx", ".log", ".db", ".sqlite", ".sqlite3", ".lock", ".swp",
        ".zwc", ".pyc",
    ];
    exact.contains(&n.as_str()) || parts.iter().any(|p| n.contains(p)) || exts.iter().any(|e| n.ends_with(e))
}

/// An app found in a home directory.
#[derive(Debug, Clone, Serialize)]
pub struct Found {
    pub id: String,
    pub name: String,
    pub files: usize,
    pub bytes: u64,
    /// Files left aside: too large, private-looking or over the limit.
    pub skipped: usize,
    pub replaces_generated: bool,
}

fn walk(
    home: &Path,
    rel: &Path,
    depth: usize,
    out: &mut Vec<(String, PathBuf, u64)>,
    skipped: &mut usize,
    seen: &mut BTreeSet<PathBuf>,
) {
    let abs = home.join(rel);
    let Some(name) = rel.file_name().and_then(|n| n.to_str()) else { return };
    if private(name) {
        *skipped += 1;
        return;
    }
    let Ok(meta) = std::fs::metadata(&abs) else { return };
    if meta.is_dir() {
        // Symlinked directories are followed once (dotfile managers link them).
        let real = abs.canonicalize().unwrap_or(abs.clone());
        if depth >= MAX_DEPTH || !seen.insert(real) {
            return;
        }
        let Ok(rd) = std::fs::read_dir(&abs) else { return };
        let mut children: Vec<_> = rd.flatten().map(|e| e.file_name()).collect();
        children.sort();
        for c in children {
            walk(home, &rel.join(c), depth + 1, out, skipped, seen);
        }
    } else if meta.is_file() {
        if meta.len() > MAX_FILE || out.len() >= MAX_FILES_PER_APP {
            *skipped += 1;
            return;
        }
        let rel_s =
            rel.components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect::<Vec<_>>().join("/");
        out.push((rel_s, abs, meta.len()));
    }
}

fn app_files(home: &Path, app: &KnownApp) -> (Vec<(String, PathBuf, u64)>, usize) {
    let mut out = vec![];
    let mut skipped = 0;
    let mut seen = BTreeSet::new();
    for p in app.paths {
        walk(home, Path::new(p), 0, &mut out, &mut skipped, &mut seen);
    }
    (out, skipped)
}

/// The known apps configured in `home`.
pub fn scan(home: &Path) -> Vec<Found> {
    KNOWN
        .iter()
        .filter_map(|a| {
            let (files, skipped) = app_files(home, a);
            if files.is_empty() {
                return None;
            }
            Some(Found {
                id: a.id.into(),
                name: a.name.into(),
                files: files.len(),
                bytes: files.iter().map(|f| f.2).sum(),
                skipped,
                replaces_generated: replaces_generated(a.id),
            })
        })
        .collect()
}

/// What an import did.
#[derive(Debug, Clone, Serialize, Default)]
pub struct Imported {
    pub files: usize,
    pub bytes: u64,
    pub apps_added: Vec<String>,
    pub notes: Vec<I18n>,
}

/// Import the configuration of `apps` (ids of [`KNOWN`]) from `home` into the
/// recipe, replacing what was imported before for those apps. The source
/// home path inside text files becomes the home of the recipe's first user.
pub fn import(r: &mut Recipe, catalog: &Catalog, home: &Path, apps: &[String]) -> Result<Imported, I18n> {
    let mut rep = Imported::default();
    let target_home = format!("/home/{}", r.users.first().map(|u| u.name.as_str()).unwrap_or("user"));
    let source_home = home.display().to_string();
    for id in apps {
        let app = KNOWN
            .iter()
            .find(|a| a.id == id)
            .ok_or_else(|| I18n::new(&format!("application inconnue : {id}"), &format!("unknown app: {id}")))?;
        let (files, skipped) = app_files(home, app);
        if skipped > 0 {
            rep.notes.push(I18n::new(
                &format!("{} : {skipped} fichier(s) laissé(s) de côté (privés, trop gros ou trop nombreux)", app.name),
                &format!("{}: {skipped} file(s) left aside (private, too large or too many)", app.name),
            ));
        }
        r.dotfiles.retain(|d| !app.paths.iter().any(|p| d.path == *p || d.path.starts_with(&format!("{p}/"))));
        for (rel, abs, _) in files {
            let bytes = std::fs::read(&abs)
                .map_err(|e| I18n::new(&format!("{} : {e}", abs.display()), &format!("{}: {e}", abs.display())))?;
            let executable = is_executable(&abs);
            let df = match String::from_utf8(bytes) {
                Ok(text) if !text.contains('\0') => {
                    let text = if source_home.len() > 1 { text.replace(&source_home, &target_home) } else { text };
                    DotFile { path: rel, text, base64: String::new(), executable }
                }
                Ok(text) => DotFile { path: rel, text: String::new(), base64: b64_encode(text.as_bytes()), executable },
                Err(e) => DotFile { path: rel, text: String::new(), base64: b64_encode(e.as_bytes()), executable },
            };
            rep.files += 1;
            rep.bytes += df.len() as u64;
            r.dotfiles.push(df);
        }
        if let Some(a) = app.app {
            if catalog.app(a).is_some() && !r.packages.apps.iter().any(|x| x == a) {
                r.packages.apps.push(a.to_string());
                rep.apps_added.push(a.to_string());
            }
        }
    }
    r.dotfiles.sort_by(|a, b| a.path.cmp(&b.path));
    let total: u64 = r.dotfiles.iter().map(|d| d.len() as u64).sum();
    if total > MAX_TOTAL {
        return Err(I18n::new(
            &format!("dotfiles trop volumineux ({} Mo, 16 Mo max.) : importe moins d'applications", total >> 20),
            &format!("dotfiles too large ({} MB, 16 MB max): import fewer apps", total >> 20),
        ));
    }
    Ok(rep)
}

/// Remove the imported files of an app (or under a path).
pub fn remove(r: &mut Recipe, what: &str) -> usize {
    let prefixes: Vec<String> = match KNOWN.iter().find(|a| a.id == what) {
        Some(a) => a.paths.iter().map(|p| p.to_string()).collect(),
        None => vec![what.trim_end_matches('/').to_string()],
    };
    let before = r.dotfiles.len();
    r.dotfiles.retain(|d| !prefixes.iter().any(|p| d.path == *p || d.path.starts_with(&format!("{p}/"))));
    before - r.dotfiles.len()
}

/// Which known app a dotfile belongs to.
pub fn app_of(path: &str) -> Option<&'static KnownApp> {
    KNOWN.iter().find(|a| a.paths.iter().any(|p| path == *p || path.starts_with(&format!("{p}/"))))
}

/// A dotfile path is safe: relative, inside the home, no `..`.
pub fn valid_path(p: &str) -> bool {
    !p.is_empty()
        && !p.starts_with('/')
        && !p.contains('\\')
        && !p.contains('\0')
        && p.split('/').all(|c| !c.is_empty() && c != "." && c != "..")
}

#[cfg(unix)]
fn is_executable(p: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(p).map(|m| m.permissions().mode() & 0o111 != 0).unwrap_or(false)
}
#[cfg(not(unix))]
fn is_executable(p: &Path) -> bool {
    p.extension().is_some_and(|e| e == "sh")
}

// ---------------------------------------------------------------- base64

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn b64_encode(data: &[u8]) -> String {
    let mut s = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = (b[0] as u32) << 16 | (b[1] as u32) << 8 | b[2] as u32;
        for i in 0..4 {
            if i <= chunk.len() {
                s.push(B64[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                s.push('=');
            }
        }
    }
    s
}

pub fn b64_decode(s: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(s.len() / 4 * 3);
    let mut acc = 0u32;
    let mut bits = 0;
    for c in s.bytes().filter(|c| !c.is_ascii_whitespace()) {
        if c == b'=' {
            break;
        }
        let v = B64.iter().position(|x| *x == c)? as u32;
        acc = acc << 6 | v;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
            acc &= (1 << bits) - 1;
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_round_trip() {
        for data in [&b""[..], b"f", b"fo", b"foo", b"foob", b"\x00\xff\x10binary"] {
            assert_eq!(b64_decode(&b64_encode(data)).unwrap(), data);
        }
        assert_eq!(b64_encode(b"foobar"), "Zm9vYmFy");
    }

    #[test]
    fn scan_and_import_skip_private_files() {
        let home = std::env::temp_dir().join(format!("lf-dot-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&home);
        let w = |p: &str, c: &[u8]| {
            let f = home.join(p);
            std::fs::create_dir_all(f.parent().unwrap()).unwrap();
            std::fs::write(f, c).unwrap();
        };
        w(".config/kitty/kitty.conf", format!("include {}/.config/kitty/theme.conf\n", home.display()).as_bytes());
        w(".config/kitty/theme.conf", b"background #000\n");
        w(".config/kitty/api_token", b"s3cr3t");
        w(".config/nvim/init.lua", b"vim.o.number = true\n");
        w(".config/nvim/.git/HEAD", b"ref: x");
        w(".config/fastfetch/logo.png", b"\x89PNG\r\n\x1a\n\x00\x00");
        w(".zsh_history", b"secret commands");
        let found = scan(&home);
        let ids: Vec<&str> = found.iter().map(|f| f.id.as_str()).collect();
        assert_eq!(ids, ["kitty", "fastfetch", "neovim"]);
        assert_eq!(found[0].files, 2);
        assert_eq!(found[0].skipped, 1, "the token file is never read");

        let mut r = Recipe {
            users: vec![crate::recipe::User { name: "alice".into(), ..Default::default() }],
            ..Default::default()
        };
        let c = Catalog::get();
        let rep = import(&mut r, c, &home, &["kitty".into(), "fastfetch".into(), "neovim".into()]).unwrap();
        assert_eq!(rep.files, 4);
        assert!(r.dotfiles.iter().all(|d| valid_path(&d.path) && !d.path.contains(".git")));
        let conf = r.dotfiles.iter().find(|d| d.path == ".config/kitty/kitty.conf").unwrap();
        assert_eq!(conf.text, "include /home/alice/.config/kitty/theme.conf\n", "home path rewritten");
        let logo = r.dotfiles.iter().find(|d| d.path.ends_with("logo.png")).unwrap();
        assert!(logo.text.is_empty() && b64_decode(&logo.base64).unwrap().starts_with(b"\x89PNG"));
        // Importing again replaces, never duplicates.
        import(&mut r, c, &home, &["kitty".into()]).unwrap();
        assert_eq!(r.dotfiles.len(), 4);
        assert_eq!(remove(&mut r, "kitty"), 2);
        let _ = std::fs::remove_dir_all(&home);
    }

    #[test]
    fn paths_stay_in_the_home() {
        assert!(valid_path(".config/kitty/kitty.conf"));
        for bad in ["", "/etc/passwd", "../x", ".config/../../x", "a//b", "a\\b"] {
            assert!(!valid_path(bad), "{bad}");
        }
    }
}
