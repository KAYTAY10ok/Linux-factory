<script lang="ts">
  // A Bézier curve with two draggable control points, or a spring (mass,
  // stiffness, damping) drawn from its simulation, with a replayable preview.
  import Slider from './Slider.svelte';
  import { cssEasing, springSamples } from '../../lib/anim';
  import { tr } from '../../lib/state.svelte';
  import type { Curve } from '../../lib/types';

  let { curve = $bindable() }: { curve: Curve } = $props();

  const W = 200, H = 160, PAD = 14;
  const Y0 = -0.5, Y1 = 1.5;
  const sx = (x: number) => PAD + x * (W - 2 * PAD);
  const sy = (y: number) => PAD + (1 - (y - Y0) / (Y1 - Y0)) * (H - 2 * PAD);
  const ix = (px: number) => Math.min(1, Math.max(0, (px - PAD) / (W - 2 * PAD)));
  const iy = (py: number) => Math.min(Y1, Math.max(Y0, Y0 + (1 - (py - PAD) / (H - 2 * PAD)) * (Y1 - Y0)));

  const spring = $derived(curve.kind === 'spring' ? springSamples(curve.mass, curve.stiffness, curve.damping, 80) : null);
  const path = $derived.by(() => {
    if (spring) return spring.values.map((v, i) => `${i ? 'L' : 'M'}${sx(i / (spring.values.length - 1)).toFixed(1)},${sy(v).toFixed(1)}`).join(' ');
    const [a, b, c, d] = curve.points;
    return `M${sx(0)},${sy(0)} C${sx(a)},${sy(b)} ${sx(c)},${sy(d)} ${sx(1)},${sy(1)}`;
  });
  const easing = $derived(cssEasing(curve));

  let svg = $state<SVGSVGElement>();
  function drag(e: PointerEvent, which: 0 | 2) {
    if (!svg) return;
    const box = svg.getBoundingClientRect();
    const move = (ev: PointerEvent) => {
      const px = ((ev.clientX - box.left) / box.width) * W;
      const py = ((ev.clientY - box.top) / box.height) * H;
      curve.points[which] = +ix(px).toFixed(3);
      curve.points[which + 1] = +iy(py).toFixed(3);
    };
    const up = () => {
      window.removeEventListener('pointermove', move);
      window.removeEventListener('pointerup', up);
    };
    window.addEventListener('pointermove', move);
    window.addEventListener('pointerup', up);
    e.preventDefault();
  }

  let tick = $state(0);
  const PRESETS: [string, [number, number, number, number]][] = [
    ['ease-out', [0.16, 1, 0.3, 1]],
    ['overshoot', [0.34, 1.56, 0.64, 1]],
    ['in-out', [0.65, 0.05, 0.36, 1]],
    ['linear', [0, 0, 1, 1]],
  ];
</script>

<div class="curve">
  <svg bind:this={svg} viewBox="0 0 {W} {H}" class="graph" role="img" aria-label={tr('Courbe d’animation', 'Animation curve')}>
    <rect x={sx(0)} y={sy(1)} width={sx(1) - sx(0)} height={sy(0) - sy(1)} class="unit" />
    <line x1={sx(0)} y1={sy(0)} x2={sx(1)} y2={sy(0)} class="axis" />
    <line x1={sx(0)} y1={sy(1)} x2={sx(1)} y2={sy(1)} class="axis" />
    {#if curve.kind !== 'spring'}
      <line x1={sx(0)} y1={sy(0)} x2={sx(curve.points[0])} y2={sy(curve.points[1])} class="arm" />
      <line x1={sx(1)} y1={sy(1)} x2={sx(curve.points[2])} y2={sy(curve.points[3])} class="arm" />
    {/if}
    <path d={path} class="line" />
    {#if curve.kind !== 'spring'}
      <circle cx={sx(curve.points[0])} cy={sy(curve.points[1])} r="6" class="knob" onpointerdown={(e) => drag(e, 0)} role="slider" aria-label="P1" aria-valuenow={curve.points[1]} tabindex="0" />
      <circle cx={sx(curve.points[2])} cy={sy(curve.points[3])} r="6" class="knob k2" onpointerdown={(e) => drag(e, 2)} role="slider" aria-label="P2" aria-valuenow={curve.points[3]} tabindex="0" />
    {/if}
  </svg>

  <div class="side">
    {#key `${tick}-${easing}`}
      <div class="lane"><span class="ball" style="animation-timing-function:{easing}"></span></div>
      <div class="pop"><span class="win" style="animation-timing-function:{easing}"></span></div>
    {/key}
    <button class="btn small" onclick={() => tick++}>{tr('Rejouer', 'Replay')}</button>
  </div>
</div>

{#if curve.kind === 'spring'}
  <div class="params">
    <span>{tr('Masse', 'Mass')}</span><Slider bind:value={curve.mass} min={0.1} max={5} step={0.05} />
    <span>{tr('Raideur', 'Stiffness')}</span><Slider bind:value={curve.stiffness} min={10} max={600} step={1} />
    <span>{tr('Amortissement', 'Damping')}</span><Slider bind:value={curve.damping} min={1} max={60} step={0.5} />
    {#if spring}<p class="note">{tr(`Se stabilise en ${spring.seconds.toFixed(2)} s.`, `Settles in ${spring.seconds.toFixed(2)} s.`)} {tr('Hyprland 0.53 utilise la courbe de Bézier à la place.', 'Hyprland 0.53 uses the Bézier curve instead.')}</p>{/if}
  </div>
{:else}
  <div class="presets">
    {#each PRESETS as [name, p]}<button class="chip" onclick={() => (curve.points = [...p])}>{name}</button>{/each}
    <span class="mono pts">{curve.points.map((v) => +v.toFixed(2)).join(', ')}</span>
  </div>
{/if}

<style>
  .curve { display: grid; grid-template-columns: 1fr 74px; gap: 8px; align-items: stretch; }
  .graph { width: 100%; height: auto; background: var(--bg-0); border: 1px solid var(--line); border-radius: var(--r); touch-action: none; }
  .unit { fill: rgba(255, 255, 255, 0.02); }
  .axis { stroke: var(--line-2); stroke-dasharray: 3 3; }
  .arm { stroke: var(--muted); stroke-width: 1; }
  .line { fill: none; stroke: var(--accent-2); stroke-width: 2.2; }
  .knob { fill: var(--accent); stroke: #fff; stroke-width: 1.5; cursor: grab; }
  .knob.k2 { fill: var(--purple); }
  .side { display: flex; flex-direction: column; gap: 6px; justify-content: space-between; }
  .lane { height: 64px; border-radius: var(--r); background: var(--bg-0); border: 1px solid var(--line); position: relative; overflow: hidden; }
  .ball { position: absolute; left: 50%; width: 12px; height: 12px; margin-left: -6px; border-radius: 50%; background: var(--accent-2); top: 6px; animation: drop 0.9s both; }
  @keyframes drop { from { top: 46px; } to { top: 6px; } }
  .pop { height: 52px; border-radius: var(--r); background: var(--bg-0); border: 1px solid var(--line); display: grid; place-items: center; }
  .win { width: 40px; height: 28px; border-radius: 5px; border: 2px solid var(--accent-2); background: var(--bg-3); animation: grow 0.9s both; }
  @keyframes grow { from { transform: scale(0.3); opacity: 0.2; } }
  .params { display: grid; grid-template-columns: auto 1fr; gap: 6px 10px; align-items: center; margin-top: 6px; font-size: 11.5px; color: var(--fg-2); }
  .note { grid-column: 1 / -1; margin: 0; color: var(--muted); font-size: 11px; }
  .presets { display: flex; flex-wrap: wrap; gap: 4px; align-items: center; margin-top: 6px; }
  .chip { padding: 2px 8px; border-radius: 999px; border: 1px solid var(--line-2); background: var(--bg-2); color: var(--fg-2); font-size: 11px; cursor: pointer; }
  .pts { margin-left: auto; color: var(--muted); font-size: 10.5px; }
  .btn { display: inline-flex; align-items: center; justify-content: center; gap: 6px; border-radius: var(--r); border: 1px solid var(--line-2); background: var(--bg-2); color: var(--fg); cursor: pointer; }
  .btn.small { padding: 4px 6px; font-size: 11px; }
</style>
