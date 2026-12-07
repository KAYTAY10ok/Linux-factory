//! Dotted paths into a recipe (`users.0.name`, `system.kernel.cmdline`), shared by
//! `lf get` / `lf set` and the editor console.
//!
//! Assignments:
//! - `key=value` sets a value (JSON, or a plain string);
//! - `key+=a,b` appends to a list (without duplicates);
//! - `key-=a,b` removes from a list, or removes keys from a table.

use crate::catalog::Lang;
use crate::recipe::Recipe;
use serde_json::Value;

fn t(lang: Lang, fr: &str, en: &str) -> String {
    match lang {
        Lang::Fr => fr.to_string(),
        Lang::En => en.to_string(),
    }
}

/// Free-form tables: what follows them is one key, dots included
/// (`system.kernel.sysctl.vm.swappiness` → key `vm.swappiness`).
const TABLES: &[&str] = &["system.kernel.sysctl", "system.environment", "packages.extra"];

/// Split a path into keys. `[...]` or `"..."` keep dots inside one key.
pub fn segments(path: &str) -> Vec<String> {
    for t in TABLES {
        if let Some(rest) = path.strip_prefix(t).and_then(|r| r.strip_prefix('.')) {
            let mut v: Vec<String> = t.split('.').map(String::from).collect();
            v.push(rest.trim_matches(|c| c == '"' || c == '[' || c == ']').to_string());
            return v;
        }
    }
    let mut out = vec![];
    let mut cur = String::new();
    let mut quote: Option<char> = None;
    for c in path.chars() {
        match (quote, c) {
            (Some(q), c) if c == q => quote = None,
            (Some(_), c) => cur.push(c),
            (None, '"') => quote = Some('"'),
            (None, '[') => {
                if !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
                quote = Some(']');
            }
            (None, '.') => {
                if !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
            }
            (None, c) => cur.push(c),
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// Navigate a dotted path in a JSON value.
pub fn lookup<'a>(v: &'a mut Value, path: &str, lang: Lang) -> Result<&'a mut Value, String> {
    let mut cur = v;
    for part in segments(path) {
        let part = part.as_str();
        cur = match cur {
            Value::Object(m) => m
                .get_mut(part)
                .ok_or_else(|| format!("{} `{part}` ({path})", t(lang, "clé inconnue", "unknown key")))?,
            Value::Array(a) => {
                let i: usize =
                    part.parse().map_err(|_| format!("`{part}`: {}", t(lang, "index attendu", "index expected")))?;
                let len = a.len();
                a.get_mut(i).ok_or_else(|| format!("index {i} ≥ {len} ({path})"))?
            }
            _ => return Err(format!("`{path}`: {}", t(lang, "pas un objet", "not an object"))),
        };
    }
    Ok(cur)
}

/// The value at `path`; a missing last key of a table is created with `empty`.
fn slot_or_create<'a>(v: &'a mut Value, path: &str, empty: Value, lang: Lang) -> Result<&'a mut Value, String> {
    let mut segs = segments(path);
    let leaf = segs.pop().ok_or_else(|| format!("`{path}`: {}", t(lang, "clé vide", "empty key")))?;
    let mut slot = v;
    for part in &segs {
        slot = lookup(slot, &format!("[{part}]"), lang)?;
    }
    if let Value::Object(m) = slot {
        m.entry(leaf.clone()).or_insert(empty);
    }
    lookup(slot, &format!("[{leaf}]"), lang)
}

/// A value typed on the command line: JSON when it parses, a string otherwise.
pub fn parse_value(s: &str) -> Value {
    if let Ok(v) = serde_json::from_str(s) {
        return v;
    }
    // `[vm, amd]`: a list of bare words.
    if let Some(inner) = s.trim().strip_prefix('[').and_then(|r| r.strip_suffix(']')) {
        return Value::Array(
            inner
                .split(',')
                .map(str::trim)
                .filter(|w| !w.is_empty())
                .map(|w| parse_value(w.trim_matches(['"', '\''])))
                .collect(),
        );
    }
    Value::String(s.to_string())
}

/// Value at `key` (the whole recipe when `None`).
pub fn get(recipe: &Recipe, key: Option<&str>, lang: Lang) -> Result<Value, String> {
    let mut v = serde_json::to_value(recipe).map_err(|e| e.to_string())?;
    match key.filter(|k| !k.is_empty()) {
        Some(k) => lookup(&mut v, k, lang).cloned(),
        None => Ok(v),
    }
}

/// Apply `key=value`, `key+=a,b` and `key-=a,b` assignments and return the new recipe.
pub fn apply(recipe: &Recipe, assignments: &[String], lang: Lang) -> Result<Recipe, String> {
    let mut v = serde_json::to_value(recipe).map_err(|e| e.to_string())?;
    for a in assignments {
        if let Some((k, val)) = a.split_once("+=") {
            let k = k.trim();
            let target = slot_or_create(&mut v, k, Value::Array(vec![]), lang)?;
            let arr =
                target.as_array_mut().ok_or_else(|| format!("`{k}`: {}", t(lang, "pas une liste", "not a list")))?;
            for item in val.split(',').map(str::trim).filter(|s| !s.is_empty()) {
                let item = parse_value(item);
                if !arr.contains(&item) {
                    arr.push(item);
                }
            }
        } else if let Some((k, val)) = a.split_once("-=") {
            let k = k.trim();
            let items: Vec<&str> = val.split(',').map(str::trim).filter(|s| !s.is_empty()).collect();
            match lookup(&mut v, k, lang)? {
                Value::Array(arr) => {
                    let remove: Vec<Value> = items.iter().map(|s| parse_value(s)).collect();
                    arr.retain(|x| !remove.contains(x));
                }
                Value::Object(m) => {
                    for key in items {
                        m.remove(key);
                    }
                }
                _ => return Err(format!("`{k}`: {}", t(lang, "pas une liste", "not a list"))),
            }
        } else if let Some((k, val)) = a.split_once('=') {
            let k = k.trim();
            // Optional fields (password…) and table entries may be absent: create them.
            let string_table = ["system.kernel.sysctl.", "system.environment."].iter().any(|t| k.starts_with(t));
            let slot = slot_or_create(&mut v, k, Value::Null, lang)?;
            if string_table {
                *slot = Value::String(val.to_string());
                continue;
            }
            // Keep strings as strings: `hostname=123` must not become a number.
            *slot = match (&*slot, parse_value(val)) {
                (Value::String(_), Value::Number(_) | Value::Bool(_)) => Value::String(val.to_string()),
                (_, parsed) => parsed,
            };
        } else {
            return Err(format!("`{a}`: {}", t(lang, "format attendu clé=valeur", "expected key=value")));
        }
    }
    let mut r: Recipe =
        serde_json::from_value(v).map_err(|e| format!("{}: {e}", t(lang, "valeur invalide", "invalid value")))?;
    r.normalize();
    Ok(r)
}

#[cfg(test)]
mod tests {
    #[test]
    fn bare_word_lists() {
        assert_eq!(parse_value("[vm, amd]"), serde_json::json!(["vm", "amd"]));
        assert_eq!(parse_value("[]"), serde_json::json!([]));
        assert_eq!(parse_value("[1, 2]"), serde_json::json!([1, 2]));
        assert_eq!(parse_value("plain"), serde_json::json!("plain"));
    }

    use super::*;

    #[test]
    fn set_get_and_lists() {
        let r = Recipe::from_theme("nord");
        let r = apply(
            &r,
            &[
                "users.0.name=alice".into(),
                "appearance.windows.rounding=0".into(),
                "system.kernel.cmdline+=mitigations=auto,nowatchdog".into(),
                "system.environment.EDITOR=nvim".into(),
                "system.kernel.sysctl.vm.swappiness=10".into(),
                "packages.extra.arch+=htop".into(),
                "base.hostname=1234".into(),
                "system.graphics.drivers-=vm".into(),
            ],
            Lang::En,
        )
        .unwrap();
        assert_eq!(r.users[0].name, "alice");
        assert_eq!(r.appearance.windows.rounding, 0);
        assert_eq!(r.system.kernel.cmdline, vec!["mitigations=auto", "nowatchdog"]);
        assert_eq!(r.system.environment.get("EDITOR").map(String::as_str), Some("nvim"));
        assert_eq!(r.base.hostname, "1234");
        assert_eq!(r.system.kernel.sysctl.get("vm.swappiness").map(String::as_str), Some("10"));
        assert_eq!(segments("users[0].name"), ["users", "0", "name"]);
        assert_eq!(segments("a.\"b.c\".d"), ["a", "b.c", "d"]);
        assert!(!r.system.graphics.drivers.contains(&crate::recipe::GpuDriver::Vm));
        let r = apply(&r, &["system.environment-=EDITOR".into()], Lang::En).unwrap();
        assert!(r.system.environment.is_empty());
        assert_eq!(get(&r, Some("users.0.name"), Lang::En).unwrap(), Value::String("alice".into()));
        assert!(get(&r, Some("nope.x"), Lang::En).is_err());
        assert!(apply(&r, &["system.network.manager=bogus".into()], Lang::En).is_err());
    }
}
