//! Boot a built image in QEMU (UEFI) on Linux, macOS or Windows.

use crate::build::Step;
use crate::host::which;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct VmOptions {
    pub memory_mb: u32,
    pub cpus: u32,
    /// virtio-gpu with OpenGL (needed by Hyprland for smooth rendering).
    pub gl: bool,
    /// Discard changes on exit.
    pub snapshot: bool,
    /// Extra virtual disks (e.g. a blank disk to try the installer on).
    pub disks: Vec<PathBuf>,
    /// Secure Boot firmware, variables in Setup Mode: systemd-boot enrolls
    /// the image's keys on first boot, then only signed code runs.
    pub secure_boot: bool,
}
impl Default for VmOptions {
    fn default() -> Self {
        VmOptions { memory_mb: 4096, cpus: 4, gl: true, snapshot: false, disks: vec![], secure_boot: false }
    }
}

pub fn is_iso(image: &Path) -> bool {
    image.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("iso"))
}

/// Blank 64 GiB virtual disk next to an ISO, to try the installer on
/// (created once, sparse). Boot it afterwards with `lf run <file>`.
pub fn install_test_disk(iso: &Path) -> Option<PathBuf> {
    let disk = iso.with_extension("install-test.qcow2");
    if disk.is_file() {
        return Some(disk);
    }
    let qemu_img = which("qemu-img")?;
    let ok = std::process::Command::new(qemu_img)
        .args(["create", "-q", "-f", "qcow2"])
        .arg(&disk)
        .arg("64G")
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    ok.then_some(disk)
}

/// UEFI firmware: `(code, vars template)`.
pub fn find_ovmf() -> Option<(PathBuf, Option<PathBuf>)> {
    let candidates: &[(&str, &str)] = &[
        ("/usr/share/OVMF/OVMF_CODE_4M.fd", "/usr/share/OVMF/OVMF_VARS_4M.fd"),
        ("/usr/share/OVMF/OVMF_CODE.fd", "/usr/share/OVMF/OVMF_VARS.fd"),
        ("/usr/share/edk2/x64/OVMF_CODE.4m.fd", "/usr/share/edk2/x64/OVMF_VARS.4m.fd"),
        ("/usr/share/edk2-ovmf/x64/OVMF_CODE.fd", "/usr/share/edk2-ovmf/x64/OVMF_VARS.fd"),
        ("/usr/share/edk2/ovmf/OVMF_CODE.fd", "/usr/share/edk2/ovmf/OVMF_VARS.fd"),
        ("/usr/share/qemu/ovmf-x86_64-code.bin", "/usr/share/qemu/ovmf-x86_64-vars.bin"),
        ("/usr/share/qemu/edk2-x86_64-code.fd", "/usr/share/qemu/edk2-i386-vars.fd"),
        ("/opt/homebrew/share/qemu/edk2-x86_64-code.fd", "/opt/homebrew/share/qemu/edk2-i386-vars.fd"),
        ("/usr/local/share/qemu/edk2-x86_64-code.fd", "/usr/local/share/qemu/edk2-i386-vars.fd"),
        (r"C:\Program Files\qemu\share\edk2-x86_64-code.fd", r"C:\Program Files\qemu\share\edk2-i386-vars.fd"),
    ];
    candidates.iter().find(|(c, _)| Path::new(c).is_file()).map(|(c, v)| {
        let vars = Path::new(v).is_file().then(|| PathBuf::from(v));
        (PathBuf::from(c), vars)
    })
}

/// Whether an image was built signed for Secure Boot: its build context
/// (`<dir>/mkosi.output/<image>`) keeps the recipe it was built from.
pub fn built_for_secure_boot(image: &Path) -> bool {
    let Some(dir) = image.parent().and_then(Path::parent) else { return false };
    std::fs::read_to_string(dir.join("recipe.lf.toml"))
        .ok()
        .and_then(|t| crate::recipe::Recipe::from_toml(&t).ok())
        .is_some_and(|r| r.disk.secure_boot)
}

/// UEFI firmware with Secure Boot (needs SMM): `(code, empty vars template)`.
pub fn find_ovmf_secboot() -> Option<(PathBuf, PathBuf)> {
    let candidates: &[(&str, &str)] = &[
        ("/usr/share/OVMF/OVMF_CODE_4M.secboot.fd", "/usr/share/OVMF/OVMF_VARS_4M.fd"),
        ("/usr/share/OVMF/OVMF_CODE.secboot.fd", "/usr/share/OVMF/OVMF_VARS.fd"),
        ("/usr/share/edk2/x64/OVMF_CODE.secboot.4m.fd", "/usr/share/edk2/x64/OVMF_VARS.4m.fd"),
        ("/usr/share/edk2/ovmf/OVMF_CODE.secboot.fd", "/usr/share/edk2/ovmf/OVMF_VARS.fd"),
        ("/usr/share/edk2-ovmf/x64/OVMF_CODE.secboot.fd", "/usr/share/edk2-ovmf/x64/OVMF_VARS.fd"),
        ("/usr/share/qemu/ovmf-x86_64-smm-code.bin", "/usr/share/qemu/ovmf-x86_64-vars.bin"),
    ];
    candidates
        .iter()
        .find(|(c, v)| Path::new(c).is_file() && Path::new(v).is_file())
        .map(|(c, v)| (PathBuf::from(c), PathBuf::from(v)))
}

/// Build the QEMU command line for an image.
pub fn qemu_command(image: &Path, opts: &VmOptions) -> Result<Step, String> {
    let qemu = which("qemu-system-x86_64").ok_or_else(|| {
        "QEMU not found: install qemu (Linux: package manager, macOS: brew install qemu, Windows: qemu.org) / QEMU introuvable".to_string()
    })?;
    let secboot = if opts.secure_boot { find_ovmf_secboot() } else { None };
    let (code, vars) = match &secboot {
        Some((c, v)) => (c.clone(), Some(v.clone())),
        None => {
            find_ovmf().ok_or_else(|| "UEFI firmware (OVMF/edk2) not found / firmware UEFI introuvable".to_string())?
        }
    };
    let format = match image.extension().and_then(|e| e.to_str()) {
        Some("iso") => "iso",
        Some("qcow2") => "qcow2",
        Some("vmdk") => "vmdk",
        Some("vdi") => "vdi",
        _ => "raw",
    };
    let os = std::env::consts::OS;
    let mut args: Vec<String> = Vec::new();
    let mut push = |a: &[&str]| args.extend(a.iter().map(|s| s.to_string()));
    push(&["-name", "Linux Factory VM", "-machine", if secboot.is_some() { "q35,smm=on" } else { "q35" }]);
    if secboot.is_some() {
        push(&["-global", "driver=cfi.pflash01,property=secure,value=on"]);
    }
    match os {
        "linux" if Path::new("/dev/kvm").exists() => push(&["-accel", "kvm", "-cpu", "host"]),
        "macos" if std::env::consts::ARCH == "x86_64" => push(&["-accel", "hvf", "-cpu", "host"]),
        "windows" => push(&["-accel", "whpx", "-accel", "tcg", "-cpu", "max"]),
        _ => push(&["-accel", "tcg", "-cpu", "max"]),
    }
    push(&["-smp", &opts.cpus.to_string(), "-m", &opts.memory_mb.to_string()]);
    push(&["-drive", &format!("if=pflash,format=raw,readonly=on,file={}", code.display())]);
    if let Some(v) = vars {
        // Each image gets its own writable copy of the UEFI variables.
        let local = image.with_extension(if secboot.is_some() { "sb-efivars.fd" } else { "efivars.fd" });
        if !local.exists() {
            std::fs::copy(&v, &local).map_err(|e| e.to_string())?;
        }
        push(&["-drive", &format!("if=pflash,format=raw,file={}", local.display())]);
    }
    if format == "iso" {
        push(&["-drive", &format!("file={},media=cdrom,readonly=on,format=raw", image.display())]);
    } else {
        push(&["-drive", &format!("file={},if=virtio,format={format}", image.display())]);
    }
    for d in &opts.disks {
        let f = if d.extension().and_then(|e| e.to_str()) == Some("qcow2") { "qcow2" } else { "raw" };
        push(&["-drive", &format!("file={},if=virtio,format={f}", d.display())]);
    }
    push(&["-nic", "user,model=virtio-net-pci", "-device", "qemu-xhci", "-device", "usb-tablet"]);
    match (os, opts.gl) {
        ("linux", true) => push(&["-device", "virtio-vga-gl", "-display", "gtk,gl=on"]),
        ("linux", false) => push(&["-device", "virtio-vga", "-display", "gtk"]),
        ("macos", _) => push(&["-device", "virtio-gpu-pci", "-display", "cocoa"]),
        (_, true) => push(&["-device", "virtio-vga-gl", "-display", "sdl,gl=on"]),
        (_, false) => push(&["-device", "virtio-vga", "-display", "sdl"]),
    }
    if opts.snapshot {
        push(&["-snapshot"]);
    }
    Ok(Step { label: "QEMU".into(), program: qemu.display().to_string(), args, cwd: None, skip_if: None, tail: None })
}

/// Launch the VM (detached).
pub fn launch(image: &Path, opts: &VmOptions) -> Result<std::process::Child, String> {
    let step = qemu_command(image, opts)?;
    std::process::Command::new(&step.program).args(&step.args).spawn().map_err(|e| e.to_string())
}
