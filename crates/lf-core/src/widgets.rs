//! Widget settings: what each kind of desktop widget can change, with its
//! type, limits and default. This one table drives the validation, the QML
//! that Quickshell runs, and the editor's controls (served by the API).
//!
//! Values are stored as text in `Widget::options`: `"true"`, `"0.8"`, `"cpu,mem"`.

use crate::recipe::{Widget, WidgetKind};
use serde::Serialize;

/// One choice of a `choice` or `multi` setting.
#[derive(Debug, Clone, Copy, Serialize)]
pub struct Choice {
    pub value: &'static str,
    pub fr: &'static str,
    pub en: &'static str,
}

const fn c(value: &'static str, fr: &'static str, en: &'static str) -> Choice {
    Choice { value, fr, en }
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum OptKind {
    Bool,
    Int {
        min: i64,
        max: i64,
    },
    Float {
        min: f64,
        max: f64,
        step: f64,
    },
    Choice {
        choices: &'static [Choice],
    },
    /// Some of the choices, in order, comma-separated.
    Multi {
        choices: &'static [Choice],
    },
    Text,
    LongText,
    /// A font family (see [`FONTS`] for the installed ones).
    Font,
    /// `#rrggbb` or `#rrggbbaa`.
    Color,
    /// An image (`builtin:<id>` or a path), copied into the system.
    Image,
    /// Catalog app ids (or `terminal`, `browser`, `files`), comma-separated.
    Apps,
}

/// One setting of a widget.
#[derive(Debug, Clone, Copy, Serialize)]
pub struct OptSpec {
    pub key: &'static str,
    #[serde(flatten)]
    pub kind: OptKind,
    /// Value when the option is absent. Empty: the theme's (or nothing).
    pub default: &'static str,
    pub fr: &'static str,
    pub en: &'static str,
    #[serde(skip_serializing_if = "str::is_empty")]
    pub hint_fr: &'static str,
    #[serde(skip_serializing_if = "str::is_empty")]
    pub hint_en: &'static str,
    /// Property of the QML component that receives it.
    #[serde(skip)]
    pub qml: &'static str,
}

const fn o(
    key: &'static str,
    qml: &'static str,
    kind: OptKind,
    default: &'static str,
    fr: &'static str,
    en: &'static str,
) -> OptSpec {
    OptSpec { key, kind, default, fr, en, hint_fr: "", hint_en: "", qml }
}
impl OptSpec {
    const fn hint(mut self, fr: &'static str, en: &'static str) -> Self {
        self.hint_fr = fr;
        self.hint_en = en;
        self
    }
}

/// Font families installed with the desktop. CJK families are added to the
/// image when a widget uses them, or shows Chinese, Japanese or Korean text.
pub const FONTS: &[&str] = &[
    "Inter",
    "JetBrainsMono Nerd Font",
    "Noto Sans",
    "Noto Serif",
    "Noto Sans Mono",
    "Noto Sans CJK JP",
    "Noto Serif CJK JP",
];

/// The textures (as `recipe::Texture`).
pub const TEXTURES: &[Choice] = &[
    c("none", "Aucune", "None"),
    c("grain", "Grain", "Grain"),
    c("paper", "Papier", "Paper"),
    c("scanlines", "Lignes d'écran", "Scanlines"),
    c("dots", "Trame de points", "Halftone dots"),
    c("lines", "Hachures", "Hatching"),
    c("grid", "Quadrillage", "Grid"),
];

const ALIGN: &[Choice] = &[c("left", "Gauche", "Left"), c("center", "Centre", "Center"), c("right", "Droite", "Right")];

/// Settings every widget has: its card.
pub const COMMON: &[OptSpec] = &[
    o("radius", "cardRadius", OptKind::Int { min: 0, max: 60 }, "", "Arrondi", "Corner radius")
        .hint("Vide : celui des fenêtres.", "Empty: the windows' one."),
    o(
        "opacity",
        "cardOpacity",
        OptKind::Float { min: 0.0, max: 1.0, step: 0.05 },
        "",
        "Opacité du fond",
        "Background opacity",
    )
    .hint("Style verre uniquement. Vide : selon le flou.", "Glass style only. Empty: from the blur setting."),
    o("accent", "accent", OptKind::Color, "", "Couleur d'accent", "Accent color")
        .hint("Vide : celle du thème.", "Empty: the theme's."),
    o("padding", "padding", OptKind::Int { min: 0, max: 48 }, "14", "Marge intérieure", "Padding"),
    o(
        "text_scale",
        "textScale",
        OptKind::Float { min: 0.5, max: 3.0, step: 0.05 },
        "1",
        "Taille du texte",
        "Text size",
    ),
    o("font", "fontFamily", OptKind::Font, "", "Police", "Font").hint("Vide : celle du thème.", "Empty: the theme's."),
    o("color", "fg", OptKind::Color, "", "Couleur du texte", "Text color")
        .hint("Vide : celle du thème.", "Empty: the theme's."),
    o("border", "showBorder", OptKind::Bool, "true", "Bordure", "Border"),
    o("shadow", "shadow", OptKind::Bool, "false", "Ombre portée", "Drop shadow"),
    o("texture", "texture", OptKind::Choice { choices: TEXTURES }, "none", "Texture", "Texture").hint(
        "Un motif sur le fond de la carte (pas en style transparent).",
        "A pattern over the card's background (not in the transparent style).",
    ),
    o(
        "texture_strength",
        "textureStrength",
        OptKind::Float { min: 0.0, max: 1.0, step: 0.05 },
        "0.35",
        "Intensité de la texture",
        "Texture strength",
    ),
];

const CLOCK: &[OptSpec] = &[
    o(
        "layout",
        "layout",
        OptKind::Choice {
            choices: &[
                c("digital", "Numérique", "Digital"),
                c("stacked", "Empilée", "Stacked"),
                c("analog", "À aiguilles", "Analog"),
                c("minimal", "Minimale", "Minimal"),
                c("greeting", "Salutation", "Greeting"),
                c("pixel", "Pixels", "Pixel"),
                c("date", "Grande date", "Big date"),
                c("segments", "Segments", "Segments"),
            ],
        },
        "digital",
        "Disposition",
        "Layout",
    ),
    o("seconds", "seconds", OptKind::Bool, "false", "Secondes", "Seconds"),
    o(
        "hours",
        "hours",
        OptKind::Choice {
            choices: &[c("bar", "Comme la barre", "Like the bar"), c("24", "24 h", "24 h"), c("12", "12 h", "12 h")],
        },
        "bar",
        "Format des heures",
        "Hour format",
    ),
    o("date", "showDate", OptKind::Bool, "true", "Date", "Date"),
    o("date_format", "dateFormat", OptKind::Text, "dddd d MMMM", "Format de la date", "Date format").hint(
        "Codes Qt : d, dd, ddd, dddd, M, MM, MMM, MMMM, yy, yyyy.",
        "Qt codes: d, dd, ddd, dddd, M, MM, MMM, MMMM, yy, yyyy.",
    ),
    o("name", "name", OptKind::Text, "", "Prénom", "Name")
        .hint("Disposition salutation. Vide : celui du compte.", "Greeting layout. Empty: the account's."),
];

const WEATHER: &[OptSpec] = &[
    o("city", "city", OptKind::Text, "", "Ville", "City")
        .hint("Vide : détectée d'après l'adresse IP.", "Empty: found from the IP address."),
    o(
        "units",
        "units",
        OptKind::Choice { choices: &[c("metric", "°C, km/h", "°C, km/h"), c("imperial", "°F, mph", "°F, mph")] },
        "metric",
        "Unités",
        "Units",
    ),
    o("details", "details", OptKind::Bool, "false", "Humidité et vent", "Humidity and wind"),
    o("place", "showPlace", OptKind::Bool, "true", "Nom de la ville", "City name"),
    o("refresh_min", "refreshMin", OptKind::Int { min: 5, max: 180 }, "15", "Actualisation (min)", "Refresh (min)"),
];

const MUSIC: &[OptSpec] = &[
    o(
        "layout",
        "layout",
        OptKind::Choice { choices: &[c("row", "En ligne", "Row"), c("card", "Pochette au-dessus", "Cover on top")] },
        "row",
        "Disposition",
        "Layout",
    ),
    o("player", "player", OptKind::Text, "", "Lecteur préféré", "Preferred player")
        .hint("spotify, firefox, mpv… Vide : celui qui joue.", "spotify, firefox, mpv… Empty: whichever plays."),
    o("art", "showArt", OptKind::Bool, "true", "Pochette", "Cover art"),
    o(
        "art_shape",
        "artShape",
        OptKind::Choice {
            choices: &[c("square", "Carrée", "Square"), c("round", "Ronde", "Round"), c("vinyl", "Vinyle", "Vinyl")],
        },
        "square",
        "Forme de la pochette",
        "Cover shape",
    )
    .hint("Vinyle : un disque qui tourne pendant la lecture.", "Vinyl: a record that spins while playing."),
    o("controls", "controls", OptKind::Bool, "true", "Boutons de lecture", "Playback buttons"),
    o("progress", "progress", OptKind::Bool, "true", "Progression", "Progress"),
];

const SYSMON: &[OptSpec] = &[
    o(
        "metrics",
        "metrics",
        OptKind::Multi {
            choices: &[
                c("cpu", "Processeur", "CPU"),
                c("mem", "Mémoire", "Memory"),
                c("swap", "Swap", "Swap"),
                c("disk", "Disque", "Disk"),
                c("temp", "Température", "Temperature"),
            ],
        },
        "cpu,mem",
        "Mesures",
        "Metrics",
    ),
    o(
        "layout",
        "layout",
        OptKind::Choice {
            choices: &[
                c("bars", "Barres", "Bars"),
                c("rings", "Anneaux", "Rings"),
                c("text", "Chiffres", "Numbers"),
                c("tiles", "Tuiles", "Tiles"),
                c("graph", "Courbes", "Graphs"),
            ],
        },
        "bars",
        "Disposition",
        "Layout",
    ),
    o("interval", "interval", OptKind::Int { min: 1, max: 30 }, "2", "Actualisation (s)", "Refresh (s)"),
    o("disk", "diskPath", OptKind::Text, "/", "Disque mesuré", "Measured disk")
        .hint("Un point de montage : /, /home…", "A mount point: /, /home…"),
];

const CALENDAR: &[OptSpec] = &[
    o(
        "layout",
        "layout",
        OptKind::Choice { choices: &[c("month", "Mois", "Month"), c("week", "Semaine", "Week")] },
        "month",
        "Disposition",
        "Layout",
    )
    .hint("Semaine : les 7 jours en bande, aujourd'hui en avant.", "Week: the 7 days in a strip, today stands out."),
    o(
        "first_day",
        "firstDay",
        OptKind::Choice { choices: &[c("monday", "Lundi", "Monday"), c("sunday", "Dimanche", "Sunday")] },
        "monday",
        "Premier jour",
        "First day",
    ),
    o("header", "header", OptKind::Bool, "true", "Mois et année", "Month and year"),
    o("weekends", "weekends", OptKind::Bool, "true", "Week-ends colorés", "Colored weekends"),
    o("week_numbers", "weekNumbers", OptKind::Bool, "false", "Numéros de semaine", "Week numbers"),
];

const VISUALIZER: &[OptSpec] = &[
    o(
        "style",
        "style",
        OptKind::Choice {
            choices: &[
                c("bars", "Barres", "Bars"),
                c("mirror", "Miroir", "Mirror"),
                c("wave", "Onde", "Wave"),
                c("dots", "Points", "Dots"),
                c("steps", "Marches", "Steps"),
            ],
        },
        "bars",
        "Style",
        "Style",
    ),
    o("symmetric", "symmetric", OptKind::Bool, "false", "Symétrique", "Symmetric")
        .hint("Les basses au milieu, les aigus sur les bords.", "Bass in the middle, treble at the edges."),
    o("bars", "barCount", OptKind::Int { min: 8, max: 96 }, "24", "Nombre de barres", "Number of bars"),
    o("gap", "gap", OptKind::Int { min: 0, max: 12 }, "3", "Espacement", "Spacing"),
    o(
        "sensitivity",
        "sensitivity",
        OptKind::Float { min: 0.2, max: 3.0, step: 0.1 },
        "1",
        "Sensibilité",
        "Sensitivity",
    ),
];

const NOTES: &[OptSpec] = &[
    o("title", "title", OptKind::Text, "", "Titre", "Title"),
    o("text", "text", OptKind::LongText, "", "Texte", "Text"),
    o("align", "align", OptKind::Choice { choices: ALIGN }, "left", "Alignement", "Alignment"),
    o("mono", "mono", OptKind::Bool, "false", "Police mono", "Monospace font"),
    o("vertical", "vertical", OptKind::Bool, "false", "Écriture verticale", "Vertical writing")
        .hint("Lettres de haut en bas, une colonne par ligne.", "Letters top to bottom, a column per line."),
];

const QUOTE: &[OptSpec] = &[
    o("text", "text", OptKind::LongText, "", "Citation", "Quote"),
    o("author", "author", OptKind::Text, "", "Auteur", "Author"),
    o("more", "more", OptKind::LongText, "", "Autres citations", "More quotes")
        .hint("Une par ligne, « texte — auteur » : elles tournent.", "One per line, “text — author”: they take turns."),
    o("every_min", "everyMin", OptKind::Int { min: 1, max: 1440 }, "60", "Rotation (min)", "Rotate (min)"),
    o("align", "align", OptKind::Choice { choices: ALIGN }, "left", "Alignement", "Alignment"),
    o("vertical", "vertical", OptKind::Bool, "false", "Écriture verticale", "Vertical writing")
        .hint("Lettres de haut en bas, une colonne par ligne.", "Letters top to bottom, a column per line."),
];

const IMAGE: &[OptSpec] = &[
    o("path", "source", OptKind::Image, "", "Image", "Image"),
    o(
        "fit",
        "fit",
        OptKind::Choice {
            choices: &[
                c("cover", "Remplir", "Fill"),
                c("contain", "Entière", "Whole"),
                c("stretch", "Étirer", "Stretch"),
            ],
        },
        "cover",
        "Cadrage",
        "Fit",
    ),
    o("circle", "circle", OptKind::Bool, "false", "En cercle", "Circle"),
];

const LAUNCHER: &[OptSpec] = &[
    o("apps", "apps", OptKind::Apps, "terminal,browser,files", "Applications", "Applications"),
    o("columns", "columns", OptKind::Int { min: 1, max: 10 }, "3", "Colonnes", "Columns"),
    o("icon_size", "iconSize", OptKind::Int { min: 16, max: 128 }, "44", "Taille des icônes", "Icon size"),
    o("labels", "labels", OptKind::Bool, "true", "Noms", "Names"),
];

const BATTERY: &[OptSpec] = &[
    o(
        "layout",
        "layout",
        OptKind::Choice {
            choices: &[c("ring", "Anneau", "Ring"), c("bar", "Barre", "Bar"), c("text", "Chiffre", "Number")],
        },
        "ring",
        "Disposition",
        "Layout",
    ),
    o("time", "showTime", OptKind::Bool, "true", "Temps restant", "Time left"),
];

const SYSINFO: &[OptSpec] = &[
    o(
        "lines",
        "lines",
        OptKind::Multi {
            choices: &[
                c("os", "Système", "OS"),
                c("kernel", "Noyau", "Kernel"),
                c("uptime", "Allumé depuis", "Uptime"),
                c("packages", "Paquets", "Packages"),
                c("desktop", "Bureau", "Desktop"),
                c("shell", "Shell", "Shell"),
                c("host", "Machine", "Host"),
                c("user", "Utilisateur", "User"),
            ],
        },
        "os,kernel,uptime,packages",
        "Lignes",
        "Lines",
    ),
    o("logo", "logo", OptKind::Bool, "true", "Logo", "Logo"),
];

const WORKSPACES: &[OptSpec] = &[
    o(
        "style",
        "style",
        OptKind::Choice {
            choices: &[
                c("numbers", "Numéros", "Numbers"),
                c("dots", "Points", "Dots"),
                c("pills", "Pastilles", "Pills"),
            ],
        },
        "numbers",
        "Style",
        "Style",
    ),
    o("count", "count", OptKind::Int { min: 1, max: 10 }, "5", "Nombre", "Count"),
    o("vertical", "vertical", OptKind::Bool, "false", "Vertical", "Vertical"),
];

const PROFILE: &[OptSpec] = &[
    o("avatar", "avatar", OptKind::Image, "", "Photo", "Picture").hint("Vide : les initiales.", "Empty: the initials."),
    o("name", "name", OptKind::Text, "", "Nom affiché", "Shown name")
        .hint("Vide : celui du compte.", "Empty: the account's."),
    o(
        "subtitle",
        "subtitle",
        OptKind::Choice {
            choices: &[
                c("greeting", "Salutation", "Greeting"),
                c("uptime", "Allumé depuis", "Uptime"),
                c("host", "Nom de la machine", "Host name"),
                c("none", "Rien", "Nothing"),
            ],
        },
        "greeting",
        "Sous-titre",
        "Subtitle",
    ),
    o("buttons", "buttons", OptKind::Bool, "true", "Boutons", "Buttons")
        .hint("Verrouiller la session et éteindre.", "Lock the session and power off."),
];

const ACTIVITY: &[OptSpec] = &[
    o(
        "source",
        "source",
        OptKind::Choice {
            choices: &[
                c("git", "Dépôts git de ce PC", "Git repositories on this PC"),
                c("github", "Profil GitHub", "GitHub profile"),
            ],
        },
        "git",
        "Source",
        "Source",
    ),
    o("user", "user", OptKind::Text, "", "Compte GitHub", "GitHub account")
        .hint("Source GitHub : le nom du compte, public.", "GitHub source: the account name, public."),
    o("folder", "folder", OptKind::Text, "~", "Dossier des dépôts", "Repositories folder")
        .hint("Source git : cherché sur 4 niveaux.", "Git source: searched 4 levels deep."),
    o("author", "author", OptKind::Text, "", "Auteur des commits", "Commit author")
        .hint("Source git. Vide : l'e-mail de git config.", "Git source. Empty: the git config email."),
    o("weeks", "weeks", OptKind::Int { min: 4, max: 53 }, "18", "Semaines", "Weeks"),
    o(
        "shape",
        "shape",
        OptKind::Choice { choices: &[c("square", "Carrés", "Squares"), c("round", "Ronds", "Dots")] },
        "square",
        "Forme des cases",
        "Cell shape",
    ),
    o("title", "title", OptKind::Text, "", "Titre", "Title"),
    o("summary", "summary", OptKind::Bool, "true", "Total", "Total"),
    o("legend", "legend", OptKind::Bool, "false", "Légende", "Legend"),
    o("refresh_min", "refreshMin", OptKind::Int { min: 5, max: 720 }, "30", "Actualisation (min)", "Refresh (min)"),
];

/// The settings of a kind of widget, without the common ones.
pub fn options(kind: WidgetKind) -> &'static [OptSpec] {
    match kind {
        WidgetKind::Clock => CLOCK,
        WidgetKind::Weather => WEATHER,
        WidgetKind::Music => MUSIC,
        WidgetKind::Sysmon => SYSMON,
        WidgetKind::Calendar => CALENDAR,
        WidgetKind::Visualizer => VISUALIZER,
        WidgetKind::Notes => NOTES,
        WidgetKind::Quote => QUOTE,
        WidgetKind::Image => IMAGE,
        WidgetKind::Launcher => LAUNCHER,
        WidgetKind::Battery => BATTERY,
        WidgetKind::Sysinfo => SYSINFO,
        WidgetKind::Workspaces => WORKSPACES,
        WidgetKind::Profile => PROFILE,
        WidgetKind::Activity => ACTIVITY,
    }
}

/// Every setting of a widget: its kind's, then the card's.
pub fn all_options(kind: WidgetKind) -> impl Iterator<Item = &'static OptSpec> {
    options(kind).iter().chain(COMMON.iter())
}

pub fn spec(kind: WidgetKind, key: &str) -> Option<&'static OptSpec> {
    all_options(kind).find(|s| s.key == key)
}

/// A widget's value for a setting: its own, or the default.
pub fn value<'a>(w: &'a Widget, spec: &'static OptSpec) -> &'a str {
    w.options.get(spec.key).map(|s| s.trim()).unwrap_or(spec.default)
}

/// Default size (fraction of the screen) of a new widget.
pub fn default_size(kind: WidgetKind) -> (f32, f32) {
    match kind {
        WidgetKind::Clock => (0.14, 0.15),
        WidgetKind::Weather => (0.16, 0.15),
        WidgetKind::Music => (0.2, 0.14),
        WidgetKind::Sysmon => (0.16, 0.2),
        WidgetKind::Calendar => (0.15, 0.25),
        WidgetKind::Visualizer => (0.25, 0.12),
        WidgetKind::Notes => (0.15, 0.18),
        WidgetKind::Quote => (0.22, 0.1),
        WidgetKind::Image => (0.14, 0.2),
        WidgetKind::Launcher => (0.16, 0.2),
        WidgetKind::Battery => (0.1, 0.16),
        WidgetKind::Sysinfo => (0.2, 0.18),
        WidgetKind::Workspaces => (0.18, 0.07),
        WidgetKind::Profile => (0.2, 0.12),
        WidgetKind::Activity => (0.24, 0.16),
    }
}

/// Why a value does not fit its setting (FR, EN), if it does not.
pub fn check(spec: &OptSpec, value: &str) -> Option<(String, String)> {
    let v = value.trim();
    if v.is_empty() {
        return None;
    }
    let err = |fr: String, en: String| Some((fr, en));
    match spec.kind {
        OptKind::Bool if v != "true" && v != "false" => {
            err("true ou false attendu".into(), "true or false expected".into())
        }
        OptKind::Int { min, max } => match v.parse::<i64>() {
            Ok(n) if (min..=max).contains(&n) => None,
            _ => err(
                format!("un nombre entier de {min} à {max} attendu"),
                format!("a whole number from {min} to {max} expected"),
            ),
        },
        OptKind::Float { min, max, .. } => match v.parse::<f64>() {
            Ok(n) if n.is_finite() && n >= min && n <= max => None,
            _ => err(format!("un nombre de {min} à {max} attendu"), format!("a number from {min} to {max} expected")),
        },
        OptKind::Choice { choices } if !choices.iter().any(|ch| ch.value == v) => {
            let list = choices.iter().map(|ch| ch.value).collect::<Vec<_>>().join(", ");
            err(format!("une de ces valeurs attendue : {list}"), format!("one of these expected: {list}"))
        }
        OptKind::Multi { choices } => {
            let bad: Vec<&str> = v
                .split(',')
                .map(str::trim)
                .filter(|p| !p.is_empty() && !choices.iter().any(|ch| ch.value == *p))
                .collect();
            if bad.is_empty() {
                None
            } else {
                let list = choices.iter().map(|ch| ch.value).collect::<Vec<_>>().join(", ");
                err(
                    format!("inconnu : {} (choix : {list})", bad.join(", ")),
                    format!("unknown: {} (choices: {list})", bad.join(", ")),
                )
            }
        }
        OptKind::Color if crate::color::Rgba::parse(v).is_none() => {
            err("une couleur #rrggbb attendue".into(), "a #rrggbb color expected".into())
        }
        _ => None,
    }
}

/// The items of a comma-separated value.
pub fn list(value: &str) -> Vec<&str> {
    value.split(',').map(str::trim).filter(|s| !s.is_empty()).collect()
}

/// A QML literal for a valid value.
pub fn qml_literal(spec: &OptSpec, value: &str) -> String {
    let v = value.trim();
    match spec.kind {
        OptKind::Bool => (v == "true").to_string(),
        OptKind::Int { .. } => v.parse::<i64>().unwrap_or(0).to_string(),
        OptKind::Float { .. } => {
            let n = v.parse::<f64>().unwrap_or(0.0);
            format!("{n}")
        }
        // QML reads `#aarrggbb`.
        OptKind::Color => match crate::color::Rgba::parse(v) {
            Some(c) => format!("\"#{:02x}{:02x}{:02x}{:02x}\"", c.a, c.r, c.g, c.b),
            None => "\"\"".into(),
        },
        OptKind::Multi { .. } => {
            format!(
                "[{}]",
                list(v).iter().map(|s| format!("\"{}\"", crate::gen::esc(s))).collect::<Vec<_>>().join(", ")
            )
        }
        _ => format!("\"{}\"", crate::gen::esc(v)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_fit_their_settings() {
        for kind in WidgetKind::ALL {
            let mut keys = std::collections::HashSet::new();
            for s in all_options(*kind) {
                assert!(keys.insert(s.key), "{kind}: {} twice", s.key);
                assert!(check(s, s.default).is_none(), "{kind}.{}: default {:?}", s.key, s.default);
                assert!(!s.qml.is_empty());
            }
        }
    }

    #[test]
    fn docs_list_every_setting() {
        let doc = include_str!("../../../docs/recipe.md").replace("\r\n", "\n");
        let section = &doc[doc.find("## `[[widgets]]`").unwrap()..doc.find("## `[[startup]]`").unwrap()];
        let table = |title: &str| {
            let start = section.find(title).unwrap_or_else(|| panic!("{title} missing in docs/recipe.md"));
            let rest = &section[start + title.len()..];
            rest[..rest.find("\n**").unwrap_or(rest.len())].to_string()
        };
        for kind in WidgetKind::ALL {
            let t = table(&format!("**`{kind}`**"));
            for sp in options(*kind) {
                assert!(t.contains(&format!("| `{}` |", sp.key)), "docs/recipe.md: {kind}.{} missing", sp.key);
            }
        }
        let t = table("**Every widget (its card)**");
        for sp in COMMON {
            assert!(t.contains(&format!("| `{}` |", sp.key)), "docs/recipe.md: {} missing", sp.key);
        }
    }

    #[test]
    fn texture_choices_follow_the_recipe() {
        let names: Vec<&str> = TEXTURES.iter().map(|ch| ch.value).collect();
        let all: Vec<&str> = crate::recipe::Texture::ALL.iter().map(|t| t.as_str()).collect();
        assert_eq!(names, all);
    }

    #[test]
    fn checks_values() {
        let sp = spec(WidgetKind::Sysmon, "interval").unwrap();
        assert!(check(sp, "5").is_none());
        assert!(check(sp, "0").is_some() && check(sp, "x").is_some());
        let sp = spec(WidgetKind::Sysmon, "metrics").unwrap();
        assert!(check(sp, "cpu, temp").is_none());
        assert!(check(sp, "cpu,gpu").is_some());
        assert_eq!(qml_literal(sp, "cpu, temp"), "[\"cpu\", \"temp\"]");
        let sp = spec(WidgetKind::Clock, "accent").unwrap();
        assert!(check(sp, "#ff00aa").is_none() && check(sp, "pink").is_some());
        assert_eq!(qml_literal(sp, "#ff00aa80"), "\"#80ff00aa\"");
        assert_eq!(qml_literal(spec(WidgetKind::Clock, "text_scale").unwrap(), "1.50"), "1.5");
    }
}
