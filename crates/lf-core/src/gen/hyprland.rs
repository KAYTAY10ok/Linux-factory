//! Hyprland: compositor config, startup scene, lock screen and idle daemon.

use super::{sh_quote, Ctx, Files, LF_LIB};
use crate::recipe::*;
use crate::resolve::startup_app_id;
use std::fmt::Write;

pub fn generate(ctx: &Ctx, files: &mut Files) {
    files.home(".config/hypr/hyprland.conf", hyprland_conf(ctx));
    files.home_exec(".config/hypr/scene.sh", scene_script(ctx));
    match ctx.comps.lock_screen {
        LockScreen::Hyprlock => files.home(".config/hypr/hyprlock.conf", hyprlock_conf(ctx)),
        LockScreen::Swaylock => files.home(".config/swaylock/config", swaylock_conf(ctx)),
        _ => {}
    }
    if ctx.comps.idle_daemon == "hypridle" {
        files.home(".config/hypr/hypridle.conf", hypridle_conf(ctx));
    }
}

fn lock_cmd(ctx: &Ctx) -> &'static str {
    match ctx.comps.lock_screen {
        LockScreen::Hyprlock => "pidof hyprlock || hyprlock",
        LockScreen::Swaylock => "swaylock -f",
        _ => "true",
    }
}

/// Keyboard layout for Hyprland derived from the console keymap (`fr`, `de-latin1` → `de`).
pub fn kb_layout(r: &Recipe) -> String {
    if !r.keybinds.keyboard_layout.is_empty() {
        return r.keybinds.keyboard_layout.clone();
    }
    let k = r.base.keymap.split(['-', '_']).next().unwrap_or("us");
    match k {
        "uk" => "gb".into(),
        "" => "us".into(),
        other => other.to_string(),
    }
}

fn anim_block(a: &Animations) -> String {
    if !a.enabled || a.preset == AnimPreset::None {
        return "animations {\n    enabled = false\n}\n".into();
    }
    let speed = a.speed.max(0.1);
    let t = |base: f32| ((base / speed).round() as i32).clamp(1, 40);
    let (bezier, base) = match a.preset {
        AnimPreset::Smooth => ("0.16, 1, 0.3, 1", 6.0),
        AnimPreset::Snappy => ("0.05, 0.9, 0.1, 1.0", 3.0),
        AnimPreset::Bouncy => ("0.34, 1.56, 0.64, 1", 6.0),
        AnimPreset::Slide => ("0.22, 1, 0.36, 1", 5.0),
        AnimPreset::Fade => ("0.4, 0, 0.2, 1", 4.0),
        AnimPreset::None => unreachable!(),
    };
    let win_style = match (a.preset, a.window) {
        (AnimPreset::Fade, _) | (_, WindowAnim::Fade) => String::new(),
        (AnimPreset::Slide, _) | (_, WindowAnim::Slide) => ", slide".into(),
        (_, WindowAnim::Gnomed) => ", gnomed".into(),
        (_, WindowAnim::Popin) => ", popin 80%".into(),
    };
    let ws_style = match a.workspace {
        WorkspaceAnim::Slide => "slide",
        WorkspaceAnim::SlideVert => "slidevert",
        WorkspaceAnim::Fade => "fade",
        WorkspaceAnim::SlideFade => "slidefade 20%",
    };
    let mut s = String::from("animations {\n    enabled = true\n");
    let _ = writeln!(s, "    bezier = lfMain, {bezier}");
    let _ = writeln!(s, "    bezier = lfEase, 0.25, 0.1, 0.25, 1.0");
    let _ = writeln!(s, "    animation = windows, 1, {}, lfMain{win_style}", t(base));
    let _ = writeln!(s, "    animation = windowsOut, 1, {}, lfEase{win_style}", t(base * 0.8));
    let _ = writeln!(s, "    animation = border, 1, {}, lfEase", t(base * 1.6));
    let _ = writeln!(s, "    animation = borderangle, 1, {}, lfEase", t(base * 1.6));
    let _ = writeln!(s, "    animation = fade, 1, {}, lfEase", t(base * 0.9));
    let _ = writeln!(s, "    animation = layers, 1, {}, lfMain, fade", t(base * 0.8));
    let _ = writeln!(s, "    animation = workspaces, 1, {}, lfMain, {ws_style}", t(base));
    s.push_str("}\n");
    s
}

pub fn hyprland_conf(ctx: &Ctx) -> String {
    let r = ctx.recipe;
    let a = &r.appearance;
    let w = &a.windows;
    let mut s = ctx.header("#");
    s.push_str("# Target: Hyprland >= 0.48. Docs: https://wiki.hypr.land\n\n");
    s.push_str("monitor = , preferred, auto, 1\n\n");

    let m = if r.keybinds.modifier.trim().is_empty() { "SUPER" } else { r.keybinds.modifier.trim() };
    let _ = writeln!(s, "$mod = {m}");
    let _ = writeln!(s, "$terminal = {}", ctx.comps.terminal_cmd);
    let _ = writeln!(s, "$fileManager = {}", ctx.comps.file_manager_cmd);
    let _ = writeln!(s, "$menu = {}", ctx.comps.launcher_cmd);
    let _ = writeln!(s, "$browser = {}", ctx.comps.browser_cmd);
    s.push('\n');

    let _ = writeln!(s, "env = XCURSOR_THEME,{}", a.icons.cursor_theme);
    let _ = writeln!(s, "env = XCURSOR_SIZE,{}", a.icons.cursor_size);
    let _ = writeln!(s, "env = HYPRCURSOR_SIZE,{}", a.icons.cursor_size);
    s.push_str(
        "env = QT_QPA_PLATFORM,wayland;xcb\nenv = ELECTRON_OZONE_PLATFORM_HINT,auto\nenv = MOZ_ENABLE_WAYLAND,1\n",
    );
    for (k, v) in super::system::environment(ctx) {
        let _ = writeln!(s, "env = {k},{v}");
    }
    s.push('\n');

    s.push_str("# ── Autostart ──\n");
    s.push_str("exec-once = dbus-update-activation-environment --systemd WAYLAND_DISPLAY XDG_CURRENT_DESKTOP HYPRLAND_INSTANCE_SIGNATURE\n");
    let _ = writeln!(s, "exec-once = swaybg -i {} -m fill", ctx.wallpaper);
    if let Some(BarEngine::Waybar) = ctx.comps.bar_engine {
        s.push_str("exec-once = waybar\n");
    }
    if ctx.comps.quickshell {
        s.push_str("exec-once = quickshell\n");
    }
    let notif = match r.desktop.notifications {
        Notifications::Mako => "mako",
        Notifications::Swaync => "swaync",
        Notifications::Dunst => "dunst",
    };
    let _ = writeln!(s, "exec-once = {notif}");
    let _ = writeln!(s, "exec-once = {LF_LIB}/polkit-agent");
    if ctx.recipe.system.network.manager == NetManager::NetworkManager {
        s.push_str("exec-once = nm-applet --indicator\n");
    }
    s.push_str(&format!("exec-once = {LF_LIB}/apply-gtk-settings\n"));
    match ctx.comps.idle_daemon.as_str() {
        "hypridle" => s.push_str("exec-once = hypridle\n"),
        "swayidle" => {
            let idle = &r.desktop.idle;
            let _ = writeln!(
                s,
                "exec-once = swayidle -w timeout {} '{}' timeout {} 'hyprctl dispatch dpms off' resume 'hyprctl dispatch dpms on' before-sleep '{}'",
                idle.lock_after_min * 60,
                lock_cmd(ctx),
                idle.screen_off_after_min * 60,
                lock_cmd(ctx)
            );
        }
        _ => {}
    }
    if !r.startup.is_empty() {
        s.push_str("exec-once = ~/.config/hypr/scene.sh\n");
    }
    s.push('\n');

    // With a wallpaper-generated palette, borders follow the extracted accents.
    let (active_list, inactive) = if a.palette_from_wallpaper {
        (vec![ctx.palette.accent.clone(), ctx.palette.accent2.clone()], ctx.palette.surface.clone())
    } else {
        (w.border_active.clone(), w.border_inactive.clone())
    };
    let border_active = active_list.iter().map(|c| ctx.c(c).hypr()).collect::<Vec<_>>().join(" ");
    let gradient = if active_list.len() > 1 { format!(" {}deg", w.border_angle) } else { String::new() };
    let _ = write!(
        s,
        "general {{\n    gaps_in = {}\n    gaps_out = {}\n    border_size = {}\n    col.active_border = {}{}\n    col.inactive_border = {}\n    resize_on_border = true\n    allow_tearing = false\n    layout = {}\n}}\n\n",
        w.gaps_in,
        w.gaps_out,
        w.border_width,
        border_active,
        gradient,
        ctx.c(&inactive).hypr(),
        w.layout
    );

    let _ = write!(
        s,
        "decoration {{\n    rounding = {}\n    active_opacity = {:.2}\n    inactive_opacity = {:.2}\n    dim_inactive = {}\n    dim_strength = 0.15\n\n    shadow {{\n        enabled = {}\n        range = {}\n        render_power = 3\n        color = {}\n    }}\n\n    blur {{\n        enabled = {}\n        size = {}\n        passes = {}\n        new_optimizations = true\n        vibrancy = 0.17\n    }}\n}}\n\n",
        w.rounding,
        w.opacity_active,
        w.opacity_inactive,
        w.dim_inactive,
        w.shadow,
        w.shadow_range,
        ctx.bg().with_alpha(0.75).hypr(),
        w.blur,
        w.blur_size,
        w.blur_passes
    );

    s.push_str(&anim_block(&a.animations));
    s.push('\n');
    s.push_str(
        "dwindle {\n    pseudotile = true\n    preserve_split = true\n}\n\nmaster {\n    new_status = master\n}\n\n",
    );
    s.push_str("misc {\n    force_default_wallpaper = 0\n    disable_hyprland_logo = true\n    disable_splash_rendering = true\n}\n\n");
    let _ = write!(
        s,
        "input {{\n    kb_layout = {}\n    follow_mouse = 1\n    sensitivity = 0\n    touchpad {{\n        natural_scroll = true\n    }}\n}}\n\n",
        kb_layout(r)
    );
    if r.output.target == OutputTarget::Vm {
        s.push_str(
            "# Virtual machines usually lack hardware cursors.\ncursor {\n    no_hardware_cursors = true\n}\n\n",
        );
    }

    s.push_str("# ── Layer rules: blur behind bar, widgets and dock ──\n");
    if a.windows.blur {
        for ns in ["waybar", "lf-bar", "lf-widget", "lf-dock", "launcher", "notifications"] {
            let _ = writeln!(s, "layerrule = blur, {ns}");
            let _ = writeln!(s, "layerrule = ignorezero, {ns}");
        }
    }
    s.push('\n');

    s.push_str("# ── Keybindings ──\n");
    let binds: &[(&str, &str, &str)] = &[
        ("$mod", "Return", "exec, $terminal"),
        ("$mod", "Q", "killactive,"),
        ("$mod SHIFT", "E", "exit,"),
        ("$mod", "E", "exec, $fileManager"),
        ("$mod", "B", "exec, $browser"),
        ("$mod", "D", "exec, $menu"),
        ("$mod", "Space", "exec, $menu"),
        ("$mod", "V", "togglefloating,"),
        ("$mod", "F", "fullscreen,"),
        ("$mod", "P", "pseudo,"),
        ("$mod", "J", "togglesplit,"),
        ("$mod", "L", "exec, loginctl lock-session"),
        ("$mod SHIFT", "X", "exec, /usr/local/lib/linux-factory/powermenu"),
        ("", "Print", "exec, grim -g \"$(slurp)\" - | wl-copy"),
        ("$mod SHIFT", "S", "exec, grim -g \"$(slurp)\" - | wl-copy"),
        ("$mod", "left", "movefocus, l"),
        ("$mod", "right", "movefocus, r"),
        ("$mod", "up", "movefocus, u"),
        ("$mod", "down", "movefocus, d"),
        ("$mod SHIFT", "left", "movewindow, l"),
        ("$mod SHIFT", "right", "movewindow, r"),
        ("$mod SHIFT", "up", "movewindow, u"),
        ("$mod SHIFT", "down", "movewindow, d"),
        ("$mod", "mouse_down", "workspace, e+1"),
        ("$mod", "mouse_up", "workspace, e-1"),
    ];
    for (mods, key, action) in binds {
        let _ = writeln!(s, "bind = {mods}, {key}, {action}");
    }
    for i in 1..=10 {
        let key = i % 10;
        let _ = writeln!(s, "bind = $mod, {key}, workspace, {i}");
        let _ = writeln!(s, "bind = $mod SHIFT, {key}, movetoworkspace, {i}");
    }
    s.push_str("bindm = $mod, mouse:272, movewindow\nbindm = $mod, mouse:273, resizewindow\n");
    s.push_str("bindel = , XF86AudioRaiseVolume, exec, wpctl set-volume -l 1 @DEFAULT_AUDIO_SINK@ 5%+\n");
    s.push_str("bindel = , XF86AudioLowerVolume, exec, wpctl set-volume @DEFAULT_AUDIO_SINK@ 5%-\n");
    s.push_str("bindel = , XF86AudioMute, exec, wpctl set-mute @DEFAULT_AUDIO_SINK@ toggle\n");
    s.push_str("bindel = , XF86MonBrightnessUp, exec, brightnessctl s 10%+\n");
    s.push_str("bindel = , XF86MonBrightnessDown, exec, brightnessctl s 10%-\n");
    s.push_str("bindl = , XF86AudioPlay, exec, playerctl play-pause\n");
    s.push_str("bindl = , XF86AudioNext, exec, playerctl next\n");
    s.push_str("bindl = , XF86AudioPrev, exec, playerctl previous\n");
    if !r.keybinds.custom.is_empty() {
        s.push_str("\n# Custom keybindings\n");
        for k in &r.keybinds.custom {
            let _ = writeln!(s, "bind = {}, {}", k.keys.trim(), k.action.trim());
        }
    }
    s.push_str("\n# Personal overrides (kept across re-renders)\nsource = ~/.config/hypr/user.conf\n");
    s
}

/// Shell command executed for a startup-scene entry.
pub fn scene_command(ctx: &Ctx, st: &StartupApp) -> String {
    let app = startup_app_id(ctx.catalog, &st.command).and_then(|id| ctx.catalog.app(id).map(|a| (id, a)));
    let is_bare_id = app.is_some_and(|(id, _)| st.command.trim() == id);
    let inner = match app {
        Some((_, a)) if is_bare_id && a.command.is_some() && a.terminal => a.command.clone().unwrap_or_default(),
        Some((id, a)) if is_bare_id && !a.terminal => a.launch_command(id, ctx.distro),
        _ => st.command.trim().to_string(),
    };
    let terminal = st.terminal || app.is_some_and(|(_, a)| a.terminal);
    if !terminal {
        return inner;
    }
    let body = if st.keep_shell { format!("export LF_NO_FETCH=1; {inner}; exec \\$SHELL") } else { inner };
    ctx.term_exec("lf-scene", &format!("sh -c \"{body}\""))
}

pub fn scene_script(ctx: &Ctx) -> String {
    let mut s = String::from("#!/bin/sh\n");
    s.push_str(&ctx.header("#"));
    s.push_str("# Startup scene: opens apps in order so the tiling layout is reproducible.\n");
    s.push_str("sleep 1\n");
    for st in &ctx.recipe.startup {
        let mut rules = vec![format!("workspace {} silent", st.workspace.clamp(1, 10))];
        if st.placement == Placement::Float {
            rules.push("float".into());
            rules.push(format!("size {}% {}%", (st.w * 100.0).round(), (st.h * 100.0).round()));
            rules.push(format!("move {}% {}%", (st.x * 100.0).round(), (st.y * 100.0).round()));
        }
        let cmd = format!("[{}] {}", rules.join("; "), scene_command(ctx, st));
        let _ = writeln!(s, "hyprctl dispatch exec {}", sh_quote(&cmd));
        s.push_str("sleep 0.6\n");
    }
    if ctx.recipe.startup.iter().any(|st| st.workspace != 1) {
        s.push_str("hyprctl dispatch workspace 1\n");
    }
    s
}

fn hyprlock_conf(ctx: &Ctx) -> String {
    let r = ctx.recipe;
    let clock_fmt = if r.bar.clock_24h { "%H:%M" } else { "%I:%M" };
    format!(
        "{header}\ngeneral {{\n    hide_cursor = true\n}}\n\nbackground {{\n    path = {wp}\n    blur_passes = 3\n    blur_size = 8\n    brightness = 0.7\n}}\n\nlabel {{\n    text = cmd[update:1000] date +\"{clock_fmt}\"\n    color = {fg}\n    font_size = 96\n    font_family = {font}\n    position = 0, 160\n    halign = center\n    valign = center\n}}\n\nlabel {{\n    text = cmd[update:60000] date +\"%A %d %B\"\n    color = {muted}\n    font_size = 18\n    font_family = {font}\n    position = 0, 70\n    halign = center\n    valign = center\n}}\n\ninput-field {{\n    size = 280, 52\n    outline_thickness = 2\n    rounding = {round}\n    outer_color = {accent}\n    inner_color = {surface}\n    font_color = {fg}\n    check_color = {accent2}\n    fail_color = {urgent}\n    placeholder_text = <i>🔒</i>\n    fade_on_empty = false\n    position = 0, -60\n    halign = center\n    valign = center\n}}\n",
        header = ctx.header("#"),
        wp = ctx.wallpaper,
        fg = ctx.fg().hypr(),
        muted = ctx.muted().hypr(),
        accent = ctx.accent().hypr(),
        accent2 = ctx.accent2().hypr(),
        urgent = ctx.urgent().hypr(),
        surface = ctx.surface().with_alpha(0.8).hypr(),
        font = r.appearance.fonts.ui,
        round = r.appearance.windows.rounding.min(26),
    )
}

fn swaylock_conf(ctx: &Ctx) -> String {
    let h = |c: crate::color::Rgba| c.hex().trim_start_matches('#').to_string();
    format!(
        "{}image={}\nscaling=fill\ncolor={}\ninside-color={}\nring-color={}\nkey-hl-color={}\ntext-color={}\nring-wrong-color={}\nindicator-radius=90\nindicator-thickness=8\nshow-failed-attempts\nignore-empty-password\n",
        ctx.header("#"),
        ctx.wallpaper,
        h(ctx.bg()),
        h(ctx.surface()),
        h(ctx.accent()),
        h(ctx.accent2()),
        h(ctx.fg()),
        h(ctx.urgent())
    )
}

fn hypridle_conf(ctx: &Ctx) -> String {
    let idle = &ctx.recipe.desktop.idle;
    format!(
        "{}general {{\n    lock_cmd = {}\n    before_sleep_cmd = loginctl lock-session\n    after_sleep_cmd = hyprctl dispatch dpms on\n}}\n\nlistener {{\n    timeout = {}\n    on-timeout = loginctl lock-session\n}}\n\nlistener {{\n    timeout = {}\n    on-timeout = hyprctl dispatch dpms off\n    on-resume = hyprctl dispatch dpms on\n}}\n",
        ctx.header("#"),
        lock_cmd(ctx),
        idle.lock_after_min.max(1) * 60,
        idle.screen_off_after_min.max(1) * 60
    )
}
