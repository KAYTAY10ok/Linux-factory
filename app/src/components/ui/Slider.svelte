<script lang="ts">
  let {
    value = $bindable(0),
    min = 0,
    max = 100,
    step = 1,
    unit = '',
  }: { value: number; min?: number; max?: number; step?: number; unit?: string } = $props();
  const digits = $derived(step < 1 ? (step < 0.1 ? 2 : 1) : 0);
</script>

<div class="slider">
  <input type="range" {min} {max} {step} bind:value style="--pct:{Math.max(0, Math.min(100, ((value - min) / (max - min)) * 100))}%" />
  <input
    class="num"
    type="number"
    {min}
    {max}
    {step}
    value={Number(value).toFixed(digits)}
    onchange={(e) => {
      const v = parseFloat((e.target as HTMLInputElement).value);
      if (!Number.isNaN(v)) value = Math.min(max, Math.max(min, v));
    }}
  />
  {#if unit}<span class="unit">{unit}</span>{/if}
</div>

<style>
  .slider { display: flex; align-items: center; gap: 6px; }
  input[type='range'] { flex: 1; min-width: 50px; appearance: none; height: 3px; padding: 0; border: 0; box-shadow: none; background: linear-gradient(90deg, var(--accent) var(--pct), var(--line-2) var(--pct)); }
  input[type='range']::-webkit-slider-thumb { appearance: none; width: 8px; height: 14px; background: var(--fg); border: 1px solid var(--bg-0); cursor: ew-resize; }
  input[type='range']::-moz-range-thumb { width: 8px; height: 14px; border: 1px solid var(--bg-0); border-radius: 0; background: var(--fg); cursor: ew-resize; }
  input[type='range']:hover::-webkit-slider-thumb { background: var(--accent-2); }
  .num { width: 58px !important; flex: 0 0 58px !important; text-align: right; color: var(--accent-2); }
  .unit { color: var(--muted); font-size: 11px; flex: 0 0 auto !important; min-width: 14px; }
</style>
