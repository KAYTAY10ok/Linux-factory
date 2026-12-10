<script lang="ts">
  // The recipe as TOML or JSON, editable. The same file the command line uses (lf build recipe.lf.toml).
  import Icon from '../Icon.svelte';
  import { call } from '../../lib/api';
  import { app, toast, tr } from '../../lib/state.svelte';
  import { highlightLine } from './highlight';
  import type { Recipe } from '../../lib/types';

  let fmt = $state<'toml' | 'json'>((localStorage.getItem('lf.recipeFormat') as 'json') === 'json' ? 'json' : 'toml');
  let text = $state('');
  let base = $state('');
  let error = $state('');
  let stale = $state(false);
  let ta = $state<HTMLTextAreaElement>();
  let hl = $state<HTMLElement>();
  let gutter = $state<HTMLElement>();
  const edited = $derived(text !== base);
  const lines = $derived(text.split('\n'));
  const html = $derived(lines.map((l) => highlightLine(l, fmt)).join('\n') + '\n');
  const errLine = $derived(Number(error.match(/line (\d+)/)?.[1] ?? 0));

  async function load() {
    const t = await call<string>(fmt === 'json' ? 'recipe_to_json' : 'recipe_to_toml', { recipe: JSON.parse(JSON.stringify(app.recipe)), seal: true });
    text = base = t;
    stale = false;
    error = '';
  }
  // Follow GUI changes while the text is not being edited.
  let timer: ReturnType<typeof setTimeout> | undefined;
  $effect(() => {
    JSON.stringify(app.recipe);
    clearTimeout(timer);
    timer = setTimeout(() => {
      if (!edited) load();
      else stale = true;
    }, 250);
  });
  // Live parse check.
  let checkTimer: ReturnType<typeof setTimeout> | undefined;
  $effect(() => {
    const t = text;
    if (!edited) return;
    clearTimeout(checkTimer);
    checkTimer = setTimeout(async () => {
      try {
        await call('recipe_from_toml', { toml: t });
        error = '';
      } catch (e) {
        error = String(e).replace(/^Error: /, '');
      }
    }, 400);
  });

  async function apply() {
    try {
      const r = await call<Recipe>('recipe_from_toml', { toml: text });
      app.recipe = r;
      base = text;
      error = '';
      stale = false;
      toast(tr('Recette appliquée', 'Recipe applied'), 'ok', 1800);
    } catch (e) {
      error = String(e).replace(/^Error: /, '');
    }
  }
  function setFormat(f: 'toml' | 'json') {
    if (f === fmt) return;
    if (edited && !confirm(tr('Abandonner les modifications du texte ?', 'Discard the text changes?'))) return;
    fmt = f;
    localStorage.setItem('lf.recipeFormat', f);
    load();
  }
  function sync() {
    if (!ta) return;
    if (hl) { hl.scrollTop = ta.scrollTop; hl.scrollLeft = ta.scrollLeft; }
    if (gutter) gutter.scrollTop = ta.scrollTop;
  }
  function key(e: KeyboardEvent) {
    if ((e.ctrlKey || e.metaKey) && (e.key === 'Enter' || e.key === 's')) {
      e.preventDefault();
      e.stopPropagation();
      apply();
    } else if (e.key === 'Tab') {
      e.preventDefault();
      const el = e.target as HTMLTextAreaElement;
      const s = el.selectionStart;
      text = text.slice(0, s) + '  ' + text.slice(el.selectionEnd);
      queueMicrotask(() => el.setSelectionRange(s + 2, s + 2));
    }
  }
</script>

<div class="re">
  <div class="info">
    <Icon name="code" size={12} />
    <span class="mono">{app.path || `${app.recipe.meta.name || 'factory-os'}.lf.${fmt}`}</span>
    <span class="seg" role="group" aria-label={tr('Format', 'Format')}>
      <button class:on={fmt === 'toml'} onclick={() => setFormat('toml')}>TOML</button>
      <button class:on={fmt === 'json'} onclick={() => setFormat('json')}>JSON</button>
    </span>
    {#if edited}<span class="badge accent">{tr('modifié', 'modified')}</span>{/if}
    {#if stale}<span class="badge warn">{tr('l’interface a changé', 'the interface changed')}</span>{/if}
    <span class="grow"></span>
    {#if error}<span class="perr" title={error}><Icon name="alert" size={12} /> {error.split('\n')[0]}</span>{:else if edited}<span class="pok"><Icon name="check" size={12} /> {fmt.toUpperCase()} OK</span>{/if}
    <button class="btn" onclick={load} disabled={!edited && !stale}>{tr('Recharger', 'Reload')}</button>
    <button class="btn primary" onclick={apply} disabled={!edited || !!error}>{tr('Appliquer', 'Apply')} <span class="kbd">Ctrl+↵</span></button>
  </div>
  <div class="editor">
    <div class="gutter" bind:this={gutter}>
      {#each lines as _, i}<div class:err={errLine === i + 1}>{i + 1}</div>{/each}
    </div>
    <div class="area">
      <pre class="hl" bind:this={hl} aria-hidden="true">{@html html}</pre>
      <textarea bind:this={ta} bind:value={text} onscroll={sync} onkeydown={key} spellcheck="false" autocomplete="off" autocapitalize="off"></textarea>
    </div>
  </div>
</div>

<style>
  .re { display: flex; flex-direction: column; height: 100%; min-height: 0; background: var(--bg); }
  .info { display: flex; align-items: center; gap: 8px; height: 32px; padding: 0 8px 0 12px; border-bottom: 1px solid var(--line); background: var(--bg-1); font-size: 11.5px; color: var(--fg-2); white-space: nowrap; flex: 0 0 auto; }
  .info :global(svg) { color: var(--muted); }
  .grow { flex: 1; }
  .seg { display: inline-flex; border: 1px solid var(--line-2); }
  .seg button { height: 20px; padding: 0 7px; border: 0; background: transparent; color: var(--muted); font: 10px var(--mono); cursor: pointer; }
  .seg button.on { background: var(--bg-3); color: var(--fg); }
  .perr { display: flex; align-items: center; gap: 5px; color: var(--err); max-width: 45%; overflow: hidden; text-overflow: ellipsis; }
  .perr :global(svg) { color: var(--err); }
  .pok { display: flex; align-items: center; gap: 5px; color: var(--ok); }
  .pok :global(svg) { color: var(--ok); }
  .btn .kbd { margin-left: 4px; background: transparent; border-color: #ffffff40; color: inherit; }
  .editor { flex: 1; display: flex; min-height: 0; font: 12px/19px var(--mono); }
  .gutter { flex: 0 0 auto; min-width: 46px; padding: 8px 10px 8px 12px; text-align: right; color: var(--dim); overflow: hidden; user-select: none; border-right: 1px solid var(--line); }
  .gutter .err { color: var(--err); background: color-mix(in srgb, var(--err) 18%, transparent); }
  .area { position: relative; flex: 1; min-width: 0; }
  .hl, textarea { position: absolute; inset: 0; margin: 0; padding: 8px 14px; font: inherit; tab-size: 2; white-space: pre; overflow: auto; border: 0; }
  .hl { color: var(--fg); pointer-events: none; overflow: hidden; }
  textarea { height: 100%; resize: none; background: transparent; color: transparent; caret-color: var(--accent-2); box-shadow: none !important; }
  textarea::selection { background: rgba(94, 106, 210, 0.35); color: transparent; }
</style>
