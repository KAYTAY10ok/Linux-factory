# Linux Factory

**Construis ta propre distribution Linux, visuellement.** · *Build your own Linux, visually.* — [English below](#english)

Linux Factory est un constructeur de systèmes Linux : tu pars d'une distribution existante (Arch, Debian, Ubuntu, Fedora), tu la personnalises « jusqu'à la moelle » — bureau, barre, widgets, animations, couleurs, outils, sécurité, disque — puis Linux Factory produit une **image disque amorçable** que tu testes tout de suite dans une machine virtuelle.

Deux façons de l'utiliser, qui produisent exactement le même résultat :

- **l'éditeur visuel** (Windows, macOS, Linux) : un « Photoshop du système d'exploitation », avec un aperçu en direct du bureau, du glisser-déposer pour les widgets, la barre, le dock et les fenêtres de démarrage ;
- **la ligne de commande `lf`** : un assistant interactif pas à pas, ou un mode script pour tout automatiser.

![Éditeur Linux Factory — thème « Verre façon macOS »](docs/screenshots/editor-glass.jpg)

| ![Thème Crimson](docs/screenshots/editor-crimson.jpg) | ![Thème Monochrome Hacker](docs/screenshots/editor-mono.jpg) |
| --- | --- |

## Ce que tu peux personnaliser

| Domaine | Options |
| --- | --- |
| **Base** | Arch (rolling), Debian 12/13/sid, Ubuntu 24.04/26.04, Fedora 43/44/45/rawhide · noyau (LTS, durci, zen…) · langue, clavier, fuseau · utilisateurs |
| **Bureau** | Hyprland (mosaïque animée), écran de connexion, terminal (kitty, alacritty, foot, wezterm), shell (zsh, fish, bash) + Starship, lanceur, notifications, verrouillage, mise en veille, raccourcis |
| **Apparence** | 9 thèmes inspirés des « rices » populaires · fond d'écran (9 originaux ou ton image) · **palette générée depuis le fond d'écran** (style pywal) · coins ronds ou carrés, bordures en dégradé, flou, ombres, opacité, espaces · animations (douces, vives, rebond, glissement…) · polices, icônes, curseur · fastfetch (logo, image, styles) · Plymouth |
| **Barre** | Waybar (léger) ou Quickshell (riche) · 21 modules à glisser-déposer · styles pastilles, pleine, flottante, minimale |
| **Widgets** | horloge, météo, musique (MPRIS), moniteur système, calendrier, visualiseur audio (cava), notes, citation, image — placés à la souris (Quickshell) |
| **Dock** | façon macOS, icônes réordonnables |
| **Scène de démarrage** | les fenêtres ouvertes à la connexion (fastfetch, btop, cava, cmatrix, horloge, nvim…), en mosaïque ou flottantes, par espace de travail |
| **Logiciels** | ~100 applications et 25 packs : web, dev (Python, web, systèmes, Java, conteneurs), **cybersécurité** (reconnaissance, web, mots de passe, Wi-Fi, rétro-ingénierie, forensique, offensif, défense), multimédia, création, jeux, bureautique, IA locale… Chaque outil est installé depuis la **meilleure source** de la distribution : paquet natif, backports, Flatpak, pipx, AUR, COPR ou script officiel |
| **Sécurité** | profils standard / renforcé / paranoïaque / sur mesure · pare-feu (nftables, ufw, firewalld) · **DNS chiffré** (Cloudflare, Quad9, AdGuard, Mullvad, NextDNS… en DoT ou DoH) · DNSSEC · AppArmor · fail2ban · MAC aléatoire · noyau durci · USBGuard · Firejail · WireGuard · Tor · SSH durci |
| **Disque** | Btrfs + instantanés snapper, ext4, XFS · chiffrement LUKS · systemd-boot ou GRUB · zram |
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
lf validate red.lf.toml
lf build red.lf.toml
lf run red.lf.toml
```

Autres commandes : `lf list themes|distros|packs|apps|wallpapers`, `lf packages <recette>` (paquets résolus), `lf render` (projet mkosi seul), `lf palette <fond>`, `lf images`, `lf serve`, `lf gui`. Aide complète : `lf --help`.

### Avec l'éditeur visuel

`lf gui` (ou l'application *Linux Factory*). Choisis un thème, puis affine chaque section ; l'aperçu se met à jour en direct, le panneau **Code** montre les fichiers générés et **Vérifications** signale ce qui ne marchera pas sur la distribution choisie. **Construire** lance la construction et **Démarrer la VM** l'ouvre dans QEMU.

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
- ✅ Éditeur visuel : aperçu en direct, glisser-déposer, annuler/rétablir, code généré, construction
- 🔜 Sorties ISO live, clé USB et installateur guidé (partitions, réseau, utilisateur)
- 🔜 Architecture ARM (aarch64)
- 🔜 Galerie communautaire de thèmes et import de dotfiles existants

## Licence

[GPL-3.0-or-later](LICENSE). Les fonds d'écran fournis sont des créations originales sous CC0.

---

<a id="english"></a>

## English

Linux Factory builds customized Linux systems. Start from an existing distribution (Arch, Debian, Ubuntu, Fedora), customize it down to the bone — desktop, bar, widgets, animations, colors, tools, security, disk — and get a **bootable disk image** you can test right away in a virtual machine.

Two front ends, same result:

- **the visual editor** (Windows, macOS, Linux): a "Photoshop for your OS" with a live desktop preview and drag and drop for widgets, bar modules, dock apps and startup windows;
- **the `lf` command line**: an interactive step-by-step wizard, or a script mode for automation.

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
