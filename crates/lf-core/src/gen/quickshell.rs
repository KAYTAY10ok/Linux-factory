//! Quickshell: desktop widgets, dock and the optional menu-bar.
//! Static QML components live in `templates/quickshell`; only `Theme.qml`
//! (colors, fonts…) and `shell.qml` (what goes where) are generated.

use super::{esc, Ctx, Files, LF_LIB};
use crate::catalog::Lang;
use crate::recipe::*;
use crate::widgets;
use std::fmt::Write;

const TEMPLATES: &[(&str, &str)] = &[
    ("Card.qml", include_str!("../../templates/quickshell/Card.qml")),
    ("Ring.qml", include_str!("../../templates/quickshell/Ring.qml")),
    ("RoundedImage.qml", include_str!("../../templates/quickshell/RoundedImage.qml")),
    ("VerticalText.qml", include_str!("../../templates/quickshell/VerticalText.qml")),
    ("ClockWidget.qml", include_str!("../../templates/quickshell/ClockWidget.qml")),
    ("WeatherWidget.qml", include_str!("../../templates/quickshell/WeatherWidget.qml")),
    ("MusicWidget.qml", include_str!("../../templates/quickshell/MusicWidget.qml")),
    ("SysmonWidget.qml", include_str!("../../templates/quickshell/SysmonWidget.qml")),
    ("CalendarWidget.qml", include_str!("../../templates/quickshell/CalendarWidget.qml")),
    ("VisualizerWidget.qml", include_str!("../../templates/quickshell/VisualizerWidget.qml")),
    ("NotesWidget.qml", include_str!("../../templates/quickshell/NotesWidget.qml")),
    ("QuoteWidget.qml", include_str!("../../templates/quickshell/QuoteWidget.qml")),
    ("ImageWidget.qml", include_str!("../../templates/quickshell/ImageWidget.qml")),
    ("LauncherWidget.qml", include_str!("../../templates/quickshell/LauncherWidget.qml")),
    ("BatteryWidget.qml", include_str!("../../templates/quickshell/BatteryWidget.qml")),
    ("SysinfoWidget.qml", include_str!("../../templates/quickshell/SysinfoWidget.qml")),
    ("WorkspacesWidget.qml", include_str!("../../templates/quickshell/WorkspacesWidget.qml")),
    ("ProfileWidget.qml", include_str!("../../templates/quickshell/ProfileWidget.qml")),
    ("ActivityWidget.qml", include_str!("../../templates/quickshell/ActivityWidget.qml")),
    ("Texture.qml", include_str!("../../templates/quickshell/Texture.qml")),
    ("Bar.qml", include_str!("../../templates/quickshell/Bar.qml")),
    ("BarModule.qml", include_str!("../../templates/quickshell/BarModule.qml")),
    ("Dock.qml", include_str!("../../templates/quickshell/Dock.qml")),
];

/// Contributions a day, for the activity widget.
const ACTIVITY_SCRIPT: &str = include_str!("../../templates/quickshell/activity.sh");

/// The live wallpaper's files, written when Quickshell draws the wallpaper.
const WALLPAPER_TEMPLATES: &[(&str, &str)] = &[
    ("Wallpaper.qml", include_str!("../../templates/quickshell/Wallpaper.qml")),
    ("WallpaperSlideshow.qml", include_str!("../../templates/quickshell/WallpaperSlideshow.qml")),
    ("WallpaperScene.qml", include_str!("../../templates/quickshell/WallpaperScene.qml")),
    ("WallpaperReactive.qml", include_str!("../../templates/quickshell/WallpaperReactive.qml")),
    ("WallpaperVideo.qml", include_str!("../../templates/quickshell/WallpaperVideo.qml")),
];

pub fn generate(ctx: &Ctx, files: &mut Files) {
    for (name, body) in TEMPLATES {
        files.home(&format!(".config/quickshell/{name}"), *body);
    }
    if ctx.comps.live_wallpaper {
        for (name, body) in WALLPAPER_TEMPLATES {
            files.home(&format!(".config/quickshell/{name}"), *body);
        }
        let bg = &ctx.recipe.appearance.background;
        if bg.mode == WallpaperMode::Reactive {
            let bars = if matches!(bg.reactive, ReactiveStyle::Bars | ReactiveStyle::Wave) { 64 } else { 16 };
            files.home(
                ".config/cava/lf-wallpaper.conf",
                format!(
                    "{}# Raw output consumed by the reactive wallpaper.\n[general]\nframerate = {}\nbars = {bars}\n\n[input]\nmethod = pipewire\nsource = auto\n\n[output]\nmethod = raw\nraw_target = /dev/stdout\ndata_format = ascii\nascii_max_range = 100\nbar_delimiter = 59\nframe_delimiter = 10\n\n[smoothing]\nnoise_reduction = 60\n",
                    ctx.header("#"),
                    bg.fps.clamp(5, 60)
                ),
            );
        }
    }
    if ctx.recipe.widgets.iter().any(|w| w.kind == WidgetKind::Activity) {
        files.home_exec(".config/quickshell/activity.sh", ACTIVITY_SCRIPT);
    }
    // The textures the widgets and the bar use.
    let mut textures: Vec<Texture> = ctx
        .recipe
        .widgets
        .iter()
        .filter_map(|w| widgets::spec(w.kind, "texture").map(|sp| widgets::value(w, sp)))
        .filter_map(|v| v.parse::<Texture>().ok())
        .collect();
    if ctx.comps.bar_engine == Some(BarEngine::Quickshell) {
        textures.push(ctx.recipe.bar.texture);
    }
    textures.sort();
    textures.dedup();
    for t in textures {
        if let Some(png) = crate::texture::png(t) {
            files.home(&format!(".config/quickshell/textures/{}", t.file()), png);
        }
    }
    // Each visualizer widget has its own cava configuration (its number of bars).
    for (i, w) in ctx.recipe.widgets.iter().enumerate() {
        if w.kind == WidgetKind::Visualizer {
            let bars = widgets::spec(w.kind, "bars").map(|sp| widgets::value(w, sp)).unwrap_or("24");
            files.home(
                &format!(".config/cava/lf-widget-{i}.conf"),
                format!(
                    "{}# Raw output consumed by a Quickshell visualizer widget.\n[general]\nframerate = 30\nbars = {}\n\n[input]\nmethod = pipewire\nsource = auto\n\n[output]\nmethod = raw\nraw_target = /dev/stdout\ndata_format = ascii\nascii_max_range = 100\nbar_delimiter = 59\nframe_delimiter = 10\n\n[smoothing]\nnoise_reduction = 60\n",
                    ctx.header("#"),
                    bars.parse::<u32>().unwrap_or(24).clamp(8, 96)
                ),
            );
        }
    }
    files.home(".config/quickshell/Theme.qml", theme_qml(ctx));
    files.home(".config/quickshell/shell.qml", shell_qml(ctx));
}

fn lang(ctx: &Ctx) -> Lang {
    if ctx.recipe.base.locale.starts_with("fr") {
        Lang::Fr
    } else {
        Lang::En
    }
}

fn theme_qml(ctx: &Ctx) -> String {
    let r = ctx.recipe;
    let a = &r.appearance;
    let glyph = match ctx.distro {
        Distro::Arch => "\\uf303",
        Distro::Debian => "\\uf306",
        Distro::Ubuntu => "\\uf31b",
        Distro::Fedora => "\\uf30a",
    };
    format!(
        "{header}pragma Singleton\nimport QtQuick\nimport Quickshell\n\nSingleton {{\n    readonly property color bg: \"{bg}\"\n    readonly property color surface: \"{surface}\"\n    readonly property color fg: \"{fg}\"\n    readonly property color muted: \"{muted}\"\n    readonly property color accent: \"{accent}\"\n    readonly property color accent2: \"{accent2}\"\n    readonly property color urgent: \"{urgent}\"\n    readonly property string font: \"{font}\"\n    readonly property string monoFont: \"{mono}\"\n    readonly property int fontSize: {size}\n    readonly property int rounding: {rounding}\n    readonly property int gapsOut: {gaps}\n    readonly property real glassOpacity: {glass:.2}\n    readonly property real barOpacity: {bar_opacity:.2}\n    readonly property string iconFont: \"JetBrainsMono Nerd Font\"\n    readonly property bool clock24h: {clock24}\n    readonly property string weatherCity: \"{city}\"\n    readonly property string lang: \"{lang}\"\n    readonly property var locale: Qt.locale(\"{locale}\")\n    readonly property string distroGlyph: \"{glyph}\"\n    readonly property string terminal: \"{terminal}\"\n    readonly property string launcher: \"{launcher}\"\n    readonly property string powermenu: \"{LF_LIB}/powermenu\"\n}}\n",
        header = ctx.header("//"),
        bg = ctx.bg().hex(),
        surface = ctx.surface().hex(),
        fg = ctx.fg().hex(),
        muted = ctx.muted().hex(),
        accent = ctx.accent().hex(),
        accent2 = ctx.accent2().hex(),
        urgent = ctx.urgent().hex(),
        font = esc(&a.fonts.ui),
        mono = esc(&a.fonts.mono),
        size = a.fonts.ui_size,
        rounding = a.windows.rounding,
        gaps = a.windows.gaps_out,
        glass = if a.windows.blur { 0.55 } else { 0.85 },
        bar_opacity = r.bar.opacity.clamp(0.0, 1.0),
        clock24 = r.bar.clock_24h,
        city = esc(&r.bar.weather_city),
        locale = esc(ctx.recipe.base.locale.split('.').next().unwrap_or("en_US")),
        lang = match lang(ctx) {
            Lang::Fr => "fr",
            Lang::En => "en",
        },
        terminal = esc(&ctx.comps.terminal_cmd),
        launcher = esc(&ctx.comps.launcher_cmd),
    )
}

/// The QML component of a widget, with its settings.
fn widget_body(ctx: &Ctx, i: usize, w: &Widget) -> String {
    let component = match w.kind {
        WidgetKind::Clock => "ClockWidget",
        WidgetKind::Weather => "WeatherWidget",
        WidgetKind::Music => "MusicWidget",
        WidgetKind::Sysmon => "SysmonWidget",
        WidgetKind::Calendar => "CalendarWidget",
        WidgetKind::Visualizer => "VisualizerWidget",
        WidgetKind::Notes => "NotesWidget",
        WidgetKind::Quote => "QuoteWidget",
        WidgetKind::Image => "ImageWidget",
        WidgetKind::Launcher => "LauncherWidget",
        WidgetKind::Battery => "BatteryWidget",
        WidgetKind::Sysinfo => "SysinfoWidget",
        WidgetKind::Workspaces => "WorkspacesWidget",
        WidgetKind::Profile => "ProfileWidget",
        WidgetKind::Activity => "ActivityWidget",
    };
    let mut props = vec!["anchors.fill: parent".to_string(), format!("variant: \"{}\"", w.style.as_str())];
    for sp in widgets::all_options(w.kind) {
        let raw = widgets::value(w, sp);
        // Notes and quotes need something to show.
        let v = match (w.kind, sp.key) {
            (WidgetKind::Notes, "text") if raw.is_empty() => "Notes…",
            (WidgetKind::Quote, "text")
                if raw.is_empty() && widgets::value(w, widgets::spec(w.kind, "more").unwrap()).is_empty() =>
            {
                "Talk is cheap. Show me the code."
            }
            (WidgetKind::Quote, "author")
                if raw.is_empty() && w.options.get("text").is_none_or(|t| t.trim().is_empty()) =>
            {
                "Linus Torvalds"
            }
            _ => raw,
        };
        if v.is_empty() || widgets::check(sp, v).is_some() {
            continue;
        }
        let literal = match sp.kind {
            widgets::OptKind::Image => match ctx.widget_files.get(&(i, sp.key)) {
                Some(path) => format!("\"{}\"", esc(path)),
                None => continue,
            },
            widgets::OptKind::Apps => {
                let apps: Vec<String> = widgets::list(v)
                    .into_iter()
                    .map(|id| {
                        let name = ctx
                            .catalog
                            .app(&ctx.app_real(id))
                            .map(|a| a.name.clone())
                            .unwrap_or_else(|| id.to_string());
                        format!(
                            "{{ icon: \"{}\", cmd: \"{}\", name: \"{}\" }}",
                            esc(&dock_icon(ctx, id)),
                            esc(&ctx.app_cmd(id)),
                            esc(&name)
                        )
                    })
                    .collect();
                format!("[{}]", apps.join(", "))
            }
            _ => widgets::qml_literal(sp, v),
        };
        props.push(format!("{}: {literal}", sp.qml));
    }
    if w.kind == WidgetKind::Visualizer {
        props.push(format!("configName: \"lf-widget-{i}\""));
    }
    let pad = "                    ";
    format!("{component} {{\n{pad}{}\n                }}", props.join(&format!("\n{pad}")))
}

fn dock_icon(ctx: &Ctx, id: &str) -> String {
    let real = ctx.app_real(id);
    ctx.catalog.app(&real).and_then(|a| a.icon.clone()).unwrap_or(real)
}

fn shell_qml(ctx: &Ctx) -> String {
    let r = ctx.recipe;
    let mut s = ctx.header("//");
    s.push_str("import QtQuick\nimport Quickshell\nimport Quickshell.Wayland\n\nShellRoot {\n");
    let variants = |body: &str| {
        format!("    Variants {{\n        model: Quickshell.screens\n        delegate: Component {{\n{body}        }}\n    }}\n")
    };

    if ctx.comps.live_wallpaper {
        let bg = &r.appearance.background;
        let list = |l: &[String]| l.iter().map(|p| format!("\"{}\"", esc(p))).collect::<Vec<_>>().join(", ");
        let body = format!(
            "            Wallpaper {{\n                property var modelData\n                modelScreen: modelData\n                mode: \"{mode}\"\n                still: \"{still}\"\n                slides: [{slides}]\n                intervalMin: {interval}\n                shuffle: {shuffle}\n                transition: \"{transition}\"\n                transitionMs: {tms}\n                video: \"{video}\"\n                scene: \"{scene}\"\n                speed: {speed}\n                reactive: \"{reactive}\"\n                sensitivity: {sens}\n                fps: {fps}\n                pauseFullscreen: {pause}\n            }}\n",
            mode = bg.mode,
            still = esc(&ctx.wallpaper),
            slides = list(&ctx.slides),
            interval = bg.interval_min,
            shuffle = bg.shuffle,
            transition = bg.transition,
            tms = bg.transition_ms,
            video = esc(ctx.video.as_deref().unwrap_or("")),
            scene = bg.scene,
            speed = bg.speed,
            reactive = bg.reactive,
            sens = bg.sensitivity,
            fps = bg.fps,
            pause = bg.pause_fullscreen,
        );
        s.push_str(&variants(&body));
    }

    if ctx.comps.bar_engine == Some(BarEngine::Quickshell) {
        let list = |mods: &[BarModule]| mods.iter().map(|m| format!("\"{m}\"")).collect::<Vec<_>>().join(", ");
        let body = format!(
            "            Bar {{\n                property var modelData\n                modelScreen: modelData\n                position: \"{}\"\n                barStyle: \"{}\"\n                barHeight: {}\n                barMargin: {}\n                frameWidth: {}\n                texture: \"{}\"\n                textureStrength: {}\n                leftModules: [{}]\n                centerModules: [{}]\n                rightModules: [{}]\n            }}\n",
            r.bar.position,
            r.bar.style,
            r.bar.height,
            r.bar.margin,
            r.bar.frame.clamp(2, 64),
            r.bar.texture,
            r.bar.texture_strength.clamp(0.0, 1.0),
            list(&r.bar.left),
            list(&r.bar.center),
            list(&r.bar.right)
        );
        s.push_str(&variants(&body));
    }

    for (i, w) in r.widgets.iter().enumerate() {
        let body = format!(
            "            PanelWindow {{\n                property var modelData\n                screen: modelData\n                color: \"transparent\"\n                exclusionMode: ExclusionMode.Ignore\n                WlrLayershell.layer: WlrLayer.Bottom\n                WlrLayershell.namespace: \"lf-widget\"\n                anchors {{ top: true; left: true }}\n                margins {{ top: Math.round(modelData.height * {y:.4}); left: Math.round(modelData.width * {x:.4}) }}\n                implicitWidth: Math.round(modelData.width * {w:.4})\n                implicitHeight: Math.round(modelData.height * {h:.4})\n                // widget: {id}\n                {body}\n            }}\n",
            x = w.x,
            y = w.y,
            w = w.w,
            h = w.h,
            id = w.id,
            body = widget_body(ctx, i, w)
        );
        s.push_str(&variants(&body));
    }

    if r.dock.enabled {
        let mut apps = String::new();
        for (i, id) in r.dock.apps.iter().enumerate() {
            if i > 0 {
                apps.push_str(", ");
            }
            let _ = write!(apps, "{{ icon: \"{}\", cmd: \"{}\" }}", esc(&dock_icon(ctx, id)), esc(&ctx.app_cmd(id)));
        }
        let body = format!(
            "            Dock {{\n                property var modelData\n                modelScreen: modelData\n                position: \"{}\"\n                iconSize: {}\n                apps: [{apps}]\n            }}\n",
            r.dock.position, r.dock.icon_size
        );
        s.push_str(&variants(&body));
    }
    s.push_str("}\n");
    s
}
