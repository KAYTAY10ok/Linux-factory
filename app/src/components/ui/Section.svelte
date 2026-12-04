<script lang="ts">
  import type { Snippet } from 'svelte';
  let { title, hint = '', children, open = $bindable(true) }: { title: string; hint?: string; children: Snippet; open?: boolean } = $props();
</script>

<section class="section">
  <button class="head" onclick={() => (open = !open)} aria-expanded={open}>
    <span class="chev" class:open>›</span>
    <span class="title">{title}</span>
  </button>
  {#if open}
    {#if hint}<p class="hint">{hint}</p>{/if}
    <div class="body">{@render children()}</div>
  {/if}
</section>

<style>
  .section { border-bottom: 1px solid var(--line); padding: 10px 14px 12px; }
  .head { all: unset; display: flex; align-items: center; gap: 8px; cursor: pointer; width: 100%; font-weight: 650; font-size: 12.5px; letter-spacing: 0.02em; text-transform: uppercase; color: var(--fg-2); }
  .chev { transition: transform 0.15s; display: inline-block; width: 10px; color: var(--muted); }
  .chev.open { transform: rotate(90deg); }
  .hint { margin: 6px 0 0; color: var(--muted); font-size: 12px; line-height: 1.45; }
  .body { display: flex; flex-direction: column; gap: 9px; margin-top: 10px; }
</style>
