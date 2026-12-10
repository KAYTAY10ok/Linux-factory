<script lang="ts">
  // Ctrl+Shift+P: every section, action, theme and generated file, fuzzy-searchable.
  // Typing "> set …" (or any lf command) runs it in the terminal.
  import Icon from '../Icon.svelte';
  import {
    SECTIONS, app, applyTheme, goTo, i18n, openRecipe, openTab, redo, runVm, saveLookAsTheme, saveRecipe, setLang, startBuild, tr, undo,
  } from '../../lib/state.svelte';
  import { exec } from '../../lib/console';

  interface Cmd { id: string; label: string; detail?: string; icon: string; run: () => void }
  let q = $state('');
  let sel = $state(0);
  let inputEl = $state<HTMLInputElement>();
  $effect(() => {
    if (app.palette) queueMicrotask(() => inputEl?.focus());
  });

  const all = $derived.by((): Cmd[] => [
    ...SECTIONS.map((s) => ({ id: `s:${s.id}`, label: `${tr('Aller à', 'Go to')} : ${tr(s.fr, s.en)}`, detail: s.keys.slice(0, 3).join(' · '), icon: s.icon, run: () => goTo(s.id) })),
    ...(app.preview?.stack?.layers ?? []).flatMap((l) => l.nodes.map((n) => ({
      id: `n:${n.id}`, label: `${tr('Architecture', 'Architecture')} › ${i18n(l.title)} › ${i18n(n.title)}`, detail: n.value, icon: 'stack',
      run: () => { app.archNode = n.id; goTo(n.section); openTab('architecture'); },
    }))),
    { id: 'a:build', label: tr('Construire l’image', 'Build the image'), detail: 'F5', icon: 'hammer', run: () => startBuild() },
    { id: 'a:vm', label: tr('Tester en VM', 'Test in a VM'), detail: 'F6', icon: 'play', run: () => runVm() },
    { id: 'a:usb', label: tr('Écrire sur une clé USB…', 'Write to a USB stick…'), icon: 'usb', run: () => (app.dialog = 'usb') },
    { id: 'a:install', label: tr('Installer sur ce PC…', 'Install on this PC…'), icon: 'download', run: () => (app.dialog = 'install') },
    { id: 'a:gallery', label: tr('Galerie de thèmes…', 'Theme gallery…'), icon: 'palette', run: () => (app.dialog = 'gallery') },
    { id: 'a:save-theme', label: tr('Enregistrer mon look comme thème…', 'Save my look as a theme…'), icon: 'download', run: () => saveLookAsTheme() },
    { id: 'a:dotfiles', label: tr('Importer mes dotfiles…', 'Import my dotfiles…'), icon: 'files', run: () => (app.dialog = 'dotfiles') },
    { id: 'a:iso', label: tr('Cible : ISO live', 'Target: live ISO'), icon: 'disc', run: () => { app.recipe.output.target = 'iso'; goTo('output'); } },
    { id: 'a:save', label: tr('Enregistrer', 'Save'), detail: 'Ctrl+S', icon: 'save', run: () => saveRecipe() },
    { id: 'a:open', label: tr('Ouvrir une recette…', 'Open a recipe…'), detail: 'Ctrl+O', icon: 'open', run: () => openRecipe() },
    { id: 'a:import', label: tr('Importer une recette JSON / TOML…', 'Import a JSON / TOML recipe…'), icon: 'code', run: () => (app.dialog = 'import') },
    { id: 'a:new', label: tr('Nouveau projet…', 'New project…'), detail: 'Ctrl+N', icon: 'plus', run: () => (app.dialog = 'new') },
    { id: 'a:undo', label: tr('Annuler', 'Undo'), detail: 'Ctrl+Z', icon: 'undo', run: undo },
    { id: 'a:redo', label: tr('Rétablir', 'Redo'), detail: 'Ctrl+Y', icon: 'redo', run: redo },
    { id: 'a:recipe', label: tr('Modifier la recette (TOML)', 'Edit the recipe (TOML)'), icon: 'code', run: () => openTab('recipe') },
    { id: 'a:term', label: tr('Ouvrir le terminal', 'Open the terminal'), detail: 'Ctrl+`', icon: 'terminal', run: () => (app.bottom = 'terminal') },
    { id: 'a:fr', label: 'Langue : Français', icon: 'globe', run: () => setLang('fr') },
    { id: 'a:en', label: 'Language: English', icon: 'globe', run: () => setLang('en') },
    ...(app.catalog?.themes ?? []).map((t) => ({ id: `t:${t.theme.id}`, label: `${tr('Thème', 'Theme')} : ${i18n(t.theme.name)}`, detail: t.theme.inspired_by, icon: 'palette', run: () => applyTheme(t.theme.id) })),
    ...(app.preview?.files ?? []).map((f) => ({ id: `f:${f.path}`, label: f.path.split('/').pop()!, detail: f.path, icon: 'file', run: () => openTab('file', f.path) })),
  ]);

  function score(c: Cmd, words: string[]): number {
    const hay = `${c.label} ${c.detail ?? ''}`.toLowerCase();
    let s = 0;
    for (const w of words) {
      const i = hay.indexOf(w);
      if (i < 0) return -1;
      s += i === 0 ? 3 : hay[i - 1] === ' ' ? 2 : 1;
    }
    return s;
  }
  const isCli = $derived(q.startsWith('>'));
  const results = $derived.by(() => {
    if (isCli) return [];
    const words = q.toLowerCase().split(/\s+/).filter(Boolean);
    if (!words.length) return all.filter((c) => !c.id.startsWith('f:') && !c.id.startsWith('n:')).slice(0, 60);
    return all.map((c) => [c, score(c, words)] as const).filter(([, s]) => s >= 0).sort((a, b) => b[1] - a[1]).slice(0, 60).map(([c]) => c);
  });
  $effect(() => {
    void q;
    sel = 0;
  });

  function close() {
    app.palette = false;
    q = '';
  }
  function run(c?: Cmd) {
    if (isCli) {
      const cmd = q.slice(1).trim();
      close();
      app.bottom = 'terminal';
      exec(cmd);
      return;
    }
    if (!c) return;
    close();
    c.run();
  }
  function key(e: KeyboardEvent) {
    if (e.key === 'Escape') close();
    else if (e.key === 'ArrowDown') { sel = Math.min(results.length - 1, sel + 1); e.preventDefault(); }
    else if (e.key === 'ArrowUp') { sel = Math.max(0, sel - 1); e.preventDefault(); }
    else if (e.key === 'Enter') run(results[sel]);
  }
</script>

{#if app.palette}
  <div class="scrim" onpointerdown={close} role="presentation"></div>
  <div class="palette" role="dialog" aria-label={tr('Palette de commandes', 'Command palette')}>
    <input bind:this={inputEl} bind:value={q} onkeydown={key} placeholder={tr('Chercher une section, un composant, un fichier… ou « > set clé=valeur »', 'Find a section, component, file… or “> set key=value”')} spellcheck="false" />
    <div class="list">
      {#if isCli}
        <button class="item on" onclick={() => run()}><Icon name="terminal" size={14} /><span class="lbl mono">lf {q.slice(1).trim() || '…'}</span><span class="det">{tr('exécuter dans le terminal', 'run in the terminal')}</span></button>
      {:else}
        {#each results as c, i (c.id)}
          <button class="item" class:on={i === sel} onpointermove={() => (sel = i)} onclick={() => run(c)}>
            <Icon name={c.icon} size={14} />
            <span class="lbl">{c.label}</span>
            {#if c.detail}<span class="det">{c.detail}</span>{/if}
          </button>
        {:else}
          <div class="none">{tr('Aucun résultat', 'No result')}</div>
        {/each}
      {/if}
    </div>
  </div>
{/if}

<style>
  .scrim { position: fixed; inset: 0; z-index: 90; background: rgba(9, 10, 16, 0.45); }
  .palette { position: fixed; z-index: 91; top: 64px; left: 50%; transform: translateX(-50%); width: min(620px, 92vw); background: var(--bg-2); border: 1px solid var(--line-2); border-radius: var(--r-xl); overflow: hidden; box-shadow: var(--shadow-lg); display: flex; flex-direction: column; }
  input { height: 44px; margin: 0; padding: 0 14px; border: 0; border-bottom: 1px solid var(--line-2); border-radius: 0; background: transparent; box-shadow: none; font-size: 14px; }
  input:focus { box-shadow: none; border-color: var(--line-2); }
  .list { max-height: 420px; overflow-y: auto; padding: 4px; }
  .item { display: flex; align-items: center; gap: 9px; width: 100%; height: 32px; padding: 0 10px; border: 0; border-radius: var(--r); background: transparent; color: var(--fg); font-size: 13px; text-align: left; cursor: pointer; }
  .item :global(svg) { color: var(--muted); flex: 0 0 auto; }
  .item.on { background: var(--bg-3); }
  .item.on :global(svg) { color: var(--accent-2); }
  .lbl { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .det { margin-left: auto; padding-left: 16px; font: 11px var(--mono); color: var(--dim); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; max-width: 45%; }
  .none { padding: 8px 12px; color: var(--muted); }
</style>
