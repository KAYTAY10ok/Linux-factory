<script lang="ts">
  let { value = $bindable(), options }: { value: any; options: { value: any; label: string; icon?: string }[] } = $props();
</script>

<div class="seg" role="radiogroup">
  {#each options as o}
    <button class:on={value === o.value} onclick={() => (value = o.value)} role="radio" aria-checked={value === o.value}>{o.label}</button>
  {/each}
</div>

<style>
  .seg { display: flex; background: var(--bg-2); border: 1px solid var(--line); border-radius: 8px; padding: 2px; gap: 2px; }
  button { flex: 1; border: 0; background: transparent; color: var(--fg-2); font-size: 12px; padding: 4px 6px; border-radius: 6px; cursor: pointer; white-space: nowrap; }
  button.on { background: var(--accent); color: var(--accent-fg); font-weight: 600; }
</style>
