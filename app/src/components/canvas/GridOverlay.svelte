<script lang="ts">
  // Over the preview: the grid's columns and rows, the snapping guides,
  // the lasso and the position / size readout while dragging.
  import { SH, SW, grid, gridCells, type Box, type Guide } from '../../lib/layout.svelte';

  let {
    area,
    scale,
    guides = [],
    lasso = null,
    hud = null,
  }: { area: Box; scale: number; guides?: Guide[]; lasso?: Box | null; hud?: { x: number; y: number; text: string } | null } = $props();

  const cells = $derived(gridCells(area, grid));
  const px = $derived(1 / scale);
</script>

<div class="overlay" style="--px:{px}px">
  {#if grid.show}
    <div class="frame" style="left:{area.x + grid.margin}px; top:{area.y + grid.margin}px; width:{area.w - 2 * grid.margin}px; height:{area.h - 2 * grid.margin}px"></div>
    {#each cells.xs as [a, b], i (i)}
      <div class="col" style="left:{a}px; width:{b - a}px; top:{area.y + grid.margin}px; height:{area.h - 2 * grid.margin}px"></div>
    {/each}
    {#each cells.ys as [a, b], i (i)}
      <div class="row" style="top:{a}px; height:{b - a}px; left:{area.x + grid.margin}px; width:{area.w - 2 * grid.margin}px"></div>
    {/each}
    <div class="axis v" style="left:{SW / 2}px"></div>
    <div class="axis h" style="top:{SH / 2}px"></div>
  {/if}

  {#each guides as g, i (i)}
    {#if g.axis === 'x'}
      <div class="guide {g.kind}" style="left:{g.at}px; top:{g.from}px; height:{g.to - g.from}px; width:var(--px)"></div>
    {:else}
      <div class="guide {g.kind}" style="top:{g.at}px; left:{g.from}px; width:{g.to - g.from}px; height:var(--px)"></div>
    {/if}
  {/each}

  {#if lasso}
    <div class="lasso" style="left:{lasso.x}px; top:{lasso.y}px; width:{lasso.w}px; height:{lasso.h}px"></div>
  {/if}

  {#if hud}
    <div class="hud" style="left:{hud.x}px; top:{hud.y}px; font-size:{11 * px}px; padding:{2 * px}px {6 * px}px; border-radius:{4 * px}px; margin-top:{6 * px}px">{hud.text}</div>
  {/if}
</div>

<style>
  .overlay { position: absolute; inset: 0; z-index: 60; pointer-events: none; }
  .frame { position: absolute; outline: var(--px) dashed color-mix(in srgb, var(--a) 70%, transparent); }
  .col { position: absolute; background: color-mix(in srgb, var(--a) 9%, transparent); box-shadow: inset var(--px) 0 0 color-mix(in srgb, var(--a) 45%, transparent), inset calc(-1 * var(--px)) 0 0 color-mix(in srgb, var(--a) 45%, transparent); }
  .row { position: absolute; background: color-mix(in srgb, var(--a) 5%, transparent); box-shadow: inset 0 var(--px) 0 color-mix(in srgb, var(--a) 30%, transparent), inset 0 calc(-1 * var(--px)) 0 color-mix(in srgb, var(--a) 30%, transparent); }
  .axis { position: absolute; background: color-mix(in srgb, var(--a) 55%, transparent); }
  .axis.v { top: 0; bottom: 0; width: var(--px); }
  .axis.h { left: 0; right: 0; height: var(--px); }
  .guide { position: absolute; background: #ff3d8b; box-shadow: 0 0 0 calc(0.5 * var(--px)) rgba(255, 61, 139, 0.35); }
  .guide.grid { background: #3dc7ff; }
  .guide.screen { background: #ffb03d; }
  .lasso { position: absolute; border: var(--px) solid var(--a); background: color-mix(in srgb, var(--a) 14%, transparent); }
  .hud { position: absolute; white-space: nowrap; background: rgba(10, 10, 14, 0.85); color: #fff; font-family: 'JetBrains Mono', ui-monospace, monospace; }
</style>
