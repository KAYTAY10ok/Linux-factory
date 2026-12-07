# Linux Factory

**Construis ta propre distribution Linux, visuellement.** · *Build your own Linux, visually.* — [English below](#english)

Linux Factory est un constructeur de systèmes Linux : tu pars d'une distribution existante (Arch, Debian, Ubuntu, Fedora) et tu modèles **toute son architecture** — partitions, démarrage, initramfs, noyau, modules, services systemd, réseau, audio, pilotes, sécurité, utilisateurs — puis le bureau « jusqu'à la moelle » : barre, widgets, animations, couleurs, outils. Linux Factory produit ensuite une **image disque amorçable** que tu testes tout de suite dans une machine virtuelle.

Deux façons de l'utiliser, qui produisent exactement le même résultat :

- **l'éditeur visuel** (Windows, macOS, Linux) : un atelier entre l'éditeur de code et la suite créative. Le système y apparaît en **schéma d'architecture** couche par couche (matériel → démarrage → noyau → services → session → applications), le bureau en **aperçu en direct** avec calques et glisser-déposer, la recette et chaque fichier généré en **code**, et un **terminal intégré** exécute les commandes `lf` ;
- **la ligne de commande `lf`** : un assistant interactif pas à pas, ou un mode script pour tout automatiser.

Chaque changement fait à la souris s'affiche dans le terminal sous forme de commande `lf set …` : tout ce qui se fait graphiquement se fait aussi en ligne de commande.

![Atelier Linux Factory — l'architecture du système, couche par couche](docs/screenshots/workbench-architecture.jpg)

| ![Bureau en direct, calques et apparence](docs/screenshots/workbench-desktop.jpg) | ![Fichiers générés, terminal lf et noyau](docs/screenshots/workbench-code.jpg) |
| --- | --- |

## Ce que tu peux personnaliser

| Domaine | Options |
| --- | --- |
| **Base** | Arch (rolling), Debian 12/13/sid, Ubuntu 24.04/26.04, Fedora 43/44/45/rawhide · langue, clavier, fuseau · utilisateurs |
| **Architecture** | **démarrage** : systemd-boot ou GRUB, délai du menu, Secure Boot, initramfs (mkinitcpio, dracut, booster, initramfs-tools), ligne de commande du noyau, Plymouth · **noyau** : variante (LTS, durci, zen…), modules chargés ou bloqués, sysctl · **services** : chaque unit systemd activée, désactivée ou masquée, journal, NTP, systemd-oomd, variables d'environnement · **réseau** : NetworkManager ou systemd-networkd, wpa_supplicant ou iwd, IPv6, `/etc/hosts` · **audio** : PipeWire (basse latence) ou PulseAudio, Bluetooth · **matériel** : pilotes AMD, Intel, NVIDIA, VM, microcode, firmware non libre · **accès** : sudo, doas ou run0 · **paquets** : téléchargements parallèles, dépôts non libres, multilib, assistant AUR |
| **Bureau** | Hyprland (mosaïque animée), écran de connexion, terminal (kitty, alacritty, foot, wezterm), shell (zsh, fish, bash) + Starship, lanceur, notifications, verrouillage, mise en veille, raccourcis |
| **Apparence** | 9 thèmes inspirés des « rices » populaires · fond d'écran (9 originaux ou ton image) · **palette générée depuis le fond d'écran** (style pywal) · coins ronds ou carrés, bordures en dégradé, flou, ombres, opacité, espaces · animations (douces, vives, rebond, glissement…) · polices, icônes, curseur · fastfetch (logo, image, styles) · Plymouth |
| **Barre** | Waybar (léger) ou Quickshell (riche) · 21 modules à glisser-déposer · styles pastilles, pleine, flottante, minimale |
| **Widgets** | horloge, météo, musique (MPRIS), moniteur système, calendrier, visualiseur audio (cava), notes, citation, image — placés à la souris (Quickshell) |
| **Dock** | façon macOS, icônes réordonnables |
| **Scène de démarrage** | les fenêtres ouvertes à la connexion (fastfetch, btop, cava, cmatrix, horloge, nvim…), en mosaïque ou flottantes, par espace de travail |
| **Logiciels** | ~100 applications et 25 packs : web, dev (Python, web, systèmes, Java, conteneurs), **cybersécurité** (reconnaissance, web, mots de passe, Wi-Fi, rétro-ingénierie, forensique, offensif, défense), multimédia, création, jeux, bureautique, IA locale… Chaque outil est installé depuis la **meilleure source** de la distribution : paquet natif, backports, Flatpak, pipx, AUR, COPR ou script officiel |
| **Sécurité** | profils standard / renforcé / paranoïaque / sur mesure · pare-feu (nftables, ufw, firewalld) · **DNS chiffré** (Cloudflare, Quad9, AdGuard, Mullvad, NextDNS… en DoT ou DoH) · DNSSEC · AppArmor · fail2ban · MAC aléatoire · noyau durci · USBGuard · Firejail · WireGuard · Tor · SSH durci |
| **Disque** | table GPT : partition EFI, racine, swap et `/home` séparés · Btrfs (sous-volumes, instantanés snapper), ext4, XFS · options de montage · chiffrement LUKS2 · swap zram, fichier ou partition |
| **Sortie** | image VM (qcow2, raw, vmdk, vdi) — ISO, clé USB et installateur arrivent ensuite |

Les outils de cybersécurité viennent des dépôts de chaque distribution, de pipx ou de conteneurs (Exegol) : **pas de mélange avec les dépôts Kali**, qui casse les systèmes.

## Démarrage rapide

### Prérequis

- Pour **construire** une image : [Docker Desktop](https://www.docker.com/products/docker-desktop/) (Windows, macOS, Linux) **ou** [mkosi](https://github.com/systemd/mkosi) ≥ 25 (Linux).
- Pour **tester** en VM : [QEMU](https://www.qemu.org/) avec le firmware UEFI (Linux : `qemu` + `ovmf`/`edk2` ; macOS : `brew install qemu` ; Windows : installeur de qemu.org).
- `lf doctor` vérifie tout ça pour toi.

### Compiler depuis les sources

```sh
# Moteur + ligne de commande (Rust ≥ 1.92)
cargo build --release            # → target/release/lf

# Éditeur visuel (Node ≥ 20)
cd app && npm install
npm run tauri build              # application de bureau (Windows, macOS, Linux)
npm run build                    # ou seulement la version web, servie par `lf gui`
```

Sous Linux, l'application de bureau demande les bibliothèques WebKitGTK (voir les [prérequis Tauri](https://v2.tauri.app/start/prerequisites/)).

### Avec l'assistant

```sh
lf wizard                        # questions pas à pas (mode rapide ou complet)
lf build mon-os.lf.toml --run    # construit l'image puis la démarre en VM
```

### En mode script

```sh
lf init --theme crimson --distro arch --pack cyber-recon --pack dev-base \
        --security hardened --dns cloudflare --user alice -o red.lf.toml
lf set red.lf.toml appearance.windows.rounding=0 bar.position=bottom packages.packs+=gaming
lf set red.lf.toml system.network.manager=networkd system.kernel.cmdline+=nowatchdog \
                   system.kernel.sysctl.vm.swappiness=10 disk.home_partition=true
lf stack red.lf.toml             # l'architecture obtenue, couche par couche (-v : paquets, units, fichiers)
lf validate red.lf.toml
lf build red.lf.toml
lf run red.lf.toml
```

`lf init` accepte aussi les choix d'architecture : `--kernel lts --initramfs dracut --bootloader grub --network networkd --wifi iwd --audio pipewire --gpu nvidia --privilege doas --swap partition --size 64 --home-partition 40 --kernel-param nowatchdog --module i2c-dev`. L'assistant (`lf wizard`, mode complet) pose les mêmes questions.

Autres commandes : `lf get <recette> [clé]`, `lf list themes|distros|packs|apps|wallpapers|options`, `lf packages <recette>` (paquets résolus), `lf render` (projet mkosi seul), `lf palette <fond>`, `lf images`, `lf serve`, `lf gui`. Aide complète : `lf --help`.

### Avec l'éditeur visuel

`lf gui` (ou l'application *Linux Factory*) ouvre l'atelier :

- à gauche, l'**explorateur** du système (chaque section et chaque composant), les **calques** du bureau, la **bibliothèque** (thèmes, fonds d'écran, widgets, modules de barre), les **paquets** résolus et les **fichiers générés** ;
- au centre, des onglets : **Architecture** (le schéma du système, clique un bloc pour voir ses clés, paquets, units et fichiers), **Bureau** (aperçu en direct, glisser-déposer), la **recette** TOML modifiable et n'importe quel fichier généré ;
- à droite, l'**inspecteur** avec les propriétés de la section choisie ;
- en bas, **Problèmes** (ce qui ne marchera pas sur la distribution choisie), **Sortie** (journal de construction) et **Terminal** (`set`, `get`, `stack`, `validate`, `packages`, `cat`, `build`… avec complétion et historique).

`Ctrl+Shift+P` ouvre la palette de commandes, `F5` construit l'image, `F6` démarre la VM.

## Comment ça marche

```
recette (.lf.toml) → validation → résolution des paquets → génération → construction → VM
```

1. Une **recette** TOML décrit tout le système (voir [docs/recipe.md](docs/recipe.md)). L'éditeur et le CLI ne font que la modifier.
2. Le **catalogue** traduit chaque application en paquets pour chaque distribution, avec repli automatique (Flatpak, pipx…).
3. Les **générateurs** écrivent un projet [mkosi](https://github.com/systemd/mkosi) complet : configuration Hyprland, Waybar ou Quickshell (QML), terminal, shell, fastfetch, btop, cava, Starship, GTK, pare-feu, DNS, sysctl, utilisateurs, services, partitions…
4. **mkosi** construit l'image, nativement sous Linux ou dans un conteneur Docker/Podman (Windows, macOS).
5. Au **premier démarrage**, un service installe ce qui demande Internet (Flatpak, pipx, AUR, COPR, scripts officiels) puis s'efface.

Les mots de passe sont chiffrés (SHA-512 crypt) avant d'être écrits : jamais en clair, ni dans les recettes ni dans l'image. Détails : [docs/architecture.md](docs/architecture.md).

## État du projet

- ✅ Moteur, catalogue, 9 thèmes, générateurs, validation bilingue
- ✅ CLI : assistant, mode script, construction, VM, serveur local
- ✅ Architecture complète du système modifiable (démarrage, noyau, services, réseau, audio, pilotes, partitions) — graphiquement et en ligne de commande
- ✅ Éditeur visuel : atelier avec schéma d'architecture, aperçu en direct, calques, terminal `lf`, recette TOML, palette de commandes, annuler/rétablir
- 🔜 Sorties ISO live, clé USB et installateur guidé (partitions, réseau, utilisateur)
- 🔜 Architecture ARM (aarch64)
- 🔜 Galerie communautaire de thèmes et import de dotfiles existants

## Licence

[GPL-3.0-or-later](LICENSE). Les fonds d'écran fournis sont des créations originales sous CC0.

---

<a id="english"></a>

## English

Linux Factory builds customized Linux systems. Start from an existing distribution (Arch, Debian, Ubuntu, Fedora), shape its **whole architecture** — partitions, boot loader, initramfs, kernel, modules, sysctl, systemd units, network stack, audio, drivers, privilege escalation — then the desktop down to the bone, and get a **bootable disk image** you can test right away in a virtual machine.

Two front ends, same result:

- **the visual editor** (Windows, macOS, Linux): a workbench between a code editor and a creative suite — a layered **architecture diagram** of the system, a live desktop with layers and drag and drop, the recipe and every generated file as code, and a built-in terminal running `lf` commands; every mouse change is echoed there as an `lf set` line;
- **the `lf` command line**: an interactive step-by-step wizard, or a script mode for automation (`lf set`, `lf get`, `lf stack`…).

**Highlights:** Hyprland with Waybar or Quickshell, 9 themes inspired by popular rices, palette generated from the wallpaper (pywal style), round or square corners, gradient borders, blur and animations, desktop widgets, macOS-like dock, startup scene (fastfetch, btop, cava…), ~100 apps in 25 packs including cybersecurity (from distro repos, pipx or containers — never Kali repos), security profiles with firewall, encrypted DNS (Cloudflare, Quad9… over DoT/DoH), hardening, Btrfs snapshots, LUKS.

**Quick start:**

```sh
cargo build --release && cd app && npm install && npm run build && cd ..
lf doctor                       # checks Docker/mkosi and QEMU
lf wizard                       # interactive (English with --lang en)
lf build my-os.lf.toml --run    # build the image and boot it in QEMU
lf gui                          # visual editor
```

Building needs Docker Desktop (any OS) or mkosi ≥ 25 (Linux); testing needs QEMU with UEFI firmware. See [docs/recipe.md](docs/recipe.md) for the recipe format and [docs/architecture.md](docs/architecture.md) for internals.

**Roadmap:** live ISO, USB and guided installer outputs, ARM, community theme gallery and dotfiles import.

License: [GPL-3.0-or-later](LICENSE). Bundled wallpapers are original works released under CC0.
