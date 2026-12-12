//! Textures: small tiles repeated over a surface (widget cards, the bar).
//! They are drawn here, always the same, so that the installed system and the
//! editor's preview show the same pattern.

use crate::color::Rgba;
use crate::recipe::Texture;
use image::{Rgba as Px, RgbaImage};

impl Texture {
    /// Patterns drawn in white and tinted with the text color where they are
    /// used. The others (grain, paper) mix dark and light specks as they are.
    pub fn tinted(self) -> bool {
        matches!(self, Texture::Scanlines | Texture::Dots | Texture::Lines | Texture::Grid)
    }
    /// File name of the tile.
    pub fn file(self) -> String {
        format!("{}.png", self.as_str())
    }
}

/// A small fixed-seed random generator (xorshift): the tiles never change.
struct Rng(u32);
impl Rng {
    fn next(&mut self) -> f32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        (x >> 8) as f32 / (1u32 << 24) as f32
    }
}

fn speck(v: f32, dark: f32, light: f32) -> Px<u8> {
    // v in -1..1: dark specks below 0, light ones above.
    if v < 0.0 {
        Px([0, 0, 0, (v.abs().min(1.0) * dark) as u8])
    } else {
        Px([255, 255, 255, (v.min(1.0) * light) as u8])
    }
}

/// Smooth noise that repeats every `size` pixels, from a `cells`×`cells` lattice.
fn value_noise(rng: &mut Rng, size: u32, cells: u32) -> Vec<f32> {
    let lattice: Vec<f32> = (0..cells * cells).map(|_| rng.next()).collect();
    let at = |x: u32, y: u32| lattice[((y % cells) * cells + (x % cells)) as usize];
    let step = size as f32 / cells as f32;
    let smooth = |t: f32| t * t * (3.0 - 2.0 * t);
    let mut out = Vec::with_capacity((size * size) as usize);
    for y in 0..size {
        for x in 0..size {
            let (fx, fy) = (x as f32 / step, y as f32 / step);
            let (x0, y0) = (fx as u32, fy as u32);
            let (tx, ty) = (smooth(fx - x0 as f32), smooth(fy - y0 as f32));
            let top = at(x0, y0) + (at(x0 + 1, y0) - at(x0, y0)) * tx;
            let bottom = at(x0, y0 + 1) + (at(x0 + 1, y0 + 1) - at(x0, y0 + 1)) * tx;
            out.push(top + (bottom - top) * ty);
        }
    }
    out
}

/// The tile of a texture (none for `none`).
pub fn tile(t: Texture) -> Option<RgbaImage> {
    let img = match t {
        Texture::None => return None,
        // Fine film grain.
        Texture::Grain => {
            let mut rng = Rng(0x9e37_79b9);
            RgbaImage::from_fn(128, 128, |_, _| {
                let v = rng.next() * 2.0 - 1.0;
                speck(v * v.abs().sqrt(), 70.0, 55.0)
            })
        }
        // Paper: soft blotches, fibers and a little grain.
        Texture::Paper => {
            const S: u32 = 256;
            let mut rng = Rng(0x85eb_ca6b);
            let broad = value_noise(&mut rng, S, 8);
            let fine = value_noise(&mut rng, S, 32);
            let mut img = RgbaImage::from_fn(S, S, |x, y| {
                let i = (y * S + x) as usize;
                let v = (0.6 * broad[i] + 0.4 * fine[i] - 0.5) * 2.0 + (rng.next() - 0.5) * 0.35;
                speck(v, 46.0, 40.0)
            });
            for _ in 0..140 {
                let (x0, y0) = (rng.next() * S as f32, rng.next() * S as f32);
                let angle = rng.next() * std::f32::consts::TAU;
                let len = 6.0 + rng.next() * 22.0;
                let light = rng.next() > 0.5;
                for k in 0..len as u32 {
                    let x = (x0 + angle.cos() * k as f32).rem_euclid(S as f32) as u32;
                    let y = (y0 + angle.sin() * k as f32).rem_euclid(S as f32) as u32;
                    let p = img.get_pixel_mut(x, y);
                    *p = if light { Px([255, 255, 255, 42]) } else { Px([0, 0, 0, 34]) };
                }
            }
            img
        }
        // A screen's lines: one bright line, a soft one, two empty ones.
        Texture::Scanlines => RgbaImage::from_fn(4, 4, |_, y| match y {
            0 => Px([255, 255, 255, 255]),
            1 => Px([255, 255, 255, 80]),
            _ => Px([255, 255, 255, 0]),
        }),
        // Halftone dots.
        Texture::Dots => RgbaImage::from_fn(8, 8, |x, y| {
            let d = ((x as f32 + 0.5 - 4.0).powi(2) + (y as f32 + 0.5 - 4.0).powi(2)).sqrt();
            Px([255, 255, 255, ((2.0 - d).clamp(0.0, 1.0) * 255.0) as u8])
        }),
        // Diagonal hatching.
        Texture::Lines => RgbaImage::from_fn(8, 8, |x, y| {
            let a = match (x + y) % 8 {
                0 => 255,
                1 | 7 => 60,
                _ => 0,
            };
            Px([255, 255, 255, a])
        }),
        // Graph paper.
        Texture::Grid => RgbaImage::from_fn(16, 16, |x, y| {
            let a = if x == 0 && y == 0 {
                255
            } else if x == 0 || y == 0 {
                150
            } else {
                0
            };
            Px([255, 255, 255, a])
        }),
    };
    Some(img)
}

fn encode(img: &RgbaImage) -> Vec<u8> {
    let mut png = Vec::new();
    let _ = img.write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png);
    png
}

/// The tile as a PNG file.
pub fn png(t: Texture) -> Option<Vec<u8>> {
    tile(t).map(|img| encode(&img))
}

/// The tile with its strength (and its tint, for the tinted ones) baked in:
/// for Waybar, whose style sheet can neither fade nor tint an image.
pub fn baked(t: Texture, strength: f32, tint: Rgba) -> Option<Vec<u8>> {
    let mut img = tile(t)?;
    let k = strength.clamp(0.0, 1.0);
    for p in img.pixels_mut() {
        if t.tinted() {
            p.0[0] = tint.r;
            p.0[1] = tint.g;
            p.0[2] = tint.b;
        }
        p.0[3] = (p.0[3] as f32 * k).round() as u8;
    }
    Some(encode(&img))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_texture_has_a_tile() {
        assert!(png(Texture::None).is_none());
        for t in Texture::ALL.iter().filter(|t| **t != Texture::None) {
            let a = png(*t).unwrap();
            assert!(a.starts_with(b"\x89PNG"), "{t}");
            assert_eq!(a, png(*t).unwrap(), "{t} changes from one run to the next");
            let img = tile(*t).unwrap();
            assert!(img.pixels().any(|p| p.0[3] > 0), "{t} is empty");
            assert!(img.pixels().any(|p| p.0[3] < 255), "{t} is opaque");
        }
    }

    #[test]
    fn baked_tiles_fade_and_tint() {
        let tint = Rgba::parse("#ff8000").unwrap();
        let full = tile(Texture::Dots).unwrap();
        let half = image::load_from_memory(&baked(Texture::Dots, 0.5, tint).unwrap()).unwrap().to_rgba8();
        let (a, b) = (full.get_pixel(3, 3), half.get_pixel(3, 3));
        assert_eq!(b.0[3], (a.0[3] as f32 * 0.5).round() as u8);
        assert_eq!(&b.0[..3], &[0xff, 0x80, 0x00]);
        // Grain keeps its dark and light specks.
        let g = image::load_from_memory(&baked(Texture::Grain, 1.0, tint).unwrap()).unwrap().to_rgba8();
        assert!(g.pixels().any(|p| p.0[0] == 0 && p.0[3] > 0) && g.pixels().any(|p| p.0[0] == 255 && p.0[3] > 0));
    }
}
