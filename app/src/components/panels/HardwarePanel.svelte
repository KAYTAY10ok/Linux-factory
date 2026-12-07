<script lang="ts">
  import Section from '../ui/Section.svelte';
  import Row from '../ui/Row.svelte';
  import Toggle from '../ui/Toggle.svelte';
  import { app, tr } from '../../lib/state.svelte';
  import { label } from '../../lib/labels';

  const r = $derived(app.recipe);
  const g = $derived(r.system.graphics);
  const pm = $derived(r.system.package_manager);
  const isArch = $derived(r.base.distro === 'arch');
  const armOk = $derived(!!app.catalog?.distros[r.base.distro]?.aarch64);
  const arm = $derived(r.base.arch === 'aarch64');
  const DESC: Record<string, [string, string]> = {
    amd: ['Mesa + Vulkan RADV', 'Mesa + Vulkan RADV'],
    intel: ['Mesa + Vulkan ANV, VA-API', 'Mesa + Vulkan ANV, VA-API'],
    nvidia: ['Pilote propriétaire (open kernel modules), DRM KMS', 'Proprietary driver (open kernel modules), DRM KMS'],
    vm: ['QEMU guest agent, SPICE, virtio-gpu', 'QEMU guest agent, SPICE, virtio-gpu'],
  };
  function toggle(d: string) {
    const i = g.drivers.indexOf(d);
    if (i >= 0) g.drivers.splice(i, 1);
    else g.drivers.push(d);
  }
  import LowLayerBanner from '../ui/LowLayerBanner.svelte';
</script>

<LowLayerBanner node="cpu" what={{ fr: "L’image doit correspondre au matériel visé.", en: "The image must match the target hardware." }} />

<Section title={tr('Processeur', 'Processor')}>
  <Row label={tr('Architecture', 'Architecture')} path="base.arch">
    <select bind:value={r.base.arch}>
      <option value="x86_64">x86_64 (amd64)</option>
      <option value="aarch64" disabled={!armOk}>aarch64 (ARM64){armOk ? '' : ` — ${tr('pas avec Arch Linux', 'not with Arch Linux')}`}</option>
    </select>
  </Row>
  {#if arm}
    <p class="desc">{tr('Pour les machines ARM qui démarrent en UEFI (serveurs, PC portables ARM, VM). Depuis un PC x86_64, la construction et la VM passent par l’émulation : plus lentes.', 'For ARM machines that boot with UEFI (servers, ARM laptops, VMs). From an x86_64 PC, the build and the VM go through emulation: slower.')}</p>
  {:else}
    <Toggle bind:checked={r.base.microcode} label={tr('Microcode Intel / AMD (correctifs du processeur)', 'Intel / AMD microcode (CPU fixes)')} />
  {/if}
</Section>

<Section title={tr('Pilotes graphiques', 'Graphics drivers')} hint={tr('Coche les GPU que le système doit gérer. Plusieurs choix possibles : l’image reste portable.', 'Tick the GPUs the system must handle. Several choices: the image stays portable.')}>
  <div class="gpus">
    {#each app.enums.GpuDriver ?? ['amd', 'intel', 'nvidia', 'vm'] as d}
      <button class="gpu" class:on={g.drivers.includes(d)} onclick={() => toggle(d)}>
        <span class="box">{#if g.drivers.includes(d)}✓{/if}</span>
        <span class="t"><b>{label(d, app.lang)}</b><small>{tr(...DESC[d] ?? ['', ''])}</small></span>
      </button>
    {/each}
  </div>
</Section>

<Section title={tr('Firmware & dépôts', 'Firmware & repositories')}>
  {#if !isArch}
    <Toggle bind:checked={pm.nonfree} label={r.base.distro === 'fedora' ? tr('RPM Fusion (codecs, NVIDIA)', 'RPM Fusion (codecs, NVIDIA)') : tr('Composants non libres (firmware, pilotes)', 'Non-free components (firmware, drivers)')} />
  {:else}
    <p class="note">{tr('Arch fournit linux-firmware et les pilotes propriétaires dans ses dépôts officiels.', 'Arch ships linux-firmware and proprietary drivers in its official repositories.')}</p>
    <Toggle bind:checked={pm.multilib} label={tr('Dépôt multilib (Steam, Wine 32 bits)', 'multilib repository (Steam, 32-bit Wine)')} />
  {/if}
</Section>

<style>
  .desc { margin: 0; color: var(--muted); font-size: 11.5px; line-height: 1.45; }
  .gpus { display: flex; flex-direction: column; border: 1px solid var(--line-2); }
  .gpu { display: flex; align-items: center; gap: 9px; padding: 6px 8px; border: 0; border-bottom: 1px solid var(--line); background: var(--bg-0); color: var(--fg); cursor: pointer; text-align: left; }
  .gpu:last-child { border-bottom: 0; }
  .gpu:hover { background: var(--bg-2); }
  .gpu.on { background: var(--accent-bg); }
  .box { width: 14px; height: 14px; display: grid; place-items: center; border: 1px solid var(--line-2); font-size: 10px; color: var(--accent-fg); flex: 0 0 auto; }
  .gpu.on .box { background: var(--accent); border-color: var(--accent); }
  .t { display: flex; flex-direction: column; }
  .t b { font-size: 12px; font-weight: 600; }
  .t small { color: var(--muted); font-size: 10.5px; }
  .note { margin: 0; color: var(--muted); font-size: 11.5px; }
</style>
