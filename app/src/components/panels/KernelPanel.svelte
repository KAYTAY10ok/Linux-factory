<script lang="ts">
  import Section from '../ui/Section.svelte';
  import Row from '../ui/Row.svelte';
  import ListEditor from '../ui/ListEditor.svelte';
  import KeyValue from '../ui/KeyValue.svelte';
  import { app, tr } from '../../lib/state.svelte';
  import { label } from '../../lib/labels';

  const r = $derived(app.recipe);
  const k = $derived(r.system.kernel);
  const distro = $derived(app.catalog?.distros[r.base.distro]);
  const flavors = $derived(Object.entries(distro?.kernels ?? {}));
  const PRESETS: [string, string, string, string][] = [
    ['vm.swappiness', '10', 'Moins de swap', 'Less swapping'],
    ['vm.vfs_cache_pressure', '50', 'Garde le cache des fichiers', 'Keep the file cache'],
    ['kernel.sysrq', '1', 'Touches SysRq', 'SysRq keys'],
    ['net.ipv4.tcp_congestion_control', 'bbr', 'TCP BBR', 'TCP BBR'],
    ['net.core.default_qdisc', 'fq', 'File d’attente fq', 'fq queueing'],
    ['vm.max_map_count', '1048576', 'Jeux (Proton)', 'Games (Proton)'],
    ['fs.inotify.max_user_watches', '524288', 'IDE / gros projets', 'IDE / big projects'],
  ];
  const missing = $derived(PRESETS.filter(([key]) => !(key in k.sysctl)));
  import LowLayerBanner from '../ui/LowLayerBanner.svelte';
</script>

<LowLayerBanner node="kernel" what={{ fr: "Le noyau pilote processeurs, mémoire et pilotes.", en: "The kernel drives processors, memory and drivers." }} />

<Section title={tr('Noyau', 'Kernel')} hint={tr('La variante du noyau Linux installée dans l’image.', 'The Linux kernel flavor installed in the image.')}>
  <div class="flavors">
    {#each flavors as [id, pkgs]}
      <button class="flavor" class:on={r.base.kernel === id} onclick={() => (r.base.kernel = id)}>
        <b>{label(id, app.lang)}</b><small class="mono">{pkgs.join(' ')}</small>
      </button>
    {/each}
  </div>
</Section>

<Section title={tr('Modules', 'Modules')} hint={tr('Chargés au démarrage (modules-load.d) ou bloqués (modprobe.d).', 'Loaded at boot (modules-load.d) or blocked (modprobe.d).')}>
  <Row label={tr('À charger', 'Load')} stack path="system.kernel.modules">
    <ListEditor bind:items={k.modules} placeholder="i2c-dev" suggestions={['i2c-dev', 'v4l2loopback', 'kvm-amd', 'kvm-intel', 'vfio-pci', 'tcp_bbr', 'uinput', 'ntsync']} />
  </Row>
  <Row label={tr('À bloquer', 'Block')} stack path="system.kernel.blacklist">
    <ListEditor bind:items={k.blacklist} placeholder="pcspkr" suggestions={['pcspkr', 'nouveau', 'iTCO_wdt', 'sp5100_tco', 'bluetooth', 'btusb', 'uvcvideo', 'firewire_core', 'thunderbolt']} />
  </Row>
</Section>

<Section title="sysctl" count={Object.keys(k.sysctl).length} hint={tr('Paramètres du noyau au démarrage (/etc/sysctl.d/99-linux-factory.conf).', 'Kernel parameters at boot (/etc/sysctl.d/99-linux-factory.conf).')}>
  <KeyValue bind:map={k.sysctl} keyPlaceholder={tr('clé (ex. kernel.sysrq)', 'key (e.g. kernel.sysrq)')} valuePlaceholder={tr('valeur', 'value')} />
  {#if missing.length}
    <div class="presets">
      {#each missing as [key, val, fr, en]}
        <button class="preset" onclick={() => (k.sysctl[key] = val)} title={`${key} = ${val}`}>+ {tr(fr, en)}</button>
      {/each}
    </div>
  {/if}
  {#if r.security.kernel_hardening}<p class="note">{tr('Le durcissement du noyau (Sécurité) ajoute aussi ses propres réglages sysctl.', 'Kernel hardening (Security) also adds its own sysctl settings.')}</p>{/if}
</Section>

<style>
  .flavors { display: flex; flex-direction: column; border: 1px solid var(--line-2); }
  .flavor { border-radius: var(--r); display: flex; align-items: baseline; justify-content: space-between; gap: 8px; padding: 6px 8px; border: 0; border-bottom: 1px solid var(--line); background: var(--bg-0); color: var(--fg); cursor: pointer; text-align: left; }
  .flavor:last-child { border-bottom: 0; }
  .flavor:hover { background: var(--bg-2); }
  .flavor.on { background: var(--accent-bg); box-shadow: inset 0 0 0 1px var(--accent-line); }
  .flavor b { font-size: 12px; font-weight: 600; }
  .flavor small { color: var(--muted); font-size: 10.5px; }
  .presets { display: flex; flex-wrap: wrap; gap: 3px; }
  .preset { border: 1px dashed var(--line-2); background: transparent; color: var(--fg-2); font-size: 11px; padding: 2px 6px; cursor: pointer; }
  .preset:hover { border-color: var(--accent); color: var(--fg); }
  .note { margin: 0; color: var(--muted); font-size: 11px; }
</style>
