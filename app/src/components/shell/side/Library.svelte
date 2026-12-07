<script lang="ts">
  // Asset library: themes, wallpapers, widgets and bar modules to drag onto the desktop.
  import Icon from '../../Icon.svelte';
  import Section from '../../ui/Section.svelte';
  import { app, applyTheme, i18n, openTab, tr, wallpaperUrl } from '../../../lib/state.svelte';
  import { startDrag } from '../../../lib/drag.svelte';
  import { MODULES, WIDGETS, newWidgetId } from '../../../lib/modules';
  import type { Theme } from '../../../lib/types';

  const r = $derived(app.recipe);
  let thumbs: Record<string, string> = $state({});
  $effect(() => {
    for (const t of app.catalog?.themes ?? []) wallpaperUrl(t.appearance.wallpaper).then((u) => (thumbs[`t:${t.theme.id}`] = u));
    for (const w of app.catalog?.wallpapers ?? []) wallpaperUrl(`builtin:${w.id}`).then((u) => (thumbs[`w:${w.id}`] = u));
  });

  async function pickTheme(t: Theme) {
    if (t.theme.id === r.appearance.theme) return;
    if (!confirm(tr(`Appliquer « ${i18n(t.theme.name)} » ? L’apparence, la barre, les widgets et la scène seront remplacés (le système et les logiciels sont conservés).`, `Apply “${i18n(t.theme.name)}”? Look, bar, widgets and scene will be replaced (system and software are kept).`))) return;
    await applyTheme(t.theme.id);
    openTab('desktop');
  }
  function addWidget(kind: string) {
    const d = WIDGETS[kind];
    const id = newWidgetId(r, kind);
    r.widgets.push({ id, kind, style: 'glass', options: {}, w: d.w, h: d.h, x: 0.5 - d.w / 2, y: 0.5 - d.h / 2 });
    app.selected = { kind: 'widget', id };
    app.section = 'widgets';
    openTab('desktop');
  }
  const used = $derived(new Set([...r.bar.left, ...r.bar.center, ...r.bar.right]));
  const name = (m: { fr: string; en: string }) => (app.lang === 'fr' ? m.fr : m.en);
</script>

<Section title={tr('Thèmes', 'Themes')} count={app.catalog?.themes.length}>
  <div class="themes">
    {#each app.catalog?.themes ?? [] as t (t.theme.id)}
      {@const c = t.appearance.colors}
      <button class="theme" class:on={t.theme.id === r.appearance.theme} onclick={() => pickTheme(t)} title={i18n(t.theme.desc)}>
        <span class="tthumb" style="background-image:url({thumbs[`t:${t.theme.id}`] ?? ''}); background-color:{c.background}"></span>
        <span class="tname">{i18n(t.theme.name)}<small>{t.theme.inspired_by}</small></span>
        <span class="sw">{#each [c.background, c.surface, c.accent, c.accent2, c.urgent] as col}<i style="background:{col}"></i>{/each}</span>
      </button>
    {/each}
  </div>
</Section>

<Section title={tr('Fonds d’écran', 'Wallpapers')} count={app.catalog?.wallpapers.length}>
  <div class="walls">
    {#each app.catalog?.wallpapers ?? [] as w}
      <button class="wall" class:on={r.appearance.wallpaper === `builtin:${w.id}`} style="background-image:url({thumbs[`w:${w.id}`] ?? ''})" title={w.name} onclick={() => (r.appearance.wallpaper = `builtin:${w.id}`)} aria-label={w.name}></button>
    {/each}
  </div>
</Section>

<Section title={tr('Widgets', 'Widgets')} hint={tr('Glisse sur le bureau ou clique pour ajouter.', 'Drag onto the desktop or click to add.')}>
  <div class="tiles">
    {#each Object.entries(WIDGETS) as [k, w]}
      <button class="tile" onpointerdown={(e) => { openTab('desktop'); startDrag(e, { type: 'widget-kind', payload: k, label: name(w) }); }} onclick={() => addWidget(k)}>
        <Icon name={w.icon} size={16} /><span>{name(w)}</span>
      </button>
    {/each}
  </div>
</Section>

<Section title={tr('Modules de barre', 'Bar modules')} hint={tr('Glisse un module sur la barre de l’aperçu.', 'Drag a module onto the preview bar.')}>
  <div class="tiles">
    {#each Object.entries(MODULES) as [k, m]}
      <button class="tile" class:used={used.has(k)} onpointerdown={(e) => { openTab('desktop'); startDrag(e, { type: 'bar-module', payload: { module: k }, label: name(m) }); }}>
        <Icon name={m.icon} size={16} /><span>{name(m)}</span>
      </button>
    {/each}
  </div>
</Section>

<style>
  .themes { display: flex; flex-direction: column; margin: -8px -10px -10px; }
  .theme { display: grid; grid-template-columns: 48px 1fr; grid-template-rows: auto auto; column-gap: 9px; row-gap: 3px; padding: 6px 10px; border: 0; border-bottom: 1px solid var(--line); background: transparent; color: var(--fg); cursor: pointer; text-align: left; }
  .theme:hover { background: var(--bg-3); }
  .theme.on { background: var(--accent-bg); box-shadow: inset 2px 0 0 var(--accent); }
  .tthumb { grid-row: span 2; width: 48px; height: 30px; background-size: cover; background-position: center; border: 1px solid var(--line-2); }
  .tname { font-size: 12px; font-weight: 600; display: flex; align-items: baseline; gap: 6px; min-width: 0; white-space: nowrap; overflow: hidden; }
  .tname small { font-weight: 400; color: var(--dim); font-size: 10.5px; overflow: hidden; text-overflow: ellipsis; }
  .sw { display: flex; gap: 2px; }
  .sw i { width: 14px; height: 6px; }
  .walls { display: grid; grid-template-columns: repeat(3, 1fr); gap: 4px; }
  .wall { aspect-ratio: 16 / 10; border: 1px solid var(--line-2); background-color: var(--bg-0); background-size: cover; background-position: center; cursor: pointer; padding: 0; }
  .wall:hover { border-color: var(--fg-2); }
  .wall.on { border-color: var(--accent); box-shadow: inset 0 0 0 1px var(--accent); }
  .tiles { display: grid; grid-template-columns: repeat(2, 1fr); gap: 3px; }
  .tile { display: flex; align-items: center; gap: 7px; height: 28px; padding: 0 8px; border: 1px solid var(--line); background: var(--bg-2); color: var(--fg); font-size: 11.5px; cursor: grab; text-align: left; white-space: nowrap; overflow: hidden; }
  .tile span { overflow: hidden; text-overflow: ellipsis; }
  .tile :global(svg) { color: var(--accent-2); flex: 0 0 auto; }
  .tile:hover { border-color: var(--accent-line); background: var(--bg-3); }
  .tile.used { opacity: 0.55; }
</style>
