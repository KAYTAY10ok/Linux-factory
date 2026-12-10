//! System configuration: users, security (firewall, DNS, hardening), storage,
//! display manager, services and the first-boot provisioning script.

use super::{sh_quote, Ctx, Files, RenderError, LF_LIB};
use crate::recipe::*;
use std::fmt::Write;

pub fn generate(ctx: &Ctx, files: &mut Files) -> Result<(), RenderError> {
    let r = ctx.recipe;
    let s = &r.security;
    let d = ctx.distro;

    // ── Privilege ──
    let admin_group = &ctx.catalog.distro(d).admin_group;
    match r.system.privilege {
        Privilege::Sudo if matches!(d, Distro::Arch | Distro::Fedora) => {
            files.add_mode(
                format!("{}/etc/sudoers.d/10-linux-factory", super::ROOT),
                "%wheel ALL=(ALL:ALL) ALL\n",
                0o440,
            );
        }
        Privilege::Doas => {
            files.add_mode(
                format!("{}/etc/doas.conf", super::ROOT),
                format!("# Linux Factory: administrators ({admin_group}) may run commands as root.\npermit persist :{admin_group}\n"),
                0o400,
            );
        }
        _ => {}
    }

    // ── Kernel ──
    kernel_files(ctx, files);

    // ── Network ──
    network_files(ctx, files);

    // ── Audio ──
    if r.system.audio.server == AudioServer::Pipewire && r.system.audio.low_latency {
        files.root(
            "/etc/pipewire/pipewire.conf.d/90-linux-factory-lowlatency.conf",
            "# Linux Factory: low latency (about 2.7 ms at 48 kHz)\ncontext.properties = {\n    default.clock.rate        = 48000\n    default.clock.quantum     = 128\n    default.clock.min-quantum = 32\n    default.clock.max-quantum = 1024\n}\n",
        );
    }

    // ── Journal, environment ──
    let j = &r.system.journal;
    files.root(
        "/etc/systemd/journald.conf.d/90-linux-factory.conf",
        format!(
            "[Journal]\nStorage={}\nSystemMaxUse={}M\n",
            if j.persistent { "persistent" } else { "volatile" },
            j.max_use_mb
        ),
    );
    let env = environment(ctx);
    if !env.is_empty() {
        let mut d_conf = String::from("# Linux Factory: session environment\n");
        let mut profile = String::from("# Linux Factory: login shell environment\n");
        for (k, v) in &env {
            let _ = writeln!(d_conf, "{k}={v}");
            let _ = writeln!(profile, "export {k}={}", sh_quote(v));
        }
        files.root("/etc/environment.d/90-linux-factory.conf", d_conf);
        files.root("/etc/profile.d/linux-factory-env.sh", profile);
    }

    // ── Boot menu ──
    if r.disk.bootloader != Bootloader::Grub {
        files.root(
            "/efi/loader/loader.conf",
            format!(
                "timeout {}\nconsole-mode keep\neditor {}\n",
                r.system.boot.timeout,
                if r.security.kernel_hardening { "no" } else { "yes" }
            ),
        );
    }

    // ── Firewall ──
    if s.firewall.backend == FirewallBackend::Nftables {
        let rules = nftables(ctx);
        if d == Distro::Fedora {
            files.root("/etc/nftables/linux-factory.nft", rules);
            files.root("/etc/sysconfig/nftables.conf", "include \"/etc/nftables/linux-factory.nft\"\n");
        } else {
            files.root("/etc/nftables.conf", format!("#!/usr/sbin/nft -f\n{rules}"));
        }
    }

    // ── DNS ──
    if s.dns.provider != DnsProvider::System {
        files.root("/etc/systemd/resolved.conf.d/90-linux-factory.conf", resolved_conf(ctx));
        if r.system.network.manager == NetManager::NetworkManager {
            files.root("/etc/NetworkManager/conf.d/90-linux-factory-dns.conf", "[main]\ndns=systemd-resolved\n");
        }
        if s.dns.protocol == DnsProtocol::Doh {
            files.root("/etc/linux-factory/dnscrypt-proxy.toml", dnscrypt_conf(ctx));
            files.root("/etc/systemd/system/linux-factory-dnscrypt.service", DNSCRYPT_UNIT);
        }
    }

    // ── Hardening ──
    if s.kernel_hardening {
        files.root("/etc/sysctl.d/90-linux-factory-hardening.conf", sysctl(s.profile == SecProfile::Paranoid));
    }
    if s.mac_randomization && r.system.network.manager != NetManager::NetworkManager {
        // systemd-networkd / iwd: random MAC addresses through udev link policy and iwd.
        files.root(
            "/etc/systemd/network/01-linux-factory-mac.link",
            "[Match]\nOriginalName=*\n\n[Link]\nNamePolicy=keep kernel database onboard slot path\nAlternativeNamesPolicy=database onboard slot path\nMACAddressPolicy=random\n",
        );
    }
    if s.mac_randomization && r.system.network.manager == NetManager::NetworkManager {
        let mode = if s.profile == SecProfile::Paranoid { "random" } else { "stable" };
        files.root(
            "/etc/NetworkManager/conf.d/90-linux-factory-mac.conf",
            format!(
                "[device]\nwifi.scan-rand-mac-address=yes\n\n[connection]\nwifi.cloned-mac-address={mode}\nethernet.cloned-mac-address={mode}\nconnection.stable-id=${{CONNECTION}}/${{BOOT}}\n"
            ),
        );
    }
    if s.ssh_server {
        files.root(
            "/etc/ssh/sshd_config.d/90-linux-factory.conf",
            format!(
                "PermitRootLogin no\nPasswordAuthentication {}\nKbdInteractiveAuthentication no\nX11Forwarding no\nMaxAuthTries 3\n",
                if s.profile == SecProfile::Paranoid { "no" } else { "yes" }
            ),
        );
    }
    if s.fail2ban {
        files.root(
            "/etc/fail2ban/jail.d/linux-factory.conf",
            format!(
                "[DEFAULT]\nbackend = systemd\nbantime = 1h\nfindtime = 10m\nmaxretry = 5\n\n[sshd]\nenabled = {}\n",
                s.ssh_server
            ),
        );
    }
    if s.auto_updates {
        match d {
            Distro::Debian | Distro::Ubuntu => files.root(
                "/etc/apt/apt.conf.d/20auto-upgrades",
                "APT::Periodic::Update-Package-Lists \"1\";\nAPT::Periodic::Unattended-Upgrade \"1\";\n",
            ),
            Distro::Fedora => files.root("/etc/dnf/dnf5-plugins/automatic.conf", "[commands]\napply_updates = yes\n"),
            Distro::Arch => {}
        }
    }

    // ── Storage ──
    if r.disk.swap == Swap::Zram {
        files.root(
            "/etc/systemd/zram-generator.conf",
            "[zram0]\nzram-size = min(ram / 2, 8192)\ncompression-algorithm = zstd\n",
        );
    }

    // ── Services: systemd applies the distribution's presets again at first
    // boot; this file is read before them, so disabled units stay disabled ──
    let off = disabled_units(ctx);
    if !off.is_empty() {
        let mut preset = String::from("# Linux Factory: units this system does not use.\n");
        for u in &off {
            let _ = writeln!(preset, "disable {u}");
        }
        files.root("/etc/systemd/system-preset/00-linux-factory.preset", preset);
    }

    // ── Display manager ──
    display_manager(ctx, files);

    // ── Debian backports (Hyprland on trixie) ──
    if !ctx.res.backports.is_empty() && d == Distro::Debian && ctx.release == "trixie" {
        let (sources, pin) = backports(ctx);
        files.root("/etc/apt/sources.list.d/linux-factory-backports.sources", sources.clone());
        files.root("/etc/apt/preferences.d/linux-factory-backports", pin.clone());
        files.add("mkosi.sandbox/etc/apt/sources.list.d/linux-factory-backports.sources", sources);
        files.add("mkosi.sandbox/etc/apt/preferences.d/linux-factory-backports", pin);
    }

    // ── Fedora: Hyprland left the official repositories after Fedora 42 ──
    if d == Distro::Fedora && ctx.comps.hyprland {
        files.root(FEDORA_HYPRLAND_REPO, fedora_hyprland_repo());
        files.add(format!("mkosi.sandbox{FEDORA_HYPRLAND_REPO}"), fedora_hyprland_repo());
    }

    // ── Arch: pacman ≥ 7.1 refuses a cache directory that does not exist,
    // and mkosi 26 does not create it (it does create the hook directory) ──
    if d == Distro::Arch {
        files.add("mkosi.pkgcache/cache/pacman/pkg/.keep", "");
    }

    // ── First boot ──
    files.root_exec(&format!("{LF_LIB}/firstboot.sh"), firstboot(ctx));
    files.root("/etc/systemd/system/linux-factory-firstboot.service", FIRSTBOOT_UNIT);
    files.root("/etc/issue.d/linux-factory.issue", format!("\n  {} — built with Linux Factory\n\n", r.meta.name));

    // Optional helper re-applying the recipe inside the OS.
    if r.extras.factory_tool {
        files.root_exec(&format!("{LF_LIB}/lf-info"), lf_info(ctx));
    }
    Ok(())
}

fn nftables(ctx: &Ctx) -> String {
    let s = &ctx.recipe.security;
    let mut ports: Vec<u16> = s.firewall.allow_incoming.clone();
    if s.ssh_server && !ports.contains(&22) {
        ports.push(22);
    }
    ports.sort_unstable();
    ports.dedup();
    let mut out = ctx.header("#");
    out.push_str("flush ruleset\n\ntable inet filter {\n    chain input {\n        type filter hook input priority filter; policy drop;\n        ct state invalid drop\n        ct state { established, related } accept\n        iif lo accept\n        meta l4proto { icmp, ipv6-icmp } accept\n        udp dport 546 ip6 saddr fe80::/10 accept comment \"DHCPv6\"\n        udp dport 5353 ip daddr 224.0.0.251 accept comment \"mDNS\"\n");
    if !ports.is_empty() {
        let list = ports.iter().map(|p| p.to_string()).collect::<Vec<_>>().join(", ");
        let _ = writeln!(out, "        tcp dport {{ {list} }} accept");
    }
    out.push_str("    }\n    chain forward {\n        type filter hook forward priority filter; policy drop;\n    }\n    chain output {\n        type filter hook output priority filter; policy accept;\n    }\n}\n");
    out
}

/// `(ip, tls-name)` pairs for a DNS provider.
pub fn dns_servers(dns: &Dns) -> Vec<(String, String)> {
    let pairs: &[(&str, &str)] = match dns.provider {
        DnsProvider::Cloudflare => &[
            ("1.1.1.1", "cloudflare-dns.com"),
            ("1.0.0.1", "cloudflare-dns.com"),
            ("2606:4700:4700::1111", "cloudflare-dns.com"),
        ],
        DnsProvider::CloudflareFamily => {
            &[("1.1.1.3", "family.cloudflare-dns.com"), ("1.0.0.3", "family.cloudflare-dns.com")]
        }
        DnsProvider::Quad9 => {
            &[("9.9.9.9", "dns.quad9.net"), ("149.112.112.112", "dns.quad9.net"), ("2620:fe::fe", "dns.quad9.net")]
        }
        DnsProvider::Google => &[("8.8.8.8", "dns.google"), ("8.8.4.4", "dns.google")],
        DnsProvider::Adguard => &[("94.140.14.14", "dns.adguard-dns.com"), ("94.140.15.15", "dns.adguard-dns.com")],
        DnsProvider::Mullvad => &[("194.242.2.2", "dns.mullvad.net")],
        DnsProvider::Nextdns => {
            let host = format!("{}.dns.nextdns.io", dns.nextdns_id.trim());
            return vec![("45.90.28.0".into(), host.clone()), ("45.90.30.0".into(), host)];
        }
        DnsProvider::Custom => {
            return dns
                .servers
                .iter()
                .map(|s| match s.split_once('#') {
                    Some((ip, name)) => (ip.trim().to_string(), name.trim().to_string()),
                    None => (s.trim().to_string(), String::new()),
                })
                .collect();
        }
        DnsProvider::System => &[],
    };
    pairs.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect()
}

fn resolved_conf(ctx: &Ctx) -> String {
    let dns = &ctx.recipe.security.dns;
    let mut out = ctx.header("#");
    out.push_str("[Resolve]\n");
    if dns.protocol == DnsProtocol::Doh {
        out.push_str("# Queries go to the local dnscrypt-proxy (DNS-over-HTTPS).\nDNS=127.0.0.1:5353\nDNSOverTLS=no\n");
    } else {
        let list = dns_servers(dns)
            .iter()
            .map(|(ip, name)| {
                if name.is_empty() || dns.protocol == DnsProtocol::Plain {
                    ip.clone()
                } else {
                    format!("{ip}#{name}")
                }
            })
            .collect::<Vec<_>>()
            .join(" ");
        let _ = writeln!(out, "DNS={list}");
        let _ = writeln!(out, "DNSOverTLS={}", if dns.protocol == DnsProtocol::Dot { "yes" } else { "no" });
    }
    out.push_str("FallbackDNS=\nDomains=~.\n");
    let _ = writeln!(out, "DNSSEC={}", dns.dnssec);
    out
}

fn dnscrypt_conf(ctx: &Ctx) -> String {
    let dns = &ctx.recipe.security.dns;
    let server = match dns.provider {
        DnsProvider::Cloudflare => "cloudflare",
        DnsProvider::CloudflareFamily => "cloudflare-family",
        DnsProvider::Quad9 => "quad9-doh-ip4-port443-filter-pri",
        DnsProvider::Google => "google",
        DnsProvider::Adguard => "adguard-dns-doh",
        DnsProvider::Mullvad => "mullvad-doh",
        _ => "cloudflare",
    };
    format!(
        "{}listen_addresses = ['127.0.0.1:5353']\nserver_names = ['{server}']\ndoh_servers = true\ndnscrypt_servers = false\nrequire_dnssec = {}\nrequire_nolog = true\nrequire_nofilter = false\ncache = true\n\n[sources.public-resolvers]\nurls = ['https://raw.githubusercontent.com/DNSCrypt/dnscrypt-resolvers/master/v3/public-resolvers.md', 'https://download.dnscrypt.info/resolvers-list/v3/public-resolvers.md']\ncache_file = '/var/cache/linux-factory-dnscrypt/public-resolvers.md'\nminisign_key = 'RWQf6LRCGA9i53mlYecO4IzT51TGPpvWucNSCh1CBM0QTaLn73Y7GFO3'\nrefresh_delay = 72\n",
        ctx.header("#"),
        dns.dnssec == Dnssec::Yes
    )
}

const DNSCRYPT_UNIT: &str = "[Unit]
Description=Linux Factory DNS-over-HTTPS proxy (dnscrypt-proxy)
Wants=network-online.target
After=network-online.target
Before=systemd-resolved.service

[Service]
ExecStart=/usr/bin/env dnscrypt-proxy -config /etc/linux-factory/dnscrypt-proxy.toml
DynamicUser=yes
CacheDirectory=linux-factory-dnscrypt
AmbientCapabilities=CAP_NET_BIND_SERVICE
Restart=on-failure

[Install]
WantedBy=multi-user.target
";

fn sysctl(paranoid: bool) -> String {
    let mut s = String::from(
        "# Linux Factory kernel hardening\nkernel.kptr_restrict = 2\nkernel.dmesg_restrict = 1\nkernel.unprivileged_bpf_disabled = 1\nnet.core.bpf_jit_harden = 2\nkernel.yama.ptrace_scope = 1\nfs.protected_hardlinks = 1\nfs.protected_symlinks = 1\nfs.protected_fifos = 2\nfs.protected_regular = 2\nnet.ipv4.tcp_syncookies = 1\nnet.ipv4.tcp_rfc1337 = 1\nnet.ipv4.conf.all.rp_filter = 1\nnet.ipv4.conf.default.rp_filter = 1\nnet.ipv4.conf.all.accept_redirects = 0\nnet.ipv4.conf.default.accept_redirects = 0\nnet.ipv4.conf.all.secure_redirects = 0\nnet.ipv4.conf.all.send_redirects = 0\nnet.ipv4.conf.all.accept_source_route = 0\nnet.ipv4.icmp_echo_ignore_broadcasts = 1\nnet.ipv4.conf.all.log_martians = 1\nnet.ipv6.conf.all.accept_redirects = 0\nnet.ipv6.conf.default.accept_redirects = 0\nnet.ipv6.conf.all.accept_source_route = 0\n",
    );
    if paranoid {
        s.push_str("kernel.yama.ptrace_scope = 2\nkernel.kexec_load_disabled = 1\nkernel.sysrq = 0\nkernel.perf_event_paranoid = 3\nnet.ipv4.icmp_echo_ignore_all = 1\nnet.ipv6.conf.all.use_tempaddr = 2\nnet.ipv6.conf.default.use_tempaddr = 2\n");
    }
    s
}

/// Hyprland through its watchdog launcher (`start-hyprland`) when there is one.
fn hyprland_session_cmd() -> String {
    format!("{LF_LIB}/hyprland-session")
}

fn display_manager(ctx: &Ctx, files: &mut Files) {
    let r = ctx.recipe;
    let autologin = r.users.iter().find(|u| u.autologin).map(|u| u.name.clone());
    let session_cmd = match r.desktop.environment {
        Environment::Hyprland => hyprland_session_cmd(),
        Environment::Plasma => "startplasma-wayland".into(),
        Environment::Gnome => "gnome-session".into(),
        Environment::None => String::new(),
    };
    match ctx.comps.display_manager {
        DisplayManager::Greetd => {
            let greeter_user = match ctx.distro {
                Distro::Arch => "greeter",
                Distro::Debian | Distro::Ubuntu => "_greetd",
                Distro::Fedora => "greetd",
            };
            let mut conf = format!(
                "{}[terminal]\nvt = 1\n\n[default_session]\ncommand = \"tuigreet --time --remember --remember-session --asterisks --greeting '{}' --cmd {session_cmd}\"\nuser = \"{greeter_user}\"\n",
                ctx.header("#"),
                r.meta.name.replace(['\'', '"'], "")
            );
            if let Some(u) = autologin {
                let _ = write!(conf, "\n[initial_session]\ncommand = \"{session_cmd}\"\nuser = \"{u}\"\n");
            }
            files.root("/etc/greetd/config.toml", conf);
        }
        DisplayManager::Sddm => {
            let session = match r.desktop.environment {
                Environment::Hyprland => "hyprland.desktop",
                Environment::Plasma => "plasma.desktop",
                _ => "",
            };
            let mut conf = format!("{}[Theme]\nCursorTheme={}\n", ctx.header("#"), r.appearance.icons.cursor_theme);
            if let Some(u) = autologin {
                let _ = write!(conf, "\n[Autologin]\nUser={u}\nSession={session}\n");
            }
            files.root("/etc/sddm.conf.d/10-linux-factory.conf", conf);
        }
        DisplayManager::Gdm => {
            if let Some(u) = autologin {
                let path = if matches!(ctx.distro, Distro::Debian | Distro::Ubuntu) {
                    "/etc/gdm3/daemon.conf"
                } else {
                    "/etc/gdm/custom.conf"
                };
                files.root(path, format!("[daemon]\nAutomaticLoginEnable=true\nAutomaticLogin={u}\n"));
            }
        }
        _ => {}
    }
}

/// Kernel modules, blacklist, sysctl, initramfs configuration.
fn kernel_files(ctx: &Ctx, files: &mut Files) {
    let r = ctx.recipe;
    let k = &r.system.kernel;
    let nvidia = r.system.graphics.drivers.contains(&GpuDriver::Nvidia);
    if !k.modules.is_empty() {
        files.root(
            "/etc/modules-load.d/linux-factory.conf",
            format!("# Linux Factory: loaded at boot\n{}\n", k.modules.join("\n")),
        );
    }
    if !k.blacklist.is_empty() {
        let mut b = String::from("# Linux Factory: never loaded\n");
        for m in &k.blacklist {
            let _ = writeln!(b, "blacklist {m}\ninstall {m} /bin/false");
        }
        files.root("/etc/modprobe.d/linux-factory-blacklist.conf", b);
    }
    if nvidia {
        files.root("/etc/modprobe.d/linux-factory-nvidia.conf", "options nvidia_drm modeset=1 fbdev=1\n");
    }
    if !k.sysctl.is_empty() {
        let mut c = String::from("# Linux Factory: custom kernel settings\n");
        for (key, v) in &k.sysctl {
            let _ = writeln!(c, "{key} = {v}");
        }
        files.root("/etc/sysctl.d/99-linux-factory.conf", c);
    }
    let encrypt = r.disk.encryption;
    match ctx.comps.initramfs {
        Initramfs::Mkinitcpio => {
            let mut modules = k.modules.clone();
            if nvidia {
                modules.extend(["nvidia", "nvidia_modeset", "nvidia_uvm", "nvidia_drm"].map(String::from));
            }
            let hooks = format!(
                "base systemd autodetect microcode modconf kms keyboard sd-vconsole block{} filesystems fsck",
                if encrypt { " sd-encrypt" } else { "" }
            );
            files.root(
                "/etc/mkinitcpio.conf.d/90-linux-factory.conf",
                format!("# Linux Factory\nMODULES=({})\nHOOKS=({hooks})\nCOMPRESSION=\"zstd\"\n", modules.join(" ")),
            );
        }
        Initramfs::Dracut => {
            let mut c = String::from("# Linux Factory\nhostonly=\"no\"\ncompress=\"zstd\"\n");
            if encrypt {
                c.push_str("add_dracutmodules+=\" crypt \"\n");
            }
            if !k.modules.is_empty() {
                let _ = writeln!(c, "force_drivers+=\" {} \"", k.modules.join(" "));
            }
            files.root("/etc/dracut.conf.d/90-linux-factory.conf", c);
        }
        Initramfs::Booster => {
            let mut c = String::from("# Linux Factory\nuniversal: true\ncompression: zstd\n");
            if !k.modules.is_empty() {
                let _ = writeln!(c, "modules_force_load: {}", k.modules.join(","));
            }
            files.root("/etc/booster.yaml", c);
        }
        Initramfs::InitramfsTools => {
            files.root("/etc/initramfs-tools/conf.d/90-linux-factory", "COMPRESS=zstd\n");
        }
        Initramfs::Auto => {}
    }
}

/// systemd-networkd and iwd configuration.
fn network_files(ctx: &Ctx, files: &mut Files) {
    let n = &ctx.recipe.system.network;
    let ra = if n.ipv6 { "yes" } else { "no" };
    if n.manager == NetManager::Networkd {
        files.root(
            "/etc/systemd/network/20-wired.network",
            format!("[Match]\nName=en* eth*\nType=ether\n\n[Network]\nDHCP=yes\nIPv6AcceptRA={ra}\n\n[DHCPv4]\nRouteMetric=100\n"),
        );
        if n.wifi != WifiBackend::None {
            files.root(
                "/etc/systemd/network/25-wireless.network",
                format!("[Match]\nName=wl*\nType=wlan\n\n[Network]\nDHCP=yes\nIPv6AcceptRA={ra}\nIgnoreCarrierLoss=3s\n\n[DHCPv4]\nRouteMetric=600\n"),
            );
        }
    }
    if n.wifi == WifiBackend::Iwd {
        let random = if ctx.recipe.security.mac_randomization { "network" } else { "disabled" };
        // iwd configures addresses itself only when no network manager does it.
        let own = n.manager == NetManager::None;
        files.root(
            "/etc/iwd/main.conf",
            format!("[General]\nEnableNetworkConfiguration={own}\nAddressRandomization={random}\n\n[Network]\nNameResolvingService=systemd\n"),
        );
        if n.manager == NetManager::NetworkManager {
            files.root("/etc/NetworkManager/conf.d/90-linux-factory-iwd.conf", "[device]\nwifi.backend=iwd\n");
        }
    }
}

/// Session environment: the recipe's variables plus driver needs.
pub fn environment(ctx: &Ctx) -> std::collections::BTreeMap<String, String> {
    let r = ctx.recipe;
    let mut env = std::collections::BTreeMap::new();
    if r.system.graphics.drivers.contains(&GpuDriver::Nvidia) {
        env.insert("LIBVA_DRIVER_NAME".to_string(), "nvidia".to_string());
        env.insert("__GLX_VENDOR_LIBRARY_NAME".to_string(), "nvidia".to_string());
        env.insert("NVD_BACKEND".to_string(), "direct".to_string());
    }
    for (k, v) in &r.system.environment {
        env.insert(k.clone(), v.clone());
    }
    env
}

pub const FEDORA_HYPRLAND_REPO: &str = "/etc/yum.repos.d/linux-factory-hyprland.repo";

/// Hyprland on Fedora: community COPR nett00n/hyprland (a maintained fork of
/// solopasha/hyprland), at build time and for updates.
fn fedora_hyprland_repo() -> String {
    "# Linux Factory: Hyprland is no longer in Fedora's official repositories (since Fedora 43).\n\
     [copr:copr.fedorainfracloud.org:nett00n:hyprland]\n\
     name=Copr repo for hyprland owned by nett00n\n\
     baseurl=https://download.copr.fedorainfracloud.org/results/nett00n/hyprland/fedora-$releasever-$basearch/\n\
     type=rpm-md\n\
     skip_if_unavailable=False\n\
     gpgcheck=1\n\
     gpgkey=https://download.copr.fedorainfracloud.org/results/nett00n/hyprland/pubkey.gpg\n\
     repo_gpgcheck=0\n\
     enabled=1\n\
     enabled_metadata=1\n"
        .to_string()
}

fn backports(ctx: &Ctx) -> (String, String) {
    let sources = "Types: deb\nURIs: http://deb.debian.org/debian\nSuites: trixie-backports\nComponents: main contrib non-free non-free-firmware\nSigned-By: /usr/share/keyrings/debian-archive-keyring.gpg\n".to_string();
    let mut pkgs: Vec<String> = ctx.res.backports.iter().cloned().collect();
    // Every binary of the backported sources Hyprland needs: those of one
    // source must share a version (libxkbregistry0 = libxkbcommon0).
    for extra in ["hypr*", "libhypr*", "aquamarine*", "libaquamarine*", "libxkbcommon*", "libxkbregistry*"] {
        pkgs.push(extra.into());
    }
    let pin = format!("Package: {}\nPin: release n=trixie-backports\nPin-Priority: 990\n", pkgs.join(" "));
    (sources, pin)
}

/// Kernel command line for the image.
pub fn kernel_cmdline(ctx: &Ctx) -> Vec<String> {
    let r = ctx.recipe;
    let mut args = vec!["rw".to_string()];
    let opts = root_mount_options(&r.disk);
    if !opts.is_empty() {
        args.push(format!("rootflags={opts}"));
    }
    if r.appearance.boot.quiet {
        args.extend(["quiet", "loglevel=3", "rd.udev.log_level=3"].map(String::from));
    }
    if r.appearance.boot.plymouth {
        args.push("splash".into());
    }
    if r.security.apparmor && ctx.distro == Distro::Arch {
        args.push("lsm=landlock,lockdown,yama,integrity,apparmor,bpf".into());
    }
    match r.security.profile {
        SecProfile::Hardened => args.extend(["init_on_alloc=1", "slab_nomerge"].map(String::from)),
        SecProfile::Paranoid => args.extend(
            [
                "init_on_alloc=1",
                "init_on_free=1",
                "slab_nomerge",
                "page_alloc.shuffle=1",
                "randomize_kstack_offset=on",
                "vsyscall=none",
            ]
            .map(String::from),
        ),
        _ => {}
    }
    let sys = &r.system;
    if !sys.network.ipv6 {
        args.push("ipv6.disable=1".into());
    }
    if sys.graphics.drivers.contains(&GpuDriver::Nvidia) {
        args.extend(["nvidia_drm.modeset=1", "nvidia_drm.fbdev=1"].map(String::from));
    }
    if !sys.kernel.blacklist.is_empty() {
        args.push(format!("module_blacklist={}", sys.kernel.blacklist.join(",")));
    }
    // zram already compresses swap in RAM: zswap on top only adds work.
    if r.disk.swap == Swap::Zram && !sys.kernel.cmdline.iter().any(|a| a.starts_with("zswap.enabled")) {
        args.push("zswap.enabled=0".into());
    }
    for a in &sys.kernel.cmdline {
        if !args.contains(a) {
            args.push(a.clone());
        }
    }
    args
}

/// Root file system mount options (`disk.mount_options`, or a sensible default).
pub fn root_mount_options(d: &Disk) -> String {
    if !d.mount_options.trim().is_empty() {
        return d.mount_options.trim().to_string();
    }
    match d.filesystem {
        Filesystem::Btrfs => "compress=zstd:1,noatime".into(),
        _ => "noatime".into(),
    }
}

pub fn hash_password(user: &User) -> Result<String, RenderError> {
    if let Some(h) = user.password_hash.as_deref().filter(|h| !h.is_empty()) {
        return Ok(h.to_string());
    }
    let plain = user.password.as_deref().filter(|p| !p.is_empty()).unwrap_or("factory");
    let mut salt = [0u8; 12];
    getrandom::fill(&mut salt).map_err(|e| RenderError::Password(e.to_string()))?;
    sha512_crypt(plain, &salt)
}

/// SHA-512 crypt (`$6$`), as crypt(3) writes it. The salt is 12 random bytes,
/// i.e. exactly the 16 characters crypt(3) allows: sha-crypt's own default
/// salt is written with 22, which strict tools (Fedora's chpasswd) refuse.
fn sha512_crypt(plain: &str, salt: &[u8; 12]) -> Result<String, RenderError> {
    use sha_crypt::{PasswordHasher, ShaCrypt};
    ShaCrypt::default()
        .hash_password_with_salt(plain.as_bytes(), salt)
        .map(|h| h.to_string())
        .map_err(|e| RenderError::Password(e.to_string()))
}

#[cfg(test)]
#[test]
fn password_hash_matches_crypt3() {
    // Same digest as `openssl passwd -6 -salt zzzzzzzzzzzzzzzz ci-password`.
    let h = sha512_crypt("ci-password", &[0xff; 12]).unwrap();
    assert_eq!(
        h,
        "$6$rounds=5000$zzzzzzzzzzzzzzzz$NhfaEz8Ipl43xr4frO/atJxmYkRJL3lx1SIwB8327eIFDeiozdaWuoIvkFL3tMDvxBOQbTqRE03Oio.YdhE3u0"
    );
    let u = User { password: Some("x".into()), ..Default::default() };
    assert_eq!(hash_password(&u).unwrap().split('$').nth(3).unwrap().len(), 16);
}

/// Services to enable, in the image.
pub fn services(ctx: &Ctx) -> Vec<&'static str> {
    let r = ctx.recipe;
    let s = &r.security;
    let d = ctx.distro;
    let sys = &r.system;
    let mut v = vec!["linux-factory-firstboot.service"];
    match sys.network.manager {
        NetManager::NetworkManager => v.push("NetworkManager.service"),
        NetManager::Networkd => v.extend(["systemd-networkd.service", "systemd-resolved.service"]),
        NetManager::None => {}
    }
    if sys.network.wifi == WifiBackend::Iwd {
        v.push("iwd.service");
    }
    if sys.audio.bluetooth {
        v.push("bluetooth.service");
    }
    if sys.ntp {
        v.push(if d == Distro::Fedora { "chronyd.service" } else { "systemd-timesyncd.service" });
    }
    if sys.oomd {
        v.push("systemd-oomd.service");
    }
    v.push("fstrim.timer");
    match ctx.comps.display_manager {
        DisplayManager::Greetd => v.push("greetd.service"),
        DisplayManager::Sddm => v.push("sddm.service"),
        DisplayManager::Gdm => v.push("gdm.service"),
        DisplayManager::Ly => v.push("ly.service"),
        _ => {}
    }
    match s.firewall.backend {
        FirewallBackend::Nftables => v.push("nftables.service"),
        FirewallBackend::Ufw => v.push("ufw.service"),
        FirewallBackend::Firewalld => v.push("firewalld.service"),
        FirewallBackend::None => {}
    }
    if s.dns.provider != DnsProvider::System {
        if !v.contains(&"systemd-resolved.service") {
            v.push("systemd-resolved.service");
        }
        if s.dns.protocol == DnsProtocol::Doh {
            v.push("linux-factory-dnscrypt.service");
        }
    }
    if s.apparmor && d != Distro::Fedora {
        v.push("apparmor.service");
    }
    if s.fail2ban {
        v.push("fail2ban.service");
    }
    if s.ssh_server {
        v.push(if matches!(d, Distro::Debian | Distro::Ubuntu) { "ssh.service" } else { "sshd.service" });
    }
    if s.tor {
        v.push("tor.service");
    }
    if s.auto_updates {
        match d {
            Distro::Fedora => v.push("dnf5-automatic.timer"),
            Distro::Debian | Distro::Ubuntu => v.push("unattended-upgrades.service"),
            Distro::Arch => {}
        }
    }
    let apps = ctx.catalog.expand_apps(&r.packages);
    if apps.iter().any(|a| a == "docker") {
        v.push("docker.service");
    }
    v.retain(|u| !sys.services.disable.iter().any(|x| x == u) && !sys.services.mask.iter().any(|x| x == u));
    v
}

/// Units the image must not run, even when a package or a preset enables
/// them: the network stack that was not chosen (Debian enables
/// systemd-networkd with its package: two managers, and a two-minute wait for
/// the network at every boot), and the recipe's own list.
pub fn disabled_units(ctx: &Ctx) -> Vec<String> {
    let sys = &ctx.recipe.system;
    let other_stack: &[&str] = match sys.network.manager {
        NetManager::NetworkManager => {
            &["systemd-networkd.service", "systemd-networkd.socket", "systemd-networkd-wait-online.service"]
        }
        NetManager::Networkd => &["NetworkManager.service", "NetworkManager-wait-online.service"],
        NetManager::None => &[],
    };
    let enabled = enabled_units(ctx);
    let mut v: Vec<String> =
        other_stack.iter().filter(|u| !enabled.iter().any(|e| e == *u)).map(|u| u.to_string()).collect();
    for u in &sys.services.disable {
        if !v.contains(u) {
            v.push(u.clone());
        }
    }
    v
}

/// Every unit enabled in the image, including the recipe's extra units.
pub fn enabled_units(ctx: &Ctx) -> Vec<String> {
    let mut v: Vec<String> = services(ctx).into_iter().map(String::from).collect();
    for u in &ctx.recipe.system.services.enable {
        if !v.contains(u) {
            v.push(u.clone());
        }
    }
    v
}

/// Shell script run inside the image chroot at the end of the build.
pub fn postinst(ctx: &Ctx) -> Result<String, RenderError> {
    let r = ctx.recipe;
    let info = ctx.catalog.distro(ctx.distro);
    let mut s = String::from("#!/bin/sh\n");
    s.push_str(&ctx.header("#"));
    s.push_str("# Runs inside the image (chroot) after packages and files are installed.\nset -eu\nwarn() { echo \"linux-factory: warning: $*\" >&2; }\n\n");

    // Locale generation.
    let locale = &r.base.locale;
    let charset = locale.split('.').nth(1).unwrap_or("UTF-8");
    let _ = write!(
        s,
        "# Locales\nif [ -f /etc/locale.gen ]; then\n  for l in {} en_US.UTF-8; do\n    sed -i \"s/^# *\\($l\\)/\\1/\" /etc/locale.gen\n    grep -q \"^$l\" /etc/locale.gen || echo \"$l {charset}\" >> /etc/locale.gen\n  done\nfi\ncommand -v locale-gen >/dev/null && {{ locale-gen || warn locale-gen; }}\n\n",
        sh_quote(locale)
    );

    // Users.
    s.push_str("# Users\n");
    for u in &r.users {
        let shell = u.shell.unwrap_or(r.desktop.shell);
        let hash = hash_password(u)?;
        let mut groups = vec![];
        if u.admin {
            groups.push(info.admin_group.as_str());
        }
        let _ = writeln!(
            s,
            "shell=$(command -v {sh} || echo /bin/bash)\nid {name} >/dev/null 2>&1 || useradd -m {groups}-s \"$shell\" -c {full} {name}\necho {cred} | chpasswd -e",
            sh = shell.as_str(),
            name = sh_quote(&u.name),
            groups = if groups.is_empty() { String::new() } else { format!("-G {} ", groups.join(",")) },
            full = sh_quote(&u.full_name),
            cred = sh_quote(&format!("{}:{}", u.name, hash)),
        );
        for g in ["docker", "wireshark", "video", "input"] {
            let _ = writeln!(s, "getent group {g} >/dev/null && usermod -aG {g} {} || true", sh_quote(&u.name));
        }
    }
    s.push_str("passwd -l root >/dev/null 2>&1 || true\n\n");

    // Services.
    s.push_str("# Services\n");
    for svc in enabled_units(ctx) {
        let q = sh_quote(&svc);
        let _ = writeln!(s, "systemctl enable {q} 2>/dev/null || warn \"cannot enable \"{q}");
    }
    for svc in disabled_units(ctx) {
        let _ = writeln!(s, "systemctl disable {} 2>/dev/null || true", sh_quote(&svc));
    }
    for svc in &r.system.services.mask {
        let _ = writeln!(s, "systemctl mask {} 2>/dev/null || true", sh_quote(svc));
    }
    if ctx.distro == Distro::Fedora && r.security.firewall.backend != FirewallBackend::Firewalld {
        s.push_str("systemctl disable firewalld.service 2>/dev/null || true\n");
    }
    // systemd-firstboot is handled at build time by mkosi.
    s.push_str("systemctl mask systemd-firstboot.service 2>/dev/null || true\n");
    if r.desktop.environment != Environment::None {
        s.push_str("systemctl set-default graphical.target\n");
    }
    if r.security.dns.provider != DnsProvider::System {
        s.push_str("ln -sf ../run/systemd/resolve/stub-resolv.conf /etc/resolv.conf\n");
    }
    if r.appearance.boot.plymouth {
        let _ = writeln!(
            s,
            "command -v plymouth-set-default-theme >/dev/null && plymouth-set-default-theme {} 2>/dev/null || true",
            sh_quote(&r.appearance.boot.plymouth_theme)
        );
    }
    // Hosts.
    if !r.system.network.hosts.is_empty() {
        s.push_str("\n# /etc/hosts\n");
        for h in &r.system.network.hosts {
            let _ = writeln!(s, "printf '%s\\n' {} >> /etc/hosts", sh_quote(h));
        }
    }
    // Package manager.
    let pm = &r.system.package_manager;
    match ctx.distro {
        Distro::Arch => {
            let _ = writeln!(
                s,
                "\n# pacman\nsed -i 's/^#\\?ParallelDownloads.*/ParallelDownloads = {}/' /etc/pacman.conf\nsed -i 's/^#Color/Color/' /etc/pacman.conf",
                pm.parallel_downloads
            );
            if ctx.res.multilib {
                s.push_str("sed -i '/^#\\[multilib\\]/{s/^#//;n;s/^#//}' /etc/pacman.conf\n");
            }
        }
        Distro::Fedora => {
            let _ = writeln!(
                s,
                "\n# dnf\ngrep -q '^max_parallel_downloads' /etc/dnf/dnf.conf 2>/dev/null || printf '%s\\n' '[main]' 'max_parallel_downloads={}' >> /etc/dnf/dnf.conf",
                pm.parallel_downloads
            );
        }
        _ => {}
    }
    if r.disk.bootloader == Bootloader::Grub {
        let _ = writeln!(
            s,
            "[ -f /etc/default/grub ] && sed -i 's/^GRUB_TIMEOUT=.*/GRUB_TIMEOUT={}/' /etc/default/grub || true",
            r.system.boot.timeout
        );
    }
    if ctx.comps.initramfs == Initramfs::InitramfsTools && !r.system.kernel.modules.is_empty() {
        for m in &r.system.kernel.modules {
            let _ = writeln!(
                s,
                "grep -qx {m} /etc/initramfs-tools/modules 2>/dev/null || echo {m} >> /etc/initramfs-tools/modules",
                m = sh_quote(m)
            );
        }
    }
    s.push_str("command -v fc-cache >/dev/null && fc-cache -f >/dev/null 2>&1 || true\n");
    s.push_str(&super::live::postinst_block(ctx));
    s.push_str("echo 'linux-factory: image configured'\n");
    Ok(s)
}

fn script_install(id: &str) -> Option<&'static str> {
    Some(match id {
        "starship" => "curl -fsSL https://starship.rs/install.sh | sh -s -- -y -b /usr/local/bin",
        "nerd-font" => "mkdir -p /usr/local/share/fonts/JetBrainsMonoNerd && curl -fsSL https://github.com/ryanoasis/nerd-fonts/releases/latest/download/JetBrainsMono.tar.xz | tar -xJ -C /usr/local/share/fonts/JetBrainsMonoNerd && fc-cache -f",
        "ollama" => "curl -fsSL https://ollama.com/install.sh | sh",
        "metasploit" => "curl -fsSL https://raw.githubusercontent.com/rapid7/metasploit-omnibus/master/config/templates/metasploit-framework-wrappers/msfupdate.erb -o /tmp/msfinstall && chmod 755 /tmp/msfinstall && /tmp/msfinstall",
        _ => return None,
    })
}

/// First-boot script: installs what cannot be installed at build time
/// (Flatpak, pipx, AUR, COPR, vendor scripts) and finishes runtime setup.
pub fn firstboot(ctx: &Ctx) -> String {
    let r = ctx.recipe;
    let res = ctx.res;
    let s = &r.security;
    let mut out = String::from("#!/bin/sh\n");
    out.push_str(&ctx.header("#"));
    out.push_str(
        "# First boot provisioning. Log: journalctl -u linux-factory-firstboot\nset -u\nDONE=/var/lib/linux-factory/firstboot.done\nmkdir -p /var/lib/linux-factory\nstep() { echo \"==> linux-factory: $*\"; }\nfail() { echo \"!! linux-factory: $*\" >&2; }\n\n",
    );
    if super::live::grows(r) {
        out.push_str(super::live::GROW_STEP);
    }
    let nvidia = r.system.graphics.drivers.contains(&GpuDriver::Nvidia);
    let rpmfusion = ctx.distro == Distro::Fedora && r.system.package_manager.nonfree;
    let nvidia_firstboot = nvidia && matches!(ctx.distro, Distro::Fedora | Distro::Ubuntu);
    if res.needs_firstboot_network() || rpmfusion || nvidia_firstboot {
        out.push_str("step 'waiting for network'\nfor _ in $(seq 1 60); do ping -c1 -W2 1.1.1.1 >/dev/null 2>&1 && break; sleep 2; done\n\n");
    }
    if r.disk.swap == Swap::File {
        let size = r.disk.swap_size_gb.max(1);
        let mk = if r.disk.filesystem == Filesystem::Btrfs {
            format!("btrfs subvolume create /swap && btrfs filesystem mkswapfile --size {size}g /swap/swapfile")
        } else {
            format!("mkdir -p /swap && fallocate -l {size}G /swap/swapfile && chmod 600 /swap/swapfile && mkswap /swap/swapfile")
        };
        let _ = writeln!(
            out,
            "step 'swap file ({size} GiB)'\nif [ ! -f /swap/swapfile ]; then\n  ( {mk} ) && echo '/swap/swapfile none swap defaults 0 0' >> /etc/fstab && swapon /swap/swapfile || fail swapfile\nfi\n"
        );
    }
    if rpmfusion {
        out.push_str("step 'RPM Fusion (free + nonfree)'\nv=$(rpm -E %fedora)\ndnf -y install \"https://mirrors.rpmfusion.org/free/fedora/rpmfusion-free-release-$v.noarch.rpm\" \"https://mirrors.rpmfusion.org/nonfree/fedora/rpmfusion-nonfree-release-$v.noarch.rpm\" || fail rpmfusion\n\n");
    }
    if nvidia && ctx.distro == Distro::Fedora {
        out.push_str("step 'NVIDIA driver (RPM Fusion akmod)'\ndnf -y install akmod-nvidia xorg-x11-drv-nvidia-cuda || fail nvidia\n\n");
    }
    if nvidia && ctx.distro == Distro::Ubuntu {
        out.push_str("step 'NVIDIA driver (ubuntu-drivers)'\nubuntu-drivers install || fail nvidia\n\n");
    }
    for id in &res.scripts {
        if let Some(cmd) = script_install(id) {
            let _ = writeln!(out, "step 'installing {id}'\n( {cmd} ) || fail '{id}'\n");
        }
    }
    if !res.copr.is_empty() {
        for (repo, pkgs) in &res.copr {
            let list = pkgs.iter().cloned().collect::<Vec<_>>().join(" ");
            let _ = writeln!(
                out,
                "step 'COPR {repo}'\ndnf -y copr enable {repo} && dnf -y install {list} || fail 'copr {repo}'\n"
            );
        }
    }
    if !res.aur.is_empty() {
        let list = res.aur.iter().cloned().collect::<Vec<_>>().join(" ");
        let _ = writeln!(
            out,
            "step 'AUR packages'\nuseradd -m -r lfbuild 2>/dev/null || true\necho 'lfbuild ALL=(ALL) NOPASSWD: /usr/bin/pacman' > /etc/sudoers.d/99-lfbuild\nif ! command -v paru >/dev/null; then\n  su - lfbuild -c 'git clone --depth 1 https://aur.archlinux.org/paru-bin.git && cd paru-bin && makepkg -si --noconfirm' || fail paru\nfi\nsu - lfbuild -c 'paru -S --noconfirm --needed {list}' || fail aur\nrm -f /etc/sudoers.d/99-lfbuild\nuserdel -r lfbuild 2>/dev/null || true\n"
        );
    }
    if !res.flatpak.is_empty() {
        let list = res.flatpak.iter().cloned().collect::<Vec<_>>().join(" ");
        let _ = writeln!(
            out,
            "step 'Flatpak apps'\nflatpak remote-add --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo\nflatpak install -y --noninteractive flathub {list} || fail flatpak\n"
        );
    }
    if !res.pipx.is_empty() {
        out.push_str("step 'pipx tools'\nexport PIPX_HOME=/opt/pipx PIPX_BIN_DIR=/usr/local/bin\n");
        for p in &res.pipx {
            let _ = writeln!(out, "pipx install {} || fail 'pipx {p}'", sh_quote(p));
        }
        out.push('\n');
    }
    let mut ports: Vec<u16> = s.firewall.allow_incoming.clone();
    if s.ssh_server && !ports.contains(&22) {
        ports.push(22);
    }
    match s.firewall.backend {
        FirewallBackend::Ufw => {
            out.push_str("step 'firewall (ufw)'\nufw default deny incoming\nufw default allow outgoing\n");
            for p in &ports {
                let _ = writeln!(out, "ufw allow {p}/tcp");
            }
            out.push_str("ufw --force enable\n\n");
        }
        FirewallBackend::Firewalld => {
            out.push_str("step 'firewall (firewalld)'\nfirewall-cmd --permanent --zone=public --remove-service=ssh 2>/dev/null || true\n");
            for p in &ports {
                let _ = writeln!(out, "firewall-cmd --permanent --zone=public --add-port={p}/tcp");
            }
            out.push_str("firewall-cmd --reload || true\n\n");
        }
        _ => {}
    }
    if r.disk.filesystem == Filesystem::Btrfs && r.disk.snapshots {
        out.push_str("step 'snapshots (snapper)'\n[ -f /etc/snapper/configs/root ] || snapper -c root create-config / || fail snapper\nsystemctl enable --now snapper-timeline.timer snapper-cleanup.timer 2>/dev/null || true\n\n");
    }
    if s.usbguard {
        out.push_str("step 'USBGuard policy (devices present now are allowed)'\nusbguard generate-policy > /etc/usbguard/rules.conf && chmod 600 /etc/usbguard/rules.conf && systemctl enable --now usbguard.service || fail usbguard\n\n");
    }
    if s.firejail {
        out.push_str("step 'Firejail profiles'\nfirecfg >/dev/null 2>&1 || fail firecfg\n\n");
    }
    for c in &r.extras.firstboot_commands {
        let _ = writeln!(out, "step {}\n( {c} ) || fail 'custom command'\n", sh_quote(c));
    }
    out.push_str("touch \"$DONE\"\nstep 'first boot complete'\n");
    out
}

const FIRSTBOOT_UNIT: &str = "[Unit]
Description=Linux Factory first boot setup
Wants=network-online.target
After=network-online.target
Before=display-manager.service greetd.service
ConditionPathExists=!/var/lib/linux-factory/firstboot.done
# Live sessions (ISO, live USB) start fresh every time: nothing to provision.
ConditionKernelCommandLine=!rd.live.image

[Service]
Type=oneshot
ExecStart=/usr/local/lib/linux-factory/firstboot.sh
RemainAfterExit=yes
TimeoutStartSec=infinity
StandardOutput=journal+console

[Install]
WantedBy=multi-user.target
";

fn lf_info(ctx: &Ctx) -> String {
    format!(
        "#!/bin/sh\n# Linux Factory helper: shows how this system was built.\necho 'Built with Linux Factory — recipe: {}'\necho 'Recipe: /usr/share/linux-factory/recipe.lf.toml'\n[ -f /usr/share/linux-factory/recipe.lf.toml ] && cat /usr/share/linux-factory/recipe.lf.toml\n",
        ctx.recipe.meta.name.replace('\'', "")
    )
}
