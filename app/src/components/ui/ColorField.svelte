<script lang="ts">
  import { toInputColor, withOriginalAlpha } from '../../lib/color';
  let { value = $bindable('#000000') }: { value: string } = $props();
</script>

<div class="color">
  <label class="swatch">
    <span style="background:{value}"></span>
    <input type="color" value={toInputColor(value)} oninput={(e) => (value = withOriginalAlpha((e.target as HTMLInputElement).value, value))} />
  </label>
  <input class="hex" type="text" bind:value spellcheck="false" />
</div>

<style>
  .color { display: flex; align-items: center; gap: 6px; }
  .swatch { width: 24px; height: 24px; border-radius: var(--r); border: 1px solid var(--line-2); position: relative; overflow: hidden; cursor: pointer; flex: 0 0 24px !important;
    background: repeating-conic-gradient(#777 0% 25%, #bbb 0% 50%) 0 0 / 8px 8px; }
  .swatch span { position: absolute; inset: 0; }
  .swatch input { position: absolute; inset: 0; opacity: 0; cursor: pointer; }
  .hex { font-family: var(--mono); font-size: 11.5px; }
</style>
