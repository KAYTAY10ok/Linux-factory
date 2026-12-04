<script lang="ts">
  let { checked = $bindable(false), label = '', disabled = false }: { checked: boolean; label?: string; disabled?: boolean } = $props();
</script>

<label class="toggle" class:disabled>
  <input type="checkbox" bind:checked {disabled} />
  <span class="track"><span class="knob"></span></span>
  {#if label}<span class="txt">{label}</span>{/if}
</label>

<style>
  .toggle { display: inline-flex; align-items: center; gap: 9px; cursor: pointer; font-size: 12.5px; color: var(--fg); flex: 0 0 auto !important; }
  .toggle.disabled { opacity: 0.45; cursor: default; }
  input { position: absolute; opacity: 0; width: 0; height: 0; }
  .track { width: 32px; height: 18px; border-radius: 99px; background: var(--line-2); position: relative; transition: background 0.15s; flex-shrink: 0; }
  .knob { position: absolute; top: 2px; left: 2px; width: 14px; height: 14px; border-radius: 99px; background: #fff; transition: transform 0.15s; }
  input:checked + .track { background: var(--accent); }
  input:checked + .track .knob { transform: translateX(14px); }
  input:focus-visible + .track { outline: 2px solid var(--accent); outline-offset: 2px; }
</style>
