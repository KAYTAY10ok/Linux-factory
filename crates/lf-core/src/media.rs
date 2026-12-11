//! The media library: images, GIFs and videos imported from the editor.
//!
//! A browser never gives the path of a file the user picks, so the editor
//! uploads the file and it is kept here, under a name made from its content;
//! the recipe then points at that copy like at any other file.

use std::path::{Path, PathBuf};

/// Largest file accepted (a long 4K video is bigger, but it would also weigh on the image).
pub const MAX_MEDIA: u64 = 512 << 20;

pub const IMAGE_EXTS: [&str; 5] = ["png", "jpg", "jpeg", "webp", "svg"];
pub const VIDEO_EXTS: [&str; 6] = ["mp4", "webm", "mkv", "mov", "m4v", "avi"];

#[derive(Debug, thiserror::Error)]
pub enum MediaError {
    #[error("unsupported file type `{0}`: images (PNG, JPEG, WebP, SVG), GIF or videos (MP4, WebM, MKV, MOV)")]
    Unsupported(String),
    #[error("the file does not look like a {0} file")]
    Mismatch(&'static str),
    #[error("the file is empty")]
    Empty,
    #[error("the file is larger than {} MB", MAX_MEDIA >> 20)]
    TooLarge,
    #[error("{0}: {1}")]
    Io(String, std::io::Error),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum MediaKind {
    Image,
    Gif,
    Video,
}

/// Where imported media are kept.
pub fn media_dir() -> PathBuf {
    crate::host::default_workdir().join("media")
}

fn ext_of(name: &str) -> String {
    Path::new(name).extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase()
}

/// Kind of a media file, from its name.
pub fn kind_of(name: &str) -> Option<MediaKind> {
    let e = ext_of(name);
    if e == "gif" {
        Some(MediaKind::Gif)
    } else if IMAGE_EXTS.contains(&e.as_str()) {
        Some(MediaKind::Image)
    } else if VIDEO_EXTS.contains(&e.as_str()) {
        Some(MediaKind::Video)
    } else {
        None
    }
}

/// MIME type served for a media file.
pub fn mime(name: &str) -> &'static str {
    match ext_of(name).as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "svg" => "image/svg+xml",
        "gif" => "image/gif",
        "mp4" | "m4v" => "video/mp4",
        "webm" => "video/webm",
        "mkv" => "video/x-matroska",
        "mov" => "video/quicktime",
        "avi" => "video/x-msvideo",
        _ => "application/octet-stream",
    }
}

/// Do the first bytes match the extension? Catches a renamed file early,
/// instead of a black wallpaper after the build.
fn sniff(ext: &str, b: &[u8]) -> bool {
    let at = |i: usize, s: &[u8]| b.len() >= i + s.len() && &b[i..i + s.len()] == s;
    match ext {
        "png" => at(0, b"\x89PNG"),
        "jpg" | "jpeg" => at(0, b"\xFF\xD8\xFF"),
        "webp" => at(0, b"RIFF") && at(8, b"WEBP"),
        "gif" => at(0, b"GIF87a") || at(0, b"GIF89a"),
        "svg" => {
            let head = String::from_utf8_lossy(&b[..b.len().min(1024)]).to_ascii_lowercase();
            head.contains("<svg") || head.trim_start().starts_with("<?xml")
        }
        "mp4" | "m4v" | "mov" => at(4, b"ftyp") || at(4, b"moov") || at(4, b"mdat") || at(4, b"wide") || at(4, b"free"),
        "webm" | "mkv" => at(0, b"\x1A\x45\xDF\xA3"),
        "avi" => at(0, b"RIFF") && at(8, b"AVI "),
        _ => false,
    }
}

/// 64-bit FNV-1a: names imported files after their content.
fn fnv1a(data: &[u8]) -> u64 {
    data.iter().fold(0xcbf2_9ce4_8422_2325, |h, &b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3))
}

/// A readable, safe file stem: letters, digits, `-` and `_`, at most 40.
fn clean_stem(name: &str) -> String {
    let stem = Path::new(name).file_stem().and_then(|s| s.to_str()).unwrap_or("");
    let mut out: String = stem
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c.to_ascii_lowercase() } else { '-' })
        .collect();
    while out.contains("--") {
        out = out.replace("--", "-");
    }
    let out = out.trim_matches('-');
    let out: String = out.chars().take(40).collect();
    if out.is_empty() {
        "media".into()
    } else {
        out
    }
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct Imported {
    /// Absolute path of the copy, to put in the recipe.
    pub path: String,
    pub kind: MediaKind,
    /// GIF: its first frame as a PNG, used as the still wallpaper.
    pub poster: Option<String>,
    pub size: u64,
}

/// Keep `bytes` (a file named `name`) in `dir`. Importing the same file twice
/// gives the same path.
pub fn import_bytes(dir: &Path, name: &str, bytes: &[u8]) -> Result<Imported, MediaError> {
    let ext = ext_of(name);
    let kind = kind_of(name)
        .ok_or_else(|| MediaError::Unsupported(if ext.is_empty() { name.to_string() } else { ext.clone() }))?;
    if bytes.is_empty() {
        return Err(MediaError::Empty);
    }
    if bytes.len() as u64 > MAX_MEDIA {
        return Err(MediaError::TooLarge);
    }
    if !sniff(&ext, bytes) {
        return Err(MediaError::Mismatch(match kind {
            MediaKind::Image => "picture",
            MediaKind::Gif => "GIF",
            MediaKind::Video => "video",
        }));
    }
    std::fs::create_dir_all(dir).map_err(|e| MediaError::Io(dir.display().to_string(), e))?;
    let ext = if ext == "jpeg" { "jpg".to_string() } else { ext };
    let tag = format!("-{:010x}.{ext}", fnv1a(bytes) & 0xff_ffff_ffff);
    // The same content under another name is the same media.
    let known = std::fs::read_dir(dir).ok().and_then(|it| {
        it.flatten()
            .map(|e| e.path())
            .find(|p| p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.ends_with(&tag)))
    });
    let file = known.unwrap_or_else(|| dir.join(format!("{}{tag}", clean_stem(name))));
    if !file.is_file() {
        std::fs::write(&file, bytes).map_err(|e| MediaError::Io(file.display().to_string(), e))?;
    }
    let poster = if kind == MediaKind::Gif { gif_poster(&file).ok() } else { None };
    Ok(Imported { path: file.to_string_lossy().into_owned(), kind, poster, size: bytes.len() as u64 })
}

/// First frame of a GIF, written next to it as `<name>.poster.png`.
pub fn gif_poster(gif: &Path) -> Result<String, MediaError> {
    let out = gif.with_extension("poster.png");
    if !out.is_file() {
        let bytes = std::fs::read(gif).map_err(|e| MediaError::Io(gif.display().to_string(), e))?;
        let img = image::load_from_memory_with_format(&bytes, image::ImageFormat::Gif)
            .map_err(|_| MediaError::Mismatch("GIF"))?;
        img.save_with_format(&out, image::ImageFormat::Png)
            .map_err(|e| MediaError::Io(out.display().to_string(), std::io::Error::other(e.to_string())))?;
    }
    Ok(out.to_string_lossy().into_owned())
}

/// One file of the library.
#[derive(Debug, Clone, serde::Serialize)]
pub struct MediaItem {
    pub path: String,
    pub name: String,
    pub kind: MediaKind,
    pub size: u64,
    /// Still picture standing for it (GIF first frame, video frame captured by the editor).
    pub poster: Option<String>,
}

/// The library, newest first. Posters are not listed on their own.
pub fn list(dir: &Path) -> Vec<MediaItem> {
    let Ok(entries) = std::fs::read_dir(dir) else { return vec![] };
    let mut files: Vec<(std::time::SystemTime, MediaItem)> = entries
        .flatten()
        .filter_map(|e| {
            let p = e.path();
            let name = p.file_name()?.to_str()?.to_string();
            if name.contains(".poster.") {
                return None;
            }
            let kind = kind_of(&name)?;
            let meta = e.metadata().ok()?;
            let poster =
                [p.with_extension("poster.png"), p.with_extension("poster.jpg")].into_iter().find(|q| q.is_file());
            let item = MediaItem {
                path: p.to_string_lossy().into_owned(),
                name,
                kind,
                size: meta.len(),
                poster: poster.map(|q| q.to_string_lossy().into_owned()),
            };
            Some((meta.modified().unwrap_or(std::time::UNIX_EPOCH), item))
        })
        .collect();
    files.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.name.cmp(&b.1.name)));
    files.into_iter().map(|(_, i)| i).collect()
}

/// `path`, if it is a file of the library (and not a way out of it).
pub fn in_library(dir: &Path, path: &Path) -> Option<PathBuf> {
    let root = dir.canonicalize().ok()?;
    let p = path.canonicalize().ok()?;
    (p.starts_with(&root) && p.is_file()).then_some(p)
}

/// Store a still frame of a video (captured by the editor) as its poster.
pub fn save_poster(dir: &Path, video: &Path, png: &[u8]) -> Result<String, MediaError> {
    let video = in_library(dir, video).ok_or_else(|| MediaError::Unsupported(video.display().to_string()))?;
    if !sniff("png", png) && !sniff("jpg", png) {
        return Err(MediaError::Mismatch("picture"));
    }
    let ext = if sniff("png", png) { "png" } else { "jpg" };
    let out = video.with_extension(format!("poster.{ext}"));
    std::fs::write(&out, png).map_err(|e| MediaError::Io(out.display().to_string(), e))?;
    Ok(out.to_string_lossy().into_owned())
}

/// Remove a file of the library and its poster.
pub fn remove(dir: &Path, path: &Path) -> Result<(), MediaError> {
    let p = in_library(dir, path).ok_or_else(|| MediaError::Unsupported(path.display().to_string()))?;
    for q in [p.with_extension("poster.png"), p.with_extension("poster.jpg")] {
        let _ = std::fs::remove_file(q);
    }
    std::fs::remove_file(&p).map_err(|e| MediaError::Io(p.display().to_string(), e))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("lf-media-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    fn tiny_gif() -> Vec<u8> {
        let mut out = Vec::new();
        let img = image::RgbaImage::from_pixel(2, 2, image::Rgba([200, 30, 30, 255]));
        image::DynamicImage::ImageRgba8(img)
            .write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Gif)
            .unwrap();
        out
    }

    #[test]
    fn imports_by_content_and_checks_the_type() {
        let dir = tmp("import");
        let png = b"\x89PNG\r\n\x1a\nrest".to_vec();
        let a = import_bytes(&dir, "Mon Fond (1).PNG", &png).unwrap();
        let b = import_bytes(&dir, "Mon Fond (1).PNG", &png).unwrap();
        assert_eq!(a.path, b.path, "same file, same copy");
        assert_eq!(import_bytes(&dir, "renamed.png", &png).unwrap().path, a.path, "same content, same copy");
        assert!(a.path.contains("mon-fond-1-"), "{}", a.path);
        assert_eq!(a.kind, MediaKind::Image);
        assert!(matches!(import_bytes(&dir, "x.mp4", &png), Err(MediaError::Mismatch("video"))));
        assert!(matches!(import_bytes(&dir, "x.exe", &png), Err(MediaError::Unsupported(_))));
        assert!(matches!(import_bytes(&dir, "x.png", b""), Err(MediaError::Empty)));
        let webm = b"\x1A\x45\xDF\xA3webm".to_vec();
        assert_eq!(import_bytes(&dir, "clip.webm", &webm).unwrap().kind, MediaKind::Video);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn gif_gets_a_poster_and_listing_hides_it() {
        let dir = tmp("gif");
        let g = import_bytes(&dir, "loop.gif", &tiny_gif()).unwrap();
        assert_eq!(g.kind, MediaKind::Gif);
        let poster = g.poster.expect("poster");
        assert!(std::fs::read(&poster).unwrap().starts_with(b"\x89PNG"));
        let items = list(&dir);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].poster.as_deref(), Some(poster.as_str()));
        remove(&dir, Path::new(&g.path)).unwrap();
        assert!(list(&dir).is_empty());
        assert!(!Path::new(&poster).exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn library_paths_cannot_escape() {
        let dir = tmp("escape");
        std::fs::create_dir_all(&dir).unwrap();
        let outside = std::env::temp_dir().join(format!("lf-media-outside-{}.png", std::process::id()));
        std::fs::write(&outside, b"\x89PNG").unwrap();
        assert!(in_library(&dir, &outside).is_none());
        assert!(in_library(&dir, &dir.join("../").join(outside.file_name().unwrap())).is_none());
        assert!(remove(&dir, &outside).is_err());
        let _ = std::fs::remove_file(&outside);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
