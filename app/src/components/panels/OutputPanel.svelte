<script lang="ts">
  import Section from '../ui/Section.svelte';
  import Row from '../ui/Row.svelte';
  import Choice from '../ui/Choice.svelte';
  import Toggle from '../ui/Toggle.svelte';
  import Slider from '../ui/Slider.svelte';
  import Icon from '../Icon.svelte';
  import { app, downloadToml, exportContext, isTauri, issues, runVm, startBuild, tr } from '../../lib/state.svelte';

  const r = $derived(app.recipe);
  const o = $derived(r.output);
  const h = $derived(app.host);
  const errors = $derived(issues().filter((i) => i.level === 'error').length);
  let runner = $state('auto');
  const canBuild = $derived(!!h && ((h.os === 'linux' && h.mkosi) || h.docker_running || h.podman));
  const canRun = $derived(!!h && h.qemu && h.ovmf);
  const building = $derived(app.build?.state === 'running');
</script>

<Section title={tr('Sortie', 'Output')}>
  <Row label={tr('Cible', 'Target')}>
    <select bind:value={o.target}>
      {#each app.enums.OutputTarget ?? [] as t}
        <option value={t} disabled={t !== 'vm'}>{t === 'vm' ? tr('Machine virtuelle', 'Virtual machine') : t === 'iso' ? tr('ISO (bientôt)', 'ISO (soon)') : t === 'usb' ? tr('Clé USB (bientôt)', 'USB stick (soon)') : tr('Ce PC (bientôt)', 'This PC (soon)')}</option>
      {/each}
    </select>
  </Row>
  <Row label={tr('Format', 'Format')}><Choice bind:value={o.image_format} enumName="ImageFormat" /></Row>
  <Row label={tr('Mémoire VM', 'VM memory')}><Slider bind:value={o.vm.memory_mb} min={1024} max={32768} step={512} unit={tr('Mio', 'MiB')} /></Row>
  <Row label={tr('Processeurs', 'CPUs')}><Slider bind:value={o.vm.cpus} min={1} max={16} /></Row>
  <Toggle bind:checked={o.vm.gl} label={tr('Accélération 3D (virtio-gpu GL)', '3D acceleration (virtio-gpu GL)')} />
</Section>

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
    </div>
    {#if !canBuild}
      <p class="note">{tr('Pour construire, installe Docker Desktop (Windows, macOS, Linux) ou mkosi (Linux). La première construction télécharge l’outil et les paquets.', 'To build, install Docker Desktop (Windows, macOS, Linux) or mkosi (Linux). The first build downloads the tool and the packages.')}</p>
    {/if}
    {#if !canRun}
      <p class="note">{tr('Pour tester en VM : QEMU avec le firmware UEFI (Linux : qemu + ovmf/edk2 ; macOS : brew install qemu ; Windows : qemu.org).', 'To test in a VM: QEMU with UEFI firmware (Linux: qemu + ovmf/edk2; macOS: brew install qemu; Windows: qemu.org).')}</p>
    {/if}
  {/if}
  <Row label={tr('Méthode', 'Method')}>
    <select bind:value={runner}>
      <option value="auto">{tr('Automatique', 'Automatic')}</option>
      <option value="native">mkosi (Linux)</option>
      <option value="docker">Docker</option>
      <option value="podman">Podman</option>
    </select>
  </Row>
  <button class="primary" disabled={building || errors > 0} onclick={() => startBuild(runner)}>
    <Icon name="hammer" size={15} /> {building ? tr('Construction…', 'Building…') : tr('Construire l’image', 'Build the image')}
  </button>
  {#if errors}<p class="note err">{errors} {tr('erreur(s) à corriger d’abord', 'error(s) to fix first')}</p>{/if}
  {#if app.build?.artifact}
    <div class="artifact"><Icon name="disk2" size={14} /> <code>{app.build.artifact}</code></div>
    <button class="secondary" disabled={!canRun} onclick={() => runVm()}><Icon name="play" size={14} /> {tr('Démarrer la VM', 'Start the VM')}</button>
  {/if}
  <div class="row2">
    <button class="secondary" onclick={exportContext} title={tr('Écrit le projet mkosi + la configuration dans un dossier', 'Writes the mkosi project + configuration to a folder')}><Icon name="code" size={14} /> {tr('Exporter le projet', 'Export project')}</button>
    {#if !isTauri}<button class="secondary" onclick={downloadToml}><Icon name="download" size={14} /> {tr('Télécharger la recette', 'Download recipe')}</button>{/if}
  </div>
  <p class="note">{tr('Dossier de travail :', 'Working folder:')} <code>{app.workdir}</code></p>
</Section>

<style>
  .host { display: grid; grid-template-columns: 1fr 1fr; gap: 4px 10px; font-size: 12px; color: var(--muted); }
  .host div { display: flex; align-items: center; gap: 5px; }
  .host .ok { color: var(--ok); }
  .note { margin: 0; color: var(--muted); font-size: 11.5px; line-height: 1.45; }
  .note.err { color: var(--err); }
  .primary { display: flex; align-items: center; justify-content: center; gap: 8px; padding: 10px; border-radius: var(--r); border: 0; background: var(--accent); color: var(--accent-fg); font-weight: 700; cursor: pointer; font-size: 13.5px; }
  .primary:disabled { opacity: 0.5; cursor: default; }
  .secondary { display: flex; align-items: center; justify-content: center; gap: 6px; padding: 8px; border-radius: var(--r); border: 1px solid var(--line-2); background: var(--bg-2); color: var(--fg); cursor: pointer; font-size: 12.5px; flex: 1; }
  .secondary:disabled { opacity: 0.5; }
  .row2 { display: flex; gap: 6px; }
  .artifact { display: flex; gap: 6px; align-items: center; font-size: 11.5px; }
  code { font-family: ui-monospace, Menlo, monospace; font-size: 11px; word-break: break-all; color: var(--fg-2); }
</style>
