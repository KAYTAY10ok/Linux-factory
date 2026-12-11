//! `lf` — the Linux Factory command line.

mod serve;
mod ui;
mod wizard;

use anyhow::{anyhow, bail, Context, Result};
use clap::{Parser, Subcommand, ValueEnum};
use lf_core::build::{self, Runner};
use lf_core::recipe::*;
use lf_core::usb::Purpose;
use lf_core::validate::{self, has_errors};
use lf_core::{api, host, resolve, vm, Catalog, Lang};
use serde_json::Value;
use std::path::{Path, PathBuf};
use ui::t;

#[derive(Parser)]
#[command(
    name = "lf",
    version,
    about = "Linux Factory — build your own customized Linux (Arch, Debian, Ubuntu, Fedora)",
    long_about = "Linux Factory — build your own customized Linux.\n\
                  Construis ta propre distribution Linux personnalisée.\n\n\
                  Quick start / Démarrage rapide:\n  \
                  lf wizard                  interactive assistant / assistant interactif\n  \
                  lf build my-os.lf.toml     build the image / construire l'image\n  \
                  lf run my-os.lf.toml       test it in a VM / tester en VM\n  \
                  lf gui                     visual editor / éditeur visuel"
)]
struct Cli {
    /// Interface language (fr|en). Default: from LANG.
    #[arg(long, global = true)]
    lang: Option<Lang>,
    #[command(subcommand)]
    command: Cmd,
}

#[derive(Clone, Copy, ValueEnum)]
enum ListWhat {
    Distros,
    Themes,
    Packs,
    Apps,
    Categories,
    Wallpapers,
    Modules,
    Widgets,
    /// Allowed values of every option / Valeurs possibles de chaque option
    Options,
}

#[derive(Subcommand)]
enum Cmd {
    /// Interactive assistant that creates a recipe / Assistant interactif
    Wizard {
        /// Output file (default: <name>.lf.toml)
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
    /// Create a recipe from options, without questions (script mode) / Créer une recette sans questions
    #[command(alias = "new")]
    Init(Box<InitArgs>),
    /// Change values in a recipe: key=value, list+=item, list-=item / Modifier une recette
    Set {
        recipe: PathBuf,
        /// e.g. appearance.windows.rounding=0 bar.position=bottom packages.packs+=cyber-recon
        #[arg(required = true)]
        assignments: Vec<String>,
    },
    /// Print a recipe value (or the whole recipe as JSON) / Lire une valeur
    Get { recipe: PathBuf, key: Option<String> },
    /// Apply a theme preset (appearance, bar, widgets…) to a recipe / Appliquer un thème
    Theme { recipe: PathBuf, theme: String },
    /// Share themes: community gallery, your library, export, import / Galerie et partage de thèmes
    Gallery {
        #[command(subcommand)]
        cmd: Option<GalleryCmd>,
    },
    /// Import the dotfiles of this computer into a recipe / Importer tes dotfiles
    Dotfiles {
        #[command(subcommand)]
        cmd: DotfilesCmd,
    },
    /// Import a recipe written in JSON or TOML, whole or partial (file or https:// address) / Importer une recette JSON ou TOML
    Import {
        /// File (.json, .toml) or https:// address / Fichier ou adresse https://
        source: String,
        /// Recipe written (default: <name>.lf.toml; .json keeps JSON)
        #[arg(short, long)]
        output: Option<PathBuf>,
        /// Start from this theme: the keys of the file go over it / Partir de ce thème
        #[arg(long)]
        theme: Option<String>,
        /// Overwrite the output file / Écraser le fichier de sortie
        #[arg(long)]
        force: bool,
    },
    /// Write a recipe as JSON or TOML / Exporter une recette en JSON ou TOML
    Export {
        recipe: PathBuf,
        #[arg(long, value_enum, default_value = "json")]
        format: ExportFormat,
        /// Output file (default: standard output)
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
    /// Print the JSON Schema of recipes (for editors) / Schéma JSON des recettes
    Schema,
    /// Check a recipe / Vérifier une recette
    Validate { recipe: PathBuf },
    /// Show the packages that will be installed, per source / Paquets résolus
    Packages { recipe: PathBuf },
    /// Show the system architecture, layer by layer / Architecture du système, couche par couche
    Stack {
        recipe: PathBuf,
        /// Machine-readable output
        #[arg(long)]
        json: bool,
        /// Also list packages, units and files of each component
        #[arg(short, long)]
        verbose: bool,
    },
    /// Write the build context (mkosi project + configuration) / Générer le contexte de build
    Render {
        recipe: PathBuf,
        /// Output directory (default: ~/LinuxFactory/<name>)
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
    /// Build the image: VM disk, ISO or USB stick image / Construire l'image (VM, ISO, clé USB)
    Build {
        recipe: PathBuf,
        /// Override the recipe's output: vm, iso, usb / Remplacer la sortie de la recette
        #[arg(long)]
        target: Option<OutputTarget>,
        /// How to run mkosi: auto, native (Linux), docker, podman
        #[arg(long, default_value = "auto")]
        runner: Runner,
        /// Working directory (default: ~/LinuxFactory)
        #[arg(long)]
        workdir: Option<PathBuf>,
        /// Only print the commands / Afficher les commandes sans les exécuter
        #[arg(long)]
        dry_run: bool,
        /// Boot the image in a VM when done / Lancer la VM à la fin
        #[arg(long)]
        run: bool,
    },
    /// Write an image to a USB stick / Écrire une image sur une clé USB
    Usb {
        #[command(subcommand)]
        cmd: UsbCmd,
    },
    /// Install the system on another disk of this PC / Installer le système sur un autre disque de ce PC
    Install {
        /// Recipe (.lf.toml, target "install") or raw disk image (.raw)
        image: PathBuf,
        /// Disk: /dev/sdb, /dev/nvme1n1, disk2, PhysicalDrive1. Omitted: list the disks
        disk: Option<String>,
        /// Disk name typed again, for scripts (otherwise asked) / Nom du disque, pour les scripts
        #[arg(long)]
        confirm: Option<String>,
        /// UEFI boot entry: next (start it once), first (default system), none
        #[arg(long)]
        boot_entry: Option<BootEntry>,
        #[arg(long)]
        workdir: Option<PathBuf>,
        /// Only print the commands
        #[arg(long)]
        dry_run: bool,
    },
    /// Boot an image, an ISO or a recipe's image in QEMU / Démarrer en VM
    Run {
        /// Image file (.qcow2, .raw, .iso…) or recipe (.lf.toml)
        target: PathBuf,
        #[arg(long)]
        workdir: Option<PathBuf>,
        /// Memory in MiB
        #[arg(long)]
        memory: Option<u32>,
        #[arg(long)]
        cpus: Option<u32>,
        /// Disable virtio-gpu OpenGL acceleration
        #[arg(long)]
        no_gl: bool,
        /// Discard changes when the VM stops / Ne pas garder les modifications
        #[arg(long)]
        snapshot: bool,
        /// Only print the QEMU command
        #[arg(long)]
        dry_run: bool,
    },
    /// List built images / Lister les images construites
    Images {
        #[arg(long)]
        workdir: Option<PathBuf>,
    },
    /// List catalog entries / Lister le catalogue
    List {
        what: ListWhat,
        /// Show package sources for this distribution (apps)
        #[arg(long)]
        distro: Option<Distro>,
        /// Filter apps/packs by category
        #[arg(long)]
        category: Option<String>,
    },
    /// Extract a color palette from a wallpaper / Extraire une palette d'un fond d'écran
    Palette {
        /// builtin:<id> or an image file
        wallpaper: String,
        #[arg(long)]
        light: bool,
    },
    /// Check build and VM tools on this computer / Vérifier les outils
    Doctor,
    /// Run the local API (and the web editor if --static is given) / Serveur local
    Serve {
        #[arg(long, default_value_t = 7878)]
        port: u16,
        #[arg(long, default_value = "127.0.0.1")]
        host: String,
        /// Directory with the built web editor (app/dist)
        #[arg(long = "static")]
        static_dir: Option<PathBuf>,
    },
    /// Open the visual editor / Ouvrir l'éditeur visuel
    Gui {
        #[arg(long, default_value_t = 7878)]
        port: u16,
    },
}

#[derive(Clone, Copy, ValueEnum)]
enum ExportFormat {
    Json,
    Toml,
}

#[derive(Subcommand)]
enum GalleryCmd {
    /// Community themes (default) / Thèmes de la communauté
    List {
        /// Another index (https:// or a local index.toml)
        #[arg(long)]
        index: Option<String>,
    },
    /// Install a community theme in your library / Installer un thème de la galerie
    Install {
        id: String,
        #[arg(long)]
        index: Option<String>,
    },
    /// Your library (~/LinuxFactory/themes) / Ta bibliothèque
    Mine,
    /// Save a recipe's look as a theme file to share / Exporter le look d'une recette
    Export {
        recipe: PathBuf,
        /// Theme name (default: the recipe's name)
        #[arg(long)]
        name: Option<String>,
        #[arg(long)]
        desc: Option<String>,
        /// Folder to write to (default: your library)
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
    /// Import a theme file or https:// URL into your library / Importer un thème
    Import { source: String },
    /// Remove a theme from your library / Retirer un thème
    Remove { id: String },
}

#[derive(Subcommand)]
enum DotfilesCmd {
    /// Apps configured in your home folder / Applis configurées chez toi
    Scan {
        #[arg(long)]
        home: Option<PathBuf>,
    },
    /// Import their configuration into a recipe / Importer leur configuration
    Import {
        recipe: PathBuf,
        /// App ids from `lf dotfiles scan` (default: all found)
        apps: Vec<String>,
        #[arg(long)]
        home: Option<PathBuf>,
    },
    /// Imported files of a recipe / Fichiers importés
    List { recipe: PathBuf },
    /// Remove an app's imported files (or a path) / Retirer
    Remove { recipe: PathBuf, app: String },
}

#[derive(Subcommand)]
enum UsbCmd {
    /// List the disks; only removable ones can be written / Lister les disques
    List,
    /// Write an ISO or a raw disk image (or a recipe's image) to a stick / Écrire sur une clé
    Write {
        /// Image (.iso, .raw, .img) or recipe (.lf.toml)
        image: PathBuf,
        /// Device: /dev/sdb, /dev/disk4, PhysicalDrive2 (see `lf usb list`)
        device: String,
        /// Device name typed again, for scripts (otherwise asked) / Nom du périphérique, pour les scripts
        #[arg(long)]
        confirm: Option<String>,
        #[arg(long)]
        workdir: Option<PathBuf>,
        /// Only print the commands
        #[arg(long)]
        dry_run: bool,
    },
}

#[derive(clap::Args)]
struct InitArgs {
    /// Output file (default: <name>.lf.toml)
    #[arg(short, long)]
    output: Option<PathBuf>,
    /// Overwrite an existing file
    #[arg(long)]
    force: bool,
    #[arg(long, default_value = "catppuccin")]
    theme: String,
    #[arg(long)]
    name: Option<String>,
    #[arg(long)]
    distro: Option<Distro>,
    #[arg(long)]
    release: Option<String>,
    /// Processor: x86_64 (Intel, AMD) or aarch64 (ARM)
    #[arg(long)]
    arch: Option<CpuArch>,
    #[arg(long)]
    hostname: Option<String>,
    #[arg(long)]
    locale: Option<String>,
    #[arg(long)]
    keymap: Option<String>,
    #[arg(long)]
    timezone: Option<String>,
    /// User name
    #[arg(long)]
    user: Option<String>,
    /// User password (hashed before saving; prefer the wizard to avoid shell history)
    #[arg(long)]
    password: Option<String>,
    #[arg(long)]
    autologin: bool,
    /// Tool pack(s) to add (repeat): see `lf list packs`
    #[arg(long = "pack")]
    packs: Vec<String>,
    /// App(s) to add (repeat): see `lf list apps`
    #[arg(long = "app")]
    apps: Vec<String>,
    /// Do not add the theme's suggested packs
    #[arg(long)]
    no_suggested: bool,
    #[arg(long)]
    terminal: Option<Terminal>,
    #[arg(long)]
    shell: Option<Shell>,
    #[arg(long)]
    security: Option<SecProfile>,
    #[arg(long)]
    firewall: Option<FirewallBackend>,
    #[arg(long)]
    dns: Option<DnsProvider>,
    #[arg(long)]
    dns_protocol: Option<DnsProtocol>,
    #[arg(long)]
    filesystem: Option<Filesystem>,
    #[arg(long)]
    encrypt: bool,
    /// Disk size in GB
    #[arg(long)]
    size: Option<u32>,
    #[arg(long)]
    format: Option<ImageFormat>,
    /// Output: vm (default), iso, usb
    #[arg(long)]
    target: Option<OutputTarget>,
    /// USB stick: persistent (the system itself) or live (the ISO)
    #[arg(long)]
    usb_mode: Option<UsbMode>,
    /// Leave the installer out of the ISO / Ne pas mettre l'installeur dans l'ISO
    #[arg(long)]
    no_installer: bool,
    /// Install the `lf` helper inside the OS
    #[arg(long)]
    factory_tool: bool,

    // ── Architecture ──
    /// Kernel flavor: default, lts, hardened, zen, lowlatency
    #[arg(long, help_heading = "Architecture")]
    kernel: Option<Kernel>,
    /// Kernel command line parameter (repeat)
    #[arg(long = "kernel-param", help_heading = "Architecture")]
    kernel_params: Vec<String>,
    /// Kernel module loaded at boot (repeat)
    #[arg(long = "module", help_heading = "Architecture")]
    modules: Vec<String>,
    /// Initramfs generator: auto, mkinitcpio, dracut, booster, initramfs-tools
    #[arg(long, help_heading = "Architecture")]
    initramfs: Option<Initramfs>,
    #[arg(long, help_heading = "Architecture")]
    bootloader: Option<Bootloader>,
    /// Network manager: networkmanager, networkd, none
    #[arg(long, help_heading = "Architecture")]
    network: Option<NetManager>,
    /// Wi-Fi backend: wpa_supplicant, iwd, none
    #[arg(long, help_heading = "Architecture")]
    wifi: Option<WifiBackend>,
    /// Sound server: pipewire, pulseaudio, none
    #[arg(long, help_heading = "Architecture")]
    audio: Option<AudioServer>,
    /// GPU driver(s) to include (repeat): amd, intel, nvidia, vm
    #[arg(long = "gpu", help_heading = "Architecture")]
    gpus: Vec<GpuDriver>,
    /// How administrators get root: sudo, doas, run0
    #[arg(long, help_heading = "Architecture")]
    privilege: Option<Privilege>,
    /// Swap: zram, file, partition, none
    #[arg(long, help_heading = "Architecture")]
    swap: Option<Swap>,
    /// Separate /home partition of this size (GB)
    #[arg(long = "home-partition", help_heading = "Architecture")]
    home_partition: Option<u32>,
}

fn main() {
    // `lf list apps | head` must not panic when the pipe closes.
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let msg = info.payload().downcast_ref::<String>().map(String::as_str).unwrap_or("");
        if msg.contains("Broken pipe") {
            std::process::exit(0);
        }
        default_hook(info);
    }));
    let cli = Cli::parse();
    if let Some(l) = cli.lang {
        ui::set_lang(l);
    }
    if let Err(e) = run(cli.command) {
        eprintln!("{} {e:#}", ui::red("✖"));
        std::process::exit(1);
    }
}

fn run(cmd: Cmd) -> Result<()> {
    match cmd {
        Cmd::Wizard { output } => wizard::run(output),
        Cmd::Init(a) => init(*a),
        Cmd::Set { recipe, assignments } => set(&recipe, &assignments),
        Cmd::Get { recipe, key } => get(&recipe, key.as_deref()),
        Cmd::Theme { recipe, theme } => {
            let mut r = load(&recipe)?;
            let th = lf_core::gallery::find_theme(&theme)
                .ok_or_else(|| anyhow!("{} `{theme}` (lf list themes)", t("thème inconnu", "unknown theme")))?;
            r.apply_theme(&th);
            save(&r, &recipe)?;
            ui::ok(&format!("{} {} → {}", t("Thème", "Theme"), th.theme.name.get(ui::lang()), recipe.display()));
            Ok(())
        }
        Cmd::Gallery { cmd } => gallery_cmd(cmd.unwrap_or(GalleryCmd::List { index: None })),
        Cmd::Dotfiles { cmd } => dotfiles_cmd(cmd),
        Cmd::Import { source, output, theme, force } => import(&source, output, theme.as_deref(), force),
        Cmd::Export { recipe, format, output } => {
            let mut r = load(&recipe)?;
            api::seal_passwords(&mut r).map_err(|e| anyhow!(e))?;
            let text = r.to_format(match format {
                ExportFormat::Json => Format::Json,
                ExportFormat::Toml => Format::Toml,
            })?;
            match output {
                None => print!("{text}"),
                Some(path) => {
                    std::fs::write(&path, text).with_context(|| path.display().to_string())?;
                    ui::ok(&format!("{} {}", t("Recette écrite :", "Recipe written:"), path.display()));
                }
            }
            Ok(())
        }
        Cmd::Schema => {
            println!("{}", serde_json::to_string_pretty(&lf_core::recipe::json_schema())?);
            Ok(())
        }
        Cmd::Validate { recipe } => {
            let r = load(&recipe)?;
            let issues = validate::validate(&r, Catalog::get());
            ui::print_issues(&issues);
            if has_errors(&issues) {
                std::process::exit(2);
            }
            Ok(())
        }
        Cmd::Packages { recipe } => packages(&load(&recipe)?),
        Cmd::Stack { recipe, json, verbose } => stack(&load(&recipe)?, json, verbose),
        Cmd::Render { recipe, output } => {
            let r = load(&recipe)?;
            check(&r)?;
            let (dir, ctx) = api::write_context(&r, output, &host::default_workdir()).map_err(|e| anyhow!(e))?;
            ui::ok(&format!("{} {} → {}", ctx.files.len(), t("fichiers générés", "files generated"), dir.display()));
            println!(
                "{}",
                ui::dim(t(
                    "Construire : lf build <recette>  (ou ./build.sh sous Linux, en root)",
                    "Build: lf build <recipe>  (or ./build.sh on Linux, as root)"
                ))
            );
            Ok(())
        }
        Cmd::Build { recipe, target, runner, workdir, dry_run, run } => {
            build_cmd(&recipe, target, runner, workdir, dry_run, run)
        }
        Cmd::Usb { cmd: UsbCmd::List } => usb_list(Purpose::Stick),
        Cmd::Usb { cmd: UsbCmd::Write { image, device, confirm, workdir, dry_run } } => {
            usb_write(&image, &device, confirm, workdir, dry_run, None)
        }
        Cmd::Install { disk: None, .. } => usb_list(Purpose::Install),
        Cmd::Install { image, disk: Some(disk), confirm, boot_entry, workdir, dry_run } => {
            usb_write(&image, &disk, confirm, workdir, dry_run, Some(boot_entry))
        }
        Cmd::Run { target, workdir, memory, cpus, no_gl, snapshot, dry_run } => {
            run_vm(&target, workdir, memory, cpus, no_gl, snapshot, dry_run)
        }
        Cmd::Images { workdir } => {
            let args = serde_json::json!({ "workdir": workdir.map(|w| w.display().to_string()) });
            let v = api::dispatch("list_images", args).map_err(|e| anyhow!(e))?;
            let images = v["images"].as_array().cloned().unwrap_or_default();
            if images.is_empty() {
                println!("{} {}", t("Aucune image dans", "No image in"), v["workdir"].as_str().unwrap_or(""));
            }
            for i in images {
                println!(
                    "{:>10}  {}",
                    ui::human_size(i["size"].as_u64().unwrap_or(0)),
                    i["path"].as_str().unwrap_or("")
                );
            }
            Ok(())
        }
        Cmd::List { what, distro, category } => list(what, distro, category.as_deref()),
        Cmd::Palette { wallpaper, light } => {
            let p = lf_core::wallpaper::palette_from_wallpaper(&wallpaper, !light)?;
            for (name, c) in [
                ("background", &p.background),
                ("surface", &p.surface),
                ("foreground", &p.foreground),
                ("muted", &p.muted),
                ("accent", &p.accent),
                ("accent2", &p.accent2),
                ("urgent", &p.urgent),
            ] {
                println!("{} {name:<11} {c}", swatch(c));
            }
            Ok(())
        }
        Cmd::Doctor => doctor(),
        Cmd::Serve { port, host, static_dir } => serve::serve(&host, port, static_dir, false),
        Cmd::Gui { port } => gui(port),
    }
}

// ---------------------------------------------------------------- recipes

/// Read a recipe, TOML or JSON. Keys it does not know are reported, not fatal.
pub fn load(path: &Path) -> Result<Recipe> {
    let text = std::fs::read_to_string(path).with_context(|| format!("{}", path.display()))?;
    let parsed = Recipe::parse_over(&Recipe::default(), &text).with_context(|| path.display().to_string())?;
    warn_unknown(path, &parsed.unknown);
    let mut r = parsed.recipe;
    r.normalize();
    Ok(r)
}

fn warn_unknown(source: &Path, unknown: &[String]) {
    if unknown.is_empty() {
        return;
    }
    eprintln!(
        "{} {}: {} {}",
        ui::yellow("⚠"),
        source.display(),
        t("clés inconnues, ignorées :", "unknown keys, ignored:"),
        unknown.join(", ")
    );
}

/// Write a recipe in the format of its file name: `*.json` is JSON, anything else TOML.
pub fn save(r: &Recipe, path: &Path) -> Result<()> {
    let mut r = r.clone();
    api::seal_passwords(&mut r).map_err(|e| anyhow!(e))?;
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, r.to_format(Format::of_path(path))?).with_context(|| path.display().to_string())?;
    Ok(())
}

/// A recipe file rather than an image: `*.toml` or `*.json`.
fn is_recipe(path: &Path) -> bool {
    let p = path.to_string_lossy();
    p.ends_with(".toml") || p.ends_with(".json")
}

/// `lf import`: a recipe from a file or an https:// address, written as a
/// complete, checked recipe.
fn import(source: &str, output: Option<PathBuf>, theme: Option<&str>, force: bool) -> Result<()> {
    let args = if source.starts_with("https://") {
        serde_json::json!({ "url": source, "theme": theme, "lang": ui::lang() })
    } else {
        serde_json::json!({ "path": source, "theme": theme, "lang": ui::lang() })
    };
    let v = api::dispatch("recipe_parse", args).map_err(|e| anyhow!(e))?;
    let unknown: Vec<String> = serde_json::from_value(v["unknown"].clone())?;
    warn_unknown(Path::new(source), &unknown);
    let r: Recipe = serde_json::from_value(v["recipe"].clone())?;
    let issues = validate::validate(&r, Catalog::get());
    ui::print_issues(&issues);
    let path = output.unwrap_or_else(|| default_output(&r));
    if path.exists() && !force {
        bail!("{} {} (--force)", path.display(), t("existe déjà", "already exists"));
    }
    save(&r, &path)?;
    ui::ok(&format!(
        "{} {} — lf build {}",
        t("Recette importée :", "Recipe imported:"),
        path.display(),
        path.display()
    ));
    if has_errors(&issues) {
        println!("{}", ui::dim(t("Corrige les erreurs avant de construire.", "Fix the errors before building.")));
    }
    Ok(())
}

pub fn default_output(r: &Recipe) -> PathBuf {
    PathBuf::from(format!("{}.lf.toml", r.image_id()))
}

/// Fail with the validation errors, print warnings.
fn check(r: &Recipe) -> Result<()> {
    let issues = validate::validate(r, Catalog::get());
    if has_errors(&issues) {
        ui::print_issues(&issues);
        bail!("{}", t("la recette contient des erreurs", "the recipe has errors"));
    }
    let shown: Vec<_> = issues.into_iter().filter(|i| i.level == validate::Level::Warning).collect();
    if !shown.is_empty() {
        ui::print_issues(&shown);
    }
    Ok(())
}

fn init(a: InitArgs) -> Result<()> {
    let cat = Catalog::get();
    let theme = lf_core::gallery::find_theme(&a.theme)
        .ok_or_else(|| anyhow!("{} `{}` (lf list themes)", t("thème inconnu", "unknown theme"), a.theme))?;
    let mut r = Recipe::default();
    r.apply_theme(&theme);
    if a.no_suggested {
        r.packages.packs.clear();
    }
    if let Some(v) = a.name {
        r.meta.name = v;
    }
    if let Some(v) = a.distro {
        r.base.distro = v;
    }
    if let Some(v) = a.release {
        r.base.release = v;
    }
    if let Some(v) = a.arch {
        r.base.arch = v;
    }
    if let Some(v) = a.hostname {
        r.base.hostname = v;
    }
    if let Some(v) = a.locale {
        r.base.locale = v;
    }
    if let Some(v) = a.keymap {
        r.keybinds.keyboard_layout = v.split('-').next().unwrap_or(&v).to_string();
        r.base.keymap = v;
    }
    if let Some(v) = a.timezone {
        r.base.timezone = v;
    }
    r.normalize();
    if let Some(v) = a.user {
        r.users[0].name = v;
    }
    r.users[0].password = a.password;
    r.users[0].autologin = a.autologin;
    for p in a.packs {
        if !cat.packs.contains_key(&p) {
            bail!("{} `{p}` (lf list packs)", t("pack inconnu", "unknown pack"));
        }
        if !r.packages.packs.contains(&p) {
            r.packages.packs.push(p);
        }
    }
    for app in a.apps {
        if cat.app(&app).is_none() {
            bail!("{} `{app}` (lf list apps)", t("application inconnue", "unknown app"));
        }
        if !r.packages.apps.contains(&app) {
            r.packages.apps.push(app);
        }
    }
    if let Some(v) = a.terminal {
        r.desktop.terminal = v;
    }
    if let Some(v) = a.shell {
        r.desktop.shell = v;
    }
    if let Some(p) = a.security {
        r.security = Security::preset(p);
    }
    if let Some(v) = a.firewall {
        r.security.firewall.backend = v;
    }
    if let Some(v) = a.dns {
        r.security.dns.provider = v;
    }
    if let Some(v) = a.dns_protocol {
        r.security.dns.protocol = v;
    }
    if let Some(v) = a.filesystem {
        r.disk.filesystem = v;
    }
    if a.encrypt {
        r.disk.encryption = true;
    }
    if let Some(v) = a.size {
        r.disk.size_gb = v;
    }
    if let Some(v) = a.format {
        r.output.image_format = v;
    }
    if let Some(v) = a.target {
        r.output.target = v;
    }
    if let Some(v) = a.usb_mode {
        r.output.usb.mode = v;
    }
    if a.no_installer {
        r.installer.enabled = false;
    }
    r.extras.factory_tool = a.factory_tool;
    if let Some(v) = a.kernel {
        r.base.kernel = v;
    }
    r.system.kernel.cmdline.extend(a.kernel_params);
    r.system.kernel.modules.extend(a.modules);
    if let Some(v) = a.initramfs {
        r.system.kernel.initramfs = v;
    }
    if let Some(v) = a.bootloader {
        r.disk.bootloader = v;
    }
    if let Some(v) = a.network {
        r.system.network.manager = v;
    }
    if let Some(v) = a.wifi {
        r.system.network.wifi = v;
    }
    if let Some(v) = a.audio {
        r.system.audio.server = v;
    }
    if !a.gpus.is_empty() {
        r.system.graphics.drivers = a.gpus;
    }
    if let Some(v) = a.privilege {
        r.system.privilege = v;
    }
    if let Some(v) = a.swap {
        r.disk.swap = v;
    }
    if let Some(gb) = a.home_partition {
        r.disk.home_partition = true;
        r.disk.home_size_gb = gb;
    }

    let out = a.output.unwrap_or_else(|| default_output(&r));
    if out.exists() && !a.force {
        bail!("{} {} (--force)", out.display(), t("existe déjà", "already exists"));
    }
    ui::print_issues(&validate::validate(&r, cat));
    save(&r, &out)?;
    ui::ok(&format!("{} {}", t("Recette créée :", "Recipe written:"), out.display()));
    Ok(())
}

fn set(path: &Path, assignments: &[String]) -> Result<()> {
    let r = load(path)?;
    let r = lf_core::path::apply(&r, assignments, ui::lang()).map_err(|e| anyhow!(e))?;
    // Low layers: say what a risky value can break.
    for a in assignments {
        let (key, value) = match a.split_once("+=").or_else(|| a.split_once('=')) {
            Some((k, v)) if !k.ends_with('-') => (k.trim(), v.trim()),
            _ => continue,
        };
        if let Some((level, why)) = lf_core::knobs::key_warning(key, value) {
            let tag = format!("{} ({})", key, level.label().get(ui::lang()));
            let line = format!("{tag} : {}", why.get(ui::lang()));
            println!(
                "{}",
                if level >= lf_core::knobs::Level::High {
                    ui::red(&format!("▲ {line}"))
                } else {
                    ui::yellow(&format!("△ {line}"))
                }
            );
        }
    }
    let issues = validate::validate(&r, Catalog::get());
    let errors: Vec<_> = issues.into_iter().filter(|i| i.level == validate::Level::Error).collect();
    save(&r, path)?;
    ui::ok(&format!("{} {}", path.display(), t("mis à jour", "updated")));
    if !errors.is_empty() {
        ui::print_issues(&errors);
    }
    Ok(())
}

fn get(path: &Path, key: Option<&str>) -> Result<()> {
    let r = load(path)?;
    match lf_core::path::get(&r, key, ui::lang()).map_err(|e| anyhow!(e))? {
        Value::String(s) => println!("{s}"),
        other => println!("{}", serde_json::to_string_pretty(&other)?),
    }
    Ok(())
}

/// Print the architecture, from the applications down to the hardware.
fn stack(r: &Recipe, json: bool, verbose: bool) -> Result<()> {
    let cat = Catalog::get();
    let opts = lf_core::gen::RenderOptions { preview: true, allow_errors: true, ..Default::default() };
    let ctx = lf_core::gen::render(r, cat, &opts)?;
    let st = lf_core::stack::stack(r, cat, &ctx);
    if json {
        println!("{}", serde_json::to_string_pretty(&st)?);
        return Ok(());
    }
    let lang = ui::lang();
    ui::title(&format!("{} — {} {} · {}", st.name, st.distro, st.release, st.arch));
    let errors: Vec<_> = ctx.issues.iter().filter(|i| i.level != validate::Level::Info).collect();
    use lf_core::knobs::Level;
    let mut zone = "";
    for layer in &st.layers {
        if zone == "user" && layer.zone != "user" {
            println!(
                "\n{}",
                ui::dim(t(
                    "──── appels système : frontière espace utilisateur / noyau ────",
                    "──── system calls: user space / kernel boundary ────"
                ))
            );
        }
        zone = layer.zone;
        let lrisk = if layer.risk >= Level::High {
            ui::red(&format!("  ▲ {}", layer.risk.label().get(lang)))
        } else {
            String::new()
        };
        println!("\n{} {}{lrisk}", ui::cyan("▌"), ui::bold(&layer.title.get(lang).to_uppercase()));
        for n in &layer.nodes {
            let flag = if errors.iter().any(|i| n.keys.iter().any(|k| i.path.starts_with(k))) {
                ui::yellow(" ⚠")
            } else {
                String::new()
            };
            let mark = match n.risk.level {
                Level::Critical | Level::High => ui::red("▲"),
                Level::Medium => ui::yellow("△"),
                _ => " ".into(),
            };
            let value = if n.off { ui::dim(&n.value) } else { ui::bold(&n.value) };
            println!("{mark} {:<26} {value}  {}{flag}", n.title.get(lang), ui::dim(n.detail.get(lang)));
            if verbose {
                for (label, items) in [("pkg", &n.packages), ("unit", &n.units), ("file", &n.files)] {
                    if !items.is_empty() {
                        println!("  {:<26} {} {}", "", ui::dim(label), items.join(" "));
                    }
                }
                for k in &n.knobs {
                    let shown = k
                        .choices
                        .iter()
                        .find(|c| c.value == k.value)
                        .map(|c| c.label.get(lang).to_string())
                        .unwrap_or_else(|| k.value.clone());
                    let set = match k.kind {
                        "cmdline" => format!("system.kernel.cmdline += {}", k.target),
                        "sysctl" => format!("system.kernel.sysctl.{}", k.target),
                        "member" => format!("{} += {}", k.target, k.item),
                        _ => k.target.clone(),
                    };
                    let (lvl, _) = k.risk_of(&k.value);
                    let v = if lvl >= Level::High { ui::red(&shown) } else { shown };
                    println!(
                        "  {:<26} {} {v}  {}",
                        "",
                        ui::dim("opt"),
                        ui::dim(&format!("{} · {set}", k.label.get(lang)))
                    );
                }
                if n.risk.level >= Level::Medium {
                    println!("  {:<26} {} {}", "", ui::dim(t("casse", "breaks")), n.risk.breaks.get(lang));
                    println!("  {:<26} {} {}", "", ui::dim(t("secours", "recover")), n.risk.recover.get(lang));
                }
            }
        }
    }
    println!(
        "\n{}",
        ui::dim(t(
            "──── micrologiciel (UEFI, ACPI) : frontière matériel, jamais modifiée ────",
            "──── firmware (UEFI, ACPI): hardware boundary, never changed ────"
        ))
    );
    println!(
        "\n{} {} · {} {} · {} {} · {} {}",
        st.totals.packages,
        t("paquets", "packages"),
        st.totals.first_boot,
        t("au 1er démarrage", "at first boot"),
        st.totals.units,
        t("unités systemd", "systemd units"),
        st.totals.files,
        t("fichiers générés", "generated files"),
    );
    println!(
        "{}",
        ui::dim(t(
            "Modifier : lf set <recette> system.network.manager=networkd …   Détails : lf stack -v",
            "Change: lf set <recipe> system.network.manager=networkd …   Details: lf stack -v"
        ))
    );
    Ok(())
}

fn packages(r: &Recipe) -> Result<()> {
    let cat = Catalog::get();
    let res = resolve::resolve(r, cat);
    let comps = resolve::components(r, cat);
    let info = cat.distro(r.base.distro);
    ui::title(&format!("{} {}", info.name, cat.release_for(&r.base)));
    let show = |label: &str, items: Vec<String>| {
        if !items.is_empty() {
            println!("{} ({})\n  {}", ui::bold(label), items.len(), items.join(" "));
        }
    };
    show(
        &format!("{} ({})", t("Paquets natifs", "Native packages"), info.package_manager),
        res.native.iter().cloned().collect(),
    );
    show("Backports", res.backports.iter().cloned().collect());
    show("Flatpak", res.flatpak.iter().cloned().collect());
    show("pipx", res.pipx.iter().cloned().collect());
    show("AUR", res.aur.iter().cloned().collect());
    show(
        "COPR",
        res.copr
            .iter()
            .map(|(repo, p)| format!("{repo}:{}", p.iter().cloned().collect::<Vec<_>>().join(",")))
            .collect(),
    );
    show(t("Scripts officiels", "Vendor scripts"), res.scripts.iter().cloned().collect());
    if !res.unavailable.is_empty() {
        println!(
            "{} {}",
            ui::yellow(t("Indisponible sur cette distribution :", "Not available on this distribution:")),
            res.unavailable.join(", ")
        );
    }
    if comps.quickshell_missing {
        println!(
            "{} {}",
            ui::yellow("!"),
            t(
                "Quickshell n'est pas disponible ici : widgets et dock désactivés, barre Waybar utilisée.",
                "Quickshell is not available here: widgets and dock disabled, Waybar used for the bar."
            )
        );
    }
    if res.needs_firstboot_network() {
        println!(
            "{}",
            ui::dim(t(
                "Certaines applications s'installent au premier démarrage (réseau requis).",
                "Some apps are installed on first boot (network required)."
            ))
        );
    }
    Ok(())
}

// ---------------------------------------------------------------- build & run

fn build_cmd(
    recipe: &Path,
    target: Option<OutputTarget>,
    runner: Runner,
    workdir: Option<PathBuf>,
    dry_run: bool,
    run_after: bool,
) -> Result<()> {
    let mut r = load(recipe)?;
    if let Some(t) = target {
        r.output.target = t;
    }
    check(&r)?;
    let base = workdir.unwrap_or_else(host::default_workdir);
    let (dir, ctx) = api::write_context(&r, None, &base).map_err(|e| anyhow!(e))?;
    ui::ok(&format!("{} → {}", t("Contexte de build généré", "Build context written"), dir.display()));
    let host = host::detect();
    let runner = match build::choose_runner(runner, &host, r.output.is_live(), r.disk.secure_boot) {
        Ok(r) => r,
        // A dry run still shows what would run, with Docker as the fallback.
        Err(e) if dry_run => {
            println!("{} {e}", ui::yellow("!"));
            if runner == Runner::Auto {
                Runner::Docker
            } else {
                runner
            }
        }
        Err(e) => return Err(e.into()),
    };
    if let Err(e) = build::check_arch(r.base.arch, runner, &host) {
        if !dry_run {
            return Err(e.into());
        }
        println!("{} {e}", ui::yellow("!"));
    }
    let prot = build::Protection::of(&r);
    let encrypted = prot.encrypted;
    let steps = build::plan(&dir, &ctx.image_id, &r.output, runner, &host, prot)?;
    if dry_run {
        for s in &steps {
            let cwd = s.cwd.as_ref().map(|c| format!("(cd {}) ", c.display())).unwrap_or_default();
            println!("{}{}", ui::dim(&cwd), s.display());
        }
        return Ok(());
    }
    let passphrase = if encrypted { Some(luks_passphrase()?) } else { None };
    ui::title(&format!("{} ({:?})", t("Construction de l'image", "Building the image"), runner));
    println!(
        "{}",
        ui::dim(t(
            "La première construction télécharge les paquets : compte 5 à 30 minutes.",
            "The first build downloads packages: expect 5 to 30 minutes."
        ))
    );
    build::with_passphrase(&dir, passphrase.as_deref(), || {
        build::run_plan(&steps, |line| {
            if line.starts_with("==>") {
                println!("{}", ui::cyan(line))
            } else {
                println!("{line}")
            }
        })
    })?;
    let artifact = build::artifact_path(&dir, &ctx.image_id, &r.output);
    ui::ok(&format!("{} {}", t("Image prête :", "Image ready:"), artifact.display()));
    if r.output.target == OutputTarget::Usb || r.output.is_live() {
        println!(
            "{} lf usb list   →   lf usb write {} <{}>",
            ui::dim(t("Clé USB :", "USB stick:")),
            artifact.display(),
            t("périphérique", "device")
        );
    }
    if r.output.target == OutputTarget::Install {
        println!(
            "{} lf install {}   →   lf install {} <{}>",
            ui::dim(t("Installer sur ce PC :", "Install on this PC:")),
            recipe.display(),
            recipe.display(),
            t("disque", "disk")
        );
    }
    if run_after {
        run_vm(
            &artifact,
            Some(base),
            Some(r.output.vm.memory_mb),
            Some(r.output.vm.cpus),
            !r.output.vm.gl,
            false,
            false,
        )?;
    } else {
        println!("{} lf run {}", ui::dim(t("Tester :", "Test:")), recipe.display());
    }
    Ok(())
}

/// Passphrase of an image encrypted at build time: `LF_LUKS_PASSPHRASE`, or
/// asked twice in the terminal. Never stored.
fn luks_passphrase() -> Result<String> {
    use std::io::IsTerminal;
    let p = match std::env::var("LF_LUKS_PASSPHRASE") {
        Ok(p) if !p.is_empty() => p,
        _ if std::io::stdin().is_terminal() => {
            println!(
                "{}",
                ui::yellow(t(
                    "Disque chiffré (LUKS2) : choisis la phrase de passe demandée à chaque démarrage. Sans elle, les données sont perdues.",
                    "Encrypted disk (LUKS2): choose the passphrase asked at every boot. Without it, the data is lost."
                ))
            );
            inquire::Password::new(t("Phrase de passe", "Passphrase"))
                .with_display_mode(inquire::PasswordDisplayMode::Masked)
                .with_custom_confirmation_message(t("Confirme la phrase de passe", "Confirm the passphrase"))
                .prompt()?
        }
        _ => {
            return Err(anyhow!(t(
                "Disque chiffré : donne la phrase de passe dans LF_LUKS_PASSPHRASE (aucun terminal pour la demander).",
                "Encrypted disk: give the passphrase in LF_LUKS_PASSPHRASE (no terminal to ask for it)."
            )))
        }
    };
    build::check_passphrase(&p).map_err(|e| anyhow!(e.get(ui::lang()).to_string()))?;
    Ok(p)
}

fn run_vm(
    target: &Path,
    workdir: Option<PathBuf>,
    memory: Option<u32>,
    cpus: Option<u32>,
    no_gl: bool,
    snapshot: bool,
    dry_run: bool,
) -> Result<()> {
    let mut opts = vm::VmOptions { snapshot, ..vm::VmOptions::default() };
    let image = if is_recipe(target) {
        let r = load(target)?;
        opts.memory_mb = r.output.vm.memory_mb;
        opts.cpus = r.output.vm.cpus;
        opts.gl = r.output.vm.gl;
        let base = workdir.unwrap_or_else(host::default_workdir);
        build::artifact_path(&base.join(r.image_id()), &r.image_id(), &r.output)
    } else {
        target.to_path_buf()
    };
    if let Some(m) = memory {
        opts.memory_mb = m;
    }
    if let Some(c) = cpus {
        opts.cpus = c;
    }
    if no_gl {
        opts.gl = false;
    }
    if !image.is_file() && !dry_run {
        bail!("{} {} — lf build", t("image introuvable :", "image not found:"), image.display());
    }
    opts.secure_boot = vm::built_for_secure_boot(&image);
    opts.arch = vm::image_arch(&image);
    let host_arch = CpuArch::host().unwrap_or_default();
    if opts.arch != host_arch {
        let (img, pc) = (opts.arch.label(), host_arch.label());
        println!(
            "{}",
            ui::dim(&if ui::lang() == Lang::Fr {
                format!("Image {img} sur un PC {pc} : la VM émule le processeur, elle est plus lente.")
            } else {
                format!("{img} image on a {pc} PC: the VM emulates the processor, it is slower.")
            })
        );
    }
    if opts.secure_boot && opts.arch == CpuArch::X86_64 {
        if vm::find_ovmf_secboot().is_some() {
            println!(
                "{}",
                ui::dim(t(
                    "Secure Boot : firmware en mode Setup, systemd-boot enrôle tes clés au premier démarrage.",
                    "Secure Boot: firmware in Setup Mode, systemd-boot enrolls your keys on first boot."
                ))
            );
        } else {
            println!(
                "{}",
                ui::yellow(t(
                    "Secure Boot : firmware OVMF « secboot » introuvable, la VM démarre sans vérification.",
                    "Secure Boot: no OVMF \"secboot\" firmware found, the VM boots without verification."
                ))
            );
        }
    }
    if vm::is_iso(&image) && !dry_run {
        if let Some(d) = vm::install_test_disk(&image) {
            println!(
                "{} {}",
                ui::dim(t("Disque vierge pour essayer l'installeur :", "Blank disk to try the installer on:")),
                d.display()
            );
            opts.disks.push(d);
        }
    }
    let step = vm::qemu_command(&image, &opts).map_err(|e| anyhow!(e))?;
    if dry_run {
        println!("{}", step.display());
        return Ok(());
    }
    ui::ok(&format!("{} {}", t("Démarrage de la VM :", "Starting VM:"), image.display()));
    let status = std::process::Command::new(&step.program).args(&step.args).status()?;
    if !status.success() {
        bail!("QEMU: {status}");
    }
    Ok(())
}

// ---------------------------------------------------------------- themes

fn print_notes(notes: &[lf_core::catalog::I18n]) {
    for n in notes {
        println!("  {} {}", ui::yellow("!"), n.get(ui::lang()));
    }
}

fn gallery_cmd(cmd: GalleryCmd) -> Result<()> {
    use lf_core::gallery as g;
    let lang = ui::lang();
    let dir = g::themes_dir();
    let e = |e: lf_core::catalog::I18n| anyhow!(e.get(lang).to_string());
    match cmd {
        GalleryCmd::List { index } => {
            let index = index.unwrap_or_else(g::index_url);
            let themes = g::gallery(&index).map_err(e)?;
            for th in &themes {
                let dots: String = th.preview.iter().map(|c| swatch(c)).collect();
                let mark = if th.installed { ui::green(t(" ✓ installé", " ✓ installed")) } else { String::new() };
                println!("{dots} {:<16} {:<20} {}{mark}", ui::bold(&th.id), th.name.get(lang), ui::dim(&th.author));
                println!("     {}", ui::dim(th.desc.get(lang)));
            }
            println!(
                "{}",
                ui::dim(t(
                    "Installer : lf gallery install <id>   ·   Partager le tien : lf gallery export <recette>",
                    "Install: lf gallery install <id>   ·   Share yours: lf gallery export <recipe>"
                ))
            );
        }
        GalleryCmd::Install { id, index } => {
            let index = index.unwrap_or_else(g::index_url);
            let (th, notes) = g::install_from_gallery(&dir, &index, &id).map_err(e)?;
            print_notes(&notes);
            ui::ok(&format!(
                "{} « {} » — lf theme <recette> {}",
                t("Thème installé", "Theme installed"),
                th.theme.name.get(lang),
                th.theme.id
            ));
        }
        GalleryCmd::Mine => {
            let mine = g::user_themes(&dir);
            if mine.is_empty() {
                println!(
                    "{}",
                    t(
                        "Ta bibliothèque est vide : lf gallery install <id>, lf gallery import <fichier>.",
                        "Your library is empty: lf gallery install <id>, lf gallery import <file>."
                    )
                );
            }
            for th in &mine {
                println!(
                    "{} {:<16} {}",
                    swatch(&th.appearance.colors.accent),
                    ui::bold(&th.theme.id),
                    th.theme.name.get(lang)
                );
            }
            println!("{}", ui::dim(&dir.display().to_string()));
        }
        GalleryCmd::Export { recipe, name, desc, output } => {
            let r = load(&recipe)?;
            let ex =
                g::export_theme(&r, name.as_deref().unwrap_or(""), desc.as_deref().unwrap_or(""), &[]).map_err(e)?;
            let (th, _, notes) = g::parse_shared(&ex.toml).map_err(e)?;
            print_notes(&notes);
            let path = match output {
                None => g::save_user_theme(&dir, th, ex.wallpaper.as_ref().map(|(n, b)| (n.as_str(), b.as_slice())))
                    .map_err(e)?,
                Some(out) => {
                    std::fs::create_dir_all(&out)?;
                    if let Some((n, b)) = &ex.wallpaper {
                        std::fs::write(out.join(n), b)?;
                    }
                    let p = out.join(format!("{}.toml", ex.id));
                    std::fs::write(&p, &ex.toml)?;
                    p
                }
            };
            ui::ok(&format!("{} {}", t("Thème écrit :", "Theme written:"), path.display()));
        }
        GalleryCmd::Import { source } => {
            let (th, notes) = if source.starts_with("https://") {
                g::import_url(&dir, &source)
            } else {
                g::import_file(&dir, Path::new(&source))
            }
            .map_err(e)?;
            print_notes(&notes);
            ui::ok(&format!(
                "{} « {} » — lf theme <recette> {}",
                t("Thème importé", "Theme imported"),
                th.theme.name.get(lang),
                th.theme.id
            ));
        }
        GalleryCmd::Remove { id } => {
            g::remove_user_theme(&dir, &id).map_err(e)?;
            ui::ok(&format!("{} {id}", t("Thème retiré :", "Theme removed:")));
        }
    }
    Ok(())
}

fn dotfiles_cmd(cmd: DotfilesCmd) -> Result<()> {
    use lf_core::dotfiles as d;
    let lang = ui::lang();
    let home_of = |h: Option<PathBuf>| h.unwrap_or_else(host::home_dir);
    match cmd {
        DotfilesCmd::Scan { home } => {
            let home = home_of(home);
            let found = d::scan(&home);
            if found.is_empty() {
                println!("{} {}", t("Aucune configuration connue dans", "No known configuration in"), home.display());
            }
            for f in &found {
                let over = if f.replaces_generated {
                    ui::yellow(t("  remplace la config générée", "  replaces the generated config"))
                } else {
                    String::new()
                };
                println!(
                    "{:<12} {:>4} {}  {:>9}{over}",
                    ui::bold(&f.id),
                    f.files,
                    t("fichiers", "files"),
                    ui::human_size(f.bytes)
                );
            }
            println!(
                "{}",
                ui::dim(t(
                    "Importer : lf dotfiles import <recette> [applis…]",
                    "Import: lf dotfiles import <recipe> [apps…]"
                ))
            );
        }
        DotfilesCmd::Import { recipe, apps, home } => {
            let home = home_of(home);
            let mut r = load(&recipe)?;
            let apps = if apps.is_empty() { d::scan(&home).into_iter().map(|f| f.id).collect() } else { apps };
            if apps.is_empty() {
                bail!("{}", t("aucune configuration à importer", "nothing to import"));
            }
            let rep = d::import(&mut r, Catalog::get(), &home, &apps).map_err(|e| anyhow!(e.get(lang).to_string()))?;
            print_notes(&rep.notes);
            save(&r, &recipe)?;
            ui::ok(&format!(
                "{} {} {} ({}) → {}",
                rep.files,
                t("fichiers importés", "files imported"),
                apps.join(", "),
                ui::human_size(rep.bytes),
                recipe.display()
            ));
            if !rep.apps_added.is_empty() {
                println!("{} {}", ui::dim(t("Applis ajoutées :", "Apps added:")), rep.apps_added.join(", "));
            }
        }
        DotfilesCmd::List { recipe } => {
            let r = load(&recipe)?;
            for f in &r.dotfiles {
                let app = d::app_of(&f.path).map(|a| a.name).unwrap_or("—");
                println!("{:<10} {:>9}  ~/{}", app, ui::human_size(f.len() as u64), f.path);
            }
            if r.dotfiles.is_empty() {
                println!("{}", t("Aucun dotfile importé.", "No imported dotfile."));
            }
        }
        DotfilesCmd::Remove { recipe, app } => {
            let mut r = load(&recipe)?;
            let n = d::remove(&mut r, &app);
            save(&r, &recipe)?;
            ui::ok(&format!("{n} {}", t("fichier(s) retiré(s)", "file(s) removed")));
        }
    }
    Ok(())
}

// ---------------------------------------------------------------- USB

fn usb_list(purpose: Purpose) -> Result<()> {
    let devices = lf_core::usb::list(purpose).map_err(|e| anyhow!(e))?;
    if devices.is_empty() {
        println!("{}", t("Aucun disque trouvé.", "No disk found."));
    }
    for d in &devices {
        let mark = if d.eligible() { ui::green("●") } else { ui::dim("○") };
        let info = format!(
            "{:<16} {:>9}  {:<5} {}",
            d.path,
            ui::human_size(d.size),
            d.bus,
            if d.model.is_empty() { "—" } else { &d.model }
        );
        match &d.refused {
            None => println!("{mark} {info}"),
            Some(why) => println!("{mark} {}  {}", ui::dim(&info), ui::dim(&format!("({})", why.get(ui::lang())))),
        }
    }
    let legend = match purpose {
        Purpose::Stick => t(
            "● utilisable   ○ refusé (disque système, interne ou protégé)",
            "● usable   ○ refused (system, internal or protected disk)",
        ),
        Purpose::Install => t(
            "● utilisable   ○ refusé (disque du système, monté ou protégé)\nInstaller : lf install <recette> <disque>",
            "● usable   ○ refused (system, mounted or protected disk)\nInstall: lf install <recipe> <disk>",
        ),
    };
    println!("{}", ui::dim(legend));
    Ok(())
}

/// Write an image to a stick, or install it on a disk of this PC when
/// `install` is given (with the boot entry asked on the command line, if any).
fn usb_write(
    source: &Path,
    device: &str,
    confirm: Option<String>,
    workdir: Option<PathBuf>,
    dry_run: bool,
    install: Option<Option<BootEntry>>,
) -> Result<()> {
    let lang = ui::lang();
    let purpose = if install.is_some() { Purpose::Install } else { Purpose::Stick };
    let (image, mut boot) = if is_recipe(source) {
        let r = load(source)?;
        (
            lf_core::usb::recipe_image(&r, &workdir.unwrap_or_else(host::default_workdir)),
            lf_core::usb::Boot::for_recipe(&r),
        )
    } else {
        let name = source.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let boot = lf_core::usb::Boot {
            label: lf_core::usb::boot_label(&name),
            entry: BootEntry::default(),
            loader: lf_core::usb::image_loader(source),
        };
        (source.to_path_buf(), boot)
    };
    if let Some(Some(e)) = install {
        boot.entry = e;
    }
    let size =
        lf_core::usb::writable_image(&image, purpose).map_err(|e| anyhow!("{}: {}", image.display(), e.get(lang)))?;
    let devices = lf_core::usb::list(purpose).map_err(|e| anyhow!(e))?;
    let dev = devices.iter().find(|d| d.path == device || d.id == device).ok_or_else(|| {
        let list = if purpose == Purpose::Install { "lf install <recipe>" } else { "lf usb list" };
        anyhow!("{} {device} — {list}", t("périphérique introuvable :", "device not found:"))
    })?;
    if let Some(why) = &dev.refused {
        bail!("{}: {}", dev.path, why.get(lang));
    }
    println!();
    println!("  {} {}", ui::bold(t("Image :", "Image:")), image.display());
    println!(
        "  {} {} — {} · {} · {}",
        ui::bold(if purpose == Purpose::Install { t("Disque :", "Disk:") } else { t("Clé :", "Stick:") }),
        dev.path,
        if dev.model.is_empty() { "?" } else { &dev.model },
        ui::human_size(dev.size),
        dev.bus
    );
    if purpose == Purpose::Install {
        let entry = match boot.entry {
            BootEntry::Next => t("pour le prochain démarrage seulement", "for the next start only"),
            BootEntry::First => t("système par défaut", "default system"),
            BootEntry::None => t("aucune (menu de démarrage du firmware)", "none (firmware boot menu)"),
        };
        println!("  {} « {} » — {entry}", ui::bold(t("Entrée UEFI :", "UEFI entry:")), boot.label);
    }
    println!(
        "  {}",
        ui::red(if purpose == Purpose::Install {
            t(
                "⚠ Tout le contenu de ce disque va être effacé définitivement (partitions, fichiers, autres systèmes).",
                "⚠ Everything on this disk will be erased for good (partitions, files, other systems).",
            )
        } else {
            t(
                "⚠ Tout le contenu de cette clé va être effacé définitivement.",
                "⚠ Everything on this stick will be erased for good.",
            )
        })
    );
    let typed = match confirm {
        Some(c) => c,
        None => {
            use std::io::Write as _;
            print!("  {} « {} » : ", t("Pour confirmer, tape", "To confirm, type"), dev.id);
            std::io::stdout().flush()?;
            let mut l = String::new();
            std::io::stdin().read_line(&mut l)?;
            l.trim().to_string()
        }
    };
    let dev = lf_core::usb::check(&devices, &dev.path, size, &typed).map_err(|e| anyhow!(e.get(lang).to_string()))?;
    let boot = (purpose == Purpose::Install).then_some(boot);
    let steps = lf_core::usb::write_plan(&dev, &image, boot.as_ref()).map_err(|e| anyhow!(e))?;
    if dry_run {
        for s in &steps {
            println!("{}", s.display());
        }
        return Ok(());
    }
    build::run_plan(
        &steps,
        |line| {
            if line.starts_with("==>") {
                println!("{}", ui::cyan(line))
            } else {
                println!("{line}")
            }
        },
    )?;
    if purpose == Purpose::Install {
        ui::ok(&format!(
            "{} {} — {}",
            t("Installé sur", "Installed on"),
            dev.path,
            t(
                "redémarre l'ordinateur pour lancer le nouveau système.",
                "restart the computer to start the new system."
            )
        ));
    } else {
        ui::ok(&format!("{} {}", dev.path, t("est prête, tu peux la retirer.", "is ready, you can remove it.")));
    }
    Ok(())
}

// ---------------------------------------------------------------- info

fn swatch(hex: &str) -> String {
    match lf_core::color::Rgba::parse(hex) {
        Some(c) if ui::color_enabled() => format!("\x1b[48;2;{};{};{}m    \x1b[0m", c.r, c.g, c.b),
        _ => "    ".into(),
    }
}

fn list(what: ListWhat, distro: Option<Distro>, category: Option<&str>) -> Result<()> {
    let cat = Catalog::get();
    let lang = ui::lang();
    match what {
        ListWhat::Options => {
            let v = api::dispatch("catalog", Value::Null).map_err(|e| anyhow!(e))?;
            if let Some(enums) = v["enums"].as_object() {
                for (name, values) in enums {
                    let list: Vec<&str> = values.as_array().into_iter().flatten().filter_map(Value::as_str).collect();
                    println!("{:<16} {}", ui::bold(name), list.join(" "));
                }
            }
        }
        ListWhat::Distros => {
            for (id, d) in &cat.distros {
                let rel: Vec<String> = d
                    .releases
                    .iter()
                    .map(|r| if r.id == d.default_release { ui::bold(&format!("{}*", r.id)) } else { r.id.clone() })
                    .collect();
                println!("{:<8} {:<14} {}  {}", ui::bold(id), d.name, rel.join(" "), ui::dim(d.desc.get(lang)));
            }
        }
        ListWhat::Themes => {
            for th in &lf_core::gallery::all_themes() {
                let mine = if th.theme.origin == "user" { ui::cyan(t(" (à toi)", " (yours)")) } else { String::new() };
                println!(
                    "{} {:<14} {:<22} {}{mine}",
                    swatch(&th.appearance.colors.accent),
                    ui::bold(&th.theme.id),
                    th.theme.name.get(lang),
                    ui::dim(th.theme.desc.get(lang))
                );
            }
        }
        ListWhat::Categories => {
            for (id, c) in &cat.categories {
                println!("{:<14} {}", ui::bold(id), if lang == Lang::Fr { &c.fr } else { &c.en });
            }
        }
        ListWhat::Packs => {
            for (id, p) in cat.packs.iter().filter(|(_, p)| category.is_none_or(|c| p.category == c)) {
                println!("{:<18} {:<28} {}", ui::bold(id), p.name.get(lang), ui::dim(&p.apps.join(", ")));
            }
        }
        ListWhat::Apps => {
            for (id, a) in cat.apps.iter().filter(|(_, a)| !a.hidden && category.is_none_or(|c| a.category == c)) {
                let src = distro.map(|d| a.source(d).label().to_string()).unwrap_or_default();
                let src = match src.as_str() {
                    "" => String::new(),
                    "unavailable" => ui::red(&format!("{src:<11}")),
                    "native" => ui::green(&format!("{src:<11}")),
                    _ => ui::yellow(&format!("{src:<11}")),
                };
                println!("{:<18} {src} {:<12} {}", ui::bold(id), a.category, ui::dim(a.desc.get(lang)));
            }
        }
        ListWhat::Wallpapers => {
            for w in &cat.wallpapers {
                println!("builtin:{:<16} {}", w.id, w.name);
            }
        }
        ListWhat::Modules => {
            for m in BarModule::ALL {
                println!("{m}");
            }
        }
        ListWhat::Widgets => {
            use lf_core::widgets::{self, OptKind, OptSpec};
            let fr = lang == Lang::Fr;
            let line = |sp: &OptSpec| {
                let kind = match sp.kind {
                    OptKind::Bool => "true|false".to_string(),
                    OptKind::Int { min, max } => format!("{min}..{max}"),
                    OptKind::Float { min, max, .. } => format!("{min}..{max}"),
                    OptKind::Choice { choices } => choices.iter().map(|c| c.value).collect::<Vec<_>>().join("|"),
                    OptKind::Multi { choices } => {
                        format!(
                            "{} ({})",
                            choices.iter().map(|c| c.value).collect::<Vec<_>>().join(","),
                            t("liste", "list")
                        )
                    }
                    OptKind::Text | OptKind::LongText => t("texte", "text").into(),
                    OptKind::Font => t("police, ex. Inter", "font, e.g. Inter").into(),
                    OptKind::Color => "#rrggbb".into(),
                    OptKind::Image => "builtin:<id> | <path>".into(),
                    OptKind::Apps => {
                        t("applis, ex. terminal,browser,files", "apps, e.g. terminal,browser,files").into()
                    }
                };
                let default = if sp.default.is_empty() { String::new() } else { format!(" = {}", sp.default) };
                println!(
                    "    {:<14} {:<44} {}",
                    sp.key,
                    format!("{kind}{default}"),
                    ui::dim(if fr { sp.fr } else { sp.en })
                );
            };
            for w in WidgetKind::ALL {
                println!("{}", ui::bold(w.as_str()));
                widgets::options(*w).iter().for_each(line);
            }
            println!("{}", ui::bold(t("tous (la carte)", "all (the card)")));
            widgets::COMMON.iter().for_each(line);
        }
    }
    Ok(())
}

fn doctor() -> Result<()> {
    let h = host::detect();
    ui::title(&format!("Linux Factory {} — {} {}", env!("CARGO_PKG_VERSION"), h.os, h.arch));
    let line = |ok: bool, name: &str, detail: &str| {
        let mark = if ok { ui::green("✔") } else { ui::yellow("·") };
        println!("{mark} {name:<16} {}", ui::dim(detail));
    };
    let path = |p: &Option<String>| p.clone().unwrap_or_else(|| t("absent", "missing").into());
    let min = lf_core::gen::mkosi::MKOSI_MIN_MAJOR;
    let mkosi_old = h.mkosi_version.is_some_and(|v| v < min);
    let mkosi_detail = match (h.mkosi_version, mkosi_old) {
        (Some(v), true) => format!(
            "{} — {v} < {min} : {}",
            path(&h.mkosi),
            t("trop ancien, la construction passe par Docker", "too old, builds go through Docker")
        ),
        (Some(v), false) => format!("{} ({v})", path(&h.mkosi)),
        (None, _) => path(&h.mkosi),
    };
    line(h.mkosi.is_some() && !mkosi_old, "mkosi", &mkosi_detail);
    line(
        h.docker_running,
        "docker",
        &match (&h.docker, h.docker_running) {
            (Some(p), true) => p.clone(),
            (Some(_), false) => t("installé mais arrêté", "installed but not running").into(),
            (None, _) => t("absent", "missing").into(),
        },
    );
    line(h.podman.is_some(), "podman", &path(&h.podman));
    line(h.qemu.is_some(), "qemu", &path(&h.qemu));
    line(h.qemu_img.is_some(), "qemu-img", &path(&h.qemu_img));
    line(h.ovmf.is_some(), "UEFI (OVMF)", &path(&h.ovmf));
    if h.os == "linux" {
        line(h.kvm, "KVM", if h.kvm { "/dev/kvm" } else { t("absent : VM lente", "missing: slow VM") });
    }
    // The other processor: building through QEMU user emulation, testing in an emulated VM.
    let other = match CpuArch::host() {
        Some(CpuArch::Aarch64) => CpuArch::X86_64,
        _ => CpuArch::Aarch64,
    };
    let emulated = h.os != "linux" || h.emulates.iter().any(|a| a == other.as_str());
    let vm_other = host::which(other.qemu()).is_some() && vm::find_firmware(other).is_some();
    let detail = match (emulated, vm_other) {
        (true, true) => t("construction et VM émulées (plus lentes)", "emulated build and VM (slower)").to_string(),
        (true, false) => {
            format!("{} {}", t("construction émulée ; VM :", "emulated build; VM:"), other.qemu())
        }
        (false, _) => t(
            "installe qemu-user-static pour construire des images pour ce processeur",
            "install qemu-user-static to build images for this processor",
        )
        .to_string(),
    };
    line(emulated, &format!("images {}", other.label()), &detail);
    println!();
    line(
        h.iso_tools_missing.is_empty(),
        "ISO (xorriso, mtools…)",
        &if h.iso_tools_missing.is_empty() {
            t("présents", "present").to_string()
        } else {
            format!("{} {}", t("manquent :", "missing:"), h.iso_tools_missing.join(", "))
        },
    );
    println!();
    match build::choose_runner(Runner::Auto, &h, false, false) {
        Ok(r) => ui::ok(&format!("{} {r:?}", t("Construction possible avec", "Can build with"))),
        Err(e) => println!("{} {e}", ui::yellow("!")),
    }
    match build::choose_runner(Runner::Auto, &h, true, false) {
        Ok(r) => ui::ok(&format!("{} {r:?}", t("ISO possible avec", "ISO possible with"))),
        Err(e) => println!("{} {e}", ui::yellow("!")),
    }
    if h.qemu.is_none() || h.ovmf.is_none() {
        println!(
            "{} {}",
            ui::yellow("!"),
            t(
                "Pour tester en VM : installe QEMU (Linux : qemu + ovmf/edk2 ; macOS : brew install qemu ; Windows : qemu.org).",
                "To test in a VM: install QEMU (Linux: qemu + ovmf/edk2; macOS: brew install qemu; Windows: qemu.org)."
            )
        );
    }
    println!("{} {}", ui::dim(t("Dossier de travail :", "Working directory:")), host::default_workdir().display());
    Ok(())
}

fn gui(port: u16) -> Result<()> {
    // Prefer the desktop app when installed next to `lf` or in PATH.
    let exe_dir = std::env::current_exe().ok().and_then(|p| p.parent().map(Path::to_path_buf));
    let names = ["linux-factory", "Linux Factory"];
    for n in names {
        let candidate =
            exe_dir.as_ref().map(|d| d.join(if cfg!(windows) { format!("{n}.exe") } else { n.to_string() }));
        if let Some(c) = candidate.filter(|c| c.is_file()).or_else(|| host::which(n)) {
            std::process::Command::new(c).spawn()?;
            return Ok(());
        }
    }
    // Otherwise serve the web editor and open the browser.
    let static_dir = std::env::var_os("LF_WEB_DIR")
        .map(PathBuf::from)
        .or_else(|| exe_dir.as_ref().map(|d| d.join("web")).filter(|d| d.join("index.html").is_file()))
        .or_else(|| Some(PathBuf::from("app/dist")).filter(|d| d.join("index.html").is_file()));
    if static_dir.is_none() {
        bail!(
            "{}",
            t(
                "éditeur web introuvable : compile-le (cd app && npm install && npm run build) ou installe l'application",
                "web editor not found: build it (cd app && npm install && npm run build) or install the desktop app"
            )
        );
    }
    serve::serve("127.0.0.1", port, static_dir, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cli_parses() {
        use clap::CommandFactory;
        Cli::command().debug_assert();
    }
}
