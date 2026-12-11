//! Terminal emulator, fastfetch, cava and btop theming.

use super::{Ctx, Files};
use crate::recipe::*;
use serde_json::{json, Value};
use std::fmt::Write;

pub fn generate(ctx: &Ctx, files: &mut Files) {
    match ctx.recipe.desktop.terminal {
        Terminal::Kitty => files.home(".config/kitty/kitty.conf", kitty(ctx)),
        Terminal::Alacritty => files.home(".config/alacritty/alacritty.toml", alacritty(ctx)),
        Terminal::Foot => files.home(".config/foot/foot.ini", foot(ctx)),
        Terminal::Wezterm => files.home(".config/wezterm/wezterm.lua", wezterm(ctx)),
    }
    files.home(".config/fastfetch/config.jsonc", fastfetch(ctx));
    files.home(".config/cava/config", cava(ctx));
    files.home(".config/btop/themes/linux-factory.theme", btop_theme(ctx));
    files.home(
        ".config/btop/btop.conf",
        "color_theme = \"linux-factory\"\ntheme_background = False\nrounded_corners = True\nupdate_ms = 1500\n",
    );
}

fn kitty(ctx: &Ctx) -> String {
    let a = &ctx.recipe.appearance;
    let t = &ctx.term;
    let mut s = ctx.header("#");
    let _ = writeln!(s, "font_family      {}", a.fonts.mono);
    let _ = writeln!(s, "font_size        {}", a.fonts.mono_size + 1);
    let _ = writeln!(s, "background_opacity {:.2}", a.terminal.opacity);
    s.push_str("dynamic_background_opacity yes\n");
    let _ = writeln!(s, "window_padding_width {}", a.terminal.padding);
    s.push_str("confirm_os_window_close 0\nenable_audio_bell no\ncursor_shape beam\ncursor_trail 3\ntab_bar_style powerline\nallow_remote_control yes\n\n");
    let _ = writeln!(s, "foreground {}", ctx.fg().hex());
    let _ = writeln!(s, "background {}", ctx.bg().hex());
    let _ = writeln!(s, "selection_foreground {}", ctx.bg().hex());
    let _ = writeln!(s, "selection_background {}", ctx.accent().hex());
    let _ = writeln!(s, "cursor {}", ctx.accent().hex());
    let _ = writeln!(s, "url_color {}", ctx.accent2().hex());
    let _ = writeln!(s, "active_tab_foreground {}", ctx.bg().hex());
    let _ = writeln!(s, "active_tab_background {}", ctx.accent().hex());
    let _ = writeln!(s, "inactive_tab_foreground {}", ctx.fg().hex());
    let _ = writeln!(s, "inactive_tab_background {}", ctx.surface().hex());
    for (i, c) in t.iter().enumerate() {
        let _ = writeln!(s, "color{i} {c}");
    }
    s
}

fn alacritty(ctx: &Ctx) -> String {
    let a = &ctx.recipe.appearance;
    let t = &ctx.term;
    let names = ["black", "red", "green", "yellow", "blue", "magenta", "cyan", "white"];
    let mut s = ctx.header("#");
    let _ = write!(
        s,
        "[window]\nopacity = {:.2}\npadding = {{ x = {p}, y = {p} }}\ndecorations = \"None\"\n\n[font]\nsize = {}\nnormal = {{ family = \"{}\" }}\n\n[colors.primary]\nbackground = \"{}\"\nforeground = \"{}\"\n\n[colors.cursor]\ncursor = \"{}\"\n\n[colors.normal]\n",
        a.terminal.opacity,
        a.fonts.mono_size + 1,
        a.fonts.mono,
        ctx.bg().hex(),
        ctx.fg().hex(),
        ctx.accent().hex(),
        p = a.terminal.padding
    );
    for (i, n) in names.iter().enumerate() {
        let _ = writeln!(s, "{n} = \"{}\"", t[i]);
    }
    s.push_str("\n[colors.bright]\n");
    for (i, n) in names.iter().enumerate() {
        let _ = writeln!(s, "{n} = \"{}\"", t[i + 8]);
    }
    s
}

fn foot(ctx: &Ctx) -> String {
    let a = &ctx.recipe.appearance;
    let h = |c: &str| c.trim_start_matches('#').chars().take(6).collect::<String>();
    let mut s = ctx.header("#");
    let _ = write!(
        s,
        "[main]\nfont={}:size={}\npad={p}x{p}\n\n[colors]\nalpha={:.2}\nbackground={}\nforeground={}\n",
        a.fonts.mono,
        a.fonts.mono_size + 1,
        a.terminal.opacity,
        h(&ctx.bg().hex()),
        h(&ctx.fg().hex()),
        p = a.terminal.padding
    );
    for (i, c) in ctx.term[..8].iter().enumerate() {
        let _ = writeln!(s, "regular{i}={}", h(c));
    }
    for (i, c) in ctx.term[8..16].iter().enumerate() {
        let _ = writeln!(s, "bright{i}={}", h(c));
    }
    s
}

fn wezterm(ctx: &Ctx) -> String {
    let a = &ctx.recipe.appearance;
    let list =
        |r: std::ops::Range<usize>| ctx.term[r].iter().map(|c| format!("\"{c}\"")).collect::<Vec<_>>().join(", ");
    format!(
        "{}local wezterm = require 'wezterm'\nlocal config = wezterm.config_builder()\nconfig.font = wezterm.font('{}')\nconfig.font_size = {}\nconfig.window_background_opacity = {:.2}\nconfig.window_padding = {{ left = {p}, right = {p}, top = {p}, bottom = {p} }}\nconfig.enable_tab_bar = false\nconfig.colors = {{\n  foreground = '{}',\n  background = '{}',\n  cursor_bg = '{}',\n  ansi = {{ {} }},\n  brights = {{ {} }},\n}}\nreturn config\n",
        ctx.header("--"),
        a.fonts.mono,
        a.fonts.mono_size + 1,
        a.terminal.opacity,
        ctx.fg().hex(),
        ctx.bg().hex(),
        ctx.accent().hex(),
        list(0..8),
        list(8..16),
        p = a.terminal.padding
    )
}

fn ansi(c: crate::color::Rgba) -> String {
    format!("38;2;{};{};{}", c.r, c.g, c.b)
}

fn fastfetch_logo_name(d: Distro, small: bool) -> String {
    let base = d.as_str();
    if small {
        format!("{base}_small")
    } else {
        base.to_string()
    }
}

/// Pixel letters, 5 rows high, drawn without corner-only contacts so their
/// outline stays clean.
fn glyph(c: char) -> Option<&'static str> {
    Some(match c.to_ascii_uppercase() {
        'A' => "####|#..#|####|#..#|#..#",
        'B' => "###.|#.#.|####|#..#|####",
        'C' => "####|#...|#...|#...|####",
        'D' => "###.|#.##|#..#|#.##|###.",
        'E' => "####|#...|###.|#...|####",
        'F' => "####|#...|###.|#...|#...",
        'G' => "####|#...|#.##|#..#|####",
        'H' => "#..#|#..#|####|#..#|#..#",
        'I' => "###|.#.|.#.|.#.|###",
        'J' => "..##|...#|...#|#..#|####",
        'K' => "#.##|#.#.|###.|#.#.|#.##",
        'L' => "#...|#...|#...|#...|####",
        'M' => "#####|#.#.#|#.#.#|#...#|#...#",
        'N' => "####|#..#|#..#|#..#|#..#",
        'O' | '0' => "####|#..#|#..#|#..#|####",
        'P' => "####|#..#|####|#...|#...",
        'Q' => "####|#..#|#..#|#.##|####",
        'R' => "####|#..#|####|#.##|#..#",
        'S' | '5' => "####|#...|####|...#|####",
        'T' => "#####|..#..|..#..|..#..|..#..",
        'U' => "#..#|#..#|#..#|#..#|####",
        'V' => "#..#|#..#|#..#|####|.##.",
        'W' => "#...#|#...#|#.#.#|#.#.#|#####",
        'X' => "#..#|####|.##.|####|#..#",
        'Y' => "#..#|#..#|####|.##.|.##.",
        'Z' | '2' => "####|...#|####|#...|####",
        '1' => "##.|.#.|.#.|.#.|###",
        '3' => "####|...#|.###|...#|####",
        '4' => "#..#|#..#|####|...#|...#",
        '6' => "####|#...|####|#..#|####",
        '7' => "####|...#|...#|...#|...#",
        '8' => "####|#..#|####|#..#|####",
        '9' => "####|#..#|####|...#|####",
        '-' => "...|...|###|...|...",
        '_' => "...|...|...|...|###",
        '.' => ".|.|.|.|#",
        ' ' => "..|..|..|..|..",
        _ => return None,
    })
}

/// A word in big outlined letters (box-drawing characters), for the fastfetch
/// `text` logo. Unknown characters are skipped; at most 16 letters.
pub fn outline_text(word: &str) -> String {
    const H: usize = 5;
    let mut rows: Vec<Vec<bool>> = vec![Vec::new(); H];
    for (i, g) in word.chars().filter_map(glyph).take(16).enumerate() {
        for (r, line) in g.split('|').enumerate() {
            if i > 0 {
                rows[r].push(false);
            }
            rows[r].extend(line.chars().map(|c| c == '#'));
        }
    }
    let w = rows[0].len();
    let lit =
        |x: isize, y: isize| x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < H && rows[y as usize][x as usize];
    let mut out = String::new();
    for ry in 0..=H as isize {
        let mut line = String::new();
        for cx in 0..=w as isize {
            let up = lit(cx - 1, ry - 1) != lit(cx, ry - 1);
            let down = lit(cx - 1, ry) != lit(cx, ry);
            let left = lit(cx - 1, ry - 1) != lit(cx - 1, ry);
            let right = lit(cx, ry - 1) != lit(cx, ry);
            line.push(match (up, down, left, right) {
                (false, false, false, false) => ' ',
                (true, true, false, false) | (true, false, false, false) | (false, true, false, false) => '│',
                (false, false, _, _) => '─',
                (false, true, false, true) => '╭',
                (false, true, true, false) => '╮',
                (true, false, false, true) => '╰',
                (true, false, true, false) => '╯',
                (true, true, false, true) => '├',
                (true, true, true, false) => '┤',
                (false, true, true, true) => '┬',
                (true, false, true, true) => '┴',
                (true, true, true, true) => '┼',
            });
            if cx < w as isize {
                line.push(if lit(cx, ry - 1) != lit(cx, ry) { '─' } else { ' ' });
            }
        }
        out.push_str(line.trim_end());
        out.push('\n');
    }
    out
}

pub fn fastfetch_config(ctx: &Ctx) -> Value {
    let a = &ctx.recipe.appearance;
    let accent = ansi(ctx.accent());
    let accent2 = ansi(ctx.accent2());
    let logo = match a.terminal.fastfetch_logo {
        FastfetchLogo::Distro => {
            json!({ "source": fastfetch_logo_name(ctx.distro, false), "padding": { "top": 1, "right": 3 } })
        }
        FastfetchLogo::Small => {
            json!({ "source": fastfetch_logo_name(ctx.distro, true), "padding": { "top": 1, "right": 3 } })
        }
        FastfetchLogo::Image => json!({
            "type": "kitty-direct",
            "source": ctx.fastfetch_image.clone().unwrap_or_default(),
            "width": 26,
            "height": 12,
            "padding": { "top": 1, "right": 3, "left": 1 }
        }),
        FastfetchLogo::Text => {
            let word = a.terminal.fastfetch_text.trim();
            let word = if word.is_empty() { ctx.distro.as_str() } else { word };
            let art: Vec<String> = outline_text(word).lines().map(|l| format!("$1{l}")).collect();
            json!({
                "type": "data",
                "source": art.join("\n"),
                "position": "top",
                "color": { "1": accent },
                "padding": { "top": 1, "left": 1 }
            })
        }
        FastfetchLogo::None => json!({ "type": "none" }),
    };
    let m = |t: &str, key: &str| json!({ "type": t, "key": key, "keyColor": accent });
    let modules: Vec<Value> = match a.terminal.fastfetch_style {
        FastfetchStyle::Classic => vec![
            json!("title"),
            json!("separator"),
            json!("os"),
            json!("host"),
            json!("kernel"),
            json!("uptime"),
            json!("packages"),
            json!("shell"),
            json!("display"),
            json!("wm"),
            json!("theme"),
            json!("terminal"),
            json!("cpu"),
            json!("gpu"),
            json!("memory"),
            json!("disk"),
            json!("break"),
            json!("colors"),
        ],
        FastfetchStyle::Icons => {
            let glyph = match ctx.distro {
                Distro::Arch => "\u{f303}",
                Distro::Debian => "\u{f306}",
                Distro::Ubuntu => "\u{f31b}",
                Distro::Fedora => "\u{f30a}",
            };
            vec![
                json!({ "type": "title", "format": "{user-name}@{host-name}", "color": { "user": accent, "host": accent2 } }),
                json!("break"),
                m("os", &format!("{glyph} os")),
                m("kernel", "\u{f17c} kr"),
                m("wm", "\u{f2d2} wm"),
                m("terminal", "\u{f120} tm"),
                m("packages", "\u{f187} pk"),
                m("uptime", "\u{f017} up"),
                m("cpu", "\u{f2db} cp"),
                m("gpu", "\u{f26c} gp"),
                m("memory", "\u{f035b} mm"),
                json!("break"),
                json!({ "type": "colors", "symbol": "circle" }),
            ]
        }
        FastfetchStyle::Tree => vec![
            m("os", "OS   →"),
            m("kernel", "│ ├ "),
            m("packages", "│ ├ "),
            m("shell", "│ └ "),
            json!("break"),
            m("wm", "WM   →"),
            m("theme", "│ ├ "),
            m("icons", "│ ├ "),
            m("font", "│ ├ "),
            m("terminal", "│ └ "),
            json!("break"),
            m("host", "PC   →"),
            m("cpu", "│ ├ "),
            m("gpu", "│ ├ "),
            m("memory", "│ ├ "),
            m("disk", "│ ├ "),
            m("display", "│ └ "),
        ],
        FastfetchStyle::Boxed => {
            // A box open on the right: the values are as long as they need.
            let keys = [
                ("os", "OS"),
                ("kernel", "Kernel"),
                ("uptime", "Uptime"),
                ("packages", "Packages"),
                ("shell", "Shell"),
                ("terminal", "Terminal"),
                ("wm", "WM"),
                ("cpu", "CPU"),
                ("gpu", "GPU"),
                ("memory", "Memory"),
                ("disk", "Disk"),
            ];
            let line = |corner: &str| json!({ "type": "custom", "format": format!("{corner}{}", "─".repeat(44)), "outputColor": accent });
            let mut v = vec![line("╭")];
            v.extend(keys.iter().map(|(t, k)| m(t, &format!("│ {k:<9}"))));
            v.push(line("╰"));
            v.push(json!({ "type": "colors", "symbol": "square", "paddingLeft": 2 }));
            v
        }
        FastfetchStyle::Minimal => vec![
            json!({ "type": "title", "format": "{user-name}@{host-name}" }),
            m("os", "os"),
            m("kernel", "kernel"),
            m("wm", "wm"),
            m("memory", "mem"),
            json!({ "type": "colors", "symbol": "circle" }),
        ],
    };
    let separator = match a.terminal.fastfetch_style {
        FastfetchStyle::Icons => " │ ",
        FastfetchStyle::Tree => " ",
        _ => "  ",
    };
    json!({
        "$schema": "https://github.com/fastfetch-cli/fastfetch/raw/dev/doc/json_schema.json",
        "logo": logo,
        "display": { "separator": separator, "color": { "keys": accent, "title": accent } },
        "modules": modules
    })
}

fn fastfetch(ctx: &Ctx) -> String {
    let mut s = ctx.header("//");
    s.push_str(&serde_json::to_string_pretty(&fastfetch_config(ctx)).unwrap_or_default());
    s.push('\n');
    s
}

fn cava(ctx: &Ctx) -> String {
    let mut s = ctx.header("#");
    let _ = write!(
        s,
        "[general]\nframerate = 60\nbar_width = 2\nbar_spacing = 1\n\n[input]\nmethod = pipewire\nsource = auto\n\n[output]\nmethod = noncurses\n\n[color]\ngradient = 1\ngradient_count = 3\ngradient_color_1 = '{}'\ngradient_color_2 = '{}'\ngradient_color_3 = '{}'\n\n[smoothing]\nnoise_reduction = 77\n",
        ctx.accent2().hex(),
        ctx.accent().hex(),
        ctx.fg().hex()
    );
    s
}

fn btop_theme(ctx: &Ctx) -> String {
    let (fg, muted, acc, acc2, urg, surf) = (
        ctx.fg().hex(),
        ctx.muted().hex(),
        ctx.accent().hex(),
        ctx.accent2().hex(),
        ctx.urgent().hex(),
        ctx.surface().hex(),
    );
    let mut s = ctx.header("#");
    let entries = [
        ("main_bg", String::new()),
        ("main_fg", fg.clone()),
        ("title", fg.clone()),
        ("hi_fg", acc.clone()),
        ("selected_bg", surf.clone()),
        ("selected_fg", fg.clone()),
        ("inactive_fg", muted.clone()),
        ("graph_text", muted.clone()),
        ("meter_bg", surf.clone()),
        ("proc_misc", acc2.clone()),
        ("cpu_box", acc.clone()),
        ("mem_box", acc2.clone()),
        ("net_box", acc.clone()),
        ("proc_box", acc2.clone()),
        ("div_line", muted.clone()),
        ("temp_start", acc2.clone()),
        ("temp_mid", acc.clone()),
        ("temp_end", urg.clone()),
        ("cpu_start", acc2.clone()),
        ("cpu_mid", acc.clone()),
        ("cpu_end", urg.clone()),
        ("free_start", acc2.clone()),
        ("free_mid", acc.clone()),
        ("free_end", fg.clone()),
        ("cached_start", acc2.clone()),
        ("cached_mid", acc.clone()),
        ("cached_end", fg.clone()),
        ("available_start", acc2.clone()),
        ("available_mid", acc.clone()),
        ("available_end", fg.clone()),
        ("used_start", acc.clone()),
        ("used_mid", acc2.clone()),
        ("used_end", urg.clone()),
        ("download_start", acc2.clone()),
        ("download_mid", acc.clone()),
        ("download_end", fg.clone()),
        ("upload_start", acc.clone()),
        ("upload_mid", acc2.clone()),
        ("upload_end", fg.clone()),
        ("process_start", acc2.clone()),
        ("process_mid", acc.clone()),
        ("process_end", urg),
    ];
    for (k, v) in entries {
        let _ = writeln!(s, "theme[{k}]=\"{v}\"");
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn outlined_words() {
        let art = outline_text("Arch");
        assert_eq!(art.lines().count(), 6);
        assert_eq!(art.lines().next().unwrap(), "╭───────╮ ╭───────╮ ╭───────╮ ╭─╮   ╭─╮");
        assert_eq!(art.lines().last().unwrap(), "╰─╯   ╰─╯ ╰─╯   ╰─╯ ╰───────╯ ╰─╯   ╰─╯");
        assert_eq!(outline_text("§§"), "\n\n\n\n\n\n");
    }
}
