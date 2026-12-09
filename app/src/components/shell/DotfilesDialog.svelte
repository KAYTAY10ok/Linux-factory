<script lang="ts">
  // Import the dotfiles of this computer (~/.config/kitty, ~/.zshrc…) into the recipe.
  import Icon from '../Icon.svelte';
  import { call } from '../../lib/api';
  import { app, clone, toast, tr } from '../../lib/state.svelte';
  import type { DotfilesApp, Recipe } from '../../lib/types';

  let found: DotfilesApp[] = $state([]);
  let home = $state('');
  let chosen: string[] = $state([]);
  let loading = $state(false);
  let error = $state('');
  const open = $derived(app.dialog === 'dotfiles');
  const imported = $derived.by(() => {
    // Grouped by folder of ~/.config, or file of the home folder.
    const by: Record<string, number> = {};
    for (const d of app.recipe.dotfiles ?? []) {
      const top = d.path.startsWith('.config/') ? `.config/${d.path.split('/')[1]}` : d.path;
      by[top] = (by[top] ?? 0) + 1;
    }
    return Object.entries(by);
  });

  async function scan() {
    loading = true;
    error = '';
    try {
      const r = await call<{ home: string; apps: DotfilesApp[] }>('dotfiles_scan');
      found = r.apps;
      home = r.home;
      chosen = r.apps.filter((a) => !a.replaces_generated).map((a) => a.id);
    } catch (e) {
      error = String(e).replace(/^Error: /, '');
    }
    loading = false;
  }
  $effect(() => {
    if (open) scan();
  });

  function size(b: number) {
    return b >= 1e6 ? `${(b / 1e6).toFixed(1)} ${tr('Mo', 'MB')}` : `${Math.max(1, Math.round(b / 1e3))} ${tr('ko', 'kB')}`;
  }

  async function doImport() {
    try {
      const r = await call<{ recipe: Recipe; report: { files: number; apps_added: string[]; notes: { fr: string; en: string }[] } }>('dotfiles_import', { recipe: clone(app.recipe), apps: chosen, lang: app.lang });
      app.recipe = r.recipe;
      for (const n of r.report.notes) toast(app.lang === 'fr' ? n.fr : n.en, 'info', 8000);
      toast(tr(`${r.report.files} fichier(s) importé(s)`, `${r.report.files} file(s) imported`), 'ok');
      app.dialog = '';
    } catch (e) {
      toast(String(e).replace(/^Error: /, ''), 'error', 8000);
    }
  }
  async function remove(what: string) {
    const r = await call<{ recipe: Recipe }>('dotfiles_remove', { recipe: clone(app.recipe), app: what });
    app.recipe = r.recipe;
  }
</script>

{#if open}
  <div class="scrim" onpointerdown={() => (app.dialog = '')} role="presentation"></div>
  <div class="dialog" role="dialog" aria-label={tr('Importer mes dotfiles', 'Import my dotfiles')}>
    <header>
      <Icon name="files" size={14} /> {tr('Importer mes dotfiles', 'Import my dotfiles')}
      <button class="x" onclick={() => (app.dialog = '')} aria-label={tr('Fermer', 'Close')}><Icon name="x" size={13} /></button>
    </header>
    <div class="body">
      <p class="note">{tr(
        'La configuration des applis que tu utilises déjà est copiée dans le dossier personnel de chaque nouvel utilisateur du système. Les fichiers privés (clés, jetons, historiques, caches) ne sont jamais lus.',
        'The configuration of the apps you already use is copied into the home folder of every new user of the system. Private files (keys, tokens, history, caches) are never read.',
      )}</p>
      {#if home}<div class="caps">{tr('Trouvé dans', 'Found in')} <code>{home}</code></div>{/if}
      {#if loading}<p class="note">{tr('Recherche…', 'Looking…')}</p>{/if}
      {#if error}<p class="note err">{error}</p>{/if}
      <div class="apps">
        {#each found as a (a.id)}
          <label class="app" class:on={chosen.includes(a.id)}>
            <input type="checkbox" value={a.id} bind:group={chosen} />
            <span class="an"><b>{a.name}</b><small>{a.files} {tr('fichier(s)', 'file(s)')} · {size(a.bytes)}{#if a.skipped} · {a.skipped} {tr('laissé(s) de côté', 'left aside')}{/if}</small></span>
            {#if a.replaces_generated}<span class="warn" title={tr('Remplace la configuration générée par l’éditeur pour cette appli', 'Replaces the configuration the editor generates for this app')}><Icon name="warn" size={11} /> {tr('remplace le généré', 'replaces generated')}</span>{/if}
          </label>
        {:else}
          {#if !loading && !error}<p class="note">{tr('Aucune configuration connue trouvée.', 'No known configuration found.')}</p>{/if}
        {/each}
      </div>
      {#if imported.length}
        <div class="caps">{tr('Déjà dans la recette', 'Already in the recipe')}</div>
        <div class="chips">
          {#each imported as [name, n]}
            <span class="chip">~/{name} <em>{n}</em><button onclick={() => remove(name)} aria-label={tr('Retirer', 'Remove')}><Icon name="x" size={10} /></button></span>
          {/each}
        </div>
      {/if}
    </div>
    <footer>
      <span class="muted">{tr('Les applis importées sont aussi ajoutées aux logiciels.', 'Imported apps are added to the software too.')}</span>
      <button class="btn" onclick={() => (app.dialog = '')}>{tr('Annuler', 'Cancel')}</button>
      <button class="btn accent" disabled={!chosen.length} onclick={doImport}>{tr('Importer', 'Import')} ({chosen.length})</button>
    </footer>
  </div>
{/if}

<style>
  .scrim { position: fixed; inset: 0; z-index: 90; background: rgba(9, 10, 16, 0.6); }
  .dialog { position: fixed; z-index: 91; top: 50%; left: 50%; transform: translate(-50%, -50%); width: min(600px, 94vw); max-height: 88vh; display: flex; flex-direction: column; background: var(--bg-1); border: 1px solid var(--line-2); border-radius: var(--r-xl); box-shadow: var(--shadow-lg); overflow: hidden; }
  header { display: flex; align-items: center; gap: 8px; height: 32px; padding: 0 6px 0 12px; background: var(--bg-0); border-bottom: 1px solid var(--line); font-weight: 600; }
  header :global(svg) { color: var(--accent-2); }
  .x { margin-left: auto; display: grid; place-items: center; width: 24px; height: 22px; border: 0; background: transparent; color: var(--muted); cursor: pointer; }
  .body { display: flex; flex-direction: column; gap: 8px; padding: 12px; overflow-y: auto; min-height: 0; }
  .apps { display: grid; grid-template-columns: 1fr 1fr; gap: 4px; }
  .app { display: flex; align-items: center; gap: 8px; padding: 6px 8px; border: 1px solid var(--line); background: var(--bg-2); cursor: pointer; flex-wrap: wrap; }
  .app.on { border-color: var(--accent); background: var(--accent-bg); }
  .app input { accent-color: var(--accent); margin: 0; }
  .an { display: flex; flex-direction: column; flex: 1; min-width: 0; }
  .an b { font-size: 12px; }
  .an small { color: var(--muted); font-size: 10.5px; }
  .warn { display: inline-flex; align-items: center; gap: 3px; color: var(--warn); font-size: 10.5px; }
  .chips { display: flex; flex-wrap: wrap; gap: 4px; }
  .chip { display: inline-flex; align-items: center; gap: 5px; padding: 2px 4px 2px 8px; border: 1px solid var(--line-2); background: var(--bg-2); font-size: 11px; }
  .chip em { font-style: normal; color: var(--muted); }
  .chip button { display: grid; place-items: center; width: 16px; height: 16px; border: 0; background: transparent; color: var(--muted); cursor: pointer; }
  .chip button:hover { color: var(--err); }
  .caps { font-size: 11px; color: var(--fg-2); }
  .note { margin: 0; color: var(--muted); font-size: 11.5px; line-height: 1.45; }
  .note.err { color: var(--err); }
  code { font-family: var(--mono); font-size: 11px; }
  footer { display: flex; align-items: center; gap: 8px; padding: 10px 12px; border-top: 1px solid var(--line); background: var(--bg-0); }
  footer .muted { margin-right: auto; font-size: 11px; color: var(--muted); }
  .btn { display: inline-flex; align-items: center; gap: 6px; height: 28px; padding: 0 12px; border: 1px solid var(--line-2); background: var(--bg-2); color: var(--fg); cursor: pointer; font-size: 12px; }
  .btn:hover:not(:disabled) { background: var(--bg-3); }
  .btn:disabled { opacity: 0.5; cursor: default; }
  .btn.accent { background: var(--accent); border-color: var(--accent); color: var(--accent-fg); }
</style>
