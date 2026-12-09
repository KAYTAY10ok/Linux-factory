<script lang="ts">
  // The system as a list of layers, from the surface down to the hardware: every
  // component with its value, what it does, and what it brings into the image.
  import Icon from '../Icon.svelte';
  import PartitionBar from './PartitionBar.svelte';
  import { app, i18n, tr } from '../../lib/state.svelte';
  import { RISK, atLeast, riskLabel } from '../../lib/knobs';
  import { ZONE, isLow, layerColor, nodeChanged, nodeIcon, nodeIssues, nodeSetRisk } from '../../lib/arch';
  import type { Stack, StackNode } from '../../lib/types';

  let { stack, onpick }: { stack: Stack; onpick: (n: StackNode) => void } = $props();
</script>

<div class="layers">
  {#each stack.layers as l, li (l.id)}
    {@const prev = stack.layers[li - 1]}
    {#if prev && prev.zone === 'user' && l.zone !== 'user'}
      <div class="boundary">
        <span class="dash"></span>
        <span class="pill"><Icon name="split" size={12} /> {tr('Appels système', 'System calls')}</span>
        <span class="txt">{tr('les programmes ne parlent au matériel qu’à travers le noyau (syscalls, /proc, /sys, /dev)', 'programs reach the hardware only through the kernel (syscalls, /proc, /sys, /dev)')}</span>
        <span class="dash"></span>
      </div>
    {/if}
    <section class="layer" class:low={isLow(l)} style="--lc:{layerColor(l.id)}" data-layer={l.id}>
      <div class="lhead">
        <span class="lt"><span class="sq"></span>{i18n(l.title)}</span>
        <span class="lz">L{stack.layers.length - li - 1} · {tr(ZONE[l.zone].fr, ZONE[l.zone].en)}</span>
        <span class="lr" style="color:{RISK[l.risk].color}">{#if atLeast(l.risk, 'high')}<Icon name="warn" size={11} />{/if} {riskLabel(l.risk)}</span>
        {#if isLow(l)}
          <button class="lock" class:open={app.unlocked[l.zone]} onclick={() => (app.unlocked[l.zone] = !app.unlocked[l.zone])} title={app.unlocked[l.zone] ? tr('Reverrouiller', 'Lock again') : tr('Verrouillée : sélectionne un composant pour lire les risques', 'Locked: select a component to read the risks')}>
            <Icon name="lock" size={11} /> {app.unlocked[l.zone] ? tr('ouverte', 'unlocked') : tr('verrouillée', 'locked')}
          </button>
        {/if}
      </div>
      <div class="nodes">
        {#each l.nodes as n (n.id)}
          {@const iss = nodeIssues(n)}
          {@const err = iss.some((i) => i.level === 'error')}
          {@const setRisk = nodeSetRisk(n)}
          <button class="node" class:on={app.archNode === n.id} class:off={n.off} class:err class:warn={!err && iss.length} data-node={n.id} onclick={() => onpick(n)} ondblclick={() => { onpick(n); app.inspectorOpen = true; }} title={i18n(n.detail)}>
            <span class="nt"><span class="ic"><Icon name={nodeIcon(n.id)} size={12} /></span> {i18n(n.title)}
              {#if iss.length}<span class="flag"><Icon name="alert" size={11} /></span>{/if}
              <span class="pip" style="background:{RISK[n.risk.level].color}" title={riskLabel(n.risk.level)}></span>
            </span>
            <span class="nv mono">{n.value || '—'}</span>
            <span class="nd">{i18n(n.detail)}</span>
            <span class="nm2 mono">
              {#if n.knobs.length}<i class="ko" title={tr('options rapides', 'quick options')}>opt {n.knobs.length}</i>{/if}
              {#if n.packages.length}<i title={tr('paquets', 'packages')}>pkg {n.packages.length}</i>{/if}
              {#if n.units.length}<i title="units">unit {n.units.length}</i>{/if}
              {#if n.files.length}<i title={tr('fichiers', 'files')}>file {n.files.length}</i>{/if}
              {#if nodeChanged(n)}<i class="mod" style="color:{atLeast(setRisk, 'medium') ? RISK[setRisk].color : 'var(--accent-2)'}" title={tr('modifié', 'changed')}>●</i>{/if}
            </span>
          </button>
        {/each}
        {#if l.id === 'storage'}
          <div class="disk"><PartitionBar /></div>
        {/if}
      </div>
    </section>
  {/each}
</div>

<style>
  .layers { display: flex; flex-direction: column; gap: 8px; max-width: 1240px; margin: 0 auto; }
  .layer { display: grid; grid-template-columns: 170px 1fr; border: 1px solid var(--line-2); border-radius: var(--r-xl); background: var(--bg-1); overflow: hidden; }
  .layer.low { background: color-mix(in srgb, var(--lc) 3%, var(--bg-1)); }
  .lhead { display: flex; flex-direction: column; gap: 4px; padding: 10px 12px; border-right: 1px solid var(--line); background: color-mix(in srgb, var(--lc) 6%, var(--bg-1)); }
  .lt { display: flex; align-items: center; gap: 8px; font-size: 12.5px; font-weight: 600; color: var(--fg); }
  .sq { width: 8px; height: 8px; border-radius: 2px; background: var(--lc); box-shadow: 0 0 0 3px color-mix(in srgb, var(--lc) 18%, transparent); flex: 0 0 auto; }
  .lz { font-size: 11px; color: var(--muted); }
  .lr { font-size: 11px; display: flex; align-items: center; gap: 4px; }
  .lock { margin-top: auto; align-self: flex-start; display: inline-flex; align-items: center; gap: 4px; height: 22px; padding: 0 8px; border: 1px solid var(--line-2); border-radius: 999px; background: var(--bg-0); color: var(--muted); font-size: 11px; cursor: pointer; }
  .lock.open { color: var(--warn); border-color: color-mix(in srgb, var(--warn) 45%, transparent); }
  .nodes { display: flex; flex-wrap: wrap; gap: 6px; padding: 8px; align-items: stretch; }
  .node { display: flex; flex-direction: column; gap: 3px; width: 176px; min-height: 80px; padding: 8px 9px; border: 1px solid var(--line-2); border-radius: var(--r-lg); background: var(--bg-2); color: var(--fg); text-align: left; cursor: pointer; box-shadow: var(--shadow-sm); }
  .node:hover { background: var(--bg-3); border-color: var(--bg-4); }
  .node.on { border-color: var(--accent); box-shadow: var(--ring); background: color-mix(in srgb, var(--accent) 12%, var(--bg-2)); }
  .node.off { opacity: 0.55; border-style: dashed; box-shadow: none; }
  .node.err { border-color: color-mix(in srgb, var(--err) 65%, transparent); }
  .nt { display: flex; align-items: center; gap: 6px; font-size: 11.5px; font-weight: 500; color: var(--fg-2); }
  .ic { display: grid; place-items: center; width: 20px; height: 20px; border-radius: 5px; color: var(--lc); background: color-mix(in srgb, var(--lc) 14%, transparent); flex: 0 0 auto; }
  .pip { width: 7px; height: 7px; border-radius: 50%; margin-left: auto; flex-shrink: 0; }
  .flag { color: var(--warn); display: flex; }
  .node.err .flag { color: var(--err); }
  .nv { font-size: 12.5px; color: var(--fg); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .nd { font-size: 11px; color: var(--muted); line-height: 1.35; display: -webkit-box; -webkit-line-clamp: 2; line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden; }
  .nm2 { display: flex; gap: 6px; margin-top: auto; padding-top: 3px; font-size: 10px; color: var(--dim); }
  .nm2 i { font-style: normal; }
  .nm2 .ko { color: var(--accent-2); }
  .nm2 .mod { margin-left: auto; font-size: 10px; }
  .disk { flex: 1 1 320px; min-width: 260px; padding: 6px 8px; border: 1px dashed var(--line-2); border-radius: var(--r-lg); }
  .boundary { display: flex; align-items: center; gap: 10px; margin: 8px 0; font-size: 11.5px; color: var(--muted); }
  .dash { flex: 1; min-width: 20px; border-top: 1.5px dashed color-mix(in srgb, var(--fg) 28%, transparent); }
  .pill { display: inline-flex; align-items: center; gap: 6px; height: 24px; padding: 0 10px; border: 1px solid var(--line-2); border-radius: 999px; background: var(--bg-1); color: var(--fg); font-weight: 500; }
  .txt { flex: 0 1 auto; }
</style>
