<script lang="ts">
  // Editable list of strings (kernel parameters, modules, services, hosts…).
  import { tr } from '../../lib/state.svelte';
  let {
    items = $bindable([]),
    placeholder = '',
    suggestions = [],
    mono = true,
  }: { items: string[]; placeholder?: string; suggestions?: string[]; mono?: boolean } = $props();
  let draft = $state('');
  const listId = `l${Math.random().toString(36).slice(2, 8)}`;

  function add() {
    for (const v of draft.split(/[\s,]+/).map((s) => s.trim()).filter(Boolean)) {
      if (!items.includes(v)) items.push(v);
    }
    draft = '';
  }
  const free = $derived(suggestions.filter((s) => !items.includes(s)));
</script>

<div class="list" class:mono>
  {#each items as it, i (it + i)}
    <div class="item">
      <span class="v" title={it}>{it}</span>
      <button class="x" title={tr('Retirer', 'Remove')} onclick={() => items.splice(i, 1)}>×</button>
    </div>
  {/each}
  <div class="add">
    <input bind:value={draft} {placeholder} list={listId} onkeydown={(e) => e.key === 'Enter' && add()} spellcheck="false" />
    <button class="btn" onclick={add} disabled={!draft.trim()}>+</button>
  </div>
  {#if free.length}
    <datalist id={listId}>{#each free as s}<option value={s}></option>{/each}</datalist>
  {/if}
</div>

<style>
  .list { display: flex; flex-direction: column; border: 1px solid var(--line-2); border-radius: var(--r); overflow: hidden; background: var(--bg-0); }
  .item { display: flex; align-items: center; height: 22px; padding-left: 8px; border-bottom: 1px solid var(--line); }
  .item:hover { background: var(--bg-2); }
  .v { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 11.5px; }
  .mono .v { font-family: var(--mono); color: var(--accent-2); }
  .x { border: 0; background: transparent; color: var(--muted); width: 24px; height: 22px; cursor: pointer; font-size: 14px; line-height: 1; }
  .x:hover { color: var(--err); background: var(--bg-3); }
  .add { display: flex; }
  .add input { border: 0; height: 24px; background: transparent; box-shadow: none; }
  .mono .add input { font-family: var(--mono); font-size: 11.5px; }
  .add .btn { border: 0; border-left: 1px solid var(--line-2); width: 28px; padding: 0; background: var(--bg-2); }
</style>
