//! Building a rendered context into a disk image with mkosi, natively (Linux)
//! or inside a container (Windows, macOS, Linux without mkosi).

use crate::host::{self, HostReport};
use crate::recipe::ImageFormat;
use serde::{Deserialize, Serialize};
use std::io::{BufRead, BufReader, IsTerminal};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;

pub const BUILDER_IMAGE: &str = "linux-factory-builder:0.1";
pub const BUILDER_DOCKERFILE: &str = include_str!("../../../builder/Dockerfile");
const CACHE_VOLUME: &str = "linux-factory-cache";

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
}
impl Step {
    fn new(label: &str, program: &str, args: &[&str]) -> Step {
        Step {
            label: label.into(),
            program: program.into(),
            args: args.iter().map(|s| s.to_string()).collect(),
            cwd: None,
            skip_if: None,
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

/// Choose how to run mkosi on this host.
pub fn choose_runner(pref: Runner, host: &HostReport) -> Result<Runner, BuildError> {
    let linux = host.os == "linux";
    match pref {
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
            if linux && host.mkosi.is_some() {
                Ok(Runner::Native)
            } else if host.docker_running {
                Ok(Runner::Docker)
            } else if host.podman.is_some() {
                Ok(Runner::Podman)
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

/// Output image path (after conversion).
pub fn artifact_path(dir: &Path, image_id: &str, format: ImageFormat) -> PathBuf {
    dir.join("mkosi.output").join(format!("{image_id}.{}", format.as_str()))
}

/// Commands to build the context in `dir`.
pub fn plan(
    dir: &Path,
    image_id: &str,
    format: ImageFormat,
    runner: Runner,
    host: &HostReport,
) -> Result<Vec<Step>, BuildError> {
    let dir = dir.canonicalize().unwrap_or_else(|_| dir.to_path_buf());
    // Windows verbatim paths (\\?\C:\...) are not understood by Docker.
    let dir_s = dir.display().to_string().trim_start_matches(r"\\?\").to_string();
    let raw = format!("mkosi.output/{image_id}.raw");
    let out = format!("mkosi.output/{image_id}.{}", format.as_str());
    let mut steps = Vec::new();
    match runner {
        Runner::Native | Runner::Auto => {
            let mkosi_args = ["-C", dir_s.as_str(), "--tools-tree=default", "--force", "build"];
            let mut s = if host.is_root {
                Step::new("mkosi build", "mkosi", &mkosi_args)
            } else {
                // mkosi needs root. Without a terminal (desktop app) sudo cannot
                // ask for the password: use the graphical polkit prompt instead.
                let elevate =
                    if std::io::stdin().is_terminal() || host::which("pkexec").is_none() { "sudo" } else { "pkexec" };
                let mut args = vec!["mkosi"];
                args.extend(mkosi_args);
                Step::new(&format!("mkosi build ({elevate})"), elevate, &args)
            };
            s.cwd = Some(dir.clone());
            steps.push(s);
            if format != ImageFormat::Raw {
                let mut c =
                    Step::new("convert image", "qemu-img", &["convert", "-p", "-O", format.as_str(), &raw, &out]);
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
            let vol = format!("{dir_s}:/work");
            let cache = format!("{CACHE_VOLUME}:/work/mkosi.cache");
            steps.push(Step::new(
                "mkosi build (container)",
                engine,
                &[
                    "run",
                    "--rm",
                    "--privileged",
                    "-v",
                    &vol,
                    "-v",
                    &cache,
                    "-w",
                    "/work",
                    BUILDER_IMAGE,
                    "mkosi",
                    "--tools-tree=default",
                    "--force",
                    "build",
                ],
            ));
            if format != ImageFormat::Raw {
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
                        format.as_str(),
                        &raw,
                        &out,
                    ],
                ));
            }
        }
    }
    Ok(steps)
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
            readers.push(std::thread::spawn(move || {
                for line in BufReader::new(out).lines().map_while(Result::ok) {
                    let _ = tx.send(line);
                }
            }));
        }
        if let Some(err) = child.stderr.take() {
            let tx = tx.clone();
            readers.push(std::thread::spawn(move || {
                for line in BufReader::new(err).lines().map_while(Result::ok) {
                    let _ = tx.send(line);
                }
            }));
        }
        drop(tx);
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
    format: ImageFormat,
    pref: Runner,
    on_line: impl FnMut(&str),
) -> Result<PathBuf, BuildError> {
    let host = host::detect();
    let runner = choose_runner(pref, &host)?;
    let steps = plan(dir, image_id, format, runner, &host)?;
    run_plan(&steps, on_line)?;
    Ok(artifact_path(dir, image_id, format))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn host(os: &str, mkosi: bool, docker: bool) -> HostReport {
        HostReport {
            os: os.into(),
            arch: "x86_64".into(),
            mkosi: mkosi.then(|| "/usr/bin/mkosi".into()),
            docker: docker.then(|| "/usr/bin/docker".into()),
            docker_running: docker,
            podman: None,
            qemu: None,
            qemu_img: None,
            ovmf: None,
            kvm: false,
            is_root: true,
        }
    }

    #[test]
    fn runner_choice() {
        assert_eq!(choose_runner(Runner::Auto, &host("linux", true, true)).unwrap(), Runner::Native);
        assert_eq!(choose_runner(Runner::Auto, &host("macos", false, true)).unwrap(), Runner::Docker);
        assert_eq!(choose_runner(Runner::Auto, &host("windows", false, true)).unwrap(), Runner::Docker);
        assert!(choose_runner(Runner::Auto, &host("windows", false, false)).is_err());
        assert!(choose_runner(Runner::Native, &host("macos", true, false)).is_err());
    }

    #[test]
    fn docker_plan_mounts_context() {
        let tmp = std::env::temp_dir();
        let steps = plan(&tmp, "my-os", ImageFormat::Qcow2, Runner::Docker, &host("macos", false, true)).unwrap();
        assert_eq!(steps.len(), 3);
        assert!(steps[1].args.iter().any(|a| a.ends_with(":/work")));
        assert!(steps[2].args.contains(&"mkosi.output/my-os.qcow2".to_string()));
    }
}
