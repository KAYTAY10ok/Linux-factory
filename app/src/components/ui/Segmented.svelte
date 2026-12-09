<script lang="ts">
  let { value = $bindable(), options }: { value: any; options: { value: any; label: string; icon?: string }[] } = $props();
</script>

<div class="seg" role="radiogroup">
  {#each options as o}
    <button class:on={value === o.value} onclick={() => (value = o.value)} role="radio" aria-checked={value === o.value}>{o.label}</button>
  {/each}
</div>

<style>
  .seg { display: flex; gap: 2px; padding: 2px; border: 1px solid var(--line); border-radius: var(--r); background: var(--bg-0); height: 28px; }
  button { flex: 1; border: 0; border-radius: 4px; background: transparent; color: var(--fg-2); font-size: 11.5px; padding: 0 6px; cursor: pointer; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
    button:hover:not(.on) { background: var(--bg-3); color: var(--fg); }
  button.on { background: var(--bg-3); color: var(--fg); font-weight: 500; box-shadow: var(--shadow-sm), inset 0 0 0 1px var(--line-2); }
</style>
