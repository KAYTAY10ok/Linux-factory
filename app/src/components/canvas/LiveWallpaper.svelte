<script lang="ts">
  // Preview of the live wallpaper: the slideshow, an animated scene or the
  // sound-reactive effects, drawn in CSS and SVG after the QML of the image
  // (crates/lf-core/templates/quickshell/Wallpaper*.qml). Sizes use container
  // units, so the same drawing fits the desktop and the small picker cards.
  import Icon from '../Icon.svelte';
  import { tr, wallpaperUrl } from '../../lib/state.svelte';
  import { mediaUrl, media } from '../../lib/media.svelte';
  import type { Background, Palette } from '../../lib/types';

  let {
    bg,
    pal,
    still = '',
    mini = false,
    mode,
    scene,
    reactive,
  }: {
    bg: Background;
    pal: Palette;
    still?: string;
    mini?: boolean;
    mode?: Background['mode'];
    scene?: Background['scene'];
    reactive?: Background['reactive'];
  } = $props();

  const m = $derived(mode ?? bg.mode);
  const sc = $derived(scene ?? bg.scene);
  const rs = $derived(reactive ?? bg.reactive);
  const spd = $derived(Math.min(10, Math.max(0.05, bg.speed || 1)));
  const video = $derived(bg.video.trim());
  const videoName = $derived(video.split(/[\\/]/).pop() ?? video);
  const isGif = $derived(video.toLowerCase().endsWith('.gif'));
  // Library files (and any file in the desktop app) play in the preview.
  const videoSrc = $derived((media.dir, mediaUrl(video)));
  let gifData = $state('');
  $effect(() => {
    gifData = '';
    if (isGif && !videoSrc) wallpaperUrl(video).then((u) => (gifData = u));
  });
  let broken = $state(false);
  $effect(() => {
    void videoSrc;
    broken = false;
  });
  let vid: HTMLVideoElement | undefined = $state();
  $effect(() => {
    if (vid) vid.playbackRate = Math.min(4, Math.max(0.25, bg.speed || 1));
  });

  /** Stable pseudo-random number in [0, 1). */
  function rnd(i: number, k: number): number {
    const x = Math.sin(i * 127.1 + k * 311.7) * 43758.5453;
    return x - Math.floor(x);
  }

  // ── Slideshow: the wallpaper, then each slide, every few seconds here ──
  let slideUrls: string[] = $state([]);
  $effect(() => {
    if (m !== 'slideshow') return;
    const srcs = bg.slides.filter((s) => s.trim());
    Promise.all(srcs.map((s) => wallpaperUrl(s))).then((u) => (slideUrls = u));
  });
  const frames = $derived(m === 'slideshow' ? [still, ...slideUrls].filter(Boolean) : []);
  let cur = $state(0);
  let prev = $state(-1);
  $effect(() => {
    const n = frames.length;
    cur = 0;
    prev = -1;
    if (n < 2) return;
    const id = setInterval(() => {
      prev = cur % n;
      cur = (cur + 1) % n;
    }, Math.max(2600, bg.transition_ms + 2000));
    return () => clearInterval(id);
  });
  const trans = $derived(bg.transition === 'none' ? 0 : bg.transition_ms);

  // ── Reactive: a made-up song (a kick twice a second, a melody on top) ──
  const bands = $derived(mini ? 20 : rs === 'bars' || rs === 'wave' ? 64 : 16);
  let vals: number[] = $state([]);
  let level = $state(0);
  let bass = $state(0);
  $effect(() => {
    if (m !== 'reactive') return;
    const n = bands;
    const sens = bg.sensitivity;
    const fps = Math.min(30, Math.max(5, bg.fps || 30));
    const t0 = performance.now();
    let last = 0;
    let raf = requestAnimationFrame(function loop(now) {
      raf = requestAnimationFrame(loop);
      if (now - last < 1000 / fps) return;
      last = now;
      const t = ((now - t0) / 1000) * spd;
      const kick = Math.pow(Math.max(0, Math.sin(t * Math.PI * 2)), 6);
      const v: number[] = [];
      for (let i = 0; i < n; i++) {
        const f = i / n;
        const melody = (0.5 + 0.5 * Math.sin(t * 3.1 + i * 0.45)) * (0.35 + 0.65 * Math.cos(f * 2.2 + t * 0.7) ** 2);
        const raw = kick * (1 - f) * 0.85 + melody * 0.4;
        v.push(Math.min(1, Math.max(0.02, raw * sens * (0.85 + 0.15 * rnd(i, Math.floor(t * 8))))));
      }
      vals = v;
      level = v.reduce((a, b) => a + b, 0) / n;
      const k = Math.max(1, Math.floor(n / 6));
      bass = v.slice(0, k).reduce((a, b) => a + b, 0) / k;
    });
    return () => cancelAnimationFrame(raf);
  });
  /** The spectrum as a smooth line, in a 1000×1000 box. */
  function wavePath(v: number[], side: number): string {
    if (v.length < 2) return '';
    const pt = (i: number) => [(i / (v.length - 1)) * 1000, 720 + side * v[i] * 180];
    let d = `M${pt(0).join(' ')}`;
    for (let i = 1; i < v.length; i++) {
      const [px, py] = pt(i - 1);
      const [x, y] = pt(i);
      d += ` Q${px} ${py} ${(px + x) / 2} ${(py + y) / 2}`;
    }
    return d;
  }

  // ── Scenes ──
  const aurora = $derived([
    { c: pal.accent, x: 0.25, y: 0.3, r: 0.6, w: 0.11, p: 0 },
    { c: pal.accent2, x: 0.75, y: 0.25, r: 0.55, w: 0.08, p: 2 },
    { c: pal.urgent, x: 0.6, y: 0.8, r: 0.45, w: 0.06, p: 4 },
    { c: pal.accent2, x: 0.15, y: 0.85, r: 0.45, w: 0.09, p: 1 },
    { c: pal.accent, x: 0.9, y: 0.7, r: 0.35, w: 0.07, p: 3 },
  ]);
  // Waves: each layer is periodic over the box, so sliding by one wavelength loops.
  const waves = [0, 1, 2].map((k) => {
    const lambda = 2000 / (2 + k);
    const base = 1000 * (0.62 + k * 0.1);
    const amp = 1000 * (0.05 + k * 0.012);
    let d = 'M0 1000';
    for (let x = 0; x <= 4000; x += 20) {
      const y = base + amp * Math.sin((2 * Math.PI * x) / lambda + k) + amp * 0.4 * Math.sin((4 * Math.PI * x) / lambda - 1);
      d += ` L${x} ${y.toFixed(1)}`;
    }
    return { d: d + ' L4000 1000 Z', shift: (lambda / 4000) * 100, rate: 0.6 + k * 0.25, alpha: 0.28 + k * 0.08 };
  });
  const waveColors = $derived([pal.accent, pal.accent2, pal.urgent]);
  const particles = $derived(
    Array.from({ length: mini ? 18 : 56 }, (_, i) => ({
      left: rnd(i, 1) * 100,
      size: 0.25 + rnd(i, 2) * 2.2,
      dur: (12 / spd) * (0.8 + rnd(i, 3) * 0.5),
      delay: rnd(i, 4),
      sway: 1 + rnd(i, 5) * 2.5,
      swayDur: 3 + rnd(i, 6) * 4,
      tint: rnd(i, 7) < 0.25,
    })),
  );
  const orbs = $derived(
    Array.from({ length: 7 }, (_, i) => ({
      size: 6 + (i % 3) * 4,
      c: i % 2 ? pal.accent : pal.accent2,
      dx: Math.PI / ((0.07 + i * 0.013) * spd),
      dy: Math.PI / ((0.05 + i * 0.011) * spd),
      px: rnd(i, 8),
      py: rnd(i, 9),
    })),
  );
</script>

<div class="live" class:mini style="--bg:{pal.background}; --a:{pal.accent}; --a2:{pal.accent2}; --u:{pal.urgent}">
  {#if m === 'slideshow'}
    {#each frames as url, i (i)}
      {#if i === prev && prev !== cur}
        <div class="slide under" class:away={bg.transition === 'slide'} style="background-image:url({url}); --t:{trans}ms"></div>
      {/if}
    {/each}
    {#key cur}
      {#if frames.length}
        <div class="slide top t-{prev < 0 ? 'none' : bg.transition}" style="background-image:url({frames[cur % frames.length]}); --t:{trans}ms"></div>
      {/if}
    {/key}
  {:else if m === 'animated' && video}
    {#if isGif && (videoSrc || gifData) && !broken}
      <img class="media" src={videoSrc || gifData} alt="" onerror={() => (broken = true)} />
    {:else if !isGif && videoSrc && !broken}
      <!-- svelte-ignore a11y_media_has_caption -->
      <video class="media" bind:this={vid} src={videoSrc} autoplay loop muted playsinline crossorigin="anonymous" onerror={() => (broken = true)}></video>
    {:else if !mini}
      <div class="chip"><Icon name="play" size={22} /> {videoName} · {tr('vidéo en boucle', 'looping video')}</div>
    {/if}
  {:else if m === 'animated' && sc === 'aurora'}
    <div class="aurora">
      {#each aurora as f, i (i)}
        <div class="ax" style="left:{f.x * 100}%; top:{f.y * 100}%; --dx:12cqw; --d:{Math.PI / (f.w * spd)}s; --ph:{-(f.p / (2 * Math.PI))}">
          <div class="ay" style="--dy:10cqh; --d:{Math.PI / (f.w * 1.3 * spd)}s; --ph:{-((f.p + 1.6) / (2 * Math.PI))}">
            <div class="blob" style="width:{f.r * 100}cqmax; height:{f.r * 100}cqmax; background:{f.c}"></div>
          </div>
        </div>
      {/each}
    </div>
  {:else if m === 'animated' && sc === 'waves'}
    {#each waves as w, k (k)}
      <svg class="wave" viewBox="0 0 4000 1000" preserveAspectRatio="none" style="--shift:-{w.shift}%; --d:{(2 * Math.PI) / (w.rate * spd)}s">
        <path d={w.d} fill={waveColors[k]} fill-opacity={w.alpha} />
      </svg>
    {/each}
  {:else if m === 'animated' && sc === 'particles'}
    {#each particles as d, i (i)}
      <div class="rise" style="left:{d.left}%; --d:{d.dur}s; animation-delay:-{d.delay * d.dur}s">
        <div class="sway" style="--sw:{d.sway}cqw; --d:{d.swayDur}s">
          <div class="dot" class:tint={d.tint} style="width:{d.size}cqmin; height:{d.size}cqmin"></div>
        </div>
      </div>
    {/each}
  {:else if m === 'animated' && sc === 'gradient'}
    <div class="turn" style="--d:{60 / spd}s"></div>
  {:else if m === 'animated' && sc === 'orbs'}
    {#each orbs as o, i (i)}
      <div class="ax" style="left:50%; top:50%; --dx:42cqw; --d:{o.dx}s; --ph:{-o.px}">
        <div class="ay" style="--dy:38cqh; --d:{o.dy}s; --ph:{-o.py}">
          <div class="orb" style="width:{o.size}cqmin; height:{o.size}cqmin; background:{o.c}; --c:{o.c}"></div>
        </div>
      </div>
    {/each}
  {:else if m === 'reactive'}
    {#if rs === 'bars'}
      <div class="bars">
        {#each vals as v, i (i)}<span style="height:{Math.max(1, v * 100)}%"></span>{/each}
      </div>
    {:else if rs === 'wave'}
      <svg class="line" viewBox="0 0 1000 1000" preserveAspectRatio="none">
        <path d={wavePath(vals, -1)} stroke={pal.accent} />
        <path d={wavePath(vals, 1)} stroke={pal.accent2} />
      </svg>
    {:else if rs === 'pulse'}
      {#each [0, 1, 2] as i (i)}
        <div
          class="ring"
          style="--s:{(16 + i * 8) * (1 + bass * (0.5 - i * 0.12))}cqmin; --bw:{(3 - i) * (mini ? 0.25 : 0.12)}cqmin; border-color:{i % 2 ? pal.accent2 : pal.accent}; opacity:{Math.max(0, 0.35 + level * 0.6 - i * 0.08)}"
        ></div>
      {/each}
    {:else}
      <div class="edge bottom" style="height:{25 + level * 25}%; opacity:{Math.min(1, 0.15 + level * 1.2)}"></div>
      <div class="edge topg" style="height:{15 + bass * 20}%; opacity:{Math.min(1, bass * 0.9)}"></div>
    {/if}
  {/if}
</div>

<style>
  .live { position: absolute; inset: 0; overflow: hidden; pointer-events: none; container-type: size; }
  .slide { position: absolute; inset: 0; background-size: cover; background-position: center; }
  .slide.top { z-index: 1; }
  .slide.away { animation: lf-away var(--t) cubic-bezier(0.33, 1, 0.68, 1) both; }
  .t-fade { animation: lf-fade var(--t) ease-in-out both; }
  .t-slide { animation: lf-slide var(--t) cubic-bezier(0.33, 1, 0.68, 1) both; }
  .t-zoom { animation: lf-zoom var(--t) cubic-bezier(0.33, 1, 0.68, 1) both; }
  @keyframes lf-fade { from { opacity: 0; } }
  @keyframes lf-slide { from { transform: translateX(100%); } }
  @keyframes lf-away { to { transform: translateX(-30%); } }
  @keyframes lf-zoom { from { opacity: 0; transform: scale(1.12); } }

  .chip { position: absolute; left: 2.4cqw; bottom: 3cqh; display: flex; align-items: center; gap: 10px; padding: 10px 18px; border-radius: 999px; background: rgba(0, 0, 0, 0.45); color: #fff; font-size: 22px; backdrop-filter: blur(8px); }

  /* Two nested movers, eased back and forth: a slow Lissajous drift. */
  .ax, .ay { position: absolute; animation-timing-function: ease-in-out; animation-iteration-count: infinite; animation-direction: alternate; animation-duration: var(--d); animation-delay: calc(var(--ph) * var(--d) * 2); }
  .ax { animation-name: lf-sx; }
  .ay { left: 0; top: 0; animation-name: lf-sy; }
  @keyframes lf-sx { from { transform: translateX(calc(-1 * var(--dx))); } to { transform: translateX(var(--dx)); } }
  @keyframes lf-sy { from { transform: translateY(calc(-1 * var(--dy))); } to { transform: translateY(var(--dy)); } }

  .aurora { position: absolute; inset: -8%; background: var(--bg); filter: blur(5cqmin) saturate(1.2); }
  .blob { position: absolute; transform: translate(-50%, -50%); border-radius: 50%; opacity: 0.6; }

  .wave { position: absolute; left: 0; top: 0; width: 200%; height: 100%; animation: lf-wave var(--d) linear infinite; }
  @keyframes lf-wave { to { transform: translateX(var(--shift)); } }

  .rise { position: absolute; bottom: -4%; animation: lf-rise var(--d) linear infinite; }
  @keyframes lf-rise { 0% { transform: translateY(0); opacity: 0; } 8% { opacity: 0.8; } 85% { opacity: 0.7; } 100% { transform: translateY(-110cqh); opacity: 0; } }
  .sway { animation: lf-sway var(--d) ease-in-out infinite alternate; }
  @keyframes lf-sway { from { transform: translateX(calc(-1 * var(--sw))); } to { transform: translateX(var(--sw)); } }
  .dot { border-radius: 50%; background: radial-gradient(circle, #fff 0 12%, var(--a) 30%, transparent 70%); }
  .dot.tint { background: radial-gradient(circle, #fff 0 12%, var(--a2) 30%, transparent 70%); }

  .turn { position: absolute; left: 50%; top: 50%; width: 116cqmax; height: 116cqmax; opacity: 0.85; background: linear-gradient(var(--bg), var(--a) 35%, var(--a2) 65%, var(--bg)); animation: lf-turn var(--d) linear infinite; }
  @keyframes lf-turn { from { transform: translate(-50%, -50%) rotate(0); } to { transform: translate(-50%, -50%) rotate(360deg); } }

  .orb { position: absolute; transform: translate(-50%, -50%); border-radius: 50%; opacity: 0.75; box-shadow: 0 0 2.5cqmin var(--c); filter: blur(0.2cqmin); }

  .bars { position: absolute; left: 4%; right: 4%; bottom: 4%; height: 32%; display: flex; align-items: flex-end; gap: 0.25cqw; filter: drop-shadow(0 0 1cqmin var(--a)); }
  .bars span { flex: 1; border-radius: 0.3cqmin 0.3cqmin 0 0; background: linear-gradient(var(--a2), var(--a)); opacity: 0.85; }
  .line { position: absolute; inset: 0; width: 100%; height: 100%; filter: drop-shadow(0 0 0.8cqmin var(--a)); }
  .line path { fill: none; stroke-width: 3; vector-effect: non-scaling-stroke; opacity: 0.9; }
  .mini .line path { stroke-width: 1.5; }
  .ring { position: absolute; left: 50%; top: 50%; width: var(--s); height: var(--s); transform: translate(-50%, -50%); border-radius: 50%; border: var(--bw) solid; box-shadow: 0 0 1.5cqmin var(--a); }
  .edge { position: absolute; left: 0; right: 0; }
  .edge.bottom { bottom: 0; background: linear-gradient(transparent, var(--a)); }
  .edge.topg { top: 0; background: linear-gradient(var(--a2), transparent); }
  .media { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: cover; display: block; }
</style>
