//! Render a theme to a directory: cargo run -p lf-core --example dump -- <theme> <distro> <dir>
use lf_core::gen::{render, RenderOptions};
use lf_core::{Catalog, Recipe};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let theme = args.get(1).map(String::as_str).unwrap_or("catppuccin");
    let mut r = Recipe::from_theme(theme);
    if let Some(d) = args.get(2) {
        r.base.distro = d.parse().unwrap();
    }
    r.users[0].password = Some("factory".into());
    let dir = args.get(3).cloned().unwrap_or_else(|| "/tmp/lf-dump".into());
    let ctx = render(&r, Catalog::get(), &RenderOptions { width: 640, height: 360, ..Default::default() }).unwrap();
    ctx.write_to(std::path::Path::new(&dir)).unwrap();
    for i in &ctx.issues {
        println!("[{:?}] {}", i.level, i.fr);
    }
    println!("{} files written to {dir}", ctx.files.len());
}
