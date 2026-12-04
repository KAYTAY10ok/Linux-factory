<script lang="ts">
  import { toInputColor, withOriginalAlpha } from '../../lib/color';
  let { value = $bindable('#000000') }: { value: string } = $props();
</script>

<div class="color">
  <label class="swatch" style="background:{value}">
    <input type="color" value={toInputColor(value)} oninput={(e) => (value = withOriginalAlpha((e.target as HTMLInputElement).value, value))} />
  </label>
  <input class="hex" type="text" bind:value spellcheck="false" />
</div>

<style>
  .color { display: flex; align-items: center; gap: 8px; }
  .swatch { width: 26px; height: 26px; border-radius: 7px; border: 1px solid var(--line-2); position: relative; overflow: hidden; cursor: pointer; flex: 0 0 26px !important;
    background-image: linear-gradient(45deg, #888 25%, transparent 25%, transparent 75%, #888 75%); }
  .swatch input { position: absolute; inset: 0; opacity: 0; cursor: pointer; }
  .hex { font-family: ui-monospace, Menlo, monospace; font-size: 12px; }
</style>
