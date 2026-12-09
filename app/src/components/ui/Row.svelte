<script lang="ts">
  import type { Snippet } from 'svelte';
  let {
    label,
    hint = '',
    children,
    stack = false,
    path = '',
  }: { label: string; hint?: string; children: Snippet; stack?: boolean; path?: string } = $props();
</script>

<div class="row" class:stack title={hint || path}>
  <span class="label">{label}</span>
  <div class="ctl">{@render children()}</div>
</div>

<style>
  .row { display: grid; grid-template-columns: minmax(92px, 38%) 1fr; align-items: center; gap: 8px; min-height: var(--row); }
  .row.stack { grid-template-columns: 1fr; gap: 4px; }
  .label { color: var(--fg-2); font-size: 11.5px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .ctl { min-width: 0; display: flex; align-items: center; gap: 6px; }
  .ctl > :global(*) { flex: 1; min-width: 0; }
</style>
