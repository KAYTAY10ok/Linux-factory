<script lang="ts">
  import Section from '../ui/Section.svelte';
  import Row from '../ui/Row.svelte';
  import Toggle from '../ui/Toggle.svelte';
  import Slider from '../ui/Slider.svelte';
  import ListEditor from '../ui/ListEditor.svelte';
  import { app, appSource, tr } from '../../lib/state.svelte';
  import { label } from '../../lib/labels';

  const r = $derived(app.recipe);
  const d = $derived(r.disk);
  const k = $derived(r.system.kernel);
  const distro = $derived(app.catalog?.distros[r.base.distro]);
  const loaders = $derived(Object.keys(distro?.bootloaders ?? { 'systemd-boot': [] }));
  const INITRAMFS_APP: Record<string, string> = { mkinitcpio: 'mkinitcpio', dracut: 'dracut', booster: 'booster', 'initramfs-tools': 'initramfs-tools' };
  const initramfs = $derived((app.enums.Initramfs ?? ['auto']).filter((v) => v === 'auto' || appSource(INITRAMFS_APP[v] ?? v) !== 'unavailable'));
  const DEFAULT_INITRAMFS: Record<string, string> = { arch: 'mkinitcpio', debian: 'initramfs-tools', ubuntu: 'initramfs-tools', fedora: 'dracut' };
  // The command line actually written in mkosi.conf.
  const finalCmdline = $derived((app.preview?.files?.find((f) => f.path === 'mkosi.conf')?.text ?? '').match(/^KernelCommandLine=(.*)$/m)?.[1] ?? '');
  import LowLayerBanner from '../ui/LowLayerBanner.svelte';
</script>

<LowLayerBanner node="bootloader" what={{ fr: "Le chargeur et l’initramfs lancent le noyau.", en: "The bootloader and the initramfs start the kernel." }} />

<Section title={tr('Chargeur d’amorçage', 'Boot loader')} hint={tr('UEFI uniquement (GPT). systemd-boot démarre une image noyau unifiée (UKI) ; GRUB reste le choix classique.', 'UEFI only (GPT). systemd-boot boots a unified kernel image (UKI); GRUB is the classic choice.')}>
  <Row label={tr('Chargeur', 'Loader')} path="disk.bootloader">
    <select bind:value={d.bootloader}>{#each loaders as l}<option value={l}>{label(l, app.lang)}</option>{/each}</select>
  </Row>
  <Row label={tr('Délai du menu', 'Menu timeout')} path="system.boot.timeout"><Slider bind:value={r.system.boot.timeout} min={0} max={30} unit="s" /></Row>
  <Toggle bind:checked={d.secure_boot} label={tr('Secure Boot (signée avec tes clés)', 'Secure Boot (signed with your keys)')} />
  {#if d.secure_boot}
    <p class="hint-sb">{tr('Tes clés sont créées une fois (~/LinuxFactory/secureboot) : sauvegarde-les. Le PC les enrôle en mode Setup : tout seul en VM, depuis le menu de démarrage sur un PC. Enrôler remplace les clés du constructeur.', 'Your keys are created once (~/LinuxFactory/secureboot): back them up. The PC enrolls them in Setup Mode: by itself in a VM, from the boot menu on a PC. Enrolling replaces the maker’s keys.')}</p>
  {/if}
</Section>

<Section title="Initramfs" hint={tr('Le mini-système chargé en mémoire qui monte la racine (et la déchiffre).', 'The small in-memory system that mounts (and unlocks) the root.')}>
  <Row label={tr('Générateur', 'Generator')} path="system.kernel.initramfs">
    <select bind:value={k.initramfs}>
      {#each initramfs as v}<option value={v}>{v === 'auto' ? `${tr('Automatique', 'Automatic')} (${DEFAULT_INITRAMFS[r.base.distro] ?? '—'})` : label(v, app.lang)}</option>{/each}
    </select>
  </Row>
</Section>

<Section title={tr('Ligne de commande du noyau', 'Kernel command line')}>
  <Row label={tr('Paramètres ajoutés', 'Added parameters')} stack path="system.kernel.cmdline">
    <ListEditor bind:items={k.cmdline} placeholder="nowatchdog" suggestions={['nowatchdog', 'mitigations=auto', 'amd_pstate=active', 'intel_pstate=active', 'zswap.enabled=0', 'nvme_core.default_ps_max_latency_us=0', 'loglevel=3', 'iommu=pt', 'intel_iommu=on', 'amd_iommu=on', 'preempt=full']} />
  </Row>
  {#if finalCmdline}
    <div class="final"><span class="caps">{tr('Résultat', 'Result')}</span><code>{finalCmdline}</code></div>
  {/if}
</Section>

<Section title={tr('Écran de démarrage', 'Boot splash')}>
  <Toggle bind:checked={r.appearance.boot.plymouth} label={tr('Plymouth (animation au démarrage)', 'Plymouth (boot animation)')} />
  {#if r.appearance.boot.plymouth}<Row label={tr('Thème', 'Theme')} path="appearance.boot.plymouth_theme"><input bind:value={r.appearance.boot.plymouth_theme} spellcheck="false" /></Row>{/if}
  <Toggle bind:checked={r.appearance.boot.quiet} label={tr('Démarrage silencieux (quiet)', 'Quiet boot')} />
</Section>

<style>
  .final { display: flex; flex-direction: column; gap: 4px; }
  .final code { font: 11px/1.5 var(--mono); color: var(--accent-2); background: var(--bg-0); border: 1px solid var(--line); padding: 5px 7px; word-break: break-all; }
  .hint-sb { margin: 2px 0 6px; font-size: 11.5px; color: var(--muted); line-height: 1.45; }
</style>
