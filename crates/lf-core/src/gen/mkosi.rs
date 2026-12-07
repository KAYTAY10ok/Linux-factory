//! mkosi project: the build recipe for a bootable disk image.
//! Target: mkosi v25+ (https://github.com/systemd/mkosi).

use super::{system, Ctx, Files, RenderError, LF_SHARE};
use crate::recipe::*;
use std::fmt::Write;

pub const MKOSI_VERSION: &str = "v25.3";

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
    let arch = match r.base.arch {
        CpuArch::X86_64 => "x86-64",
        CpuArch::Aarch64 => "arm64",
    };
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
    let cmdline = system::kernel_cmdline(ctx);
    let _ = writeln!(s, "KernelCommandLine={}", cmdline.join(" "));
    let _ = writeln!(s, "Hostname={}", r.base.hostname);
    let _ = writeln!(s, "Locale={}", r.base.locale);
    let _ = writeln!(s, "Keymap={}", r.base.keymap);
    let _ = writeln!(s, "Timezone={}", r.base.timezone);
    s.push_str("WithDocs=yes\n");

    // Packages installed at build time. Backports are installed too: apt pins
    // them to trixie-backports (see mkosi.sandbox/).
    let mut pkgs: Vec<String> = res.native.iter().cloned().collect();
    if ctx.distro == Distro::Debian {
        pkgs.extend(res.backports.iter().cloned());
    }
    pkgs.sort();
    pkgs.dedup();
    s.push_str("Packages=\n");
    for p in pkgs {
        let _ = writeln!(s, "    {p}");
    }
    s
}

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
    let mut root = format!("[Partition]\nType=root\nFormat={fs}\nCopyFiles=/\nSizeMinBytes={root_gb}G\n");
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
            format!("[Partition]\nType=home\nFormat={fs}\nCopyFiles=/home:/\nSizeMinBytes={home_gb}G\n"),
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
    format!(
        "#!/bin/sh\n{}# Builds the image natively on Linux (needs mkosi {MKOSI_VERSION}+ and root).\n# On Windows/macOS use `lf build`, which runs this inside a container.\nset -eu\ncd \"$(dirname \"$0\")\"\nmkosi --tools-tree=default --force build\n{convert}",
        ctx.header("#")
    )
}

fn readme(ctx: &Ctx) -> String {
    let r = ctx.recipe;
    let res = ctx.res;
    format!(
        "{name} — Linux Factory build context\n{line}\n\nDistribution : {distro} {release}\nDesktop      : {env}\nPackages     : {n} native, {f} Flatpak, {p} pipx, {sc} script(s)\n\nBuild    : lf build recipe.lf.toml   (or ./build.sh on Linux as root)\nTest     : lf run {id}\n\nFiles\n  mkosi.conf             image definition (distribution, packages, boot)\n  mkosi.repart/          partition layout\n  mkosi.postinst.chroot  users, services, locales (runs inside the image)\n  mkosi.extra/           files copied into the image (/etc, /usr, ~/.config via /etc/skel)\n  recipe.lf.toml         the recipe used (passwords masked)\n",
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
