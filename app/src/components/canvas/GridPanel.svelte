<script lang="ts">
  // Grid settings, floating over the preview.
  import Row from '../ui/Row.svelte';
  import Slider from '../ui/Slider.svelte';
  import Toggle from '../ui/Toggle.svelte';
  import Icon from '../Icon.svelte';
  import { tr } from '../../lib/state.svelte';
  import { grid, gridCells } from '../../lib/layout.svelte';
  import { gridArea } from '../../lib/arrange';

  let { onclose }: { onclose: () => void } = $props();
  const cells = $derived(gridCells(gridArea(), grid));

  // Common layouts: columns × rows, margin, gutter.
  const PRESETS = [
    { label: '12 × 6', cols: 12, rows: 6, margin: 24, gutter: 16 },
    { label: '6 × 4', cols: 6, rows: 4, margin: 32, gutter: 24 },
    { label: '4 × 3', cols: 4, rows: 3, margin: 40, gutter: 24 },
    { label: '3 × 3', cols: 3, rows: 3, margin: 48, gutter: 32 },
    { label: '16 × 9', cols: 16, rows: 9, margin: 0, gutter: 0 },
    { label: '24 × 12', cols: 24, rows: 12, margin: 12, gutter: 8 },
  ];
</script>

<div class="panel" role="dialog" aria-label={tr('Grille', 'Grid')}>
  <header>
    <Icon name="grid" size={14} /> <b>{tr('Grille', 'Grid')}</b>
    <button class="x" onclick={onclose} title={tr('Fermer', 'Close')}><Icon name="x" size={13} /></button>
  </header>
  <div class="toggles">
    <Toggle bind:checked={grid.show} label={tr('Afficher la grille (G)', 'Show the grid (G)')} />
    <Toggle bind:checked={grid.snap} label={tr('Aimanter à la grille', 'Snap to the grid')} />
    <Toggle bind:checked={grid.guides} label={tr('Guides intelligents (bords, centres, autres éléments)', 'Smart guides (edges, centers, other items)')} />
    <Toggle bind:checked={grid.avoidBar} label={tr('Sous la barre seulement', 'Below the bar only')} />
  </div>
  <div class="presets">
    {#each PRESETS as p}
      <button class:on={grid.cols === p.cols && grid.rows === p.rows && grid.margin === p.margin && grid.gutter === p.gutter} onclick={() => Object.assign(grid, { cols: p.cols, rows: p.rows, margin: p.margin, gutter: p.gutter, show: true })}>{p.label}</button>
    {/each}
  </div>
  <Row label={tr('Colonnes', 'Columns')}><Slider bind:value={grid.cols} min={1} max={32} /></Row>
  <Row label={tr('Rangées', 'Rows')}><Slider bind:value={grid.rows} min={1} max={24} /></Row>
  <Row label={tr('Marge', 'Margin')}><Slider bind:value={grid.margin} min={0} max={200} unit="px" /></Row>
  <Row label={tr('Gouttière', 'Gutter')}><Slider bind:value={grid.gutter} min={0} max={120} unit="px" /></Row>
  <p class="hint">
    {tr('Cellule', 'Cell')} : {Math.round(cells.cw)} × {Math.round(cells.rh)} px ·
    {tr('Alt pendant un glisser : sans aimant. Maj : un seul axe. Maj + flèches : une cellule.', 'Alt while dragging: no snapping. Shift: one axis. Shift + arrows: one cell.')}
  </p>
</div>

<style>
  .panel { position: absolute; top: 10px; right: 10px; z-index: 30; width: 300px; display: flex; flex-direction: column; gap: 8px; padding: 10px 12px 12px; border-radius: 10px; background: var(--panel); border: 1px solid var(--line-2); box-shadow: var(--shadow-lg, 0 12px 40px rgba(0, 0, 0, 0.45)); }
  header { display: flex; align-items: center; gap: 6px; font-size: 12px; }
  header b { flex: 1; font-weight: 600; }
  .x { border: 0; background: transparent; color: var(--fg-2); cursor: pointer; display: grid; place-items: center; width: 22px; height: 22px; border-radius: 5px; }
  .x:hover { background: var(--bg-3); color: var(--fg); }
  .toggles { display: flex; flex-direction: column; gap: 6px; }
  .presets { display: grid; grid-template-columns: repeat(3, 1fr); gap: 4px; }
  .presets button { height: 24px; border-radius: 5px; border: 1px solid var(--line); background: transparent; color: var(--fg-2); font-size: 11.5px; cursor: pointer; font-variant-numeric: tabular-nums; }
  .presets button:hover { color: var(--fg); background: var(--bg-3); }
  .presets button.on { border-color: var(--accent); color: var(--fg); }
  .hint { margin: 0; color: var(--muted); font-size: 11px; line-height: 1.45; }
</style>
