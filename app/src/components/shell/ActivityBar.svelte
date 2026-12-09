<script lang="ts">
  // Far-left icon column (VS Code): side bar views, then panels.
  import Icon from '../Icon.svelte';
  import { app, issues, tr, type SideView } from '../../lib/state.svelte';

  const VIEWS: { id: SideView; icon: string; fr: string; en: string }[] = [
    { id: 'explorer', icon: 'explorer', fr: 'Explorateur du système', en: 'System explorer' },
    { id: 'layers', icon: 'layers', fr: 'Calques du bureau', en: 'Desktop layers' },
    { id: 'library', icon: 'library', fr: 'Bibliothèque (thèmes, widgets, modules)', en: 'Library (themes, widgets, modules)' },
    { id: 'software', icon: 'package', fr: 'Paquets', en: 'Packages' },
    { id: 'files', icon: 'files', fr: 'Fichiers générés', en: 'Generated files' },
  ];
  function pick(id: SideView) {
    if (app.view === id && app.sideOpen) app.sideOpen = false;
    else {
      app.view = id;
      app.sideOpen = true;
    }
  }
  const errors = $derived(issues().filter((i) => i.level === 'error').length);
</script>

<nav class="activity">
  {#each VIEWS as v}
    <button class:on={app.sideOpen && app.view === v.id} onclick={() => pick(v.id)} title={tr(v.fr, v.en)} aria-label={tr(v.fr, v.en)}>
      <Icon name={v.icon} size={20} />
      {#if v.id === 'explorer' && errors}<span class="dot">{errors}</span>{/if}
    </button>
  {/each}
  <div class="grow"></div>
  <button class:on={app.bottom === 'terminal'} onclick={() => (app.bottom = app.bottom === 'terminal' ? '' : 'terminal')} title={tr('Terminal (Ctrl+`)', 'Terminal (Ctrl+`)')}>
    <Icon name="terminal" size={19} />
  </button>
  <button onclick={() => (app.palette = true)} title={tr('Palette de commandes (Ctrl+Shift+P)', 'Command palette (Ctrl+Shift+P)')}>
    <Icon name="command" size={18} />
  </button>
</nav>

<style>
  .activity { display: flex; flex-direction: column; width: 44px; background: var(--bg-0); border-right: 1px solid var(--line); }
  button { position: relative; display: grid; place-items: center; width: 32px; height: 32px; margin: 6px 6px 0; border: 0; border-radius: var(--r-lg); background: transparent; color: var(--dim); cursor: pointer; }
  button:hover { color: var(--fg-2); background: var(--bg-2); }
  button.on { color: var(--fg); background: var(--bg-3); }
  .grow { flex: 1; }
  .dot { position: absolute; right: -3px; bottom: -2px; min-width: 15px; height: 14px; padding: 0 3px; border-radius: 999px; box-shadow: 0 0 0 2px var(--bg-0); background: var(--err); color: #fff; font: 700 9.5px/14px var(--mono); text-align: center; }
</style>
