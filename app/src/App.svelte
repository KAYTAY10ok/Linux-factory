<script lang="ts">
  // Linux Factory workbench: menu · options bar · activity bar · side bar · editors · inspector · panel · status.
  import MenuBar from './components/shell/MenuBar.svelte';
  import ToolBar from './components/shell/ToolBar.svelte';
  import ActivityBar from './components/shell/ActivityBar.svelte';
  import SideBar from './components/shell/SideBar.svelte';
  import EditorTabs from './components/shell/EditorTabs.svelte';
  import Inspector from './components/shell/Inspector.svelte';
  import BottomPanel from './components/shell/BottomPanel.svelte';
  import StatusBar from './components/shell/StatusBar.svelte';
  import CommandPalette from './components/shell/CommandPalette.svelte';
  import NewProjectDialog from './components/shell/NewProjectDialog.svelte';
  import UsbDialog from './components/shell/UsbDialog.svelte';
  import GalleryDialog from './components/shell/GalleryDialog.svelte';
  import DotfilesDialog from './components/shell/DotfilesDialog.svelte';
  import ImportDialog from './components/shell/ImportDialog.svelte';
  import Resizer from './components/shell/Resizer.svelte';
  import ArchitectureView from './components/arch/ArchitectureView.svelte';
  import CodeView from './components/code/CodeView.svelte';
  import RecipeEditor from './components/code/RecipeEditor.svelte';
  import Canvas from './components/canvas/Canvas.svelte';
  import {
    app, init, openRecipe, openTab, recordHistory, recipeJson, redo, refreshPreview, runVm, saveRecipe,
    scheduleAutosave, schedulePreview, startBuild, toast, tr, undo,
  } from './lib/state.svelte';
  import { echo } from './lib/console';
  import { drag } from './lib/drag.svelte';
  import { onFileDrop } from './lib/api';

  init();

  // Every recipe change: preview, history, autosave, and its `lf set` echo in the terminal.
  $effect(() => {
    if (!app.ready) return;
    const json = recipeJson();
    recordHistory(json);
    schedulePreview();
    scheduleAutosave();
    echo(json);
  });

  $effect(() => {
    let unlisten = () => {};
    onFileDrop((paths) => {
      const img = paths.find((p) => /\.(png|jpe?g|webp|svg)$/i.test(p));
      if (img && app.recipe) {
        app.recipe.appearance.wallpaper = img;
        toast(tr('Fond d’écran mis à jour', 'Wallpaper updated'), 'ok');
      } else {
        const recipe = paths.find((p) => /\.(toml|json)$/i.test(p));
        if (recipe) openRecipe(recipe);
      }
    }).then((u) => (unlisten = u));
    return () => unlisten();
  });

  function onKey(e: KeyboardEvent) {
    const mod = e.ctrlKey || e.metaKey;
    const t = e.target as HTMLElement;
    const editing = t && (t.tagName === 'INPUT' || t.tagName === 'TEXTAREA' || t.tagName === 'SELECT');
    const k = e.key.toLowerCase();
    const run = (f: () => void) => { e.preventDefault(); f(); };
    if (e.key === 'F1' || (mod && e.shiftKey && k === 'p') || (mod && !e.shiftKey && k === 'p')) return run(() => (app.palette = true));
    if (e.key === 'F5') return run(() => startBuild());
    if (e.key === 'F6') return run(() => runVm());
    if (e.key === 'F7') return run(() => { refreshPreview(); app.bottom = 'problems'; });
    if (e.key === 'Escape' && (app.dialog || app.palette)) return run(() => { app.dialog = ''; app.palette = false; });
    if (!mod) return;
    if (k === 's') return run(() => saveRecipe(e.shiftKey));
    if (k === 'o') return run(openRecipe);
    if (k === 'n') return run(() => (app.dialog = 'new'));
    if (k === 'b') return run(() => (app.sideOpen = !app.sideOpen));
    if (k === 'i' && !editing) return run(() => (app.inspectorOpen = !app.inspectorOpen));
    if (k === 'j') return run(() => (app.bottom = app.bottom ? '' : 'problems'));
    if (e.key === '`' || e.code === 'Backquote') return run(() => (app.bottom = app.bottom === 'terminal' ? '' : 'terminal'));
    if (e.key === '1') return run(() => openTab('architecture'));
    if (e.key === '2') return run(() => openTab('desktop'));
    if (e.key === '3') return run(() => openTab('recipe'));
    if (editing) return;
    if (k === 'z' && !e.shiftKey) return run(undo);
    if (k === 'y' || (k === 'z' && e.shiftKey)) return run(redo);
  }

  const tab = $derived(app.tabs.find((t) => t.id === app.tab) ?? app.tabs[0]);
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
  <div class="loading">
    <svg width="40" height="40" viewBox="0 0 16 16"><path d="M1 15V5l4 3V5l4 3V1h6v14z" fill="var(--accent)" /><path d="M11 4h2v2h-2z" fill="var(--bg)" /></svg>
    <div class="bar"><span></span></div>
  </div>
{:else}
  <div class="wb">
    <MenuBar />
    <ToolBar />
    <div class="main">
      <ActivityBar />
      {#if app.sideOpen}
        <div class="side" style="width:{app.layout.side}px"><SideBar /></div>
        <Resizer bind:value={app.layout.side} min={200} max={520} />
      {/if}
      <div class="center">
        <EditorTabs />
        <div class="editor">
          {#if tab.kind === 'architecture'}<ArchitectureView />
          {:else if tab.kind === 'desktop'}<Canvas />
          {:else if tab.kind === 'recipe'}<RecipeEditor />
          {:else}{#key tab.path}<CodeView path={tab.path ?? ''} />{/key}{/if}
        </div>
        {#if app.bottom}
          <Resizer bind:value={app.layout.bottom} dir="y" invert min={100} max={640} />
          <div class="panel" style="height:{app.layout.bottom}px"><BottomPanel /></div>
        {/if}
      </div>
      {#if app.inspectorOpen}
        <Resizer bind:value={app.layout.inspector} invert min={260} max={560} />
        <div class="insp" style="width:{app.layout.inspector}px"><Inspector /></div>
      {/if}
    </div>
    <StatusBar />
  </div>

  <CommandPalette />
  <NewProjectDialog />
  <UsbDialog />
  <GalleryDialog />
  <DotfilesDialog />
  <ImportDialog />

  {#if drag.active && drag.data}
    <div class="ghost" style="left:{drag.x + 12}px; top:{drag.y + 12}px">{drag.data.label}</div>
  {/if}

  <div class="toasts">
    {#each app.toasts as t (t.id)}<div class="toast {t.kind}">{t.text}</div>{/each}
  </div>
{/if}

<style>
  .wb { display: flex; flex-direction: column; height: 100vh; }
  .main { flex: 1; display: flex; min-height: 0; }
  .side, .insp { flex: 0 0 auto; min-width: 0; height: 100%; }
  .center { flex: 1; min-width: 0; display: flex; flex-direction: column; background: var(--bg); }
  .editor { flex: 1; min-height: 0; position: relative; }
  .panel { flex: 0 0 auto; min-height: 0; }
  .ghost { position: fixed; z-index: 1000; pointer-events: none; padding: 4px 9px; background: var(--accent); color: var(--accent-fg); font-size: 12px; font-weight: 500; border-radius: var(--r); box-shadow: var(--shadow); }
  .toasts { position: fixed; right: 14px; bottom: 32px; display: flex; flex-direction: column; gap: 6px; z-index: 1001; }
  .toast { padding: 9px 12px; background: var(--bg-2); border: 1px solid var(--line-2); border-left: 3px solid var(--accent); border-radius: var(--r-lg); box-shadow: var(--shadow-lg); font-size: 12px; max-width: 440px; animation: toast-in 0.16s ease-out; }
  .toast.ok { border-left-color: var(--ok); }
  .toast.error { border-left-color: var(--err); color: var(--err); }
  @keyframes toast-in { from { opacity: 0; transform: translateY(6px); } }
  .loading { height: 100vh; display: grid; place-content: center; justify-items: center; gap: 16px; }
  .loading .bar { width: 160px; height: 2px; background: var(--line-2); overflow: hidden; }
  .loading .bar span { display: block; width: 40%; height: 100%; background: var(--accent); animation: load 1s ease-in-out infinite; }
  @keyframes load { from { transform: translateX(-100%); } to { transform: translateX(250%); } }
  .fatal { max-width: 640px; margin: 12vh auto; padding: 24px; }
  .fatal pre { background: var(--bg-2); border-radius: var(--r-lg); padding: 12px; white-space: pre-wrap; }
  .muted { color: var(--muted); }
</style>
