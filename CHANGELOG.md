# Journal des versions

Les changements de chaque version de Linux Factory. Le format suit [Keep a Changelog](https://keepachangelog.com/fr/1.1.0/), et les numéros de version suivent [SemVer](https://semver.org/lang/fr/).

## [0.1.0] - 2026-12-09

Première version publique. Linux Factory construit ton propre Linux à partir d'Arch, Debian, Ubuntu ou Fedora. Tu modèles toute l'architecture du système, jusqu'au noyau, puis le bureau. Tu obtiens une image de machine virtuelle, une ISO live avec son installeur, une clé USB amorçable ou une installation sur un autre disque de ton PC.

### Télécharger

| Système | Application de bureau | Ligne de commande `lf` (avec l'éditeur web) |
| --- | --- | --- |
| **Windows** 10 et 11 (x64) | `linux-factory_0.1.0_x64-setup.exe` ou `.msi` | `lf-0.1.0-windows-x86_64.zip` |
| **macOS** 11 et plus (Apple Silicon et Intel) | `linux-factory_0.1.0_universal.dmg` | `lf-0.1.0-macos-arm64.tar.gz` ou `lf-0.1.0-macos-x86_64.tar.gz` |
| **Linux** x86_64 | `.deb` (Debian, Ubuntu), `.rpm` (Fedora) ou `.AppImage` (toutes) | `lf-0.1.0-linux-x86_64.tar.gz` (binaire statique) |
| **Linux** ARM64 | `.deb` ou `.rpm` | `lf-0.1.0-linux-aarch64.tar.gz` (binaire statique) |

- L'archive `lf` contient aussi l'éditeur web : `lf gui` l'ouvre dans le navigateur.
- `SHA256SUMS.txt` donne l'empreinte de chaque fichier : `sha256sum -c SHA256SUMS.txt --ignore-missing`.
- Les applications ne sont pas encore signées :
  - **macOS** : si l'app « est endommagée » ou « ne peut pas être ouverte », lance `xattr -dr com.apple.quarantine "/Applications/Linux Factory.app"`. Tu peux aussi l'autoriser dans *Réglages Système → Confidentialité et sécurité → Ouvrir quand même*.
  - **Windows** : SmartScreen affiche « Windows a protégé votre ordinateur ». Clique sur *Informations complémentaires*, puis *Exécuter quand même*.

### Pour construire une image

Il faut Docker Desktop (Windows, macOS, Linux) ou mkosi 27 et plus (Linux). QEMU sert à tester l'image en VM. `lf doctor` vérifie tout ça.

```sh
lf wizard                                   # assistant pas à pas
lf build mon-os.lf.toml --run               # construit l'image et la démarre en VM
lf build mon-os.lf.toml --target iso --run  # ISO live + installeur
lf gui                                      # éditeur visuel
```

### Nouveautés

- **Le système jusqu'au noyau** :
  - démarrage (systemd-boot ou GRUB, initramfs, ligne de commande du noyau, Plymouth) ;
  - noyau (variante, modules chargés ou bloqués, sysctl) et services systemd ;
  - réseau, audio, pilotes, partitions, Btrfs et ses instantanés.

  Chaque composant affiche son niveau de risque, ce qui peut casser et comment s'en sortir. Les couches basses sont verrouillées tant que l'avertissement n'est pas lu, et une valeur risquée demande une confirmation.
- **Le bureau** :
  - Hyprland, avec Waybar ou Quickshell, des widgets, un dock et une scène de démarrage ;
  - 9 thèmes et une galerie communautaire ;
  - une palette générée depuis le fond d'écran ;
  - l'import de tes dotfiles.
- **Les logiciels** : environ 100 applications en 25 packs, dont la cybersécurité, sans dépôts Kali. Chacune est installée depuis la meilleure source de la distribution : paquet natif, backports, Flatpak, pipx, AUR, COPR ou script officiel.
- **La sécurité** : profils, pare-feu, DNS chiffré, AppArmor, durcissement, chiffrement LUKS2 et Secure Boot signé avec tes propres clés.
- **Les sorties** :
  - image VM (qcow2, raw, vmdk, vdi) ;
  - ISO live hybride UEFI avec l'installeur `lf-install` ;
  - clé USB persistante ou live ;
  - installation sur un autre disque de ce PC, avec son entrée de démarrage UEFI.
- **Les processeurs** : x86_64 pour les quatre distributions, et ARM (aarch64) pour Debian, Ubuntu et Fedora.
- **L'éditeur visuel** (Windows, macOS, Linux) :
  - l'architecture en trois vues : un schéma mode utilisateur / mode noyau, une pile 3D isométrique et une liste ;
  - le bureau en aperçu direct, la recette TOML et les fichiers générés ;
  - un terminal `lf`, une palette de commandes et annuler/rétablir.

  Le tout dans une direction artistique inspirée de Linear et de shadcn/ui.
- **La ligne de commande `lf`** : un assistant interactif, ou un mode script pour tout automatiser (`init`, `set`, `get`, `stack`, `validate`, `build`, `run`, `install`, `usb`, `gallery`, `dotfiles`…).

### Testé

À chaque modification, la CI GitHub Actions :

- lance les tests du moteur et du CLI sous Linux, macOS et Windows ;
- vérifie avec ShellCheck chaque script généré ;
- construit 8 vraies images avec mkosi : Arch, Arch avec Secure Boot, Debian, Debian chiffré (LUKS2), Ubuntu, Fedora, Debian ARM64 et Fedora ARM64. Pour chacune, l'ISO démarre dans une VM UEFI, `lf-install` installe le système sur un disque vierge, puis le système installé démarre.

### Limites connues

- L'installeur efface tout le disque choisi : pas de double démarrage. UEFI uniquement, pas de BIOS ancien.
- Secure Boot sur un vrai PC : il faut d'abord mettre le micrologiciel en Setup Mode. systemd-boot propose alors d'enrôler les clés.
- ARM est testé en VM seulement. Un Raspberry Pi a besoin d'un micrologiciel UEFI. Arch Linux n'a pas de version ARM officielle.
- Deux opérations ne sont encore testées qu'en VM, pas sur du vrai matériel : l'écriture d'une vraie clé USB et l'installation sur un vrai second disque.
- Fedora : Hyprland vient du COPR communautaire signé `nett00n/hyprland`, pas des dépôts officiels.

### English

First public release. Linux Factory builds your own Linux from Arch, Debian, Ubuntu or Fedora. You shape the whole system down to the kernel, then the desktop, and get a VM image, a live ISO with an installer, a bootable USB stick, or an install on another disk of your PC.

Pick your files from the table above:

- the desktop app: `.exe`/`.msi` for Windows, a universal `.dmg` for macOS, and `.deb`, `.rpm` or `.AppImage` for Linux;
- or the `lf` command line, whose archive also holds the web editor (`lf gui`).

The apps are not signed yet:

- on macOS, run `xattr -dr com.apple.quarantine "/Applications/Linux Factory.app"`;
- on Windows, choose *More info → Run anyway*.

To build images, you need Docker Desktop or mkosi ≥ 27, plus QEMU to test them; `lf doctor` checks all of it.

Every change is tested in CI. Eight real images (x86_64 and ARM64, with LUKS2 and Secure Boot variants) are built, booted live, installed on a blank disk and booted again. Known limits are listed above.
