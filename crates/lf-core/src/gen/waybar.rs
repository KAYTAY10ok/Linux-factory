//! Waybar: lightweight bar (pills, solid, floating or minimal style).

use super::{Ctx, Files, LF_LIB};
use crate::recipe::*;
use serde_json::{json, Value};

fn distro_glyph(d: Distro) -> &'static str {
    match d {
        Distro::Arch => "\u{f303}",
        Distro::Debian => "\u{f306}",
        Distro::Ubuntu => "\u{f31b}",
        Distro::Fedora => "\u{f30a}",
    }
}

/// Waybar module name and its configuration.
fn module(ctx: &Ctx, m: BarModule) -> (String, Value) {
    let r = ctx.recipe;
    let clock = if r.bar.clock_24h { "%H:%M" } else { "%I:%M %p" };
    let city = r.bar.weather_city.trim().replace(' ', "+");
    match m {
        BarModule::Launcher => (
            "custom/launcher".into(),
            json!({ "format": distro_glyph(ctx.distro), "on-click": ctx.comps.launcher_cmd, "tooltip": false }),
        ),
        BarModule::Workspaces => (
            "hyprland/workspaces".into(),
            json!({ "format": "{id}", "on-click": "activate", "persistent-workspaces": { "*": 5 } }),
        ),
        BarModule::WindowTitle => ("hyprland/window".into(), json!({ "max-length": 48, "separate-outputs": true })),
        BarModule::Media => (
            "mpris".into(),
            json!({
                "format": "{player_icon} {title} — {artist}",
                "format-paused": "{status_icon} {title}",
                "player-icons": { "default": "\u{f001}" },
                "status-icons": { "paused": "\u{f04c}" },
                "max-length": 42,
                "on-click": "playerctl play-pause"
            }),
        ),
        BarModule::Clock => (
            "clock".into(),
            json!({ "format": format!("{{:{clock}}}"), "tooltip-format": "<tt>{calendar}</tt>", "interval": 1 }),
        ),
        BarModule::Date => ("clock#date".into(), json!({ "format": "\u{f073}  {:%a %d %b}", "tooltip": false })),
        BarModule::Weather => (
            "custom/weather".into(),
            json!({
                "exec": format!("curl -fs 'https://wttr.in/{city}?format=%c+%t' || echo ''"),
                "interval": 900,
                "tooltip": false
            }),
        ),
        BarModule::Cpu => ("cpu".into(), json!({ "format": "\u{f2db}  {usage}%", "interval": 3 })),
        BarModule::Memory => ("memory".into(), json!({ "format": "\u{f035b}  {percentage}%", "interval": 5 })),
        BarModule::Temperature => {
            ("temperature".into(), json!({ "format": "\u{f2c9} {temperatureC}°C", "critical-threshold": 85 }))
        }
        BarModule::Disk => ("disk".into(), json!({ "format": "\u{f0a0}  {percentage_used}%", "path": "/" })),
        BarModule::Network => (
            "network".into(),
            json!({
                "format-wifi": "\u{f1eb}  {essid}",
                "format-ethernet": "\u{f0200}  {ifname}",
                "format-disconnected": "\u{f05aa}  offline",
                "tooltip-format": "{ipaddr} — {signalStrength}%",
                "on-click": format!("{} -e nmtui", ctx.comps.terminal_cmd)
            }),
        ),
        BarModule::Bluetooth => (
            "bluetooth".into(),
            json!({ "format": "\u{f293}", "format-connected": "\u{f293} {device_alias}", "format-disabled": "", "on-click": "blueman-manager" }),
        ),
        BarModule::Volume => (
            "pulseaudio".into(),
            json!({
                "format": "{icon}  {volume}%",
                "format-muted": "\u{f026}  muted",
                "format-icons": { "default": ["\u{f026}", "\u{f027}", "\u{f028}"] },
                "on-click": "pavucontrol",
                "scroll-step": 5
            }),
        ),
        BarModule::Battery => (
            "battery".into(),
            json!({
                "format": "{icon}  {capacity}%",
                "format-charging": "\u{f0e7}  {capacity}%",
                "format-icons": ["\u{f244}", "\u{f243}", "\u{f242}", "\u{f241}", "\u{f240}"],
                "states": { "warning": 25, "critical": 10 }
            }),
        ),
        BarModule::Backlight => {
            ("backlight".into(), json!({ "format": "{icon}  {percent}%", "format-icons": ["\u{f185}", "\u{f185}"] }))
        }
        BarModule::Tray => ("tray".into(), json!({ "icon-size": 16, "spacing": 8 })),
        BarModule::Notifications => (
            "custom/notifications".into(),
            json!({
                "format": "\u{f0f3}",
                "on-click": match r.desktop.notifications {
                    Notifications::Swaync => "swaync-client -t -sw",
                    Notifications::Mako => "makoctl dismiss --all",
                    Notifications::Dunst => "dunstctl history-pop",
                },
                "tooltip": false
            }),
        ),
        BarModule::KeyboardLayout => ("hyprland/language".into(), json!({ "format": "\u{f11c}  {}" })),
        BarModule::IdleInhibitor => (
            "idle_inhibitor".into(),
            json!({ "format": "{icon}", "format-icons": { "activated": "\u{f0f4}", "deactivated": "\u{f0f4}" } }),
        ),
        BarModule::Power => (
            "custom/power".into(),
            json!({ "format": "\u{f011}", "on-click": format!("{LF_LIB}/powermenu"), "tooltip": false }),
        ),
    }
}

pub fn config(ctx: &Ctx) -> String {
    let b = &ctx.recipe.bar;
    let mut root = serde_json::Map::new();
    root.insert("layer".into(), json!("top"));
    root.insert("position".into(), json!(b.position.as_str()));
    let vertical = matches!(b.position, Edge::Left | Edge::Right);
    if vertical {
        root.insert("width".into(), json!(b.height));
    } else {
        root.insert("height".into(), json!(b.height));
    }
    let gap = ctx.recipe.appearance.windows.gaps_out;
    let margin = match b.style {
        BarStyle::Floating | BarStyle::Pills | BarStyle::Islands => b.margin.max(4),
        _ => b.margin,
    };
    if margin > 0 {
        let side = if matches!(b.style, BarStyle::Floating | BarStyle::Islands) { gap.max(margin) } else { margin };
        let m = match b.position {
            Edge::Top => format!("{margin} {side} 0 {side}"),
            Edge::Bottom => format!("0 {side} {margin} {side}"),
            Edge::Left => format!("{side} 0 {side} {margin}"),
            Edge::Right => format!("{side} {margin} {side} 0"),
        };
        root.insert("margin".into(), json!(m));
    }
    root.insert("spacing".into(), json!(if b.style == BarStyle::Pills { 6 } else { 2 }));
    let names = |mods: &[BarModule]| -> Vec<String> { mods.iter().map(|m| module(ctx, *m).0).collect() };
    root.insert("modules-left".into(), json!(names(&b.left)));
    root.insert("modules-center".into(), json!(names(&b.center)));
    root.insert("modules-right".into(), json!(names(&b.right)));
    for m in b.left.iter().chain(&b.center).chain(&b.right) {
        let (name, cfg) = module(ctx, *m);
        root.insert(name, cfg);
    }
    let mut s = ctx.header("//");
    s.push_str(&serde_json::to_string_pretty(&Value::Object(root)).unwrap_or_default());
    s.push('\n');
    s
}

pub fn style(ctx: &Ctx) -> String {
    let r = ctx.recipe;
    let b = &r.bar;
    let rounding = r.appearance.windows.rounding;
    let bg = ctx.bg();
    let surface = ctx.surface();
    let pill_radius = if rounding == 0 { 0 } else { rounding.max(8).min(b.height / 2 + 2) };
    let alpha = b.opacity.clamp(0.0, 1.0);
    let (bar_bg, module_bg, bar_radius, bar_border) = match b.style {
        BarStyle::Pills => ("transparent".to_string(), surface.with_alpha(0.85).css(), 0, "none".to_string()),
        // Waybar cannot draw the frame around the screen: a solid bar instead.
        BarStyle::Solid | BarStyle::Frame => (bg.with_alpha(alpha).css(), "transparent".into(), 0, "none".to_string()),
        BarStyle::Islands => ("transparent".to_string(), "transparent".into(), 0, "none".to_string()),
        BarStyle::Floating => (
            bg.with_alpha(alpha * 0.9).css(),
            "transparent".into(),
            rounding,
            format!("{}px solid {}", r.appearance.windows.border_width.min(2), ctx.accent().with_alpha(0.35).css()),
        ),
        BarStyle::Minimal => ("transparent".into(), "transparent".into(), 0, "none".to_string()),
    };
    let module_border = if b.style == BarStyle::Minimal {
        format!("1px solid {}", ctx.fg().with_alpha(0.35).css())
    } else {
        "none".into()
    };
    // Islands: each group of modules is its own pill.
    let islands = if b.style == BarStyle::Islands {
        format!(
            ".modules-left, .modules-center, .modules-right {{\n    background: {};\n    border: 1px solid {};\n    border-radius: {}px;\n    padding: 0 6px;\n}}\n",
            bg.with_alpha(alpha).css(),
            ctx.fg().with_alpha(0.1).css(),
            rounding.min(b.height / 2)
        )
    } else {
        String::new()
    };
    format!(
        r#"/* {header} */
* {{
    font-family: "{font}", "JetBrainsMono Nerd Font", "Font Awesome 6 Free", sans-serif;
    font-size: {size}px;
    min-height: 0;
    border: none;
    border-radius: 0;
}}

window#waybar {{
    background: {bar_bg};
    color: {fg};
    border-radius: {bar_radius}px;
    border: {bar_border};
}}

tooltip {{
    background: {tooltip_bg};
    border: 1px solid {accent};
    border-radius: {pill_radius}px;
    color: {fg};
}}

.modules-left > widget > *,
.modules-center > widget > *,
.modules-right > widget > * {{
    background: {module_bg};
    border: {module_border};
    border-radius: {pill_radius}px;
    padding: 0 12px;
    margin: 4px 0;
    color: {fg};
}}

#workspaces {{ padding: 0 4px; }}
#workspaces button {{
    color: {muted};
    padding: 0 7px;
    margin: 3px 2px;
    border-radius: {pill_radius}px;
    background: transparent;
}}
#workspaces button.active {{
    color: {bg_hex};
    background: {accent};
}}
#workspaces button.urgent {{ color: {urgent}; }}
#workspaces button:hover {{ background: {hover}; }}

#custom-launcher {{ color: {accent}; font-size: {big}px; padding: 0 14px 0 12px; }}
#clock {{ color: {fg}; font-weight: bold; }}
#custom-power {{ color: {urgent}; padding: 0 14px 0 12px; }}
#mpris {{ color: {accent2}; }}
#battery.warning {{ color: {accent2}; }}
#battery.critical:not(.charging) {{ color: {urgent}; }}
#network.disconnected, #pulseaudio.muted {{ color: {muted}; }}
#tray > .needs-attention {{ background: {urgent}; }}
{islands}{texture}"#,
        header = ctx.header("").trim(),
        font = r.appearance.fonts.ui,
        size = r.appearance.fonts.ui_size + 2,
        big = r.appearance.fonts.ui_size + 6,
        fg = ctx.fg().css(),
        muted = ctx.muted().css(),
        accent = ctx.accent().css(),
        accent2 = ctx.accent2().css(),
        urgent = ctx.urgent().css(),
        bg_hex = bg.hex(),
        tooltip_bg = bg.with_alpha(0.95).css(),
        hover = ctx.accent().with_alpha(0.25).css(),
        texture = texture_css(ctx),
    )
}

/// The texture's tile, already faded and tinted: GTK draws it as it is.
fn texture_file(ctx: &Ctx) -> Option<(String, Vec<u8>)> {
    let b = &ctx.recipe.bar;
    if b.style == BarStyle::Minimal || b.texture_strength <= 0.0 {
        return None;
    }
    let png = crate::texture::baked(b.texture, b.texture_strength.clamp(0.0, 1.0), ctx.fg())?;
    Some((format!("textures/bar-{}", b.texture.file()), png))
}

/// The texture over what draws the bar's background: the bar, its islands or
/// its pills.
fn texture_css(ctx: &Ctx) -> String {
    let Some((file, _)) = texture_file(ctx) else { return String::new() };
    let target = match ctx.recipe.bar.style {
        BarStyle::Islands => ".modules-left, .modules-center, .modules-right",
        BarStyle::Pills => ".modules-left > widget > *,\n.modules-center > widget > *,\n.modules-right > widget > *",
        _ => "window#waybar",
    };
    format!("\n/* Texture: {} */\n{target} {{\n    background-image: url(\"{file}\");\n    background-repeat: repeat;\n}}\n", ctx.recipe.bar.texture)
}

pub fn generate(ctx: &Ctx, files: &mut Files) {
    files.home(".config/waybar/config.jsonc", config(ctx));
    files.home(".config/waybar/style.css", style(ctx));
    if let Some((file, png)) = texture_file(ctx) {
        files.home(&format!(".config/waybar/{file}"), png);
    }
}
