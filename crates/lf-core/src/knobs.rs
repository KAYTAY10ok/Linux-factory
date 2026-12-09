//! Risk levels and quick options for every component of the architecture.
//!
//! The lower a component sits (kernel, boot chain, storage, hardware), the more a
//! wrong value can stop the built system from booting. Every node of the stack
//! gets a risk level, with what can break and how to recover, and a few "knobs":
//! the options people most often change, with the risk of each value. The editor
//! draws them inline and asks for confirmation before a risky value; `lf stack -v`
//! and `lf set` print the same warnings.

use crate::catalog::{Catalog, I18n};
use crate::recipe::*;
use crate::resolve::default_initramfs;
use serde::Serialize;
use serde_json::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    Safe,
    Low,
    Medium,
    High,
    Critical,
}

impl Level {
    pub fn label(self) -> I18n {
        let (fr, en) = match self {
            Level::Safe => ("sans risque", "safe"),
            Level::Low => ("risque faible", "low risk"),
            Level::Medium => ("risque modéré", "medium risk"),
            Level::High => ("risque élevé", "high risk"),
            Level::Critical => ("risque critique", "critical risk"),
        };
        i(fr, en)
    }
}

/// How dangerous it is to change a component.
#[derive(Debug, Clone, Serialize)]
pub struct Risk {
    pub level: Level,
    /// What a wrong value can break.
    pub breaks: I18n,
    /// How to get out of it.
    pub recover: I18n,
}

#[derive(Debug, Clone, Serialize)]
pub struct Choice {
    pub value: String,
    pub label: I18n,
    pub risk: Level,
    /// Why this value is risky (empty when it is not).
    pub why: I18n,
}

/// One quick option of a component.
#[derive(Debug, Clone, Serialize)]
pub struct Knob {
    pub id: String,
    pub label: I18n,
    pub help: I18n,
    /// `key` (a recipe key), `cmdline` (a kernel parameter), `sysctl` (a sysctl
    /// setting) or `member` (one value of a recipe list).
    pub kind: &'static str,
    /// Recipe key, kernel parameter name, sysctl key or list key.
    pub target: String,
    /// For `member`: the list value.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub item: String,
    /// `bool`, `number` or `choice`.
    pub ty: &'static str,
    pub choices: Vec<Choice>,
    pub min: u32,
    pub max: u32,
    /// Current value as text (`""` = not set: the kernel's own default).
    pub value: String,
    /// Value in a new recipe.
    pub default: String,
    /// Risk of moving away from the default (a choice may say more).
    pub risk: Level,
    pub why: I18n,
}

impl Knob {
    /// Risk and reason of setting `value`.
    pub fn risk_of(&self, value: &str) -> (Level, &I18n) {
        match self.choices.iter().find(|c| c.value == value) {
            Some(c) if c.risk > Level::Safe => (c.risk, if c.why.fr.is_empty() { &self.why } else { &c.why }),
            Some(c) => (c.risk, &c.why),
            None if value == self.default => (Level::Safe, &self.why),
            None => (self.risk, &self.why),
        }
    }
}

fn i(fr: impl Into<String>, en: impl Into<String>) -> I18n {
    I18n { fr: fr.into(), en: en.into() }
}

fn none() -> I18n {
    I18n::default()
}

fn c(value: &str, fr: &str, en: &str) -> Choice {
    Choice { value: value.into(), label: i(fr, en), risk: Level::Safe, why: none() }
}

impl Choice {
    fn risk(mut self, level: Level, fr: &str, en: &str) -> Self {
        self.risk = level;
        self.why = i(fr, en);
        self
    }
}

fn on_off() -> Vec<Choice> {
    vec![c("true", "activé", "on"), c("false", "désactivé", "off")]
}

/// The kernel's default for a parameter that is not set.
fn unset(fr: &str, en: &str) -> Choice {
    c("", fr, en)
}

fn text(v: Option<&Value>) -> String {
    match v {
        Some(Value::Bool(b)) => b.to_string(),
        Some(Value::Number(n)) => n.to_string(),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Null) | None => String::new(),
        Some(other) => other.to_string(),
    }
}

fn lookup<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    key.split('.').try_fold(v, |v, k| v.get(k))
}

/// Builds knobs against the current recipe and a default one.
struct K<'a> {
    r: &'a Recipe,
    cur: Value,
    def: Value,
}

impl K<'_> {
    fn base(&self, id: &str, kind: &'static str, target: &str, ty: &'static str, label: I18n, help: I18n) -> Knob {
        Knob {
            id: id.into(),
            label,
            help,
            kind,
            target: target.into(),
            item: String::new(),
            ty,
            choices: vec![],
            min: 0,
            max: 0,
            value: String::new(),
            default: String::new(),
            risk: Level::Safe,
            why: none(),
        }
    }

    /// A recipe key (bool, number or enum).
    fn key(&self, key: &str, ty: &'static str, label: I18n, help: I18n, choices: Vec<Choice>) -> Knob {
        let mut k = self.base(key, "key", key, ty, label, help);
        k.value = text(lookup(&self.cur, key));
        k.default = text(lookup(&self.def, key));
        k.choices = choices;
        k
    }

    fn num(&self, key: &str, label: I18n, help: I18n, min: u32, max: u32) -> Knob {
        let mut k = self.key(key, "number", label, help, vec![]);
        k.min = min;
        k.max = max;
        k
    }

    /// A kernel parameter: `param=value`, or the bare `param` for the value `on`.
    fn cmdline(&self, param: &str, label: I18n, help: I18n, choices: Vec<Choice>) -> Knob {
        let mut k = self.base(&format!("cmdline:{param}"), "cmdline", param, "choice", label, help);
        k.value = cmdline_value(&self.r.system.kernel.cmdline, param);
        k.choices = choices;
        k
    }

    fn sysctl(&self, key: &str, label: I18n, help: I18n, choices: Vec<Choice>) -> Knob {
        let mut k = self.base(&format!("sysctl:{key}"), "sysctl", key, "choice", label, help);
        k.value = self.r.system.kernel.sysctl.get(key).cloned().unwrap_or_default();
        k.choices = choices;
        k
    }

    /// Whether `item` is in the recipe list `list`.
    fn member(&self, list: &str, item: &str, label: I18n, help: I18n, on: Choice, off: Choice) -> Knob {
        let mut k = self.base(&format!("{list}:{item}"), "member", list, "bool", label, help);
        k.item = item.into();
        let has = |v: &Value| {
            lookup(v, list).and_then(Value::as_array).is_some_and(|a| a.iter().any(|x| x.as_str() == Some(item)))
        };
        k.value = has(&self.cur).to_string();
        k.default = has(&self.def).to_string();
        k.choices = vec![on, off];
        k
    }
}

/// Value of `param` on a kernel command line: `""` when absent, `on` for a bare flag.
pub fn cmdline_value(cmdline: &[String], param: &str) -> String {
    cmdline
        .iter()
        .rev()
        .find_map(|t| {
            if t == param {
                Some("on".to_string())
            } else {
                t.strip_prefix(param).and_then(|v| v.strip_prefix('=')).map(String::from)
            }
        })
        .unwrap_or_default()
}

fn with(mut k: Knob, level: Level, fr: &str, en: &str) -> Knob {
    k.risk = level;
    k.why = i(fr, en);
    k
}

/// Risk of changing a component of the stack (by node id).
pub fn risk(node: &str) -> Risk {
    use Level::*;
    let (level, bf, be, rf, re) = match node {
        // ── Hardware ──
        "cpu" => (
            Critical,
            "L’image doit correspondre au processeur : une image aarch64 ne démarre pas sur un PC Intel/AMD (x86_64), et inversement.",
            "The image must match the processor: an aarch64 image does not boot on an Intel/AMD PC (x86_64), and the other way round.",
            "Garde x86_64 pour un PC Intel ou AMD. Rien n’est modifié dans le processeur lui-même.",
            "Keep x86_64 for an Intel or AMD PC. Nothing is changed in the processor itself.",
        ),
        "gpu" => (
            High,
            "Sans le bon pilote graphique : pas d’accélération, Hyprland ou le bureau ne démarre pas, écran noir.",
            "Without the right graphics driver: no acceleration, Hyprland or the desktop does not start, black screen.",
            "Garde AMD + Intel + VM pour une image qui marche partout ; ajoute NVIDIA seulement pour une carte NVIDIA. En secours : paramètre nomodeset au menu de démarrage.",
            "Keep AMD + Intel + VM for an image that runs anywhere; add NVIDIA only for an NVIDIA card. As a fallback: the nomodeset parameter in the boot menu.",
        ),
        "firmware" => (
            Medium,
            "Beaucoup de cartes Wi-Fi, Bluetooth et graphiques récentes ont besoin de micrologiciels non libres : sans eux, elles restent muettes.",
            "Many recent Wi-Fi, Bluetooth and graphics cards need non-free firmware: without it, they stay silent.",
            "Active les micrologiciels non libres et reconstruis ; installé : installe le paquet de micrologiciels de la distribution.",
            "Enable non-free firmware and rebuild; installed: install the distribution’s firmware package.",
        ),
        // ── Storage ──
        "disk" => (
            Medium,
            "Une partition trop petite se remplit : mises à jour impossibles. Le partitionnement ne se change pas facilement après l’installation.",
            "A partition that is too small fills up: updates fail. Partitioning is hard to change after installing.",
            "Change la taille ici puis reconstruis ; sur un système installé, il faut un outil comme GParted depuis l’ISO live.",
            "Change the size here and rebuild; on an installed system you need a tool like GParted from the live ISO.",
        ),
        "filesystem" => (
            Medium,
            "Changer de système de fichiers plus tard veut dire tout effacer et réinstaller. XFS ne peut pas rétrécir ; seuls les instantanés Btrfs permettent de revenir en arrière.",
            "Changing the file system later means erasing everything and reinstalling. XFS cannot shrink; only Btrfs snapshots let you roll back.",
            "Choisis avant la première installation. Sans préférence, garde Btrfs.",
            "Pick it before the first install. With no preference, keep Btrfs.",
        ),
        "encryption" => (
            Medium,
            "Phrase de passe perdue = données perdues : personne ne peut la retrouver. Sans clavier au démarrage (serveur, écran cassé), le système reste bloqué à la demande.",
            "A lost passphrase means lost data: nobody can recover it. With no keyboard at boot (server, broken screen), the system waits at the prompt.",
            "Note la phrase de passe ailleurs. Une phrase oubliée ne se récupère pas : seule une réinstallation rend le disque utilisable.",
            "Write the passphrase down somewhere else. A forgotten one cannot be recovered: only a reinstall makes the disk usable again.",
        ),
        "swap" => (
            Low,
            "Sans swap, quand la mémoire est pleine, le noyau tue des programmes ; la mise en veille prolongée a besoin d’un swap assez grand.",
            "Without swap, when memory is full the kernel kills programs; hibernation needs a large enough swap.",
            "zram convient à presque tout le monde.",
            "zram suits almost everyone.",
        ),
        "snapshots" => (
            Safe,
            "Les instantanés prennent de la place quand beaucoup de fichiers changent.",
            "Snapshots take space when many files change.",
            "snapper supprime les anciens instantanés automatiquement.",
            "snapper removes old snapshots automatically.",
        ),
        // ── Boot ──
        "uefi" => (
            High,
            "Le micrologiciel UEFI choisit quoi démarrer : une image non signée par une clé qu’il connaît ne démarre pas si Secure Boot est actif, et un vieux BIOS (non UEFI) ne la voit pas.",
            "The UEFI firmware chooses what to boot: an image not signed by a key it knows does not boot while Secure Boot is on, and an old (non-UEFI) BIOS does not see it.",
            "Dans le setup du PC (F2, Suppr ou Échap au démarrage) : désactive Secure Boot, ou passe-le en mode Setup pour enrôler tes clés, et active le mode UEFI. Linux Factory ne modifie le micrologiciel que si tu enrôles tes clés depuis le menu de démarrage.",
            "In the PC setup (F2, Del or Esc at power-on): turn Secure Boot off, or put it in Setup Mode to enroll your keys, and enable UEFI mode. Linux Factory changes the firmware only when you enroll your keys from the boot menu.",
        ),
        "bootloader" => (
            High,
            "Le chargeur lance le noyau : s’il est mal configuré, plus rien ne démarre, et un délai à 0 cache le menu de secours.",
            "The bootloader starts the kernel: misconfigured, nothing boots, and a 0 timeout hides the fallback menu.",
            "Garde systemd-boot ou GRUB (les deux sont testés). Menu caché : maintiens Espace (systemd-boot) ou Maj (GRUB) au démarrage.",
            "Keep systemd-boot or GRUB (both are tested). Hidden menu: hold Space (systemd-boot) or Shift (GRUB) while booting.",
        ),
        "initramfs" => (
            High,
            "L’initramfs trouve et monte le disque système. S’il lui manque le pilote du disque ou du chiffrement : arrêt dans un « emergency shell ».",
            "The initramfs finds and mounts the system disk. If it lacks the disk or encryption driver: it stops in an “emergency shell”.",
            "Choisis l’entrée de secours (fallback) au menu, puis reviens à « auto » (le générateur de la distribution).",
            "Pick the fallback entry in the menu, then go back to “auto” (the distribution’s generator).",
        ),
        "cmdline" => (
            High,
            "Ces paramètres sont lus par le noyau avant tout le reste. Un paramètre faux (root=, init=, rootflags=, nomodeset) : panique du noyau, écran noir ou disque introuvable.",
            "The kernel reads these parameters before anything else. A wrong one (root=, init=, rootflags=, nomodeset): kernel panic, black screen or missing disk.",
            "Au menu de démarrage, touche e pour modifier la ligne et retirer le paramètre, puis reconstruis l’image.",
            "In the boot menu, press e to edit the line and remove the parameter, then rebuild the image.",
        ),
        "splash" => (
            Low,
            "Un thème Plymouth cassé peut cacher les messages de démarrage.",
            "A broken Plymouth theme can hide the boot messages.",
            "Échap pendant l’animation affiche les messages.",
            "Esc during the animation shows the messages.",
        ),
        // ── Kernel ──
        "kernel" => (
            High,
            "Un noyau incompatible avec un pilote (NVIDIA, VirtualBox) ou trop ancien pour le matériel : écran noir, pas de Wi-Fi, ou pas de démarrage.",
            "A kernel that does not fit a driver (NVIDIA, VirtualBox) or is too old for the hardware: black screen, no Wi-Fi, or no boot.",
            "Teste en VM d’abord. Le noyau de la distribution (« default ») ou LTS est le choix le plus sûr.",
            "Test in a VM first. The distribution kernel (“default”) or LTS is the safest choice.",
        ),
        "sched" => (
            Low,
            "Réglages de réactivité : une mauvaise valeur rend le système un peu moins fluide, rarement plus.",
            "Responsiveness settings: a bad value makes the system a bit less smooth, rarely more.",
            "Remets « par défaut du noyau ».",
            "Go back to “kernel default”.",
        ),
        "memory" => (
            Medium,
            "Gestion de la mémoire : un réglage extrême peut faire « ramer » le système sous charge ou faire tuer des programmes quand la RAM est pleine.",
            "Memory management: an extreme value can make the system crawl under load or get programs killed when RAM is full.",
            "Remets « par défaut du noyau » ; installé : supprime la ligne dans /etc/sysctl.d/99-linux-factory.conf.",
            "Go back to “kernel default”; installed: delete the line in /etc/sysctl.d/99-linux-factory.conf.",
        ),
        "netstack" => (
            Low,
            "Pile réseau du noyau : une valeur inadaptée réduit le débit ; le routage transforme la machine en passerelle.",
            "Kernel network stack: a poor value lowers throughput; forwarding turns the machine into a gateway.",
            "Remets « par défaut du noyau ».",
            "Go back to “kernel default”.",
        ),
        "modules" => (
            High,
            "Bloquer un pilote de stockage ou d’USB (nvme, ahci, sd_mod, xhci_hcd, usb_storage) : le disque n’est plus trouvé, arrêt au démarrage. Bloquer le pilote graphique : écran noir.",
            "Blocking a storage or USB driver (nvme, ahci, sd_mod, xhci_hcd, usb_storage): the disk is no longer found, boot stops. Blocking the graphics driver: black screen.",
            "Au menu de démarrage, touche e et retire module_blacklist=… ; puis retire le module de la liste et reconstruis.",
            "In the boot menu, press e and remove module_blacklist=…; then remove the module from the list and rebuild.",
        ),
        "sysctl" => (
            Medium,
            "Paramètres du noyau à chaud : une clé inconnue est ignorée, mais certaines valeurs coupent le réseau ou bloquent des programmes (débogueurs, conteneurs).",
            "Live kernel settings: an unknown key is ignored, but some values cut the network or block programs (debuggers, containers).",
            "Retire la ligne ; installé : sudo sysctl -w clé=valeur pour tester, puis édite /etc/sysctl.d/99-linux-factory.conf.",
            "Remove the line; installed: sudo sysctl -w key=value to test, then edit /etc/sysctl.d/99-linux-factory.conf.",
        ),
        "lsm" => (
            High,
            "Contrôle d’accès et verrouillage du noyau : des applications ou des pilotes non signés (NVIDIA, VirtualBox) peuvent être refusés ; couper les protections CPU expose la mémoire.",
            "Access control and kernel lockdown: applications or unsigned drivers (NVIDIA, VirtualBox) can be refused; turning CPU protections off exposes memory.",
            "Remets « par défaut » ; au menu de démarrage, touche e pour retirer lockdown= ou mitigations=.",
            "Go back to “default”; in the boot menu, press e to remove lockdown= or mitigations=.",
        ),
        // ── Services ──
        "init" => (
            High,
            "systemd est le processus n°1 : masquer ou désactiver un service vital (journald, dbus, logind, udev) empêche la session graphique ou le démarrage.",
            "systemd is process #1: masking or disabling a vital service (journald, dbus, logind, udev) stops the graphical session or the boot.",
            "Au menu de démarrage, touche e et ajoute systemd.unit=rescue.target, puis systemctl unmask le service.",
            "In the boot menu, press e and add systemd.unit=rescue.target, then systemctl unmask the service.",
        ),
        "network" => (
            Medium,
            "Sans gestionnaire réseau : aucune connexion. networkd n’a pas d’applet graphique pour le Wi-Fi.",
            "Without a network manager: no connection. networkd has no graphical Wi-Fi applet.",
            "Garde NetworkManager pour un PC de bureau ou un portable.",
            "Keep NetworkManager for a desktop or a laptop.",
        ),
        "firewall" => (
            Medium,
            "Un pare-feu trop strict bloque SSH, le partage ou les jeux en réseau ; sans pare-feu, tout port ouvert est exposé.",
            "A firewall that is too strict blocks SSH, sharing or online games; without one, every open port is exposed.",
            "Ouvre seulement les ports utiles (Sécurité › ports entrants).",
            "Open only the ports you need (Security › incoming ports).",
        ),
        "dns" | "time" | "journal" | "audio" | "oomd" => (
            Low,
            "Un service système : une mauvaise valeur gêne une fonction, sans empêcher le démarrage.",
            "A system service: a bad value hinders one feature without stopping the boot.",
            "Remets la valeur par défaut et reconstruis.",
            "Restore the default and rebuild.",
        ),
        // ── Users ──
        "users" => (
            Medium,
            "Sans utilisateur administrateur ni mot de passe, impossible de gérer le système après l’installation.",
            "Without an administrator user or password, you cannot manage the system after installing.",
            "Garde au moins un utilisateur dans le groupe wheel/sudo, avec un mot de passe.",
            "Keep at least one user in the wheel/sudo group, with a password.",
        ),
        "privilege" => (
            Medium,
            "sudo, doas ou run0 donnent les droits root : mal choisi, plus personne ne peut administrer.",
            "sudo, doas or run0 grant root: a bad choice can leave nobody able to administer.",
            "sudo est le plus compatible.",
            "sudo is the most compatible.",
        ),
        "security-profile" => (
            Low,
            "Les profils durcis peuvent gêner certains logiciels (débogueurs, anti-triche, jeux).",
            "Hardened profiles can hinder some software (debuggers, anti-cheat, games).",
            "Repasse en profil standard.",
            "Switch back to the standard profile.",
        ),
        // ── Session ──
        "display-manager" | "compositor" => (
            Medium,
            "Si la session graphique ne démarre pas : écran noir avec un curseur, ou retour à l’écran de connexion.",
            "If the graphical session does not start: black screen with a cursor, or back to the login screen.",
            "Ctrl+Alt+F2 ouvre une console texte pour corriger.",
            "Ctrl+Alt+F2 opens a text console to fix it.",
        ),
        _ => (
            Safe,
            "Composant de surface : un changement se voit tout de suite et se défait facilement.",
            "Surface component: a change shows at once and is easy to undo.",
            "Annule (Ctrl+Z) ou remets la valeur précédente.",
            "Undo (Ctrl+Z) or restore the previous value.",
        ),
    };
    Risk { level, breaks: i(bf, be), recover: i(rf, re) }
}

/// Quick options of a component (by node id), with their current values.
pub fn knobs(node: &str, r: &Recipe, catalog: &Catalog) -> Vec<Knob> {
    use Level::*;
    let cur = serde_json::to_value(r).unwrap_or(Value::Null);
    let def = serde_json::to_value(Recipe::default()).unwrap_or(Value::Null);
    let k = K { r, cur, def };
    let d = r.base.distro;
    let info = catalog.distro(d);
    let kernel_default = || unset("par défaut du noyau", "kernel default");
    match node {
        "kernel" => {
            let mut flavors = vec![];
            for f in Kernel::ALL {
                if *f != Kernel::Default && !info.kernels.contains_key(f.as_str()) {
                    continue;
                }
                flavors.push(match f {
                    Kernel::Default => c("default", "celui de la distribution", "the distribution’s"),
                    Kernel::Lts => c("lts", "LTS (support long)", "LTS (long-term)"),
                    Kernel::Zen => c("zen", "zen (bureau, jeux)", "zen (desktop, games)").risk(
                        Low,
                        "Noyau optimisé pour le bureau : un peu moins testé que celui de la distribution.",
                        "Desktop-tuned kernel: a bit less tested than the distribution’s.",
                    ),
                    Kernel::Lowlatency => c("lowlatency", "faible latence (audio)", "low latency (audio)").risk(
                        Low,
                        "Plus réactif mais un peu moins de débit.",
                        "More responsive but slightly less throughput.",
                    ),
                    Kernel::Hardened => c("hardened", "durci", "hardened").risk(
                        Medium,
                        "Désactive des fonctions (espaces de noms non privilégiés, hibernation…) : Flatpak, certains navigateurs et jeux peuvent ne plus fonctionner.",
                        "Disables features (unprivileged namespaces, hibernation…): Flatpak, some browsers and games may stop working.",
                    ),
                });
            }
            vec![
                with(
                    k.key("base.kernel", "choice", i("Variante", "Flavor"), i("Le paquet du noyau installé.", "The installed kernel package."), flavors),
                    Medium,
                    "Un autre noyau peut ne pas convenir à un pilote propriétaire.",
                    "Another kernel may not suit a proprietary driver.",
                ),
                k.cmdline(
                    "panic",
                    i("Après une panique", "After a panic"),
                    i("Que faire si le noyau plante.", "What to do when the kernel crashes."),
                    vec![
                        unset("rester figé (affiche l’erreur)", "freeze (shows the error)"),
                        c("10", "redémarrer après 10 s", "reboot after 10 s"),
                    ],
                ),
            ]
        }
        "sched" => vec![
            k.cmdline(
                "preempt",
                i("Préemption", "Preemption"),
                i(
                    "Quand le noyau interrompt une tâche pour une autre. Ignoré si le noyau ne le permet pas (PREEMPT_DYNAMIC).",
                    "When the kernel interrupts a task for another. Ignored if the kernel cannot (PREEMPT_DYNAMIC).",
                ),
                vec![
                    kernel_default(),
                    c("full", "complète (bureau, jeux)", "full (desktop, games)"),
                    c("voluntary", "volontaire (équilibré)", "voluntary (balanced)"),
                    c("none", "aucune (serveur, débit max)", "none (server, max throughput)").risk(
                        Low,
                        "Le bureau peut saccader pendant une grosse tâche.",
                        "The desktop can stutter during a heavy task.",
                    ),
                ],
            ),
            k.sysctl(
                "kernel.sched_autogroup_enabled",
                i("Groupes automatiques", "Autogroup"),
                i(
                    "Regroupe les tâches par session : le bureau reste fluide pendant une compilation.",
                    "Groups tasks per session: the desktop stays smooth during a build.",
                ),
                vec![kernel_default(), c("1", "activés", "on"), c("0", "désactivés", "off")],
            ),
            k.cmdline(
                "nowatchdog",
                i("Chiens de garde", "Watchdogs"),
                i("Détectent un noyau bloqué.", "Detect a hung kernel."),
                vec![
                    unset("activés", "on"),
                    c("on", "désactivés (moins d’interruptions)", "off (fewer interrupts)").risk(
                        Low,
                        "Un blocage complet du noyau ne sera plus détecté ni signalé.",
                        "A complete kernel hang will no longer be detected or reported.",
                    ),
                ],
            ),
        ],
        "memory" => vec![
            k.sysctl(
                "vm.swappiness",
                i("Swappiness", "Swappiness"),
                i(
                    "Tendance à déplacer la mémoire vers le swap. Avec zram, une valeur haute est conseillée.",
                    "How eagerly memory goes to swap. With zram, a high value is advised.",
                ),
                vec![
                    kernel_default(),
                    c("10", "10 (garder en RAM)", "10 (keep in RAM)"),
                    c("60", "60 (valeur du noyau)", "60 (kernel value)"),
                    c("100", "100", "100"),
                    c("180", "180 (conseillé avec zram)", "180 (advised with zram)"),
                ],
            ),
            k.cmdline(
                "transparent_hugepage",
                i("Pages géantes", "Huge pages"),
                i("Grandes pages mémoire transparentes (THP).", "Transparent huge pages (THP)."),
                vec![
                    kernel_default(),
                    c("madvise", "sur demande (madvise)", "on request (madvise)"),
                    c("never", "jamais", "never"),
                    c("always", "toujours", "always").risk(
                        Low,
                        "Plus de mémoire utilisée et des pics de latence possibles.",
                        "More memory used and possible latency spikes.",
                    ),
                ],
            ),
            k.cmdline(
                "zswap.enabled",
                i("zswap", "zswap"),
                i(
                    "Cache compressé devant le swap. Désactivé automatiquement avec zram.",
                    "Compressed cache in front of swap. Turned off automatically with zram.",
                ),
                vec![
                    unset("automatique", "automatic"),
                    c("0", "désactivé", "off"),
                    if r.disk.swap == Swap::Zram {
                        c("1", "activé", "on").risk(
                            Low,
                            "Avec zram, la mémoire serait compressée deux fois : plus de travail pour rien.",
                            "With zram, memory would be compressed twice: extra work for nothing.",
                        )
                    } else {
                        c("1", "activé", "on")
                    },
                ],
            ),
            k.sysctl(
                "vm.max_map_count",
                i("Zones mémoire max", "Max memory maps"),
                i("Certains jeux récents (Steam, Proton) en demandent plus.", "Some recent games (Steam, Proton) need more."),
                vec![kernel_default(), c("1048576", "1048576 (jeux)", "1048576 (games)")],
            ),
        ],
        "netstack" => vec![
            k.sysctl(
                "net.ipv4.tcp_congestion_control",
                i("Contrôle de congestion TCP", "TCP congestion control"),
                i("Algorithme qui règle le débit des connexions.", "Algorithm that paces connections."),
                vec![
                    kernel_default(),
                    c("cubic", "CUBIC (classique)", "CUBIC (classic)"),
                    c("bbr", "BBR (meilleur sur Internet)", "BBR (better on the Internet)"),
                ],
            ),
            k.sysctl(
                "net.core.default_qdisc",
                i("File d’attente", "Queueing"),
                i("Gestion des paquets en attente d’envoi (fq va avec BBR).", "How queued packets are sent (fq pairs with BBR)."),
                vec![kernel_default(), c("fq_codel", "fq_codel", "fq_codel"), c("fq", "fq", "fq"), c("cake", "cake", "cake")],
            ),
            k.sysctl(
                "net.ipv4.ip_forward",
                i("Routage IPv4", "IPv4 forwarding"),
                i("Transmettre les paquets entre interfaces (passerelle, VPN).", "Forward packets between interfaces (gateway, VPN)."),
                vec![
                    unset("non (par défaut)", "no (default)"),
                    c("1", "oui", "yes").risk(
                        Medium,
                        "La machine relaie le trafic des autres : à n’activer que pour une passerelle ou un VPN.",
                        "The machine relays other people’s traffic: only for a gateway or a VPN.",
                    ),
                ],
            ),
        ],
        "modules" => {
            let block = |m: &str, fr: &str, en: &str, help: (&str, &str), off: (Level, &str, &str)| {
                k.member(
                    "system.kernel.blacklist",
                    m,
                    i(fr, en),
                    i(help.0, help.1),
                    c("true", "bloqué", "blocked").risk(off.0, off.1, off.2),
                    c("false", "chargé si besoin", "loaded when needed"),
                )
            };
            vec![
                block(
                    "pcspkr",
                    "Bip du haut-parleur interne",
                    "Internal speaker beep",
                    ("pcspkr : le bip du PC.", "pcspkr: the PC beep."),
                    (Safe, "", ""),
                ),
                block(
                    "uvcvideo",
                    "Webcam",
                    "Webcam",
                    ("uvcvideo : les webcams USB et intégrées.", "uvcvideo: USB and built-in webcams."),
                    (Low, "La webcam ne fonctionnera plus.", "The webcam will no longer work."),
                ),
                block(
                    "btusb",
                    "Bluetooth",
                    "Bluetooth",
                    ("btusb : la plupart des adaptateurs Bluetooth.", "btusb: most Bluetooth adapters."),
                    (Low, "Plus de Bluetooth (souris, casques, manettes).", "No more Bluetooth (mice, headsets, gamepads)."),
                ),
                block(
                    "nouveau",
                    "Pilote libre NVIDIA",
                    "Open NVIDIA driver",
                    ("nouveau : à bloquer avec le pilote propriétaire NVIDIA.", "nouveau: block it with the proprietary NVIDIA driver."),
                    (
                        if r.system.graphics.drivers.contains(&GpuDriver::Nvidia) { Safe } else { Medium },
                        "Sans le pilote propriétaire, une carte NVIDIA n’aura plus qu’un affichage de base.",
                        "Without the proprietary driver, an NVIDIA card falls back to basic display.",
                    ),
                ),
            ]
        }
        "sysctl" => vec![
            with(
                k.key(
                    "security.kernel_hardening",
                    "bool",
                    i("Durcissement du noyau", "Kernel hardening"),
                    i("Cache les adresses du noyau, limite ptrace et BPF, filtre le réseau.", "Hides kernel addresses, limits ptrace and BPF, filters the network."),
                    vec![
                        c("true", "activé", "on"),
                        c("false", "désactivé", "off").risk(
                            Low,
                            "Moins de protections contre les fuites d’informations du noyau.",
                            "Fewer protections against kernel information leaks.",
                        ),
                    ],
                ),
                Low,
                "",
                "",
            ),
            k.sysctl(
                "kernel.sysrq",
                i("Touches magiques SysRq", "Magic SysRq keys"),
                i("Alt+SysRq+… pour reprendre la main sur un système bloqué.", "Alt+SysRq+… to recover a frozen system."),
                vec![
                    kernel_default(),
                    c("176", "secours : synchro, lecture seule, redémarrage", "rescue: sync, read-only, reboot"),
                    c("0", "désactivées", "off"),
                    c("1", "toutes", "all").risk(
                        Low,
                        "Quiconque a le clavier peut tuer des processus ou redémarrer la machine.",
                        "Anyone at the keyboard can kill processes or reboot the machine.",
                    ),
                ],
            ),
        ],
        "lsm" => {
            let mut v = vec![];
            if d != Distro::Fedora {
                v.push(k.key(
                    "security.apparmor",
                    "bool",
                    i("AppArmor", "AppArmor"),
                    i("Confine les applications selon des profils.", "Confines applications with profiles."),
                    vec![
                        c("true", "activé", "on"),
                        c("false", "désactivé", "off").risk(Low, "Les applications ne sont plus confinées.", "Applications are no longer confined."),
                    ],
                ));
            }
            v.push(k.cmdline(
                "mitigations",
                i("Protections CPU", "CPU mitigations"),
                i("Contre Spectre, Meltdown et les failles du processeur.", "Against Spectre, Meltdown and processor flaws."),
                vec![
                    unset("automatiques (conseillé)", "automatic (advised)"),
                    c("auto,nosmt", "maximales (coupe l’hyper-threading)", "maximum (turns hyper-threading off)").risk(
                        Medium,
                        "Désactive l’hyper-threading sur les processeurs vulnérables : jusqu’à moitié moins de cœurs logiques.",
                        "Turns hyper-threading off on vulnerable processors: up to half as many logical cores.",
                    ),
                    c("off", "désactivées", "off").risk(
                        High,
                        "Supprime les protections contre Spectre, Meltdown et autres : un programme ou une page web malveillante peut lire la mémoire des autres programmes (mots de passe, clés). Gain : quelques % de performance.",
                        "Removes the protections against Spectre, Meltdown and others: a malicious program or web page can read other programs’ memory (passwords, keys). Gain: a few % of performance.",
                    ),
                ],
            ));
            v.push(k.cmdline(
                "lockdown",
                i("Verrouillage du noyau", "Kernel lockdown"),
                i("Empêche même root de modifier le noyau en marche.", "Stops even root from changing the running kernel."),
                vec![
                    unset("désactivé", "off"),
                    c("integrity", "intégrité", "integrity").risk(
                        High,
                        "Refuse les modules non signés : le pilote NVIDIA, VirtualBox et les modules DKMS ne se chargent plus ; l’hibernation est coupée.",
                        "Refuses unsigned modules: the NVIDIA driver, VirtualBox and DKMS modules no longer load; hibernation is off.",
                    ),
                    c("confidentiality", "confidentialité", "confidentiality").risk(
                        High,
                        "Comme « intégrité », et bloque aussi l’accès à la mémoire du noyau (outils de traçage, débogage BPF).",
                        "Like “integrity”, and also blocks access to kernel memory (tracing tools, BPF debugging).",
                    ),
                ],
            ));
            v
        }
        "uefi" => vec![k.key(
            "disk.secure_boot",
            "bool",
            i("Secure Boot", "Secure Boot"),
            i("Démarrage vérifié par signature.", "Signature-verified boot."),
            vec![
                c("true", "activé", "on").risk(
                    High,
                    "Signée avec TES clés : le PC doit les enrôler une fois (mode Setup), ce qui remplace les clés du constructeur. Sur certains portables, des cartes (GPU) signées par Microsoft ne démarrent plus ; une mise à jour du noyau faite sur la machine n’est pas signée.",
                    "Signed with YOUR keys: the PC must enroll them once (Setup Mode), which replaces the maker's keys. On some laptops, cards (GPUs) signed by Microsoft stop working; a kernel update made on the machine is not signed.",
                ),
                c("false", "désactivé", "off"),
            ],
        )],
        "bootloader" => vec![
            k.key(
                "disk.bootloader",
                "choice",
                i("Chargeur", "Bootloader"),
                i("Le programme qui affiche le menu et lance le noyau.", "The program that shows the menu and starts the kernel."),
                vec![
                    c("systemd-boot", "systemd-boot (conseillé)", "systemd-boot (advised)"),
                    c("grub", "GRUB", "GRUB"),
                    c("limine", "Limine", "Limine").risk(
                        Medium,
                        "Pas encore géré : systemd-boot sera utilisé à la place.",
                        "Not supported yet: systemd-boot is used instead.",
                    ),
                ],
            ),
            with(
                k.num("system.boot.timeout", i("Délai du menu (s)", "Menu timeout (s)"), i("0 = menu caché.", "0 = hidden menu."), 0, 30),
                Low,
                "À 0, le menu est caché : pour choisir l’entrée de secours, maintiens Espace (systemd-boot) ou Maj (GRUB) au démarrage.",
                "At 0 the menu is hidden: to pick the fallback entry, hold Space (systemd-boot) or Shift (GRUB) while booting.",
            ),
        ],
        "initramfs" => {
            let native = default_initramfs(d);
            let mut choices = vec![c(
                "auto",
                &format!("auto ({}, conseillé)", native.as_str()),
                &format!("auto ({}, advised)", native.as_str()),
            )];
            for f in Initramfs::ALL.iter().filter(|f| **f != Initramfs::Auto) {
                if catalog.app(f.as_str()).is_none_or(|a| !a.source(d).is_available()) {
                    continue;
                }
                let ch = c(f.as_str(), f.as_str(), f.as_str());
                choices.push(if *f == native {
                    ch
                } else {
                    ch.risk(
                        Medium,
                        "Pas le générateur habituel de cette distribution : moins testé. S’il oublie un pilote (disque, chiffrement), le démarrage s’arrête dans un shell de secours.",
                        "Not this distribution’s usual generator: less tested. If it misses a driver (disk, encryption), boot stops in a rescue shell.",
                    )
                });
            }
            vec![k.key(
                "system.kernel.initramfs",
                "choice",
                i("Générateur", "Generator"),
                i("Construit le mini-système qui monte le disque au démarrage.", "Builds the small system that mounts the disk at boot."),
                choices,
            )]
        }
        "cmdline" => vec![
            k.key(
                "appearance.boot.quiet",
                "bool",
                i("Démarrage silencieux", "Quiet boot"),
                i("Cache les messages du noyau.", "Hides kernel messages."),
                on_off(),
            ),
            k.cmdline(
                "loglevel",
                i("Niveau des messages", "Message level"),
                i("Ce que le noyau affiche à l’écran.", "What the kernel prints on screen."),
                vec![
                    kernel_default(),
                    c("3", "erreurs", "errors"),
                    c("4", "avertissements", "warnings"),
                    c("7", "tout (débogage)", "everything (debug)"),
                ],
            ),
            k.cmdline(
                "nomodeset",
                i("Mode graphique de secours", "Fallback graphics"),
                i("Désactive les pilotes graphiques modernes, pour dépanner un écran noir.", "Turns modern graphics drivers off, to fix a black screen."),
                vec![
                    unset("non", "no"),
                    c("on", "oui (nomodeset)", "yes (nomodeset)").risk(
                        High,
                        "Sans pilote graphique moderne, Hyprland et les bureaux Wayland ne démarrent pas, et l’affichage est très lent. À utiliser seulement au menu de démarrage, pour dépanner.",
                        "Without a modern graphics driver, Hyprland and Wayland desktops do not start, and display is very slow. Only use it from the boot menu, to troubleshoot.",
                    ),
                ],
            ),
        ],
        "splash" => vec![k.key(
            "appearance.boot.plymouth",
            "bool",
            i("Animation Plymouth", "Plymouth animation"),
            i("Écran animé pendant le démarrage.", "Animated screen while booting."),
            on_off(),
        )],
        "disk" => vec![
            with(
                k.num("disk.size_gb", i("Taille de l’image (Go)", "Image size (GB)"), i("Le disque ou la clé cible doit être au moins aussi grand.", "The target disk or stick must be at least as large."), 8, 512),
                Low,
                "Une image plus grande qu’une clé ne peut pas y être écrite.",
                "An image larger than a stick cannot be written to it.",
            ),
            with(
                k.num("disk.esp_size_mb", i("Partition EFI (Mio)", "EFI partition (MiB)"), i("Contient le chargeur et les noyaux.", "Holds the bootloader and kernels."), 256, 4096),
                Medium,
                "Trop petite (moins de 512 Mio), les mises à jour du noyau échouent faute de place ; elle ne s’agrandit pas après coup.",
                "Too small (under 512 MiB), kernel updates fail for lack of space; it does not grow afterwards.",
            ),
            with(
                k.key(
                    "disk.home_partition",
                    "bool",
                    i("/home séparé", "Separate /home"),
                    i("Les données des utilisateurs sur leur propre partition.", "User data on its own partition."),
                    on_off(),
                ),
                Low,
                "Taille fixe : / ou /home peut se remplir alors que l’autre a encore de la place.",
                "Fixed size: / or /home can fill up while the other still has room.",
            ),
        ],
        "filesystem" => vec![k.key(
            "disk.filesystem",
            "choice",
            i("Système de fichiers", "File system"),
            i("Format de la partition racine.", "Format of the root partition."),
            vec![
                c("btrfs", "Btrfs (instantanés, compression)", "Btrfs (snapshots, compression)"),
                c("ext4", "ext4 (classique)", "ext4 (classic)"),
                c("xfs", "XFS", "XFS").risk(
                    Low,
                    "XFS ne peut pas rétrécir, et pas d’instantanés.",
                    "XFS cannot shrink, and no snapshots.",
                ),
            ],
        )],
        "encryption" => vec![k.key(
            "disk.encryption",
            "bool",
            i("Chiffrement LUKS", "LUKS encryption"),
            i("Chiffre le disque avec une phrase de passe.", "Encrypts the disk with a passphrase."),
            vec![
                c("true", "activé", "on").risk(
                    Medium,
                    "LUKS2 : la phrase de passe est demandée à chaque démarrage. Perdue, les données le sont aussi. Demande systemd-boot.",
                    "LUKS2: the passphrase is asked at every boot. Lose it and the data is lost too. Needs systemd-boot.",
                ),
                c("false", "désactivé", "off"),
            ],
        )],
        "swap" => vec![
            k.key(
                "disk.swap",
                "choice",
                i("Type", "Type"),
                i("Où va la mémoire quand la RAM est pleine.", "Where memory goes when RAM is full."),
                vec![
                    c("zram", "zram (compressé en RAM)", "zram (compressed in RAM)"),
                    c("file", "fichier", "file"),
                    c("partition", "partition", "partition").risk(
                        Low,
                        "Taille fixe, difficile à changer après l’installation.",
                        "Fixed size, hard to change after installing.",
                    ),
                    c("none", "aucun", "none").risk(
                        Medium,
                        "Quand la RAM est pleine, le noyau tue des programmes sans prévenir.",
                        "When RAM is full, the kernel kills programs without warning.",
                    ),
                ],
            ),
            k.num("disk.swap_size_gb", i("Taille (Go)", "Size (GB)"), i("Pour un fichier ou une partition.", "For a file or a partition."), 1, 64),
        ],
        "snapshots" => vec![k.key(
            "disk.snapshots",
            "bool",
            i("Instantanés (snapper)", "Snapshots (snapper)"),
            i("Revenir en arrière après une mise à jour (Btrfs).", "Roll back after an update (Btrfs)."),
            on_off(),
        )],
        "cpu" => vec![
            k.key(
                "base.arch",
                "choice",
                i("Architecture", "Architecture"),
                i("Le jeu d’instructions du processeur.", "The processor’s instruction set."),
                vec![
                    c("x86_64", "x86_64 (PC Intel, AMD)", "x86_64 (Intel, AMD PCs)"),
                    c("aarch64", "aarch64 (ARM)", "aarch64 (ARM)").risk(
                        High,
                        "L’image ne démarre que sur une machine ARM avec UEFI (serveur, PC portable ARM, VM), pas sur un PC Intel ou AMD. Arch Linux n’a pas de version ARM.",
                        "The image only starts on an ARM machine with UEFI (server, ARM laptop, VM), not on an Intel or AMD PC. Arch Linux has no ARM build.",
                    ),
                ],
            ),
            k.key(
                "base.microcode",
                "bool",
                i("Microcode", "Microcode"),
                i("Correctifs du fabricant chargés au démarrage.", "Vendor fixes loaded at boot."),
                vec![
                    c("true", "inclus", "included"),
                    c("false", "absent", "missing").risk(
                        Medium,
                        "Les correctifs AMD/Intel (bugs, failles) ne sont pas chargés : plantages et failles possibles.",
                        "AMD/Intel fixes (bugs, flaws) are not loaded: crashes and flaws possible.",
                    ),
                ],
            ),
        ],
        "gpu" => {
            let gpu = |id: &str, fr: &str, en: &str, help: (&str, &str), on: Choice, off_why: (Level, &str, &str)| {
                k.member(
                    "system.graphics.drivers",
                    id,
                    i(fr, en),
                    i(help.0, help.1),
                    on,
                    c("false", "non inclus", "not included").risk(off_why.0, off_why.1, off_why.2),
                )
            };
            let incl = || c("true", "inclus", "included");
            vec![
                gpu("amd", "AMD", "AMD", ("Radeon (pilote libre amdgpu, Mesa).", "Radeon (open amdgpu driver, Mesa)."), incl(), (
                    Medium,
                    "Une carte AMD n’aura qu’un affichage de base, sans accélération.",
                    "An AMD card gets basic display only, without acceleration.",
                )),
                gpu("intel", "Intel", "Intel", ("Graphique intégré Intel (Mesa).", "Intel integrated graphics (Mesa)."), incl(), (
                    Medium,
                    "Un graphique Intel n’aura qu’un affichage de base, sans accélération.",
                    "Intel graphics get basic display only, without acceleration.",
                )),
                gpu(
                    "nvidia",
                    "NVIDIA",
                    "NVIDIA",
                    ("Pilote propriétaire NVIDIA.", "Proprietary NVIDIA driver."),
                    c("true", "inclus", "included").risk(
                        High,
                        "Pilote propriétaire, parfois compilé au premier démarrage (DKMS) : s’il échoue, ou avec Secure Boot, écran noir. Un noyau trop récent peut le casser.",
                        "Proprietary driver, sometimes built on first boot (DKMS): if it fails, or with Secure Boot, black screen. A kernel that is too new can break it.",
                    ),
                    (Safe, "", ""),
                ),
                gpu("vm", "Machines virtuelles", "Virtual machines", ("virtio-gpu, QXL, VMware.", "virtio-gpu, QXL, VMware."), incl(), (
                    Medium,
                    "Le test en VM n’aura plus d’accélération graphique.",
                    "VM testing loses graphics acceleration.",
                )),
            ]
        }
        "firmware" => vec![k.key(
            "system.package_manager.nonfree",
            "bool",
            i("Micrologiciels non libres", "Non-free firmware"),
            i("Wi-Fi, Bluetooth et GPU récents.", "Recent Wi-Fi, Bluetooth and GPUs."),
            vec![
                c("true", "inclus", "included"),
                c("false", "exclus", "excluded").risk(
                    if d == Distro::Arch { Low } else { Medium },
                    "Beaucoup de cartes Wi-Fi et graphiques ne fonctionneront pas sans eux.",
                    "Many Wi-Fi and graphics cards will not work without them.",
                ),
            ],
        )],
        "network" => vec![k.key(
            "system.network.manager",
            "choice",
            i("Gestionnaire", "Manager"),
            i("Qui configure les connexions.", "What sets up connections."),
            vec![
                c("networkmanager", "NetworkManager (conseillé)", "NetworkManager (advised)"),
                c("networkd", "systemd-networkd", "systemd-networkd").risk(
                    Low,
                    "Pas d’applet graphique : le Wi-Fi se règle en ligne de commande.",
                    "No graphical applet: Wi-Fi is set up from the command line.",
                ),
                c("none", "aucun", "none").risk(Medium, "Aucune connexion réseau.", "No network connection."),
            ],
        )],
        "oomd" => vec![k.key(
            "system.oomd",
            "bool",
            i("systemd-oomd", "systemd-oomd"),
            i("Arrête un programme qui emballe la mémoire avant le gel.", "Stops a runaway program before the system freezes."),
            on_off(),
        )],
        "privilege" => vec![k.key(
            "system.privilege",
            "choice",
            i("Outil", "Tool"),
            i("Comment un administrateur devient root.", "How an administrator becomes root."),
            vec![
                c("sudo", "sudo (conseillé)", "sudo (advised)"),
                c("doas", "doas", "doas").risk(Low, "Certains scripts supposent sudo.", "Some scripts assume sudo."),
                c("run0", "run0 (systemd)", "run0 (systemd)").risk(
                    Low,
                    "Récent (systemd 256+) : certains scripts supposent sudo.",
                    "Recent (systemd 256+): some scripts assume sudo.",
                ),
            ],
        )],
        _ => vec![],
    }
}

/// Warning for a recipe key changed with `lf set`, when changing it is risky.
pub fn key_warning(key: &str, value: &str) -> Option<(Level, I18n)> {
    let r = Recipe::default();
    let cat = Catalog::get();
    let nodes = [
        "kernel",
        "sched",
        "memory",
        "netstack",
        "modules",
        "sysctl",
        "lsm",
        "uefi",
        "bootloader",
        "initramfs",
        "cmdline",
        "splash",
        "disk",
        "filesystem",
        "encryption",
        "swap",
        "snapshots",
        "cpu",
        "gpu",
        "firmware",
        "network",
        "oomd",
        "privilege",
    ];
    let mut worst: Option<(Level, I18n)> = None;
    for n in nodes {
        for k in knobs(n, &r, cat) {
            let v = match k.kind {
                "key" if k.target == key => value.to_string(),
                "cmdline" if key == "system.kernel.cmdline" => {
                    let toks: Vec<String> = value.split(',').map(|s| s.trim().to_string()).collect();
                    cmdline_value(&toks, &k.target)
                }
                "sysctl" if key == format!("system.kernel.sysctl.{}", k.target) => value.to_string(),
                "member" if key == k.target => value.split(',').any(|s| s.trim() == k.item).to_string(),
                _ => continue,
            };
            if v.is_empty() && k.kind != "key" {
                continue;
            }
            let (level, why) = k.risk_of(&v);
            if level >= Level::Medium && !why.fr.is_empty() && worst.as_ref().is_none_or(|w| level > w.0) {
                worst = Some((level, why.clone()));
            }
        }
    }
    worst
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cmdline_values() {
        let c: Vec<String> = ["quiet", "mitigations=auto,nosmt", "nomodeset"].map(String::from).to_vec();
        assert_eq!(cmdline_value(&c, "mitigations"), "auto,nosmt");
        assert_eq!(cmdline_value(&c, "nomodeset"), "on");
        assert_eq!(cmdline_value(&c, "lockdown"), "");
        // `preempt` must not match `preempt_foo=`.
        assert_eq!(cmdline_value(&["preempt_x=1".to_string()], "preempt"), "");
    }

    #[test]
    fn knobs_read_the_recipe() {
        let cat = Catalog::get();
        let mut r = Recipe::from_theme("catppuccin");
        r.system.kernel.cmdline.push("mitigations=off".into());
        r.system.kernel.sysctl.insert("vm.swappiness".into(), "180".into());
        let lsm = knobs("lsm", &r, cat);
        let m = lsm.iter().find(|k| k.target == "mitigations").unwrap();
        assert_eq!(m.value, "off");
        assert_eq!(m.risk_of("off").0, Level::High);
        assert_eq!(m.risk_of("").0, Level::Safe);
        let mem = knobs("memory", &r, cat);
        assert_eq!(mem.iter().find(|k| k.target == "vm.swappiness").unwrap().value, "180");
        let fs = knobs("filesystem", &r, cat);
        assert_eq!(fs[0].value, r.disk.filesystem.as_str());
        let gpu = knobs("gpu", &r, cat);
        assert_eq!(gpu.iter().find(|k| k.item == "vm").unwrap().value, "true");
        assert_eq!(gpu.iter().find(|k| k.item == "nvidia").unwrap().risk_of("true").0, Level::High);
        // Every knob of every distro has a current value among its choices (or is free).
        for d in Distro::ALL {
            let mut r = r.clone();
            r.base.distro = *d;
            for n in ["kernel", "initramfs", "bootloader", "cpu", "swap"] {
                for k in knobs(n, &r, cat) {
                    if k.ty == "choice" && k.kind == "key" {
                        assert!(k.choices.iter().any(|c| c.value == k.value), "{d} {n} {} = {}", k.id, k.value);
                    }
                }
            }
        }
        assert!(risk("cpu").level == Level::Critical && risk("look").level == Level::Safe);
    }

    #[test]
    fn set_warnings() {
        assert_eq!(key_warning("base.arch", "aarch64").unwrap().0, Level::High);
        assert!(key_warning("base.arch", "x86_64").is_none());
        assert_eq!(key_warning("system.kernel.cmdline", "quiet,mitigations=off").unwrap().0, Level::High);
        assert!(key_warning("system.kernel.cmdline", "quiet").is_none());
        assert_eq!(key_warning("system.graphics.drivers", "amd,nvidia").unwrap().0, Level::High);
    }
}
