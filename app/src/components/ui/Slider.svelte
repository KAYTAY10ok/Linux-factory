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
  <input type="range" {min} {max} {step} bind:value style="--pct:{((value - min) / (max - min)) * 100}%" />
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
  .slider { display: flex; align-items: center; gap: 8px; }
  input[type='range'] { flex: 1; min-width: 60px; appearance: none; height: 4px; border-radius: 4px; background: linear-gradient(90deg, var(--accent) var(--pct), var(--line-2) var(--pct)); }
  input[type='range']::-webkit-slider-thumb { appearance: none; width: 14px; height: 14px; border-radius: 99px; background: #fff; box-shadow: 0 1px 4px rgba(0, 0, 0, 0.4); cursor: pointer; }
  input[type='range']::-moz-range-thumb { width: 14px; height: 14px; border: 0; border-radius: 99px; background: #fff; cursor: pointer; }
  .num { width: 64px !important; flex: 0 0 64px !important; text-align: right; }
  .unit { color: var(--muted); font-size: 11.5px; flex: 0 0 auto !important; }
</style>
