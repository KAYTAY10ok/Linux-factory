// Layout tools for the desktop canvas: the grid, snapping with smart guides,
// align / distribute / mirror, and the reference layer used to trace a
// screenshot or a video frame. Everything works in the virtual 1920×1080
// screen of the preview; the recipe stores fractions of the screen.

export const SW = 1920;
export const SH = 1080;

export interface Box { x: number; y: number; w: number; h: number }
/** A guide line drawn while snapping: `at` on its axis, from/to along the other. */
export interface Guide { axis: 'x' | 'y'; at: number; from: number; to: number; kind: 'grid' | 'item' | 'screen' }
interface Target { at: number; kind: Guide['kind']; from: number; to: number }

// ------------------------------------------------------------ grid settings

const GRID_DEFAULT = { show: false, snap: true, guides: true, cols: 12, rows: 6, margin: 24, gutter: 16, avoidBar: true };
export type GridSettings = typeof GRID_DEFAULT;

function load<T extends object>(key: string, def: T): T {
  try {
    return { ...def, ...JSON.parse(localStorage.getItem(key) ?? '{}') };
  } catch {
    return { ...def };
  }
}

/** Grid of the canvas (an editing aid: kept in the editor, not in the recipe). */
export const grid = $state<GridSettings>(load('lf.grid', GRID_DEFAULT));

// ------------------------------------------------------------ reference layer

export type RefFit = 'cover' | 'contain' | 'fill';
export const reference = $state({
  /** Data URL (images) or object URL (videos). */
  src: '',
  kind: 'image' as 'image' | 'video',
  name: '',
  show: true,
  opacity: 0.5,
  /** Over the widgets and windows (to trace them) or under them (as a backdrop). */
  above: true,
  /** `difference` turns everything that lines up black: misalignments glow. */
  blend: 'normal' as 'normal' | 'difference',
  fit: 'contain' as RefFit,
  zoom: 1,
  /** Pan, in screen pixels. */
  dx: 0,
  dy: 0,
  /** Video frame, in seconds. */
  time: 0,
  duration: 0,
  /** Eyedropper armed: the next click on the screen picks a color. */
  picking: false,
  /** Last color taken with the eyedropper. */
  picked: '',
  /** The intrinsic size of the image or video. */
  iw: 0,
  ih: 0,
});

$effect.root(() => {
  $effect(() => {
    localStorage.setItem('lf.grid', JSON.stringify(grid));
  });
  $effect(() => {
    // Images are kept between sessions when small enough; videos never are.
    const { src, kind, name, opacity, above, blend, fit, zoom, dx, dy, show } = reference;
    try {
      if (kind === 'image' && src.length < 3_500_000) {
        localStorage.setItem('lf.reference', JSON.stringify({ src, kind, name, opacity, above, blend, fit, zoom, dx, dy, show }));
      } else {
        localStorage.removeItem('lf.reference');
      }
    } catch {
      localStorage.removeItem('lf.reference');
    }
  });
});
try {
  const saved = JSON.parse(localStorage.getItem('lf.reference') ?? 'null');
  if (saved?.src) Object.assign(reference, saved);
} catch {
  /* nothing saved */
}

/** Where the reference is drawn on the 1920×1080 screen. */
export function referenceRect(): Box {
  const { iw, ih, fit, zoom, dx, dy } = reference;
  let w = SW;
  let h = SH;
  if (iw > 0 && ih > 0 && fit !== 'fill') {
    const s = fit === 'cover' ? Math.max(SW / iw, SH / ih) : Math.min(SW / iw, SH / ih);
    w = iw * s;
    h = ih * s;
  }
  w *= zoom;
  h *= zoom;
  return { x: (SW - w) / 2 + dx, y: (SH - h) / 2 + dy, w, h };
}

// ------------------------------------------------------------ grid geometry

/** The grid's columns and rows inside `area`: each cell's start and end. */
export function gridCells(area: Box, g: GridSettings = grid) {
  const cols = Math.max(1, Math.round(g.cols));
  const rows = Math.max(1, Math.round(g.rows));
  const cw = (area.w - 2 * g.margin - (cols - 1) * g.gutter) / cols;
  const rh = (area.h - 2 * g.margin - (rows - 1) * g.gutter) / rows;
  const xs = Array.from({ length: cols }, (_, i) => {
    const a = area.x + g.margin + i * (cw + g.gutter);
    return [a, a + cw] as [number, number];
  });
  const ys = Array.from({ length: rows }, (_, i) => {
    const a = area.y + g.margin + i * (rh + g.gutter);
    return [a, a + rh] as [number, number];
  });
  return { xs, ys, cw, rh, pitchX: cw + g.gutter, pitchY: rh + g.gutter };
}

// ------------------------------------------------------------ snapping

export interface Targets { xs: Target[]; ys: Target[] }

/** Everything a moving box can snap to: grid lines, screen and area edges and centers, other items. */
export function snapTargets(others: Box[], area: Box, g: GridSettings = grid): Targets {
  const xs: Target[] = [];
  const ys: Target[] = [];
  const fullX = (at: number, kind: Guide['kind']) => xs.push({ at, kind, from: 0, to: SH });
  const fullY = (at: number, kind: Guide['kind']) => ys.push({ at, kind, from: 0, to: SW });
  if (g.guides || g.snap) {
    for (const x of [0, SW / 2, SW, area.x, area.x + area.w]) fullX(x, 'screen');
    for (const y of [0, SH / 2, SH, area.y, area.y + area.h]) fullY(y, 'screen');
  }
  if (g.snap) {
    const c = gridCells(area, g);
    for (const [a, b] of c.xs) { fullX(a, 'grid'); fullX(b, 'grid'); }
    for (const [a, b] of c.ys) { fullY(a, 'grid'); fullY(b, 'grid'); }
  }
  if (g.guides) {
    for (const o of others) {
      for (const at of [o.x, o.x + o.w / 2, o.x + o.w]) xs.push({ at, kind: 'item', from: o.y, to: o.y + o.h });
      for (const at of [o.y, o.y + o.h / 2, o.y + o.h]) ys.push({ at, kind: 'item', from: o.x, to: o.x + o.w });
    }
  }
  return { xs, ys };
}

function nearest(features: number[], targets: Target[], threshold: number) {
  let best: { delta: number; dist: number } | null = null;
  for (const f of features) {
    for (const t of targets) {
      const d = Math.abs(t.at - f);
      if (d <= threshold && (!best || d < best.dist)) best = { delta: t.at - f, dist: d };
    }
  }
  return best?.delta ?? 0;
}

/** Guides for every target the box now touches. */
function guidesFor(b: Box, t: Targets): Guide[] {
  const out: Guide[] = [];
  const seen = new Set<string>();
  const add = (g: Guide) => {
    const k = `${g.axis}${Math.round(g.at)}${g.kind}`;
    if (!seen.has(k)) { seen.add(k); out.push(g); }
  };
  for (const f of [b.x, b.x + b.w / 2, b.x + b.w]) {
    for (const x of t.xs) {
      if (Math.abs(x.at - f) < 0.5) {
        add(x.kind === 'item'
          ? { axis: 'x', at: x.at, from: Math.min(b.y, x.from), to: Math.max(b.y + b.h, x.to), kind: 'item' }
          : { axis: 'x', at: x.at, from: 0, to: SH, kind: x.kind });
      }
    }
  }
  for (const f of [b.y, b.y + b.h / 2, b.y + b.h]) {
    for (const y of t.ys) {
      if (Math.abs(y.at - f) < 0.5) {
        add(y.kind === 'item'
          ? { axis: 'y', at: y.at, from: Math.min(b.x, y.from), to: Math.max(b.x + b.w, y.to), kind: 'item' }
          : { axis: 'y', at: y.at, from: 0, to: SW, kind: y.kind });
      }
    }
  }
  return out;
}

/** Snap a moving box: its edges and center lock onto the nearest target. */
export function snapMove(b: Box, t: Targets, threshold: number): { box: Box; guides: Guide[] } {
  const dx = nearest([b.x, b.x + b.w / 2, b.x + b.w], t.xs, threshold);
  const dy = nearest([b.y, b.y + b.h / 2, b.y + b.h], t.ys, threshold);
  const box = { ...b, x: b.x + dx, y: b.y + dy };
  return { box, guides: guidesFor(box, t) };
}

export interface Edges { l?: boolean; r?: boolean; t?: boolean; b?: boolean }

/** Snap the edges being dragged by a resize handle. */
export function snapResize(b: Box, edges: Edges, t: Targets, threshold: number, min = 8): { box: Box; guides: Guide[] } {
  let { x, y, w, h } = b;
  if (edges.l) { const d = nearest([x], t.xs, threshold); if (w - d >= min) { x += d; w -= d; } }
  if (edges.r) { const d = nearest([x + w], t.xs, threshold); if (w + d >= min) w += d; }
  if (edges.t) { const d = nearest([y], t.ys, threshold); if (h - d >= min) { y += d; h -= d; } }
  if (edges.b) { const d = nearest([y + h], t.ys, threshold); if (h + d >= min) h += d; }
  const box = { x, y, w, h };
  const only: Targets = {
    xs: t.xs.filter((g) => (edges.l && Math.abs(g.at - x) < 0.5) || (edges.r && Math.abs(g.at - x - w) < 0.5)),
    ys: t.ys.filter((g) => (edges.t && Math.abs(g.at - y) < 0.5) || (edges.b && Math.abs(g.at - y - h) < 0.5)),
  };
  return { box, guides: guidesFor(box, only) };
}

/** Round a box onto whole grid cells. */
export function fitToGrid(b: Box, area: Box, g: GridSettings = grid): Box {
  const c = gridCells(area, g);
  const near = (v: number, list: number[]) => list.reduce((a, s) => (Math.abs(s - v) < Math.abs(a - v) ? s : a), list[0]);
  const starts = c.xs.map(([a]) => a);
  const ends = c.xs.map(([, e]) => e);
  const tops = c.ys.map(([a]) => a);
  const bottoms = c.ys.map(([, e]) => e);
  const x = near(b.x, starts);
  let r = near(b.x + b.w, ends);
  if (r <= x) r = ends.find((e) => e > x) ?? x + c.cw;
  const y = near(b.y, tops);
  let bt = near(b.y + b.h, bottoms);
  if (bt <= y) bt = bottoms.find((e) => e > y) ?? y + c.rh;
  return { x, y, w: r - x, h: bt - y };
}

// ------------------------------------------------------------ arranging

export const bounds = (boxes: Box[]): Box => {
  const x = Math.min(...boxes.map((b) => b.x));
  const y = Math.min(...boxes.map((b) => b.y));
  const r = Math.max(...boxes.map((b) => b.x + b.w));
  const bt = Math.max(...boxes.map((b) => b.y + b.h));
  return { x, y, w: r - x, h: bt - y };
};

export type AlignMode = 'left' | 'hcenter' | 'right' | 'top' | 'vcenter' | 'bottom';

/** Align boxes on one another (several), or on `area` (one). */
export function align(boxes: Box[], mode: AlignMode, area: Box): Box[] {
  const ref = boxes.length > 1 ? bounds(boxes) : area;
  return boxes.map((b) => {
    switch (mode) {
      case 'left': return { ...b, x: ref.x };
      case 'hcenter': return { ...b, x: ref.x + (ref.w - b.w) / 2 };
      case 'right': return { ...b, x: ref.x + ref.w - b.w };
      case 'top': return { ...b, y: ref.y };
      case 'vcenter': return { ...b, y: ref.y + (ref.h - b.h) / 2 };
      case 'bottom': return { ...b, y: ref.y + ref.h - b.h };
    }
  });
}

/** Even gaps between boxes (the outer ones stay put). Returns boxes in input order. */
export function distribute(boxes: Box[], axis: 'x' | 'y'): Box[] {
  if (boxes.length < 3) return boxes;
  const size = axis === 'x' ? 'w' : 'h';
  const order = boxes.map((b, i) => ({ b, i })).sort((p, q) => p.b[axis] + p.b[size] / 2 - (q.b[axis] + q.b[size] / 2));
  const first = order[0].b;
  const last = order[order.length - 1].b;
  const span = last[axis] + last[size] - first[axis];
  const gap = (span - order.reduce((s, o) => s + o.b[size], 0)) / (order.length - 1);
  const out = boxes.slice();
  let pos = first[axis];
  for (const o of order) {
    out[o.i] = { ...o.b, [axis]: pos };
    pos += o.b[size] + gap;
  }
  return out;
}

/** Same width or height as `ref`. */
export function matchSize(boxes: Box[], dim: 'w' | 'h', ref: Box): Box[] {
  return boxes.map((b) => ({ ...b, [dim]: ref[dim] }));
}

/** Mirror across the screen's vertical (or horizontal) axis. */
export function mirror(b: Box, axis: 'x' | 'y' = 'x'): Box {
  return axis === 'x' ? { ...b, x: SW - b.x - b.w } : { ...b, y: SH - b.y - b.h };
}

/** Clamp a box inside the screen, keeping its size when possible. */
export function clampBox(b: Box, min = 8): Box {
  const w = Math.min(SW, Math.max(min, b.w));
  const h = Math.min(SH, Math.max(min, b.h));
  return { w, h, x: Math.min(SW - w, Math.max(0, b.x)), y: Math.min(SH - h, Math.max(0, b.y)) };
}

/** Recipe fractions, precise to a fifth of a pixel. */
export const frac = (v: number, total: number) => Math.round((v / total) * 10000) / 10000;

// ------------------------------------------------------------ reference media

/** The reference's <img> or <video>, for the eyedropper and palette extraction. */
export const refMedia: { el: HTMLImageElement | HTMLVideoElement | null } = { el: null };

const hex2 = (v: number) => Math.round(v).toString(16).padStart(2, '0');

/** The reference's color under a screen point (a 3×3 average), as `#rrggbb`. */
export function sampleReference(x: number, y: number): string | null {
  const el = refMedia.el;
  const { iw, ih } = reference;
  if (!el || !iw || !ih) return null;
  const rect = referenceRect();
  const u = ((x - rect.x) / rect.w) * iw;
  const v = ((y - rect.y) / rect.h) * ih;
  if (u < 0 || v < 0 || u >= iw || v >= ih) return null;
  const c = document.createElement('canvas');
  c.width = 3;
  c.height = 3;
  const g = c.getContext('2d', { willReadFrequently: true });
  if (!g) return null;
  g.drawImage(el, Math.max(0, u - 1), Math.max(0, v - 1), 3, 3, 0, 0, 3, 3);
  const d = g.getImageData(0, 0, 3, 3).data;
  let r = 0, gg = 0, b = 0;
  for (let i = 0; i < d.length; i += 4) { r += d[i]; gg += d[i + 1]; b += d[i + 2]; }
  return `#${hex2(r / 9)}${hex2(gg / 9)}${hex2(b / 9)}`;
}

/** The screen as the reference covers it, at a small size: RGB bytes for palette extraction. */
export function referencePixels(w = 128, h = 72): number[] | null {
  const el = refMedia.el;
  if (!el || !reference.iw) return null;
  const c = document.createElement('canvas');
  c.width = w;
  c.height = h;
  const g = c.getContext('2d', { willReadFrequently: true });
  if (!g) return null;
  const rect = referenceRect();
  const k = w / SW;
  g.drawImage(el, rect.x * k, rect.y * k, rect.w * k, rect.h * k);
  // Only where the reference is (letterboxing would add black).
  const x0 = Math.max(0, Math.floor(rect.x * k));
  const y0 = Math.max(0, Math.floor(rect.y * k));
  const x1 = Math.min(w, Math.ceil((rect.x + rect.w) * k));
  const y1 = Math.min(h, Math.ceil((rect.y + rect.h) * k));
  if (x1 <= x0 || y1 <= y0) return null;
  const d = g.getImageData(x0, y0, x1 - x0, y1 - y0).data;
  const out: number[] = [];
  for (let i = 0; i < d.length; i += 4) out.push(d[i], d[i + 1], d[i + 2]);
  return out;
}

/** The current video frame as a still image (kept between sessions). */
export function freezeReference(): boolean {
  const el = refMedia.el;
  if (!(el instanceof HTMLVideoElement) || !reference.iw) return false;
  const c = document.createElement('canvas');
  c.width = reference.iw;
  c.height = reference.ih;
  c.getContext('2d')?.drawImage(el, 0, 0);
  const url = c.toDataURL('image/jpeg', 0.9);
  if (reference.src.startsWith('blob:')) URL.revokeObjectURL(reference.src);
  Object.assign(reference, { src: url, kind: 'image', name: `${reference.name} @ ${reference.time.toFixed(1)}s`, time: 0, duration: 0 });
  return true;
}

/** Use an image or a video file as the reference. */
export function loadReference(file: File): Promise<void> {
  return new Promise((resolve, reject) => {
    if (reference.src.startsWith('blob:')) URL.revokeObjectURL(reference.src);
    const base = { name: file.name, show: true, zoom: 1, dx: 0, dy: 0, time: 0, duration: 0, iw: 0, ih: 0 };
    if (file.type.startsWith('video/')) {
      Object.assign(reference, base, { kind: 'video', src: URL.createObjectURL(file) });
      resolve();
      return;
    }
    if (!file.type.startsWith('image/')) {
      reject(new Error(file.type || file.name));
      return;
    }
    const fr = new FileReader();
    fr.onload = () => {
      Object.assign(reference, base, { kind: 'image', src: String(fr.result) });
      resolve();
    };
    fr.onerror = () => reject(fr.error);
    fr.readAsDataURL(file);
  });
}

export function clearReference() {
  if (reference.src.startsWith('blob:')) URL.revokeObjectURL(reference.src);
  Object.assign(reference, { src: '', name: '', iw: 0, ih: 0, time: 0, duration: 0, picking: false });
}
