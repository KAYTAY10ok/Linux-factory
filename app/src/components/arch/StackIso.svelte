<script lang="ts">
  // The system as an exploded isometric stack: one slab per layer, from the hardware at
  // the bottom to the applications on top, each component a cube standing on its slab.
  // Line art on a dark ground, with coloured paths showing how a few things travel
  // through the layers (the boot, the display, the network).
  import { app, i18n, tr } from '../../lib/state.svelte';
  import { RISK, atLeast, riskLabel } from '../../lib/knobs';
  import { isLow, layerColor, nodeChanged, nodeIssues } from '../../lib/arch';
  import type { Stack, StackLayer, StackNode } from '../../lib/types';

  let { stack, onpick }: { stack: Stack; onpick: (n: StackNode) => void } = $props();

  // Geometry, in grid units: a slab is COLS×rows cells, a cube stands in each cell.
  const S = 34; // pixels per unit
  const COLS = 4;
  const T = 0.26; // slab thickness
  const CUBE = 0.56; // cube side
  const H = 0.52; // cube height
  const G = 2.75; // vertical distance between two slabs (exploded view)
  const C = Math.cos(Math.PI / 6);
  const P = (x: number, y: number, z: number) => [(x - y) * C * S, ((x + y) * 0.5 - z) * S] as const;
  const pts = (...p: (readonly [number, number])[]) => p.map(([x, y]) => `${x.toFixed(1)},${y.toFixed(1)}`).join(' ');

  // Bottom-up: the hardware is level 0.
  const levels = $derived([...stack.layers].reverse());
  const ROWS = $derived(Math.max(2, ...levels.map((l) => Math.ceil(l.nodes.length / COLS))));
  const W = COLS;
  const D = $derived(ROWS);

  interface Cube { n: StackNode; l: StackLayer; k: number; x: number; y: number; z: number; order: number }
  const cubes = $derived(
    levels.flatMap((l, k) =>
      l.nodes.map((n, i): Cube => ({ n, l, k, x: (i % COLS) + 0.5, y: Math.floor(i / COLS) + 0.5, z: k * G + T, order: (i % COLS) + Math.floor(i / COLS) })),
    ),
  );
  const byId = $derived(new Map(cubes.map((c) => [c.n.id, c])));

  /** The three visible faces of a box (top, front-left, front-right). */
  function box(x0: number, y0: number, x1: number, y1: number, z0: number, z1: number) {
    return {
      top: pts(P(x0, y0, z1), P(x1, y0, z1), P(x1, y1, z1), P(x0, y1, z1)),
      left: pts(P(x0, y1, z1), P(x1, y1, z1), P(x1, y1, z0), P(x0, y1, z0)),
      right: pts(P(x1, y0, z1), P(x1, y1, z1), P(x1, y1, z0), P(x1, y0, z0)),
    };
  }
  const slab = (k: number) => box(0, 0, W, D, k * G, k * G + T);
  const cubeBox = (c: Cube) => box(c.x - CUBE / 2, c.y - CUBE / 2, c.x + CUBE / 2, c.y + CUBE / 2, c.z, c.z + H);

  // Frame: everything the stack covers, plus room for the labels on both sides.
  const top = $derived(levels.length * G + 1);
  const minX = $derived(-D * C * S - 250);
  const maxX = $derived(W * C * S + 250);
  const minY = $derived(-top * S - 20);
  const maxY = $derived(((W + D) / 2 + T) * S + 30);

  // Right side: one label per layer, joined to its slab.
  const labelX = $derived(W * C * S + 46);
  const anchor = (k: number) => P(W, 0, k * G + T / 2);

  // Left side: brackets for user space and for the low (locked) layers.
  const zones = $derived.by(() => {
    const user = levels.map((l, k) => ({ l, k })).filter((e) => e.l.zone === 'user').map((e) => e.k);
    const low = levels.map((l, k) => ({ l, k })).filter((e) => isLow(e.l)).map((e) => e.k);
    const out: { from: number; to: number; color: string; label: string; sub: string; icon: string }[] = [];
    if (user.length) out.push({ from: Math.min(...user), to: Math.max(...user), color: '#4ea7fc', label: tr('Espace utilisateur', 'User space'), sub: tr('se corrige facilement', 'easy to fix'), icon: USER });
    if (low.length) out.push({ from: Math.min(...low), to: Math.max(...low), color: '#eb5757', label: tr('Couches basses', 'Low layers'), sub: tr('verrouillées par défaut', 'locked by default'), icon: LOCK });
    return out;
  });
  // Glyphs drawn inside the bracket circles (centred on 0,0).
  const USER = 'M0,-7a3.2,3.2 0 1 0 0.01,0M-6.5,8a6.5,6.5 0 0 1 13,0';
  const LOCK = 'M-5.5,-1h11v8h-11zM-3,-1v-3a3,3 0 0 1 6,0v3';
  const bracketX = $derived(-D * C * S - 70);
  const levelY = (k: number) => P(0, D, k * G + T / 2)[1];

  // The system-call boundary: a dashed plane between the last user layer and the kernel.
  const sysK = $derived.by(() => {
    const i = levels.findIndex((l) => l.zone === 'user');
    return i > 0 ? i : -1;
  });
  const sysPlane = $derived.by(() => {
    if (sysK < 0) return null;
    const z = (sysK - 1) * G + T + H + (G - T - H) / 2;
    const m = 0.45;
    return { poly: pts(P(-m, -m, z), P(W + m, -m, z), P(W + m, D + m, z), P(-m, D + m, z)), label: P(-m, D + m, z) };
  });

  // Paths through the layers.
  const PATHS = [
    { id: 'boot', color: '#4cb782', fr: 'Démarrage', en: 'Boot', nodes: ['firmware', 'uefi', 'bootloader', 'initramfs', 'kernel', 'init', 'display-manager', 'compositor'] },
    { id: 'display', color: '#eb5757', fr: 'Affichage', en: 'Display', nodes: ['compositor', 'modules', 'gpu'] },
    { id: 'net', color: '#4ea7fc', fr: 'Réseau', en: 'Network', nodes: ['network', 'firewall', 'netstack'] },
  ];
  let shown = $state<Record<string, boolean>>({ boot: true, display: false, net: false });
  const route = (ids: string[]) => {
    const p = ids.map((id) => byId.get(id)).filter((c): c is Cube => !!c).map((c) => P(c.x, c.y, c.z + H));
    if (p.length < 2) return '';
    // Catmull-Rom through the cube tops, pushed sideways so it does not hide the cubes.
    let d = `M${p[0][0].toFixed(1)},${p[0][1].toFixed(1)}`;
    for (let i = 0; i < p.length - 1; i++) {
      const p0 = p[i - 1] ?? p[i], p1 = p[i], p2 = p[i + 1], p3 = p[i + 2] ?? p2;
      const c1 = [p1[0] + (p2[0] - p0[0]) / 6 + 26, p1[1] + (p2[1] - p0[1]) / 6];
      const c2 = [p2[0] - (p3[0] - p1[0]) / 6 + 26, p2[1] - (p3[1] - p1[1]) / 6];
      d += ` C${c1[0].toFixed(1)},${c1[1].toFixed(1)} ${c2[0].toFixed(1)},${c2[1].toFixed(1)} ${p2[0].toFixed(1)},${p2[1].toFixed(1)}`;
    }
    return d;
  };
  const mid = (ids: string[]) => {
    const p = ids.map((id) => byId.get(id)).filter((c): c is Cube => !!c);
    if (p.length < 2) return null;
    const i = Math.floor((p.length - 1) / 2);
    const a = p[i], b = p[i + 1];
    const [ax, ay] = P(a.x, a.y, a.z + H), [bx, by] = P(b.x, b.y, b.z + H);
    return [(ax + bx) / 2 + 22, (ay + by) / 2] as const;
  };

  let hover = $state('');
  const key = (e: KeyboardEvent, n: StackNode) => {
    if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); onpick(n); }
  };
</script>

<div class="iso">
  <div class="paths">
    <span class="pl">{tr('Chemins', 'Paths')}</span>
    {#each PATHS as p (p.id)}
      <button class="pt" class:on={shown[p.id]} style="--pc:{p.color}" onclick={() => (shown[p.id] = !shown[p.id])}><i></i>{tr(p.fr, p.en)}</button>
    {/each}
    <span class="hint">{tr('Clique un cube pour voir et régler le composant.', 'Click a cube to see and set the component.')}</span>
  </div>

  <svg viewBox="{minX} {minY} {maxX - minX} {maxY - minY}" width={maxX - minX} height={maxY - minY} preserveAspectRatio="xMidYMid meet" role="img" aria-label={tr('Pile des couches en 3D', '3D layer stack')}>
    <defs>
      <pattern id="iso-dots" width="18" height="18" patternUnits="userSpaceOnUse"><circle cx="1" cy="1" r="1" fill="#ffffff10" /></pattern>
      {#each PATHS as p (p.id)}
        <marker id="iso-arrow-{p.id}" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse"><path d="M1 1L9 5L1 9z" fill={p.color} /></marker>
      {/each}
    </defs>
    <rect x={minX} y={minY} width={maxX - minX} height={maxY - minY} fill="url(#iso-dots)" />

    <!-- Brackets on the left (as in the line diagrams of interconnects). -->
    {#each zones as z (z.label)}
      {@const y0 = levelY(z.to) - 26}
      {@const y1 = levelY(z.from) + 18}
      {@const ym = (y0 + y1) / 2}
      <g class="bracket" style="--zc:{z.color}">
        <path d="M{bracketX + 18},{y0} H{bracketX} V{y1} H{bracketX + 18}" />
        <circle cx={bracketX} cy={ym} r="21" />
        <text x={bracketX - 30} y={ym - 3} text-anchor="end" class="bl">{z.label}</text>
        <text x={bracketX - 30} y={ym + 12} text-anchor="end" class="bs">{z.sub}</text>
        <path class="bc" d={z.icon} transform="translate({bracketX},{ym})" />
      </g>
    {/each}

    {#each levels as l, k (l.id)}
      {@const s = slab(k)}
      {@const lc = layerColor(l.id)}
      {@const [ax, ay] = anchor(k)}
      <g class="level" class:low={isLow(l)} class:locked={isLow(l) && !app.unlocked[l.zone]} style="--lc:{lc}" data-layer={l.id}>
        <polygon class="s-top" points={s.top} />
        <polygon class="s-left" points={s.left} />
        <polygon class="s-right" points={s.right} />
        {#each cubes.filter((c) => c.k === k).sort((a, b) => a.order - b.order) as c (c.n.id)}
          {@const b = cubeBox(c)}
          {@const iss = nodeIssues(c.n)}
          {@const [tx, ty] = P(c.x, c.y, c.z + H)}
          <g
            class="cube"
            class:on={app.archNode === c.n.id}
            class:hover={hover === c.n.id}
            class:off={c.n.off}
            class:risky={atLeast(c.n.risk.level, 'high')}
            class:err={iss.some((i) => i.level === 'error')}
            class:warn={iss.length > 0}
            style="--rc:{RISK[c.n.risk.level].color}"
            data-node={c.n.id}
            role="button"
            tabindex="0"
            aria-label="{i18n(c.n.title)}: {c.n.value}"
            onclick={() => onpick(c.n)}
            onkeydown={(e) => key(e, c.n)}
            onpointerenter={() => (hover = c.n.id)}
            onpointerleave={() => (hover = '')}
          >
            <title>{i18n(c.n.title)} — {c.n.value || '—'} · {riskLabel(c.n.risk.level)}</title>
            <polygon class="c-top" points={b.top} />
            <polygon class="c-left" points={b.left} />
            <polygon class="c-right" points={b.right} />
            <circle class="c-pip" cx={tx} cy={ty} r="2.6" />
            {#if nodeChanged(c.n)}<circle class="c-mod" cx={tx + 7} cy={ty - 1} r="2.2" />{/if}
            {#if iss.length}<circle class="c-iss" cx={tx - 7} cy={ty - 1} r="2.4" />{/if}
          </g>
        {/each}
        <path class="leader" d="M{ax + 4},{ay} L{labelX - 8},{ay}" />
        <text x={labelX} y={ay - 2} class="ll"><tspan class="li">L{k}</tspan> {i18n(l.title)}</text>
        <text x={labelX} y={ay + 13} class="lr" style="fill:{RISK[l.risk].color}">{riskLabel(l.risk)} · {l.nodes.length} {tr('composants', 'components')}</text>
      </g>
      {#if sysPlane && k === sysK - 1}
        <g class="sys">
          <polygon points={sysPlane.poly} />
          <text x={sysPlane.label[0] - 8} y={sysPlane.label[1] + 4} text-anchor="end">{tr('appels système', 'system calls')}</text>
        </g>
      {/if}
    {/each}

    {#each PATHS as p (p.id)}
      {#if shown[p.id]}
        {@const d = route(p.nodes)}
        {@const m = mid(p.nodes)}
        {#if d}
          <path class="route" d={d} stroke={p.color} marker-end="url(#iso-arrow-{p.id})" />
          {#if m}
            {@const label = tr(p.fr, p.en)}
            {@const w = label.length * 6.4 + 22}
            <g class="tag" style="--pc:{p.color}">
              <rect x={m[0] - w / 2} y={m[1] - 10} width={w} height="20" rx="10" />
              <circle cx={m[0] - w / 2 + 10} cy={m[1]} r="3" />
              <text x={m[0] + 5} y={m[1] + 4} text-anchor="middle">{label}</text>
            </g>
          {/if}
        {/if}
      {/if}
    {/each}
  </svg>
</div>

<style>
  .iso { display: flex; flex-direction: column; align-items: center; }
  .paths { align-self: stretch; }
  .paths { display: flex; align-items: center; gap: 6px; flex-wrap: wrap; padding: 0 0 8px; font-size: 11.5px; color: var(--muted); }
  .pl { margin-right: 4px; }
  .pt { display: inline-flex; align-items: center; gap: 6px; height: 24px; padding: 0 10px; border: 1px solid var(--line-2); border-radius: 999px; background: transparent; color: var(--muted); font-size: 11.5px; cursor: pointer; }
  .pt i { width: 8px; height: 8px; border-radius: 50%; border: 1.5px solid var(--pc); }
  .pt.on { color: var(--fg); background: var(--bg-2); border-color: color-mix(in srgb, var(--pc) 45%, var(--line-2)); }
  .pt.on i { background: var(--pc); }
  .hint { margin-left: auto; color: var(--dim); }
  svg { display: block; max-width: 100%; height: auto; font-family: Inter, system-ui, sans-serif; }

  .s-top { fill: color-mix(in srgb, var(--lc) 9%, #191a24); stroke: color-mix(in srgb, var(--lc) 55%, transparent); stroke-width: 1; }
  .s-left { fill: color-mix(in srgb, var(--lc) 6%, #13141c); stroke: color-mix(in srgb, var(--lc) 45%, transparent); stroke-width: 1; }
  .s-right { fill: color-mix(in srgb, var(--lc) 4%, #0f1017); stroke: color-mix(in srgb, var(--lc) 45%, transparent); stroke-width: 1; }
  .level.locked .s-top { stroke-dasharray: 4 3; }

  .cube { cursor: pointer; outline: none; }
  .cube polygon { stroke: #e6e7f5b3; stroke-width: 1; stroke-linejoin: round; transition: fill 0.12s, stroke 0.12s; }
  .c-top { fill: #262838; }
  .c-left { fill: #1b1c29; }
  .c-right { fill: #13141e; }
  .cube.risky .c-top { fill: color-mix(in srgb, var(--rc) 22%, #262838); }
  .cube.off polygon { stroke-dasharray: 3 2; stroke: #e6e7f566; }
  .cube.hover polygon, .cube:focus-visible polygon { stroke: #ffffff; }
  .cube.hover .c-top, .cube:focus-visible .c-top { fill: #33354a; }
  .cube.on polygon { stroke: #aab1ff; stroke-width: 1.6; }
  .cube.on .c-top { fill: color-mix(in srgb, var(--accent) 55%, #262838); }
  .cube.on .c-left { fill: color-mix(in srgb, var(--accent) 35%, #1b1c29); }
  .cube.on .c-right { fill: color-mix(in srgb, var(--accent) 25%, #13141e); }
  .c-pip { fill: var(--rc); }
  .c-mod { fill: var(--accent-2); }
  .c-iss { fill: var(--warn); }
  .cube.err .c-iss { fill: var(--err); }

  .leader { stroke: color-mix(in srgb, var(--lc) 45%, transparent); stroke-width: 1; stroke-dasharray: 2 3; fill: none; }
  .ll { fill: var(--fg); font-size: 13px; font-weight: 600; }
  .li { fill: var(--lc); font-family: var(--mono); font-size: 11px; font-weight: 500; }
  .lr { font-size: 11px; }

  .bracket path { fill: none; stroke: var(--zc); stroke-width: 1.5; opacity: 0.8; }
  .bracket circle { fill: color-mix(in srgb, var(--zc) 35%, #15161f); stroke: var(--zc); stroke-width: 1.5; }
  .bl { fill: var(--fg); font-size: 12.5px; font-weight: 600; }
  .bs { fill: var(--muted); font-size: 11px; }
  .bracket .bc { fill: none; stroke: #fff; stroke-width: 1.6; stroke-linecap: round; stroke-linejoin: round; opacity: 1; }

  /* Drawn over the kernel cubes: it must not take their clicks. */
  .sys, .bracket, .leader, .ll, .lr { pointer-events: none; }
  .sys polygon { fill: #f2c94c08; stroke: #f2c94c; stroke-width: 1.2; stroke-dasharray: 6 5; opacity: 0.8; }
  .sys text { fill: #f2c94c; font-size: 12px; font-weight: 500; }

  .route { fill: none; stroke-width: 2; stroke-linecap: round; opacity: 0.95; pointer-events: none; }
  .tag { pointer-events: none; }
  .tag rect { fill: #181921; stroke: color-mix(in srgb, var(--pc) 70%, transparent); stroke-width: 1.2; }
  .tag circle { fill: var(--pc); }
  .tag text { fill: #eeeffc; font-size: 11px; font-weight: 500; }
</style>
