//! Bootable USB sticks: list the removable disks of this computer, refuse
//! anything risky, and write an image (raw disk image or hybrid ISO) to the
//! whole device, byte for byte.
//!
//! Safety rules, applied again right before writing:
//! - only whole disks on a removable bus (USB, SD/MMC) or flagged removable;
//! - never a disk that holds the running system (/, /boot, /efi, /home, swap…);
//! - never a read-only disk, never a disk smaller than the image;
//! - the caller must repeat the device name (`confirm`).

use crate::build::Step;
use crate::catalog::I18n;
use crate::host::{self, which};
use serde::Serialize;
use serde_json::Value;
use std::io::IsTerminal;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Device {
    /// Path used to write: `/dev/sdb`, `/dev/disk4`, `\\.\PhysicalDrive2`.
    pub path: String,
    /// What the user types to confirm: `sdb`, `disk4`, `PhysicalDrive2`.
    pub id: String,
    pub model: String,
    pub size: u64,
    /// usb, mmc, sata, nvme…
    pub bus: String,
    pub removable: bool,
    /// Holds the running system.
    pub system: bool,
    pub read_only: bool,
    pub mounts: Vec<String>,
    /// Why it cannot be written to (None: eligible).
    pub refused: Option<I18n>,
}

fn i18n(fr: &str, en: &str) -> I18n {
    I18n { fr: fr.into(), en: en.into() }
}

const SYSTEM_MOUNTS: &[&str] = &["/", "/boot", "/boot/efi", "/efi", "/home", "/usr", "/var", "[SWAP]"];

impl Device {
    fn judge(mut self) -> Device {
        self.refused = if self.system {
            Some(i18n("disque du système en cours d'exécution", "disk of the running system"))
        } else if self.read_only {
            Some(i18n("protégé en écriture", "write-protected"))
        } else if !self.removable {
            Some(i18n(
                "disque interne (seules les clés et cartes amovibles sont proposées)",
                "internal disk (only removable sticks and cards are offered)",
            ))
        } else if self.size == 0 {
            Some(i18n("aucun support inséré", "no medium inserted"))
        } else {
            None
        };
        self
    }
    pub fn eligible(&self) -> bool {
        self.refused.is_none()
    }
}

// ---------------------------------------------------------------- Linux

fn as_bool(v: &Value) -> bool {
    match v {
        Value::Bool(b) => *b,
        Value::String(s) => s == "1" || s == "true",
        Value::Number(n) => n.as_u64() == Some(1),
        _ => false,
    }
}
fn as_u64(v: &Value) -> u64 {
    match v {
        Value::Number(n) => n.as_u64().unwrap_or(0),
        Value::String(s) => s.parse().unwrap_or(0),
        _ => 0,
    }
}
fn as_str(v: &Value) -> String {
    v.as_str().unwrap_or("").trim().to_string()
}

fn collect_mounts(node: &Value, out: &mut Vec<String>) {
    if let Some(m) = node.get("mountpoint").and_then(Value::as_str) {
        out.push(m.to_string());
    }
    if let Some(list) = node.get("mountpoints").and_then(Value::as_array) {
        out.extend(list.iter().filter_map(Value::as_str).map(String::from));
    }
    for c in node.get("children").and_then(Value::as_array).into_iter().flatten() {
        collect_mounts(c, out);
    }
}

/// Parse `lsblk -J -b -o NAME,PATH,SIZE,MODEL,TRAN,RM,HOTPLUG,TYPE,MOUNTPOINT,RO`.
pub fn parse_lsblk(json: &str) -> Vec<Device> {
    let Ok(v) = serde_json::from_str::<Value>(json) else { return vec![] };
    let mut out = Vec::new();
    for d in v.get("blockdevices").and_then(Value::as_array).into_iter().flatten() {
        let name = as_str(&d["name"]);
        if as_str(&d["type"]) != "disk" || ["zram", "loop", "sr", "ram", "nbd"].iter().any(|p| name.starts_with(p)) {
            continue;
        }
        let mut mounts = Vec::new();
        collect_mounts(d, &mut mounts);
        mounts.sort();
        mounts.dedup();
        let bus = as_str(&d["tran"]);
        let path = match as_str(&d["path"]) {
            p if p.is_empty() => format!("/dev/{name}"),
            p => p,
        };
        out.push(
            Device {
                id: name.clone(),
                path,
                model: as_str(&d["model"]),
                size: as_u64(&d["size"]),
                removable: as_bool(&d["rm"]) || as_bool(&d["hotplug"]) || matches!(bus.as_str(), "usb" | "mmc"),
                system: mounts.iter().any(|m| SYSTEM_MOUNTS.contains(&m.as_str())),
                read_only: as_bool(&d["ro"]),
                bus,
                mounts,
                refused: None,
            }
            .judge(),
        );
    }
    out
}

// ---------------------------------------------------------------- macOS

/// Whole disks listed by `diskutil list external physical`.
pub fn parse_diskutil_list(text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|l| l.strip_prefix("/dev/"))
        .filter_map(|l| l.split_whitespace().next())
        .filter(|id| id.starts_with("disk"))
        .map(String::from)
        .collect()
}

/// Parse `diskutil info /dev/diskN`.
pub fn parse_diskutil_info(id: &str, text: &str, system_disk: &str) -> Device {
    let field = |k: &str| {
        text.lines()
            .find_map(|l| l.trim().strip_prefix(k).and_then(|r| r.trim_start().strip_prefix(':')))
            .map(|v| v.trim().to_string())
            .unwrap_or_default()
    };
    // "Disk Size: 31.0 GB (31004295168 Bytes) (exactly 60555264 512-Byte-Units)"
    let size = field("Disk Size")
        .split('(')
        .nth(1)
        .and_then(|s| s.split_whitespace().next())
        .and_then(|n| n.parse().ok())
        .unwrap_or(0);
    let location = field("Device Location");
    let removable = field("Removable Media");
    Device {
        path: format!("/dev/{id}"),
        id: id.into(),
        model: field("Device / Media Name"),
        size,
        bus: field("Protocol").to_lowercase(),
        removable: location.eq_ignore_ascii_case("external") || removable.eq_ignore_ascii_case("removable"),
        system: id == system_disk,
        read_only: field("Read-Only Media").eq_ignore_ascii_case("yes"),
        mounts: vec![],
        refused: None,
    }
    .judge()
}

// ---------------------------------------------------------------- Windows

const WINDOWS_LIST: &str = "Get-Disk | Select-Object Number,FriendlyName,Size,@{n='Bus';e={\"$($_.BusType)\"}},IsBoot,IsSystem,IsReadOnly | ConvertTo-Json -Compress";

/// Parse the JSON of [`WINDOWS_LIST`] (an object when there is one disk).
pub fn parse_windows(json: &str) -> Vec<Device> {
    let Ok(v) = serde_json::from_str::<Value>(json) else { return vec![] };
    let list = match v {
        Value::Array(a) => a,
        Value::Object(_) => vec![v],
        _ => vec![],
    };
    list.iter()
        .map(|d| {
            let n = as_u64(&d["Number"]);
            let bus = match as_str(&d["Bus"]).as_str() {
                "7" => "USB".to_string(),
                "12" => "SD".to_string(),
                "13" => "MMC".to_string(),
                b => b.to_string(),
            };
            Device {
                path: format!(r"\\.\PhysicalDrive{n}"),
                id: format!("PhysicalDrive{n}"),
                model: as_str(&d["FriendlyName"]),
                size: as_u64(&d["Size"]),
                removable: matches!(bus.to_ascii_uppercase().as_str(), "USB" | "SD" | "MMC"),
                bus: bus.to_lowercase(),
                system: as_bool(&d["IsBoot"]) || as_bool(&d["IsSystem"]),
                read_only: as_bool(&d["IsReadOnly"]),
                mounts: vec![],
                refused: None,
            }
            .judge()
        })
        .collect()
}

// ---------------------------------------------------------------- listing

fn output(program: &str, args: &[&str]) -> Result<String, String> {
    let o = Command::new(program).args(args).output().map_err(|e| format!("{program}: {e}"))?;
    if !o.status.success() {
        return Err(format!("{program}: {}", String::from_utf8_lossy(&o.stderr).trim()));
    }
    Ok(String::from_utf8_lossy(&o.stdout).into_owned())
}

/// Disks of this computer, eligible ones first.
pub fn list() -> Result<Vec<Device>, String> {
    let mut devices = match std::env::consts::OS {
        "linux" => parse_lsblk(&output(
            "lsblk",
            &["-J", "-b", "-o", "NAME,PATH,SIZE,MODEL,TRAN,RM,HOTPLUG,TYPE,MOUNTPOINT,RO"],
        )?),
        "macos" => {
            let system_disk = output("diskutil", &["info", "/"])
                .ok()
                .and_then(|t| {
                    t.lines().find_map(|l| l.trim().strip_prefix("Part of Whole:").map(|v| v.trim().to_string()))
                })
                .unwrap_or_else(|| "disk0".into());
            let ids = parse_diskutil_list(&output("diskutil", &["list", "external", "physical"])?);
            ids.iter()
                .filter_map(|id| {
                    output("diskutil", &["info", &format!("/dev/{id}")])
                        .ok()
                        .map(|t| parse_diskutil_info(id, &t, &system_disk))
                })
                .collect()
        }
        "windows" => parse_windows(&output("powershell", &["-NoProfile", "-Command", WINDOWS_LIST])?),
        os => return Err(format!("USB writing is not supported on {os}")),
    };
    devices.sort_by_key(|d| (!d.eligible(), d.id.clone()));
    Ok(devices)
}

// ---------------------------------------------------------------- checks

/// Images that can be written as is: a raw disk image or a hybrid ISO.
pub fn writable_image(image: &Path) -> Result<u64, I18n> {
    let ext = image.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    if !matches!(ext.as_str(), "raw" | "img" | "iso") {
        return Err(i18n(
            "seules les images .raw/.img et .iso s'écrivent sur une clé (cible « usb » ou « iso »)",
            "only .raw/.img and .iso images can be written to a stick (target “usb” or “iso”)",
        ));
    }
    match std::fs::metadata(image) {
        Ok(m) if m.is_file() => Ok(m.len()),
        _ => Err(i18n("image introuvable : construis-la d'abord", "image not found: build it first")),
    }
}

/// Every rule, checked against a fresh listing. Returns the device to write.
pub fn check(devices: &[Device], target: &str, image_size: u64, confirm: &str) -> Result<Device, I18n> {
    let d = devices
        .iter()
        .find(|d| d.path == target || d.id == target)
        .ok_or_else(|| i18n("périphérique introuvable (débranché ?)", "device not found (unplugged?)"))?;
    if let Some(why) = &d.refused {
        return Err(I18n { fr: format!("{} refusé : {}", d.id, why.fr), en: format!("{} refused: {}", d.id, why.en) });
    }
    if d.size < image_size {
        let gb = |b: u64| format!("{:.1}", b as f64 / 1e9);
        return Err(I18n {
            fr: format!("{} est trop petit ({} Go pour une image de {} Go)", d.id, gb(d.size), gb(image_size)),
            en: format!("{} is too small ({} GB for a {} GB image)", d.id, gb(d.size), gb(image_size)),
        });
    }
    if confirm.trim() != d.id {
        return Err(I18n {
            fr: format!("confirmation incorrecte : tape exactement « {} »", d.id),
            en: format!("wrong confirmation: type exactly “{}”", d.id),
        });
    }
    Ok(d.clone())
}

// ---------------------------------------------------------------- writing

const LINUX_WRITE: &str = r#"set -e
for p in $(lsblk -lnpo NAME "$1" | tail -n +2); do umount "$p" 2>/dev/null || true; done
echo "==> writing $2 to $1"
dd if="$2" of="$1" bs=4M oflag=direct conv=fsync status=progress
sync
echo "==> done"
"#;

/// PowerShell, elevated: clean the disk with diskpart, then copy the image.
/// The first MiB (partition tables) goes last, so Windows mounts nothing midway.
fn windows_worker(disk: &str, image: &Path, log: &Path) -> String {
    let q = |p: &Path| format!("'{}'", p.display().to_string().replace('\'', "''"));
    format!(
        r#"$ErrorActionPreference = 'Stop'
$Disk = {disk}
$Image = {image}
$Log = {log}
function Say($m) {{ Add-Content -LiteralPath $Log -Value $m -Encoding UTF8 }}
try {{
  Say "==> diskpart: clean disk $Disk"
  $dp = Join-Path $env:TEMP 'lf-usb-diskpart.txt'
  Set-Content -LiteralPath $dp -Value "select disk $Disk`r`nclean`r`nrescan" -Encoding ASCII
  $out = & diskpart.exe /s $dp 2>&1 | Out-String
  if ($LASTEXITCODE -ne 0) {{ throw "diskpart: $out" }}
  Start-Sleep -Seconds 2
  $len = (Get-Item -LiteralPath $Image).Length
  $src = [System.IO.File]::OpenRead($Image)
  $dst = New-Object System.IO.FileStream("\\.\PhysicalDrive$Disk", [System.IO.FileMode]::Open, [System.IO.FileAccess]::ReadWrite, [System.IO.FileShare]::ReadWrite, 4096, [System.IO.FileOptions]::WriteThrough)
  $chunk = 4MB
  $head = 1MB
  $buf = New-Object byte[] $chunk
  Say "==> writing $Image"
  [void]$src.Seek($head, 'Begin'); [void]$dst.Seek($head, 'Begin')
  $done = $head; $last = -1
  while (($n = $src.Read($buf, 0, $chunk)) -gt 0) {{
    if ($n % 512) {{ $pad = 512 - $n % 512; [Array]::Clear($buf, $n, $pad); $n += $pad }}
    $dst.Write($buf, 0, $n); $done += $n
    $pct = [int](100 * $done / $len)
    if ($pct -ne $last) {{ Say "$pct% ($([int]($done / 1MB)) MiB)"; $last = $pct }}
  }}
  [void]$src.Seek(0, 'Begin'); [void]$dst.Seek(0, 'Begin')
  [void]$src.Read($buf, 0, $head)
  $dst.Write($buf, 0, $head)
  $dst.Flush(); $dst.Close(); $src.Close()
  Say "==> done"
  exit 0
}} catch {{ Say "!! $($_.Exception.Message)"; exit 1 }}
"#,
        disk = disk.trim_start_matches("PhysicalDrive"),
        image = q(image),
        log = q(log),
    )
}

/// Commands that write `image` to `device` (already checked).
pub fn write_plan(device: &Device, image: &Path) -> Result<Vec<Step>, String> {
    let img = image.canonicalize().unwrap_or_else(|_| image.to_path_buf());
    let img_s = img.display().to_string().trim_start_matches(r"\\?\").to_string();
    let step = |label: &str, program: &str, args: Vec<String>| Step {
        label: label.into(),
        program: program.into(),
        args,
        cwd: None,
        skip_if: None,
        tail: None,
    };
    let terminal = std::io::stdin().is_terminal();
    match std::env::consts::OS {
        "linux" => {
            let mut args = vec!["sh".to_string(), "-c".into(), LINUX_WRITE.into(), "lf-usb".into()];
            args.extend([device.path.clone(), img_s]);
            if host::is_root() {
                let program = args.remove(0);
                return Ok(vec![step("write the stick", &program, args)]);
            }
            let elevate = if terminal || which("pkexec").is_none() { "sudo" } else { "pkexec" };
            Ok(vec![step(&format!("write the stick ({elevate})"), elevate, args)])
        }
        "macos" => {
            let raw = device.path.replace("/dev/disk", "/dev/rdisk");
            let dd = format!("/bin/dd if={} of={raw} bs=4m", crate::gen::sh_quote(&img_s));
            let write = if terminal {
                step("write the stick (sudo)", "sudo", vec!["sh".into(), "-c".into(), dd])
            } else {
                let script = format!(
                    "do shell script \"{}\" with administrator privileges",
                    dd.replace('\\', "\\\\").replace('"', "\\\"")
                );
                step("write the stick (administrator)", "osascript", vec!["-e".into(), script])
            };
            Ok(vec![
                step("unmount", "diskutil", vec!["unmountDisk".into(), device.path.clone()]),
                write,
                step("eject", "diskutil", vec!["eject".into(), device.path.clone()]),
            ])
        }
        "windows" => {
            let dir = std::env::temp_dir().join("linux-factory-usb");
            std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
            let worker = dir.join("lf-usb-write.ps1");
            let log = dir.join("lf-usb-write.log");
            let _ = std::fs::remove_file(&log);
            std::fs::write(&log, "").map_err(|e| e.to_string())?;
            std::fs::write(&worker, windows_worker(&device.id, &img, &log)).map_err(|e| e.to_string())?;
            let launch = format!(
                "$p = Start-Process -FilePath powershell -Verb RunAs -Wait -PassThru -WindowStyle Hidden -ArgumentList '-NoProfile','-ExecutionPolicy','Bypass','-File','\"{}\"'; exit $p.ExitCode",
                worker.display().to_string().replace('\'', "''")
            );
            let mut s = step(
                "write the stick (administrator)",
                "powershell",
                vec!["-NoProfile".into(), "-Command".into(), launch],
            );
            s.tail = Some(log);
            Ok(vec![s])
        }
        os => Err(format!("USB writing is not supported on {os}")),
    }
}

/// Default image for a recipe built in `workdir`: the ISO or the raw disk image.
pub fn recipe_image(r: &crate::Recipe, workdir: &Path) -> PathBuf {
    crate::build::artifact_path(&workdir.join(r.image_id()), &r.image_id(), &r.output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lsblk_keeps_only_safe_sticks() {
        let json = r#"{"blockdevices":[
          {"name":"zram0","path":"/dev/zram0","size":0,"model":null,"tran":null,"rm":false,"hotplug":false,"type":"disk","mountpoint":"[SWAP]","ro":false},
          {"name":"nvme0n1","path":"/dev/nvme0n1","size":512110190592,"model":"Samsung SSD","tran":"nvme","rm":false,"hotplug":false,"type":"disk","mountpoint":null,"ro":false,
            "children":[{"name":"nvme0n1p1","mountpoint":"/boot","type":"part"},{"name":"nvme0n1p2","mountpoint":"/","type":"part"}]},
          {"name":"sda","path":"/dev/sda","size":"2000398934016","model":"Backup disk","tran":"sata","rm":"0","hotplug":"0","type":"disk","mountpoint":null,"ro":"0"},
          {"name":"sdb","path":"/dev/sdb","size":32015679488,"model":"SanDisk Ultra","tran":"usb","rm":true,"hotplug":true,"type":"disk","mountpoint":null,"ro":false,
            "children":[{"name":"sdb1","mountpoint":"/run/media/me/STICK","type":"part"}]},
          {"name":"sdc","path":"/dev/sdc","size":0,"model":"Card reader","tran":"usb","rm":true,"hotplug":true,"type":"disk","mountpoint":null,"ro":false},
          {"name":"sr0","path":"/dev/sr0","size":1073741312,"model":"DVD","tran":"sata","rm":true,"hotplug":true,"type":"rom","mountpoint":null,"ro":false}
        ]}"#;
        let d = parse_lsblk(json);
        let ids: Vec<&str> = d.iter().map(|d| d.id.as_str()).collect();
        assert_eq!(ids, ["nvme0n1", "sda", "sdb", "sdc"]);
        assert!(d[0].system && !d[0].eligible(), "the system disk is never offered");
        assert!(!d[1].eligible(), "internal disks are refused");
        assert!(d[2].eligible());
        assert_eq!(d[2].mounts, ["/run/media/me/STICK"]);
        assert!(!d[3].eligible(), "empty card reader");

        let size = 8_000_000_000;
        assert!(check(&d, "/dev/sdb", size, "sdb").is_ok());
        assert!(check(&d, "/dev/sdb", size, "sda").is_err(), "confirmation must match");
        assert!(check(&d, "/dev/nvme0n1", size, "nvme0n1").is_err());
        assert!(check(&d, "/dev/sdb", 64_000_000_000, "sdb").is_err(), "too small");
        assert!(check(&d, "/dev/sdz", size, "sdz").is_err());
    }

    #[test]
    fn macos_and_windows_listings() {
        let list = "/dev/disk0 (internal, physical):\n   #: TYPE NAME SIZE IDENTIFIER\n/dev/disk4 (external, physical):\n   0: FDisk_partition_scheme *31.0 GB disk4\n";
        assert_eq!(parse_diskutil_list(list), ["disk0", "disk4"]);
        let info = "   Device Identifier:         disk4\n   Device / Media Name:       SanDisk Ultra\n   Protocol:                  USB\n   Disk Size:                 31.0 GB (31004295168 Bytes) (exactly 60555264 512-Byte-Units)\n   Device Location:           External\n   Removable Media:           Removable\n   Read-Only Media:           No\n";
        let d = parse_diskutil_info("disk4", info, "disk0");
        assert_eq!(d.size, 31_004_295_168);
        assert_eq!(d.model, "SanDisk Ultra");
        assert!(d.eligible());
        assert!(!parse_diskutil_info("disk4", info, "disk4").eligible(), "booted from that disk");

        let one = r#"{"Number":2,"FriendlyName":"Kingston DataTraveler","Size":30943995904,"Bus":"USB","IsBoot":false,"IsSystem":false,"IsReadOnly":false}"#;
        let d = parse_windows(one);
        assert_eq!(d[0].path, r"\\.\PhysicalDrive2");
        assert!(d[0].eligible());
        let many = r#"[{"Number":0,"FriendlyName":"NVMe","Size":512110190592,"Bus":"NVMe","IsBoot":true,"IsSystem":true,"IsReadOnly":false},{"Number":1,"FriendlyName":"Stick","Size":16000000000,"Bus":"7","IsBoot":false,"IsSystem":false,"IsReadOnly":false}]"#;
        let d = parse_windows(many);
        assert!(!d[0].eligible());
        assert!(d[1].eligible() && d[1].bus == "usb");
    }

    #[test]
    fn only_raw_and_iso_images() {
        assert!(writable_image(Path::new("/nope/os.qcow2")).is_err());
        assert!(writable_image(Path::new("/nope/os.iso")).is_err(), "missing file");
    }
}
