//! Boot a built image in QEMU (UEFI) on Linux, macOS or Windows.

use crate::build::Step;
use crate::host::which;
use crate::recipe::CpuArch;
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
    /// Processor of the image: an ARM image runs on an emulated (or, on an
    /// ARM host, virtualized) ARM machine.
    pub arch: CpuArch,
}
impl Default for VmOptions {
    fn default() -> Self {
        VmOptions {
            memory_mb: 4096,
            cpus: 4,
            gl: true,
            snapshot: false,
            disks: vec![],
            secure_boot: false,
            arch: CpuArch::X86_64,
        }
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

/// ARM (aarch64) UEFI firmware: `(code, vars template)`.
pub fn find_aavmf() -> Option<(PathBuf, Option<PathBuf>)> {
    let candidates: &[(&str, &str)] = &[
        ("/usr/share/AAVMF/AAVMF_CODE.fd", "/usr/share/AAVMF/AAVMF_VARS.fd"),
        ("/usr/share/edk2/aarch64/QEMU_EFI-pflash.raw", "/usr/share/edk2/aarch64/vars-template-pflash.raw"),
        ("/usr/share/edk2/aarch64/QEMU_CODE.fd", "/usr/share/edk2/aarch64/QEMU_VARS.fd"),
        ("/usr/share/qemu/edk2-aarch64-code.fd", "/usr/share/qemu/edk2-arm-vars.fd"),
        ("/opt/homebrew/share/qemu/edk2-aarch64-code.fd", "/opt/homebrew/share/qemu/edk2-arm-vars.fd"),
        ("/usr/local/share/qemu/edk2-aarch64-code.fd", "/usr/local/share/qemu/edk2-arm-vars.fd"),
        (r"C:\Program Files\qemu\share\edk2-aarch64-code.fd", r"C:\Program Files\qemu\share\edk2-arm-vars.fd"),
    ];
    candidates.iter().find(|(c, _)| Path::new(c).is_file()).map(|(c, v)| {
        let vars = Path::new(v).is_file().then(|| PathBuf::from(v));
        (PathBuf::from(c), vars)
    })
}

/// UEFI firmware for a processor architecture.
pub fn find_firmware(arch: CpuArch) -> Option<(PathBuf, Option<PathBuf>)> {
    match arch {
        CpuArch::X86_64 => find_ovmf(),
        CpuArch::Aarch64 => find_aavmf(),
    }
}

/// The recipe an image was built from: its build context
/// (`<dir>/mkosi.output/<image>`) keeps it.
pub fn built_recipe(image: &Path) -> Option<crate::recipe::Recipe> {
    let dir = image.parent().and_then(Path::parent)?;
    std::fs::read_to_string(dir.join("recipe.lf.toml")).ok().and_then(|t| crate::recipe::Recipe::from_toml(&t).ok())
}

/// Whether an image was built signed for Secure Boot.
pub fn built_for_secure_boot(image: &Path) -> bool {
    built_recipe(image).is_some_and(|r| r.disk.secure_boot)
}

/// Processor architecture of an image: from the recipe it was built from,
/// else from its partition table, else x86-64.
pub fn image_arch(image: &Path) -> CpuArch {
    built_recipe(image).map(|r| r.base.arch).or_else(|| crate::usb::image_arch(image)).unwrap_or_default()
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
    let arm = opts.arch == CpuArch::Aarch64;
    let qemu = which(opts.arch.qemu()).ok_or_else(|| {
        format!(
            "{} not found: install qemu{} (Linux: package manager, macOS: brew install qemu, Windows: qemu.org) / QEMU introuvable",
            opts.arch.qemu(),
            if arm { " with ARM support (Debian/Ubuntu: qemu-system-arm)" } else { "" }
        )
    })?;
    // The x86 Secure Boot firmware needs SMM; ARM firmware verifies
    // signatures without it, once systemd-boot has enrolled the keys.
    let secboot = if opts.secure_boot && !arm { find_ovmf_secboot() } else { None };
    let (code, vars) = match &secboot {
        Some((c, v)) => (c.clone(), Some(v.clone())),
        None => find_firmware(opts.arch).ok_or_else(|| {
            if arm {
                "ARM UEFI firmware (AAVMF/edk2-aarch64) not found: install qemu-efi-aarch64 (Debian/Ubuntu) or edk2-aarch64 / firmware UEFI ARM introuvable".to_string()
            } else {
                "UEFI firmware (OVMF/edk2) not found / firmware UEFI introuvable".to_string()
            }
        })?,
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
    let machine = match (arm, secboot.is_some()) {
        (true, _) => "virt",
        (false, true) => "q35,smm=on",
        (false, false) => "q35",
    };
    push(&["-name", "Linux Factory VM", "-machine", machine]);
    if secboot.is_some() {
        push(&["-global", "driver=cfi.pflash01,property=secure,value=on"]);
    }
    // Hardware virtualization only for an image of this host's processor;
    // another processor is emulated (slower).
    let native = CpuArch::host() == Some(opts.arch);
    match os {
        "linux" if native && Path::new("/dev/kvm").exists() => push(&["-accel", "kvm", "-cpu", "host"]),
        "macos" if native => push(&["-accel", "hvf", "-cpu", "host"]),
        "windows" if native => push(&["-accel", "whpx", "-accel", "tcg", "-cpu", "max"]),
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
    if format == "iso" && arm {
        // The ARM `virt` machine has no IDE: the DVD sits on a SCSI controller.
        push(&["-device", "virtio-scsi-pci,id=scsi"]);
        push(&["-drive", &format!("if=none,id=dvd,file={},media=cdrom,readonly=on,format=raw", image.display())]);
        push(&["-device", "scsi-cd,drive=dvd,bus=scsi.0"]);
    } else if format == "iso" {
        push(&["-drive", &format!("file={},media=cdrom,readonly=on,format=raw", image.display())]);
    } else {
        push(&["-drive", &format!("file={},if=virtio,format={format}", image.display())]);
    }
    for d in &opts.disks {
        let f = if d.extension().and_then(|e| e.to_str()) == Some("qcow2") { "qcow2" } else { "raw" };
        push(&["-drive", &format!("file={},if=virtio,format={f}", d.display())]);
    }
    // No option ROM: the UEFI firmware has its own virtio-net driver, and the
    // ROM (iPXE) is often not installed (an optional package on Debian/Ubuntu).
    push(&["-netdev", "user,id=net0", "-device", "virtio-net-pci,netdev=net0,romfile="]);
    push(&["-device", "qemu-xhci", "-device", "usb-tablet"]);
    if arm {
        // No VGA nor PS/2 on `virt`: a virtio GPU and a USB keyboard.
        push(&["-device", "usb-kbd"]);
        let gpu = if opts.gl && os != "macos" { "virtio-gpu-gl-pci" } else { "virtio-gpu-pci" };
        let display = match (os, opts.gl) {
            ("linux", true) => "gtk,gl=on",
            ("linux", false) => "gtk",
            ("macos", _) => "cocoa",
            (_, true) => "sdl,gl=on",
            (_, false) => "sdl",
        };
        push(&["-device", gpu, "-display", display]);
        if opts.snapshot {
            push(&["-snapshot"]);
        }
        return Ok(Step {
            label: "QEMU".into(),
            program: qemu.display().to_string(),
            args,
            cwd: None,
            skip_if: None,
            tail: None,
        });
    }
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
