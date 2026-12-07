<script lang="ts">
  import Section from '../ui/Section.svelte';
  import Row from '../ui/Row.svelte';
  import Choice from '../ui/Choice.svelte';
  import Toggle from '../ui/Toggle.svelte';
  import Slider from '../ui/Slider.svelte';
  import Icon from '../Icon.svelte';
  import { allApps, app, tr } from '../../lib/state.svelte';
  import { drag, dropzone, dropIndex, startDrag } from '../../lib/drag.svelte';
  import { appLabel } from '../../lib/sim';

  const r = $derived(app.recipe);
  const d = $derived(r.dock);
  const comps = $derived(app.preview?.components);
  // GUI apps from the selected tools can go in the dock.
  const candidates = $derived(
    ['files', 'browser', 'terminal', ...allApps().filter((id) => app.catalog?.apps[id] && !app.catalog.apps[id].terminal && !app.catalog.apps[id].hidden)].filter((id) => !d.apps.includes(id)),
  );
  let listEl = $state<HTMLElement>();

  function onDrop(data: any, pos: { x: number; y: number; el: HTMLElement }) {
    let index = dropIndex(pos.el, pos.x, pos.y, true);
    const id = data.payload.id as string;
    const from = d.apps.indexOf(id);
    if (from >= 0) {
      d.apps.splice(from, 1);
      if (from < index) index--;
    }
    d.apps.splice(index, 0, id);
  }
</script>

<Section title="Dock" hint={tr('Un dock façon macOS (Quickshell). Glisse les applications pour les ordonner.', 'A macOS-style dock (Quickshell). Drag apps to reorder them.')}>
  <Toggle bind:checked={d.enabled} label={tr('Afficher un dock', 'Show a dock')} />
  {#if d.enabled && comps?.quickshell_missing}
    <p class="warn"><Icon name="alert" size={14} /> {tr('Quickshell est indisponible sur cette distribution : le dock ne sera pas installé.', 'Quickshell is not available on this distribution: the dock will not be installed.')}</p>
  {/if}
  {#if d.enabled}
    <Row label={tr('Position', 'Position')}><Choice bind:value={d.position} options={['bottom', 'left', 'right']} /></Row>
    <Row label={tr('Taille des icônes', 'Icon size')}><Slider bind:value={d.icon_size} min={28} max={80} unit="px" /></Row>
    <Toggle bind:checked={d.autohide} label={tr('Masquer automatiquement', 'Auto-hide')} />
  {/if}
</Section>

{#if d.enabled}
  <Section title={tr('Applications du dock', 'Dock apps')}>
    <div class="list" class:over={drag.over != null && drag.over === listEl} bind:this={listEl} use:dropzone={{ accept: ['dock-app'], onDrop }}>
      {#each d.apps as id, i (id)}
        <div class="row" data-index={i} onpointerdown={(e) => startDrag(e, { type: 'dock-app', payload: { id }, label: appLabel(id, app.catalog?.apps) })} role="button" tabindex="0">
          <Icon name="grip" size={14} />
          <span>{appLabel(id, app.catalog?.apps)}</span>
          <button class="x" onpointerdown={(e) => e.stopPropagation()} onclick={() => d.apps.splice(i, 1)} aria-label="remove"><Icon name="x" size={12} /></button>
        </div>
      {/each}
    </div>
    {#if candidates.length}
      <div class="add-label">{tr('Ajouter', 'Add')}</div>
      <div class="cands">
        {#each candidates as id}
          <button class="cand" onclick={() => d.apps.push(id)}><Icon name="plus" size={12} /> {appLabel(id, app.catalog?.apps)}</button>
        {/each}
      </div>
    {/if}
  </Section>
{/if}

<style>
  .warn { display: flex; gap: 6px; align-items: flex-start; margin: 0; color: var(--warn); font-size: 12px; line-height: 1.4; }
  .list { display: flex; flex-direction: column; gap: 4px; padding: 4px; border-radius: var(--r); border: 1px dashed transparent; }
  .list.over { border-color: var(--accent); }
  .row { display: flex; align-items: center; gap: 8px; padding: 6px 8px; border-radius: var(--r); background: var(--bg-2); cursor: grab; font-size: 12.5px; user-select: none; color: var(--fg-2); }
  .row span { flex: 1; color: var(--fg); }
  .x { border: 0; background: transparent; color: var(--muted); cursor: pointer; display: flex; }
  .add-label { font-size: 11.5px; color: var(--muted); }
  .cands { display: flex; flex-wrap: wrap; gap: 5px; }
  .cand { display: inline-flex; align-items: center; gap: 4px; padding: 4px 8px; border-radius: var(--r); border: 1px solid var(--line-2); background: transparent; color: var(--fg-2); cursor: pointer; font-size: 12px; }
</style>
