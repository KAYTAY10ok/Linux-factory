<script lang="ts">
  // The whole operating system as a layered architecture diagram (hardware → applications).
  // Every block is a component of the image; selecting it opens its properties.
  import Icon from '../Icon.svelte';
  import PartitionBar from './PartitionBar.svelte';
  import { app, goTo, i18n, issues, openTab, tr } from '../../lib/state.svelte';
  import { exec } from '../../lib/console';
  import type { StackNode } from '../../lib/types';

  const stack = $derived(app.preview?.stack);
  const r = $derived(app.recipe);
  const LAYER_COLOR: Record<string, string> = {
    apps: '#a78bfa', session: '#c084fc', users: '#818cf8', services: '#60a5fa',
    kernel: '#e879f9', boot: '#f0abfc', storage: '#7dd3fc', hardware: '#9b93b0',
  };
  const ICON: Record<string, string> = {
    packs: 'apps', sources: 'package', terminal: 'terminal', startup: 'windows', 'display-manager': 'lock', compositor: 'desktop',
    bar: 'bar', 'shell-widgets': 'widgets', notifications: 'bell', lock: 'lock', look: 'palette', users: 'user', privilege: 'key',
    locale: 'globe', 'security-profile': 'shield', init: 'gear', network: 'network', dns: 'globe', firewall: 'shield', audio: 'volume',
    time: 'clock', journal: 'files', oomd: 'memory', kernel: 'kernel', modules: 'chip', sysctl: 'sliders', lsm: 'shield', uefi: 'firmware',
    bootloader: 'power', initramfs: 'package', cmdline: 'terminal', splash: 'image', disk: 'disk', filesystem: 'folder', encryption: 'lock',
    swap: 'memory', snapshots: 'refresh', cpu: 'cpu', gpu: 'chip', firmware: 'firmware',
  };

  const nodeIssues = (n: StackNode) => issues().filter((i) => i.level !== 'info' && n.keys.some((k) => i.path === k || i.path.startsWith(k + '.') || i.path.startsWith(k)));
  const selected = $derived(stack?.layers.flatMap((l) => l.nodes).find((n) => n.id === app.archNode));
  const selLayer = $derived(stack?.layers.find((l) => l.nodes.some((n) => n.id === app.archNode)));
  const pretty = (p: string) => p.replace(/^mkosi\.extra\/etc\/skel\//, '~/').replace(/^mkosi\.extra\//, '/');

  function pick(n: StackNode) {
    app.archNode = n.id;
    goTo(n.section);
  }
  function key(e: KeyboardEvent) {
    const t = e.target as HTMLElement;
    if (!stack || !app.archNode || app.palette || app.dialog || e.ctrlKey || e.metaKey || e.altKey) return;
    if (t && (t.tagName === 'INPUT' || t.tagName === 'TEXTAREA' || t.tagName === 'SELECT')) return;
    const flat = stack.layers.flatMap((l) => l.nodes);
    const i = flat.findIndex((n) => n.id === app.archNode);
    if (e.key === 'ArrowRight' || e.key === 'ArrowDown') { const n = flat[Math.min(flat.length - 1, i + 1)]; pick(n); e.preventDefault(); }
    if (e.key === 'ArrowLeft' || e.key === 'ArrowUp') { const n = flat[Math.max(0, i - 1)]; pick(n); e.preventDefault(); }
    if (e.key === 'Escape') app.archNode = '';
  }
</script>

<svelte:window onkeydown={key} />

<div class="arch">
  {#if !stack}
    <div class="empty">{app.preview?.error ?? tr('Calcul de l’architecture…', 'Computing the architecture…')}</div>
  {:else}
    <div class="scroll">
      <header class="top">
        <div class="id">
          <div class="nm">{stack.name}</div>
          <div class="sub mono">{app.catalog?.distros[stack.distro]?.name ?? stack.distro} {stack.release} · {stack.arch} · systemd · {r.desktop.environment}</div>
        </div>
        <div class="totals">
          <div class="tot"><b>{stack.layers.length}</b><span>{tr('couches', 'layers')}</span></div>
          <div class="tot"><b>{stack.layers.reduce((a, l) => a + l.nodes.length, 0)}</b><span>{tr('composants', 'components')}</span></div>
          <div class="tot"><b>{stack.totals.packages}</b><span>{tr('paquets', 'packages')}</span></div>
          <div class="tot"><b>{stack.totals.units}</b><span>units systemd</span></div>
          <div class="tot"><b>{stack.totals.files}</b><span>{tr('fichiers', 'files')}</span></div>
          {#if stack.totals.first_boot}<div class="tot"><b>{stack.totals.first_boot}</b><span>{tr('au 1er boot', 'first boot')}</span></div>{/if}
        </div>
      </header>

      <div class="layers">
        {#each stack.layers as l, li (l.id)}
          <section class="layer" style="--lc:{LAYER_COLOR[l.id] ?? 'var(--accent)'}">
            <div class="lhead">
              <span class="idx mono">L{stack.layers.length - li - 1}</span>
              <span class="lt">{i18n(l.title)}</span>
              <span class="ln mono">{l.nodes.length}</span>
            </div>
            <div class="nodes">
              {#each l.nodes as n (n.id)}
                {@const iss = nodeIssues(n)}
                {@const err = iss.some((i) => i.level === 'error')}
                <button class="node" class:on={app.archNode === n.id} class:off={n.off} class:err class:warn={!err && iss.length} onclick={() => pick(n)} ondblclick={() => { pick(n); app.inspectorOpen = true; }} title={i18n(n.detail)}>
                  <span class="nt"><Icon name={ICON[n.id] ?? 'gear'} size={12} /> {i18n(n.title)}{#if iss.length}<span class="flag"><Icon name="alert" size={11} /></span>{/if}</span>
                  <span class="nv mono">{n.value || '—'}</span>
                  <span class="nd">{i18n(n.detail)}</span>
                  <span class="nm2 mono">
                    {#if n.packages.length}<i title={tr('paquets', 'packages')}>pkg {n.packages.length}</i>{/if}
                    {#if n.units.length}<i title="units">unit {n.units.length}</i>{/if}
                    {#if n.files.length}<i title={tr('fichiers', 'files')}>file {n.files.length}</i>{/if}
                  </span>
                </button>
              {/each}
              {#if l.id === 'storage'}
                <div class="disk"><PartitionBar /></div>
              {/if}
            </div>
          </section>
          {#if li < stack.layers.length - 1}<div class="link"><span></span></div>{/if}
        {/each}
      </div>
    </div>

    {#if selected}
      <div class="detail">
        <div class="dh">
          <span class="dl" style="color:{LAYER_COLOR[selLayer?.id ?? ''] ?? 'var(--accent)'}">{selLayer ? i18n(selLayer.title) : ''}</span>
          <Icon name="chevRight" size={11} />
          <b>{i18n(selected.title)}</b>
          <span class="mono val">{selected.value}</span>
          <span class="grow"></span>
          <button class="btn" onclick={() => { goTo(selected.section); app.inspectorOpen = true; }}><Icon name="sliders" size={12} /> {tr('Propriétés', 'Properties')}</button>
          <button class="btn ghost" onclick={() => (app.archNode = '')} aria-label="close"><Icon name="x" size={12} /></button>
        </div>
        <p class="dd">{i18n(selected.detail)}</p>
        <div class="dgrid">
          <div class="dcol">
            <div class="caps">{tr('Clés de la recette', 'Recipe keys')}</div>
            {#each selected.keys as k}
              <button class="key mono" onclick={() => { app.bottom = 'terminal'; exec(`get ${k}`); }} title={`lf get ${k}`}>{k}</button>
            {/each}
          </div>
          <div class="dcol">
            <div class="caps">{tr('Paquets', 'Packages')} <span class="mono">{selected.packages.length}</span></div>
            <div class="chips">{#each selected.packages as p}<span class="chip mono">{p}</span>{:else}<span class="none">—</span>{/each}</div>
          </div>
          <div class="dcol">
            <div class="caps">Units <span class="mono">{selected.units.length}</span></div>
            {#each selected.units as u}<span class="unit mono">{u}</span>{:else}<span class="none">—</span>{/each}
          </div>
          <div class="dcol">
            <div class="caps">{tr('Fichiers générés', 'Generated files')} <span class="mono">{selected.files.length}</span></div>
            {#each selected.files as f}<button class="file mono" onclick={() => openTab('file', f)} title={f}>{pretty(f)}</button>{:else}<span class="none">—</span>{/each}
          </div>
        </div>
      </div>
    {/if}
  {/if}
</div>

<style>
  .arch { display: flex; flex-direction: column; height: 100%; min-height: 0; outline: none; background:
    linear-gradient(var(--bg) 0 0) padding-box,
    var(--bg); }
  .scroll { flex: 1; overflow: auto; min-height: 0; padding: 16px 20px 28px;
    background-image: radial-gradient(circle at 1px 1px, #ffffff0c 1px, transparent 0); background-size: 18px 18px; }
  .empty { padding: 30px; color: var(--muted); }
  .top { display: flex; align-items: flex-end; justify-content: space-between; gap: 20px; flex-wrap: wrap; margin-bottom: 14px; }
  .nm { font-size: 20px; font-weight: 700; letter-spacing: -0.01em; }
  .sub { color: var(--muted); font-size: 11.5px; margin-top: 2px; }
  .totals { display: flex; border: 1px solid var(--line-2); background: var(--bg-1); }
  .tot { display: flex; flex-direction: column; padding: 5px 12px; border-right: 1px solid var(--line); }
  .tot:last-child { border-right: 0; }
  .tot b { font: 600 15px var(--mono); color: var(--accent-2); }
  .tot span { font-size: 10px; color: var(--muted); text-transform: uppercase; letter-spacing: 0.05em; }
  .layers { display: flex; flex-direction: column; }
  .layer { display: grid; grid-template-columns: 132px 1fr; border: 1px solid var(--line-2); background: var(--bg-1); }
  .lhead { display: flex; flex-direction: column; gap: 2px; padding: 8px 10px; border-right: 1px solid var(--line); box-shadow: inset 3px 0 0 var(--lc); background: color-mix(in srgb, var(--lc) 6%, var(--bg-1)); }
  .idx { font-size: 10px; color: var(--lc); }
  .lt { font-size: 12px; font-weight: 700; text-transform: uppercase; letter-spacing: 0.06em; color: var(--fg); }
  .ln { font-size: 10px; color: var(--dim); }
  .nodes { display: flex; flex-wrap: wrap; gap: 6px; padding: 8px; align-items: stretch; }
  .node { display: flex; flex-direction: column; gap: 2px; width: 168px; min-height: 74px; padding: 6px 8px; border: 1px solid var(--line-2); border-top: 2px solid var(--lc); background: var(--bg-2); color: var(--fg); text-align: left; cursor: pointer; position: relative; }
  .node:hover { background: var(--bg-3); border-color: var(--bg-4); border-top-color: var(--lc); }
  .node.on { border-color: var(--accent); border-top-color: var(--accent); box-shadow: 0 0 0 1px var(--accent), 0 6px 20px rgba(139, 92, 246, 0.25); background: color-mix(in srgb, var(--accent) 12%, var(--bg-2)); }
  .node.off { opacity: 0.5; border-style: dashed; border-top-style: solid; }
  .node.err { border-color: color-mix(in srgb, var(--err) 70%, transparent); }
  .nt { display: flex; align-items: center; gap: 5px; font-size: 10px; font-weight: 700; text-transform: uppercase; letter-spacing: 0.05em; color: var(--muted); }
  .nt :global(svg) { color: var(--lc); }
  .flag { margin-left: auto; color: var(--warn); display: flex; }
  .node.err .flag { color: var(--err); }
  .nv { font-size: 12.5px; color: var(--fg); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .nd { font-size: 10.5px; color: var(--muted); line-height: 1.3; display: -webkit-box; -webkit-line-clamp: 2; line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden; }
  .nm2 { display: flex; gap: 6px; margin-top: auto; padding-top: 3px; font-size: 9.5px; color: var(--dim); }
  .nm2 i { font-style: normal; }
  .disk { flex: 1 1 320px; min-width: 260px; padding: 6px 8px; border: 1px dashed var(--line-2); }
  .link { height: 12px; display: flex; padding-left: 66px; }
  .link span { width: 1px; background: repeating-linear-gradient(180deg, var(--line-2) 0 3px, transparent 3px 6px); }
  .detail { flex: 0 0 auto; max-height: 46%; overflow: auto; border-top: 1px solid var(--line-2); background: var(--bg-1); padding: 8px 14px 12px; }
  .dh { display: flex; align-items: center; gap: 8px; font-size: 12.5px; }
  .dh :global(svg) { color: var(--dim); }
  .dl { font-size: 10.5px; font-weight: 700; text-transform: uppercase; letter-spacing: 0.06em; }
  .val { color: var(--accent-2); }
  .grow { flex: 1; }
  .dd { margin: 4px 0 8px; color: var(--muted); font-size: 11.5px; }
  .dgrid { display: grid; grid-template-columns: 1fr 1.4fr 1fr 1.4fr; gap: 14px; }
  .dcol { display: flex; flex-direction: column; gap: 2px; min-width: 0; }
  .dcol .caps { margin-bottom: 3px; }
  .key, .file { border: 0; background: transparent; padding: 1px 0; text-align: left; font-size: 11px; color: var(--accent-2); cursor: pointer; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .key:hover, .file:hover { text-decoration: underline; }
  .file { color: var(--fg-2); }
  .chips { display: flex; flex-wrap: wrap; gap: 3px; }
  .chip { font-size: 10.5px; padding: 1px 5px; background: var(--bg-0); border: 1px solid var(--line); color: var(--fg-2); }
  .unit { font-size: 11px; color: var(--fg-2); }
  .none { color: var(--dim); }
</style>
