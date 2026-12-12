//! Wallpapers: builtin SVGs are rasterized with resvg; user images are copied.
//! Also feeds the palette extraction ("colors from wallpaper").

use crate::catalog::Catalog;
use crate::color;
use crate::recipe::Palette;
use resvg::{tiny_skia, usvg};
use std::path::Path;

#[derive(Debug, thiserror::Error)]
pub enum WallpaperError {
    #[error("unknown builtin wallpaper `{0}`")]
    UnknownBuiltin(String),
    #[error("cannot read wallpaper `{0}`: {1}")]
    Io(String, std::io::Error),
    #[error("invalid SVG: {0}")]
    Svg(String),
    #[error("cannot decode image: {0}")]
    Image(String),
}

/// Where a wallpaper comes from.
#[derive(Debug, Clone, PartialEq)]
pub enum WallpaperRef<'a> {
    Builtin(&'a str),
    File(&'a Path),
}

impl<'a> WallpaperRef<'a> {
    pub fn parse(s: &'a str) -> WallpaperRef<'a> {
        match s.strip_prefix("builtin:") {
            Some(id) => WallpaperRef::Builtin(id),
            None => WallpaperRef::File(Path::new(s)),
        }
    }
}

/// Rasterize an SVG to `width`×`height`, scaling to cover the whole canvas.
pub fn rasterize_svg(svg: &str, width: u32, height: u32) -> Result<tiny_skia::Pixmap, WallpaperError> {
    let tree = usvg::Tree::from_str(svg, &usvg::Options::default()).map_err(|e| WallpaperError::Svg(e.to_string()))?;
    let size = tree.size();
    let scale = (width as f32 / size.width()).max(height as f32 / size.height());
    let dx = (width as f32 - size.width() * scale) / 2.0;
    let dy = (height as f32 - size.height() * scale) / 2.0;
    let mut pixmap = tiny_skia::Pixmap::new(width, height).ok_or_else(|| WallpaperError::Svg("bad size".into()))?;
    pixmap.fill(tiny_skia::Color::BLACK);
    let transform = tiny_skia::Transform::from_row(scale, 0.0, 0.0, scale, dx, dy);
    resvg::render(&tree, transform, &mut pixmap.as_mut());
    Ok(pixmap)
}

fn svg_source(r: &WallpaperRef) -> Result<Option<String>, WallpaperError> {
    match r {
        WallpaperRef::Builtin(id) => Catalog::get()
            .wallpaper_svg(id)
            .map(|s| Some(s.to_string()))
            .ok_or_else(|| WallpaperError::UnknownBuiltin(id.to_string())),
        WallpaperRef::File(p) if p.extension().is_some_and(|e| e.eq_ignore_ascii_case("svg")) => {
            std::fs::read_to_string(p).map(Some).map_err(|e| WallpaperError::Io(p.display().to_string(), e))
        }
        WallpaperRef::File(_) => Ok(None),
    }
}

/// Final wallpaper file for the image: `(bytes, extension)`.
/// SVG sources are rendered to PNG at the given resolution; raster files are copied.
pub fn wallpaper_file(source: &str, width: u32, height: u32) -> Result<(Vec<u8>, &'static str), WallpaperError> {
    let r = WallpaperRef::parse(source);
    if let Some(svg) = svg_source(&r)? {
        let pm = rasterize_svg(&svg, width, height)?;
        let png = pm.encode_png().map_err(|e| WallpaperError::Image(e.to_string()))?;
        return Ok((png, "png"));
    }
    let WallpaperRef::File(p) = r else { unreachable!() };
    let bytes = std::fs::read(p).map_err(|e| WallpaperError::Io(p.display().to_string(), e))?;
    let ext = match p.extension().and_then(|e| e.to_str()).map(|e| e.to_ascii_lowercase()).as_deref() {
        Some("jpg") | Some("jpeg") => "jpg",
        Some("webp") => "webp",
        // A still wallpaper cannot move: a GIF shows its first frame.
        Some("gif") => {
            let img = image::load_from_memory_with_format(&bytes, image::ImageFormat::Gif)
                .map_err(|e| WallpaperError::Image(e.to_string()))?;
            let mut png = Vec::new();
            img.write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
                .map_err(|e| WallpaperError::Image(e.to_string()))?;
            return Ok((png, "png"));
        }
        _ => "png",
    };
    Ok((bytes, ext))
}

/// Small RGB sample of a wallpaper, for palette extraction.
pub fn sample_pixels(source: &str) -> Result<Vec<[u8; 3]>, WallpaperError> {
    let r = WallpaperRef::parse(source);
    if let Some(svg) = svg_source(&r)? {
        let pm = rasterize_svg(&svg, 160, 90)?;
        return Ok(pm.pixels().iter().map(|p| [p.red(), p.green(), p.blue()]).collect());
    }
    let WallpaperRef::File(p) = r else { unreachable!() };
    let bytes = std::fs::read(p).map_err(|e| WallpaperError::Io(p.display().to_string(), e))?;
    let img = image::load_from_memory(&bytes).map_err(|e| WallpaperError::Image(e.to_string()))?;
    let small = img.thumbnail(160, 160).to_rgb8();
    Ok(small.pixels().map(|p| p.0).collect())
}

/// Palette generated from the wallpaper.
pub fn palette_from_wallpaper(source: &str, dark: bool) -> Result<Palette, WallpaperError> {
    Ok(color::palette_from_pixels(&sample_pixels(source)?, dark))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_builtin_wallpapers_render() {
        for w in &Catalog::get().wallpapers {
            let (png, ext) = wallpaper_file(&format!("builtin:{}", w.id), 320, 180).unwrap();
            assert_eq!(ext, "png");
            assert!(png.starts_with(b"\x89PNG"), "{} is not a PNG", w.id);
        }
    }

    #[test]
    fn crimson_palette_is_red() {
        let p = palette_from_wallpaper("builtin:crimson", true).unwrap();
        let (h, _, _) = color::Rgba::parse(&p.accent).unwrap().to_hsl();
        assert!(!(30.0..=330.0).contains(&h), "accent hue {h} is not red");
    }
}
