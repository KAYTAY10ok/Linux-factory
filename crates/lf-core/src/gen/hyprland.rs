//! Hyprland: compositor config, startup scene, lock screen and idle daemon.
//!
//! Hyprland changed its configuration language: up to 0.54 it reads
//! `hyprland.conf` (hyprlang), 0.55 reads `hyprland.lua` when it exists and
//! `hyprland.conf` otherwise, and 0.57 reads only `hyprland.lua`. The
//! distributions ship all three (Ubuntu 26.04: 0.53, Debian trixie-backports:
//! 0.55, Arch, Fedora and Debian sid: 0.57), so both files are written from one
//! model ([`Model`]). Options newer than a version are left out of
//! `hyprland.conf` and guarded by a version test in `hyprland.lua`.

use super::{sh_quote, Ctx, Files, LF_LIB};
use crate::color::Rgba;
use crate::recipe::*;
use crate::resolve::{startup_app_id, Components};
use std::fmt::Write;

pub fn generate(ctx: &Ctx, files: &mut Files) {
    let m = Model::new(ctx);
    files.home(".config/hypr/hyprland.lua", m.lua(ctx));
    files.home(".config/hypr/hyprland.conf", m.hyprlang(ctx));
    files.home_exec(".config/hypr/scene.sh", scene_script(ctx));
    files.root_exec(&format!("{LF_LIB}/hypr-do"), HYPR_DO);
    files.root_exec(&format!("{LF_LIB}/hyprland-session"), HYPRLAND_SESSION);
    if ctx.recipe.appearance.background.mode == WallpaperMode::Slideshow
        && !ctx.comps.live_wallpaper
        && ctx.slides.len() > 1
    {
        files.root_exec(&format!("{LF_LIB}/wallpaper-slideshow"), slideshow_script(ctx));
    }
    match ctx.comps.lock_screen {
        LockScreen::Hyprlock => files.home(".config/hypr/hyprlock.conf", hyprlock_conf(ctx)),
        LockScreen::Swaylock => files.home(".config/swaylock/config", swaylock_conf(ctx)),
        _ => {}
    }
    if ctx.comps.idle_daemon == "hypridle" {
        files.home(".config/hypr/hypridle.conf", hypridle_conf(ctx));
    }
}

/// Hyprland actions for scripts and widgets, whatever the version.
pub const HYPR_DO: &str = r#"#!/bin/sh
# Linux Factory: a Hyprland action from a script, whatever the version.
# Hyprland 0.55 and later with a Lua configuration take Lua dispatchers
# (`hl.dsp.…`), earlier versions the classic ones.
# Usage: hypr-do dpms on|off|toggle | exit | workspace N|e+1|e-1
case "$1:$2" in
  dpms:on|dpms:off|dpms:toggle) lua="hl.dsp.dpms({ action = \"$2\" })"; legacy="dpms $2" ;;
  exit:) lua="hl.dsp.exit()"; legacy="exit" ;;
  workspace:*)
    case "$2" in
      ''|*[!0-9]*) case "$2" in e[+-][0-9]*) lua="hl.dsp.focus({ workspace = \"$2\" })" ;; *) exit 2 ;; esac ;;
      *) lua="hl.dsp.focus({ workspace = $2 })" ;;
    esac
    legacy="workspace $2" ;;
  *) echo "usage: hypr-do dpms on|off|toggle | exit | workspace N" >&2; exit 2 ;;
esac
[ "$(hyprctl dispatch "$lua" 2>/dev/null)" = ok ] && exit 0
# shellcheck disable=SC2086 # the legacy dispatcher and its argument are two words
exec hyprctl dispatch $legacy
"#;

/// The session command of display managers: `start-hyprland` (Hyprland's
/// watchdog launcher, 0.53 and later) when it exists.
pub const HYPRLAND_SESSION: &str = "#!/bin/sh\n# Linux Factory: start Hyprland through its launcher when there is one.\ncommand -v start-hyprland >/dev/null 2>&1 && exec start-hyprland \"$@\"\nexec Hyprland \"$@\"\n";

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

// ---------------------------------------------------------------- model

/// The oldest Hyprland an option, a rule or a curve works with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Since {
    /// Every supported version (0.53 and later): both files.
    All,
    /// Up to 0.54 (removed later): `hyprland.conf` only.
    Conf,
    /// 0.55 and later: `hyprland.lua` only.
    V055,
    /// 0.57 and later: `hyprland.lua`, behind a version test.
    V057,
}

#[derive(Debug, Clone)]
enum Val {
    Bool(bool),
    Int(i64),
    Float(f32),
    Str(String),
    Color(Rgba),
    /// Colors and angle of a gradient.
    Gradient(Vec<Rgba>, u32),
    Vec2(i32, i32),
}

impl Val {
    fn conf(&self) -> String {
        match self {
            Val::Bool(b) => b.to_string(),
            Val::Int(i) => i.to_string(),
            Val::Float(f) => num(*f),
            Val::Str(s) => s.clone(),
            Val::Color(c) => c.hypr(),
            Val::Gradient(cs, angle) => {
                let list = cs.iter().map(|c| c.hypr()).collect::<Vec<_>>().join(" ");
                if cs.len() > 1 {
                    format!("{list} {angle}deg")
                } else {
                    list
                }
            }
            Val::Vec2(x, y) => format!("{x} {y}"),
        }
    }
    fn lua(&self) -> String {
        match self {
            Val::Bool(b) => b.to_string(),
            Val::Int(i) => i.to_string(),
            Val::Float(f) => num(*f),
            Val::Str(s) => lua_str(s),
            Val::Color(c) => lua_str(&c.hypr()),
            Val::Gradient(cs, angle) if cs.len() > 1 => format!(
                "{{ colors = {{ {} }}, angle = {angle} }}",
                cs.iter().map(|c| lua_str(&c.hypr())).collect::<Vec<_>>().join(", ")
            ),
            Val::Gradient(cs, _) => lua_str(&cs.first().copied().unwrap_or(Rgba::rgb(128, 128, 128)).hypr()),
            Val::Vec2(x, y) => lua_str(&format!("{x} {y}")),
        }
    }
}

/// A number as Hyprland reads it: `4`, `0.92`, `0.0117`.
fn num(f: f32) -> String {
    let s = format!("{:.4}", f);
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s.is_empty() || s == "-0" {
        "0".into()
    } else {
        s.to_string()
    }
}

/// A Lua string literal.
fn lua_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\{}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[derive(Debug, Clone)]
struct CurveDef {
    name: String,
    bezier: [f32; 4],
    /// mass, stiffness, damping: `hyprland.lua` only, `bezier` elsewhere.
    spring: Option<(f32, f32, f32)>,
}

#[derive(Debug, Clone)]
struct AnimDef {
    leaf: String,
    enabled: bool,
    /// Hyprland unit: tenths of a second.
    speed: f32,
    curve: String,
    style: String,
}

#[derive(Debug, Clone)]
struct LayerRule {
    name: String,
    /// Regex of the layer namespaces.
    namespace: String,
    blur: bool,
    blur_popups: bool,
    ignore_alpha: Option<f32>,
    animation: String,
    no_anim: bool,
}

/// A Hyprland action, written in both languages.
#[derive(Debug, Clone, PartialEq)]
enum Action {
    Exec(String),
    Close,
    Exit,
    ToggleFloat,
    Fullscreen,
    Pseudo,
    ToggleSplit,
    Focus(&'static str),
    MoveWindow(&'static str),
    Workspace(String),
    MoveToWorkspace(String),
    ToggleSpecial(String),
    Drag,
    Resize,
    /// A classic dispatcher with no Lua equivalent known here: `hyprland.conf` only.
    Legacy(String),
    /// A Lua dispatcher written by hand (`hl.dsp.…`): `hyprland.lua` only.
    Lua(String),
}

impl Action {
    /// Read a classic `dispatcher, args` action (`exec, kitty`, `workspace, 3`)
    /// or a Lua one (`hl.dsp.window.close()`).
    fn parse(action: &str) -> Action {
        let a = action.trim();
        if a.starts_with("hl.") {
            return Action::Lua(a.to_string());
        }
        let (d, arg) = match a.split_once(',') {
            Some((d, arg)) => (d.trim(), arg.trim()),
            None => (a, ""),
        };
        let dir = |s: &str| match s {
            "l" | "left" => Some("left"),
            "r" | "right" => Some("right"),
            "u" | "up" | "t" | "top" => Some("up"),
            "d" | "down" | "b" | "bottom" => Some("down"),
            _ => None,
        };
        match (d, arg) {
            ("exec", cmd) if !cmd.is_empty() => Action::Exec(cmd.to_string()),
            ("killactive", "") => Action::Close,
            ("exit", "") => Action::Exit,
            ("togglefloating", "") => Action::ToggleFloat,
            ("fullscreen", "") => Action::Fullscreen,
            ("pseudo", "") => Action::Pseudo,
            ("togglesplit", "") => Action::ToggleSplit,
            ("movefocus", x) if dir(x).is_some() => Action::Focus(dir(x).unwrap_or("left")),
            ("movewindow", x) if dir(x).is_some() => Action::MoveWindow(dir(x).unwrap_or("left")),
            ("workspace", w) if workspace_ok(w) => Action::Workspace(w.to_string()),
            ("movetoworkspace", w) if workspace_ok(w) => Action::MoveToWorkspace(w.to_string()),
            ("togglespecialworkspace", n) if n.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') => {
                Action::ToggleSpecial(if n.is_empty() { "magic".into() } else { n.to_string() })
            }
            _ => Action::Legacy(a.to_string()),
        }
    }

    fn conf(&self) -> Option<String> {
        Some(match self {
            Action::Exec(c) => format!("exec, {c}"),
            Action::Close => "killactive,".into(),
            Action::Exit => "exit,".into(),
            Action::ToggleFloat => "togglefloating,".into(),
            Action::Fullscreen => "fullscreen,".into(),
            Action::Pseudo => "pseudo,".into(),
            Action::ToggleSplit => "togglesplit,".into(),
            Action::Focus(d) => format!("movefocus, {}", &d[..1]),
            Action::MoveWindow(d) => format!("movewindow, {}", &d[..1]),
            Action::Workspace(w) => format!("workspace, {w}"),
            Action::MoveToWorkspace(w) => format!("movetoworkspace, {w}"),
            Action::ToggleSpecial(n) => format!("togglespecialworkspace, {n}"),
            Action::Drag => "movewindow".into(),
            Action::Resize => "resizewindow".into(),
            Action::Legacy(a) => a.clone(),
            Action::Lua(_) => return None,
        })
    }

    fn lua(&self) -> Option<String> {
        let ws = |w: &str| if w.parse::<i64>().is_ok() { w.to_string() } else { lua_str(w) };
        Some(match self {
            Action::Exec(c) => format!("hl.dsp.exec_cmd({})", lua_str(c)),
            Action::Close => "hl.dsp.window.close()".into(),
            Action::Exit => "hl.dsp.exit()".into(),
            Action::ToggleFloat => "hl.dsp.window.float({ action = \"toggle\" })".into(),
            Action::Fullscreen => "hl.dsp.window.fullscreen()".into(),
            Action::Pseudo => "hl.dsp.window.pseudo()".into(),
            Action::ToggleSplit => "hl.dsp.layout(\"togglesplit\")".into(),
            Action::Focus(d) => format!("hl.dsp.focus({{ direction = \"{d}\" }})"),
            Action::MoveWindow(d) => format!("hl.dsp.window.move({{ direction = \"{d}\" }})"),
            Action::Workspace(w) => format!("hl.dsp.focus({{ workspace = {} }})", ws(w)),
            Action::MoveToWorkspace(w) => format!("hl.dsp.window.move({{ workspace = {} }})", ws(w)),
            Action::ToggleSpecial(n) => format!("hl.dsp.workspace.toggle_special({})", lua_str(n)),
            Action::Drag => "hl.dsp.window.drag()".into(),
            Action::Resize => "hl.dsp.window.resize()".into(),
            Action::Lua(l) => l.clone(),
            Action::Legacy(_) => return None,
        })
    }
}

/// A workspace argument: `3`, `e+1`, `e-1`, `special:name`.
fn workspace_ok(w: &str) -> bool {
    w.parse::<u32>().is_ok()
        || (w.len() > 2 && (w.starts_with("e+") || w.starts_with("e-")) && w[2..].parse::<u32>().is_ok())
        || w.strip_prefix("special:")
            .is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'))
}

/// Whether a classic custom keybinding action has a Lua equivalent (the
/// validator warns about the others: they only work up to Hyprland 0.56).
pub fn action_is_portable(action: &str) -> bool {
    !matches!(Action::parse(action), Action::Legacy(_) | Action::Lua(_))
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum BindKind {
    Normal,
    /// Mouse buttons (move, resize).
    Mouse,
    /// Works on the lock screen and repeats (volume, brightness).
    LockedRepeat,
    /// Works on the lock screen (media keys).
    Locked,
}

#[derive(Debug, Clone)]
struct Bind {
    /// Modifiers, space separated: `SUPER SHIFT`.
    mods: String,
    key: String,
    action: Action,
    kind: BindKind,
}

/// Everything `hyprland.conf` and `hyprland.lua` say.
struct Model {
    env: Vec<(String, String)>,
    autostart: Vec<String>,
    opts: Vec<(&'static str, Val, Since)>,
    curves: Vec<CurveDef>,
    anims: Vec<AnimDef>,
    layer_rules: Vec<LayerRule>,
    binds: Vec<Bind>,
}

/// Curves always defined, for the presets, the events and your own `user.conf`.
fn builtin_curves() -> Vec<CurveDef> {
    let b = |name: &str, p: [f32; 4]| CurveDef { name: name.into(), bezier: p, spring: None };
    vec![
        b("lfEase", [0.25, 0.1, 0.25, 1.0]),
        b("linear", [0.0, 0.0, 1.0, 1.0]),
        b("easeOutQuint", [0.23, 1.0, 0.32, 1.0]),
        b("easeInOutCubic", [0.65, 0.05, 0.36, 1.0]),
        b("easeOutBack", [0.34, 1.56, 0.64, 1.0]),
        b("easeOutExpo", [0.16, 1.0, 0.3, 1.0]),
        b("snappy", [0.05, 0.9, 0.1, 1.0]),
        CurveDef { name: "spring".into(), bezier: [0.34, 1.56, 0.64, 1.0], spring: Some((1.0, 200.0, 20.0)) },
    ]
}

/// Names of the curves every configuration defines (`lfMain` is the preset's).
pub fn builtin_curve_names() -> Vec<String> {
    std::iter::once("lfMain".to_string()).chain(builtin_curves().into_iter().map(|c| c.name)).collect()
}

/// The styles an animation leaf takes, for messages.
pub fn style_choices(leaf: AnimLeaf) -> &'static str {
    use AnimLeaf::*;
    match leaf {
        WindowsIn | WindowsOut | WindowsMove => "slide [top|bottom|left|right], popin [N%], gnomed",
        LayersIn | LayersOut => "slide [top|bottom|left|right], popin [N%], fade",
        Workspaces | WorkspacesIn | WorkspacesOut | SpecialWorkspace => {
            "slide, slidevert, fade, slidefade [N%], slidefadevert [N%]"
        }
        BorderAngle => "loop, once",
        _ => "—",
    }
}

/// Valid Hyprland styles of an animation leaf (empty is always valid).
pub fn style_ok(leaf: AnimLeaf, style: &str) -> bool {
    let style = style.trim();
    if style.is_empty() {
        return true;
    }
    let mut words = style.split_whitespace();
    let head = words.next().unwrap_or("");
    let rest: Vec<&str> = words.collect();
    let pct =
        |w: &[&str]| w.is_empty() || (w.len() == 1 && w[0].strip_suffix('%').is_some_and(|n| n.parse::<f32>().is_ok()));
    let side = |w: &[&str]| w.is_empty() || (w.len() == 1 && matches!(w[0], "top" | "bottom" | "left" | "right"));
    use AnimLeaf::*;
    match leaf {
        WindowsIn | WindowsOut | WindowsMove => match head {
            "slide" => side(&rest),
            "popin" => pct(&rest),
            "gnomed" => rest.is_empty(),
            _ => false,
        },
        LayersIn | LayersOut => match head {
            "slide" => side(&rest),
            "popin" => pct(&rest),
            "fade" => rest.is_empty(),
            _ => false,
        },
        Workspaces | WorkspacesIn | WorkspacesOut | SpecialWorkspace => match head {
            "slide" | "slidevert" | "fade" => rest.is_empty(),
            "slidefade" | "slidefadevert" => pct(&rest),
            _ => false,
        },
        BorderAngle => matches!(style, "loop" | "once"),
        _ => false,
    }
}

/// The keybinding modifier (`SUPER` unless the recipe says otherwise).
fn modifier(r: &Recipe) -> String {
    let m = r.keybinds.modifier.trim();
    if m.is_empty() { "SUPER" } else { m }.to_string()
}

/// The keybindings Linux Factory always sets.
fn default_binds(r: &Recipe, comps: &Components) -> Vec<Bind> {
    let m = modifier(r);
    let shift = format!("{m} SHIFT");
    let mut v = vec![];
    let mut b = |mods: &str, key: &str, action: Action, kind: BindKind| {
        v.push(Bind { mods: mods.into(), key: key.into(), action, kind })
    };
    use Action::*;
    use BindKind::*;
    b(&m, "Return", Exec(comps.terminal_cmd.clone()), Normal);
    b(&m, "Q", Close, Normal);
    b(&shift, "E", Exit, Normal);
    b(&m, "E", Exec(comps.file_manager_cmd.clone()), Normal);
    b(&m, "B", Exec(comps.browser_cmd.clone()), Normal);
    b(&m, "D", Exec(comps.launcher_cmd.clone()), Normal);
    b(&m, "Space", Exec(comps.launcher_cmd.clone()), Normal);
    b(&m, "V", ToggleFloat, Normal);
    b(&m, "F", Fullscreen, Normal);
    b(&m, "P", Pseudo, Normal);
    b(&m, "J", ToggleSplit, Normal);
    b(&m, "L", Exec("loginctl lock-session".into()), Normal);
    b(&shift, "X", Exec(format!("{LF_LIB}/powermenu")), Normal);
    b("", "Print", Exec("grim -g \"$(slurp)\" - | wl-copy".into()), Normal);
    b(&shift, "S", Exec("grim -g \"$(slurp)\" - | wl-copy".into()), Normal);
    for (key, dir) in [("left", "left"), ("right", "right"), ("up", "up"), ("down", "down")] {
        b(&m, key, Focus(dir), Normal);
        b(&shift, key, MoveWindow(dir), Normal);
    }
    b(&m, "mouse_down", Workspace("e+1".into()), Normal);
    b(&m, "mouse_up", Workspace("e-1".into()), Normal);
    for i in 1..=10 {
        let key = (i % 10).to_string();
        b(&m, &key, Workspace(i.to_string()), Normal);
        b(&shift, &key, MoveToWorkspace(i.to_string()), Normal);
    }
    b(&m, "mouse:272", Drag, Mouse);
    b(&m, "mouse:273", Resize, Mouse);
    let media: [(&str, &str, BindKind); 8] = [
        ("XF86AudioRaiseVolume", "wpctl set-volume -l 1 @DEFAULT_AUDIO_SINK@ 5%+", LockedRepeat),
        ("XF86AudioLowerVolume", "wpctl set-volume @DEFAULT_AUDIO_SINK@ 5%-", LockedRepeat),
        ("XF86AudioMute", "wpctl set-mute @DEFAULT_AUDIO_SINK@ toggle", LockedRepeat),
        ("XF86MonBrightnessUp", "brightnessctl s 10%+", LockedRepeat),
        ("XF86MonBrightnessDown", "brightnessctl s 10%-", LockedRepeat),
        ("XF86AudioPlay", "playerctl play-pause", Locked),
        ("XF86AudioNext", "playerctl next", Locked),
        ("XF86AudioPrev", "playerctl previous", Locked),
    ];
    for (key, cmd, kind) in media {
        b("", key, Exec(cmd.into()), kind);
    }
    v
}

/// The recipe's own keybindings that can be written, with their index in
/// `keybinds.custom`.
fn custom_binds(r: &Recipe) -> Vec<(usize, Bind)> {
    let m = modifier(r);
    let mut v = vec![];
    for (i, k) in r.keybinds.custom.iter().enumerate() {
        let keys = k.keys.trim().replace("$mod", &m);
        let (mods, key) = match keys.split_once(',') {
            Some((mods, key)) => (mods.trim().to_string(), key.trim().to_string()),
            None => (String::new(), keys.trim().to_string()),
        };
        if key.is_empty() || k.action.trim().is_empty() {
            continue;
        }
        v.push((i, Bind { mods, key, action: Action::parse(&k.action), kind: BindKind::Normal }));
    }
    v
}

/// One key combination, comparable: modifiers sorted with their aliases
/// merged, case ignored. `SUPER SHIFT, s` and `shift win, S` are the same.
fn combo(mods: &str, key: &str) -> String {
    let mut ms: Vec<String> = mods
        .split(|c: char| c.is_whitespace() || c == '_' || c == '+')
        .filter(|m| !m.is_empty())
        .map(|m| match m.to_ascii_uppercase().as_str() {
            "CTRL" | "CONTROL" => "CTRL".to_string(),
            "ALT" | "MOD1" => "ALT".to_string(),
            "SUPER" | "WIN" | "LOGO" | "MOD4" | "META" => "SUPER".to_string(),
            o => o.to_string(),
        })
        .collect();
    ms.sort();
    ms.dedup();
    format!("{}+{}", ms.join("+"), key.trim().to_ascii_lowercase())
}

/// What the validator reports about one of `keybinds.custom`.
#[derive(Debug, Clone, PartialEq)]
pub enum KeyNote {
    /// No key or no action: skipped.
    Empty,
    /// Takes the place of a default keybinding (its action, classic syntax).
    Replaces(String),
    /// Same keys as an earlier custom keybinding (its index): both run.
    SameKeys(usize),
    /// A classic dispatcher with no Lua equivalent: only Hyprland 0.53 and 0.54.
    ClassicOnly,
    /// A Lua dispatcher: only Hyprland 0.55 and later.
    LuaOnly,
}

/// Notes about the recipe's own keybindings, by index in `keybinds.custom`.
pub fn keybind_notes(r: &Recipe, comps: &Components) -> Vec<(usize, KeyNote)> {
    let custom = custom_binds(r);
    let defaults = default_binds(r, comps);
    let mut notes = vec![];
    for i in 0..r.keybinds.custom.len() {
        if !custom.iter().any(|(j, _)| *j == i) {
            notes.push((i, KeyNote::Empty));
        }
    }
    for (n, (i, b)) in custom.iter().enumerate() {
        let c = combo(&b.mods, &b.key);
        if let Some(d) = defaults.iter().find(|d| combo(&d.mods, &d.key) == c) {
            notes.push((*i, KeyNote::Replaces(d.action.conf().unwrap_or_default())));
        }
        if let Some((j, _)) = custom[..n].iter().find(|(_, o)| combo(&o.mods, &o.key) == c) {
            notes.push((*i, KeyNote::SameKeys(*j)));
        }
        match b.action {
            Action::Legacy(_) => notes.push((*i, KeyNote::ClassicOnly)),
            Action::Lua(_) => notes.push((*i, KeyNote::LuaOnly)),
            _ => {}
        }
    }
    notes.sort_by_key(|(i, _)| *i);
    notes
}

/// The Hyprland minor version (0.x) a distribution release installs, when
/// Linux Factory knows it: Arch and Fedora (COPR) 0.57, Debian trixie
/// (backports) 0.55, Debian sid 0.57, Ubuntu 26.04 0.53.
pub fn shipped_minor(distro: Distro, release: &str) -> Option<u32> {
    match (distro, release) {
        (Distro::Arch, _) | (Distro::Fedora, _) => Some(57),
        (Distro::Debian, "trixie") => Some(55),
        (Distro::Debian, "sid") => Some(57),
        (Distro::Ubuntu, "resolute") => Some(53),
        _ => None,
    }
}

impl Model {
    fn new(ctx: &Ctx) -> Model {
        let r = ctx.recipe;
        let a = &r.appearance;
        let w = &a.windows;
        let fx = &a.effects;
        let mut m = Model {
            env: vec![],
            autostart: vec![],
            opts: vec![],
            curves: vec![],
            anims: vec![],
            layer_rules: vec![],
            binds: vec![],
        };

        // Environment.
        for (k, v) in [
            ("XCURSOR_THEME", a.icons.cursor_theme.clone()),
            ("XCURSOR_SIZE", a.icons.cursor_size.to_string()),
            ("HYPRCURSOR_SIZE", a.icons.cursor_size.to_string()),
            ("QT_QPA_PLATFORM", "wayland;xcb".into()),
            ("ELECTRON_OZONE_PLATFORM_HINT", "auto".into()),
            ("MOZ_ENABLE_WAYLAND", "1".into()),
        ] {
            m.env.push((k.into(), v));
        }
        if ctx.comps.quickshell {
            // Quickshell's icons (dock, launcher widget, tray).
            m.env.push(("QS_ICON_THEME".into(), a.icons.icon_theme.clone()));
        }
        m.env.extend(super::system::environment(ctx));

        // Autostart.
        let auto = &mut m.autostart;
        auto.push("dbus-update-activation-environment --systemd WAYLAND_DISPLAY XDG_CURRENT_DESKTOP HYPRLAND_INSTANCE_SIGNATURE".into());
        if r.appearance.background.mode == WallpaperMode::Slideshow && !ctx.comps.live_wallpaper && ctx.slides.len() > 1
        {
            auto.push(format!("{LF_LIB}/wallpaper-slideshow"));
        } else {
            // Also under a live wallpaper: shown at once, and if Quickshell stops.
            auto.push(format!("swaybg -i {} -m fill", ctx.wallpaper));
        }
        if let Some(BarEngine::Waybar) = ctx.comps.bar_engine {
            auto.push("waybar".into());
        }
        if ctx.comps.quickshell {
            auto.push("quickshell".into());
        }
        auto.push(
            match r.desktop.notifications {
                Notifications::Mako => "mako",
                Notifications::Swaync => "swaync",
                Notifications::Dunst => "dunst",
            }
            .into(),
        );
        auto.push(format!("{LF_LIB}/polkit-agent"));
        if r.system.network.manager == NetManager::NetworkManager {
            auto.push("nm-applet --indicator".into());
        }
        auto.push(format!("{LF_LIB}/apply-gtk-settings"));
        match ctx.comps.idle_daemon.as_str() {
            "hypridle" => auto.push("hypridle".into()),
            "swayidle" => {
                let idle = &r.desktop.idle;
                auto.push(format!(
                    "swayidle -w timeout {} '{}' timeout {} '{LF_LIB}/hypr-do dpms off' resume '{LF_LIB}/hypr-do dpms on' before-sleep '{}'",
                    idle.lock_after_min * 60,
                    lock_cmd(ctx),
                    idle.screen_off_after_min * 60,
                    lock_cmd(ctx)
                ));
            }
            _ => {}
        }

        // Options. With a wallpaper-generated palette, borders follow the extracted accents.
        let (active_list, inactive) = if a.palette_from_wallpaper {
            (vec![ctx.palette.accent.clone(), ctx.palette.accent2.clone()], ctx.palette.surface.clone())
        } else {
            (w.border_active.clone(), w.border_inactive.clone())
        };
        let mut active: Vec<Rgba> = active_list.iter().map(|c| ctx.c(c)).collect();
        if active.is_empty() {
            active.push(ctx.accent());
        }
        let o = &mut m.opts;
        use Since::*;
        let mut opt = |k: &'static str, v: Val, s: Since| o.push((k, v, s));
        opt("general.gaps_in", Val::Int(w.gaps_in as i64), All);
        opt("general.gaps_out", Val::Int(w.gaps_out as i64), All);
        opt("general.border_size", Val::Int(w.border_width as i64), All);
        opt("general.col.active_border", Val::Gradient(active, w.border_angle), All);
        opt("general.col.inactive_border", Val::Color(ctx.c(&inactive)), All);
        opt("general.resize_on_border", Val::Bool(true), All);
        opt("general.allow_tearing", Val::Bool(false), All);
        opt("general.layout", Val::Str(w.layout.to_string()), All);
        opt("general.snap.enabled", Val::Bool(w.snap), All);
        opt("decoration.rounding", Val::Int(w.rounding as i64), All);
        opt("decoration.rounding_power", Val::Float(fx.rounding_power), All);
        opt("decoration.active_opacity", Val::Float(w.opacity_active), All);
        opt("decoration.inactive_opacity", Val::Float(w.opacity_inactive), All);
        opt("decoration.dim_inactive", Val::Bool(w.dim_inactive), All);
        opt("decoration.dim_strength", Val::Float(fx.dim_strength), All);
        let shadow_color =
            if fx.shadow_color.trim().is_empty() { ctx.bg().with_alpha(0.75) } else { ctx.c(&fx.shadow_color) };
        opt("decoration.shadow.enabled", Val::Bool(w.shadow), All);
        opt("decoration.shadow.range", Val::Int(w.shadow_range as i64), All);
        opt("decoration.shadow.render_power", Val::Int(fx.shadow_power as i64), All);
        opt("decoration.shadow.color", Val::Color(shadow_color), All);
        opt("decoration.shadow.offset", Val::Vec2(fx.shadow_offset[0], fx.shadow_offset[1]), All);
        opt("decoration.blur.enabled", Val::Bool(w.blur), All);
        opt("decoration.blur.size", Val::Int(w.blur_size as i64), All);
        opt("decoration.blur.passes", Val::Int(w.blur_passes as i64), All);
        opt("decoration.blur.new_optimizations", Val::Bool(true), All);
        opt("decoration.blur.noise", Val::Float(fx.blur_noise), All);
        opt("decoration.blur.contrast", Val::Float(fx.blur_contrast), All);
        opt("decoration.blur.brightness", Val::Float(fx.blur_brightness), All);
        opt("decoration.blur.vibrancy", Val::Float(fx.blur_vibrancy), All);
        opt("decoration.blur.xray", Val::Bool(fx.blur_xray), All);
        opt("decoration.blur.popups", Val::Bool(fx.blur_popups), All);
        // Inner glow: 0.55.
        if fx.glow {
            let glow =
                if fx.glow_color.trim().is_empty() { ctx.accent().with_alpha(0.55) } else { ctx.c(&fx.glow_color) };
            opt("decoration.glow.enabled", Val::Bool(true), V055);
            opt("decoration.glow.range", Val::Int(fx.glow_range as i64), V055);
            opt("decoration.glow.color", Val::Color(glow), V055);
        }
        // Blur styles, wobble and motion blur: 0.57.
        if w.blur && fx.blur_style != BlurStyle::Classic {
            let style = match fx.blur_style {
                BlurStyle::Classic => "kawase",
                other => other.as_str(),
            };
            opt("decoration.blur.variant", Val::Str(style.into()), V057);
            let (sp, it) = (fx.blur_speed, fx.blur_intensity);
            match fx.blur_style {
                BlurStyle::Aurora => {
                    opt("decoration.blur.aurora.color1", Val::Color(ctx.accent()), V057);
                    opt("decoration.blur.aurora.color2", Val::Color(ctx.accent2()), V057);
                    opt("decoration.blur.aurora.speed", Val::Float(sp), V057);
                    opt("decoration.blur.aurora.intensity", Val::Float(0.35 * it), V057);
                }
                BlurStyle::Haze => {
                    opt("decoration.blur.haze.intensity", Val::Float(0.35 * it), V057);
                    opt("decoration.blur.haze.iridescence", Val::Float((0.7 * it).min(1.0)), V057);
                }
                BlurStyle::Acrylic => {
                    opt("decoration.blur.acrylic.tint", Val::Color(ctx.surface().with_alpha(0.08 * it.min(4.0))), V057);
                    opt("decoration.blur.acrylic.refraction", Val::Float(24.0 * it), V057);
                }
                BlurStyle::Ripple => opt("decoration.blur.ripple.strength", Val::Float(30.0 * it), V057),
                BlurStyle::Water => {
                    opt("decoration.blur.water.strength", Val::Float(32.0 * it), V057);
                    opt("decoration.blur.water.speed", Val::Float(0.76 * sp), V057);
                }
                BlurStyle::Drops => opt("decoration.blur.drops.speed", Val::Float(3.0 * sp), V057),
                BlurStyle::HeatShimmer => opt("decoration.blur.heat_shimmer.speed", Val::Float(sp), V057),
                BlurStyle::FluidJar => {
                    opt("decoration.blur.fluid_jar.color", Val::Color(ctx.accent().with_alpha(0.8)), V057);
                    opt("decoration.blur.fluid_jar.speed", Val::Float(3.7 * sp), V057);
                    opt("decoration.blur.fluid_jar.turbulence", Val::Float(1.2 * it), V057);
                }
                BlurStyle::Frost | BlurStyle::Prism | BlurStyle::Classic => {}
            }
        }
        if fx.wobble {
            opt("decoration.wobble.enabled", Val::Bool(true), V057);
            opt("decoration.wobble.intensity", Val::Float(fx.wobble_intensity), V057);
        }
        if fx.motion_blur {
            opt("decoration.motion_blur.enabled", Val::Bool(true), V057);
        }
        opt("animations.enabled", Val::Bool(a.animations.enabled && a.animations.preset != AnimPreset::None), All);
        opt("dwindle.pseudotile", Val::Bool(true), Conf);
        opt("dwindle.preserve_split", Val::Bool(true), All);
        opt("master.new_status", Val::Str("master".into()), All);
        opt("misc.force_default_wallpaper", Val::Int(0), All);
        opt("misc.disable_hyprland_logo", Val::Bool(true), All);
        opt("misc.disable_splash_rendering", Val::Bool(true), All);
        opt("input.kb_layout", Val::Str(kb_layout(r)), All);
        opt("input.follow_mouse", Val::Int(1), All);
        opt("input.sensitivity", Val::Int(0), All);
        opt("input.touchpad.natural_scroll", Val::Bool(true), All);
        if r.output.target == OutputTarget::Vm {
            // Virtual machines usually lack hardware cursors.
            opt("cursor.no_hardware_cursors", Val::Bool(true), All);
        }

        m.animations(&a.animations, r);
        m.layers(ctx);
        m.binds(ctx);
        m
    }

    /// Curves and animations: the preset, then the border loop, then `events`.
    fn animations(&mut self, an: &Animations, r: &Recipe) {
        if !an.enabled || an.preset == AnimPreset::None {
            return;
        }
        let speed = an.speed.max(0.1);
        let t = |base: f32| ((base / speed) * 100.0).round() / 100.0;
        let (main, base) = match an.preset {
            AnimPreset::Smooth => ([0.16, 1.0, 0.3, 1.0], 6.0),
            AnimPreset::Snappy => ([0.05, 0.9, 0.1, 1.0], 3.0),
            AnimPreset::Bouncy => ([0.34, 1.56, 0.64, 1.0], 6.0),
            AnimPreset::Slide => ([0.22, 1.0, 0.36, 1.0], 5.0),
            AnimPreset::Fade => ([0.4, 0.0, 0.2, 1.0], 4.0),
            AnimPreset::None => return,
        };
        self.curves.push(CurveDef { name: "lfMain".into(), bezier: main, spring: None });
        self.curves.extend(builtin_curves());
        for c in &an.curves {
            if c.name.is_empty() || self.curves.iter().any(|d| d.name == c.name) {
                continue;
            }
            let spring = (c.kind == CurveKind::Spring).then_some((c.mass, c.stiffness, c.damping));
            self.curves.push(CurveDef { name: c.name.clone(), bezier: c.points, spring });
        }
        let win_style = match (an.preset, an.window) {
            (AnimPreset::Fade, _) | (_, WindowAnim::Fade) => "",
            (AnimPreset::Slide, _) | (_, WindowAnim::Slide) => "slide",
            (_, WindowAnim::Gnomed) => "gnomed",
            (_, WindowAnim::Popin) => "popin 80%",
        };
        let ws_style = match an.workspace {
            WorkspaceAnim::Slide => "slide",
            WorkspaceAnim::SlideVert => "slidevert",
            WorkspaceAnim::Fade => "fade",
            WorkspaceAnim::SlideFade => "slidefade 20%",
            WorkspaceAnim::SlideFadeVert => "slidefadevert 20%",
        };
        let layer_style = match an.layers {
            LayerAnim::Fade => "fade",
            LayerAnim::Slide => "slide",
            LayerAnim::Popin => "popin 90%",
        };
        let mut add = |leaf: &str, speed: f32, curve: &str, style: &str| {
            self.anims.push(AnimDef {
                leaf: leaf.into(),
                enabled: true,
                speed,
                curve: curve.into(),
                style: style.into(),
            })
        };
        add("windows", t(base), "lfMain", win_style);
        add("windowsOut", t(base * 0.8), "lfEase", win_style);
        add("border", t(base * 1.6), "lfEase", "");
        add("borderangle", t(base * 1.6), "lfEase", "");
        add("fade", t(base * 0.9), "lfEase", "");
        add("layers", t(base * 0.8), "lfMain", layer_style);
        add("workspaces", t(base), "lfMain", ws_style);
        let has_gradient = r.appearance.windows.border_active.len() > 1 || r.appearance.palette_from_wallpaper;
        if an.border_loop && has_gradient {
            self.set_anim(AnimDef {
                leaf: "borderangle".into(),
                enabled: true,
                speed: (an.border_loop_seconds * 10.0).clamp(1.0, 1200.0),
                curve: "linear".into(),
                style: "loop".into(),
            });
        }
        for e in &an.events {
            let curve = if e.curve.trim().is_empty() {
                "lfMain".to_string()
            } else if self.curves.iter().any(|c| c.name == e.curve.trim()) {
                e.curve.trim().to_string()
            } else {
                "lfMain".to_string()
            };
            let style = if style_ok(e.leaf, &e.style) { e.style.trim().to_string() } else { String::new() };
            self.set_anim(AnimDef {
                leaf: e.leaf.as_str().into(),
                enabled: e.enabled,
                speed: (e.duration_ms as f32 / 100.0).clamp(0.1, 100.0),
                curve,
                style,
            });
        }
    }

    fn set_anim(&mut self, a: AnimDef) {
        match self.anims.iter_mut().find(|x| x.leaf == a.leaf) {
            Some(slot) => *slot = a,
            None => self.anims.push(a),
        }
    }

    /// Blur behind the bar, the dock, the widgets, the launcher and the
    /// notifications; the bar and the dock slide in from their edge.
    fn layers(&mut self, ctx: &Ctx) {
        let r = ctx.recipe;
        let a = &r.appearance;
        let fx = &a.effects;
        let slide = a.animations.enabled && a.animations.layers == LayerAnim::Slide;
        let edge = |e: Edge| match e {
            Edge::Top => "slide top",
            Edge::Bottom => "slide bottom",
            Edge::Left => "slide left",
            Edge::Right => "slide right",
        };
        let (bar_side, dock_side) = (edge(r.bar.position), edge(r.dock.position));
        for kind in LayerKind::ALL {
            let (ns, anim) = match kind {
                LayerKind::Bar => ("^(waybar|lf-bar)$", if slide { bar_side } else { "" }),
                LayerKind::Dock => ("^(lf-dock)$", if slide { dock_side } else { "" }),
                LayerKind::Widgets => ("^(lf-widget)$", ""),
                LayerKind::Launcher => ("^(launcher|rofi|wofi)$", ""),
                LayerKind::Notifications => ("^(notifications|swaync-notification-window|swaync-control-center)$", ""),
            };
            let blur = a.windows.blur && fx.blur_layers.contains(kind);
            if !blur && anim.is_empty() {
                continue;
            }
            self.layer_rules.push(LayerRule {
                name: format!("lf-{kind}"),
                namespace: ns.into(),
                blur,
                blur_popups: blur && fx.blur_popups,
                ignore_alpha: blur.then_some(0.0),
                animation: anim.into(),
                no_anim: false,
            });
        }
        if ctx.comps.live_wallpaper {
            // The live wallpaper is there from the start, without sliding in.
            self.layer_rules.push(LayerRule {
                name: "lf-wallpaper".into(),
                namespace: "^(lf-wallpaper)$".into(),
                blur: false,
                blur_popups: false,
                ignore_alpha: None,
                animation: String::new(),
                no_anim: true,
            });
        }
    }

    fn binds(&mut self, ctx: &Ctx) {
        let custom = custom_binds(ctx.recipe);
        let taken: Vec<String> = custom.iter().map(|(_, b)| combo(&b.mods, &b.key)).collect();
        self.binds = default_binds(ctx.recipe, ctx.comps)
            .into_iter()
            .filter(|b| !taken.contains(&combo(&b.mods, &b.key)))
            .chain(custom.into_iter().map(|(_, b)| b))
            .collect();
    }

    // ------------------------------------------------------------ hyprland.conf

    fn hyprlang(&self, ctx: &Ctx) -> String {
        let r = ctx.recipe;
        let mut s = ctx.header("#");
        s.push_str(
            "# For Hyprland 0.53 and 0.54: from 0.55 on, Hyprland reads hyprland.lua (same settings) instead.\n\
             # Docs: https://wiki.hypr.land\n\n",
        );
        s.push_str("monitor = , preferred, auto, 1\n\n");
        let m = modifier(r);
        let _ = writeln!(s, "$mod = {m}\n");
        for (k, v) in &self.env {
            let _ = writeln!(s, "env = {k},{v}");
        }
        s.push_str("\n# ── Autostart ──\n");
        for c in &self.autostart {
            let _ = writeln!(s, "exec-once = {c}");
        }
        if !r.startup.is_empty() {
            s.push_str("exec-once = ~/.config/hypr/scene.sh\n");
        }
        s.push('\n');

        // Options, as nested categories.
        let opts: Vec<(&str, &Val)> =
            self.opts.iter().filter(|o| matches!(o.2, Since::All | Since::Conf)).map(|o| (o.0, &o.1)).collect();
        write_conf_tree(&mut s, &opts, "", 0);

        if !self.anims.is_empty() {
            s.push_str("animations {\n");
            for c in &self.curves {
                let p = c.bezier;
                let _ =
                    writeln!(s, "    bezier = {}, {}, {}, {}, {}", c.name, num(p[0]), num(p[1]), num(p[2]), num(p[3]));
            }
            for a in &self.anims {
                if a.enabled {
                    let style = if a.style.is_empty() { String::new() } else { format!(", {}", a.style) };
                    let _ = writeln!(s, "    animation = {}, 1, {}, {}{style}", a.leaf, num(a.speed), a.curve);
                } else {
                    let _ = writeln!(s, "    animation = {}, 0", a.leaf);
                }
            }
            s.push_str("}\n\n");
        }

        if !self.layer_rules.is_empty() {
            s.push_str("# ── Layer rules: blur and animation of the bar, widgets, dock… ──\n");
            for l in &self.layer_rules {
                let mut effects = vec![];
                if l.blur {
                    effects.push("blur on".to_string());
                }
                if l.blur_popups {
                    effects.push("blur_popups on".to_string());
                }
                if let Some(a) = l.ignore_alpha {
                    effects.push(format!("ignore_alpha {}", num(a)));
                }
                if !l.animation.is_empty() {
                    effects.push(format!("animation {}", l.animation));
                }
                if l.no_anim {
                    effects.push("no_anim on".to_string());
                }
                let _ = writeln!(s, "layerrule = {}, match:namespace {}", effects.join(", "), l.namespace);
            }
            s.push('\n');
        }

        s.push_str("gesture = 3, horizontal, workspace\n\n");
        s.push_str("# ── Keybindings ──\n");
        for b in &self.binds {
            let Some(action) = b.action.conf() else {
                let _ = writeln!(s, "# {} + {}: Lua action, Hyprland 0.55 and later only", b.mods, b.key);
                continue;
            };
            let kw = match b.kind {
                BindKind::Normal => "bind",
                BindKind::Mouse => "bindm",
                BindKind::LockedRepeat => "bindel",
                BindKind::Locked => "bindl",
            };
            let mods = b.mods.replace(&m, "$mod");
            let _ = writeln!(s, "{kw} = {mods}, {}, {action}", b.key);
        }
        s.push_str("\n# Personal overrides (kept across re-renders)\nsource = ~/.config/hypr/user.conf\n");
        s
    }

    // ------------------------------------------------------------ hyprland.lua

    fn lua(&self, ctx: &Ctx) -> String {
        let r = ctx.recipe;
        let mut s = ctx.header("--");
        s.push_str(
            "-- Hyprland 0.55 and later (Lua configuration). hyprland.conf holds the same\n\
             -- settings for earlier versions. Docs: https://wiki.hypr.land\n\n",
        );
        s.push_str(
            "-- Options of a newer Hyprland than the one running are left out.\n\
             local function hypr_at_least(major, minor)\n    \
             local a, b = string.match(hl.version(), \"^(%d+)%.(%d+)\")\n    \
             a, b = tonumber(a) or 0, tonumber(b) or 0\n    \
             return a > major or (a == major and b >= minor)\nend\n\n",
        );
        s.push_str("hl.monitor({ output = \"\", mode = \"preferred\", position = \"auto\", scale = 1 })\n\n");
        for (k, v) in &self.env {
            let _ = writeln!(s, "hl.env({}, {})", lua_str(k), lua_str(v));
        }
        s.push('\n');

        let base: Vec<(&str, &Val)> =
            self.opts.iter().filter(|o| matches!(o.2, Since::All | Since::V055)).map(|o| (o.0, &o.1)).collect();
        s.push_str("hl.config(");
        write_lua_tree(&mut s, &base, "", 0);
        s.push_str(")\n\n");
        let newer: Vec<(&str, &Val)> = self.opts.iter().filter(|o| o.2 == Since::V057).map(|o| (o.0, &o.1)).collect();
        if !newer.is_empty() {
            s.push_str("-- Blur styles, wobbly windows and motion blur: Hyprland 0.57.\nif hypr_at_least(0, 57) then\n    hl.config(");
            write_lua_tree(&mut s, &newer, "", 1);
            s.push_str(")\nend\n\n");
        }

        if !self.anims.is_empty() {
            s.push_str("-- ── Animations ──\n");
            for c in &self.curves {
                match c.spring {
                    Some((mass, stiffness, damping)) => {
                        let _ = writeln!(
                            s,
                            "hl.curve({}, {{ type = \"spring\", mass = {}, stiffness = {}, dampening = {} }})",
                            lua_str(&c.name),
                            num(mass),
                            num(stiffness),
                            num(damping)
                        );
                    }
                    None => {
                        let p = c.bezier;
                        let _ = writeln!(
                            s,
                            "hl.curve({}, {{ type = \"bezier\", points = {{ {{{}, {}}}, {{{}, {}}} }} }})",
                            lua_str(&c.name),
                            num(p[0]),
                            num(p[1]),
                            num(p[2]),
                            num(p[3])
                        );
                    }
                }
            }
            for a in &self.anims {
                if !a.enabled {
                    let _ = writeln!(s, "hl.animation({{ leaf = {}, enabled = false }})", lua_str(&a.leaf));
                    continue;
                }
                let kind = if self.curves.iter().any(|c| c.name == a.curve && c.spring.is_some()) {
                    "spring"
                } else {
                    "bezier"
                };
                let style = if a.style.is_empty() { String::new() } else { format!(", style = {}", lua_str(&a.style)) };
                let _ = writeln!(
                    s,
                    "hl.animation({{ leaf = {}, enabled = true, speed = {}, {kind} = {}{style} }})",
                    lua_str(&a.leaf),
                    num(a.speed),
                    lua_str(&a.curve)
                );
            }
            s.push('\n');
        }

        if !self.layer_rules.is_empty() {
            s.push_str("-- ── Layer rules: blur and animation of the bar, widgets, dock… ──\n");
            for l in &self.layer_rules {
                let mut fields = vec![
                    format!("name = {}", lua_str(&l.name)),
                    format!("match = {{ namespace = {} }}", lua_str(&l.namespace)),
                ];
                if l.blur {
                    fields.push("blur = true".into());
                }
                if l.blur_popups {
                    fields.push("blur_popups = true".into());
                }
                if let Some(a) = l.ignore_alpha {
                    fields.push(format!("ignore_alpha = {}", num(a)));
                }
                if !l.animation.is_empty() {
                    fields.push(format!("animation = {}", lua_str(&l.animation)));
                }
                if l.no_anim {
                    fields.push("no_anim = true".into());
                }
                let _ = writeln!(s, "hl.layer_rule({{ {} }})", fields.join(", "));
            }
            s.push('\n');
        }

        s.push_str("hl.gesture({ fingers = 3, direction = \"horizontal\", action = \"workspace\" })\n\n");
        s.push_str("-- ── Keybindings ──\n");
        for b in &self.binds {
            let keys = lua_keys(&b.mods, &b.key);
            let Some(dsp) = b.action.lua() else {
                let _ = writeln!(
                    s,
                    "-- {keys}: {} (classic action without a Lua equivalent)",
                    b.action.conf().unwrap_or_default()
                );
                continue;
            };
            let opts = match b.kind {
                BindKind::Normal => "",
                BindKind::Mouse => ", { mouse = true }",
                BindKind::LockedRepeat => ", { locked = true, repeating = true }",
                BindKind::Locked => ", { locked = true }",
            };
            let _ = writeln!(s, "hl.bind({}, {dsp}{opts})", lua_str(&keys));
        }
        s.push('\n');

        s.push_str("-- ── Autostart ──\nhl.on(\"hyprland.start\", function()\n");
        for c in &self.autostart {
            let _ = writeln!(s, "    hl.exec_cmd({})", lua_str(c));
        }
        if !r.startup.is_empty() {
            s.push_str("    -- Startup scene: apps opened in order, so the tiling layout is reproducible.\n");
            let mut at = 1000;
            for st in &r.startup {
                let mut rules =
                    vec![format!("workspace = {}", lua_str(&format!("{} silent", st.workspace.clamp(1, 10))))];
                if st.placement == Placement::Float {
                    rules.push("float = true".into());
                    rules.push(format!(
                        "size = {}",
                        lua_str(&format!("monitor_w*{} monitor_h*{}", num(st.w), num(st.h)))
                    ));
                    rules.push(format!(
                        "move = {}",
                        lua_str(&format!("monitor_w*{} monitor_h*{}", num(st.x), num(st.y)))
                    ));
                }
                let _ = writeln!(
                    s,
                    "    hl.timer(function() hl.exec_cmd({}, {{ {} }}) end, {{ timeout = {at}, type = \"oneshot\" }})",
                    lua_str(&scene_command(ctx, st)),
                    rules.join(", ")
                );
                at += 600;
            }
            if r.startup.iter().any(|st| st.workspace != 1) {
                let _ = writeln!(
                    s,
                    "    hl.timer(function() hl.dispatch(hl.dsp.focus({{ workspace = 1 }})) end, {{ timeout = {at}, type = \"oneshot\" }})"
                );
            }
        }
        s.push_str("end)\n\n");

        s.push_str(
            "-- Personal overrides (kept across re-renders)\n\
             local user = (os.getenv(\"HOME\") or \"\") .. \"/.config/hypr/user.lua\"\n\
             local f = io.open(user, \"r\")\n\
             if f then\n    f:close()\n    dofile(user)\nend\n",
        );
        s
    }
}

/// `SUPER SHIFT` + `left` → `SUPER + SHIFT + left`.
fn lua_keys(mods: &str, key: &str) -> String {
    let mut parts: Vec<&str> = mods.split_whitespace().collect();
    parts.push(key);
    parts.join(" + ")
}

/// Options as nested hyprlang categories. `col` keys stay dotted
/// (`col.active_border`), as hyprlang wants.
fn write_conf_tree(s: &mut String, opts: &[(&str, &Val)], prefix: &str, depth: usize) {
    let pad = "    ".repeat(depth);
    let mut seen: Vec<&str> = vec![];
    for (path, val) in opts {
        let Some(rest) = path.strip_prefix(prefix) else { continue };
        match rest.split_once('.') {
            Some((head, _)) if head != "col" => {
                if seen.contains(&head) {
                    continue;
                }
                seen.push(head);
                let _ = writeln!(s, "{pad}{head} {{");
                write_conf_tree(s, opts, &format!("{prefix}{head}."), depth + 1);
                let _ = writeln!(s, "{pad}}}");
                if depth == 0 {
                    s.push('\n');
                }
            }
            _ => {
                let _ = writeln!(s, "{pad}{rest} = {}", val.conf());
            }
        }
    }
}

/// Options as a Lua table: `{ general = { gaps_in = 5, col = { … } } }`.
fn write_lua_tree(s: &mut String, opts: &[(&str, &Val)], prefix: &str, depth: usize) {
    let pad = "    ".repeat(depth + 1);
    let end = "    ".repeat(depth);
    s.push_str("{\n");
    let mut seen: Vec<&str> = vec![];
    for (path, val) in opts {
        let Some(rest) = path.strip_prefix(prefix) else { continue };
        match rest.split_once('.') {
            Some((head, _)) => {
                if seen.contains(&head) {
                    continue;
                }
                seen.push(head);
                let _ = write!(s, "{pad}{head} = ");
                write_lua_tree(s, opts, &format!("{prefix}{head}."), depth + 1);
                s.push_str(",\n");
            }
            None => {
                let _ = writeln!(s, "{pad}{rest} = {},", val.lua());
            }
        }
    }
    s.push_str(&end);
    s.push('}');
}

/// The `hyprland.conf` file, for tests and the preview.
pub fn hyprland_conf(ctx: &Ctx) -> String {
    Model::new(ctx).hyprlang(ctx)
}

/// The `hyprland.lua` file.
pub fn hyprland_lua(ctx: &Ctx) -> String {
    Model::new(ctx).lua(ctx)
}

/// Shell command executed for a startup-scene entry.
/// Slideshow without Quickshell: swaybg shows each image, the next one starts
/// before the previous one stops, so the screen never goes blank.
fn slideshow_script(ctx: &Ctx) -> String {
    let bg = &ctx.recipe.appearance.background;
    let mut s = String::from("#!/bin/sh\n");
    s.push_str(&ctx.header("#"));
    let _ = write!(
        s,
        "interval={secs}\nshuffle={shuffle}\nlist=$(mktemp)\ntrap 'rm -f \"$list\"; kill $current 2>/dev/null' EXIT INT TERM\ncurrent=\"\"\nwhile :; do\n  printf '%s\\n' {images} >\"$list\"\n  if [ \"$shuffle\" = 1 ] && command -v shuf >/dev/null; then shuf -o \"$list\" \"$list\"; fi\n  while IFS= read -r img; do\n    swaybg -i \"$img\" -m fill </dev/null &\n    next=$!\n    sleep 1\n    [ -n \"$current\" ] && kill \"$current\" 2>/dev/null\n    current=$next\n    sleep \"$interval\"\n  done <\"$list\"\ndone\n",
        secs = u64::from(bg.interval_min.max(1)) * 60,
        shuffle = u8::from(bg.shuffle),
        images = ctx.slides.iter().map(|p| sh_quote(p)).collect::<Vec<_>>().join(" "),
    );
    s
}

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

/// Startup scene for Hyprland 0.53–0.54 (`hyprland.conf`); `hyprland.lua` opens
/// the same apps itself.
pub fn scene_script(ctx: &Ctx) -> String {
    let mut s = String::from("#!/bin/sh\n");
    s.push_str(&ctx.header("#"));
    s.push_str("# Startup scene: opens apps in order so the tiling layout is reproducible.\n");
    s.push_str("sleep 1\n");
    for st in &ctx.recipe.startup {
        let mut rules = vec![format!("workspace {} silent", st.workspace.clamp(1, 10))];
        if st.placement == Placement::Float {
            rules.push("float on".into());
            rules.push(format!("size monitor_w*{} monitor_h*{}", num(st.w), num(st.h)));
            rules.push(format!("move monitor_w*{} monitor_h*{}", num(st.x), num(st.y)));
        }
        let cmd = format!("[{}] {}", rules.join("; "), scene_command(ctx, st));
        let _ = writeln!(s, "hyprctl dispatch exec {}", sh_quote(&cmd));
        s.push_str("sleep 0.6\n");
    }
    if ctx.recipe.startup.iter().any(|st| st.workspace != 1) {
        let _ = writeln!(s, "{LF_LIB}/hypr-do workspace 1");
    }
    s
}

fn hyprlock_conf(ctx: &Ctx) -> String {
    let r = ctx.recipe;
    let lock = &r.appearance.lock;
    if lock.layout == LockLayout::Dashboard {
        return hyprlock_dashboard(ctx);
    }
    let clock_fmt = if r.bar.clock_24h { "%H:%M" } else { "%I:%M" };
    format!(
        "{header}\ngeneral {{\n    hide_cursor = true\n}}\n\nbackground {{\n    path = {wp}\n    blur_passes = {passes}\n    blur_size = {blur}\n    brightness = {bright}\n}}\n\nlabel {{\n    text = cmd[update:1000] date +\"{clock_fmt}\"\n    color = {fg}\n    font_size = 96\n    font_family = {font}\n    position = 0, 160\n    halign = center\n    valign = center\n}}\n\nlabel {{\n    text = cmd[update:60000] date +\"%A %d %B\"\n    color = {muted}\n    font_size = 18\n    font_family = {font}\n    position = 0, 70\n    halign = center\n    valign = center\n}}\n\ninput-field {{\n    size = 280, 52\n    outline_thickness = 2\n    rounding = {round}\n    outer_color = {accent}\n    inner_color = {surface}\n    font_color = {fg}\n    check_color = {accent2}\n    fail_color = {urgent}\n    placeholder_text = <i>🔒</i>\n    fade_on_empty = false\n    position = 0, -60\n    halign = center\n    valign = center\n}}\n",
        header = ctx.header("#"),
        wp = ctx.wallpaper,
        passes = if lock.blur == 0 { 0 } else { 3 },
        blur = lock.blur,
        bright = num(lock.brightness.clamp(0.0, 2.0)),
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

/// Dashboard lock screen: one glass card in three columns, laid out for a
/// 1920×1080 screen and centered on bigger ones. Left: weather, the machine,
/// the palette, the music. Middle: a big clock, the date, your picture and
/// the password. Right: processor, memory and disk, then the notifications.
fn hyprlock_dashboard(ctx: &Ctx) -> String {
    let r = ctx.recipe;
    let a = &r.appearance;
    let lock = &a.lock;
    let fr = r.base.locale.starts_with("fr");
    let tr = |f: &'static str, e: &'static str| if fr { f } else { e };
    let font = &a.fonts.ui;
    let fg = ctx.fg().hypr();
    let muted = ctx.muted().hypr();
    let card = ctx.surface().with_alpha(if a.dark { 0.55 } else { 0.62 }).hypr();
    let cell = ctx.fg().with_alpha(if a.dark { 0.06 } else { 0.05 }).hypr();
    let edge = ctx.fg().with_alpha(0.08).hypr();
    let round = a.windows.rounding.clamp(8, 32);
    let mut s = ctx.header("#");
    let _ = write!(
        s,
        "\ngeneral {{\n    hide_cursor = true\n}}\n\nbackground {{\n    path = {wp}\n    blur_passes = {passes}\n    blur_size = {blur}\n    brightness = {bright}\n}}\n",
        wp = ctx.wallpaper,
        passes = if lock.blur == 0 { 0 } else { 3 },
        blur = lock.blur,
        bright = num(lock.brightness.clamp(0.0, 2.0)),
    );
    let shape = |s: &mut String, w: i32, h: i32, x: i32, y: i32, color: &str, rounding: i32, border: bool| {
        let _ = write!(
            s,
            "\nshape {{\n    size = {w}, {h}\n    color = {color}\n    rounding = {rounding}\n    border_size = {}\n    border_color = {edge}\n    position = {x}, {y}\n    halign = center\n    valign = center\n}}\n",
            u8::from(border)
        );
    };
    let label = |s: &mut String, text: &str, size: u32, x: i32, y: i32, color: &str, bold: bool| {
        // hyprlock runs a command only when the text starts with `cmd[`: the
        // markup goes around the command's output.
        let text = match (bold, text.split_once("] ")) {
            (true, Some((update, cmd))) if text.starts_with("cmd[") => format!("{update}] echo \"<b>$({cmd})</b>\""),
            (true, _) => format!("<b>{text}</b>"),
            _ => text.to_string(),
        };
        let _ = write!(
            s,
            "\nlabel {{\n    text = {text}\n    color = {color}\n    font_size = {size}\n    font_family = {font}\n    position = {x}, {y}\n    halign = center\n    valign = center\n    zindex = 1\n}}\n"
        );
    };
    // The card and its cells.
    shape(&mut s, 1180, 600, 0, 0, &card, round as i32 + 8, true);
    shape(&mut s, 340, 170, -390, 175, &cell, round as i32, false);
    shape(&mut s, 340, 210, -390, -25, &cell, round as i32, false);
    shape(&mut s, 340, 110, -390, -205, &cell, round as i32, false);
    shape(&mut s, 340, 120, 390, 200, &cell, round as i32, false);
    shape(&mut s, 340, 370, 390, -85, &cell, round as i32, false);

    // Left: weather.
    let city = r.bar.weather_city.replace(' ', "+").replace(['\'', '"', '\\', '#', '$', '`'], "");
    label(
        &mut s,
        &format!(
            "cmd[update:1800000] t=$(curl -sf --max-time 8 'https://wttr.in/{city}?format=%t' | tr -d '+'); echo \"${{t:---°}}\""
        ),
        34,
        -420,
        185,
        &fg,
        true,
    );
    label(
        &mut s,
        &format!("cmd[update:1800000] curl -sf --max-time 8 'https://wttr.in/{city}?format=%c' || true"),
        26,
        -300,
        188,
        &fg,
        false,
    );
    label(
        &mut s,
        &format!(
            "cmd[update:1800000] curl -sf --max-time 8 'https://wttr.in/{city}?format=%C' || echo '{}'",
            tr("Météo indisponible", "No weather")
        ),
        12,
        -390,
        130,
        &muted,
        false,
    );
    // Left: the machine.
    let packages = match ctx.distro {
        Distro::Arch => "pacman -Qq | wc -l",
        Distro::Debian | Distro::Ubuntu => "dpkg-query -f '.\\n' -W | wc -l",
        Distro::Fedora => "rpm -qa | wc -l",
    };
    label(&mut s, "cmd[update:600000] echo \"$(whoami)@$(cat /etc/hostname)\"", 15, -390, 50, &fg, true);
    label(
        &mut s,
        &format!("cmd[update:60000] echo \"{}  $(uptime -p | sed 's/^up //')\"", tr("en marche", "up")),
        12,
        -390,
        15,
        &muted,
        false,
    );
    label(
        &mut s,
        &format!("cmd[update:600000] echo \"$({packages}) {}  ·  $(uname -r)\"", tr("paquets", "packages")),
        12,
        -390,
        -15,
        &muted,
        false,
    );
    for (i, c) in [ctx.accent(), ctx.accent2(), ctx.fg(), ctx.muted(), ctx.urgent()].iter().enumerate() {
        shape(&mut s, 22, 22, -450 + 30 * i as i32, -75, &c.hypr(), -1, false);
    }
    // Left: the music.
    label(
        &mut s,
        &format!(
            "cmd[update:2000] playerctl metadata title 2>/dev/null || echo '{}'",
            tr("Rien en lecture", "Nothing playing")
        ),
        14,
        -390,
        -190,
        &fg,
        true,
    );
    label(&mut s, "cmd[update:2000] playerctl metadata artist 2>/dev/null || true", 12, -390, -220, &muted, false);

    // Middle: the clock, the date, the picture and the password.
    let (hour, minute, extra) = if r.bar.clock_24h { ("%H", "%M", "%a") } else { ("%I", "%M", "%p") };
    label(&mut s, &format!("cmd[update:1000] date +{hour}"), 120, -80, 175, &fg, true);
    label(&mut s, &format!("cmd[update:1000] date +{minute}"), 52, 66, 200, &fg, true);
    label(&mut s, &format!("cmd[update:60000] date +{extra} | tr a-z A-Z"), 18, 66, 140, &muted, true);
    label(&mut s, "cmd[update:60000] date +'%A  ·  %-d %b' | tr a-z A-Z", 13, 0, 72, &muted, false);
    match &ctx.lock_avatar {
        Some(path) => {
            let _ = write!(
                s,
                "\nimage {{\n    path = {path}\n    size = 130\n    rounding = -1\n    border_size = 2\n    border_color = {edge}\n    position = 0, -45\n    halign = center\n    valign = center\n    zindex = 1\n}}\n"
            );
        }
        None => {
            shape(&mut s, 130, 130, 0, -45, &cell, -1, true);
            label(&mut s, "\u{f0004}", 56, 0, -45, &muted, false);
        }
    }
    let _ = write!(
        s,
        "\ninput-field {{\n    size = 300, 44\n    outline_thickness = 1\n    rounding = {round}\n    outer_color = {edge}\n    inner_color = {cell}\n    font_color = {fg}\n    check_color = {accent}\n    fail_color = {urgent}\n    placeholder_text = <span foreground=\"##{ph}\">{placeholder}</span>\n    fade_on_empty = false\n    dots_size = 0.22\n    position = 0, -185\n    halign = center\n    valign = center\n    zindex = 1\n}}\n",
        accent = ctx.accent().hypr(),
        urgent = ctx.urgent().hypr(),
        ph = ctx.muted().hex().trim_start_matches('#'),
        placeholder = tr("Mot de passe", "Password"),
    );

    // Right: processor, memory, disk.
    let stats = [
        (tr("PROCESSEUR", "CPU"), "awk -v n=\"$(nproc)\" '{printf \"%d%%\", $1*100/n}' /proc/loadavg"),
        (tr("MÉMOIRE", "MEMORY"), "free | awk '/^Mem/ {printf \"%d%%\", $3*100/$2}'"),
        (tr("DISQUE", "DISK"), "df --output=pcent / | tail -1 | tr -d ' '"),
    ];
    for (i, (name, cmd)) in stats.iter().enumerate() {
        let x = 280 + 110 * i as i32;
        label(&mut s, &format!("cmd[update:5000] {cmd}"), 22, x, 215, &fg, true);
        label(&mut s, name, 10, x, 175, &muted, false);
    }
    // Right: the notifications.
    label(&mut s, &format!("\u{f009a}  {}", tr("Notifications", "Notifications")), 14, 390, 60, &fg, true);
    label(
        &mut s,
        &format!(
            "cmd[update:5000] n=$(swaync-client -c 2>/dev/null || makoctl list 2>/dev/null | grep -c '^Notification' || echo 0); [ \"$n\" -gt 0 ] 2>/dev/null && echo \"$n {}\" || echo '{}'",
            tr("en attente", "waiting"),
            tr("Aucune notification", "No notifications")
        ),
        12,
        390,
        20,
        &muted,
        false,
    );
    s
}

fn swaylock_conf(ctx: &Ctx) -> String {
    let h = |c: Rgba| c.hex().trim_start_matches('#').to_string();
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
        "{}general {{\n    lock_cmd = {}\n    before_sleep_cmd = loginctl lock-session\n    after_sleep_cmd = {LF_LIB}/hypr-do dpms on\n}}\n\nlistener {{\n    timeout = {}\n    on-timeout = loginctl lock-session\n}}\n\nlistener {{\n    timeout = {}\n    on-timeout = {LF_LIB}/hypr-do dpms off\n    on-resume = {LF_LIB}/hypr-do dpms on\n}}\n",
        ctx.header("#"),
        lock_cmd(ctx),
        idle.lock_after_min.max(1) * 60,
        idle.screen_off_after_min.max(1) * 60
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_and_strings() {
        assert_eq!(num(4.0), "4");
        assert_eq!(num(0.92), "0.92");
        assert_eq!(num(0.0117), "0.0117");
        assert_eq!(num(-0.0), "0");
        assert_eq!(lua_str("a \"b\" \\ c\n"), "\"a \\\"b\\\" \\\\ c\\n\"");
        assert_eq!(lua_keys("SUPER SHIFT", "left"), "SUPER + SHIFT + left");
        assert_eq!(lua_keys("", "Print"), "Print");
    }

    #[test]
    fn classic_actions_translate() {
        assert_eq!(Action::parse("exec, kitty -e htop"), Action::Exec("kitty -e htop".into()));
        assert_eq!(Action::parse("workspace, 3").lua().unwrap(), "hl.dsp.focus({ workspace = 3 })");
        assert_eq!(Action::parse("workspace, e+1").lua().unwrap(), "hl.dsp.focus({ workspace = \"e+1\" })");
        assert_eq!(Action::parse("movefocus, l").lua().unwrap(), "hl.dsp.focus({ direction = \"left\" })");
        assert_eq!(Action::parse("killactive,").conf().unwrap(), "killactive,");
        assert!(matches!(Action::parse("swapnext"), Action::Legacy(_)));
        assert!(Action::parse("swapnext").lua().is_none());
        assert!(Action::parse("hl.dsp.window.pin()").conf().is_none());
        assert!(action_is_portable("togglespecialworkspace, magic"));
        assert!(!action_is_portable("workspace, ../../x"));
    }

    #[test]
    fn styles() {
        assert!(style_ok(AnimLeaf::WindowsIn, "popin 80%"));
        assert!(style_ok(AnimLeaf::WindowsIn, "slide left"));
        assert!(!style_ok(AnimLeaf::WindowsIn, "fade"));
        assert!(style_ok(AnimLeaf::LayersIn, "fade"));
        assert!(style_ok(AnimLeaf::Workspaces, "slidefadevert 20%"));
        assert!(style_ok(AnimLeaf::BorderAngle, "loop"));
        assert!(!style_ok(AnimLeaf::FadeIn, "slide"));
        assert!(style_ok(AnimLeaf::FadeIn, ""));
    }

    #[test]
    fn combos_compare_aliases() {
        assert_eq!(combo("SUPER SHIFT", "S"), combo("shift  win", "s"));
        assert_eq!(combo("CONTROL_ALT", "t"), combo("alt ctrl", "T"));
        assert_ne!(combo("SUPER", "S"), combo("SUPER SHIFT", "S"));
    }

    #[test]
    fn custom_keybindings_replace_defaults() {
        let c = crate::catalog::Catalog::get();
        let mut r = Recipe::from_theme("catppuccin");
        r.keybinds.custom = vec![
            Keybind { keys: "$mod SHIFT, S".into(), action: "exec, flameshot gui".into() },
            Keybind { keys: "SUPER, G".into(), action: "swapnext".into() },
            Keybind { keys: "super, g".into(), action: "hl.dsp.window.pin()".into() },
            Keybind { keys: "".into(), action: "exec, x".into() },
        ];
        let comps = crate::resolve::components(&r, c);
        let notes = keybind_notes(&r, &comps);
        assert!(matches!(&notes[0], (0, KeyNote::Replaces(a)) if a.contains("grim")), "{notes:?}");
        assert!(notes.contains(&(1, KeyNote::ClassicOnly)));
        assert!(notes.contains(&(2, KeyNote::SameKeys(1))));
        assert!(notes.contains(&(2, KeyNote::LuaOnly)));
        assert!(notes.contains(&(3, KeyNote::Empty)));
        let ctx = crate::gen::render(&r, c, &Default::default()).unwrap();
        let lua = ctx.file(&format!("{}/.config/hypr/hyprland.lua", crate::gen::SKEL)).and_then(|f| f.text()).unwrap();
        assert!(lua.contains("hl.bind(\"SUPER + SHIFT + S\", hl.dsp.exec_cmd(\"flameshot gui\"))"));
        assert_eq!(lua.matches("\"SUPER + SHIFT + S\"").count(), 1, "the default screenshot key is replaced");
        assert!(lua.contains("hl.bind(\"Print\""), "other defaults stay");
    }
}
