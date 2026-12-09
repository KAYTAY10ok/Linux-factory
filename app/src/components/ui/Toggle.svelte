<script lang="ts">
  let { checked = $bindable(false), label = '', disabled = false }: { checked: boolean; label?: string; disabled?: boolean } = $props();
</script>

<label class="toggle" class:disabled>
  <input type="checkbox" bind:checked {disabled} />
  <span class="track"><span class="knob"></span></span>
  {#if label}<span class="txt">{label}</span>{/if}
</label>

<style>
  .toggle { display: inline-flex; align-items: center; gap: 8px; cursor: pointer; font-size: 12px; color: var(--fg); flex: 0 0 auto !important; min-height: 20px; }
  .toggle.disabled { opacity: 0.45; cursor: default; }
  input { position: absolute; opacity: 0; width: 0; height: 0; }
  .track { width: 30px; height: 17px; border-radius: 999px; background: var(--bg-3); border: 1px solid var(--line-2); position: relative; flex-shrink: 0; transition: background 0.12s, border-color 0.12s; }
  .knob { position: absolute; top: 2px; left: 2px; width: 11px; height: 11px; border-radius: 50%; background: var(--fg-2); box-shadow: var(--shadow-sm); transition: transform 0.12s, background 0.12s; }
  input:checked + .track { background: var(--accent); border-color: var(--accent); }
  input:checked + .track .knob { transform: translateX(13px); background: #fff; }
  input:focus-visible + .track { box-shadow: var(--ring); }
  .txt { line-height: 1.3; }
</style>
