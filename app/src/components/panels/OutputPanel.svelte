<script lang="ts">
  // Output: what the build produces (VM image, live ISO, USB stick, a disk of this PC), its options, and the build itself.
  import Section from '../ui/Section.svelte';
  import Row from '../ui/Row.svelte';
  import Choice from '../ui/Choice.svelte';
  import Toggle from '../ui/Toggle.svelte';
  import Slider from '../ui/Slider.svelte';
  import Segmented from '../ui/Segmented.svelte';
  import Icon from '../Icon.svelte';
  import { app, downloadToml, encryptedImage, exportContext, isTauri, issues, outputKind, passphraseProblem, runVm, secret, startBuild, tr } from '../../lib/state.svelte';

  const r = $derived(app.recipe);
  const o = $derived(r.output);
  const h = $derived(app.host);
  const errors = $derived(issues().filter((i) => i.level === 'error').length);
  let runner = $state('auto');
  const kind = $derived(outputKind());
  const live = $derived(kind === 'iso');
  const isoMissing: string[] = $derived(h?.iso_tools_missing ?? []);
  // Secure Boot: openssl makes the keys; a signed ISO also needs sbsigntools.
  const signMissing: string[] = $derived(
    r.disk.secure_boot ? (h?.signing_tools_missing ?? []).filter((t: string) => live || t === 'openssl') : [],
  );
  const nativeOk = $derived(!!h && h.os === 'linux' && !!h.mkosi && (!live || isoMissing.length === 0) && signMissing.length === 0);
  const canBuild = $derived(!!h && (nativeOk || h.docker_running || h.podman));
  const canRun = $derived(!!h && h.qemu && h.ovmf);
  const building = $derived(app.build?.state === 'running');
  const artifact = $derived(app.build?.state === 'done' ? app.build.artifact : null);
  const flashable = $derived(!!artifact && /\.(iso|raw|img)$/i.test(artifact));

  // Same rule as the engine: A–Z, 0–9 and _, 32 characters at most.
  const autoLabel = $derived(
    (r.meta.name || 'linux factory').toUpperCase().replace(/[^A-Z0-9]/g, '_').slice(0, 32).replace(/^_+|_+$/g, '') || 'LINUX_FACTORY',
  );

  const TARGETS = [
    { id: 'vm', icon: 'system', fr: 'Machine virtuelle', en: 'Virtual machine', dfr: 'Image disque pour QEMU, VirtualBox, VMware', den: 'Disk image for QEMU, VirtualBox, VMware' },
    { id: 'iso', icon: 'disc', fr: 'ISO live', en: 'Live ISO', dfr: 'Démarre sans rien installer, avec l’installeur', den: 'Boots without installing, with the installer' },
    { id: 'usb', icon: 'usb', fr: 'Clé USB', en: 'USB stick', dfr: 'Le système complet sur une clé, ou l’ISO live', den: 'The whole system on a stick, or the live ISO' },
    { id: 'install', icon: 'download', fr: 'Ce PC', en: 'This PC', dfr: 'Sur un autre disque de cet ordinateur', den: 'On another disk of this computer' },
  ];

  const buildLabel = $derived(
    building
      ? tr('Construction…', 'Building…')
      : kind === 'iso'
        ? o.target === 'usb' ? tr('Construire l’ISO pour la clé', 'Build the ISO for the stick') : tr('Construire l’ISO', 'Build the ISO')
        : kind === 'usb'
          ? tr('Construire l’image de la clé', 'Build the stick image')
          : kind === 'install'
            ? tr('Construire le système à installer', 'Build the system to install')
            : tr('Construire l’image VM', 'Build the VM image'),
  );
  const gb = (n: number) => `${n} ${tr('Go', 'GB')}`;
</script>

<Section title={tr('Sortie', 'Output')}>
  <div class="targets" role="radiogroup" aria-label={tr('Cible', 'Target')}>
    {#each TARGETS as t}
      <button
        class="target"
        class:on={o.target === t.id}
        role="radio"
        aria-checked={o.target === t.id}
        onclick={() => {
          o.target = t.id;
          if (t.id === 'install') o.install ??= { boot_entry: 'next' };
        }}
      >
        <Icon name={t.icon} size={18} />
        <b>{tr(t.fr, t.en)}</b>
        <small>{tr(t.dfr, t.den)}</small>
      </button>
    {/each}
  </div>

  {#if o.target === 'vm'}
    <Row label={tr('Format', 'Format')}><Choice bind:value={o.image_format} enumName="ImageFormat" /></Row>
  {/if}

  {#if o.target === 'usb'}
    <Row label={tr('Contenu', 'Content')}>
      <Segmented bind:value={o.usb.mode} options={[{ value: 'persistent', label: tr('Persistante', 'Persistent') }, { value: 'live', label: 'Live' }]} />
    </Row>
    {#if o.usb.mode === 'persistent'}
      <p class="note">{tr(
        `Le système complet, installé sur la clé : les fichiers et réglages sont gardés. Image de ${r.disk.size_gb} Go (Stockage › taille du disque) : la clé doit être au moins aussi grande.`,
        `The whole system installed on the stick: files and settings are kept. ${r.disk.size_gb} GB image (Storage › disk size): the stick must be at least as large.`,
      )}</p>
      <Toggle bind:checked={o.usb.grow} label={tr('Agrandir au premier démarrage pour occuper toute la clé', 'Grow on first boot to fill the whole stick')} />
      {#if r.disk.size_gb > 32}
        <p class="note warn"><Icon name="warn" size={12} /> {tr(`Image de ${gb(r.disk.size_gb)} : la plupart des clés font 16 ou 32 Go. Avec l’agrandissement, 8 à 16 Go suffisent.`, `${gb(r.disk.size_gb)} image: most sticks hold 16 or 32 GB. With growing on, 8 to 16 GB is enough.`)}</p>
      {/if}
    {:else}
      <p class="note">{tr('L’ISO live écrite sur la clé : elle repart à zéro à chaque démarrage et contient l’installeur.', 'The live ISO written to the stick: it starts fresh on every boot and carries the installer.')}</p>
    {/if}
  {/if}

  {#if o.target === 'install'}
    <p class="note">{tr(
      `Le système (${r.disk.size_gb} Go) est écrit sur un autre disque de cet ordinateur, entièrement effacé après confirmation, puis s’agrandit à son premier démarrage. Le disque du système en cours et les disques montés sont toujours refusés.`,
      `The system (${r.disk.size_gb} GB) is written to another disk of this computer, fully erased after confirmation, then grows at its first boot. The disk of the running system and mounted disks are always refused.`,
    )}</p>
    <Row label={tr('Démarrage', 'Start')} hint={tr('Entrée UEFI ajoutée sous Linux (efibootmgr) ; ailleurs, choisis le disque dans le menu de démarrage', 'UEFI entry added on Linux (efibootmgr); elsewhere, pick the disk from the boot menu')}>
      <Segmented bind:value={o.install.boot_entry} options={[
        { value: 'next', label: tr('Une fois', 'Once') },
        { value: 'first', label: tr('Par défaut', 'Default') },
        { value: 'none', label: tr('Menu firmware', 'Firmware menu') },
      ]} />
    </Row>
    <p class="note">{o.install.boot_entry === 'next'
      ? tr('Le PC démarre une fois sur le nouveau système ; le système actuel reste celui par défaut.', 'The PC starts the new system once; the current system stays the default.')
      : o.install.boot_entry === 'first'
        ? tr('Le nouveau système devient celui par défaut ; l’actuel reste accessible depuis le menu de démarrage (F12, F11, Échap ou F8).', 'The new system becomes the default; the current one stays reachable from the boot menu (F12, F11, Esc or F8).')
        : tr('Aucune entrée ajoutée : choisis le disque dans le menu de démarrage du firmware (F12, F11, Échap ou F8).', 'No entry added: pick the disk from the firmware boot menu (F12, F11, Esc or F8).')}</p>
    <p class="note">{tr('Pour remplacer le système actuel, choisis plutôt « ISO live » : démarre dessus et lance son installeur.', 'To replace the current system, pick “Live ISO” instead: boot it and run its installer.')}</p>
  {/if}

  {#if live}
    <Row label={tr('Nom du volume', 'Volume label')} hint={tr('A–Z, 0–9 et _, 32 caractères au plus', 'A–Z, 0–9 and _, 32 characters at most')}>
      <input type="text" maxlength="32" spellcheck="false" placeholder={autoLabel} bind:value={o.iso.label} />
    </Row>
    <Toggle bind:checked={o.iso.ram_entry} label={tr('Entrée « en mémoire » (copie tout en RAM, le support peut être retiré)', '“In RAM” entry (copies everything to RAM, the medium can be removed)')} />
    <p class="note">{tr('Démarrage UEFI uniquement (pas de BIOS ancien). Fonctionne en DVD, sur clé USB et avec Ventoy.', 'UEFI boot only (no legacy BIOS). Works as a DVD, on a USB stick and with Ventoy.')}</p>
  {/if}

  {#if o.target === 'vm' || live}
    <details class="vm" open={o.target === 'vm'}>
      <summary>{tr('Machine virtuelle de test', 'Test virtual machine')}</summary>
      <Row label={tr('Mémoire', 'Memory')}><Slider bind:value={o.vm.memory_mb} min={1024} max={32768} step={512} unit={tr('Mio', 'MiB')} /></Row>
      <Row label={tr('Processeurs', 'CPUs')}><Slider bind:value={o.vm.cpus} min={1} max={16} /></Row>
      <Toggle bind:checked={o.vm.gl} label={tr('Accélération 3D (virtio-gpu GL)', '3D acceleration (virtio-gpu GL)')} />
    </details>
  {/if}
</Section>

{#if live}
  <Section title={tr('Installeur', 'Installer')}>
    <Toggle bind:checked={r.installer.enabled} label={tr('Mettre l’installeur sur le support live', 'Put the installer on the live media')} />
    {#if r.installer.enabled}
      <p class="note">{tr('« Installer » sur le bureau live, ou `sudo lf-install` : copie le système sur un disque de l’ordinateur. Le disque choisi est entièrement effacé, après confirmation.', '“Install” on the live desktop, or `sudo lf-install`: copies the system to a disk of the computer. The chosen disk is fully erased, after confirmation.')}</p>
      <Row label={tr('Mode', 'Mode')}>
        <Segmented bind:value={r.installer.mode} options={[{ value: 'guided', label: tr('Guidé', 'Guided') }, { value: 'automatic', label: tr('Automatique', 'Automatic') }]} />
      </Row>
      <div class="asks">
        <span class="caps">{tr('Questions posées', 'Questions asked')}</span>
        <Toggle bind:checked={r.installer.ask_disk} label={tr('Disque cible', 'Target disk')} />
        <Toggle bind:checked={r.installer.ask_user} label={tr('Nom de la machine et mot de passe', 'Hostname and password')} />
        <Toggle bind:checked={r.installer.ask_locale} label={tr('Fuseau horaire', 'Time zone')} />
        <Toggle bind:checked={r.installer.ask_network} label={tr('Garder le Wi-Fi configuré en live', 'Keep the Wi-Fi set up in live')} />
      </div>
      {#if r.installer.mode === 'automatic'}
        <p class="note warn"><Icon name="warn" size={12} /> {tr('Automatique : s’il n’y a qu’un seul disque, il est choisi sans question. La confirmation (taper le nom du disque) reste obligatoire.', 'Automatic: with a single disk, it is picked without asking. The confirmation (typing the disk name) is still required.')}</p>
      {/if}
    {/if}
  </Section>
{/if}

<Section title={tr('Extras', 'Extras')}>
  <Toggle bind:checked={r.extras.factory_tool} label={tr('Installer l’outil Linux Factory dans le système', 'Install the Linux Factory helper in the system')} />
  <Row label={tr('Au premier démarrage', 'On first boot')} stack hint={tr('Commandes exécutées une fois, en root', 'Commands run once, as root')}>
    <textarea rows="3" spellcheck="false" placeholder="systemctl enable --now docker" value={r.extras.firstboot_commands.join('\n')} oninput={(e) => (r.extras.firstboot_commands = (e.target as HTMLTextAreaElement).value.split('\n').filter((l) => l.trim()))}></textarea>
  </Row>
</Section>

<Section title={tr('Construire et tester', 'Build and test')}>
  {#if h}
    <div class="host">
      <div class:ok={h.mkosi}><Icon name={h.mkosi ? 'check' : 'x'} size={13} /> mkosi</div>
      <div class:ok={h.docker_running}><Icon name={h.docker_running ? 'check' : 'x'} size={13} /> Docker{h.docker && !h.docker_running ? ` (${tr('arrêté', 'stopped')})` : ''}</div>
      <div class:ok={h.podman}><Icon name={h.podman ? 'check' : 'x'} size={13} /> Podman</div>
      <div class:ok={h.qemu}><Icon name={h.qemu ? 'check' : 'x'} size={13} /> QEMU</div>
      <div class:ok={h.ovmf}><Icon name={h.ovmf ? 'check' : 'x'} size={13} /> UEFI (OVMF)</div>
      {#if h.os === 'linux'}<div class:ok={h.kvm}><Icon name={h.kvm ? 'check' : 'x'} size={13} /> KVM</div>{/if}
      {#if live && h.os === 'linux'}
        <div class="wide" class:ok={!isoMissing.length} title={isoMissing.join(', ')}>
          <Icon name={isoMissing.length ? 'x' : 'check'} size={13} /> {tr('Outils ISO', 'ISO tools')}{isoMissing.length ? ` (${tr('manque', 'missing')} ${isoMissing.join(', ')} : ${tr('le conteneur les fournit', 'the container provides them')})` : ''}
        </div>
      {/if}
      {#if r.disk.secure_boot && h.os === 'linux'}
        <div class="wide" class:ok={!signMissing.length} title={signMissing.join(', ')}>
          <Icon name={signMissing.length ? 'x' : 'check'} size={13} /> {tr('Signature Secure Boot', 'Secure Boot signing')}{signMissing.length ? ` (${tr('manque', 'missing')} ${signMissing.join(', ')} : ${tr('le conteneur les fournit', 'the container provides them')})` : ''}
        </div>
      {/if}
    </div>
    {#if !canBuild}
      <p class="note">{tr('Pour construire, installe Docker Desktop (Windows, macOS, Linux) ou mkosi (Linux). La première construction télécharge l’outil et les paquets.', 'To build, install Docker Desktop (Windows, macOS, Linux) or mkosi (Linux). The first build downloads the tool and the packages.')}</p>
    {/if}
    {#if !canRun}
      <p class="note">{tr('Pour tester en VM : QEMU avec le firmware UEFI (Linux : qemu + ovmf/edk2 ; macOS : brew install qemu ; Windows : qemu.org).', 'To test in a VM: QEMU with UEFI firmware (Linux: qemu + ovmf/edk2; macOS: brew install qemu; Windows: qemu.org).')}</p>
    {/if}
  {/if}
  {#if r.disk.encryption}
    <div class="luks">
      <div class="luks-head"><Icon name="lock" size={14} /> {tr('Disque chiffré (LUKS2)', 'Encrypted disk (LUKS2)')}</div>
      {#if encryptedImage()}
        <p class="note">{tr('Phrase de passe demandée à chaque démarrage. Elle sert à la construction puis est effacée : elle n’est jamais enregistrée dans la recette. Oubliée, les données sont perdues.', 'Passphrase asked at every boot. It is used for the build, then erased: it is never saved in the recipe. Forget it and the data is lost.')}</p>
        <Row label={tr('Phrase de passe', 'Passphrase')}>
          <input type="password" autocomplete="new-password" bind:value={secret.luks} placeholder={tr('8 caractères au moins', 'at least 8 characters')} />
        </Row>
        <Row label={tr('Confirmation', 'Confirm')}>
          <input type="password" autocomplete="new-password" bind:value={secret.confirm} />
        </Row>
        {#if secret.luks && passphraseProblem()}<p class="note err">{passphraseProblem()}</p>{/if}
      {:else}
        <p class="note">{tr('Le système live reste en clair. L’installeur chiffre le disque et demande la phrase de passe pendant l’installation.', 'The live system stays in clear. The installer encrypts the disk and asks for the passphrase during installation.')}</p>
      {/if}
    </div>
  {/if}
  <Row label={tr('Méthode', 'Method')}>
    <select bind:value={runner}>
      <option value="auto">{tr('Automatique', 'Automatic')}</option>
      <option value="native" disabled={(live && isoMissing.length > 0) || signMissing.length > 0}>mkosi (Linux)</option>
      <option value="docker">Docker</option>
      <option value="podman">Podman</option>
    </select>
  </Row>
  <button class="primary" disabled={building || errors > 0 || !!passphraseProblem()} onclick={() => startBuild(runner)}>
    <Icon name="hammer" size={15} /> {buildLabel}
  </button>
  {#if errors}<p class="note err">{errors} {tr('erreur(s) à corriger d’abord', 'error(s) to fix first')}</p>{/if}
  {#if artifact}
    <div class="artifact"><Icon name={artifact.endsWith('.iso') ? 'disc' : 'disk2'} size={14} /> <code>{artifact}</code></div>
  {/if}
  <div class="row2">
    {#if artifact}
      <button class="secondary" disabled={!canRun} onclick={() => runVm()} title={artifact.endsWith('.iso') ? tr('Démarre l’ISO avec un disque vierge pour essayer l’installeur', 'Boots the ISO with a blank disk to try the installer') : ''}>
        <Icon name="play" size={14} /> {tr('Tester en VM', 'Test in a VM')}
      </button>
    {/if}
    {#if o.target === 'install'}
      <button class="secondary" onclick={() => (app.dialog = 'install')}><Icon name="download" size={14} /> {tr('Installer sur ce PC…', 'Install on this PC…')}</button>
    {:else if o.target !== 'vm' || flashable}
      <button class="secondary" onclick={() => (app.dialog = 'usb')}><Icon name="usb" size={14} /> {tr('Écrire sur une clé USB…', 'Write to a USB stick…')}</button>
    {/if}
  </div>
  <div class="row2">
    <button class="secondary" onclick={exportContext} title={tr('Écrit le projet mkosi + la configuration dans un dossier', 'Writes the mkosi project + configuration to a folder')}><Icon name="code" size={14} /> {tr('Exporter le projet', 'Export project')}</button>
    {#if !isTauri}<button class="secondary" onclick={downloadToml}><Icon name="download" size={14} /> {tr('Télécharger la recette', 'Download recipe')}</button>{/if}
  </div>
  <p class="note">{tr('Dossier de travail :', 'Working folder:')} <code>{app.workdir}</code></p>
</Section>

<style>
  .targets { display: grid; grid-template-columns: 1fr 1fr; gap: 6px; }
  .target { border-radius: var(--r-lg); display: grid; grid-template-columns: 22px 1fr; grid-template-rows: auto auto; column-gap: 8px; align-items: center; padding: 8px; border: 1px solid var(--line); background: var(--bg-2); color: var(--fg); text-align: left; cursor: pointer; }
  .target :global(svg) { grid-row: span 2; color: var(--muted); }
  .target b { font-size: 12px; }
  .target small { color: var(--muted); font-size: 10.5px; line-height: 1.3; }
  .target:hover:not(:disabled) { border-color: var(--line-2); }
  .target.on { border-color: var(--accent); background: var(--accent-bg); box-shadow: var(--ring); }
  .target.on :global(svg) { color: var(--accent-2); }
  .target:disabled { opacity: 0.45; cursor: default; }
  .vm summary { cursor: pointer; color: var(--fg-2); font-size: 11.5px; padding: 3px 0; }
  .vm[open] { display: flex; flex-direction: column; gap: 4px; }
  .asks { display: flex; flex-direction: column; gap: 5px; padding: 6px 8px; border: 1px solid var(--line); background: var(--bg-0); }
  .host { display: grid; grid-template-columns: 1fr 1fr; gap: 4px 10px; font-size: 12px; color: var(--muted); }
  .host div { display: flex; align-items: center; gap: 5px; }
  .host .wide { grid-column: span 2; }
  .host .ok { color: var(--ok); }
  .note { margin: 0; color: var(--muted); font-size: 11.5px; line-height: 1.45; }
  .note.err { color: var(--err); }
  .note.warn { color: var(--warn); display: flex; gap: 6px; align-items: flex-start; }
  .note.warn :global(svg) { flex-shrink: 0; margin-top: 2px; }
  .primary { display: flex; align-items: center; justify-content: center; gap: 8px; padding: 10px; border-radius: var(--r); border: 0; background: var(--accent); color: var(--accent-fg); font-weight: 700; cursor: pointer; font-size: 13.5px; }
  .primary:disabled { opacity: 0.5; cursor: default; }
  .secondary { display: flex; align-items: center; justify-content: center; gap: 6px; padding: 8px; border-radius: var(--r); border: 1px solid var(--line-2); background: var(--bg-2); color: var(--fg); cursor: pointer; font-size: 12.5px; flex: 1; }
  .secondary:disabled { opacity: 0.5; }
  .row2 { display: flex; gap: 6px; }
  .row2:empty { display: none; }
  .artifact { display: flex; gap: 6px; align-items: center; font-size: 11.5px; }
  code { font-family: ui-monospace, Menlo, monospace; font-size: 11px; word-break: break-all; color: var(--fg-2); }
  .luks {
    border: 1px solid var(--line);
    border-left: 2px solid var(--accent);
    padding: 8px 10px;
    margin: 6px 0 10px;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .luks-head {
    display: flex;
    align-items: center;
    gap: 6px;
    font-weight: 600;
  }
</style>
