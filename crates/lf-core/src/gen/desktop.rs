//! Desktop helpers: notifications, launcher, power menu, polkit agent, GTK settings.

use super::{Ctx, Files, LF_LIB};
use crate::recipe::*;
use std::fmt::Write;

/// Hyprland-specific helpers.
pub fn generate(ctx: &Ctx, files: &mut Files) {
    let r = ctx.recipe;
    files.home(
        ".config/hypr/user.conf",
        "# Your personal Hyprland overrides (Hyprland 0.53 and 0.54). This file is never overwritten.\n",
    );
    files.home(
        ".config/hypr/user.lua",
        "-- Your personal Hyprland overrides (Hyprland 0.55 and later, Lua). This file is never overwritten.\n-- Example: hl.config({ general = { gaps_out = 20 } })\n",
    );
    match r.desktop.notifications {
        Notifications::Mako => files.home(".config/mako/config", mako(ctx)),
        Notifications::Dunst => files.home(".config/dunst/dunstrc", dunst(ctx)),
        Notifications::Swaync => files.home(".config/swaync/style.css", swaync_css(ctx)),
    }
    match r.desktop.launcher {
        Launcher::Fuzzel => files.home(".config/fuzzel/fuzzel.ini", fuzzel(ctx)),
        Launcher::Rofi => files.home(".config/rofi/config.rasi", rofi(ctx)),
        Launcher::Wofi => files.home(".config/wofi/style.css", wofi(ctx)),
    }
    files.root_exec(&format!("{LF_LIB}/powermenu"), powermenu(ctx));
    files.root_exec(&format!("{LF_LIB}/polkit-agent"), POLKIT_AGENT);
}

/// Settings shared by every graphical environment.
pub fn generate_common(ctx: &Ctx, files: &mut Files) {
    let a = &ctx.recipe.appearance;
    let ini = format!(
        "[Settings]\ngtk-theme-name={}\ngtk-icon-theme-name={}\ngtk-cursor-theme-name={}\ngtk-cursor-theme-size={}\ngtk-font-name={} {}\ngtk-application-prefer-dark-theme={}\n",
        a.icons.gtk_theme,
        a.icons.icon_theme,
        a.icons.cursor_theme,
        a.icons.cursor_size,
        a.fonts.ui,
        a.fonts.ui_size,
        if a.dark { 1 } else { 0 }
    );
    files.home(".config/gtk-3.0/settings.ini", ini.clone());
    files.home(".config/gtk-4.0/settings.ini", ini);
    files
        .home(".icons/default/index.theme", format!("[Icon Theme]\nName=Default\nInherits={}\n", a.icons.cursor_theme));
    files.root_exec(
        &format!("{LF_LIB}/apply-gtk-settings"),
        format!(
            "#!/bin/sh\n# Apply GTK/libadwaita preferences through gsettings (used by GTK4 and portals).\ncommand -v gsettings >/dev/null || exit 0\nschema=org.gnome.desktop.interface\ngsettings set $schema color-scheme '{}'\ngsettings set $schema gtk-theme '{}'\ngsettings set $schema icon-theme '{}'\ngsettings set $schema cursor-theme '{}'\ngsettings set $schema cursor-size {}\ngsettings set $schema font-name '{} {}'\n",
            if a.dark { "prefer-dark" } else { "prefer-light" },
            a.icons.gtk_theme,
            a.icons.icon_theme,
            a.icons.cursor_theme,
            a.icons.cursor_size,
            a.fonts.ui,
            a.fonts.ui_size
        ),
    );
}

const POLKIT_AGENT: &str = r#"#!/bin/sh
# Start the first polkit authentication agent found on this system.
for agent in \
    /usr/lib/hyprpolkitagent/hyprpolkitagent \
    /usr/libexec/hyprpolkitagent \
    /usr/lib/polkit-kde-authentication-agent-1 \
    /usr/libexec/polkit-kde-authentication-agent-1 \
    /usr/lib/x86_64-linux-gnu/libexec/polkit-kde-authentication-agent-1 \
    /usr/lib/aarch64-linux-gnu/libexec/polkit-kde-authentication-agent-1 \
    /usr/libexec/polkit-mate-authentication-agent-1 \
    /usr/lib/mate-polkit/polkit-mate-authentication-agent-1 \
    /usr/lib/polkit-gnome/polkit-gnome-authentication-agent-1 \
    /usr/libexec/polkit-gnome-authentication-agent-1
do
    [ -x "$agent" ] && exec "$agent"
done
command -v hyprpolkitagent >/dev/null && exec hyprpolkitagent
echo "linux-factory: no polkit agent found" >&2
"#;

fn powermenu(ctx: &Ctx) -> String {
    let dmenu = match ctx.recipe.desktop.launcher {
        Launcher::Fuzzel => "fuzzel --dmenu --lines 5 --width 22 --prompt '⏻  '",
        Launcher::Rofi => "rofi -dmenu -p '⏻'",
        Launcher::Wofi => "wofi --dmenu --prompt power",
    };
    format!(
        "#!/bin/sh\n{}choice=$(printf '%s\\n' \"  Lock\" \"  Logout\" \"  Suspend\" \"  Reboot\" \"  Shutdown\" | {dmenu})\ncase \"$choice\" in\n  *Lock) loginctl lock-session ;;\n  *Logout) {LF_LIB}/hypr-do exit ;;\n  *Suspend) systemctl suspend ;;\n  *Reboot) systemctl reboot ;;\n  *Shutdown) systemctl poweroff ;;\nesac\n",
        ctx.header("#")
    )
}

fn mako(ctx: &Ctx) -> String {
    let a = &ctx.recipe.appearance;
    format!(
        "{}font={} {}\nbackground-color={}\ntext-color={}\nborder-color={}\nborder-size={}\nborder-radius={}\nprogress-color=over {}\nwidth=360\nheight=140\nmargin={}\npadding=14\nicons=1\nmax-icon-size=48\ndefault-timeout=6000\nanchor=top-right\n\n[urgency=high]\nborder-color={}\ndefault-timeout=0\n",
        ctx.header("#"),
        a.fonts.ui,
        a.fonts.ui_size,
        ctx.bg().with_alpha(0.92).hex_alpha(),
        ctx.fg().hex(),
        ctx.accent().hex(),
        a.windows.border_width.max(1),
        a.windows.rounding,
        ctx.surface().hex(),
        a.windows.gaps_out.max(8),
        ctx.urgent().hex()
    )
}

fn dunst(ctx: &Ctx) -> String {
    let a = &ctx.recipe.appearance;
    format!(
        "{}[global]\nfont = {} {}\nwidth = 360\noffset = (16, 16)\ncorner_radius = {}\nframe_width = {}\nframe_color = \"{}\"\nseparator_color = frame\n\n[urgency_low]\nbackground = \"{bg}\"\nforeground = \"{fg}\"\n\n[urgency_normal]\nbackground = \"{bg}\"\nforeground = \"{fg}\"\n\n[urgency_critical]\nbackground = \"{bg}\"\nforeground = \"{fg}\"\nframe_color = \"{}\"\n",
        ctx.header("#"),
        a.fonts.ui,
        a.fonts.ui_size,
        a.windows.rounding,
        a.windows.border_width.max(1),
        ctx.accent().hex(),
        ctx.urgent().hex(),
        bg = ctx.bg().hex(),
        fg = ctx.fg().hex(),
    )
}

fn swaync_css(ctx: &Ctx) -> String {
    let a = &ctx.recipe.appearance;
    format!(
        "/* {} */\n* {{ font-family: \"{}\"; }}\n.notification, .control-center {{\n  background: {};\n  color: {};\n  border: {}px solid {};\n  border-radius: {}px;\n}}\n",
        ctx.header("").trim(),
        a.fonts.ui,
        ctx.bg().with_alpha(0.92).css(),
        ctx.fg().css(),
        a.windows.border_width.max(1),
        ctx.accent().css(),
        a.windows.rounding
    )
}

fn fuzzel(ctx: &Ctx) -> String {
    let a = &ctx.recipe.appearance;
    let h = |c: crate::color::Rgba, alpha: f32| {
        let c = c.with_alpha(alpha);
        format!("{:02x}{:02x}{:02x}{:02x}", c.r, c.g, c.b, c.a)
    };
    let mut s = ctx.header("#");
    let _ = write!(
        s,
        "[main]\nfont={}:size={}\nterminal={} -e\nicon-theme={}\nwidth=36\nlines=10\nhorizontal-pad=24\nvertical-pad=16\ninner-pad=10\nprompt=\"  \"\n\n[colors]\nbackground={}\ntext={}\nmatch={}\nselection={}\nselection-text={}\nselection-match={}\nborder={}\n\n[border]\nwidth={}\nradius={}\n",
        a.fonts.ui,
        a.fonts.ui_size + 2,
        ctx.comps.terminal_cmd,
        a.icons.icon_theme,
        h(ctx.bg(), 0.94),
        h(ctx.fg(), 1.0),
        h(ctx.accent(), 1.0),
        h(ctx.surface(), 1.0),
        h(ctx.fg(), 1.0),
        h(ctx.accent2(), 1.0),
        h(ctx.accent(), 1.0),
        a.windows.border_width.max(1),
        a.windows.rounding
    );
    s
}

fn rofi(ctx: &Ctx) -> String {
    let a = &ctx.recipe.appearance;
    format!(
        "/* {} */\nconfiguration {{ show-icons: true; icon-theme: \"{}\"; font: \"{} {}\"; }}\n* {{\n  bg: {};\n  fg: {};\n  accent: {};\n  surface: {};\n  background-color: transparent;\n  text-color: @fg;\n}}\nwindow {{ background-color: @bg; border: {}px; border-color: @accent; border-radius: {}px; width: 36%; padding: 16px; }}\ninputbar {{ background-color: @surface; padding: 10px; border-radius: {}px; }}\nelement {{ padding: 8px; border-radius: {}px; }}\nelement selected {{ background-color: @accent; text-color: @bg; }}\n",
        ctx.header("").trim(),
        a.icons.icon_theme,
        a.fonts.ui,
        a.fonts.ui_size + 1,
        ctx.bg().with_alpha(0.94).css(),
        ctx.fg().css(),
        ctx.accent().css(),
        ctx.surface().css(),
        a.windows.border_width.max(1),
        a.windows.rounding,
        a.windows.rounding.min(12),
        a.windows.rounding.min(10)
    )
}

fn wofi(ctx: &Ctx) -> String {
    let a = &ctx.recipe.appearance;
    format!(
        "/* {} */\nwindow {{ background-color: {}; border: {}px solid {}; border-radius: {}px; font-family: \"{}\"; }}\n#input {{ background-color: {}; color: {}; border: none; border-radius: {}px; margin: 8px; padding: 6px; }}\n#entry:selected {{ background-color: {}; }}\n#text {{ color: {}; }}\n",
        ctx.header("").trim(),
        ctx.bg().with_alpha(0.94).css(),
        a.windows.border_width.max(1),
        ctx.accent().css(),
        a.windows.rounding,
        a.fonts.ui,
        ctx.surface().css(),
        ctx.fg().css(),
        a.windows.rounding.min(10),
        ctx.accent().with_alpha(0.35).css(),
        ctx.fg().css()
    )
}
