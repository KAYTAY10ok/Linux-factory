//! Building a rendered context into a disk image with mkosi, natively (Linux)
//! or inside a container (Windows, macOS, Linux without mkosi).

use crate::host::{self, HostReport};
use crate::recipe::Output;
use serde::{Deserialize, Serialize};
use std::io::{BufReader, IsTerminal};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;

pub const BUILDER_IMAGE: &str = "linux-factory-builder:0.5";
pub const BUILDER_DOCKERFILE: &str = include_str!("../../../builder/Dockerfile");
const CACHE_VOLUME: &str = "linux-factory-cache";
/// LUKS passphrase of an encrypted image, written in the build context only
/// for the time of the build (mode 0600), then removed.
pub const PASSPHRASE_FILE: &str = "mkosi.passphrase";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Runner {
    #[default]
    Auto,
    Native,
    Docker,
    Podman,
}
impl std::str::FromStr for Runner {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, String> {
        match s {
            "auto" => Ok(Runner::Auto),
            "native" => Ok(Runner::Native),
            "docker" => Ok(Runner::Docker),
            "podman" => Ok(Runner::Podman),
            _ => Err(format!("unknown runner {s} (auto|native|docker|podman)")),
        }
    }
}

/// One command of a build plan.
#[derive(Debug, Clone, Serialize)]
pub struct Step {
    pub label: String,
    pub program: String,
    pub args: Vec<String>,
    pub cwd: Option<PathBuf>,
    /// Skip this step if this command succeeds (used to avoid rebuilding the builder image).
    #[serde(skip)]
    pub skip_if: Option<(String, Vec<String>)>,
    /// Progress written to this file by a detached (elevated) process.
    #[serde(skip)]
    pub tail: Option<PathBuf>,
}
impl Step {
    pub fn from_args(label: &str, program: &str, args: &[&str]) -> Step {
        Step::new(label, program, args)
    }
    fn new(label: &str, program: &str, args: &[&str]) -> Step {
        Step {
            label: label.into(),
            program: program.into(),
            args: args.iter().map(|s| s.to_string()).collect(),
            cwd: None,
            skip_if: None,
            tail: None,
        }
    }
    pub fn display(&self) -> String {
        let mut s = self.program.clone();
        for a in &self.args {
            s.push(' ');
            if a.contains(' ') {
                s.push_str(&format!("\"{a}\""))
            } else {
                s.push_str(a)
            }
        }
        s
    }
}

#[derive(Debug, thiserror::Error)]
pub enum BuildError {
    #[error("{0}")]
    NoRunner(String),
    #[error("step `{0}` failed ({1})")]
    StepFailed(String, String),
    #[error("cannot start `{0}`: {1}")]
    Spawn(String, std::io::Error),
    #[error("i/o error: {0}")]
    Io(#[from] std::io::Error),
}

/// Choose how to run mkosi on this host. `live`: the build ends with the ISO
/// assembly, which natively needs xorriso, mtools and mkfs.fat too.
/// `secure_boot`: keys are made with openssl, and a signed ISO needs sbsigntools.
pub fn choose_runner(pref: Runner, host: &HostReport, live: bool, secure_boot: bool) -> Result<Runner, BuildError> {
    let linux = host.os == "linux";
    let iso_ok = !live || host.iso_tools_missing.is_empty();
    let signing_missing: Vec<String> = if secure_boot {
        host.signing_tools_missing.iter().filter(|t| live || t.as_str() == "openssl").cloned().collect()
    } else {
        vec![]
    };
    let min = crate::gen::mkosi::MKOSI_MIN_MAJOR;
    let mkosi_old = host.mkosi_version.filter(|v| *v < min);
    let native_ok = linux && host.mkosi.is_some() && mkosi_old.is_none() && iso_ok && signing_missing.is_empty();
    match pref {
        Runner::Native if linux && host.mkosi.is_some() && mkosi_old.is_some() => Err(BuildError::NoRunner(format!(
            "mkosi {v} is too old: version {min} or later is needed (pipx install git+https://github.com/systemd/mkosi.git@{tag}), or use --runner docker / mkosi {v} est trop ancien : il faut la version {min} ou plus, ou --runner docker",
            v = mkosi_old.unwrap_or_default(),
            tag = crate::gen::mkosi::MKOSI_VERSION,
        ))),
        Runner::Native if linux && host.mkosi.is_some() && !iso_ok => Err(BuildError::NoRunner(format!(
            "the ISO needs {} on this host, or use --runner docker / l'ISO nécessite {} sur cette machine, ou --runner docker",
            host.iso_tools_missing.join(", "),
            host.iso_tools_missing.join(", ")
        ))),
        Runner::Native if linux && host.mkosi.is_some() && !signing_missing.is_empty() => {
            Err(BuildError::NoRunner(format!(
                "Secure Boot signing needs {} on this host (openssl, sbsigntools), or use --runner docker / la signature Secure Boot nécessite {} sur cette machine, ou --runner docker",
                signing_missing.join(", "),
                signing_missing.join(", ")
            )))
        }
        Runner::Native if !linux => Err(BuildError::NoRunner(
            "native builds need Linux; use --runner docker (Docker Desktop) / les constructions natives nécessitent Linux".into(),
        )),
        Runner::Native if host.mkosi.is_none() => Err(BuildError::NoRunner(
            "mkosi not found: install mkosi or use --runner docker / mkosi introuvable".into(),
        )),
        Runner::Docker if !host.docker_running => Err(BuildError::NoRunner(
            "Docker is not running: start Docker Desktop / Docker n'est pas démarré".into(),
        )),
        Runner::Podman if host.podman.is_none() => Err(BuildError::NoRunner("podman not found / podman introuvable".into())),
        Runner::Auto => {
            if native_ok {
                Ok(Runner::Native)
            } else if host.docker_running {
                Ok(Runner::Docker)
            } else if host.podman.is_some() {
                Ok(Runner::Podman)
            } else if let (true, Some(v)) = (linux, mkosi_old) {
                Err(BuildError::NoRunner(format!(
                    "mkosi {v} is too old: install mkosi {min} or later (pipx install git+https://github.com/systemd/mkosi.git@{tag}) or Docker.\n\
                     mkosi {v} est trop ancien : installe mkosi {min} ou plus, ou Docker.",
                    tag = crate::gen::mkosi::MKOSI_VERSION,
                )))
            } else {
                Err(BuildError::NoRunner(
                    "No build tool found. Install Docker Desktop (Windows/macOS/Linux) or mkosi (Linux).\n\
                     Aucun outil de construction : installe Docker Desktop (Windows/macOS/Linux) ou mkosi (Linux)."
                        .into(),
                ))
            }
        }
        other => Ok(other),
    }
}

/// Building for another processor runs the image's own programs (package
/// scripts, the system set-up) through QEMU user emulation.
pub fn check_arch(arch: crate::recipe::CpuArch, runner: Runner, host: &HostReport) -> Result<(), BuildError> {
    if crate::recipe::CpuArch::host() == Some(arch) || host.emulates.iter().any(|a| a == arch.as_str()) {
        return Ok(());
    }
    // Docker Desktop and podman machine (macOS, Windows) emulate other processors.
    if host.os != "linux" && matches!(runner, Runner::Docker | Runner::Podman) {
        return Ok(());
    }
    Err(BuildError::NoRunner(format!(
        "building a {a} image on this computer needs QEMU user emulation: install qemu-user-static \
         (Debian/Ubuntu: sudo apt install qemu-user-static binfmt-support; Fedora: sudo dnf install qemu-user-static; \
         Arch: sudo pacman -S qemu-user-static qemu-user-static-binfmt), then build again / \
         construire une image {a} sur cet ordinateur demande l'émulation QEMU : installe qemu-user-static, puis relance",
        a = arch.label()
    )))
}

/// Processor architecture of a build context (from the recipe it keeps).
pub fn context_arch(dir: &Path) -> crate::recipe::CpuArch {
    std::fs::read_to_string(dir.join("recipe.lf.toml"))
        .ok()
        .and_then(|t| crate::recipe::Recipe::from_toml(&t).ok())
        .map(|r| r.base.arch)
        .unwrap_or_default()
}

/// Final artifact: the converted VM image, the raw disk image (USB, install)
/// or the ISO.
pub fn artifact_path(dir: &Path, image_id: &str, output: &Output) -> PathBuf {
    dir.join("mkosi.output").join(format!("{image_id}.{}", output.artifact_ext()))
}

/// Run a step as root: directly, with sudo in a terminal, or with the
/// graphical polkit prompt (desktop app, no terminal to ask for a password).
fn as_root(label: &str, program: &str, args: &[&str], host: &HostReport) -> Step {
    if host.is_root {
        return Step::new(label, program, args);
    }
    let elevate = if std::io::stdin().is_terminal() || host::which("pkexec").is_none() { "sudo" } else { "pkexec" };
    let mut a = vec![program];
    a.extend(args);
    Step::new(&format!("{label} ({elevate})"), elevate, &a)
}

/// What a build signs or encrypts.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Protection {
    /// The image is encrypted with the passphrase in [`PASSPHRASE_FILE`].
    pub encrypted: bool,
    /// Signed for Secure Boot with the user's keys ([`crate::secureboot`]).
    pub secure_boot: bool,
}
impl Protection {
    pub fn of(r: &crate::recipe::Recipe) -> Protection {
        Protection { encrypted: crate::gen::live::encrypted_image(r), secure_boot: r.disk.secure_boot }
    }
}

/// Commands to build the context in `dir`.
pub fn plan(
    dir: &Path,
    image_id: &str,
    output: &Output,
    runner: Runner,
    host: &HostReport,
    prot: Protection,
) -> Result<Vec<Step>, BuildError> {
    plan_with_keys(dir, image_id, output, runner, host, prot, &crate::secureboot::keys_dir())
}

pub fn plan_with_keys(
    dir: &Path,
    image_id: &str,
    output: &Output,
    runner: Runner,
    host: &HostReport,
    prot: Protection,
    keys: &Path,
) -> Result<Vec<Step>, BuildError> {
    use crate::secureboot::{self as sb, CERT, KEY};
    let dir = dir.canonicalize().unwrap_or_else(|_| dir.to_path_buf());
    // Windows verbatim paths (\\?\C:\...) are not understood by Docker.
    let dir_s = sb::docker_path(&dir);
    let raw = format!("mkosi.output/{image_id}.raw");
    let ext = output.artifact_ext();
    let out = format!("mkosi.output/{image_id}.{ext}");
    let convert = !matches!(ext, "raw" | "iso");
    let iso = ext == "iso";
    let mut steps = Vec::new();
    match runner {
        Runner::Native | Runner::Auto => {
            if prot.secure_boot {
                steps.extend(sb::keygen_step(keys, None, BUILDER_IMAGE)?);
            }
            let pass = format!("--passphrase={}", dir.join(PASSPHRASE_FILE).display());
            let sb_key = format!("--secure-boot-key={}", keys.join(KEY).display());
            let sb_cert = format!("--secure-boot-certificate={}", keys.join(CERT).display());
            let mut args = vec!["-C", dir_s.as_str(), "--tools-tree=default", "--force"];
            if prot.encrypted {
                args.push(pass.as_str());
            }
            if prot.secure_boot {
                args.extend([sb_key.as_str(), sb_cert.as_str()]);
            }
            args.push("build");
            let mut s = as_root("mkosi build", "mkosi", &args, host);
            s.cwd = Some(dir.clone());
            steps.push(s);
            if iso {
                let keys_s = keys.display().to_string();
                let mut a = vec!["./build-iso.sh"];
                if prot.secure_boot {
                    a.push(keys_s.as_str());
                }
                let mut i = as_root("assemble the ISO", "sh", &a, host);
                i.cwd = Some(dir.clone());
                steps.push(i);
            }
            if convert {
                let mut c = Step::new("convert image", "qemu-img", &["convert", "-p", "-O", ext, &raw, &out]);
                c.cwd = Some(dir.clone());
                steps.push(c);
            }
        }
        Runner::Docker | Runner::Podman => {
            let engine = if runner == Runner::Docker { "docker" } else { "podman" };
            let ctx_dir = std::env::temp_dir().join("linux-factory-builder");
            std::fs::create_dir_all(&ctx_dir)?;
            std::fs::write(ctx_dir.join("Dockerfile"), BUILDER_DOCKERFILE)?;
            let mut b = Step::new(
                "prepare builder image",
                engine,
                &["build", "-t", BUILDER_IMAGE, &ctx_dir.display().to_string()],
            );
            b.skip_if = Some((engine.into(), vec!["image".into(), "inspect".into(), BUILDER_IMAGE.into()]));
            steps.push(b);
            if prot.secure_boot {
                steps.extend(sb::keygen_step(keys, Some(engine), BUILDER_IMAGE)?);
            }
            let vol = format!("{dir_s}:/work");
            let cache = format!("{CACHE_VOLUME}:/work/mkosi.cache");
            let keys_vol = format!("{}:/keys:ro", sb::docker_path(keys));
            let mut args = vec!["run", "--rm", "--privileged", "-v", &vol, "-v", &cache];
            if prot.secure_boot {
                args.extend(["-v", keys_vol.as_str()]);
            }
            args.extend(["-w", "/work", BUILDER_IMAGE]);
            // Shared folders of Docker Desktop do not keep the 0600 mode mkosi
            // wants for secrets: copy them inside the container first.
            let mut script = String::new();
            let mut mkosi = String::from("exec mkosi --tools-tree=default --force");
            if prot.encrypted {
                script.push_str(&format!("install -m 600 {PASSPHRASE_FILE} /run/lf.passphrase && "));
                mkosi.push_str(" --passphrase=/run/lf.passphrase");
            }
            if prot.secure_boot {
                script.push_str(&format!("install -m 600 /keys/{KEY} /run/lf-sb.key && "));
                mkosi.push_str(&format!(" --secure-boot-key=/run/lf-sb.key --secure-boot-certificate=/keys/{CERT}"));
            }
            script.push_str(&mkosi);
            script.push_str(" build");
            if prot.encrypted || prot.secure_boot {
                args.extend(["sh", "-c", script.as_str()]);
            } else {
                args.extend(["mkosi", "--tools-tree=default", "--force", "build"]);
            }
            steps.push(Step::new("mkosi build (container)", engine, &args));
            if iso {
                let mut a = vec!["run", "--rm", "-v", &vol];
                if prot.secure_boot {
                    a.extend(["-v", keys_vol.as_str()]);
                }
                a.extend(["-w", "/work", BUILDER_IMAGE, "sh", "./build-iso.sh"]);
                if prot.secure_boot {
                    a.push("/keys");
                }
                steps.push(Step::new("assemble the ISO (container)", engine, &a));
            }
            if convert {
                steps.push(Step::new(
                    "convert image",
                    engine,
                    &[
                        "run",
                        "--rm",
                        "-v",
                        &vol,
                        "-w",
                        "/work",
                        BUILDER_IMAGE,
                        "qemu-img",
                        "convert",
                        "-O",
                        ext,
                        &raw,
                        &out,
                    ],
                ));
            }
        }
    }
    Ok(steps)
}

/// Forward lines ended by `\n` or `\r` (progress meters redraw with `\r`).
fn read_lines(r: impl std::io::Read, tx: &mpsc::Sender<String>) {
    let mut reader = BufReader::new(r);
    let mut buf = Vec::new();
    let mut byte = [0u8; 1];
    loop {
        match std::io::Read::read(&mut reader, &mut byte) {
            Ok(0) | Err(_) => break,
            Ok(_) => {
                if byte[0] == b'\n' || byte[0] == b'\r' {
                    if !buf.is_empty() {
                        let _ = tx.send(String::from_utf8_lossy(&buf).into_owned());
                        buf.clear();
                    }
                } else {
                    buf.push(byte[0]);
                }
            }
        }
    }
    if !buf.is_empty() {
        let _ = tx.send(String::from_utf8_lossy(&buf).into_owned());
    }
}

/// Run steps, streaming merged stdout/stderr lines to `on_line`.
pub fn run_plan(steps: &[Step], mut on_line: impl FnMut(&str)) -> Result<(), BuildError> {
    for step in steps {
        if let Some((prog, args)) = &step.skip_if {
            let ok = Command::new(prog)
                .args(args)
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .map(|s| s.success())
                .unwrap_or(false);
            if ok {
                on_line(&format!("==> {} (already done)", step.label));
                continue;
            }
        }
        on_line(&format!("==> {}", step.label));
        on_line(&format!("$ {}", step.display()));
        let mut cmd = Command::new(&step.program);
        cmd.args(&step.args).stdout(Stdio::piped()).stderr(Stdio::piped()).stdin(Stdio::null());
        if let Some(cwd) = &step.cwd {
            cmd.current_dir(cwd);
        }
        let mut child = cmd.spawn().map_err(|e| BuildError::Spawn(step.program.clone(), e))?;
        let (tx, rx) = mpsc::channel::<String>();
        let mut readers = Vec::new();
        if let Some(out) = child.stdout.take() {
            let tx = tx.clone();
            readers.push(std::thread::spawn(move || read_lines(out, &tx)));
        }
        if let Some(err) = child.stderr.take() {
            let tx = tx.clone();
            readers.push(std::thread::spawn(move || read_lines(err, &tx)));
        }
        drop(tx);
        if let Some(log) = &step.tail {
            // Forward what the detached process writes to its log while it runs.
            let mut seen = 0usize;
            let mut forward = |on_line: &mut dyn FnMut(&str)| {
                if let Ok(text) = std::fs::read_to_string(log) {
                    if text.len() > seen {
                        for l in text[seen..].lines().filter(|l| !l.trim().is_empty()) {
                            on_line(l.trim_start_matches('\u{feff}'));
                        }
                        seen = text.len();
                    }
                }
            };
            loop {
                forward(&mut on_line);
                if child.try_wait()?.is_some() {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(400));
            }
            forward(&mut on_line);
        }
        for line in rx {
            on_line(&line);
        }
        for r in readers {
            let _ = r.join();
        }
        let status = child.wait()?;
        if !status.success() {
            return Err(BuildError::StepFailed(step.label.clone(), status.to_string()));
        }
    }
    Ok(())
}

/// Detect host, choose runner and build.
pub fn build_context_dir(
    dir: &Path,
    image_id: &str,
    output: &Output,
    pref: Runner,
    passphrase: Option<&str>,
    secure_boot: bool,
    on_line: impl FnMut(&str),
) -> Result<PathBuf, BuildError> {
    let host = host::detect();
    let runner = choose_runner(pref, &host, output.is_live(), secure_boot)?;
    check_arch(context_arch(dir), runner, &host)?;
    let prot = Protection { encrypted: passphrase.is_some(), secure_boot };
    let steps = plan(dir, image_id, output, runner, &host, prot)?;
    with_passphrase(dir, passphrase, || run_plan(&steps, on_line))?;
    Ok(artifact_path(dir, image_id, output))
}

/// Run `f` with the LUKS passphrase written in the build context (owner-only),
/// and remove it afterwards, whatever happened.
pub fn with_passphrase<T>(
    dir: &Path,
    passphrase: Option<&str>,
    f: impl FnOnce() -> Result<T, BuildError>,
) -> Result<T, BuildError> {
    let Some(pass) = passphrase else { return f() };
    let path = dir.join(PASSPHRASE_FILE);
    write_secret(&path, pass)?;
    let out = f();
    let _ = std::fs::remove_file(&path);
    out
}

fn write_secret(path: &Path, secret: &str) -> std::io::Result<()> {
    let _ = std::fs::remove_file(path);
    let mut o = std::fs::OpenOptions::new();
    o.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        o.mode(0o600);
    }
    // No trailing newline: mkosi and cryptsetup read the file as is.
    std::io::Write::write_all(&mut o.open(path)?, secret.as_bytes())
}

/// Check a LUKS passphrase chosen for an encrypted image.
pub fn check_passphrase(p: &str) -> Result<(), crate::catalog::I18n> {
    if p.chars().count() < 8 {
        return Err(crate::catalog::I18n::new(
            "La phrase de passe du chiffrement doit faire au moins 8 caractères.",
            "The encryption passphrase needs at least 8 characters.",
        ));
    }
    if p.contains(['\n', '\r', '\0']) {
        return Err(crate::catalog::I18n::new(
            "La phrase de passe ne peut pas contenir de retour à la ligne.",
            "The passphrase cannot contain a line break.",
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn host(os: &str, mkosi: bool, docker: bool) -> HostReport {
        HostReport {
            os: os.into(),
            arch: "x86_64".into(),
            mkosi: mkosi.then(|| "/usr/bin/mkosi".into()),
            mkosi_version: mkosi.then_some(crate::gen::mkosi::MKOSI_MIN_MAJOR),
            docker: docker.then(|| "/usr/bin/docker".into()),
            docker_running: docker,
            podman: None,
            qemu: None,
            qemu_img: None,
            ovmf: None,
            kvm: false,
            is_root: true,
            iso_tools_missing: vec![],
            signing_tools_missing: vec![],
            emulates: vec![],
        }
    }

    #[test]
    fn old_mkosi_is_not_used() {
        let mut h = host("linux", true, true);
        h.mkosi_version = Some(20);
        assert_eq!(choose_runner(Runner::Auto, &h, false, false).unwrap(), Runner::Docker);
        let err = choose_runner(Runner::Native, &h, false, false).unwrap_err().to_string();
        assert!(err.contains("mkosi 20 is too old"), "{err}");
        h.docker_running = false;
        let err = choose_runner(Runner::Auto, &h, false, false).unwrap_err().to_string();
        assert!(err.contains("mkosi 20 is too old"), "{err}");
        h.docker_running = true;
        // Unknown version: trusted.
        h.mkosi_version = None;
        assert_eq!(choose_runner(Runner::Auto, &h, false, false).unwrap(), Runner::Native);
        assert_eq!(crate::host::mkosi_major("mkosi 27.1\n"), Some(27));
        assert_eq!(crate::host::mkosi_major("mkosi 28~devel"), Some(28));
        assert_eq!(crate::host::mkosi_major("mkosi v26"), Some(26));
        assert_eq!(crate::host::mkosi_major("garbage"), None);
    }

    #[test]
    fn runner_choice() {
        assert_eq!(choose_runner(Runner::Auto, &host("linux", true, true), false, false).unwrap(), Runner::Native);
        assert_eq!(choose_runner(Runner::Auto, &host("macos", false, true), false, false).unwrap(), Runner::Docker);
        assert_eq!(choose_runner(Runner::Auto, &host("windows", false, true), false, false).unwrap(), Runner::Docker);
        assert!(choose_runner(Runner::Auto, &host("windows", false, false), false, false).is_err());
        assert!(choose_runner(Runner::Native, &host("macos", true, false), false, false).is_err());
        // An ISO needs xorriso & co natively: fall back to the container.
        let mut h = host("linux", true, true);
        h.iso_tools_missing = vec!["xorriso".into()];
        assert_eq!(choose_runner(Runner::Auto, &h, true, false).unwrap(), Runner::Docker);
        assert!(choose_runner(Runner::Native, &h, true, false).is_err());
    }

    #[test]
    fn docker_plan_mounts_context() {
        let tmp = std::env::temp_dir();
        let mut out = Output::default();
        let steps =
            plan(&tmp, "my-os", &out, Runner::Docker, &host("macos", false, true), Protection::default()).unwrap();
        assert_eq!(steps.len(), 3);
        assert!(steps[1].args.iter().any(|a| a.ends_with(":/work")));
        assert!(steps[2].args.contains(&"mkosi.output/my-os.qcow2".to_string()));

        out.target = crate::recipe::OutputTarget::Iso;
        let steps =
            plan(&tmp, "my-os", &out, Runner::Docker, &host("macos", false, true), Protection::default()).unwrap();
        assert_eq!(steps.len(), 3);
        assert!(steps[2].args.contains(&"./build-iso.sh".to_string()));
        assert_eq!(artifact_path(&tmp, "my-os", &out).extension().unwrap(), "iso");

        out.target = crate::recipe::OutputTarget::Usb;
        let steps =
            plan(&tmp, "my-os", &out, Runner::Docker, &host("macos", false, true), Protection::default()).unwrap();
        assert_eq!(steps.len(), 2, "a persistent USB stick takes the raw disk image as is");
    }

    #[test]
    fn encrypted_builds_get_the_passphrase() {
        let tmp = std::env::temp_dir().join(format!("lf-pass-{}", std::process::id()));
        std::fs::create_dir_all(&tmp).unwrap();
        let out = Output::default();
        let enc = Protection { encrypted: true, secure_boot: false };
        let native = plan(&tmp, "my-os", &out, Runner::Native, &host("linux", true, false), enc).unwrap();
        assert!(native[0].args.iter().any(|a| a.starts_with("--passphrase=") && a.ends_with(PASSPHRASE_FILE)));
        let docker = plan(&tmp, "my-os", &out, Runner::Docker, &host("macos", false, true), enc).unwrap();
        let script = docker[1].args.last().unwrap();
        assert!(script.contains("install -m 600") && script.contains("--passphrase=/run/lf.passphrase"));
        let clear =
            plan(&tmp, "my-os", &out, Runner::Native, &host("linux", true, false), Protection::default()).unwrap();
        assert!(!clear[0].args.iter().any(|a| a.starts_with("--passphrase")));

        // The file exists only during the build, without a trailing newline, owner-only.
        let file = tmp.join(PASSPHRASE_FILE);
        with_passphrase(&tmp, Some("correct horse"), || {
            assert_eq!(std::fs::read_to_string(&file).unwrap(), "correct horse");
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                assert_eq!(std::fs::metadata(&file).unwrap().permissions().mode() & 0o777, 0o600);
            }
            Err::<(), _>(BuildError::NoRunner("boom".into()))
        })
        .unwrap_err();
        assert!(!file.exists(), "removed even when the build fails");
        assert!(check_passphrase("short").is_err());
        assert!(check_passphrase("line\nbreak!").is_err());
        assert!(check_passphrase("long enough").is_ok());
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn secure_boot_plans_sign_with_the_user_keys() {
        let tmp = std::env::temp_dir().join(format!("lf-sbplan-{}", std::process::id()));
        let keys = tmp.join("keys");
        std::fs::create_dir_all(&tmp).unwrap();
        let out = Output { target: crate::recipe::OutputTarget::Iso, ..Default::default() };
        let sb = Protection { encrypted: false, secure_boot: true };
        // Keys missing: they are created first, then used by mkosi and build-iso.sh.
        let native =
            plan_with_keys(&tmp, "my-os", &out, Runner::Native, &host("linux", true, false), sb, &keys).unwrap();
        assert!(native[0].label.contains("Secure Boot keys"));
        assert!(native[1].args.iter().any(|a| a.starts_with("--secure-boot-key=") && a.ends_with("db.key")));
        assert!(native[2].args.iter().any(|a| a.ends_with("keys")), "build-iso.sh gets the keys");
        let docker =
            plan_with_keys(&tmp, "my-os", &out, Runner::Docker, &host("macos", false, true), sb, &keys).unwrap();
        let build = docker.iter().find(|s| s.label.starts_with("mkosi build")).unwrap();
        assert!(build.args.iter().any(|a| a.ends_with(":/keys:ro")));
        assert!(build.args.last().unwrap().contains("--secure-boot-key=/run/lf-sb.key"));
        let iso = docker.iter().find(|s| s.label.starts_with("assemble")).unwrap();
        assert_eq!(iso.args.last().unwrap(), "/keys");
        // A signed ISO needs sbsigntools natively, else the container.
        let mut h = host("linux", true, true);
        h.signing_tools_missing = vec!["sbsign".into()];
        assert_eq!(choose_runner(Runner::Auto, &h, true, true).unwrap(), Runner::Docker);
        assert_eq!(
            choose_runner(Runner::Auto, &h, false, true).unwrap(),
            Runner::Native,
            "mkosi signs disk images itself"
        );
        assert!(choose_runner(Runner::Native, &h, true, true).is_err());
        let _ = std::fs::remove_dir_all(&tmp);
    }
}
