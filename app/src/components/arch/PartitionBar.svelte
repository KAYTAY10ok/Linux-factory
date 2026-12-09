<script lang="ts">
  // Disk layout as drawn by systemd-repart: ESP · swap · root · home (the last one can grow).
  import Icon from '../Icon.svelte';
  import { app, tr } from '../../lib/state.svelte';

  let { compact = false }: { compact?: boolean } = $props();
  const d = $derived(app.recipe.disk);
  const parts = $derived.by(() => {
    const esp = d.esp_size_mb / 1024;
    const swap = d.swap === 'partition' ? d.swap_size_gb : 0;
    const home = d.home_partition ? d.home_size_gb : 0;
    const root = Math.max(0, d.size_gb - esp - swap - home);
    const out = [{ id: 'esp', label: 'ESP', mount: '/efi', fs: 'vfat', gb: esp, lock: false }];
    if (swap) out.push({ id: 'swap', label: 'swap', mount: '[SWAP]', fs: 'swap', gb: swap, lock: d.encryption });
    out.push({ id: 'root', label: 'root', mount: '/', fs: d.filesystem, gb: root, lock: d.encryption });
    if (home) out.push({ id: 'home', label: 'home', mount: '/home', fs: d.filesystem, gb: home, lock: d.encryption });
    return out;
  });
  const fmt = (gb: number) => (gb < 1 ? `${Math.round(gb * 1024)} M` : `${Math.round(gb * 10) / 10} G`);
  const tooSmall = $derived((parts.find((p) => p.id === 'root')?.gb ?? 0) < 8);
</script>

<div class="pb" class:compact>
  <div class="bar">
    {#each parts as p}
      <div class="part {p.id}" class:bad={p.id === 'root' && tooSmall} style="flex:{Math.max(p.gb, d.size_gb * 0.07)}" title="{p.label} · {p.fs} · {fmt(p.gb)}">
        <span class="nm">{#if p.lock}<Icon name="lock" size={10} />{/if}{p.mount}</span>
        {#if !compact}<span class="fs">{p.fs} · {fmt(p.gb)}</span>{/if}
      </div>
    {/each}
  </div>
  {#if !compact}
    <div class="legend">
      <span>GPT · {d.size_gb} G</span>
      {#if d.filesystem === 'btrfs' && d.subvolumes.length}<span>{tr('sous-volumes', 'subvolumes')} : <b class="mono">@ {d.subvolumes.filter((s) => !(d.home_partition && s === '/home')).join(' ')}</b></span>{/if}
      {#if d.swap === 'zram'}<span>zram · {d.swap_size_gb} G</span>{:else if d.swap === 'file'}<span>{tr('fichier d’échange', 'swap file')} · {d.swap_size_gb} G</span>{/if}
    </div>
  {/if}
</div>

<style>
  .pb { display: flex; flex-direction: column; gap: 5px; min-width: 0; }
  .bar { display: flex; height: 34px; border: 1px solid var(--line-2); border-radius: var(--r); background: var(--bg-0); gap: 2px; padding: 2px; }
  .compact .bar { height: 20px; }
  .part { border-radius: 4px; display: flex; flex-direction: column; justify-content: center; padding: 0 6px; min-width: 0; overflow: hidden; white-space: nowrap; }
  .part.esp { background: #3a3f5e; }
  .part.root { background: linear-gradient(180deg, #5e6ad2, #4c56b8); }
  .part.swap { background: #1f5260; }
  .part.home { background: #3b4392; }
  .part.bad { background: repeating-linear-gradient(45deg, #6b2337, #6b2337 6px, #561c2c 6px, #561c2c 12px); }
  .nm { display: flex; align-items: center; gap: 4px; font: 600 11px var(--mono); color: #fff; }
  .compact .nm { font-size: 10px; }
  .fs { font: 10px var(--mono); color: #ffffffa8; }
  .legend { display: flex; flex-wrap: wrap; gap: 4px 14px; color: var(--muted); font-size: 11px; }
  .legend b { color: var(--fg-2); font-weight: 400; }
</style>
