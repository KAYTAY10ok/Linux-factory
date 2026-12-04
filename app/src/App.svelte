<script lang="ts">
  import Icon from './components/Icon.svelte';
  import Canvas from './components/canvas/Canvas.svelte';
  import BottomPanel from './components/BottomPanel.svelte';
  import ThemesPanel from './components/panels/ThemesPanel.svelte';
  import SystemPanel from './components/panels/SystemPanel.svelte';
  import DesktopPanel from './components/panels/DesktopPanel.svelte';
  import AppearancePanel from './components/panels/AppearancePanel.svelte';
  import BarPanel from './components/panels/BarPanel.svelte';
  import WidgetsPanel from './components/panels/WidgetsPanel.svelte';
  import DockPanel from './components/panels/DockPanel.svelte';
  import StartupPanel from './components/panels/StartupPanel.svelte';
  import AppsPanel from './components/panels/AppsPanel.svelte';
  import SecurityPanel from './components/panels/SecurityPanel.svelte';
  import DiskPanel from './components/panels/DiskPanel.svelte';
  import OutputPanel from './components/panels/OutputPanel.svelte';
  import {
    app, dirty, init, issues, newRecipe, openRecipe, recordHistory, recipeJson, redo, saveRecipe,
    scheduleAutosave, schedulePreview, setLang, toast, tr, undo,
  } from './lib/state.svelte';
  import { drag } from './lib/drag.svelte';
  import { onFileDrop } from './lib/api';

  const SECTIONS = [
    { id: 'themes', icon: 'sparkles', fr: 'Thèmes', en: 'Themes' },
    { id: 'system', icon: 'system', fr: 'Système', en: 'System' },
    { id: 'desktop', icon: 'desktop', fr: 'Bureau', en: 'Desktop' },
    { id: 'appearance', icon: 'palette', fr: 'Apparence', en: 'Look' },
    { id: 'bar', icon: 'bar', fr: 'Barre', en: 'Bar' },
    { id: 'widgets', icon: 'widgets', fr: 'Widgets', en: 'Widgets' },
    { id: 'dock', icon: 'dock', fr: 'Dock', en: 'Dock' },
    { id: 'startup', icon: 'windows', fr: 'Fenêtres', en: 'Windows' },
    { id: 'apps', icon: 'apps', fr: 'Logiciels', en: 'Software' },
    { id: 'security', icon: 'shield', fr: 'Sécurité', en: 'Security' },
    { id: 'disk', icon: 'disk', fr: 'Disque', en: 'Disk' },
    { id: 'output', icon: 'rocket', fr: 'Sortie', en: 'Output' },
  ];

  init();

  // Every recipe change: preview, history, autosave.
  $effect(() => {
    if (!app.ready) return;
    const json = recipeJson();
    recordHistory(json);
    schedulePreview();
    scheduleAutosave();
  });

  $effect(() => {
    let unlisten = () => {};
    onFileDrop((paths) => {
      const img = paths.find((p) => /\.(png|jpe?g|webp|svg)$/i.test(p));
      const toml = paths.find((p) => p.endsWith('.toml'));
      if (img && app.recipe) {
        app.recipe.appearance.wallpaper = img;
        toast(tr('Fond d’écran mis à jour', 'Wallpaper updated'), 'ok');
      } else if (toml) {
        toast(tr('Ouvre une recette avec le bouton « Ouvrir »', 'Open a recipe with the “Open” button'));
      }
    }).then((u) => (unlisten = u));
    return () => unlisten();
  });

  function onKey(e: KeyboardEvent) {
    const mod = e.ctrlKey || e.metaKey;
    if (!mod) return;
    const t = e.target as HTMLElement;
    const editing = t && (t.tagName === 'INPUT' || t.tagName === 'TEXTAREA');
    if (e.key === 'z' && !e.shiftKey && !editing) { undo(); e.preventDefault(); }
    else if ((e.key === 'y' || (e.key === 'z' && e.shiftKey) || e.key === 'Z') && !editing) { redo(); e.preventDefault(); }
    else if (e.key === 's') { saveRecipe(e.shiftKey); e.preventDefault(); }
    else if (e.key === 'o') { openRecipe(); e.preventDefault(); }
  }

  let panelEl = $state<HTMLElement>();
  $effect(() => {
    void app.section;
    if (panelEl) panelEl.scrollTop = 0;
  });

  const errorCount = $derived(issues().filter((i) => i.level === 'error').length);
  const warnCount = $derived(issues().filter((i) => i.level === 'warning').length);
  const distroName = $derived(app.catalog?.distros[app.recipe?.base.distro]?.name ?? '');
  const release = $derived(app.recipe ? app.recipe.base.release || app.catalog?.distros[app.recipe.base.distro]?.default_release : '');
  const sectionName = $derived(SECTIONS.find((s) => s.id === app.section));
</script>

<svelte:window onkeydown={onKey} />

{#if app.error}
  <div class="fatal">
    <h1>Linux Factory</h1>
    <p>{tr('Impossible de joindre le moteur Linux Factory.', 'Cannot reach the Linux Factory engine.')}</p>
    <pre>{app.error}</pre>
    <p class="muted">{tr('Dans un navigateur, lance d’abord :', 'In a browser, start it first:')} <code>lf serve</code></p>
  </div>
{:else if !app.ready}
  <div class="loading"><div class="logo-mark">LF</div></div>
{:else}
  <div class="shell" class:with-bottom={app.bottom !== ''}>
    <header class="top">
      <div class="brand"><span class="logo-mark small">LF</span><b>Linux Factory</b></div>
      <input class="name" bind:value={app.recipe.meta.name} aria-label={tr('Nom du système', 'System name')} />
      <span class="chip">{distroName} {release}</span>
      {#if dirty()}<span class="dirty" title={tr('Modifications non enregistrées', 'Unsaved changes')}>●</span>{/if}
      <div class="sep"></div>
      <button class="tool" onclick={undo} disabled={!app.canUndo} title={tr('Annuler (Ctrl+Z)', 'Undo (Ctrl+Z)')}><Icon name="undo" size={16} /></button>
      <button class="tool" onclick={redo} disabled={!app.canRedo} title={tr('Rétablir (Ctrl+Y)', 'Redo (Ctrl+Y)')}><Icon name="redo" size={16} /></button>
      <div class="grow"></div>
      <button class="tool txt" onclick={() => newRecipe()} title={tr('Nouvelle recette', 'New recipe')}><Icon name="plus" size={15} /> {tr('Nouveau', 'New')}</button>
      <button class="tool txt" onclick={openRecipe} title="Ctrl+O"><Icon name="open" size={15} /> {tr('Ouvrir', 'Open')}</button>
      <button class="tool txt" onclick={() => saveRecipe()} title="Ctrl+S"><Icon name="save" size={15} /> {tr('Enregistrer', 'Save')}</button>
      <button class="tool txt" class:on={app.bottom === 'code'} onclick={() => (app.bottom = app.bottom === 'code' ? '' : 'code')}><Icon name="code" size={15} /> Code</button>
      <button class="checks" class:err={errorCount} class:warn={!errorCount && warnCount} onclick={() => (app.bottom = app.bottom === 'issues' ? '' : 'issues')}>
        <Icon name={errorCount ? 'alert' : 'check'} size={14} />
        {errorCount ? `${errorCount} ${tr('erreur(s)', 'error(s)')}` : warnCount ? `${warnCount} ${tr('avert.', 'warn.')}` : tr('Prêt', 'Ready')}
      </button>
      <button class="build" onclick={() => (app.section = 'output')}><Icon name="hammer" size={15} /> {tr('Construire', 'Build')}</button>
      <div class="lang">
        <button class:on={app.lang === 'fr'} onclick={() => setLang('fr')}>FR</button>
        <button class:on={app.lang === 'en'} onclick={() => setLang('en')}>EN</button>
      </div>
    </header>

    <nav class="rail">
      {#each SECTIONS as s}
        <button class:on={app.section === s.id} onclick={() => (app.section = s.id)} title={app.lang === 'fr' ? s.fr : s.en}>
          <Icon name={s.icon} size={19} />
          <span>{app.lang === 'fr' ? s.fr : s.en}</span>
        </button>
      {/each}
    </nav>

    <aside class="panel" bind:this={panelEl}>
      {#if app.section !== 'themes'}
        <div class="panel-title">{sectionName ? (app.lang === 'fr' ? sectionName.fr : sectionName.en) : ''}</div>
      {/if}
      {#key app.section}
        <div class="panel-body">
          {#if app.section === 'themes'}<ThemesPanel />
          {:else if app.section === 'system'}<SystemPanel />
          {:else if app.section === 'desktop'}<DesktopPanel />
          {:else if app.section === 'appearance'}<AppearancePanel />
          {:else if app.section === 'bar'}<BarPanel />
          {:else if app.section === 'widgets'}<WidgetsPanel />
          {:else if app.section === 'dock'}<DockPanel />
          {:else if app.section === 'startup'}<StartupPanel />
          {:else if app.section === 'apps'}<AppsPanel />
          {:else if app.section === 'security'}<SecurityPanel />
          {:else if app.section === 'disk'}<DiskPanel />
          {:else if app.section === 'output'}<OutputPanel />
          {/if}
        </div>
      {/key}
    </aside>

    <main class="main">
      <Canvas />
    </main>

    {#if app.bottom}
      <div class="drawer"><BottomPanel /></div>
    {/if}
  </div>

  {#if drag.active && drag.data}
    <div class="ghost" style="left:{drag.x + 12}px; top:{drag.y + 12}px">{drag.data.label}</div>
  {/if}

  <div class="toasts">
    {#each app.toasts as t (t.id)}<div class="toast {t.kind}">{t.text}</div>{/each}
  </div>
{/if}

<style>
  .shell { display: grid; height: 100vh; grid-template-columns: 76px 340px 1fr; grid-template-rows: 50px 1fr; grid-template-areas: 'top top top' 'rail panel main'; }
  .shell.with-bottom { grid-template-rows: 50px 1fr 290px; grid-template-areas: 'top top top' 'rail panel main' 'rail panel drawer'; }
  .top { grid-area: top; display: flex; align-items: center; gap: 8px; padding: 0 12px; border-bottom: 1px solid var(--line); background: var(--panel); }
  .brand { display: flex; align-items: center; gap: 8px; font-size: 14px; margin-right: 6px; white-space: nowrap; }
  .name { width: 180px; flex: 0 1 180px; background: transparent; border-color: transparent; font-weight: 600; }
  .name:hover, .name:focus { border-color: var(--line-2); }
  .chip { font-size: 11.5px; padding: 3px 9px; border-radius: 99px; background: var(--chip); color: var(--fg-2); white-space: nowrap; }
  .dirty { color: var(--accent); font-size: 12px; }
  .sep { width: 1px; height: 22px; background: var(--line); margin: 0 4px; }
  .grow { flex: 1; }
  .tool { display: flex; align-items: center; gap: 6px; height: 32px; padding: 0 8px; border-radius: 8px; border: 0; background: transparent; color: var(--fg-2); cursor: pointer; font-size: 12.5px; white-space: nowrap; }
  .tool:hover:not(:disabled), .tool.on { background: var(--bg-2); color: var(--fg); }
  .tool:disabled { opacity: 0.35; cursor: default; }
  .checks { display: flex; align-items: center; gap: 6px; height: 30px; padding: 0 10px; border-radius: 8px; border: 1px solid var(--line); background: transparent; color: var(--ok); cursor: pointer; font-size: 12px; white-space: nowrap; }
  .checks.err { color: var(--err); border-color: color-mix(in srgb, var(--err) 45%, transparent); }
  .checks.warn { color: var(--warn); }
  .build { display: flex; align-items: center; gap: 7px; height: 32px; padding: 0 14px; border-radius: 9px; border: 0; background: var(--accent); color: var(--accent-fg); font-weight: 700; cursor: pointer; white-space: nowrap; }
  .lang { display: flex; border: 1px solid var(--line); border-radius: 8px; overflow: hidden; margin-left: 4px; }
  .lang button { border: 0; background: transparent; color: var(--muted); padding: 5px 8px; font-size: 11.5px; font-weight: 700; cursor: pointer; }
  .lang button.on { background: var(--bg-2); color: var(--fg); }
  .rail { grid-area: rail; display: flex; flex-direction: column; gap: 2px; padding: 8px 6px; border-right: 1px solid var(--line); background: var(--panel); overflow-y: auto; }
  .rail button { display: flex; flex-direction: column; align-items: center; gap: 3px; padding: 7px 2px; border-radius: 10px; border: 0; background: transparent; color: var(--muted); cursor: pointer; font-size: 10.5px; }
  .rail button:hover { color: var(--fg); background: var(--bg-2); }
  .rail button.on { color: var(--accent); background: color-mix(in srgb, var(--accent) 13%, transparent); }
  .panel { grid-area: panel; border-right: 1px solid var(--line); background: var(--panel); overflow-y: auto; min-height: 0; }
  .panel-title { padding: 14px 14px 2px; font-size: 16px; font-weight: 700; }
  .panel-body { animation: panel-in 0.18s ease-out; }
  @keyframes panel-in { from { opacity: 0; transform: translateX(-6px); } }
  .main { grid-area: main; min-width: 0; min-height: 0; background: var(--bg); }
  .drawer { grid-area: drawer; min-height: 0; }
  .ghost { position: fixed; z-index: 1000; pointer-events: none; padding: 5px 10px; border-radius: 8px; background: var(--accent); color: var(--accent-fg); font-size: 12px; font-weight: 600; box-shadow: 0 8px 24px rgba(0, 0, 0, 0.4); }
  .toasts { position: fixed; right: 16px; bottom: 16px; display: flex; flex-direction: column; gap: 8px; z-index: 1001; }
  .toast { padding: 9px 14px; border-radius: 10px; background: var(--panel); border: 1px solid var(--line-2); box-shadow: 0 10px 30px rgba(0, 0, 0, 0.4); font-size: 12.5px; max-width: 420px; animation: panel-in 0.2s ease-out; }
  .toast.ok { border-color: color-mix(in srgb, var(--ok) 60%, transparent); }
  .toast.error { border-color: var(--err); color: var(--err); }
  .logo-mark { display: grid; place-items: center; width: 64px; height: 64px; border-radius: 18px; font-weight: 900; font-size: 24px; color: #fff; background: linear-gradient(135deg, #8b5cf6, #22d3ee); }
  .logo-mark.small { width: 26px; height: 26px; border-radius: 8px; font-size: 11px; }
  .loading { height: 100vh; display: grid; place-items: center; }
  .loading .logo-mark { animation: pulse 1.2s ease-in-out infinite; }
  @keyframes pulse { 50% { transform: scale(0.92); opacity: 0.7; } }
  .fatal { max-width: 640px; margin: 12vh auto; padding: 24px; }
  .fatal pre { background: var(--bg-2); padding: 12px; border-radius: 8px; white-space: pre-wrap; }
  .muted { color: var(--muted); }
  @media (max-width: 1200px) {
    .shell { grid-template-columns: 64px 300px 1fr; }
    .tool.txt { font-size: 0; gap: 0; }
    .brand b { display: none; }
  }
</style>
