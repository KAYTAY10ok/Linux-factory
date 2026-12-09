<script lang="ts">
  import Explorer from './side/Explorer.svelte';
  import Layers from './side/Layers.svelte';
  import Library from './side/Library.svelte';
  import Packages from './side/Packages.svelte';
  import Files from './side/Files.svelte';
  import Icon from '../Icon.svelte';
  import { app, tr } from '../../lib/state.svelte';

  const TITLES: Record<string, [string, string]> = {
    explorer: ['Explorateur', 'Explorer'],
    layers: ['Calques', 'Layers'],
    library: ['Bibliothèque', 'Library'],
    software: ['Paquets', 'Packages'],
    files: ['Fichiers générés', 'Generated files'],
  };
</script>

<aside class="side">
  <div class="head">
    <span class="caps">{tr(...TITLES[app.view])}</span>
    <button class="x" onclick={() => (app.sideOpen = false)} title={tr('Masquer (Ctrl+B)', 'Hide (Ctrl+B)')}><Icon name="panelLeft" size={13} /></button>
  </div>
  <div class="body">
    {#if app.view === 'explorer'}<Explorer />
    {:else if app.view === 'layers'}<Layers />
    {:else if app.view === 'library'}<Library />
    {:else if app.view === 'software'}<Packages />
    {:else}<Files />{/if}
  </div>
</aside>

<style>
  .side { display: flex; flex-direction: column; height: 100%; background: var(--bg-1); border-right: 1px solid var(--line); min-width: 0; }
  .head { display: flex; align-items: center; justify-content: space-between; height: 32px; padding: 0 6px 0 12px; flex: 0 0 auto; }
  .x { display: grid; place-items: center; width: 24px; height: 24px; border: 0; border-radius: var(--r); background: transparent; color: var(--dim); cursor: pointer; }
  .x:hover { color: var(--fg); background: var(--bg-3); }
  .body { flex: 1; overflow-y: auto; overflow-x: hidden; min-height: 0; }
</style>
