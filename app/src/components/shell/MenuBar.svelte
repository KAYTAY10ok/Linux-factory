<script lang="ts">
  // Application menu (Fichier, Édition, Affichage, Système, Construire, Aide) + title.
  import Icon from '../Icon.svelte';
  import {
    app, dirty, downloadRecipe, exportContext, goTo, isTauri, openRecipe, openTab, redo, refreshPreview, saveRecipe,
    setLang, startBuild, runVm, tr, undo,
  } from '../../lib/state.svelte';
  import { exec } from '../../lib/console';

  type Item = { label: string; key?: string; run: () => void; disabled?: boolean; check?: boolean } | '-';
  let open = $state<string | null>(null);

  const menus = $derived.by((): { id: string; label: string; items: Item[] }[] => [
    {
      id: 'file', label: tr('Fichier', 'File'), items: [
        { label: tr('Nouveau projet…', 'New project…'), key: 'Ctrl+N', run: () => (app.dialog = 'new') },
        { label: tr('Ouvrir une recette…', 'Open a recipe…'), key: 'Ctrl+O', run: () => openRecipe() },
        { label: tr('Importer une recette JSON / TOML…', 'Import a JSON / TOML recipe…'), run: () => (app.dialog = 'import') },
        '-',
        { label: tr('Enregistrer', 'Save'), key: 'Ctrl+S', run: () => saveRecipe() },
        { label: tr('Enregistrer sous…', 'Save as…'), key: 'Ctrl+Shift+S', run: () => saveRecipe(true) },
        { label: tr('Télécharger la recette (.toml)', 'Download the recipe (.toml)'), run: () => downloadRecipe('toml') },
        { label: tr('Télécharger la recette (.json)', 'Download the recipe (.json)'), run: () => downloadRecipe('json') },
        '-',
        { label: tr('Exporter le contexte de build…', 'Export the build context…'), run: exportContext, disabled: !isTauri },
      ],
    },
    {
      id: 'edit', label: tr('Édition', 'Edit'), items: [
        { label: tr('Annuler', 'Undo'), key: 'Ctrl+Z', run: undo, disabled: !app.canUndo },
        { label: tr('Rétablir', 'Redo'), key: 'Ctrl+Y', run: redo, disabled: !app.canRedo },
        '-',
        { label: tr('Palette de commandes…', 'Command palette…'), key: 'Ctrl+Shift+P', run: () => (app.palette = true) },
        { label: tr('Modifier la recette (TOML / JSON)', 'Edit the recipe (TOML / JSON)'), run: () => openTab('recipe') },
      ],
    },
    {
      id: 'view', label: tr('Affichage', 'View'), items: [
        { label: tr('Architecture', 'Architecture'), key: 'Ctrl+1', run: () => openTab('architecture') },
        { label: tr('Bureau', 'Desktop'), key: 'Ctrl+2', run: () => openTab('desktop') },
        { label: tr('Recette', 'Recipe'), key: 'Ctrl+3', run: () => openTab('recipe') },
        '-',
        { label: tr('Barre latérale', 'Side bar'), key: 'Ctrl+B', run: () => (app.sideOpen = !app.sideOpen), check: app.sideOpen },
        { label: tr('Inspecteur', 'Inspector'), key: 'Ctrl+I', run: () => (app.inspectorOpen = !app.inspectorOpen), check: app.inspectorOpen },
        { label: tr('Panneau inférieur', 'Bottom panel'), key: 'Ctrl+J', run: () => (app.bottom = app.bottom ? '' : 'problems'), check: !!app.bottom },
        { label: tr('Terminal', 'Terminal'), key: 'Ctrl+`', run: () => (app.bottom = 'terminal') },
        '-',
        { label: 'Français', run: () => setLang('fr'), check: app.lang === 'fr' },
        { label: 'English', run: () => setLang('en'), check: app.lang === 'en' },
      ],
    },
    {
      id: 'system', label: tr('Système', 'System'), items: [
        { label: tr('Distribution…', 'Distribution…'), run: () => goTo('distro') },
        { label: tr('Matériel & pilotes…', 'Hardware & drivers…'), run: () => goTo('hardware') },
        { label: tr('Stockage & partitions…', 'Storage & partitions…'), run: () => goTo('storage') },
        { label: tr('Démarrage…', 'Boot…'), run: () => goTo('boot') },
        { label: tr('Noyau…', 'Kernel…'), run: () => goTo('kernel') },
        { label: tr('Services…', 'Services…'), run: () => goTo('services') },
        { label: tr('Réseau & DNS…', 'Network & DNS…'), run: () => goTo('network') },
        { label: tr('Audio…', 'Audio…'), run: () => goTo('audio') },
        { label: tr('Sécurité…', 'Security…'), run: () => goTo('security') },
        { label: tr('Utilisateurs…', 'Users…'), run: () => goTo('users') },
        { label: tr('Logiciels…', 'Software…'), run: () => goTo('apps') },
      ],
    },
    {
      id: 'build', label: tr('Construire', 'Build'), items: [
        { label: tr('Vérifier la recette', 'Check the recipe'), key: 'F7', run: () => { refreshPreview(); app.bottom = 'problems'; } },
        { label: tr('Construire l’image', 'Build the image'), key: 'F5', run: () => startBuild(), disabled: app.build?.state === 'running' },
        { label: tr('Tester en VM', 'Test in a VM'), key: 'F6', run: () => runVm(), disabled: !app.build?.artifact },
        { label: tr('Écrire sur une clé USB…', 'Write to a USB stick…'), run: () => (app.dialog = 'usb') },
        { label: tr('Installer sur ce PC…', 'Install on this PC…'), run: () => (app.dialog = 'install') },
        { label: tr('Galerie de thèmes…', 'Theme gallery…'), run: () => (app.dialog = 'gallery') },
        { label: tr('Importer mes dotfiles…', 'Import my dotfiles…'), run: () => (app.dialog = 'dotfiles') },
        '-',
        { label: tr('Sortie : VM, ISO, USB…', 'Output: VM, ISO, USB…'), run: () => goTo('output') },
        { label: tr('Journal de construction', 'Build log'), run: () => (app.bottom = 'output') },
      ],
    },
    {
      id: 'help', label: tr('Aide', 'Help'), items: [
        { label: tr('Commandes du terminal', 'Terminal commands'), run: () => { app.bottom = 'terminal'; exec('help'); } },
        { label: tr('À propos de Linux Factory', 'About Linux Factory'), run: () => (app.dialog = 'about') },
      ],
    },
  ]);

  function pick(it: Item) {
    if (it === '-' || it.disabled) return;
    open = null;
    it.run();
  }
  const distro = $derived(app.catalog?.distros[app.recipe?.base.distro]);
</script>

<svelte:window onpointerdown={(e) => { if (open && !(e.target as HTMLElement).closest('.menubar')) open = null; }} onkeydown={(e) => { if (e.key === 'Escape') open = null; }} />

<header class="menubar">
  <div class="logo" title="Linux Factory">
    <svg width="16" height="16" viewBox="0 0 16 16"><path d="M1 15V5l4 3V5l4 3V1h6v14z" fill="var(--accent)" /><path d="M11 4h2v2h-2z" fill="var(--bg-0)" /></svg>
  </div>
  <nav>
    {#each menus as m}
      <div class="menu">
        <button class:on={open === m.id} onclick={() => (open = open === m.id ? null : m.id)} onpointerenter={() => open && (open = m.id)}>{m.label}</button>
        {#if open === m.id}
          <div class="drop">
            {#each m.items as it}
              {#if it === '-'}<div class="sep"></div>
              {:else}
                <button class="item" disabled={it.disabled} onclick={() => pick(it)}>
                  <span class="chk">{#if it.check}<Icon name="check" size={12} />{/if}</span>
                  <span class="lbl">{it.label}</span>
                  {#if it.key}<span class="key">{it.key}</span>{/if}
                </button>
              {/if}
            {/each}
          </div>
        {/if}
      </div>
    {/each}
  </nav>
  <div class="title">
    <span class="name">{app.recipe.meta.name || 'factory-os'}</span>{#if dirty()}<span class="dot" title={tr('Modifications non enregistrées', 'Unsaved changes')}>●</span>{/if}
    <span class="sep2">—</span>
    <span class="muted">{distro?.name} {app.recipe.base.release || distro?.default_release} · {app.recipe.base.arch}</span>
    <span class="sep2">—</span>
    <span class="muted">Linux Factory</span>
  </div>
  <div class="right">
    <button class="lang" onclick={() => setLang(app.lang === 'fr' ? 'en' : 'fr')} title={tr('Langue', 'Language')}>{app.lang.toUpperCase()}</button>
  </div>
</header>

<style>
  .menubar { display: flex; align-items: center; height: 30px; background: var(--bg-0); border-bottom: 1px solid var(--line); position: relative; z-index: 50; user-select: none; }
  .logo { width: 40px; display: grid; place-items: center; height: 100%; }
  nav { display: flex; height: 100%; }
  .menu { position: relative; height: 100%; }
  .menu > button { height: 22px; margin-top: 4px; border-radius: var(--r); padding: 0 9px; border: 0; background: transparent; color: var(--fg-2); font-size: 12px; cursor: default; }
  .menu > button:hover, .menu > button.on { background: var(--bg-3); color: var(--fg); }
  .drop { position: absolute; top: calc(100% + 2px); left: 0; min-width: 250px; padding: 4px; background: var(--bg-2); border: 1px solid var(--line-2); border-radius: var(--r-lg); box-shadow: var(--shadow-lg); }
  .item { display: grid; grid-template-columns: 22px 1fr auto; align-items: center; width: 100%; height: 26px; padding: 0 10px 0 4px; border: 0; border-radius: 4px; background: transparent; color: var(--fg); font-size: 12px; text-align: left; cursor: default; }
  .item:hover:not(:disabled) { background: var(--bg-3); color: var(--fg); }
  .item:disabled { color: var(--dim); }
  .chk { display: grid; place-items: center; color: var(--accent-2); }
  .item:hover .chk { color: inherit; }
  .key { font: 11px var(--mono); color: var(--muted); padding-left: 24px; }
  .sep { height: 1px; background: var(--line-2); margin: 4px -4px; }
  .title { position: absolute; left: 50%; transform: translateX(-50%); display: flex; align-items: center; gap: 6px; font-size: 12px; color: var(--fg-2); pointer-events: none; white-space: nowrap; }
  .name { color: var(--fg); font-weight: 600; }
  .dot { color: var(--accent-2); font-size: 10px; }
  .sep2 { color: var(--dim); }
  .muted { color: var(--muted); }
  .right { margin-left: auto; display: flex; height: 100%; }
  .lang { border: 0; border-left: 1px solid var(--line); background: transparent; color: var(--fg-2); font: 700 10.5px var(--mono); padding: 0 12px; cursor: pointer; }
  .lang:hover { background: var(--bg-3); color: var(--fg); }
  @media (max-width: 1150px) { .title { display: none; } }
</style>
