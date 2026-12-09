<script lang="ts">
  // Drag handle between two panes. `dir` is the axis; `invert` when the pane grows to the left/top.
  import { saveLayout } from '../../lib/state.svelte';
  let {
    value = $bindable(),
    dir = 'x',
    invert = false,
    min = 160,
    max = 640,
  }: { value: number; dir?: 'x' | 'y'; invert?: boolean; min?: number; max?: number } = $props();
  let active = $state(false);

  function down(e: PointerEvent) {
    if (e.button !== 0) return;
    e.preventDefault();
    const start = dir === 'x' ? e.clientX : e.clientY;
    const from = value;
    active = true;
    document.body.classList.add('resizing');
    document.body.style.cursor = dir === 'x' ? 'col-resize' : 'row-resize';
    const move = (ev: PointerEvent) => {
      const d = (dir === 'x' ? ev.clientX : ev.clientY) - start;
      value = Math.round(Math.min(max, Math.max(min, from + (invert ? -d : d))));
    };
    const up = () => {
      active = false;
      document.body.classList.remove('resizing');
      document.body.style.cursor = '';
      window.removeEventListener('pointermove', move);
      window.removeEventListener('pointerup', up);
      saveLayout();
    };
    window.addEventListener('pointermove', move);
    window.addEventListener('pointerup', up);
  }
</script>

<div class="rz {dir}" class:active onpointerdown={down} role="separator" aria-orientation={dir === 'x' ? 'vertical' : 'horizontal'}></div>

<style>
  .rz { position: relative; z-index: 5; flex: 0 0 auto; }
  .rz.x { width: 4px; margin: 0 -2px; cursor: col-resize; }
  .rz.y { height: 4px; margin: -2px 0; cursor: row-resize; }
  .rz:hover, .rz.active { background: var(--accent); transition: background 0.1s 0.25s; }
  .rz.active { transition: none; }
</style>
