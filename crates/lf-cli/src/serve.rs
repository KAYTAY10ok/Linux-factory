//! `lf serve`: the JSON API over HTTP (POST /api/<command>) and, optionally,
//! the web build of the visual editor. Listens on localhost only by default.

use crate::ui::{self, t};
use anyhow::{anyhow, Result};
use lf_core::api;
use std::io::Read;
use std::path::{Component, Path, PathBuf};
use tiny_http::{Header, Method, Request, Response, Server};

const MAX_BODY: u64 = 64 * 1024 * 1024;

fn header(k: &str, v: &str) -> Header {
    Header::from_bytes(k.as_bytes(), v.as_bytes()).expect("valid header")
}

fn mime(path: &Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()).unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "json" => "application/json",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "woff2" => "font/woff2",
        "ico" => "image/x-icon",
        _ => "application/octet-stream",
    }
}

/// Resolve a URL path inside `root`, refusing `..` escapes.
fn static_file(root: &Path, url_path: &str) -> Option<PathBuf> {
    let rel = url_path.split(['?', '#']).next().unwrap_or("").trim_start_matches('/');
    let rel = Path::new(if rel.is_empty() { "index.html" } else { rel });
    if rel.components().any(|c| !matches!(c, Component::Normal(_))) {
        return None;
    }
    let p = root.join(rel);
    if p.is_file() {
        Some(p)
    } else {
        // Single page app: unknown routes fall back to index.html.
        Some(root.join("index.html")).filter(|p| p.is_file())
    }
}

fn handle(mut req: Request, static_dir: Option<&Path>, allowed_origin: &str) {
    let url = req.url().to_string();
    let method = req.method().clone();
    // Only same-origin pages (the editor we serve, or the Vite dev server) may call the API.
    let origin = req.headers().iter().find(|h| h.field.equiv("Origin")).map(|h| h.value.to_string());
    let origin_ok = origin.as_deref().is_none_or(|o| {
        o == allowed_origin
            || o.starts_with("http://localhost:")
            || o.starts_with("http://127.0.0.1:")
            || o == "tauri://localhost"
    });

    if let Some(cmd) = url.strip_prefix("/api/") {
        let cmd = cmd.split('?').next().unwrap_or("").to_string();
        let cors = origin.clone().filter(|_| origin_ok).unwrap_or_else(|| allowed_origin.to_string());
        if method == Method::Options {
            let _ = req.respond(
                Response::empty(204)
                    .with_header(header("Access-Control-Allow-Origin", &cors))
                    .with_header(header("Access-Control-Allow-Methods", "POST, OPTIONS"))
                    .with_header(header("Access-Control-Allow-Headers", "Content-Type")),
            );
            return;
        }
        if !origin_ok {
            let _ = req.respond(Response::from_string("forbidden origin").with_status_code(403));
            return;
        }
        if method != Method::Post {
            let _ = req.respond(Response::from_string("use POST").with_status_code(405));
            return;
        }
        let mut body = String::new();
        if req.as_reader().take(MAX_BODY).read_to_string(&mut body).is_err() {
            let _ = req.respond(Response::from_string("bad body").with_status_code(400));
            return;
        }
        let args = if body.trim().is_empty() {
            serde_json::Value::Null
        } else {
            serde_json::from_str(&body).unwrap_or(serde_json::Value::Null)
        };
        let (status, payload) = match api::dispatch(&cmd, args) {
            Ok(v) => (200, serde_json::json!({ "ok": true, "data": v })),
            Err(e) => (200, serde_json::json!({ "ok": false, "error": e })),
        };
        let _ = req.respond(
            Response::from_string(payload.to_string())
                .with_status_code(status)
                .with_header(header("Content-Type", "application/json"))
                .with_header(header("Access-Control-Allow-Origin", &cors)),
        );
        return;
    }

    if let Some(root) = static_dir {
        if method == Method::Get {
            if let Some(p) = static_file(root, &url) {
                if let Ok(bytes) = std::fs::read(&p) {
                    let _ = req.respond(Response::from_data(bytes).with_header(header("Content-Type", mime(&p))));
                    return;
                }
            }
        }
    }
    let _ = req.respond(Response::from_string("Linux Factory API — POST /api/<command>").with_status_code(404));
}

pub fn serve(host: &str, port: u16, static_dir: Option<PathBuf>, open_browser: bool) -> Result<()> {
    let server = Server::http((host, port)).map_err(|e| anyhow!("{host}:{port}: {e}"))?;
    let url = format!("http://{}:{port}", if host == "0.0.0.0" { "127.0.0.1" } else { host });
    if host != "127.0.0.1" && host != "localhost" {
        println!(
            "{} {}",
            ui::yellow("!"),
            t("Le serveur est accessible depuis le réseau.", "The server is reachable from the network.")
        );
    }
    ui::ok(&format!("{} {url}", t("Serveur Linux Factory sur", "Linux Factory server on")));
    match &static_dir {
        Some(d) => println!("{} {}", ui::dim(t("Éditeur :", "Editor:")), d.display()),
        None => println!("{}", ui::dim("API: POST /api/<command>")),
    }
    println!("{}", ui::dim(t("Ctrl+C pour arrêter.", "Ctrl+C to stop.")));
    if open_browser {
        open_url(&url);
    }
    let static_dir = std::sync::Arc::new(static_dir);
    for req in server.incoming_requests() {
        let dir = static_dir.clone();
        let origin = url.clone();
        // Builds run in background threads inside the API; requests are short.
        std::thread::spawn(move || handle(req, dir.as_deref(), &origin));
    }
    Ok(())
}

fn open_url(url: &str) {
    let r = if cfg!(target_os = "windows") {
        std::process::Command::new("cmd").args(["/C", "start", "", url]).spawn()
    } else if cfg!(target_os = "macos") {
        std::process::Command::new("open").arg(url).spawn()
    } else {
        std::process::Command::new("xdg-open").arg(url).spawn()
    };
    if r.is_err() {
        println!("{} {url}", t("Ouvre", "Open"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn static_paths_stay_inside_root() {
        let root = std::env::temp_dir().join("lf-serve-test");
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("index.html"), "x").unwrap();
        assert_eq!(static_file(&root, "/"), Some(root.join("index.html")));
        assert_eq!(static_file(&root, "/../etc/passwd"), None);
        assert_eq!(static_file(&root, "/some/route"), Some(root.join("index.html")));
    }
}
