<script lang="ts">
  // The live desktop preview: a 1920×1080 virtual screen scaled to fit.
  import Icon from '../Icon.svelte';
  import BarView from './BarView.svelte';
  import DockView from './DockView.svelte';
  import TermContent from './TermContent.svelte';
  import WidgetView from './WidgetView.svelte';
  import LiveWallpaper from './LiveWallpaper.svelte';
  import { importFiles, media } from '../../lib/media.svelte';
  import GridOverlay from './GridOverlay.svelte';
  import GridPanel from './GridPanel.svelte';
  import ReferenceLayer from './ReferenceLayer.svelte';
  import ReferencePanel from './ReferencePanel.svelte';
  import SelectionBar from './SelectionBar.svelte';
  import { app, goTo, palette, toast, tr, wallpaperUrl } from '../../lib/state.svelte';
  import { drag, dropzone, track } from '../../lib/drag.svelte';
  import { WIDGETS, clamp, newWidgetId } from '../../lib/modules';
  import {
    SH, SW, bounds, grid, gridCells, loadReference, reference, sampleReference, snapMove, snapResize, snapTargets,
    type Box, type Edges, type Guide,
  } from '../../lib/layout.svelte';
  import {
    boxOf, clearSelection, deleteSelection, duplicateSelection, gridArea, nudgeSelection, selectMany, selectOnly,
    selectedIds, setBox, toggleInGroup, barReserve,
  } from '../../lib/arrange';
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
    const reserve = barReserve();
    const area = { x: 0, y: 0, w: W, h: H };
    if (b.enabled) {
      if (b.position === 'top') { area.y += reserve; area.h -= reserve; }
      if (b.position === 'bottom') area.h -= reserve;
      if (b.position === 'left') { area.x += reserve; area.w -= reserve; }
      if (b.position === 'right') area.w -= reserve;
      // The frame's other edges keep windows off them too.
      if (b.style === 'frame') {
        const f = b.frame ?? 10;
        if (b.position !== 'top') { area.y += f; area.h -= f; }
        if (b.position !== 'bottom') area.h -= f;
        if (b.position !== 'left') { area.x += f; area.w -= f; }
        if (b.position !== 'right') area.w -= f;
      }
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

  let guides = $state<Guide[]>([]);
  let hud = $state<{ x: number; y: number; text: string } | null>(null);
  let lasso = $state<Box | null>(null);
  let panel = $state<'' | 'grid' | 'ref'>('');
  const area = $derived(gridArea());
  const inGroup = $derived(new Set(selectedIds()));
  /** Snapping reach: 7 pixels on the user's screen, whatever the zoom. */
  const reach = () => 7 / scale;

  const HANDLES: [string, Edges][] = [
    ['nw', { l: true, t: true }], ['n', { t: true }], ['ne', { r: true, t: true }], ['e', { r: true }],
    ['se', { r: true, b: true }], ['s', { b: true }], ['sw', { l: true, b: true }], ['w', { l: true }],
  ];

  /** Boxes the moving items can line up with: widgets and floating windows not being moved. */
  function others(skipWidgets: Set<string>, skipWindow = -1): Box[] {
    const out = r.widgets.filter((w) => !skipWidgets.has(w.id)).map(boxOf);
    for (const wnd of windows) if (wnd.floating && wnd.index !== skipWindow) out.push(wnd.rect);
    return out;
  }
  const showHud = (b: Box) => (hud = { x: b.x, y: b.y + b.h, text: `${Math.round(b.x)}, ${Math.round(b.y)} · ${Math.round(b.w)} × ${Math.round(b.h)}` });
  const endDrag = () => { guides = []; hud = null; };

  /** Drag a set of boxes together, snapping their bounds. */
  function dragBoxes(e: PointerEvent, items: { x: number; y: number; w: number; h: number }[], targets: ReturnType<typeof snapTargets>, minSize = 16) {
    const starts = items.map(boxOf);
    const start = bounds(starts);
    track(e, (dx, dy, ev) => {
      if (ev.shiftKey) { if (Math.abs(dx) > Math.abs(dy)) dy = 0; else dx = 0; }
      let b = { ...start, x: start.x + dx / scale, y: start.y + dy / scale };
      let g: Guide[] = [];
      if (!ev.altKey) ({ box: b, guides: g } = snapMove(b, targets, reach()));
      b.x = clamp(b.x, 0, SW - b.w);
      b.y = clamp(b.y, 0, SH - b.h);
      items.forEach((it, i) => setBox(it, { ...starts[i], x: starts[i].x + b.x - start.x, y: starts[i].y + b.y - start.y }, minSize));
      guides = g;
      showHud(b);
    }, endDrag);
  }

  /** Resize one box from a handle; Shift keeps the proportions (corners). */
  function dragResize(e: PointerEvent, item: { x: number; y: number; w: number; h: number }, ed: Edges, targets: ReturnType<typeof snapTargets>, min = 16) {
    const start = boxOf(item);
    const ratio = start.w / start.h;
    track(e, (dx, dy, ev) => {
      dx /= scale;
      dy /= scale;
      let { x, y, w, h } = start;
      if (ed.l) { x += dx; w -= dx; }
      if (ed.r) w += dx;
      if (ed.t) { y += dy; h -= dy; }
      if (ed.b) h += dy;
      if (w < min) { if (ed.l) x -= min - w; w = min; }
      if (h < min) { if (ed.t) y -= min - h; h = min; }
      let b: Box = { x, y, w, h };
      let g: Guide[] = [];
      const corner = (ed.l || ed.r) && (ed.t || ed.b);
      if (ev.shiftKey && corner) {
        if (w / h > ratio) { const nh = w / ratio; if (ed.t) b.y -= nh - h; b.h = nh; }
        else { const nw = h * ratio; if (ed.l) b.x -= nw - w; b.w = nw; }
      } else if (!ev.altKey) {
        ({ box: b, guides: g } = snapResize(b, ed, targets, reach(), min));
      }
      // Cut at the screen's edges.
      if (b.x < 0) { b.w += b.x; b.x = 0; }
      if (b.y < 0) { b.h += b.y; b.y = 0; }
      b.w = Math.min(b.w, SW - b.x);
      b.h = Math.min(b.h, SH - b.y);
      setBox(item, b, min);
      guides = g;
      showHud(b);
    }, endDrag);
  }

  function pressWidget(e: PointerEvent, id: string) {
    if (e.button !== 0 || reference.picking) return;
    e.stopPropagation();
    goTo('widgets');
    if (e.shiftKey || e.ctrlKey || e.metaKey) {
      toggleInGroup(id);
      return;
    }
    const ids = selectedIds();
    if (ids.includes(id) && ids.length > 1) app.selected = { kind: 'widget', id };
    else selectOnly(id);
    const group = new Set(selectedIds());
    dragBoxes(e, r.widgets.filter((w) => group.has(w.id)), snapTargets(others(group), area));
  }
  function resizeWidget(e: PointerEvent, id: string, ed: Edges) {
    if (reference.picking) return;
    const w = r.widgets.find((x) => x.id === id);
    if (!w) return;
    selectOnly(id);
    goTo('widgets');
    dragResize(e, w, ed, snapTargets(others(new Set([id])), area));
  }
  function moveWindow(e: PointerEvent, index: number, floating: boolean, mode: 'move' | Edges) {
    if (reference.picking) return;
    app.selected = { kind: 'window', index };
    app.group = [];
    goTo('startup');
    if (!floating) {
      e.stopPropagation();
      return;
    }
    const s = r.startup[index];
    const targets = snapTargets(others(new Set(), index), area);
    if (mode === 'move') dragBoxes(e, [s], targets, 120);
    else dragResize(e, s, mode, targets, 120);
  }

  function toScreen(x: number, y: number) {
    const rect = screenEl!.getBoundingClientRect();
    return { fx: clamp((x - rect.left) / rect.width, 0, 1), fy: clamp((y - rect.top) / rect.height, 0, 1) };
  }

  /** Eyedropper first: a click picks the reference's color, nothing else. */
  function pickCapture(e: PointerEvent) {
    if (!reference.picking || e.button !== 0) return;
    e.stopPropagation();
    e.preventDefault();
    const { fx, fy } = toScreen(e.clientX, e.clientY);
    const c = sampleReference(fx * SW, fy * SH);
    if (c) {
      reference.picked = c;
      panel = 'ref';
    } else {
      toast(tr('Clique sur la référence elle-même.', 'Click on the reference itself.'), 'info', 2000);
    }
    reference.picking = false;
  }

  /** Empty desktop: lasso selection (Shift adds to it); a plain click clears it. */
  function pressScreen(e: PointerEvent) {
    if (e.button !== 0) return;
    const { fx, fy } = toScreen(e.clientX, e.clientY);
    const sx = fx * SW;
    const sy = fy * SH;
    const before = e.shiftKey ? selectedIds() : [];
    let moved = false;
    track(e, (dx, dy) => {
      if (!moved && Math.hypot(dx, dy) < 4) return;
      moved = true;
      const ex = clamp(sx + dx / scale, 0, SW);
      const ey = clamp(sy + dy / scale, 0, SH);
      const box = { x: Math.min(sx, ex), y: Math.min(sy, ey), w: Math.abs(ex - sx), h: Math.abs(ey - sy) };
      lasso = box;
      const hit = r.widgets
        .filter((w) => { const b = boxOf(w); return b.x < box.x + box.w && b.x + b.w > box.x && b.y < box.y + box.h && b.y + b.h > box.y; })
        .map((w) => w.id);
      selectMany([...before, ...hit.filter((id) => !before.includes(id))]);
    }, () => {
      lasso = null;
      if (!moved && !e.shiftKey) clearSelection();
      else if (moved && selectedIds().length) goTo('widgets');
    });
  }

  function onDrop(d: any, pos: { x: number; y: number }) {
    const { fx, fy } = toScreen(pos.x, pos.y);
    if (d.type === 'widget-kind') {
      const kind = d.payload as string;
      const def = WIDGETS[kind];
      const id = newWidgetId(r, kind);
      const w = { id, kind, style: 'glass', options: {}, x: 0, y: 0, w: def.w, h: def.h };
      let b = { x: fx * SW - (def.w * SW) / 2, y: fy * SH - (def.h * SH) / 2, w: def.w * SW, h: def.h * SH };
      if (grid.snap || grid.guides) b = snapMove(b, snapTargets(others(new Set()), area), 24 / scale).box;
      setBox(w, b);
      r.widgets.push(w);
      selectOnly(id);
      goTo('widgets');
    } else if (d.type === 'startup-app') {
      const a = d.payload as { command: string; terminal: boolean };
      r.startup.push({ command: a.command, terminal: a.terminal, keep_shell: true, workspace: app.workspace, placement: 'tile', x: clamp(fx - 0.2, 0, 0.6), y: clamp(fy - 0.2, 0, 0.6), w: 0.4, h: 0.4 });
      app.selected = { kind: 'window', index: r.startup.length - 1 };
      app.group = [];
      goTo('startup');
    }
  }

  function onKey(e: KeyboardEvent) {
    const t = e.target as HTMLElement;
    if (t && (t.tagName === 'INPUT' || t.tagName === 'TEXTAREA' || t.tagName === 'SELECT' || t.isContentEditable)) return;
    if (app.dialog || app.palette) return;
    const mod = e.ctrlKey || e.metaKey;
    const k = e.key.toLowerCase();
    const sel = app.selected;
    const ids = selectedIds();
    const run = (f: () => void) => { e.preventDefault(); f(); };
    if (e.key === 'Escape') {
      if (reference.picking) return run(() => (reference.picking = false));
      if (panel) return run(() => (panel = ''));
      if (sel) return run(clearSelection);
      return;
    }
    if (mod && k === 'a') return run(() => selectMany(r.widgets.map((w) => w.id)));
    if (mod && k === 'd' && ids.length) return run(() => duplicateSelection());
    if (!mod && !e.altKey) {
      if (k === 'g') return run(() => { if (e.shiftKey) grid.snap = !grid.snap; else grid.show = !grid.show; });
      if (k === 'r' && reference.src) return run(() => (reference.show = !reference.show));
      if (k === 'i' && reference.src) return run(() => (reference.picking = !reference.picking));
    }
    if ((e.key === 'Delete' || e.key === 'Backspace') && sel) {
      if (ids.length) return run(deleteSelection);
      if (sel.kind === 'window') return run(() => { r.startup.splice(sel.index, 1); app.selected = null; });
      return;
    }
    if (e.key.startsWith('Arrow') && !mod) {
      const c = gridCells(area, grid);
      const sx = e.shiftKey ? (grid.snap ? c.pitchX : 10) : 1;
      const sy = e.shiftKey ? (grid.snap ? c.pitchY : 10) : 1;
      const dx = e.key === 'ArrowLeft' ? -sx : e.key === 'ArrowRight' ? sx : 0;
      const dy = e.key === 'ArrowUp' ? -sy : e.key === 'ArrowDown' ? sy : 0;
      if (ids.length) return run(() => nudgeSelection(dx, dy));
      if (sel?.kind === 'window' && r.startup[sel.index]?.placement === 'float') {
        const s = r.startup[sel.index];
        const b = boxOf(s);
        return run(() => setBox(s, { ...b, x: b.x + dx, y: b.y + dy }, 120));
      }
    }
  }

  /** A pasted image becomes the reference layer. */
  function onPaste(e: ClipboardEvent) {
    const t = e.target as HTMLElement;
    if (t && (t.tagName === 'INPUT' || t.tagName === 'TEXTAREA' || t.isContentEditable)) return;
    const file = Array.from(e.clipboardData?.files ?? []).find((f) => f.type.startsWith('image/') || f.type.startsWith('video/'));
    if (!file) return;
    e.preventDefault();
    loadReference(file).then(() => {
      panel = 'ref';
      toast(tr('Image collée comme calque de référence', 'Image pasted as the reference layer'), 'ok', 2500);
    });
  }

  // Files dragged from the file manager: the wallpaper (browser; the desktop
  // app gets the paths through Tauri, see App.svelte).
  let fileOver = $state(false);
  function hasFiles(e: DragEvent) {
    return Array.from(e.dataTransfer?.types ?? []).includes('Files');
  }
  function onFileOver(e: DragEvent) {
    if (!hasFiles(e)) return;
    e.preventDefault();
    if (e.dataTransfer) e.dataTransfer.dropEffect = 'copy';
    fileOver = true;
  }
  function onFileDrop(e: DragEvent) {
    if (!hasFiles(e)) return;
    e.preventDefault();
    fileOver = false;
    if (e.dataTransfer?.files.length) importFiles(e.dataTransfer.files);
  }

  let prevWs = 1;
  let wsDir = $state(1);
  $effect.pre(() => {
    const ws = app.workspace;
    wsDir = ws >= prevWs ? 1 : -1;
    prevWs = ws;
  });
</script>

<svelte:window onkeydown={onKey} onpaste={onPaste} />

<div class="canvas-wrap">
  <div class="toolbar">
    <div class="group">
      <span class="lbl">{tr('Espace', 'Workspace')}</span>
      {#each workspaces as n}
        <button class="ws" class:on={n === app.workspace} onclick={() => (app.workspace = n)}>{n}</button>
      {/each}
    </div>
    <div class="group">
      <button class="tb" class:on={grid.show} onclick={() => (grid.show = !grid.show)} title={tr('Afficher la grille (G)', 'Show the grid (G)')}><Icon name="grid" size={14} /></button>
      <button class="tb" class:on={grid.snap} onclick={() => (grid.snap = !grid.snap)} title={tr('Aimanter à la grille (Maj+G)', 'Snap to the grid (Shift+G)')}><Icon name="magnet" size={14} /></button>
      <button class="tb" class:on={panel === 'grid'} onclick={() => (panel = panel === 'grid' ? '' : 'grid')} title={tr('Réglages de la grille', 'Grid settings')}>{grid.cols} × {grid.rows}</button>
      <span class="vsep"></span>
      <button class="tb" class:on={panel === 'ref' || (!!reference.src && reference.show)} onclick={() => (panel = panel === 'ref' ? '' : 'ref')} title={tr('Calque de référence : une capture à reproduire', 'Reference layer: a screenshot to reproduce')}>
        <Icon name="scan" size={14} /> {tr('Référence', 'Reference')}
      </button>
      {#if reference.src}
        <button class="tb" class:on={reference.picking} onclick={() => (reference.picking = !reference.picking)} title={tr('Pipette (I)', 'Eyedropper (I)')}><Icon name="pipette" size={14} /></button>
      {/if}
    </div>
    <div class="group">
      <button class="tb" onclick={() => app.animTick++} title={tr('Rejouer les animations', 'Replay animations')} disabled={!anim.on}>
        <Icon name="play" size={14} /> {tr('Animations', 'Animations')}
      </button>
      <span class="lbl">{Math.round(scale * 100)}%</span>
    </div>
  </div>

  <SelectionBar />

  <div
    class="stage"
    bind:clientWidth={stageW}
    bind:clientHeight={stageH}
    ondragover={onFileOver}
    ondragleave={(e) => { if (e.currentTarget === e.target) fileOver = false; }}
    ondrop={onFileDrop}
    role="presentation"
  >
    {#if fileOver || media.busy}
      <div class="file-drop">
        <Icon name="image" size={22} />
        <b>{media.busy ? tr('Import…', 'Importing…') : tr('Déposer pour en faire le fond d’écran', 'Drop to make it the wallpaper')}</b>
        <span>{media.busy || tr('Image, GIF ou vidéo', 'Picture, GIF or video')}</span>
      </div>
    {/if}
    <div class="screen-box" style="width:{W * scale}px; height:{H * scale}px">
      <div
        class="screen"
        bind:this={screenEl}
        class:dropping={drag.active && (drag.data?.type === 'widget-kind' || drag.data?.type === 'startup-app')}
        class:nqs={qsMissing}
        class:picking={reference.picking}
        style="transform:scale({scale}); background-color:{p.background}; background-image:{wallUrl ? `url(${wallUrl})` : 'none'}; --a:{p.accent}; --hs:{10 / scale}px"
        onpointerdowncapture={pickCapture}
        onpointerdown={pressScreen}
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
            class:sel={inGroup.has(w.id) || (app.selected?.kind === 'widget' && app.selected.id === w.id)}
            class:primary={app.selected?.kind === 'widget' && app.selected.id === w.id && inGroup.size > 1}
            style="left:{w.x * W}px; top:{w.y * H}px; width:{w.w * W}px; height:{w.h * H}px"
            onpointerdown={(e) => pressWidget(e, w.id)}
            role="button"
            tabindex="-1"
          >
            <WidgetView widget={w} width={w.w * W} height={w.h * H} />
            {#if inGroup.size <= 1}
              {#each HANDLES as [pos, ed] (pos)}
                <span class="handle h-{pos}" onpointerdown={(e) => resizeWidget(e, w.id, ed)} role="presentation"></span>
              {/each}
            {/if}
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
                    {#each HANDLES as [pos, ed] (pos)}
                      <span class="handle h-{pos}" onpointerdown={(e) => moveWindow(e, wnd.index, true, ed)} role="presentation"></span>
                    {/each}
                  {/if}
                </div>
              {/each}
            {/key}
          </div>
        {/key}

        {#if r.dock.enabled}<DockView />{/if}
        {#if r.bar.enabled}<BarView {occupied} />{/if}

        <ReferenceLayer />
        <GridOverlay {area} {scale} {guides} {lasso} {hud} />

        {#if drag.active && (drag.data?.type === 'widget-kind' || drag.data?.type === 'startup-app')}
          <div class="drop-hint">{tr('Dépose ici', 'Drop here')}</div>
        {/if}
      </div>
    </div>
    {#if panel === 'grid'}<GridPanel onclose={() => (panel = '')} />{/if}
    {#if panel === 'ref'}<ReferencePanel onclose={() => (panel = '')} />{/if}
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
  .tb.on { border-color: var(--accent); color: var(--fg); background: color-mix(in srgb, var(--accent) 16%, transparent); }
  .vsep { width: 1px; height: 18px; background: var(--line); margin: 0 4px; }
  .stage { position: relative; flex: 1; min-height: 0; display: grid; place-items: center; overflow: hidden;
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
  .handle { position: absolute; width: var(--hs); height: var(--hs); margin: calc(var(--hs) / -2) 0 0 calc(var(--hs) / -2); border-radius: 30%; background: #fff; box-shadow: 0 0 0 calc(var(--hs) / 6) var(--a); opacity: 0; transition: opacity 0.15s; z-index: 3; }
  .h-nw { left: 0; top: 0; cursor: nwse-resize; }
  .h-n { left: 50%; top: 0; cursor: ns-resize; }
  .h-ne { left: 100%; top: 0; cursor: nesw-resize; }
  .h-e { left: 100%; top: 50%; cursor: ew-resize; }
  .h-se { left: 100%; top: 100%; cursor: nwse-resize; }
  .h-s { left: 50%; top: 100%; cursor: ns-resize; }
  .h-sw { left: 0; top: 100%; cursor: nesw-resize; }
  .h-w { left: 0; top: 50%; cursor: ew-resize; }
  .item:hover .handle, .item.sel .handle, .window.sel .handle { opacity: 1; }
  .item.primary { outline-style: double; outline-width: 6px; }
  .screen.picking, .screen.picking * { cursor: crosshair !important; }
  .gui-app { height: 100%; display: flex; flex-direction: column; }
  .gui-top { height: 44px; display: flex; align-items: center; gap: 10px; padding: 0 16px; font: 600 17px Inter, system-ui, sans-serif; color: inherit; }
  .gui-top .dot { width: 14px; height: 14px; border-radius: 4px; }
  .gui-body { flex: 1; display: flex; }
  .gui-side { width: 22%; }
  .gui-main { flex: 1; padding: 22px; display: flex; flex-direction: column; gap: 16px; }
  .line { height: 14px; border-radius: 7px; }
  .drop-hint { position: absolute; left: 50%; top: 50%; transform: translate(-50%, -50%); padding: 18px 34px; border-radius: 18px; background: rgba(0, 0, 0, 0.55); color: #fff; font: 600 32px Inter, system-ui, sans-serif; pointer-events: none; z-index: 50; }
  .file-drop { position: absolute; inset: 10px; z-index: 60; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 6px; border: 2px dashed var(--accent); border-radius: var(--r-xl); background: color-mix(in srgb, var(--bg-0) 72%, transparent); color: var(--fg); pointer-events: none; }
  .file-drop span { color: var(--muted); font-size: 12px; }
</style>
