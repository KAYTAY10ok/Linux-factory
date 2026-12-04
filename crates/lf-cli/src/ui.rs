//! Terminal output helpers: language, colors, issue printing.

use lf_core::validate::{Issue, Level};
use lf_core::Lang;
use std::io::IsTerminal;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::OnceLock;

// 0 = not chosen yet, 1 = fr, 2 = en. Changeable at runtime (wizard).
static LANG: AtomicU8 = AtomicU8::new(0);

pub fn set_lang(lang: Lang) {
    LANG.store(if lang == Lang::En { 2 } else { 1 }, Ordering::Relaxed);
}

pub fn lang() -> Lang {
    match LANG.load(Ordering::Relaxed) {
        1 => Lang::Fr,
        2 => Lang::En,
        _ => {
            let env = std::env::var("LF_LANG")
                .or_else(|_| std::env::var("LC_ALL"))
                .or_else(|_| std::env::var("LC_MESSAGES"))
                .or_else(|_| std::env::var("LANG"))
                .ok();
            let l = Lang::detect(env.as_deref());
            set_lang(l);
            l
        }
    }
}

/// Pick the French or English text.
pub fn t<'a>(fr: &'a str, en: &'a str) -> &'a str {
    match lang() {
        Lang::Fr => fr,
        Lang::En => en,
    }
}

pub fn color_enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("NO_COLOR").is_none() && std::io::stdout().is_terminal())
}

fn paint(code: &str, s: &str) -> String {
    if color_enabled() {
        format!("\x1b[{code}m{s}\x1b[0m")
    } else {
        s.to_string()
    }
}
pub fn bold(s: &str) -> String {
    paint("1", s)
}
pub fn dim(s: &str) -> String {
    paint("2", s)
}
pub fn red(s: &str) -> String {
    paint("31", s)
}
pub fn green(s: &str) -> String {
    paint("32", s)
}
pub fn yellow(s: &str) -> String {
    paint("33", s)
}
pub fn cyan(s: &str) -> String {
    paint("36", s)
}

pub fn title(s: &str) {
    println!("\n{}", bold(&cyan(&format!("▌ {s}"))));
}

pub fn ok(s: &str) {
    println!("{} {s}", green("✔"));
}

pub fn print_issues(issues: &[Issue]) {
    if issues.is_empty() {
        ok(t("Recette valide, aucun problème.", "Recipe is valid, no issues."));
        return;
    }
    for i in issues {
        let (mark, path) = match i.level {
            Level::Error => (red("✖"), red(&i.path)),
            Level::Warning => (yellow("!"), yellow(&i.path)),
            Level::Info => (cyan("i"), cyan(&i.path)),
        };
        println!("{mark} {path} {}", i.message(lang()));
    }
    let n = |l: Level| issues.iter().filter(|i| i.level == l).count();
    println!(
        "{}",
        dim(&format!(
            "{} {}, {} {}, {} info",
            n(Level::Error),
            t("erreur(s)", "error(s)"),
            n(Level::Warning),
            t("avertissement(s)", "warning(s)"),
            n(Level::Info)
        ))
    );
}

pub fn human_size(bytes: u64) -> String {
    let mut v = bytes as f64;
    for unit in ["o", "Kio", "Mio", "Gio"] {
        if v < 1024.0 {
            return format!("{v:.1} {unit}");
        }
        v /= 1024.0;
    }
    format!("{v:.1} Tio")
}
