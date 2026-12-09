//! mkosi project: the build recipe for a bootable disk image.
//! Target: mkosi v27+ (https://github.com/systemd/mkosi).

use super::{system, Ctx, Files, RenderError, LF_SHARE};
use crate::recipe::*;
use std::fmt::Write;

pub const MKOSI_VERSION: &str = "v27.1";
/// Oldest mkosi the generated project builds with (pacman 7.1 needs 26, an
/// ARM host 27).
pub const MKOSI_MIN_MAJOR: u32 = 27;

pub fn mkosi_conf(ctx: &Ctx) -> String {
    let r = ctx.recipe;
    let info = ctx.catalog.distro(ctx.distro);
    let res = ctx.res;
    let mut s = ctx.header("#");

    let nonfree = r.system.package_manager.nonfree;
    let mut repos: Vec<String> = info
        .repositories
        .iter()
        .filter(|repo| {
            nonfree
                || !matches!(repo.as_str(), "contrib" | "non-free" | "non-free-firmware" | "restricted" | "multiverse")
        })
        .cloned()
        .collect();
    if res.multilib {
        if let Some(m) = &info.multilib_repository {
            repos.push(m.clone());
        }
    }
    let arch = r.base.arch.mkosi();
    let _ = writeln!(s, "[Distribution]\nDistribution={}\nRelease={}\nArchitecture={arch}", info.mkosi, ctx.release);
    if !repos.is_empty() {
        let _ = writeln!(s, "Repositories={}", repos.join(","));
    }

    let id = r.image_id();
    let _ = writeln!(s, "\n[Output]\nFormat=disk\nOutput={id}\nImageId={id}");

    let bootloader = match r.disk.bootloader {
        Bootloader::Grub => "grub",
        _ => "systemd-boot",
    };
    let _ = writeln!(s, "\n[Content]\nBootable=yes\nBootloader={bootloader}");
    if r.disk.encryption {
        // The boot initrd unlocks the root partition: systemd finds it by its
        // type and asks for the passphrase (systemd-gpt-auto-generator).
        let mut initrd = info.luks.initrd.clone();
        if ctx.distro == Distro::Debian && ctx.release == "bookworm" {
            initrd.retain(|p| p != "systemd-cryptsetup");
        }
        if !initrd.is_empty() {
            let _ = writeln!(s, "InitrdPackages={}", initrd.join(" "));
        }
    }
    let cmdline = system::kernel_cmdline(ctx);
    let _ = writeln!(s, "KernelCommandLine={}", cmdline.join(" "));
    let _ = writeln!(s, "Hostname={}", r.base.hostname);
    let _ = writeln!(s, "Locale={}", r.base.locale);
    let _ = writeln!(s, "Keymap={}", r.base.keymap);
    let _ = writeln!(s, "Timezone={}", r.base.timezone);
    s.push_str("WithDocs=yes\n");

    // Packages installed at build time. Backports are installed too, asked as
    // `package/trixie-backports`: apt then takes from backports the newer
    // libraries they need (e.g. libxkbcommon for Hyprland), and the pin in
    // mkosi.sandbox/ keeps them there for updates.
    let mut pkgs: Vec<String> = res.native.iter().cloned().collect();
    if ctx.distro == Distro::Debian {
        let suffix = if ctx.release == "trixie" { "/trixie-backports" } else { "" };
        pkgs.extend(res.backports.iter().map(|p| format!("{p}{suffix}")));
    }
    pkgs.sort();
    pkgs.dedup();
    s.push_str("Packages=\n");
    for p in pkgs {
        let _ = writeln!(s, "    {p}");
    }
    if r.disk.secure_boot {
        // Signed with the user's keys (lf build passes --secure-boot-key and
        // --secure-boot-certificate); systemd-boot enrolls them once, in
        // Setup Mode, from /loader/keys/auto.
        s.push_str("\n[Validation]\nSecureBoot=yes\nSecureBootAutoEnroll=yes\n");
    }
    s
}

/// mkosi builds with a tools tree: a toolbox it installs from the host's
/// distribution family. On Debian and Ubuntu hosts that toolbox comes from
/// Debian testing, which lost dnf5 on 2026-11-18 (Debian bug #1153262), while
/// mkosi 27.1 still asks for it there: every build failed with "Unable to
/// locate package dnf5". Unstable has the fixed dnf5. Other hosts (Arch,
/// Fedora, the Docker builder) are not matched.
pub const TOOLS_TREE_CONF: &str = "\
# On Debian and Ubuntu hosts, mkosi installs its tools tree from Debian testing,
# which has no dnf5 (Debian bug #1153262) although mkosi 27.1 needs it there:
# take the tools tree from unstable, which has the fixed dnf5.
# That tools tree also lacks systemd-hwdb (package udev), so mkosi skipped the
# hardware database: Fedora, which keeps it in /etc, then rebuilt it at every
# boot of the live ISO and held udev back until it was done.
[Match]
ToolsTreeDistribution=debian

[Build]
ToolsTreeRelease=unstable
ToolsTreePackages=udev
";

/// Partition table (systemd-repart): ESP, root, optional swap and /home.
pub fn repart(ctx: &Ctx) -> Vec<(String, String)> {
    let d = &ctx.recipe.disk;
    let fs = d.filesystem.as_str();
    let esp_mb = d.esp_size_mb.clamp(256, 4096);
    let mut out = vec![(
        "mkosi.repart/00-esp.conf".to_string(),
        format!(
            "[Partition]\nType=esp\nFormat=vfat\nCopyFiles=/efi:/\nCopyFiles=/boot:/\nSizeMinBytes={esp_mb}M\nSizeMaxBytes={esp_mb}M\n"
        ),
    )];
    let (_, root_gb, swap_gb, home_gb) = layout(d);
    // LUKS2 with the passphrase given at build time (mkosi --passphrase).
    let encrypt = if super::live::encrypted_image(ctx.recipe) { "Encrypt=key-file\n" } else { "" };
    // `Minimize=guess`: the partition is at least SizeMinBytes, and larger when
    // the system does not fit (a full Arch install with every firmware, on a
    // small disk size, needs more than the size asked for). The file system is
    // then sized to its content: `GrowFileSystem=yes` has it fill its partition
    // at first boot.
    let mut root = format!("[Partition]\nType=root\nFormat={fs}\nCopyFiles=/\nSizeMinBytes={root_gb}G\nMinimize=guess\nGrowFileSystem=yes\n{encrypt}");
    if d.home_partition {
        root.push_str("ExcludeFilesTarget=/home/\n");
    }
    if d.filesystem == Filesystem::Btrfs {
        let subvols: Vec<&str> = d
            .subvolumes
            .iter()
            .map(|v| v.trim())
            .filter(|v| !v.is_empty() && !(d.home_partition && *v == "/home"))
            .collect();
        if !subvols.is_empty() {
            let _ = writeln!(root, "MakeDirectories={}\nSubvolumes={}", subvols.join(" "), subvols.join(" "));
        }
    }
    // Swap sits before root so that root (or /home) is the last partition: a
    // system written to a larger disk can then grow into the free space.
    if swap_gb > 0 {
        out.push((
            "mkosi.repart/05-swap.conf".into(),
            format!("[Partition]\nType=swap\nFormat=swap\nSizeMinBytes={swap_gb}G\nSizeMaxBytes={swap_gb}G\n"),
        ));
    }
    out.push(("mkosi.repart/10-root.conf".into(), root));
    if home_gb > 0 {
        out.push((
            "mkosi.repart/30-home.conf".into(),
            format!("[Partition]\nType=home\nFormat={fs}\nCopyFiles=/home:/\nSizeMinBytes={home_gb}G\nMinimize=guess\nGrowFileSystem=yes\n{encrypt}"),
        ));
    }
    out
}

/// Partition sizes in GiB: (ESP rounded up, root, swap partition, home partition).
pub fn layout(d: &Disk) -> (u32, u32, u32, u32) {
    let esp = d.esp_size_mb.clamp(256, 4096).div_ceil(1024);
    let swap = if d.swap == Swap::Partition { d.swap_size_gb.max(1) } else { 0 };
    let home = if d.home_partition { d.home_size_gb.max(1) } else { 0 };
    let root = d.size_gb.saturating_sub(esp + swap + home).max(4);
    (esp, root, swap, home)
}

fn build_sh(ctx: &Ctx) -> String {
    let id = ctx.recipe.image_id();
    let out = &ctx.recipe.output;
    let convert = match out.artifact_ext() {
        "iso" => "sh ./build-iso.sh\n".to_string(),
        "raw" => format!("echo \"==> mkosi.output/{id}.raw\"\n"),
        f => format!("qemu-img convert -p -O {f} \"mkosi.output/{id}.raw\" \"mkosi.output/{id}.{f}\"\necho \"==> mkosi.output/{id}.{f}\"\n"),
    };
    let mut mkosi = String::new();
    let mut args = String::from("--tools-tree=default --force");
    if super::live::encrypted_image(ctx.recipe) {
        mkosi.push_str("# Encrypted disk (LUKS2): the passphrase is read from mkosi.passphrase\n# (mode 0600, no trailing newline). `lf build` writes it for the build only.\n[ -f mkosi.passphrase ] || { echo \"!! write the LUKS passphrase to mkosi.passphrase (chmod 600)\" >&2; exit 1; }\n");
        args.push_str(" --passphrase=mkosi.passphrase");
    }
    if ctx.recipe.disk.secure_boot {
        mkosi.push_str("# Secure Boot: the folder of your keys (db.key, db.crt, db.cer), made once by `lf build`.\nSB=${LF_SECURE_BOOT_KEYS:?set LF_SECURE_BOOT_KEYS to the folder of your Secure Boot keys (~/LinuxFactory/secureboot)}\n");
        args.push_str(" --secure-boot-key=\"$SB/db.key\" --secure-boot-certificate=\"$SB/db.crt\"");
    }
    let _ = writeln!(mkosi, "mkosi {args} build");
    let convert =
        if ctx.recipe.disk.secure_boot { convert.replace("build-iso.sh", "build-iso.sh \"$SB\"") } else { convert };
    format!(
        "#!/bin/sh\n{}# Builds the image natively on Linux (needs mkosi {MKOSI_VERSION}+ and root).\n# On Windows/macOS use `lf build`, which runs this inside a container.\nset -eu\ncd \"$(dirname \"$0\")\"\n{mkosi}{convert}",
        ctx.header("#")
    )
}

fn readme(ctx: &Ctx) -> String {
    let r = ctx.recipe;
    let res = ctx.res;
    format!(
        "{name} — Linux Factory build context\n{line}\n\nDistribution : {distro} {release}\nDesktop      : {env}\nPackages     : {n} native, {f} Flatpak, {p} pipx, {sc} script(s)\n\nBuild    : lf build recipe.lf.toml   (or ./build.sh on Linux as root)\nTest     : lf run {id}\n\nFiles\n  mkosi.conf             image definition (distribution, packages, boot)\n  mkosi.conf.d/          mkosi's own build tools (tools tree)\n  mkosi.repart/          partition layout\n  mkosi.postinst.chroot  users, services, locales (runs inside the image)\n  mkosi.extra/           files copied into the image (/etc, /usr, ~/.config via /etc/skel)\n  recipe.lf.toml         the recipe used (passwords masked)\n",
        name = r.meta.name,
        line = "=".repeat(r.meta.name.chars().count() + 34),
        distro = ctx.catalog.distro(ctx.distro).name,
        release = ctx.release,
        env = r.desktop.environment,
        n = res.native.len() + res.backports.len(),
        f = res.flatpak.len(),
        p = res.pipx.len(),
        sc = res.scripts.len(),
        id = r.image_id(),
    )
}

pub fn generate(ctx: &Ctx, files: &mut Files) -> Result<(), RenderError> {
    files.add("mkosi.conf", mkosi_conf(ctx));
    files.add("mkosi.conf.d/00-tools-tree.conf", TOOLS_TREE_CONF);
    for (path, content) in repart(ctx) {
        files.add(path, content);
    }
    files.exec("mkosi.postinst.chroot", system::postinst(ctx)?);
    files.exec("build.sh", build_sh(ctx));
    files.add("README.txt", readme(ctx));
    if ctx.recipe.extras.factory_tool {
        let mut stored = ctx.recipe.clone();
        for u in &mut stored.users {
            u.password = None;
            u.password_hash = None;
        }
        if let Ok(t) = stored.to_toml() {
            files.root(&format!("{LF_SHARE}/recipe.lf.toml"), t);
        }
    }
    Ok(())
}
