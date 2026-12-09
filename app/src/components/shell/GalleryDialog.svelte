<script lang="ts">
  // Community theme gallery: the index in the Linux Factory repository, installed
  // into the user's library, then applied like any theme.
  import Icon from '../Icon.svelte';
  import { call } from '../../lib/api';
  import { app, applyTheme, i18n, importTheme, installFromGallery, openTab, saveLookAsTheme, toast, tr } from '../../lib/state.svelte';
  import type { GalleryEntry } from '../../lib/types';

  let entries: GalleryEntry[] = $state([]);
  let error = $state('');
  let loading = $state(false);
  let busy = $state('');
  const open = $derived(app.dialog === 'gallery');

  async function load() {
    loading = true;
    error = '';
    try {
      entries = (await call<{ themes: GalleryEntry[] }>('gallery', { lang: app.lang })).themes;
    } catch (e) {
      error = String(e).replace(/^Error: /, '');
    }
    loading = false;
  }
  $effect(() => {
    if (open) load();
  });

  async function install(e: GalleryEntry, apply: boolean) {
    busy = e.id;
    try {
      const t = await installFromGallery(e.id);
      e.installed = true;
      if (apply) {
        await applyTheme(t.theme.id);
        app.dialog = '';
        openTab('desktop');
      } else {
        toast(tr(`« ${i18n(t.theme.name)} » ajouté à tes thèmes`, `“${i18n(t.theme.name)}” added to your themes`), 'ok');
      }
    } catch (err) {
      toast(String(err).replace(/^Error: /, ''), 'error', 8000);
    }
    busy = '';
  }
  async function importUrl() {
    const url = window.prompt(tr('Adresse https:// d’un fichier de thème (.toml)', 'https:// address of a theme file (.toml)'), 'https://');
    if (url && url.startsWith('https://') && url.length > 8) await importTheme(url);
  }
</script>

{#if open}
  <div class="scrim" onpointerdown={() => (app.dialog = '')} role="presentation"></div>
  <div class="dialog" role="dialog" aria-label={tr('Galerie de thèmes', 'Theme gallery')}>
    <header>
      <Icon name="palette" size={14} /> {tr('Galerie de thèmes de la communauté', 'Community theme gallery')}
      <button class="x" onclick={() => (app.dialog = '')} aria-label={tr('Fermer', 'Close')}><Icon name="x" size={13} /></button>
    </header>
    <div class="body">
      {#if loading}
        <p class="note">{tr('Chargement de la galerie…', 'Loading the gallery…')}</p>
      {:else if error}
        <p class="note err">{error}</p>
        <p class="note">{tr('La galerie se télécharge depuis GitHub : vérifie ta connexion. Tu peux toujours importer un fichier de thème.', 'The gallery is downloaded from GitHub: check your connection. You can still import a theme file.')}</p>
      {/if}
      <div class="grid">
        {#each entries as e (e.id)}
          <div class="card">
            <div class="pv" style="background:{e.preview[0]}">
              <span class="bar" style="background:{e.preview[1]}"><i style="background:{e.preview[2]}"></i></span>
              <span class="win" style="border-color:{e.preview[2]}; background:{e.preview[1]}"><b style="color:{e.preview[3]}">Aa</b></span>
            </div>
            <div class="meta">
              <b>{i18n(e.name)}</b>
              <small>{i18n(e.desc)}</small>
              <small class="by">{e.author}{#if e.tags.length}{' · ' + e.tags.join(', ')}{/if}</small>
            </div>
            <div class="acts">
              <button class="btn sm accent" disabled={!!busy} onclick={() => install(e, true)}><Icon name="check" size={12} /> {tr('Appliquer', 'Apply')}</button>
              <button class="btn sm" disabled={!!busy || e.installed} onclick={() => install(e, false)}>{e.installed ? tr('Dans tes thèmes', 'In your themes') : tr('Ajouter', 'Add')}</button>
            </div>
          </div>
        {/each}
      </div>
      <p class="note">{tr('Chaque thème est vérifié à l’import : seules des applis du catalogue peuvent démarrer avec la session, aucun fichier de ton ordinateur n’est lu.', 'Every theme is checked on import: only catalog apps may start with the session, no file of your computer is read.')}</p>
    </div>
    <footer>
      <button class="btn" onclick={saveLookAsTheme}><Icon name="download" size={13} /> {tr('Enregistrer mon look comme thème…', 'Save my look as a theme…')}</button>
      <button class="btn" onclick={() => importTheme()}>{tr('Importer un fichier…', 'Import a file…')}</button>
      <button class="btn" onclick={importUrl}>{tr('Importer une adresse…', 'Import an address…')}</button>
      <button class="btn" onclick={() => (app.dialog = '')}>{tr('Fermer', 'Close')}</button>
    </footer>
  </div>
{/if}

<style>
  .scrim { position: fixed; inset: 0; z-index: 90; background: rgba(9, 10, 16, 0.6); }
  .dialog { position: fixed; z-index: 91; top: 50%; left: 50%; transform: translate(-50%, -50%); width: min(820px, 95vw); max-height: 88vh; display: flex; flex-direction: column; background: var(--bg-1); border: 1px solid var(--line-2); border-radius: var(--r-xl); box-shadow: var(--shadow-lg); overflow: hidden; }
  header { display: flex; align-items: center; gap: 8px; height: 32px; padding: 0 6px 0 12px; background: var(--bg-0); border-bottom: 1px solid var(--line); font-weight: 600; }
  header :global(svg) { color: var(--accent-2); }
  .x { margin-left: auto; display: grid; place-items: center; width: 24px; height: 22px; border: 0; background: transparent; color: var(--muted); cursor: pointer; }
  .x:hover { background: var(--bg-3); color: var(--fg); }
  .body { display: flex; flex-direction: column; gap: 10px; padding: 12px; overflow-y: auto; min-height: 0; }
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(230px, 1fr)); gap: 8px; }
  .card { display: flex; flex-direction: column; border: 1px solid var(--line); background: var(--bg-2); }
  .pv { position: relative; height: 92px; overflow: hidden; }
  .bar { position: absolute; left: 6px; right: 6px; top: 6px; height: 9px; }
  .bar i { position: absolute; left: 4px; top: 2px; width: 22px; height: 5px; }
  .win { position: absolute; left: 22px; right: 22px; top: 24px; bottom: 10px; border: 2px solid; display: grid; place-items: center; }
  .win b { font: 700 18px var(--mono); }
  .meta { display: flex; flex-direction: column; gap: 3px; padding: 8px 9px 4px; }
  .meta b { font-size: 12.5px; }
  .meta small { color: var(--fg-2); font-size: 11px; line-height: 1.35; }
  .meta .by { color: var(--muted); }
  .acts { display: flex; gap: 6px; padding: 6px 9px 9px; margin-top: auto; }
  .note { margin: 0; color: var(--muted); font-size: 11.5px; line-height: 1.45; }
  .note.err { color: var(--err); }
  footer { display: flex; align-items: center; gap: 8px; padding: 10px 12px; border-top: 1px solid var(--line); background: var(--bg-0); flex-wrap: wrap; }
  footer .btn:last-child { margin-left: auto; }
  .btn { display: inline-flex; align-items: center; gap: 6px; height: 28px; padding: 0 12px; border: 1px solid var(--line-2); background: var(--bg-2); color: var(--fg); cursor: pointer; font-size: 12px; }
  .btn:hover:not(:disabled) { background: var(--bg-3); }
  .btn:disabled { opacity: 0.5; cursor: default; }
  .btn.sm { height: 24px; padding: 0 9px; font-size: 11px; }
  .btn.accent { background: var(--accent); border-color: var(--accent); color: var(--accent-fg); }
</style>
