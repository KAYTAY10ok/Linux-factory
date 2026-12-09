//! Secure Boot with the user's own keys.
//!
//! One key pair per user, created on the first signed build and kept outside
//! every build context (`~/LinuxFactory/secureboot`, owner-only). mkosi signs
//! systemd-boot and the unified kernel image of the disk image with it;
//! `build-iso.sh` signs the boot loader and the kernel of the ISO. Both carry
//! the enrollment files (PK, KEK, db) that systemd-boot enrolls once, when the
//! firmware is in Setup Mode: automatically in a VM, from its menu on a PC.

use crate::build::Step;
use std::path::{Path, PathBuf};

/// Private key (PEM), certificate (PEM) and certificate (DER, for EFI signature lists).
pub const KEY: &str = "db.key";
pub const CERT: &str = "db.crt";
pub const CERT_DER: &str = "db.cer";
/// Owner GUID written in the EFI signature lists.
pub const OWNER_GUID: &str = "4c4e5846-4143-544f-5259-2d5342303031";
/// Tools `build-iso.sh` needs to sign an ISO (sbsigntools).
pub const ISO_SIGNING_TOOLS: [&str; 4] = ["sbsign", "sbattach", "sbsiglist", "sbvarsign"];

/// Where the user's keys live.
pub fn keys_dir() -> PathBuf {
    crate::host::default_workdir().join("secureboot")
}

pub fn keys_ready(dir: &Path) -> bool {
    [KEY, CERT, CERT_DER].iter().all(|f| dir.join(f).is_file())
}

/// Shell commands that create the key pair in the current directory (openssl).
pub fn keygen_script() -> String {
    format!(
        "set -eu; umask 077; \
         openssl req -new -x509 -newkey rsa:2048 -sha256 -nodes -days 3650 \
         -subj '/CN=Linux Factory Secure Boot/' -keyout {KEY} -out {CERT} 2>/dev/null; \
         openssl x509 -in {CERT} -outform DER -out {CERT_DER}; \
         echo \"Secure Boot keys created in $(pwd): keep {KEY} private and backed up\""
    )
}

/// Step creating the keys when they are missing: with the host's openssl, or
/// inside the builder container (`engine`), which has it.
pub fn keygen_step(dir: &Path, engine: Option<&str>, builder_image: &str) -> std::io::Result<Option<Step>> {
    if keys_ready(dir) {
        return Ok(None);
    }
    std::fs::create_dir_all(dir)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700))?;
    }
    let script = keygen_script();
    let step = match engine {
        None => {
            let mut s = Step::from_args("create the Secure Boot keys (once)", "sh", &["-c", &script]);
            s.cwd = Some(dir.to_path_buf());
            s
        }
        Some(engine) => {
            let vol = format!("{}:/keys", docker_path(dir));
            Step::from_args(
                "create the Secure Boot keys (once, container)",
                engine,
                &["run", "--rm", "-v", &vol, "-w", "/keys", builder_image, "sh", "-c", &script],
            )
        }
    };
    Ok(Some(step))
}

/// A path as Docker understands it (no Windows verbatim prefix).
pub fn docker_path(p: &Path) -> String {
    let p = p.canonicalize().unwrap_or_else(|_| p.to_path_buf());
    p.display().to_string().trim_start_matches(r"\\?\").to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keygen_is_skipped_once_keys_exist() {
        let dir = std::env::temp_dir().join(format!("lf-sb-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let s = keygen_step(&dir, None, "img").unwrap().expect("keys missing: a step");
        assert_eq!(s.program, "sh");
        assert!(s.args[1].contains("openssl req -new -x509 -newkey rsa:2048"));
        let s = keygen_step(&dir, Some("docker"), "img").unwrap().unwrap();
        assert!(s.args.iter().any(|a| a.ends_with(":/keys")));
        for f in [KEY, CERT, CERT_DER] {
            std::fs::write(dir.join(f), "x").unwrap();
        }
        assert!(keygen_step(&dir, None, "img").unwrap().is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
