//! Host detection: which tools are available to build and test images.

use serde::Serialize;
use std::path::PathBuf;
use std::process::{Command, Stdio};

#[derive(Debug, Clone, Serialize)]
pub struct HostReport {
    pub os: String,
    pub arch: String,
    pub mkosi: Option<String>,
    pub docker: Option<String>,
    pub docker_running: bool,
    pub podman: Option<String>,
    pub qemu: Option<String>,
    pub qemu_img: Option<String>,
    pub ovmf: Option<String>,
    pub kvm: bool,
    pub is_root: bool,
    /// Tools missing on this host to assemble an ISO natively.
    pub iso_tools_missing: Vec<String>,
    /// Secure Boot: openssl (keys) and sbsigntools (signed ISO).
    pub signing_tools_missing: Vec<String>,
}

/// Find an executable in PATH.
pub fn which(name: &str) -> Option<PathBuf> {
    let exts: Vec<String> = if cfg!(windows) {
        std::env::var("PATHEXT").unwrap_or(".EXE;.CMD;.BAT".into()).split(';').map(|s| s.to_ascii_lowercase()).collect()
    } else {
        vec![String::new()]
    };
    let path = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path) {
        for ext in &exts {
            let p = dir.join(format!("{name}{ext}"));
            if p.is_file() {
                return Some(p);
            }
        }
    }
    if cfg!(windows) && name.starts_with("qemu") {
        let p = PathBuf::from(format!(r"C:\Program Files\qemu\{name}.exe"));
        if p.is_file() {
            return Some(p);
        }
    }
    None
}

fn quiet_ok(program: &str, args: &[&str]) -> bool {
    Command::new(program)
        .args(args)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

pub fn is_root() -> bool {
    #[cfg(unix)]
    {
        std::env::var("USER").map(|u| u == "root").unwrap_or(false)
            || Command::new("id").arg("-u").output().map(|o| o.stdout.starts_with(b"0")).unwrap_or(false)
    }
    #[cfg(not(unix))]
    {
        false
    }
}

pub fn detect() -> HostReport {
    let s = |p: Option<PathBuf>| p.map(|p| p.display().to_string());
    let docker = which("docker");
    let docker_running = docker.is_some() && quiet_ok("docker", &["info"]);
    HostReport {
        os: std::env::consts::OS.into(),
        arch: std::env::consts::ARCH.into(),
        mkosi: s(which("mkosi")),
        docker: s(docker),
        docker_running,
        podman: s(which("podman")),
        qemu: s(which("qemu-system-x86_64")),
        qemu_img: s(which("qemu-img")),
        ovmf: crate::vm::find_ovmf().map(|(c, _)| c.display().to_string()),
        kvm: std::path::Path::new("/dev/kvm").exists(),
        is_root: is_root(),
        iso_tools_missing: ["xorriso", "mkfs.fat", "mcopy", "zstd"]
            .into_iter()
            .filter(|t| which(t).is_none())
            .map(String::from)
            .collect(),
        signing_tools_missing: std::iter::once("openssl")
            .chain(crate::secureboot::ISO_SIGNING_TOOLS)
            .filter(|t| which(t).is_none())
            .map(String::from)
            .collect(),
    }
}

/// Default directory for builds: `~/LinuxFactory`.
pub fn default_workdir() -> PathBuf {
    home_dir().join("LinuxFactory")
}

/// The user's home directory.
pub fn home_dir() -> PathBuf {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}
