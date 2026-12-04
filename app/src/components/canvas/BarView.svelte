<script lang="ts">
  import Icon from '../Icon.svelte';
  import { app, now, palette, tr } from '../../lib/state.svelte';
  import { dropzone, dropIndex, startDrag, drag } from '../../lib/drag.svelte';
  import { MODULES, placeModule, type Zone } from '../../lib/modules';
  import { SONGS } from '../../lib/sim';

  let { occupied = [] as number[] }: { occupied?: number[] } = $props();

  const r = $derived(app.recipe);
  const bar = $derived(r.bar);
  const p = $derived(palette());
  const radius = $derived(Math.min(r.appearance.windows.rounding, bar.height / 2));
  const fs = $derived(Math.round(r.appearance.fonts.ui_size * 1.3));
  const vertical = $derived(bar.position === 'left' || bar.position === 'right');
  const selected = $derived(app.selected?.kind === 'bar');
  const gap = $derived(bar.style === 'floating' ? r.appearance.windows.gaps_out : 0);

  let zoneEls: Record<string, HTMLElement> = $state({});
  const pad = (n: number) => String(n).padStart(2, '0');
  const clock = $derived.by(() => {
    const h = now.date.getHours();
    const m = pad(now.date.getMinutes());
    return bar.clock_24h ? `${pad(h)}:${m}` : `${((h + 11) % 12) + 1}:${m} ${h < 12 ? 'AM' : 'PM'}`;
  });
  const date = $derived(now.date.toLocaleDateString(app.lang, { weekday: 'short', day: 'numeric', month: 'short' }));

  function text(m: string): string {
    switch (m) {
      case 'clock': return clock;
      case 'date': return date;
      case 'weather': return '18°';
      case 'cpu': return '12%';
      case 'memory': return '3.1G';
      case 'temperature': return '48°C';
      case 'disk': return '41%';
      case 'network': return tr('Maison', 'Home');
      case 'volume': return '65%';
      case 'battery': return '87%';
      case 'backlight': return '70%';
      case 'keyboard-layout': return (r.keybinds.keyboard_layout || r.base.keymap || 'us').slice(0, 2).toUpperCase();
      case 'media': return `${SONGS[0].artist} — ${SONGS[0].title}`;
      case 'window-title': return `${r.desktop.terminal} — ~`;
      default: return '';
    }
  }

  function onDrop(zone: Zone) {
    return (d: any, pos: { x: number; y: number; el: HTMLElement }) => {
      const index = dropIndex(pos.el, pos.x, pos.y, vertical);
      placeModule(r.bar, d.payload.module, zone, index, d.payload.from);
    };
  }
</script>

{#snippet moduleView(m: string, zone: Zone, i: number)}
  <div
    class="mod"
    data-index={i}
    class:pill={bar.style === 'pills'}
    style="--r:{radius}px; background:{bar.style === 'pills' ? p.surface : 'transparent'}"
    onpointerdown={(e) => {
      e.stopPropagation();
      startDrag(e, { type: 'bar-module', payload: { module: m, from: { zone, index: i } }, label: m });
    }}
    role="button"
    tabindex="-1"
    title={app.lang === 'fr' ? MODULES[m]?.fr : MODULES[m]?.en}
  >
    {#if m === 'workspaces'}
      {#each [1, 2, 3, 4, 5] as n}
        <span class="ws" class:active={n === app.workspace} class:busy={occupied.includes(n)} style="--a:{p.accent}; --m:{p.muted}"
          >{n}</span
        >
      {/each}
    {:else if m === 'tray'}
      <span class="tray"><i style="background:{p.accent2}"></i><i style="background:{p.muted}"></i><i style="background:{p.accent}"></i></span>
    {:else}
      {#if m === 'launcher' || !['clock', 'date', 'window-title'].includes(m)}
        <span class="ic" style="color:{m === 'launcher' ? p.accent : p.accent2}"><Icon name={MODULES[m]?.icon ?? 'info'} size={fs + 2} /></span>
      {/if}
      {#if text(m)}<span class="tx" class:title={m === 'window-title'} class:strong={m === 'clock'}>{text(m)}</span>{/if}
    {/if}
  </div>
{/snippet}

<div
  class="bar {bar.position} {bar.style}"
  class:vertical
  class:selected
  style="--h:{bar.height}px; --gap:{gap}px; --mg:{bar.margin}px; --r:{radius}px; color:{p.foreground}; font-size:{fs}px;
         --bg:{bar.style === 'solid' || bar.style === 'floating' ? p.background + 'e6' : 'transparent'}; --line:{p.accent}"
  onpointerdown={() => {
    app.selected = { kind: 'bar' };
    app.section = 'bar';
  }}
  role="toolbar"
  tabindex="-1"
>
  {#each ['left', 'center', 'right'] as const as zone}
    <div class="zone {zone}" class:hot={drag.active && drag.data?.type === 'bar-module'} class:over={drag.over != null && drag.over === zoneEls[zone]} bind:this={zoneEls[zone]} use:dropzone={{ accept: ['bar-module'], onDrop: onDrop(zone) }}>
      {#each bar[zone] as m, i (m + i)}
        {@render moduleView(m, zone, i)}
      {/each}
    </div>
  {/each}
</div>

<style>
  .bar {
    position: absolute; display: grid; grid-template-columns: 1fr auto 1fr; align-items: center; gap: 8px;
    left: calc(var(--gap) + var(--mg)); right: calc(var(--gap) + var(--mg)); height: var(--h);
    padding: 0 8px; background: var(--bg); z-index: 30; cursor: pointer; box-sizing: border-box;
  }
  .bar.top { top: calc(var(--gap) + var(--mg)); }
  .bar.bottom { bottom: calc(var(--gap) + var(--mg)); }
  .bar.floating { border-radius: var(--r); box-shadow: 0 6px 24px rgba(0, 0, 0, 0.35); }
  .bar.pills { padding: 0 calc(var(--gap) + 6px); }
  .bar.vertical { top: calc(var(--gap) + var(--mg)); bottom: calc(var(--gap) + var(--mg)); width: var(--h); height: auto;
    grid-template-columns: none; grid-template-rows: 1fr auto 1fr; padding: 8px 0; }
  .bar.left { left: calc(var(--gap) + var(--mg)); right: auto; }
  .bar.right { right: calc(var(--gap) + var(--mg)); left: auto; }
  .bar.selected { outline: 2px dashed var(--line); outline-offset: 2px; }
  .zone { display: flex; align-items: center; gap: 6px; min-width: 40px; height: 100%; border-radius: 8px; }
  .vertical .zone { flex-direction: column; height: auto; min-height: 40px; width: 100%; }
  .zone.left { justify-content: flex-start; }
  .zone.right { justify-content: flex-end; }
  .zone.center { justify-content: center; }
  .zone.hot { outline: 1px dashed rgba(255, 255, 255, 0.35); }
  .zone.over { background: rgba(255, 255, 255, 0.12); }
  .mod { display: flex; align-items: center; gap: 6px; height: calc(var(--h) - 8px); padding: 0 6px; white-space: nowrap; cursor: grab; }
  .mod.pill { border-radius: var(--r); padding: 0 12px; }
  .vertical .mod { height: auto; padding: 6px 0; flex-direction: column; }
  .ic { display: flex; }
  .tx.title { opacity: 0.85; max-width: 320px; overflow: hidden; text-overflow: ellipsis; }
  .tx.strong { font-weight: 700; }
  .ws { width: 1.5em; text-align: center; border-radius: 99px; color: var(--m); font-weight: 600; }
  .ws.busy { color: inherit; }
  .ws.active { background: var(--a); color: #111; }
  .tray { display: flex; gap: 5px; }
  .tray i { width: 10px; height: 10px; border-radius: 3px; display: block; }
</style>
