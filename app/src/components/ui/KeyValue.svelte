<script lang="ts">
  // Editable key → value table (sysctl, environment variables).
  import { tr } from '../../lib/state.svelte';
  let {
    map = $bindable({}),
    keyPlaceholder = 'key',
    valuePlaceholder = 'value',
    sep = '=',
  }: { map: Record<string, string>; keyPlaceholder?: string; valuePlaceholder?: string; sep?: string } = $props();
  let k = $state('');
  let v = $state('');
  function add() {
    const key = k.trim();
    if (!key) return;
    map[key] = v.trim();
    k = v = '';
  }
</script>

<div class="kv">
  {#each Object.entries(map) as [key, val] (key)}
    <div class="item">
      <span class="k" title={key}>{key}</span>
      <span class="sep">{sep}</span>
      <input class="val" value={val} oninput={(e) => (map[key] = (e.target as HTMLInputElement).value)} spellcheck="false" />
      <button class="x" title={tr('Retirer', 'Remove')} onclick={() => delete map[key]}>×</button>
    </div>
  {/each}
  <div class="item add">
    <input class="k-in" bind:value={k} placeholder={keyPlaceholder} spellcheck="false" onkeydown={(e) => e.key === 'Enter' && add()} />
    <span class="sep">{sep}</span>
    <input class="val" bind:value={v} placeholder={valuePlaceholder} spellcheck="false" onkeydown={(e) => e.key === 'Enter' && add()} />
    <button class="x plus" onclick={add} disabled={!k.trim()}>+</button>
  </div>
</div>

<style>
  .kv { display: flex; flex-direction: column; border: 1px solid var(--line-2); border-radius: var(--r); overflow: hidden; background: var(--bg-0); font-family: var(--mono); font-size: 11.5px; }
  .item { display: flex; align-items: center; height: 24px; border-bottom: 1px solid var(--line); }
  .item:last-child { border-bottom: 0; }
  .k { flex: 0 0 46%; padding-left: 8px; color: var(--accent-2); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .sep { color: var(--dim); padding: 0 4px; }
  input { border: 0; height: 22px; background: transparent; box-shadow: none; font-family: var(--mono); font-size: 11.5px; padding: 0 6px; }
  .k-in { flex: 0 0 46%; }
  .val { flex: 1; }
  .x { border: 0; background: transparent; color: var(--muted); width: 24px; height: 22px; cursor: pointer; font-size: 14px; flex: 0 0 24px; }
  .x:hover:not(:disabled) { color: var(--err); background: var(--bg-3); }
  .plus { background: var(--bg-2); color: var(--fg); }
  .plus:hover:not(:disabled) { color: var(--accent-2) !important; }
</style>
