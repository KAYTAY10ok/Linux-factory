<p align="center">
  <img src="app/src-tauri/icons/128x128@2x.png" width="112" alt="">
</p>

<h1 align="center">Linux Factory</h1>

<p align="center">
  <b>Construis ta propre distribution Linux, visuellement.</b><br>
  <i>Build your own Linux, visually.</i>
</p>

<p align="center">
  <a href="https://github.com/KAYTAY10ok/Linux-factory/releases/latest"><img alt="Version" src="https://img.shields.io/github/v/release/KAYTAY10ok/Linux-factory?label=version&color=5e6ad2&labelColor=1c1d29"></a>
  <a href="https://github.com/KAYTAY10ok/Linux-factory/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/KAYTAY10ok/Linux-factory/actions/workflows/ci.yml/badge.svg"></a>
  <a href="https://github.com/KAYTAY10ok/Linux-factory/actions/workflows/image.yml"><img alt="Images" src="https://github.com/KAYTAY10ok/Linux-factory/actions/workflows/image.yml/badge.svg"></a>
  <a href="LICENSE"><img alt="Licence GPL-3.0" src="https://img.shields.io/badge/licence-GPL--3.0-5e6ad2?labelColor=1c1d29"></a>
</p>

<p align="center">
  <a href="#télécharger">Télécharger</a> ·
  <a href="#démarrage-rapide">Démarrage rapide</a> ·
  <a href="docs/recipe.md">Recette</a> ·
  <a href="docs/architecture.md">Architecture</a> ·
  <a href="CHANGELOG.md">Versions</a> ·
  <a href="#english">English</a>
</p>

Linux Factory est un constructeur de systèmes Linux : tu pars d'une distribution existante (Arch, Debian, Ubuntu, Fedora) et tu modèles **toute son architecture** — partitions, démarrage, initramfs, noyau, modules, services systemd, réseau, audio, pilotes, sécurité, utilisateurs — puis le bureau « jusqu'à la moelle » : barre, widgets, animations, couleurs, outils. Linux Factory produit ensuite une **image pour machine virtuelle**, une **ISO live** avec son installeur ou une **clé USB amorçable**, ou installe le système sur un **autre disque de ton PC**. Tu testes le résultat tout de suite dans une VM.

Deux façons de l'utiliser, qui produisent exactement le même résultat :

- **l'éditeur visuel** (Windows, macOS, Linux) : un atelier entre l'éditeur de code et la suite créative. Le système y apparaît couche par couche, des applications jusqu'au noyau et à la frontière du matériel, en **schéma** (mode utilisateur / mode noyau), en **pile 3D** ou en **liste**, avec le **risque** de chaque composant, le bureau en **aperçu en direct** avec calques et glisser-déposer, la recette et chaque fichier généré en **code**, et un **terminal intégré** exécute les commandes `lf` ;
- **la ligne de commande `lf`** : un assistant interactif pas à pas, ou un mode script pour tout automatiser.

Chaque changement fait à la souris s'affiche dans le terminal sous forme de commande `lf set …` : tout ce qui se fait graphiquement se fait aussi en ligne de commande.

![Atelier Linux Factory — le système couche par couche jusqu'au noyau, avec les options rapides et les risques](docs/screenshots/workbench-architecture.jpg)

| ![Valeur à risque élevé : confirmation avec l'explication et la commande lf set](docs/screenshots/workbench-risk.jpg) | ![Sortie ISO live + installeur, couche de démarrage verrouillée](docs/screenshots/workbench-export.jpg) |
| --- | --- |
| ![Bureau en direct, calques et apparence](docs/screenshots/workbench-desktop.jpg) | ![Fichiers générés, terminal lf et noyau](docs/screenshots/workbench-code.jpg) |

## Télécharger

Prends la dernière version sur la page des [versions](https://github.com/KAYTAY10ok/Linux-factory/releases/latest) :

| Système | Application de bureau | Ligne de commande `lf` |
| --- | --- | --- |
| **Windows** 10 et 11 (x64) | `…_x64-setup.exe` ou `.msi` | `lf-…-windows-x86_64.zip` |
| **macOS** 11 et plus (Apple Silicon et Intel) | `…_universal.dmg` | `lf-…-macos-arm64.tar.gz` ou `lf-…-macos-x86_64.tar.gz` |
| **Linux** x86_64 | `.deb`, `.rpm` ou `.AppImage` | `lf-…-linux-x86_64.tar.gz` |
| **Linux** ARM64 | `.deb` ou `.rpm` | `lf-…-linux-aarch64.tar.gz` |

L'archive `lf` contient aussi l'éditeur web : `lf gui` l'ouvre dans ton navigateur. Les applications ne sont pas encore signées : la [note de version](CHANGELOG.md) explique comment les ouvrir sous macOS et Windows.

## Ce que tu peux personnaliser

| Domaine | Options |
| --- | --- |
| **Base** | Arch (rolling), Debian 12/13/sid, Ubuntu 24.04/26.04, Fedora 43/44/45/rawhide · processeur x86_64 ou **ARM (aarch64)** (Debian, Ubuntu, Fedora) · langue, clavier, fuseau · utilisateurs · **tes dotfiles** importés depuis ton dossier personnel |
| **Architecture** | **démarrage** : systemd-boot ou GRUB, délai du menu, Secure Boot, initramfs (mkinitcpio, dracut, booster, initramfs-tools), ligne de commande du noyau, Plymouth · **noyau** : variante (LTS, durci, zen…), modules chargés ou bloqués, sysctl · **services** : chaque unit systemd activée, désactivée ou masquée, journal, NTP, systemd-oomd, variables d'environnement · **réseau** : NetworkManager ou systemd-networkd, wpa_supplicant ou iwd, IPv6, `/etc/hosts` · **audio** : PipeWire (basse latence) ou PulseAudio, Bluetooth · **matériel** : pilotes AMD, Intel, NVIDIA, VM, microcode, firmware non libre · **accès** : sudo, doas ou run0 · **paquets** : téléchargements parallèles, dépôts non libres, multilib, assistant AUR |
| **Bureau** | Hyprland (mosaïque animée), écran de connexion, terminal (kitty, alacritty, foot, wezterm), shell (zsh, fish, bash) + Starship, lanceur, notifications, verrouillage, mise en veille, raccourcis |
| **Apparence** | 9 thèmes inspirés des « rices » populaires · **galerie communautaire** et tes propres thèmes (enregistrer ton look, le partager, l'importer) · fond d'écran (9 originaux ou ton image) · **palette générée depuis le fond d'écran** (style pywal) · coins ronds ou carrés, bordures en dégradé, flou, ombres, opacité, espaces · animations (douces, vives, rebond, glissement…) · polices, icônes, curseur · fastfetch (logo, image, styles) · Plymouth |
| **Barre** | Waybar (léger) ou Quickshell (riche) · 21 modules à glisser-déposer · styles pastilles, pleine, flottante, minimale |
| **Widgets** | horloge, météo, musique (MPRIS), moniteur système, calendrier, visualiseur audio (cava), notes, citation, image — placés à la souris (Quickshell) |
| **Dock** | façon macOS, icônes réordonnables |
| **Scène de démarrage** | les fenêtres ouvertes à la connexion (fastfetch, btop, cava, cmatrix, horloge, nvim…), en mosaïque ou flottantes, par espace de travail |
| **Logiciels** | ~100 applications et 25 packs : web, dev (Python, web, systèmes, Java, conteneurs), **cybersécurité** (reconnaissance, web, mots de passe, Wi-Fi, rétro-ingénierie, forensique, offensif, défense), multimédia, création, jeux, bureautique, IA locale… Chaque outil est installé depuis la **meilleure source** de la distribution : paquet natif, backports, Flatpak, pipx, AUR, COPR ou script officiel |
| **Sécurité** | profils standard / renforcé / paranoïaque / sur mesure · pare-feu (nftables, ufw, firewalld) · **DNS chiffré** (Cloudflare, Quad9, AdGuard, Mullvad, NextDNS… en DoT ou DoH) · DNSSEC · AppArmor · fail2ban · MAC aléatoire · noyau durci · USBGuard · Firejail · WireGuard · Tor · SSH durci |
| **Disque** | table GPT : partition EFI, racine, swap et `/home` séparés · Btrfs (sous-volumes, instantanés snapper), ext4, XFS · options de montage · **chiffrement LUKS2** · **Secure Boot** signé avec tes propres clés · swap zram, fichier ou partition |
| **Sortie** | **image VM** (qcow2, raw, vmdk, vdi) · **ISO live hybride UEFI** (DVD, clé USB, Ventoy, VM) avec entrée « en mémoire », mode graphique de secours et **installeur** `lf-install` (choix du disque, nom de machine, mot de passe, fuseau, Wi-Fi) · **clé USB** persistante (le système complet, qui s'agrandit au premier démarrage) ou live, écrite par Linux Factory avec garde-fous · **installation sur un autre disque de ce PC**, avec son entrée de démarrage UEFI |

### Jusqu'au noyau, avec les risques affichés

L'onglet **Architecture** montre le système en couches, de la surface jusqu'à la frontière du matériel. On y voit l'espace utilisateur (applications, session, comptes, services), la ligne des **appels système**, puis l'espace noyau. Ce dernier est découpé en sous-systèmes : image du noyau, ordonnanceur, mémoire virtuelle, pile réseau, pilotes, sysctl et sécurité (LSM, verrouillage, protections CPU). Viennent ensuite la chaîne de démarrage (UEFI → chargeur → initramfs → ligne de commande), le disque et le matériel, jusqu'au micrologiciel, que Linux Factory ne modifie jamais.

- Trois vues : le **Schéma** (le mode utilisateur au-dessus du mode noyau, avec ce qui les relie : Wayland, D-Bus, PAM, appels système, VFS, pilotes), la **Pile 3D** (une dalle isométrique par couche, un cube par composant, et les chemins du démarrage, de l'affichage et du réseau qui les traversent) et la **Liste**.
- Chaque composant a un **niveau de risque**, de « sans risque » à « critique ». Il indique **ce qui peut casser** et **comment s'en sortir**.
- Chaque composant a aussi des **options rapides** qui se règlent directement dans le schéma : préemption, swappiness, pages géantes, zswap, BBR, protections CPU, `lockdown`, pilotes bloqués, initramfs, chargeur, système de fichiers, architecture…
- Les couches basses (noyau, démarrage, disque, matériel) sont **verrouillées**. Il faut lire l'avertissement pour les déverrouiller.
- Une valeur à **risque élevé ou critique** demande toujours une confirmation, avec son explication et la commande `lf set` équivalente.
- Le CLI affiche les mêmes avertissements : `lf stack -v`, et `lf set` sur une clé risquée.

Les outils de cybersécurité viennent des dépôts de chaque distribution, de pipx ou de conteneurs (Exegol) : **pas de mélange avec les dépôts Kali**, qui casse les systèmes.

## Démarrage rapide

### Prérequis

- Pour **construire** une image : [Docker Desktop](https://www.docker.com/products/docker-desktop/) (Windows, macOS, Linux) **ou** [mkosi](https://github.com/systemd/mkosi) ≥ 27 (Linux).
- Pour construire une image **ARM** depuis un PC x86_64 (ou l'inverse) : l'émulation QEMU `qemu-user-static`. Une machine ARM construit ses images sans émulation.
- Pour **tester** en VM : [QEMU](https://www.qemu.org/) avec le firmware UEFI (Linux : `qemu` + `ovmf`/`edk2` ; macOS : `brew install qemu` ; Windows : installeur de qemu.org).
- Pour une **ISO** construite nativement sous Linux : `xorriso`, `mtools`, `dosfstools` et `zstd`. Le conteneur Docker de Linux Factory les contient déjà.
- `lf doctor` vérifie tout ça pour toi.

### Compiler depuis les sources

Inutile si tu as [téléchargé](#télécharger) une version.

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

# ISO live + installeur, testée en VM (avec un disque vierge pour essayer l'installeur)
lf build red.lf.toml --target iso --run
# Clé USB : liste les clés (le disque système et les disques internes sont refusés), puis écrit
lf usb list
lf usb write red.lf.toml /dev/sdb          # demande de retaper « sdb » avant d'effacer la clé
# Installer sur un autre disque de ce PC (jamais celui du système en marche)
lf install red.lf.toml                      # liste les disques utilisables
lf install red.lf.toml /dev/nvme1n1 --boot-entry next

# Thèmes : galerie de la communauté, ton look enregistré et partagé
lf gallery                                  # thèmes de la communauté
lf gallery install aurora-violet
lf gallery export red.lf.toml --name "Mon look" -o .   # mon-look.toml, à partager
lf gallery import https://exemple.org/theme.toml
# Dotfiles : la configuration de tes applications, copiée dans chaque nouveau compte
lf dotfiles scan
lf dotfiles import red.lf.toml kitty nvim waybar

# ARM (aarch64)
lf init --distro fedora --arch aarch64 -o arm.lf.toml

# Recettes JSON : partielles (les clés absentes gardent leur valeur par défaut), fichier ou adresse https://
lf import mon-os.json --theme glass-mac     # → mon-os.lf.toml, vérifiée
lf export red.lf.toml --format json -o red.lf.json
lf build red.lf.json                        # le JSON marche partout où marche le TOML
```

Une recette JSON qui nomme le schéma (`"$schema": ".../docs/recipe.schema.json"`, aussi `lf schema`) est complétée et vérifiée par les éditeurs de code ; voir [le format JSON](docs/recipe.md#json) et [`examples/quick-start.lf.json`](examples/quick-start.lf.json).

`lf init --target iso|usb|install --usb-mode persistent|live --no-installer` choisit la sortie, `--arch aarch64` le processeur. `lf init` accepte aussi les choix d'architecture : `--kernel lts --initramfs dracut --bootloader grub --network networkd --wifi iwd --audio pipewire --gpu nvidia --privilege doas --swap partition --size 64 --home-partition 40 --kernel-param nowatchdog --module i2c-dev`. L'assistant (`lf wizard`, mode complet) pose les mêmes questions.

Autres commandes : `lf get <recette> [clé]`, `lf list themes|distros|packs|apps|wallpapers|options`, `lf packages <recette>` (paquets résolus), `lf render` (projet mkosi seul), `lf palette <fond>`, `lf images`, `lf serve`, `lf gui`. Aide complète : `lf --help`.

### Avec l'éditeur visuel

`lf gui` (ou l'application *Linux Factory*) ouvre l'atelier :

- à gauche, l'**explorateur** du système (chaque section et chaque composant), les **calques** du bureau, la **bibliothèque** (thèmes, fonds d'écran, widgets, modules de barre), les **paquets** résolus et les **fichiers générés** ;
- au centre, des onglets : **Architecture** (le système jusqu'au noyau, en **Schéma**, en **Pile 3D** ou en **Liste** : clique un composant pour voir ses risques, ses options rapides, ses clés, paquets, units et fichiers), **Bureau** (aperçu en direct, glisser-déposer), la **recette** TOML modifiable et n'importe quel fichier généré ;
- à droite, l'**inspecteur** avec les propriétés de la section choisie ;
- en bas, **Problèmes** (ce qui ne marchera pas sur la distribution choisie), **Sortie** (journal de construction) et **Terminal** (`set`, `get`, `stack`, `validate`, `packages`, `cat`, `build`… avec complétion et historique).

`Ctrl+Shift+P` ouvre la palette de commandes, `F5` construit l'image, `F6` démarre la VM. Le panneau **Sortie : VM, ISO, USB** choisit la cible, règle l'ISO et l'installeur, et ouvre la fenêtre **Écrire sur une clé USB**. Celle-ci ne propose que les clés amovibles, explique chaque refus, demande de retaper le nom de la clé et affiche la progression. **Installer sur ce PC…** fait de même avec les disques internes : le disque du système en marche est toujours refusé, et une image faite pour un autre processeur aussi.

La **bibliothèque** ouvre la **galerie de thèmes** (appliquer ou ajouter un thème de la communauté, enregistrer ton look, importer un fichier ou une adresse) et l'**import de dotfiles**. Un thème partagé est vérifié à l'import : il ne peut lancer que des applications du catalogue et ne lit aucun fichier de ton ordinateur.

## Comment ça marche

```
recette (.lf.toml) → validation → résolution des paquets → génération → construction → VM, ISO ou clé USB
```

1. Une **recette** TOML décrit tout le système (voir [docs/recipe.md](docs/recipe.md)). L'éditeur et le CLI ne font que la modifier.
2. Le **catalogue** traduit chaque application en paquets pour chaque distribution, avec repli automatique (Flatpak, pipx…).
3. Les **générateurs** écrivent un projet [mkosi](https://github.com/systemd/mkosi) complet : configuration Hyprland, Waybar ou Quickshell (QML), terminal, shell, fastfetch, btop, cava, Starship, GTK, pare-feu, DNS, sysctl, utilisateurs, services, partitions…
4. **mkosi** construit l'image, nativement sous Linux ou dans un conteneur Docker/Podman (Windows, macOS).
5. Pour une **ISO**, mkosi produit aussi un squashfs du système et un initramfs dracut `dmsquash-live`. Un script assemble ensuite une ISO hybride (El Torito UEFI + GPT) qui démarre avec systemd-boot. Si l'installeur est inclus, l'image disque compressée l'accompagne : `lf-install` la copie sur le disque choisi, puis agrandit la dernière partition.
6. Au **premier démarrage**, un service installe ce qui demande Internet (Flatpak, pipx, AUR, COPR, scripts officiels) puis s'efface. Sur une clé persistante, il agrandit d'abord la partition pour occuper toute la clé.

Les mots de passe sont chiffrés (SHA-512 crypt) avant d'être écrits : jamais en clair, ni dans les recettes ni dans l'image. Détails : [docs/architecture.md](docs/architecture.md).

## État du projet

- ✅ Moteur, catalogue, 9 thèmes, générateurs, validation bilingue
- ✅ CLI : assistant, mode script, construction, VM, serveur local
- ✅ Architecture complète du système modifiable (démarrage, noyau, services, réseau, audio, pilotes, partitions) — graphiquement et en ligne de commande
- ✅ Éditeur visuel : atelier avec l'architecture en schéma, pile 3D ou liste, aperçu en direct, calques, terminal `lf`, recette TOML, palette de commandes, annuler/rétablir
- ✅ Schéma jusqu'au noyau, niveaux de risque, couches basses verrouillées, confirmation des valeurs risquées
- ✅ ISO live + installeur, clé USB (écriture sous Linux, macOS, Windows). La CI GitHub Actions construit de vraies images avec mkosi pour chaque distribution, démarre l'ISO dans une VM UEFI, installe le système sur un disque vierge avec `lf-install`, puis démarre le système installé (onglet *Actions*, workflow *Image*).
- ✅ Chiffrement LUKS2 : image VM ou clé chiffrée à la construction, disque chiffré par l'installeur ; déverrouillé au démarrage par systemd-cryptsetup
- ✅ Secure Boot signé avec tes propres clés (créées une fois, enrôlées par systemd-boot)
- ✅ Installer directement sur un autre disque de ce PC, depuis l'éditeur ou `lf install`, avec entrée de démarrage UEFI (prochain démarrage seulement, ou en premier)
- ✅ Architecture ARM (aarch64) pour Debian, Ubuntu et Fedora, VM ARM comprise (Arch Linux n'existe qu'en x86_64)
- ✅ Galerie communautaire de thèmes ([gallery/](gallery/)), thèmes personnels, import de dotfiles existants
- ✅ Version 0.1.0 : application de bureau et `lf` pour Windows, macOS et Linux (x86_64 et ARM64), construits par la CI à chaque version ([journal des versions](CHANGELOG.md))

À venir : applications signées (macOS, Windows), essais sur du vrai matériel (clé USB, second disque, Raspberry Pi en UEFI), double démarrage dans l'installeur.

## Licence

[GPL-3.0-or-later](LICENSE). Les fonds d'écran fournis sont des créations originales sous CC0.

---

<a id="english"></a>

## English

Linux Factory builds customized Linux systems. Start from an existing distribution (Arch, Debian, Ubuntu, Fedora), shape its **whole architecture** — partitions, boot loader, initramfs, kernel, modules, sysctl, systemd units, network stack, audio, drivers, privilege escalation — then the desktop down to the bone, and get a **VM image**, a **live ISO** with an installer, or a **bootable USB stick**, tested right away in a virtual machine.

Two front ends, same result:

- **the visual editor** (Windows, macOS, Linux): a workbench between a code editor and a creative suite — a layered **architecture diagram** of the system down to the kernel and the hardware boundary (as a user mode / kernel mode diagram, an isometric 3D stack or a list), with the **risk** of every component, inline quick options, low layers locked until you read the warning, and a confirmation for every risky value, a live desktop with layers and drag and drop, the recipe and every generated file as code, and a built-in terminal running `lf` commands; every mouse change is echoed there as an `lf set` line;
- **the `lf` command line**: an interactive step-by-step wizard, or a script mode for automation (`lf set`, `lf get`, `lf stack`…).

**Highlights:** Hyprland with Waybar or Quickshell, 9 themes inspired by popular rices, palette generated from the wallpaper (pywal style), round or square corners, gradient borders, blur and animations, desktop widgets, macOS-like dock, startup scene (fastfetch, btop, cava…), ~100 apps in 25 packs including cybersecurity (from distro repos, pipx or containers — never Kali repos), security profiles with firewall, encrypted DNS (Cloudflare, Quad9… over DoT/DoH), hardening, Btrfs snapshots, LUKS.

**Download:** grab the desktop app (`.exe`/`.msi`, universal `.dmg`, `.deb`/`.rpm`/`.AppImage`) or the `lf` command line (Windows, macOS, Linux x86_64 and ARM64; its archive includes the web editor for `lf gui`) from the [latest release](https://github.com/KAYTAY10ok/Linux-factory/releases/latest). The apps are not signed yet: see the [release notes](CHANGELOG.md) to open them on macOS and Windows.

**Quick start** (from source; skip the first line with a release):

```sh
cargo build --release && cd app && npm install && npm run build && cd ..
lf doctor                       # checks Docker/mkosi and QEMU
lf wizard                       # interactive (English with --lang en)
lf build my-os.lf.toml --run    # build the image and boot it in QEMU
lf build my-os.lf.toml --target iso --run   # live ISO + installer
lf usb list && lf usb write my-os.lf.toml /dev/sdb   # bootable stick (asks to type "sdb" again)
lf gui                          # visual editor
```

Building needs Docker Desktop (any OS) or mkosi ≥ 27 (Linux), plus `qemu-user-static` to build an ARM image on an x86_64 PC; testing needs QEMU with UEFI firmware. See [docs/recipe.md](docs/recipe.md) for the recipe format and [docs/architecture.md](docs/architecture.md) for internals.

**Outputs:** VM images (qcow2, raw, vmdk, vdi); a hybrid UEFI live ISO (DVD, USB, Ventoy) with an in-RAM entry, safe graphics and the `lf-install` installer; a persistent USB stick (the whole system, grown on first boot) or a live one; or an install on another disk of this PC (`lf install`, or *Install on this PC…* in the editor) with its UEFI boot entry. The writers refuse the running system's disk, and the stick writer only offers removable drives; both ask you to type the device name again. x86_64 and ARM (aarch64: Debian, Ubuntu, Fedora).

**Also:** LUKS2 encryption (image, or the disk the installer writes), Secure Boot signed with your own keys, a community theme gallery ([gallery/](gallery/), `lf gallery`) with your own saved themes, and dotfiles import (`lf dotfiles`).

**Tested in CI:** GitHub Actions builds real images with mkosi for each distribution, boots the ISO in a UEFI VM, installs it on a blank disk with `lf-install` and boots the installed system (workflow *Image*).

License: [GPL-3.0-or-later](LICENSE). Bundled wallpapers are original works released under CC0.
