//! Color utilities: hex parsing, HSL math, terminal palette derivation and
//! palette extraction from an image (k-means), à la pywal/matugen.

use crate::recipe::Palette;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rgba {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Rgba {
    pub const fn rgb(r: u8, g: u8, b: u8) -> Rgba {
        Rgba { r, g, b, a: 255 }
    }

    /// Parse `#rgb`, `#rrggbb` or `#rrggbbaa`.
    pub fn parse(s: &str) -> Option<Rgba> {
        let h = s.trim().strip_prefix('#')?;
        let byte = |i: usize| u8::from_str_radix(h.get(i..i + 2)?, 16).ok();
        match h.len() {
            3 => {
                let c: Vec<u8> = h.chars().map(|c| c.to_digit(16).map(|d| (d * 17) as u8)).collect::<Option<_>>()?;
                Some(Rgba::rgb(c[0], c[1], c[2]))
            }
            6 => Some(Rgba::rgb(byte(0)?, byte(2)?, byte(4)?)),
            8 => Some(Rgba { r: byte(0)?, g: byte(2)?, b: byte(4)?, a: byte(6)? }),
            _ => None,
        }
    }

    pub fn hex(&self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }
    pub fn hex_alpha(&self) -> String {
        if self.a == 255 {
            self.hex()
        } else {
            format!("#{:02x}{:02x}{:02x}{:02x}", self.r, self.g, self.b, self.a)
        }
    }
    /// `rrggbbaa` without `#` (Hyprland `rgba()` syntax).
    pub fn hypr(&self) -> String {
        format!("rgba({:02x}{:02x}{:02x}{:02x})", self.r, self.g, self.b, self.a)
    }
    /// CSS `rgba(r, g, b, a)`.
    pub fn css(&self) -> String {
        if self.a == 255 {
            self.hex()
        } else {
            format!("rgba({}, {}, {}, {:.2})", self.r, self.g, self.b, self.a as f32 / 255.0)
        }
    }
    pub fn with_alpha(&self, a: f32) -> Rgba {
        Rgba { a: (a.clamp(0.0, 1.0) * 255.0).round() as u8, ..*self }
    }

    pub fn luminance(&self) -> f32 {
        fn ch(c: u8) -> f32 {
            let c = c as f32 / 255.0;
            if c <= 0.03928 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        }
        0.2126 * ch(self.r) + 0.7152 * ch(self.g) + 0.0722 * ch(self.b)
    }

    pub fn contrast(&self, other: &Rgba) -> f32 {
        let (a, b) = (self.luminance(), other.luminance());
        let (hi, lo) = if a > b { (a, b) } else { (b, a) };
        (hi + 0.05) / (lo + 0.05)
    }

    pub fn mix(&self, other: &Rgba, t: f32) -> Rgba {
        let l = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t).round().clamp(0.0, 255.0) as u8;
        Rgba { r: l(self.r, other.r), g: l(self.g, other.g), b: l(self.b, other.b), a: l(self.a, other.a) }
    }

    pub fn to_hsl(&self) -> (f32, f32, f32) {
        let (r, g, b) = (self.r as f32 / 255.0, self.g as f32 / 255.0, self.b as f32 / 255.0);
        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let l = (max + min) / 2.0;
        if (max - min).abs() < f32::EPSILON {
            return (0.0, 0.0, l);
        }
        let d = max - min;
        let s = if l > 0.5 { d / (2.0 - max - min) } else { d / (max + min) };
        let h = if max == r {
            (g - b) / d + if g < b { 6.0 } else { 0.0 }
        } else if max == g {
            (b - r) / d + 2.0
        } else {
            (r - g) / d + 4.0
        };
        (h * 60.0, s, l)
    }

    pub fn from_hsl(h: f32, s: f32, l: f32) -> Rgba {
        let h = h.rem_euclid(360.0) / 360.0;
        let (s, l) = (s.clamp(0.0, 1.0), l.clamp(0.0, 1.0));
        if s == 0.0 {
            let v = (l * 255.0).round() as u8;
            return Rgba::rgb(v, v, v);
        }
        let q = if l < 0.5 { l * (1.0 + s) } else { l + s - l * s };
        let p = 2.0 * l - q;
        let hue = |mut t: f32| {
            if t < 0.0 {
                t += 1.0
            }
            if t > 1.0 {
                t -= 1.0
            }
            if t < 1.0 / 6.0 {
                p + (q - p) * 6.0 * t
            } else if t < 0.5 {
                q
            } else if t < 2.0 / 3.0 {
                p + (q - p) * (2.0 / 3.0 - t) * 6.0
            } else {
                p
            }
        };
        let c = |v: f32| (v * 255.0).round().clamp(0.0, 255.0) as u8;
        Rgba::rgb(c(hue(h + 1.0 / 3.0)), c(hue(h)), c(hue(h - 1.0 / 3.0)))
    }
}

/// Parse a color or fall back.
pub fn parse_or(s: &str, fallback: Rgba) -> Rgba {
    Rgba::parse(s).unwrap_or(fallback)
}

/// The 16 ANSI terminal colors for a palette: explicit ones, or derived.
pub fn terminal_colors(p: &Palette, dark: bool) -> Vec<String> {
    if p.terminal.len() == 16 && p.terminal.iter().all(|c| Rgba::parse(c).is_some()) {
        return p.terminal.clone();
    }
    let bg = parse_or(&p.background, Rgba::rgb(0x1e, 0x1e, 0x2e));
    let fg = parse_or(&p.foreground, Rgba::rgb(0xcd, 0xd6, 0xf4));
    let accent = parse_or(&p.accent, Rgba::rgb(0xcb, 0xa6, 0xf7));
    let (_, acc_s, _) = accent.to_hsl();
    // Keep hues canonical (red, green, yellow, blue, magenta, cyan) but tint them
    // toward the accent saturation so they match the theme.
    let sat = (acc_s * 0.9).clamp(0.35, 0.85);
    let (l_norm, l_bright) = if dark { (0.66, 0.76) } else { (0.40, 0.32) };
    let hues = [355.0, 120.0, 45.0, 215.0, 290.0, 180.0];
    let mut out = Vec::with_capacity(16);
    let black = if dark { bg.mix(&fg, 0.12) } else { fg };
    let white = if dark { fg.mix(&bg, 0.15) } else { bg.mix(&fg, 0.2) };
    out.push(black.hex());
    for h in hues {
        out.push(Rgba::from_hsl(h, sat, l_norm).mix(&accent, 0.12).hex());
    }
    out.push(white.hex());
    out.push(if dark { bg.mix(&fg, 0.35) } else { fg.mix(&bg, 0.35) }.hex());
    for h in hues {
        out.push(Rgba::from_hsl(h, (sat + 0.1).min(0.95), l_bright).mix(&accent, 0.08).hex());
    }
    out.push(fg.hex());
    out
}

/// Extract a UI palette from raw RGB pixels using k-means clustering.
pub fn palette_from_pixels(pixels: &[[u8; 3]], dark: bool) -> Palette {
    let k = 8usize;
    if pixels.is_empty() {
        return Palette::default();
    }
    // Deterministic init: pick pixels evenly along the luminance-sorted list.
    let mut sorted: Vec<[u8; 3]> = pixels.to_vec();
    sorted.sort_by(|a, b| lum3(a).partial_cmp(&lum3(b)).unwrap());
    let mut centers: Vec<[f32; 3]> = (0..k)
        .map(|i| {
            let p = sorted[(i * (sorted.len() - 1)) / (k - 1)];
            [p[0] as f32, p[1] as f32, p[2] as f32]
        })
        .collect();
    let mut counts = vec![0usize; k];
    for _ in 0..12 {
        let mut sums = vec![[0f32; 3]; k];
        counts = vec![0; k];
        for p in pixels {
            let pf = [p[0] as f32, p[1] as f32, p[2] as f32];
            let (best, _) = centers
                .iter()
                .enumerate()
                .map(|(i, c)| (i, dist2(&pf, c)))
                .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap())
                .unwrap();
            counts[best] += 1;
            for ch in 0..3 {
                sums[best][ch] += pf[ch];
            }
        }
        for i in 0..k {
            if counts[i] > 0 {
                for ch in 0..3 {
                    centers[i][ch] = sums[i][ch] / counts[i] as f32;
                }
            }
        }
    }
    let total = pixels.len() as f32;
    let clusters: Vec<(Rgba, f32)> = centers
        .iter()
        .zip(&counts)
        .filter(|(_, n)| **n > 0)
        .map(|(c, n)| (Rgba::rgb(c[0] as u8, c[1] as u8, c[2] as u8), *n as f32 / total))
        .collect();

    // Background: dominant dark (or light) cluster.
    let bg_src = clusters
        .iter()
        .max_by(|a, b| {
            let score = |c: &(Rgba, f32)| {
                let l = c.0.to_hsl().2;
                c.1 * if dark { 1.2 - l } else { l + 0.2 }
            };
            score(a).partial_cmp(&score(b)).unwrap()
        })
        .map(|c| c.0)
        .unwrap_or(Rgba::rgb(30, 30, 46));
    let (bh, bs, _) = bg_src.to_hsl();
    let background = if dark { Rgba::from_hsl(bh, bs.min(0.45), 0.08) } else { Rgba::from_hsl(bh, bs.min(0.3), 0.95) };
    let surface = if dark { Rgba::from_hsl(bh, bs.min(0.4), 0.16) } else { Rgba::from_hsl(bh, bs.min(0.3), 0.88) };

    // Accents: most "vivid" clusters (saturation weighted by presence), distinct hues.
    let mut vivid: Vec<(Rgba, f32)> = clusters
        .iter()
        .map(|(c, w)| {
            let (_, s, l) = c.to_hsl();
            let mid = 1.0 - (l - 0.5).abs() * 2.0;
            (*c, s * mid * (0.3 + w.sqrt()))
        })
        .collect();
    vivid.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
    let pick = |c: Rgba| {
        let (h, s, _) = c.to_hsl();
        let s = s.max(0.45);
        if dark {
            Rgba::from_hsl(h, s, 0.66)
        } else {
            Rgba::from_hsl(h, s, 0.42)
        }
    };
    let accent = vivid.first().map(|c| pick(c.0)).unwrap_or(Rgba::rgb(0xcb, 0xa6, 0xf7));
    let ah = accent.to_hsl().0;
    let accent2 = vivid
        .iter()
        .skip(1)
        .map(|c| pick(c.0))
        .find(|c| hue_dist(c.to_hsl().0, ah) > 25.0)
        .unwrap_or_else(|| Rgba::from_hsl(ah + 40.0, accent.to_hsl().1, accent.to_hsl().2));

    let foreground = if dark { Rgba::from_hsl(bh, bs.min(0.25), 0.90) } else { Rgba::from_hsl(bh, bs.min(0.25), 0.12) };
    let muted = background.mix(&foreground, 0.5);
    let urgent =
        if hue_dist(ah, 355.0) < 30.0 { Rgba::from_hsl(45.0, 0.9, 0.65) } else { Rgba::from_hsl(355.0, 0.8, 0.66) };
    Palette {
        background: background.hex(),
        surface: surface.hex(),
        foreground: foreground.hex(),
        muted: muted.hex(),
        accent: accent.hex(),
        accent2: accent2.hex(),
        urgent: urgent.hex(),
        terminal: vec![],
    }
}

fn lum3(p: &[u8; 3]) -> f32 {
    0.299 * p[0] as f32 + 0.587 * p[1] as f32 + 0.114 * p[2] as f32
}
fn dist2(a: &[f32; 3], b: &[f32; 3]) -> f32 {
    (a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)
}
fn hue_dist(a: f32, b: f32) -> f32 {
    let d = (a - b).rem_euclid(360.0);
    d.min(360.0 - d)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_and_format() {
        assert_eq!(Rgba::parse("#ff8000").unwrap(), Rgba::rgb(255, 128, 0));
        assert_eq!(Rgba::parse("#fff").unwrap(), Rgba::rgb(255, 255, 255));
        assert_eq!(Rgba::parse("#11223344").unwrap().a, 0x44);
        assert!(Rgba::parse("red").is_none());
        assert_eq!(Rgba::rgb(1, 2, 3).hypr(), "rgba(010203ff)");
    }

    #[test]
    fn hsl_roundtrip() {
        for c in [Rgba::rgb(200, 30, 60), Rgba::rgb(10, 200, 120), Rgba::rgb(90, 90, 90)] {
            let (h, s, l) = c.to_hsl();
            let back = Rgba::from_hsl(h, s, l);
            assert!((back.r as i32 - c.r as i32).abs() <= 1);
            assert!((back.g as i32 - c.g as i32).abs() <= 1);
            assert!((back.b as i32 - c.b as i32).abs() <= 1);
        }
    }

    #[test]
    fn derived_terminal_has_16_colors() {
        let t = terminal_colors(&Palette::default(), true);
        assert_eq!(t.len(), 16);
        assert!(t.iter().all(|c| Rgba::parse(c).is_some()));
    }

    #[test]
    fn red_image_gives_red_accent() {
        let mut px = vec![[20u8, 4, 5]; 600];
        px.extend(vec![[220u8, 30, 40]; 200]);
        px.extend(vec![[255u8, 120, 100]; 50]);
        let p = palette_from_pixels(&px, true);
        let (h, _, _) = Rgba::parse(&p.accent).unwrap().to_hsl();
        assert!(hue_dist(h, 0.0) < 25.0, "accent hue {h}");
        assert!(Rgba::parse(&p.background).unwrap().luminance() < 0.05);
    }
}
