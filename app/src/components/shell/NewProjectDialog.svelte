<script lang="ts">
  // New project: choose the base distribution, release and starting theme.
  import Icon from '../Icon.svelte';
  import { app, i18n, newRecipe, tr, wallpaperUrl } from '../../lib/state.svelte';

  let distro = $state('arch');
  let release = $state('');
  let theme = $state('catppuccin');
  let thumbs: Record<string, string> = $state({});
  $effect(() => {
    if (app.dialog !== 'new') return;
    distro = app.recipe.base.distro;
    theme = app.recipe.appearance.theme;
    for (const t of app.catalog?.themes ?? []) wallpaperUrl(t.appearance.wallpaper).then((u) => (thumbs[t.theme.id] = u));
  });
  const d = $derived(app.catalog?.distros[distro]);
  const LOGO: Record<string, string> = { arch: '#1793d1', debian: '#d70a53', ubuntu: '#e95420', fedora: '#51a2da' };

  async function create() {
    app.dialog = '';
    await newRecipe(theme, { distro, release });
  }
</script>

{#if app.dialog === 'new' || app.dialog === 'about'}
  <div class="scrim" onpointerdown={() => (app.dialog = '')} role="presentation"></div>
  {#if app.dialog === 'new'}
    <div class="dialog" role="dialog" aria-label={tr('Nouveau projet', 'New project')}>
      <header><Icon name="plus" size={14} /> {tr('Nouveau système', 'New system')}<button class="x" onclick={() => (app.dialog = '')}><Icon name="x" size={13} /></button></header>
      <div class="cols">
        <div class="col">
          <div class="caps">{tr('1 · Base', '1 · Base')}</div>
          {#each Object.entries(app.catalog?.distros ?? {}) as [id, x]}
            <button class="distro" class:on={distro === id} onclick={() => { distro = id; release = ''; }}>
              <span class="logo" style="background:{LOGO[id] ?? '#777'}">{x.name[0]}</span>
              <span class="dn"><b>{x.name}</b><small>{x.package_manager} · {x.releases.map((r) => r.id).join(', ')}</small></span>
            </button>
          {/each}
          {#if d}
            <p class="desc">{i18n(d.desc)}</p>
            <label class="fld">{tr('Version', 'Release')}
              <select bind:value={release}>
                <option value="">{tr('Par défaut', 'Default')} ({d.default_release})</option>
                {#each d.releases as r}<option value={r.id}>{r.name}</option>{/each}
              </select>
            </label>
          {/if}
        </div>
        <div class="col wide">
          <div class="caps">{tr('2 · Point de départ', '2 · Starting point')}</div>
          <div class="themes">
            {#each app.catalog?.themes ?? [] as t (t.theme.id)}
              <button class="theme" class:on={theme === t.theme.id} onclick={() => { theme = t.theme.id; if (t.theme.distro && t.theme.distro !== distro) { distro = t.theme.distro; release = ''; } }}>
                <span class="th" style="background-image:url({thumbs[t.theme.id] ?? ''}); background-color:{t.appearance.colors.background}">
                  {#if t.theme.distro}<span class="tdist">{app.catalog?.distros[t.theme.distro]?.name ?? t.theme.distro}</span>{/if}
                </span>
                <b>{i18n(t.theme.name)}</b>
                <small>{t.theme.inspired_by}</small>
              </button>
            {/each}
          </div>
        </div>
      </div>
      <footer>
        <span class="muted">{tr('Tout reste modifiable ensuite : architecture, logiciels, bureau.', 'Everything stays editable afterwards: architecture, software, desktop.')}</span>
        <button class="btn" onclick={() => (app.dialog = '')}>{tr('Annuler', 'Cancel')}</button>
        <button class="btn primary" onclick={create}>{tr('Créer', 'Create')}</button>
      </footer>
    </div>
  {:else}
    <div class="dialog about" role="dialog">
      <header><Icon name="info" size={14} /> Linux Factory<button class="x" onclick={() => (app.dialog = '')}><Icon name="x" size={13} /></button></header>
      <div class="ab">
        <svg width="44" height="44" viewBox="0 0 16 16"><path d="M1 15V5l4 3V5l4 3V1h6v14z" fill="var(--accent)" /><path d="M11 4h2v2h-2z" fill="var(--bg-2)" /></svg>
        <div>
          <b>Linux Factory {app.version}</b>
          <p>{tr('L’atelier pour fabriquer ton propre Linux : architecture, logiciels, bureau — à la souris ou en ligne de commande (lf).', 'The workshop to make your own Linux: architecture, software, desktop — with the mouse or the command line (lf).')}</p>
          <p class="muted mono">Arch · Debian · Ubuntu · Fedora — mkosi · Hyprland · Waybar · Quickshell</p>
        </div>
      </div>
    </div>
  {/if}
{/if}

<style>
  .scrim { position: fixed; inset: 0; z-index: 90; background: rgba(9, 10, 16, 0.6); }
  .dialog { position: fixed; z-index: 91; top: 50%; left: 50%; transform: translate(-50%, -50%); width: min(880px, 94vw); max-height: 88vh; display: flex; flex-direction: column; background: var(--bg-1); border: 1px solid var(--line-2); border-radius: var(--r-xl); box-shadow: var(--shadow-lg); overflow: hidden; }
  .dialog.about { width: min(520px, 94vw); }
  header { display: flex; align-items: center; gap: 8px; height: 32px; padding: 0 6px 0 12px; background: var(--bg-0); border-bottom: 1px solid var(--line); font-weight: 600; }
  header :global(svg) { color: var(--accent-2); }
  .x { margin-left: auto; display: grid; place-items: center; width: 24px; height: 22px; border: 0; background: transparent; color: var(--muted); cursor: pointer; }
  .x:hover { background: var(--bg-3); color: var(--fg); }
  .cols { display: grid; grid-template-columns: 280px 1fr; min-height: 0; overflow: hidden; }
  .col { display: flex; flex-direction: column; gap: 4px; padding: 12px; overflow-y: auto; }
  .col.wide { border-left: 1px solid var(--line); }
  .caps { margin-bottom: 4px; }
  .distro { border-radius: var(--r-lg); display: flex; align-items: center; gap: 10px; padding: 7px 8px; border: 1px solid var(--line); background: var(--bg-2); color: var(--fg); cursor: pointer; text-align: left; }
  .distro:hover { border-color: var(--line-2); }
  .distro.on { border-color: var(--accent); box-shadow: var(--ring); background: var(--accent-bg); }
  .logo { width: 26px; height: 26px; display: grid; place-items: center; color: #fff; font-weight: 800; }
  .dn { display: flex; flex-direction: column; }
  .dn small { color: var(--muted); font: 10.5px var(--mono); }
  .desc { margin: 6px 0; color: var(--muted); font-size: 11.5px; line-height: 1.45; }
  .fld { display: flex; flex-direction: column; gap: 4px; color: var(--fg-2); font-size: 11.5px; }
  .themes { display: grid; grid-template-columns: repeat(auto-fill, minmax(150px, 1fr)); gap: 8px; }
  .theme { border-radius: var(--r-lg); display: flex; flex-direction: column; gap: 3px; padding: 0 0 7px; border: 1px solid var(--line); background: var(--bg-2); color: var(--fg); cursor: pointer; text-align: left; }
  .theme b, .theme small { padding: 0 8px; }
  .theme small { color: var(--dim); font-size: 10.5px; }
  .theme:hover { border-color: var(--line-2); }
  .theme.on { border-color: var(--accent); box-shadow: var(--ring); }
  .th { aspect-ratio: 16 / 9; background-size: cover; background-position: center; margin-bottom: 4px; }
  footer { display: flex; align-items: center; gap: 8px; padding: 10px 12px; border-top: 1px solid var(--line); background: var(--bg-0); }
  footer .muted { margin-right: auto; font-size: 11.5px; }
  .ab { display: flex; gap: 16px; padding: 18px; }
  .ab p { margin: 6px 0 0; color: var(--fg-2); line-height: 1.5; }
  .ab .muted { font-size: 11px; color: var(--muted); }
  .th { position: relative; }
  .tdist { position: absolute; right: 4px; top: 4px; padding: 1px 5px; border-radius: 4px; background: rgba(0, 0, 0, 0.6); color: #fff; font-size: 9.5px; font-weight: 600; }
</style>
