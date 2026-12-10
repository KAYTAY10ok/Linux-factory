<script lang="ts">
  // Import a recipe written in JSON or TOML, whole or partial: pasted, from a
  // file or from an https:// address. Missing keys keep their default value
  // (or the chosen theme's), unknown keys are listed.
  import Icon from '../Icon.svelte';
  import { call, isTauri, pickFile } from '../../lib/api';
  import { RECIPE_FILTERS, app, dirty, i18n, toast, tr, useRecipe } from '../../lib/state.svelte';
  import type { Issue, Recipe } from '../../lib/types';

  type Parsed = { recipe: Recipe; unknown: string[]; issues: Issue[]; format: 'json' | 'toml' };
  const open = $derived(app.dialog === 'import');
  let source = $state<'paste' | 'file' | 'url'>('paste');
  let text = $state('');
  let path = $state('');
  let url = $state('');
  let theme = $state('');
  let parsed = $state<Parsed | null>(null);
  let error = $state('');
  let busy = $state(false);
  let fileInput = $state<HTMLInputElement>();

  const SAMPLE = `{
  "meta": { "name": "Mon OS" },
  "base": { "distro": "arch", "locale": "fr_FR.UTF-8", "keymap": "fr" },
  "packages": { "apps": ["firefox", "kitty", "vscode"] },
  "appearance": { "windows": { "rounding": 14, "blur": true } }
}`;

  const args = $derived(
    source === 'paste' ? { text } : source === 'file' ? { path } : { url },
  );
  const ready = $derived(source === 'paste' ? !!text.trim() : source === 'file' ? !!path.trim() : url.startsWith('https://'));
  const errors = $derived(parsed?.issues.filter((i) => i.level === 'error').length ?? 0);
  const warnings = $derived(parsed?.issues.filter((i) => i.level === 'warning').length ?? 0);

  // Check as the source changes (pasted text: after a pause).
  let timer: ReturnType<typeof setTimeout> | undefined;
  $effect(() => {
    if (!open) return;
    const a = { ...args, theme: theme || null, lang: app.lang };
    clearTimeout(timer);
    parsed = null;
    error = '';
    if (!ready || source === 'url') return;
    timer = setTimeout(() => analyse(a), source === 'paste' ? 350 : 0);
  });

  async function analyse(a: Record<string, unknown> = { ...args, theme: theme || null, lang: app.lang }) {
    busy = true;
    try {
      parsed = await call<Parsed>('recipe_parse', a);
      error = '';
    } catch (e) {
      parsed = null;
      error = String(e).replace(/^Error: /, '');
    }
    busy = false;
  }

  async function browse() {
    if (isTauri) {
      const p = await pickFile({ title: tr('Recette à importer', 'Recipe to import'), filters: RECIPE_FILTERS });
      if (p) path = p;
    } else {
      fileInput?.click();
    }
  }
  // In the browser, file paths are hidden: the file is read here and pasted.
  async function picked(e: Event) {
    const f = (e.target as HTMLInputElement).files?.[0];
    if (!f) return;
    text = await f.text();
    source = 'paste';
  }

  function use() {
    if (!parsed) return;
    if (dirty() && !confirm(tr('Abandonner les modifications non enregistrées ?', 'Discard unsaved changes?'))) return;
    useRecipe(parsed.recipe);
    app.dialog = '';
    toast(tr('Recette importée — enregistre-la avec Ctrl+S', 'Recipe imported — save it with Ctrl+S'), 'ok', 5000);
  }
  async function copyCurrent() {
    const json = await call<string>('recipe_to_json', { recipe: JSON.parse(JSON.stringify(app.recipe)), seal: true });
    text = json;
    source = 'paste';
  }
</script>

{#if open}
  <div class="scrim" onpointerdown={() => (app.dialog = '')} role="presentation"></div>
  <div class="dialog" role="dialog" aria-label={tr('Importer une recette', 'Import a recipe')}>
    <header>
      <Icon name="open" size={14} /> {tr('Importer une recette (JSON ou TOML)', 'Import a recipe (JSON or TOML)')}
      <button class="x" onclick={() => (app.dialog = '')} aria-label={tr('Fermer', 'Close')}><Icon name="x" size={13} /></button>
    </header>
    <div class="body">
      <p class="note">{tr(
        'Décris ton système dans un fichier JSON, comme la configuration d’un navigateur : chaque clé est facultative, celles qui manquent gardent leur valeur par défaut (ou celle du thème choisi). Le schéma complet est dans docs/recipe.schema.json.',
        'Describe your system in a JSON file, like a browser’s configuration: every key is optional, missing ones keep their default value (or the chosen theme’s). The full schema is in docs/recipe.schema.json.',
      )}</p>
      <div class="tabs" role="tablist">
        <button role="tab" class:on={source === 'paste'} onclick={() => (source = 'paste')}><Icon name="code" size={12} /> {tr('Coller', 'Paste')}</button>
        <button role="tab" class:on={source === 'file'} onclick={() => (source = 'file')}><Icon name="files" size={12} /> {tr('Fichier', 'File')}</button>
        <button role="tab" class:on={source === 'url'} onclick={() => (source = 'url')}><Icon name="globe" size={12} /> {tr('Adresse', 'Address')}</button>
        <span class="grow"></span>
        <label class="base">
          {tr('Partir de', 'Start from')}
          <select bind:value={theme}>
            <option value="">{tr('valeurs par défaut', 'defaults')}</option>
            {#each app.catalog?.themes ?? [] as t (t.theme.id)}<option value={t.theme.id}>{tr('thème', 'theme')} {i18n(t.theme.name)}</option>{/each}
          </select>
        </label>
      </div>
      {#if source === 'paste'}
        <textarea class="mono" bind:value={text} placeholder={SAMPLE} spellcheck="false" autocomplete="off"></textarea>
        <div class="row">
          <button class="link" onclick={() => (text = SAMPLE)}>{tr('Exemple', 'Example')}</button>
          <button class="link" onclick={copyCurrent}>{tr('Recette actuelle en JSON', 'Current recipe as JSON')}</button>
          {#if !isTauri}<button class="link" onclick={browse}>{tr('Lire un fichier…', 'Read a file…')}</button>{/if}
        </div>
      {:else if source === 'file'}
        <div class="row">
          <input class="mono grow" bind:value={path} placeholder="~/mon-os.json" />
          <button class="btn" onclick={browse}>{tr('Parcourir…', 'Browse…')}</button>
        </div>
      {:else}
        <div class="row">
          <input class="mono grow" bind:value={url} placeholder="https://…/mon-os.json" />
          <button class="btn" disabled={!ready || busy} onclick={() => analyse()}>{tr('Télécharger', 'Download')}</button>
        </div>
      {/if}
      <input type="file" accept=".json,.toml,application/json" bind:this={fileInput} onchange={picked} hidden />

      {#if error}
        <p class="note err"><Icon name="alert" size={12} /> {error}</p>
      {:else if parsed}
        <div class="sum">
          <span class="badge">{parsed.format.toUpperCase()}</span>
          <b>{parsed.recipe.meta.name}</b>
          <span>{parsed.recipe.base.distro} {parsed.recipe.base.release}</span>
          <span>· {parsed.recipe.packages.apps.length} {tr('applis', 'apps')}</span>
          <span>· {parsed.recipe.widgets.length} widgets</span>
          <span class="grow"></span>
          {#if errors}<span class="lv err">{errors} {tr('erreur(s)', 'error(s)')}</span>{/if}
          {#if warnings}<span class="lv warn">{warnings} {tr('avertissement(s)', 'warning(s)')}</span>{/if}
          {#if !errors && !warnings}<span class="lv ok"><Icon name="check" size={11} /> {tr('valide', 'valid')}</span>{/if}
        </div>
        {#if parsed.unknown.length}
          <div class="caps">{tr('Clés inconnues (ignorées)', 'Unknown keys (ignored)')}</div>
          <div class="chips">{#each parsed.unknown as k}<code class="chip">{k}</code>{/each}</div>
        {/if}
        {#if errors}
          <ul class="issues">
            {#each parsed.issues.filter((i) => i.level === 'error').slice(0, 5) as i}<li><code>{i.path}</code> {app.lang === 'fr' ? i.fr : i.en}</li>{/each}
          </ul>
        {/if}
      {/if}
    </div>
    <footer>
      <span class="muted">{busy ? tr('Analyse…', 'Checking…') : tr('La recette actuelle sera remplacée.', 'The current recipe will be replaced.')}</span>
      <button class="btn" onclick={() => (app.dialog = '')}>{tr('Annuler', 'Cancel')}</button>
      <button class="btn accent" disabled={!parsed || busy} onclick={use}>{tr('Ouvrir dans l’éditeur', 'Open in the editor')}</button>
    </footer>
  </div>
{/if}

<style>
  .scrim { position: fixed; inset: 0; z-index: 90; background: rgba(9, 10, 16, 0.6); }
  .dialog { position: fixed; z-index: 91; top: 50%; left: 50%; transform: translate(-50%, -50%); width: min(680px, 94vw); max-height: 88vh; display: flex; flex-direction: column; background: var(--bg-1); border: 1px solid var(--line-2); border-radius: var(--r-xl); box-shadow: var(--shadow-lg); overflow: hidden; }
  header { display: flex; align-items: center; gap: 8px; height: 32px; padding: 0 6px 0 12px; background: var(--bg-0); border-bottom: 1px solid var(--line); font-weight: 600; }
  header :global(svg) { color: var(--accent-2); }
  .x { margin-left: auto; display: grid; place-items: center; width: 24px; height: 22px; border: 0; background: transparent; color: var(--muted); cursor: pointer; }
  .body { display: flex; flex-direction: column; gap: 8px; padding: 12px; overflow-y: auto; min-height: 0; }
  .tabs { display: flex; align-items: center; gap: 2px; border-bottom: 1px solid var(--line); }
  .tabs button { display: inline-flex; align-items: center; gap: 5px; height: 28px; padding: 0 10px; border: 0; border-bottom: 2px solid transparent; background: transparent; color: var(--muted); cursor: pointer; font-size: 12px; }
  .tabs button.on { color: var(--fg); border-bottom-color: var(--accent); }
  .base { display: inline-flex; align-items: center; gap: 6px; font-size: 11.5px; color: var(--fg-2); }
  .base select { height: 24px; font-size: 11.5px; }
  .grow { flex: 1; min-width: 0; }
  textarea { height: 220px; resize: vertical; padding: 8px 10px; font: 11.5px/17px var(--mono); background: var(--bg); color: var(--fg); border: 1px solid var(--line-2); tab-size: 2; }
  .row { display: flex; align-items: center; gap: 8px; }
  .row input { height: 28px; }
  .link { border: 0; background: transparent; padding: 0; color: var(--accent-2); cursor: pointer; font-size: 11.5px; }
  .link:hover { text-decoration: underline; }
  .sum { display: flex; align-items: center; gap: 6px; flex-wrap: wrap; padding: 8px 10px; border: 1px solid var(--line); background: var(--bg-2); font-size: 12px; color: var(--fg-2); }
  .sum b { color: var(--fg); }
  .badge { padding: 1px 6px; border: 1px solid var(--line-2); font: 10px var(--mono); color: var(--muted); }
  .lv { display: inline-flex; align-items: center; gap: 4px; font-size: 11px; }
  .lv.err { color: var(--err); }
  .lv.warn { color: var(--warn); }
  .lv.ok { color: var(--ok); }
  .chips { display: flex; flex-wrap: wrap; gap: 4px; }
  .chip { padding: 1px 6px; border: 1px solid color-mix(in srgb, var(--warn) 50%, var(--line)); background: var(--bg-2); font: 11px var(--mono); color: var(--warn); }
  .issues { margin: 0; padding-left: 16px; font-size: 11.5px; color: var(--err); }
  .issues code { font: 11px var(--mono); color: var(--fg-2); }
  .caps { font-size: 11px; color: var(--fg-2); }
  .note { margin: 0; color: var(--muted); font-size: 11.5px; line-height: 1.45; }
  .note.err { display: flex; gap: 6px; align-items: flex-start; color: var(--err); white-space: pre-wrap; font-family: var(--mono); font-size: 11px; }
  .mono { font-family: var(--mono); }
  footer { display: flex; align-items: center; gap: 8px; padding: 10px 12px; border-top: 1px solid var(--line); background: var(--bg-0); }
  footer .muted { margin-right: auto; font-size: 11px; color: var(--muted); }
  .btn { display: inline-flex; align-items: center; gap: 6px; height: 28px; padding: 0 12px; border: 1px solid var(--line-2); background: var(--bg-2); color: var(--fg); cursor: pointer; font-size: 12px; }
  .btn:hover:not(:disabled) { background: var(--bg-3); }
  .btn:disabled { opacity: 0.5; cursor: default; }
  .btn.accent { background: var(--accent); border-color: var(--accent); color: var(--accent-fg); }
</style>
