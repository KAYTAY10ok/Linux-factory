<script lang="ts">
  // The live desktop preview: a 1920×1080 virtual screen scaled to fit.
  import Icon from '../Icon.svelte';
  import BarView from './BarView.svelte';
  import DockView from './DockView.svelte';
  import TermContent from './TermContent.svelte';
  import WidgetView from './WidgetView.svelte';
  import LiveWallpaper from './LiveWallpaper.svelte';
  import { app, goTo, palette, tr, wallpaperUrl } from '../../lib/state.svelte';
  import { drag, dropzone, track } from '../../lib/drag.svelte';
  import { WIDGETS, clamp, newWidgetId, round3 } from '../../lib/modules';
  import { alpha } from '../../lib/color';
  import { appLabel, hashHue } from '../../lib/sim';
  import { ANIMATED_BLUR, blurSwatch, leafAnim, styleCss } from '../../lib/anim';
  import type { StartupApp } from '../../lib/types';

  const W = 1920;
  const H = 1080;

  let stageW = $state(800);
  let stageH = $state(450);
  let screenEl = $state<HTMLElement>();
  const scale = $derived(Math.max(0.1, Math.min((stageW - 32) / W, (stageH - 32) / H)));

  const r = $derived(app.recipe);
  const p = $derived(palette());
  // Debian/Ubuntu have no Quickshell package: widgets and dock will not be in the image.
  const qsMissing = $derived(!!app.preview?.components?.quickshell_missing);
  const win = $derived(r.appearance.windows);

  let wallUrl = $state('');
  $effect(() => {
    const src = r.appearance.wallpaper;
    wallpaperUrl(src).then((u) => (wallUrl = u));
  });

  const workspaces = $derived(Array.from(new Set([1, 2, 3, ...r.startup.map((s) => s.workspace)])).sort((a, b) => a - b));
  const occupied = $derived(Array.from(new Set(r.startup.map((s) => s.workspace))));

  // Area left for windows once the bar reserved its space.
  const work = $derived.by(() => {
    const b = r.bar;
    const reserve = b.enabled ? b.height + b.margin + (b.style === 'floating' ? win.gaps_out : 0) : 0;
    const area = { x: 0, y: 0, w: W, h: H };
    if (b.enabled) {
      if (b.position === 'top') { area.y += reserve; area.h -= reserve; }
      if (b.position === 'bottom') area.h -= reserve;
      if (b.position === 'left') { area.x += reserve; area.w -= reserve; }
      if (b.position === 'right') area.w -= reserve;
    }
    const g = win.gaps_out;
    return { x: area.x + g, y: area.y + g, w: area.w - 2 * g, h: area.h - 2 * g };
  });

  interface Rect { x: number; y: number; w: number; h: number }
  // Hyprland dwindle / master tiling, approximated.
  function tile(n: number): Rect[] {
    const out: Rect[] = [];
    const gi = win.gaps_in;
    if (n === 0) return out;
    if (win.layout === 'master' && n > 1) {
      const mw = work.w * 0.55;
      out.push({ x: work.x, y: work.y, w: mw - gi, h: work.h });
      const sh = work.h / (n - 1);
      for (let i = 0; i < n - 1; i++) out.push({ x: work.x + mw + gi, y: work.y + i * sh + (i ? gi : 0), w: work.w - mw - gi, h: sh - (i ? gi : 0) - (i < n - 2 ? gi : 0) });
      return out;
    }
    let cur: Rect = { ...work };
    for (let i = 0; i < n; i++) {
      if (i === n - 1) { out.push(cur); break; }
      if (cur.w >= cur.h) {
        const half = cur.w / 2;
        out.push({ x: cur.x, y: cur.y, w: half - gi, h: cur.h });
        cur = { x: cur.x + half + gi, y: cur.y, w: half - gi, h: cur.h };
      } else {
        const half = cur.h / 2;
        out.push({ x: cur.x, y: cur.y, w: cur.w, h: half - gi });
        cur = { x: cur.x, y: cur.y + half + gi, w: cur.w, h: half - gi };
      }
    }
    return out;
  }

  const windows = $derived.by(() => {
    const items = r.startup.map((s, index) => ({ s, index })).filter(({ s }) => s.workspace === app.workspace);
    const tiled = items.filter(({ s }) => s.placement === 'tile');
    const rects = tile(tiled.length);
    const out: { s: StartupApp; index: number; rect: Rect; floating: boolean }[] = [];
    tiled.forEach((it, i) => out.push({ ...it, rect: rects[i], floating: false }));
    for (const it of items.filter(({ s }) => s.placement === 'float')) {
      out.push({ ...it, rect: { x: it.s.x * W, y: it.s.y * H, w: it.s.w * W, h: it.s.h * H }, floating: true });
    }
    return out;
  });
  const focused = $derived(
    app.selected?.kind === 'window' && windows.some((w) => w.index === (app.selected as any).index)
      ? (app.selected as any).index
      : windows.at(-1)?.index,
  );

  const borderActive = $derived(
    win.border_active.length > 1 ? `linear-gradient(${win.border_angle}deg, ${win.border_active.join(', ')})` : win.border_active[0] ?? p.accent,
  );

  // Animation timings, curves and styles mirror the generated Hyprland
  // configuration (presets, then the recipe's own events and curves).
  const anim = $derived.by(() => {
    const win = leafAnim(r, 'windowsIn');
    const ws = leafAnim(r, 'workspaces');
    const wc = styleCss(win.style);
    const sc = styleCss(ws.style);
    return {
      on: win.on || ws.on,
      win: win.on ? wc.cls : 'none',
      winVars: `--dur:${win.seconds}s; --ease:${win.easing}; ${wc.vars}`,
      ws: ws.on ? sc.cls : 'none',
      wsVars: `--dur:${ws.seconds}s; --ease:${ws.easing}; ${sc.vars}`,
    };
  });
  const fx = $derived(r.appearance.effects);
  const gradient = $derived(win.border_active.length > 1);
  const borderLoop = $derived(r.appearance.animations.enabled && r.appearance.animations.border_loop && gradient);
  const shadowCss = $derived.by(() => {
    const parts: string[] = [];
    if (win.shadow) {
      const hard = [0.25, 0.4, 0.55, 0.7][Math.min(3, Math.max(0, fx.shadow_power - 1))];
      parts.push(`${fx.shadow_offset[0]}px ${fx.shadow_offset[1]}px ${win.shadow_range}px ${fx.shadow_color || `rgba(0,0,0,${hard})`}`);
    }
    return parts;
  });
  const glowCss = $derived(fx.glow ? `0 0 ${fx.glow_range}px ${fx.glow_color || p.accent}` : '');
  const cornerShape = $derived(fx.rounding_power > 2.05 ? `corner-shape: superellipse(${Math.log2(fx.rounding_power).toFixed(2)});` : '');
  const blurTint = $derived(
    win.blur && fx.blur_style !== 'classic' ? blurSwatch(fx.blur_style, p) : '',
  );

  // ------------------------------------------------------------ interaction

  function selectWidget(id: string) {
    app.selected = { kind: 'widget', id };
    goTo('widgets');
  }
  function moveWidget(e: PointerEvent, id: string, mode: 'move' | 'resize') {
    selectWidget(id);
    const w = r.widgets.find((x) => x.id === id);
    if (!w) return;
    const start = { x: w.x, y: w.y, w: w.w, h: w.h };
    track(e, (dx, dy) => {
      const fx = dx / scale / W;
      const fy = dy / scale / H;
      if (mode === 'move') {
        w.x = round3(clamp(start.x + fx, 0, 1 - w.w));
        w.y = round3(clamp(start.y + fy, 0, 1 - w.h));
      } else {
        w.w = round3(clamp(start.w + fx, 0.04, 1 - w.x));
        w.h = round3(clamp(start.h + fy, 0.04, 1 - w.y));
      }
    });
  }
  function moveWindow(e: PointerEvent, index: number, floating: boolean, mode: 'move' | 'resize') {
    app.selected = { kind: 'window', index };
    goTo('startup');
    if (!floating) {
      e.stopPropagation();
      return;
    }
    const s = r.startup[index];
    const start = { x: s.x, y: s.y, w: s.w, h: s.h };
    track(e, (dx, dy) => {
      const fx = dx / scale / W;
      const fy = dy / scale / H;
      if (mode === 'move') {
        s.x = round3(clamp(start.x + fx, 0, 1 - s.w));
        s.y = round3(clamp(start.y + fy, 0, 1 - s.h));
      } else {
        s.w = round3(clamp(start.w + fx, 0.08, 1 - s.x));
        s.h = round3(clamp(start.h + fy, 0.08, 1 - s.y));
      }
    });
  }

  function toScreen(x: number, y: number) {
    const rect = screenEl!.getBoundingClientRect();
    return { fx: clamp((x - rect.left) / rect.width, 0, 1), fy: clamp((y - rect.top) / rect.height, 0, 1) };
  }
  function onDrop(d: any, pos: { x: number; y: number }) {
    const { fx, fy } = toScreen(pos.x, pos.y);
    if (d.type === 'widget-kind') {
      const kind = d.payload as string;
      const def = WIDGETS[kind];
      const id = newWidgetId(r, kind);
      r.widgets.push({
        id, kind, style: 'glass', options: {},
        w: def.w, h: def.h,
        x: round3(clamp(fx - def.w / 2, 0, 1 - def.w)),
        y: round3(clamp(fy - def.h / 2, 0, 1 - def.h)),
      });
      selectWidget(id);
    } else if (d.type === 'startup-app') {
      const a = d.payload as { command: string; terminal: boolean };
      r.startup.push({ command: a.command, terminal: a.terminal, keep_shell: true, workspace: app.workspace, placement: 'tile', x: round3(clamp(fx - 0.2, 0, 0.6)), y: round3(clamp(fy - 0.2, 0, 0.6)), w: 0.4, h: 0.4 });
      app.selected = { kind: 'window', index: r.startup.length - 1 };
      goTo('startup');
    }
  }

  function onKey(e: KeyboardEvent) {
    const t = e.target as HTMLElement;
    if (t && (t.tagName === 'INPUT' || t.tagName === 'TEXTAREA' || t.tagName === 'SELECT' || t.isContentEditable)) return;
    const sel = app.selected;
    if ((e.key === 'Delete' || e.key === 'Backspace') && sel) {
      if (sel.kind === 'widget') r.widgets = r.widgets.filter((w) => w.id !== sel.id);
      else if (sel.kind === 'window') r.startup.splice(sel.index, 1);
      else return;
      app.selected = null;
      e.preventDefault();
    }
    if (sel?.kind === 'widget' && e.key.startsWith('Arrow')) {
      const w = r.widgets.find((x) => x.id === sel.id);
      if (!w) return;
      const step = e.shiftKey ? 0.02 : 0.002;
      if (e.key === 'ArrowLeft') w.x = round3(clamp(w.x - step, 0, 1 - w.w));
      if (e.key === 'ArrowRight') w.x = round3(clamp(w.x + step, 0, 1 - w.w));
      if (e.key === 'ArrowUp') w.y = round3(clamp(w.y - step, 0, 1 - w.h));
      if (e.key === 'ArrowDown') w.y = round3(clamp(w.y + step, 0, 1 - w.h));
      e.preventDefault();
    }
  }

  let prevWs = 1;
  let wsDir = $state(1);
  $effect.pre(() => {
    const ws = app.workspace;
    wsDir = ws >= prevWs ? 1 : -1;
    prevWs = ws;
  });
</script>

<svelte:window onkeydown={onKey} />

<div class="canvas-wrap">
  <div class="toolbar">
    <div class="group">
      <span class="lbl">{tr('Espace', 'Workspace')}</span>
      {#each workspaces as n}
        <button class="ws" class:on={n === app.workspace} onclick={() => (app.workspace = n)}>{n}</button>
      {/each}
    </div>
    <div class="group">
      <button class="tb" onclick={() => app.animTick++} title={tr('Rejouer les animations', 'Replay animations')} disabled={!anim.on}>
        <Icon name="play" size={14} /> {tr('Animations', 'Animations')}
      </button>
      <span class="lbl">{Math.round(scale * 100)}%</span>
    </div>
  </div>

  <div class="stage" bind:clientWidth={stageW} bind:clientHeight={stageH}>
    <div class="screen-box" style="width:{W * scale}px; height:{H * scale}px">
      <div
        class="screen"
        bind:this={screenEl}
        class:dropping={drag.active && (drag.data?.type === 'widget-kind' || drag.data?.type === 'startup-app')}
        class:nqs={qsMissing}
        style="transform:scale({scale}); background-color:{p.background}; background-image:{wallUrl ? `url(${wallUrl})` : 'none'}; --a:{p.accent}"
        onpointerdown={() => (app.selected = null)}
        use:dropzone={{ accept: ['widget-kind', 'startup-app'], onDrop }}
        role="application"
        aria-label={tr('Aperçu du bureau', 'Desktop preview')}
      >
        {#if r.appearance.background.mode !== 'image'}
          <LiveWallpaper bg={r.appearance.background} pal={p} still={wallUrl} />
        {/if}
        <!-- Widgets live on the background layer, under windows. -->
        {#each r.widgets as w (w.id)}
          <div
            class="item widget-item"
            title={qsMissing ? tr('Quickshell n’est pas disponible sur cette distribution : ce widget ne sera pas dans l’image.', 'Quickshell is not available on this distribution: this widget will not be in the image.') : undefined}
            class:sel={app.selected?.kind === 'widget' && app.selected.id === w.id}
            style="left:{w.x * W}px; top:{w.y * H}px; width:{w.w * W}px; height:{w.h * H}px"
            onpointerdown={(e) => moveWidget(e, w.id, 'move')}
            role="button"
            tabindex="-1"
          >
            <WidgetView widget={w} width={w.w * W} height={w.h * H} />
            <span class="handle" onpointerdown={(e) => moveWidget(e, w.id, 'resize')} role="presentation"></span>
          </div>
        {/each}

        {#key `${app.workspace}`}
          <div class="ws-layer ws-{anim.ws}" style="{anim.wsVars}; --dir:{wsDir}">
            {#key app.animTick}
              {#each windows as wnd, i (wnd.index)}
                {@const active = wnd.index === focused}
                {@const radius = win.rounding}
                {@const isTerm = wnd.s.terminal}
                <div
                  class="window anim-{anim.win}"
                  class:sel={app.selected?.kind === 'window' && app.selected.index === wnd.index}
                  class:floating={wnd.floating}
                  style="left:{wnd.rect.x}px; top:{wnd.rect.y}px; width:{wnd.rect.w}px; height:{wnd.rect.h}px;
                         padding:{win.border_width}px; border-radius:{radius}px;
                         background:{active ? borderActive : win.border_inactive};
                         opacity:{active ? win.opacity_active : win.opacity_inactive};
                         box-shadow:{[...shadowCss, ...(active && glowCss ? [glowCss] : [])].join(', ') || 'none'};
                         {cornerShape}
                         {anim.winVars}; animation-delay:{i * 0.12}s"
                  onpointerdown={(e) => moveWindow(e, wnd.index, wnd.floating, 'move')}
                  role="button"
                  tabindex="-1"
                >
                  {#if active && borderLoop}
                    <div class="ring" style="border-radius:{radius}px; {cornerShape} background:linear-gradient(var(--ang), {win.border_active.join(', ')}); --a0:{win.border_angle}deg; --spin:{r.appearance.animations.border_loop_seconds}s"></div>
                  {/if}
                  <div
                    class="win-inner"
                    style="border-radius:{Math.max(0, radius - win.border_width)}px; {cornerShape}
                           background:{isTerm ? alpha(p.background, r.appearance.terminal.opacity) : p.background};
                           backdrop-filter:{win.blur && isTerm ? `blur(${win.blur_size}px)` : 'none'};
                           padding:{isTerm ? r.appearance.terminal.padding : 0}px; --fs:{r.appearance.fonts.mono_size * 1.36}px"
                  >
                    {#if isTerm}
                      <TermContent command={wnd.s.command} width={wnd.rect.w - 2 * r.appearance.terminal.padding} height={wnd.rect.h - 2 * r.appearance.terminal.padding} />
                    {:else}
                      {@const name = appLabel(wnd.s.command.split(' ')[0], app.catalog?.apps)}
                      <div class="gui-app">
                        <div class="gui-top" style="background:{p.surface}"><span class="dot" style="background:hsl({hashHue(name)} 70% 60%)"></span>{name}</div>
                        <div class="gui-body">
                          <div class="gui-side" style="background:{alpha(p.surface, 0.6)}"></div>
                          <div class="gui-main">
                            {#each [0.9, 0.7, 0.8, 0.5] as wdt}<div class="line" style="width:{wdt * 100}%; background:{alpha(p.muted, 0.35)}"></div>{/each}
                          </div>
                        </div>
                      </div>
                    {/if}
                    {#if isTerm && blurTint}<div class="tint" class:drift={ANIMATED_BLUR.includes(fx.blur_style)} style="background:{blurTint}; opacity:{Math.min(0.45, 0.16 * fx.blur_intensity)}; --drift:{8 / Math.max(0.1, fx.blur_speed)}s"></div>{/if}
                    {#if win.dim_inactive && !active}<div class="dim" style="background:rgba(0,0,0,{fx.dim_strength})"></div>{/if}
                  </div>
                  {#if wnd.floating}
                    <span class="handle" onpointerdown={(e) => moveWindow(e, wnd.index, true, 'resize')} role="presentation"></span>
                  {/if}
                </div>
              {/each}
            {/key}
          </div>
        {/key}

        {#if r.dock.enabled}<DockView />{/if}
        {#if r.bar.enabled}<BarView {occupied} />{/if}

        {#if drag.active && (drag.data?.type === 'widget-kind' || drag.data?.type === 'startup-app')}
          <div class="drop-hint">{tr('Dépose ici', 'Drop here')}</div>
        {/if}
      </div>
    </div>
  </div>
</div>

<style>
  .canvas-wrap { display: flex; flex-direction: column; height: 100%; min-height: 0; }
  .toolbar { display: flex; justify-content: space-between; align-items: center; padding: 6px 12px; gap: 12px; border-bottom: 1px solid var(--line); background: var(--panel); }
  .group { display: flex; align-items: center; gap: 4px; }
  .lbl { color: var(--muted); font-size: 12px; margin: 0 6px; }
  .ws { width: 26px; height: 24px; border-radius: 6px; border: 1px solid var(--line); background: transparent; color: var(--fg); cursor: pointer; font-size: 12px; }
  .ws.on { background: var(--accent); color: var(--accent-fg); border-color: transparent; }
  .tb { display: flex; align-items: center; gap: 6px; height: 26px; padding: 0 10px; border-radius: 6px; border: 1px solid var(--line); background: transparent; color: var(--fg); cursor: pointer; font-size: 12px; }
  .tb:disabled { opacity: 0.4; cursor: default; }
  .stage { flex: 1; min-height: 0; display: grid; place-items: center; overflow: hidden;
    background: radial-gradient(circle at 50% 40%, rgba(255, 255, 255, 0.04), transparent 60%), repeating-conic-gradient(rgba(255, 255, 255, 0.02) 0% 25%, transparent 0% 50%) 0 0 / 24px 24px; }
  .screen-box { position: relative; border-radius: 10px; box-shadow: 0 20px 60px rgba(0, 0, 0, 0.5), 0 0 0 1px rgba(255, 255, 255, 0.08); overflow: hidden; }
  .screen { position: absolute; left: 0; top: 0; width: 1920px; height: 1080px; transform-origin: 0 0; background-size: cover; background-position: center; overflow: hidden; user-select: none; }
  .screen.dropping { outline: 6px dashed var(--a); outline-offset: -6px; }
  .item { position: absolute; cursor: move; }
  .item.sel, .window.sel { outline: 3px solid var(--a); outline-offset: 4px; }
  .widget-item { z-index: 5; }
  .screen.nqs .widget-item, .screen.nqs :global(.dock) { opacity: 0.35; filter: grayscale(1); }
  .ws-layer { position: absolute; inset: 0; z-index: 10; pointer-events: none; }
  .ws-layer > * { pointer-events: auto; }
  .ws-slide { animation: ws-slide var(--dur) var(--ease); }
  .ws-slidevert { animation: ws-slidevert var(--dur) var(--ease); }
  .ws-fade { animation: fade var(--dur) var(--ease); }
  .ws-slidefade { animation: ws-slidefade var(--dur) var(--ease); }
  .ws-slidefadevert { animation: ws-slidefadevert var(--dur) var(--ease); }
  @keyframes ws-slide { from { transform: translateX(calc(var(--dir) * 100%)); } }
  @keyframes ws-slidevert { from { transform: translateY(calc(var(--dir) * 100%)); } }
  @keyframes ws-slidefade { from { transform: translateX(calc(var(--dir) * var(--part, 0.2) * 100%)); opacity: 0; } }
  @keyframes ws-slidefadevert { from { transform: translateY(calc(var(--dir) * var(--part, 0.2) * 100%)); opacity: 0; } }
  @keyframes fade { from { opacity: 0; } }
  .window { position: absolute; box-sizing: border-box; cursor: default; animation-fill-mode: both; }
  .window.floating { cursor: move; z-index: 2; }
  .anim-popin { animation: popin var(--dur) var(--ease) both; }
  .anim-slide { animation: slide var(--dur) var(--ease) both; }
  .anim-fade { animation: fade var(--dur) var(--ease) both; }
  .anim-gnomed { animation: gnomed var(--dur) var(--ease) both; transform-origin: 50% 100%; }
  @keyframes popin { from { transform: scale(var(--pop, 0.8)); opacity: 0; } }
  @keyframes slide { from { transform: translate(var(--from, 0px, 60px)); opacity: 0; } }
  .ring { position: absolute; inset: 0; animation: lf-spin var(--spin) linear infinite; }
  .tint { position: absolute; inset: 0; pointer-events: none; mix-blend-mode: screen; background-size: 200% 200% !important; }
  .tint.drift { animation: drift var(--drift) linear infinite alternate; }
  @keyframes drift { from { background-position: 0% 50%; } to { background-position: 100% 50%; } }
  @keyframes gnomed { from { transform: scaleY(0.05) scaleX(0.6); opacity: 0; } }
  .win-inner { position: relative; width: 100%; height: 100%; box-sizing: border-box; overflow: hidden; }
  .dim { position: absolute; inset: 0; background: rgba(0, 0, 0, 0.22); }
  .handle { position: absolute; right: -8px; bottom: -8px; width: 22px; height: 22px; border-radius: 6px; background: var(--a); cursor: nwse-resize; opacity: 0; transition: opacity 0.15s; z-index: 3; }
  .item:hover .handle, .item.sel .handle, .window.sel .handle { opacity: 1; }
  .gui-app { height: 100%; display: flex; flex-direction: column; }
  .gui-top { height: 44px; display: flex; align-items: center; gap: 10px; padding: 0 16px; font: 600 17px Inter, system-ui, sans-serif; color: inherit; }
  .gui-top .dot { width: 14px; height: 14px; border-radius: 4px; }
  .gui-body { flex: 1; display: flex; }
  .gui-side { width: 22%; }
  .gui-main { flex: 1; padding: 22px; display: flex; flex-direction: column; gap: 16px; }
  .line { height: 14px; border-radius: 7px; }
  .drop-hint { position: absolute; left: 50%; top: 50%; transform: translate(-50%, -50%); padding: 18px 34px; border-radius: 18px; background: rgba(0, 0, 0, 0.55); color: #fff; font: 600 32px Inter, system-ui, sans-serif; pointer-events: none; z-index: 50; }
</style>
