<script lang="ts">
  // The system as a classic OS diagram: user mode above a dashed system-call line,
  // kernel mode below it (the kernel, then its subsystems as columns), the boot chain
  // climbing from the firmware to the kernel on the side, and the hardware at the
  // bottom. Arrows say how each layer talks to the next one.
  import Icon from '../Icon.svelte';
  import PartitionBar from './PartitionBar.svelte';
  import { app, i18n, tr } from '../../lib/state.svelte';
  import { RISK, atLeast, riskLabel } from '../../lib/knobs';
  import { isLow, layerColor, nodeChanged, nodeIcon, nodeIssues, nodeSetRisk } from '../../lib/arch';
  import type { Stack, StackLayer, StackNode } from '../../lib/types';

  let { stack, onpick }: { stack: Stack; onpick: (n: StackNode) => void } = $props();

  const L = (id: string) => stack.layers.find((l) => l.id === id);
  const index = (l: StackLayer) => stack.layers.length - stack.layers.indexOf(l) - 1;
  // User space: the layers stacked on top, then the two that sit side by side.
  const PAIR = ['users', 'services'];
  const userTop = $derived(stack.layers.filter((l) => l.zone === 'user' && !PAIR.includes(l.id)));
  const pair = $derived(PAIR.map(L).filter((l): l is StackLayer => !!l));
  const kernel = $derived(L('kernel'));
  const kernelCore = $derived(kernel?.nodes.find((n) => n.id === 'kernel'));
  const kernelParts = $derived(kernel?.nodes.filter((n) => n.id !== 'kernel') ?? []);
  const boot = $derived(L('boot'));
  const storage = $derived(L('storage'));
  const hw = $derived(L('hardware'));
  const firmware = $derived(hw?.nodes.find((n) => n.id === 'firmware'));
  const devices = $derived(hw?.nodes.filter((n) => n.id !== 'firmware') ?? []);
  // Any layer this view has no place for is still shown, under the kernel.
  const known = ['kernel', 'boot', 'storage', 'hardware'];
  const others = $derived(stack.layers.filter((l) => l.zone !== 'user' && !known.includes(l.id)));
</script>

{#snippet node(n: StackNode, l: StackLayer, kind: 'chip' | 'col' | 'bar' = 'chip')}
  {@const iss = nodeIssues(n)}
  {@const err = iss.some((i) => i.level === 'error')}
  {@const setRisk = nodeSetRisk(n)}
  <button
    class="node {kind}"
    class:on={app.archNode === n.id}
    class:off={n.off}
    class:err
    class:warn={!err && iss.length}
    style="--lc:{layerColor(l.id)}"
    data-node={n.id}
    onclick={() => onpick(n)}
    ondblclick={() => { onpick(n); app.inspectorOpen = true; }}
    title={i18n(n.detail)}
  >
    <span class="nt">
      <span class="ic"><Icon name={nodeIcon(n.id)} size={kind === 'col' ? 15 : 13} /></span>
      <span class="ttl">{i18n(n.title)}</span>
      {#if iss.length}<span class="flag"><Icon name="alert" size={12} /></span>{/if}
      {#if nodeChanged(n)}<span class="mod" style="background:{atLeast(setRisk, 'medium') ? RISK[setRisk].color : 'var(--accent-2)'}" title={tr('modifié', 'changed')}></span>{/if}
      <span class="pip" style="background:{RISK[n.risk.level].color}" title={riskLabel(n.risk.level)}></span>
    </span>
    <span class="nv mono">{n.value || '—'}</span>
    {#if kind !== 'chip'}<span class="nd">{i18n(n.detail)}</span>{/if}
  </button>
{/snippet}

{#snippet head(l: StackLayer)}
  <header class="gh">
    <span class="sq"></span>
    <span class="gt">{i18n(l.title)}</span>
    <span class="gi mono">L{index(l)}</span>
    <span class="risk" style="--rc:{RISK[l.risk].color}">{#if atLeast(l.risk, 'high')}<Icon name="warn" size={11} />{/if}{riskLabel(l.risk)}</span>
    {#if isLow(l)}
      <button class="lock" class:open={app.unlocked[l.zone]} onclick={() => (app.unlocked[l.zone] = !app.unlocked[l.zone])}
        title={app.unlocked[l.zone] ? tr('Reverrouiller', 'Lock again') : tr('Verrouillée : sélectionne un composant pour lire les risques', 'Locked: select a component to read the risks')}>
        <Icon name="lock" size={11} /> {app.unlocked[l.zone] ? tr('ouverte', 'unlocked') : tr('verrouillée', 'locked')}
      </button>
    {/if}
  </header>
{/snippet}

{#snippet group(l: StackLayer)}
  <section class="group" class:low={isLow(l)} style="--lc:{layerColor(l.id)}" data-layer={l.id}>
    {@render head(l)}
    <div class="chips">
      {#each l.nodes as n (n.id)}{@render node(n, l)}{/each}
    </div>
  </section>
{/snippet}

{#snippet link(label: string, count = 1, color = 'var(--dim)')}
  <div class="link" style="--k:{color}">
    {#each Array(count) as _, i (i)}
      <svg width="12" height="30" viewBox="0 0 12 30" aria-hidden="true"><path d="M6 3v24M2 7l4-4 4 4M2 23l4 4 4-4" /></svg>
    {/each}
    {#if label}<span class="lk" class:side={count === 1}><i></i>{label}</span>{/if}
  </div>
{/snippet}

<div class="diagram">
  <div class="mode">{tr('Mode utilisateur', 'User mode')}<span>{tr('programmes, services, session', 'programs, services, session')}</span></div>

  {#each userTop as l, i (l.id)}
    {#if i > 0}{@render link(l.id === 'session' || userTop[i - 1].id === 'apps' ? 'Wayland' : '', 2)}{/if}
    {@render group(l)}
  {/each}

  {#if pair.length}
    {#if userTop.length}{@render link('D-Bus · systemd-logind', 2)}{/if}
    <div class="pair" class:two={pair.length === 2}>
      {#each pair as l, i (l.id)}
        {#if i > 0}
          <div class="hlink" aria-hidden="true">
            <svg width="44" height="12" viewBox="0 0 44 12"><path d="M3 6h38M7 2L3 6l4 4M37 2l4 4-4 4" /></svg>
            <span>PAM · polkit</span>
          </div>
        {/if}
        {@render group(l)}
      {/each}
    </div>
  {/if}

  <div class="syscall">
    <span class="dash"></span>
    <span class="sc"><Icon name="split" size={12} /> {tr('appels système', 'system calls')} <em class="mono">syscalls · /proc · /sys · /dev</em></span>
    <span class="dash"></span>
  </div>
  <div class="mode">{tr('Mode noyau', 'Kernel mode')}<span>{tr('le noyau et ce qu’il pilote · verrouillé par défaut', 'the kernel and what it drives · locked by default')}</span></div>

  <div class="lower" class:noboot={!boot}>
    <div class="main">
      {#if kernel}
        <section class="group kbox" class:low={isLow(kernel)} style="--lc:{layerColor('kernel')}" data-layer="kernel">
          {@render head(kernel)}
          {#if kernelCore}<div class="core">{@render node(kernelCore, kernel, 'bar')}</div>{/if}
          {#if kernelParts.length}
            <div class="cols" style="--n:{Math.min(kernelParts.length, 7)};--n2:{kernelParts.length > 4 ? Math.ceil(kernelParts.length / 2) : kernelParts.length}">
              {#each kernelParts as n (n.id)}{@render node(n, kernel, 'col')}{/each}
            </div>
          {/if}
        </section>
      {/if}
      {#each others as l (l.id)}{@render link('', 2)}{@render group(l)}{/each}
      {#if storage}
        {@render link(tr('VFS · pilotes de blocs', 'VFS · block drivers'), 2, layerColor('storage'))}
        <section class="group" class:low={isLow(storage)} style="--lc:{layerColor('storage')}" data-layer="storage">
          {@render head(storage)}
          <div class="chips">
            {#each storage.nodes as n (n.id)}{@render node(n, storage)}{/each}
          </div>
          <div class="disk"><PartitionBar /></div>
        </section>
      {/if}
      {#if firmware && hw}
        {@render link(tr('pilotes · interruptions · DMA', 'drivers · interrupts · DMA'), 2, layerColor('hardware'))}
        <div class="fw" style="--lc:{layerColor('hardware')}">{@render node(firmware, hw, 'bar')}</div>
      {/if}
    </div>

    {#if boot}
      <aside class="group boot" class:low={isLow(boot)} style="--lc:{layerColor('boot')}" data-layer="boot">
        {@render head(boot)}
        <div class="loads"><svg width="26" height="12" viewBox="0 0 26 12" aria-hidden="true"><path d="M24 6H3M7 2L3 6l4 4" /></svg>{tr('charge le noyau', 'loads the kernel')}</div>
        <div class="chain">
          {#each boot.nodes as n, i (n.id)}
            {@render node(n, boot)}
            {#if i < boot.nodes.length - 1}<svg class="up" width="12" height="18" viewBox="0 0 12 18" aria-hidden="true"><path d="M6 16V3M2 7l4-4 4 4" /></svg>{/if}
          {/each}
        </div>
        <div class="from">{tr('au démarrage, depuis le micrologiciel', 'at power-on, from the firmware')}</div>
      </aside>
    {/if}
  </div>

  {#if hw}
    {@render link('', 4, layerColor('hardware'))}
    <section class="metal" style="--lc:{layerColor('hardware')}" data-layer="hardware">
      <div class="mt">{i18n(hw.title)}<span class="mono">L{index(hw)}</span></div>
      <div class="devs">
        {#each devices as n (n.id)}{@render node(n, hw)}{/each}
        <span class="dev"><Icon name="memory" size={14} /> RAM</span>
        <span class="dev"><Icon name="disk2" size={14} /> {tr('Disque', 'Disk')}</span>
        <span class="dev"><Icon name="wifi" size={14} /> {tr('Réseau', 'Network')}</span>
        <span class="dev"><Icon name="usb" size={14} /> USB</span>
      </div>
      <div class="mnote">{tr('Linux Factory ne modifie jamais le micrologiciel ni le matériel.', 'Linux Factory never changes the firmware or the hardware.')}</div>
    </section>
  {/if}
</div>

<style>
  .diagram { max-width: 1180px; margin: 0 auto; display: flex; flex-direction: column; }
  .mode { display: flex; align-items: baseline; gap: 10px; margin: 2px 0 10px; font-size: 13px; font-weight: 600; color: var(--fg); }
  .mode span { font-size: 11.5px; font-weight: 400; color: var(--muted); }

  .group { display: flex; flex-direction: column; gap: 8px; padding: 10px; border: 1px solid color-mix(in srgb, var(--lc) 26%, var(--line-2)); border-radius: var(--r-xl);
    background: linear-gradient(180deg, color-mix(in srgb, var(--lc) 7%, var(--bg-1)), color-mix(in srgb, var(--lc) 2%, var(--bg-1))); min-width: 0; }
  .gh { display: flex; align-items: center; flex-wrap: wrap; gap: 6px 8px; min-height: 20px; }
  .sq { width: 8px; height: 8px; border-radius: 2px; background: var(--lc); box-shadow: 0 0 0 3px color-mix(in srgb, var(--lc) 18%, transparent); flex: 0 0 auto; }
  .gt { font-size: 12.5px; font-weight: 600; color: var(--fg); white-space: nowrap; }
  /* The layer number pushes the risk and the lock to the right, or to the next line. */
  .gi { flex: 1 0 auto; }
  .gi { font-size: 10.5px; color: var(--dim); }
    .risk { white-space: nowrap; flex: 0 0 auto; display: inline-flex; align-items: center; gap: 4px; height: 20px; padding: 0 8px; border-radius: 999px; font-size: 11px; color: var(--rc); background: color-mix(in srgb, var(--rc) 11%, transparent); }
  .lock { white-space: nowrap; flex: 0 0 auto; display: inline-flex; align-items: center; gap: 4px; height: 22px; padding: 0 8px; border: 1px solid var(--line-2); border-radius: 999px; background: var(--bg-0); color: var(--muted); font-size: 11px; cursor: pointer; }
  .lock:hover { color: var(--fg); border-color: var(--bg-4); }
  .lock.open { color: var(--warn); border-color: color-mix(in srgb, var(--warn) 45%, transparent); }
  .chips { display: flex; flex-wrap: wrap; gap: 6px; }

  .node { display: flex; flex-direction: column; gap: 3px; flex: 1 1 150px; max-width: 240px; min-width: 0; padding: 7px 9px 8px; border: 1px solid var(--line-2); border-radius: var(--r-lg);
    background: var(--bg-2); color: var(--fg); text-align: left; cursor: pointer; box-shadow: var(--shadow-sm); transition: border-color 0.12s, background 0.12s, box-shadow 0.12s; }
  .node:hover { background: var(--bg-3); border-color: var(--bg-4); }
  .node.on { border-color: var(--accent); background: color-mix(in srgb, var(--accent) 12%, var(--bg-2)); box-shadow: var(--ring); }
  .node.off { opacity: 0.55; border-style: dashed; box-shadow: none; }
  .node.err { border-color: color-mix(in srgb, var(--err) 65%, transparent); }
  .nt { display: flex; align-items: center; gap: 6px; min-width: 0; font-size: 11.5px; font-weight: 500; color: var(--fg-2); }
  .ic { display: grid; place-items: center; width: 20px; height: 20px; border-radius: 5px; color: var(--lc); background: color-mix(in srgb, var(--lc) 14%, transparent); flex: 0 0 auto; }
  .ttl { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .flag { display: flex; color: var(--warn); }
  .node.err .flag { color: var(--err); }
  .mod { width: 6px; height: 6px; border-radius: 50%; flex: 0 0 auto; }
  .pip { width: 7px; height: 7px; border-radius: 50%; margin-left: auto; flex: 0 0 auto; }
  .nv { font-size: 12px; color: var(--fg); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; padding-left: 26px; }
  .nd { font-size: 11px; color: var(--muted); line-height: 1.35; display: -webkit-box; -webkit-line-clamp: 2; line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden; padding-left: 26px; }
  .node.bar { max-width: none; flex-direction: row; align-items: center; gap: 12px; padding: 8px 10px; }
  .node.bar .nt { flex: 0 0 auto; font-size: 12px; color: var(--fg); }
  .node.bar .nv, .node.bar .nd { padding-left: 0; }
  .node.bar .nd { -webkit-line-clamp: 1; line-clamp: 1; flex: 1; }
  .node.bar .pip { margin-left: 6px; }
  .node.col { max-width: none; min-height: 96px; padding: 9px 9px 10px; }
  .node.col .ic { width: 24px; height: 24px; border-radius: 6px; }
  .node.col .ttl { white-space: normal; line-height: 1.3; }
  .node.col .nv, .node.col .nd { padding-left: 0; }

  .link { position: relative; display: flex; justify-content: space-evenly; align-items: center; height: 34px; color: var(--k); }
  .link svg path, .hlink svg path, .loads svg path, .up path { fill: none; stroke: currentColor; stroke-width: 1.5; stroke-linecap: round; stroke-linejoin: round; }
  .lk { position: absolute; left: 50%; top: 50%; transform: translate(-50%, -50%); display: inline-flex; align-items: center; gap: 6px; height: 22px; padding: 0 10px; border: 1px solid var(--line-2); border-radius: 999px; background: var(--bg-1); color: var(--fg-2); font-size: 11px; white-space: nowrap; }
  .lk.side { transform: translate(18px, -50%); }
  .lk i { width: 7px; height: 7px; border-radius: 50%; background: var(--k); }

  .pair { display: grid; grid-template-columns: 1fr; gap: 0; align-items: stretch; }
  .pair.two { grid-template-columns: minmax(0, 1fr) 78px minmax(0, 1.9fr); }
  .hlink { display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 4px; color: var(--dim); font-size: 10.5px; text-align: center; }
  .hlink span { color: var(--muted); }

  .syscall { display: flex; align-items: center; gap: 10px; margin: 18px 0 14px; }
  .dash { flex: 1; height: 0; border-top: 1.5px dashed color-mix(in srgb, var(--fg) 30%, transparent); }
  .sc { display: inline-flex; align-items: center; gap: 7px; height: 26px; padding: 0 12px; border: 1px solid var(--line-2); border-radius: 999px; background: var(--bg-1); color: var(--fg); font-size: 12px; font-weight: 500; }
  .sc em { font-style: normal; font-size: 11px; font-weight: 400; color: var(--muted); }

  .lower { display: grid; grid-template-columns: minmax(0, 1fr) 236px; gap: 14px; align-items: stretch; }
  .lower.noboot { grid-template-columns: minmax(0, 1fr); }
  .main { display: flex; flex-direction: column; min-width: 0; }
  /* The kernel box stands out like the kernel block of the textbook diagrams. */
  .kbox { box-shadow: 6px 6px 0 -1px color-mix(in srgb, var(--lc) 16%, var(--bg-0)), 6px 6px 0 0 color-mix(in srgb, var(--lc) 28%, transparent); }
  .core { display: flex; }
  .core > :global(.node) { flex: 1; }
  .kbox { container-type: inline-size; }
  .cols { display: grid; grid-template-columns: repeat(var(--n2), minmax(0, 1fr)); gap: 6px; }
  @container (min-width: 860px) { .cols { grid-template-columns: repeat(var(--n), minmax(0, 1fr)); } }
  .disk { padding: 2px 0 0; }
  .fw { display: flex; }
  .fw > :global(.node) { flex: 1; border-color: color-mix(in srgb, var(--lc) 35%, var(--line-2)); background: color-mix(in srgb, var(--lc) 8%, var(--bg-2)); }

  .boot { gap: 6px; }
  .loads { display: flex; align-items: center; gap: 6px; color: var(--lc); font-size: 11px; margin-left: -30px; }
  .loads svg { flex: 0 0 auto; }
  .chain { display: flex; flex-direction: column-reverse; align-items: stretch; gap: 0; flex: 1; justify-content: flex-start; }
  .chain > :global(.node) { max-width: none; flex: 0 0 auto; }
  .up { align-self: center; color: var(--lc); margin: 2px 0; }
  .from { font-size: 11px; color: var(--muted); text-align: center; }

  .metal { display: flex; flex-direction: column; align-items: center; gap: 10px; padding: 16px 48px 14px; border: 1px solid color-mix(in srgb, var(--lc) 35%, var(--line-2)); border-radius: 999px;
    background: radial-gradient(ellipse at center, color-mix(in srgb, var(--lc) 12%, var(--bg-1)), var(--bg-1) 70%); }
  .mt { display: flex; align-items: baseline; gap: 8px; font-size: 12.5px; font-weight: 600; color: var(--lc); }
  .mt span { font-size: 10.5px; color: var(--dim); font-weight: 400; }
  .devs { display: flex; flex-wrap: wrap; justify-content: center; align-items: center; gap: 8px 16px; width: 100%; }
  .devs > :global(.node) { flex: 0 1 190px; }
  .dev { display: inline-flex; align-items: center; gap: 6px; color: var(--muted); font-size: 12px; }
  .mnote { font-size: 11px; color: var(--dim); }

  @media (max-width: 1100px) {
    .lower { grid-template-columns: minmax(0, 1fr); }
    .loads { margin-left: 0; }
    .pair.two { grid-template-columns: minmax(0, 1fr); }
    .hlink { flex-direction: row; padding: 6px 0; }
    .hlink svg { transform: rotate(90deg); }
    .cols { grid-template-columns: repeat(auto-fill, minmax(150px, 1fr)); }
  }
</style>
