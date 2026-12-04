<script lang="ts">
  import { app, applyTheme, i18n, tr, wallpaperUrl } from '../../lib/state.svelte';
  import type { Theme } from '../../lib/types';

  let thumbs: Record<string, string> = $state({});
  $effect(() => {
    for (const t of app.catalog?.themes ?? []) {
      wallpaperUrl(t.appearance.wallpaper).then((u) => (thumbs[t.theme.id] = u));
    }
  });

  async function pick(t: Theme) {
    if (t.theme.id === app.recipe.appearance.theme) return;
    if (!confirm(tr(`Appliquer « ${i18n(t.theme.name)} » ? L'apparence, la barre, les widgets et la scène de démarrage seront remplacés (le système et les applications sont conservés).`, `Apply “${i18n(t.theme.name)}”? Look, bar, widgets and startup scene will be replaced (system and apps are kept).`))) return;
    await applyTheme(t.theme.id);
  }
</script>

<div class="intro">
  <h2>{tr('Thèmes', 'Themes')}</h2>
  <p>{tr('Point de départ complet : couleurs, barre, widgets, fenêtres. Tout reste modifiable ensuite.', 'A complete starting point: colors, bar, widgets, windows. Everything stays editable.')}</p>
</div>

<div class="grid">
  {#each app.catalog?.themes ?? [] as t (t.theme.id)}
    {@const c = t.appearance.colors}
    {@const active = t.theme.id === app.recipe.appearance.theme}
    <button class="card" class:active onclick={() => pick(t)}>
      <div class="thumb" style="background-image:url({thumbs[t.theme.id] ?? ''}); background-color:{c.background}">
        <div class="mini-bar" class:bottom={t.bar.position === 'bottom'} style="background:{t.bar.style === 'pills' ? 'transparent' : c.background + 'cc'}">
          {#each [0, 1, 2] as i}<span style="background:{t.bar.style === 'pills' ? c.surface : c.muted}; width:{[22, 12, 30][i]}%"></span>{/each}
        </div>
        {#each t.startup.slice(0, 3) as _, i}
          <div class="mini-win" style="border-color:{t.appearance.windows.border_active[0] ?? c.accent}; border-radius:{Math.min(t.appearance.windows.rounding / 3, 6)}px; background:{c.background}cc;
            left:{[6, 52, 52][i]}%; top:{[22, 22, 60][i]}%; width:{[42, 42, 42][i]}%; height:{[68, 32, 30][i]}%"></div>
        {/each}
        {#if t.dock.enabled}<div class="mini-dock" style="background:{c.surface}aa"></div>{/if}
      </div>
      <div class="meta">
        <div class="name">{i18n(t.theme.name)} {#if active}<span class="badge">{tr('actif', 'active')}</span>{/if}</div>
        <div class="desc">{i18n(t.theme.desc)}</div>
        <div class="sw">
          {#each [c.background, c.surface, c.accent, c.accent2, c.urgent, c.foreground] as col}<span style="background:{col}"></span>{/each}
        </div>
      </div>
    </button>
  {/each}
</div>

<style>
  .intro { padding: 14px 14px 4px; }
  h2 { margin: 0 0 4px; font-size: 16px; }
  p { margin: 0; color: var(--muted); font-size: 12.5px; line-height: 1.45; }
  .grid { display: grid; grid-template-columns: 1fr; gap: 12px; padding: 12px 14px 20px; }
  .card { all: unset; cursor: pointer; border-radius: 12px; overflow: hidden; border: 1px solid var(--line); background: var(--bg-2); transition: transform 0.12s, border-color 0.12s; }
  .card:hover { transform: translateY(-2px); border-color: var(--line-2); }
  .card.active { border-color: var(--accent); box-shadow: 0 0 0 1px var(--accent); }
  .thumb { position: relative; aspect-ratio: 16 / 8; background-size: cover; background-position: center; }
  .mini-bar { position: absolute; left: 3%; right: 3%; top: 4%; height: 8%; display: flex; gap: 4px; align-items: center; padding: 0 4px; border-radius: 4px; justify-content: space-between; }
  .mini-bar.bottom { top: auto; bottom: 4%; }
  .mini-bar span { height: 60%; border-radius: 3px; }
  .mini-win { position: absolute; border: 1.5px solid; box-sizing: border-box; }
  .mini-dock { position: absolute; bottom: 4%; left: 35%; width: 30%; height: 9%; border-radius: 6px; }
  .meta { padding: 9px 11px 11px; display: flex; flex-direction: column; gap: 4px; }
  .name { font-weight: 650; font-size: 13.5px; display: flex; align-items: center; gap: 8px; }
  .badge { font-size: 10.5px; font-weight: 600; padding: 1px 7px; border-radius: 99px; background: var(--accent); color: var(--accent-fg); }
  .desc { color: var(--muted); font-size: 12px; line-height: 1.4; }
  .sw { display: flex; gap: 3px; margin-top: 3px; }
  .sw span { width: 18px; height: 10px; border-radius: 3px; border: 1px solid rgba(255, 255, 255, 0.1); }
</style>
