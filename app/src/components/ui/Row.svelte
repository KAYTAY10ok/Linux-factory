<script lang="ts">
  import type { Snippet } from 'svelte';
  let { label, hint = '', children, stack = false }: { label: string; hint?: string; children: Snippet; stack?: boolean } = $props();
</script>

<div class="row" class:stack title={hint}>
  <span class="label">{label}</span>
  <div class="ctl">{@render children()}</div>
</div>

<style>
  .row { display: grid; grid-template-columns: 118px 1fr; align-items: center; gap: 10px; min-height: 28px; }
  .row.stack { grid-template-columns: 1fr; gap: 6px; }
  .label { color: var(--fg-2); font-size: 12.5px; }
  .ctl { min-width: 0; display: flex; align-items: center; gap: 6px; }
  .ctl > :global(*) { flex: 1; min-width: 0; }
</style>
