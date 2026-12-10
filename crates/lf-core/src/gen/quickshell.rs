//! Quickshell: desktop widgets, dock and the optional menu-bar.
//! Static QML components live in `templates/quickshell`; only `Theme.qml`
//! (colors, fonts…) and `shell.qml` (what goes where) are generated.

use super::{esc, Ctx, Files, LF_LIB};
use crate::catalog::Lang;
use crate::recipe::*;
use std::fmt::Write;

const TEMPLATES: &[(&str, &str)] = &[
    ("Card.qml", include_str!("../../templates/quickshell/Card.qml")),
    ("ClockWidget.qml", include_str!("../../templates/quickshell/ClockWidget.qml")),
    ("WeatherWidget.qml", include_str!("../../templates/quickshell/WeatherWidget.qml")),
    ("MusicWidget.qml", include_str!("../../templates/quickshell/MusicWidget.qml")),
    ("SysmonWidget.qml", include_str!("../../templates/quickshell/SysmonWidget.qml")),
    ("CalendarWidget.qml", include_str!("../../templates/quickshell/CalendarWidget.qml")),
    ("VisualizerWidget.qml", include_str!("../../templates/quickshell/VisualizerWidget.qml")),
    ("TextWidget.qml", include_str!("../../templates/quickshell/TextWidget.qml")),
    ("ImageWidget.qml", include_str!("../../templates/quickshell/ImageWidget.qml")),
    ("Bar.qml", include_str!("../../templates/quickshell/Bar.qml")),
    ("BarModule.qml", include_str!("../../templates/quickshell/BarModule.qml")),
    ("Dock.qml", include_str!("../../templates/quickshell/Dock.qml")),
];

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
        "{header}pragma Singleton\nimport QtQuick\nimport Quickshell\n\nSingleton {{\n    readonly property color bg: \"{bg}\"\n    readonly property color surface: \"{surface}\"\n    readonly property color fg: \"{fg}\"\n    readonly property color muted: \"{muted}\"\n    readonly property color accent: \"{accent}\"\n    readonly property color accent2: \"{accent2}\"\n    readonly property color urgent: \"{urgent}\"\n    readonly property string font: \"{font}\"\n    readonly property string monoFont: \"{mono}\"\n    readonly property int fontSize: {size}\n    readonly property int rounding: {rounding}\n    readonly property int gapsOut: {gaps}\n    readonly property real glassOpacity: {glass:.2}\n    readonly property bool clock24h: {clock24}\n    readonly property string weatherCity: \"{city}\"\n    readonly property string lang: \"{lang}\"\n    readonly property string distroGlyph: \"{glyph}\"\n    readonly property string terminal: \"{terminal}\"\n    readonly property string launcher: \"{launcher}\"\n    readonly property string powermenu: \"{LF_LIB}/powermenu\"\n}}\n",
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
        clock24 = r.bar.clock_24h,
        city = esc(&r.bar.weather_city),
        lang = match lang(ctx) {
            Lang::Fr => "fr",
            Lang::En => "en",
        },
        terminal = esc(&ctx.comps.terminal_cmd),
        launcher = esc(&ctx.comps.launcher_cmd),
    )
}

fn widget_body(w: &Widget) -> String {
    let opt = |k: &str| w.options.get(k).map(|s| esc(s)).unwrap_or_default();
    let variant = w.style.as_str();
    match w.kind {
        WidgetKind::Clock => format!("ClockWidget {{ anchors.fill: parent; variant: \"{variant}\" }}"),
        WidgetKind::Weather => {
            let city = opt("city");
            if city.is_empty() {
                format!("WeatherWidget {{ anchors.fill: parent; variant: \"{variant}\" }}")
            } else {
                format!("WeatherWidget {{ anchors.fill: parent; variant: \"{variant}\"; city: \"{city}\" }}")
            }
        }
        WidgetKind::Music => format!("MusicWidget {{ anchors.fill: parent; variant: \"{variant}\" }}"),
        WidgetKind::Sysmon => format!("SysmonWidget {{ anchors.fill: parent; variant: \"{variant}\" }}"),
        WidgetKind::Calendar => format!("CalendarWidget {{ anchors.fill: parent; variant: \"{variant}\" }}"),
        WidgetKind::Visualizer => format!("VisualizerWidget {{ anchors.fill: parent; variant: \"{variant}\" }}"),
        WidgetKind::Notes => {
            let text = if opt("text").is_empty() { "Notes…".to_string() } else { opt("text") };
            format!("TextWidget {{ anchors.fill: parent; variant: \"{variant}\"; text: \"{text}\" }}")
        }
        WidgetKind::Quote => {
            let text =
                if opt("text").is_empty() { "Talk is cheap. Show me the code.".to_string() } else { opt("text") };
            let caption = if opt("author").is_empty() && opt("text").is_empty() {
                "Linus Torvalds".to_string()
            } else {
                opt("author")
            };
            format!("TextWidget {{ anchors.fill: parent; variant: \"{variant}\"; quote: true; text: \"{text}\"; caption: \"{caption}\" }}")
        }
        WidgetKind::Image => {
            format!("ImageWidget {{ anchors.fill: parent; variant: \"{variant}\"; source: \"{}\" }}", opt("path"))
        }
    }
}

fn dock_icon(ctx: &Ctx, id: &str) -> String {
    let real = match id {
        "terminal" => ctx.recipe.desktop.terminal.as_str(),
        "files" => ctx.recipe.desktop.file_manager.as_str(),
        "browser" => ["firefox", "librewolf", "brave", "chromium"]
            .into_iter()
            .find(|b| ctx.catalog.expand_apps(&ctx.recipe.packages).iter().any(|a| a == b))
            .unwrap_or("firefox"),
        other => other,
    };
    ctx.catalog.app(real).and_then(|a| a.icon.clone()).unwrap_or_else(|| real.to_string())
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
        let position = if r.bar.position == Edge::Bottom { "bottom" } else { "top" };
        let body = format!(
            "            Bar {{\n                property var modelData\n                modelScreen: modelData\n                position: \"{position}\"\n                barStyle: \"{}\"\n                barHeight: {}\n                barMargin: {}\n                leftModules: [{}]\n                centerModules: [{}]\n                rightModules: [{}]\n            }}\n",
            r.bar.style,
            r.bar.height,
            r.bar.margin,
            list(&r.bar.left),
            list(&r.bar.center),
            list(&r.bar.right)
        );
        s.push_str(&variants(&body));
    }

    for w in &r.widgets {
        let body = format!(
            "            PanelWindow {{\n                property var modelData\n                screen: modelData\n                color: \"transparent\"\n                exclusionMode: ExclusionMode.Ignore\n                WlrLayershell.layer: WlrLayer.Bottom\n                WlrLayershell.namespace: \"lf-widget\"\n                anchors {{ top: true; left: true }}\n                margins {{ top: Math.round(modelData.height * {y:.4}); left: Math.round(modelData.width * {x:.4}) }}\n                implicitWidth: Math.round(modelData.width * {w:.4})\n                implicitHeight: Math.round(modelData.height * {h:.4})\n                // widget: {id}\n                {body}\n            }}\n",
            x = w.x,
            y = w.y,
            w = w.w,
            h = w.h,
            id = w.id,
            body = widget_body(w)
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
