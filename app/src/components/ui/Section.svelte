<script lang="ts">
  import type { Snippet } from 'svelte';
  let {
    title,
    hint = '',
    children,
    open = $bindable(true),
    count = undefined,
    actions = undefined,
  }: { title: string; hint?: string; children: Snippet; open?: boolean; count?: number | string; actions?: Snippet } = $props();
</script>

<section class="section" class:closed={!open}>
  <div class="head">
    <button class="toggle" onclick={() => (open = !open)} aria-expanded={open}>
      <svg class="chev" class:open width="8" height="8" viewBox="0 0 8 8"><path d="M2 1l4 3-4 3z" fill="currentColor" /></svg>
      <span class="title">{title}</span>
      {#if count !== undefined}<span class="count">{count}</span>{/if}
    </button>
    {#if actions}<div class="actions">{@render actions()}</div>{/if}
  </div>
  {#if open}
    <div class="body">
      {#if hint}<p class="hint">{hint}</p>{/if}
      {@render children()}
    </div>
  {/if}
</section>

<style>
  .section { border-bottom: 1px solid var(--line); }
  .head { display: flex; align-items: center; height: 26px; background: var(--bg-2); border-top: 1px solid #ffffff08; padding-right: 6px; }
  .toggle { all: unset; flex: 1; display: flex; align-items: center; gap: 7px; height: 100%; padding: 0 10px; cursor: pointer; min-width: 0; }
  .toggle:hover .title { color: var(--fg); }
  .chev { color: var(--muted); transition: transform 0.12s; flex: 0 0 auto; }
  .chev.open { transform: rotate(90deg); }
  .title { font-size: 10.5px; font-weight: 700; letter-spacing: 0.07em; text-transform: uppercase; color: var(--fg-2); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .count { font: 10px var(--mono); color: var(--muted); }
  .actions { display: flex; gap: 2px; }
  .body { display: flex; flex-direction: column; gap: 6px; padding: 8px 10px 10px; }
  .hint { margin: 0 0 2px; color: var(--muted); font-size: 11.5px; line-height: 1.45; }
</style>
