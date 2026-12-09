<script lang="ts">
  // Lines of "address name…" (spaces allowed, unlike ListEditor).
  import { tr } from '../../lib/state.svelte';
  let { hosts = $bindable([]) }: { hosts: string[] } = $props();
  let ip = $state('');
  let names = $state('');
  function add() {
    const line = `${ip.trim()} ${names.trim().split(/\s+/).join(' ')}`.trim();
    if (ip.trim() && names.trim() && !hosts.includes(line)) hosts.push(line);
    ip = names = '';
  }
</script>

<div class="h">
  {#each hosts as l, i (l + i)}
    <div class="row"><span class="ip">{l.split(/\s+/)[0]}</span><span class="nm">{l.split(/\s+/).slice(1).join(' ')}</span><button class="x" onclick={() => hosts.splice(i, 1)} title={tr('Retirer', 'Remove')}>×</button></div>
  {/each}
  <div class="row add">
    <input bind:value={ip} placeholder="192.168.1.10" spellcheck="false" onkeydown={(e) => e.key === 'Enter' && add()} />
    <input bind:value={names} placeholder="nas nas.lan" spellcheck="false" onkeydown={(e) => e.key === 'Enter' && add()} />
    <button class="x plus" onclick={add} disabled={!ip.trim() || !names.trim()}>+</button>
  </div>
</div>

<style>
  .h { display: flex; flex-direction: column; border: 1px solid var(--line-2); border-radius: var(--r); overflow: hidden; background: var(--bg-0); font: 11.5px var(--mono); }
  .row { display: flex; align-items: center; height: 24px; border-bottom: 1px solid var(--line); }
  .row:last-child { border-bottom: 0; }
  .ip { flex: 0 0 40%; padding-left: 8px; color: var(--accent-2); overflow: hidden; text-overflow: ellipsis; }
  .nm { flex: 1; color: var(--fg-2); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  input { border: 0; height: 22px; background: transparent; box-shadow: none; font: 11.5px var(--mono); padding: 0 8px; }
  input:first-child { flex: 0 0 40%; }
  .x { border: 0; background: transparent; color: var(--muted); width: 24px; height: 22px; cursor: pointer; font-size: 14px; flex: 0 0 24px; }
  .x:hover:not(:disabled) { color: var(--err); background: var(--bg-3); }
  .plus { background: var(--bg-2); color: var(--fg); }
</style>
