<script lang="ts">
  // Arrange tools for the selected widgets, floating over the preview.
  import Icon from '../Icon.svelte';
  import { tr } from '../../lib/state.svelte';
  import {
    alignSelection, deleteSelection, distributeSelection, duplicateSelection, fitSelectionToGrid,
    matchSelection, mirrorSelection, restack, selectedIds,
  } from '../../lib/arrange';
  import type { AlignMode } from '../../lib/layout.svelte';

  const n = $derived(selectedIds().length);
  const on = $derived(n > 1 ? tr('entre eux', 'to each other') : tr('sur l’écran', 'on the screen'));
  const ALIGN: [AlignMode, string, string, string][] = [
    ['left', 'alignLeft', 'Aligner à gauche', 'Align left'],
    ['hcenter', 'alignHCenter', 'Centrer horizontalement', 'Center horizontally'],
    ['right', 'alignRight', 'Aligner à droite', 'Align right'],
    ['top', 'alignTop', 'Aligner en haut', 'Align top'],
    ['vcenter', 'alignVCenter', 'Centrer verticalement', 'Center vertically'],
    ['bottom', 'alignBottom', 'Aligner en bas', 'Align bottom'],
  ];
</script>

<div class="bar" class:off={!n} role="toolbar" aria-label={tr('Disposition', 'Arrange')}>
    <span class="count">{n ? `${n} ${n > 1 ? 'widgets' : 'widget'}` : tr('Aucun widget', 'No widget')}</span>
    <span class="sep"></span>
    {#each ALIGN as [m, icon, fr, en]}
      <button onclick={() => alignSelection(m)} disabled={!n} title="{tr(fr, en)} ({on})"><Icon name={icon} size={15} /></button>
    {/each}
    <span class="sep"></span>
    <button onclick={() => distributeSelection('x')} disabled={n < 3} title={tr('Répartir : espaces égaux à l’horizontale (3 widgets ou plus)', 'Distribute: equal horizontal gaps (3 widgets or more)')}><Icon name="distH" size={15} /></button>
    <button onclick={() => distributeSelection('y')} disabled={n < 3} title={tr('Répartir : espaces égaux à la verticale (3 widgets ou plus)', 'Distribute: equal vertical gaps (3 widgets or more)')}><Icon name="distV" size={15} /></button>
    <button onclick={() => matchSelection('w')} disabled={n < 2} title={tr('Même largeur que le dernier cliqué', 'Same width as the last one clicked')}><Icon name="matchW" size={15} /></button>
    <button onclick={() => matchSelection('h')} disabled={n < 2} title={tr('Même hauteur que le dernier cliqué', 'Same height as the last one clicked')}><Icon name="matchH" size={15} /></button>
    <span class="sep"></span>
    <button onclick={fitSelectionToGrid} disabled={!n} title={tr('Caler sur la grille : bords sur les colonnes et rangées les plus proches', 'Fit to the grid: edges on the nearest columns and rows')}><Icon name="fitGrid" size={15} /></button>
    <button onclick={mirrorSelection} disabled={!n} title={tr('Retourner : position symétrique par rapport au milieu de l’écran', 'Flip: symmetric position across the middle of the screen')}><Icon name="mirror" size={15} /></button>
    <button onclick={() => duplicateSelection('mirror')} disabled={!n} title={tr('Copie symétrique de l’autre côté de l’écran', 'Symmetric copy on the other side of the screen')}><Icon name="split" size={15} /></button>
    <button onclick={() => duplicateSelection()} disabled={!n} title={tr('Dupliquer (Ctrl+D)', 'Duplicate (Ctrl+D)')}><Icon name="copy" size={15} /></button>
    <span class="sep"></span>
    <button onclick={() => restack('front')} disabled={!n} title={tr('Premier plan', 'Bring to front')}><Icon name="front" size={15} /></button>
    <button onclick={() => restack('back')} disabled={!n} title={tr('Arrière-plan', 'Send to back')}><Icon name="back" size={15} /></button>
    <button class="danger" onclick={deleteSelection} disabled={!n} title={tr('Supprimer (Suppr)', 'Delete (Del)')}><Icon name="trash" size={15} /></button>
    {#if !n}
      <span class="tip">{tr('Clic, Maj+clic ou lasso pour sélectionner · Ctrl+A : tout', 'Click, Shift+click or lasso to select · Ctrl+A: all')}</span>
    {/if}
  </div>

<style>
  .bar { display: flex; align-items: center; gap: 1px; height: 34px; padding: 0 8px; border-bottom: 1px solid var(--line); background: var(--panel); overflow-x: auto; overflow-y: hidden; scrollbar-width: none; flex: 0 0 auto; }
  .count { font-size: 11.5px; color: var(--fg-2); padding: 0 6px; white-space: nowrap; font-variant-numeric: tabular-nums; min-width: 72px; }
  .bar.off .count { color: var(--muted); }
  .tip { margin-left: 10px; color: var(--muted); font-size: 11.5px; white-space: nowrap; }
  .sep { width: 1px; height: 18px; background: var(--line); margin: 0 4px; flex: 0 0 auto; }
  button { width: 26px; height: 26px; flex: 0 0 auto; display: grid; place-items: center; border: 0; border-radius: 6px; background: transparent; color: var(--fg-2); cursor: pointer; }
  button:hover:not(:disabled) { background: var(--bg-3); color: var(--fg); }
  button:disabled { opacity: 0.3; cursor: default; }
  button.danger:hover { color: var(--err, #f87171); }
</style>
