<script lang="ts">
  let { value = $bindable(), options }: { value: any; options: { value: any; label: string; icon?: string }[] } = $props();
</script>

<div class="seg" role="radiogroup">
  {#each options as o}
    <button class:on={value === o.value} onclick={() => (value = o.value)} role="radio" aria-checked={value === o.value}>{o.label}</button>
  {/each}
</div>

<style>
  .seg { display: flex; border: 1px solid var(--line-2); background: var(--bg-0); height: 24px; }
  button { flex: 1; border: 0; border-right: 1px solid var(--line-2); background: transparent; color: var(--fg-2); font-size: 11.5px; padding: 0 6px; cursor: pointer; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  button:last-child { border-right: 0; }
  button:hover:not(.on) { background: var(--bg-3); color: var(--fg); }
  button.on { background: var(--accent); color: var(--accent-fg); font-weight: 600; }
</style>
