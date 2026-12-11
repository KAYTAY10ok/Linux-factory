// Canvas selection and arranging: boxes of widgets and floating windows,
// align / distribute / mirror / duplicate on the current selection.

import { app } from './state.svelte';
import { newWidgetId } from './modules';
import { SH, SW, align, clampBox, distribute, fitToGrid, frac, grid, matchSize, mirror, type AlignMode, type Box } from './layout.svelte';
import type { Widget } from './types';

interface Placed { x: number; y: number; w: number; h: number }

export const boxOf = (p: Placed): Box => ({ x: p.x * SW, y: p.y * SH, w: p.w * SW, h: p.h * SH });

/** Write a box (screen pixels) back as recipe fractions. */
export function setBox(p: Placed, b: Box, min = 16) {
  const c = clampBox(b, min);
  p.x = frac(c.x, SW);
  p.y = frac(c.y, SH);
  p.w = frac(c.w, SW);
  p.h = frac(c.h, SH);
}

/** Space the bar leaves on its edge, in pixels. */
export function barReserve(): number {
  const r = app.recipe;
  const b = r.bar;
  if (!b.enabled) return 0;
  if (b.style === 'frame') return b.height;
  const detached = b.style === 'floating' || b.style === 'islands';
  return b.height + b.margin + (detached ? r.appearance.windows.gaps_out : 0);
}

/** The grid's area: the screen, less the bar when the grid avoids it. */
export function gridArea(): Box {
  const area = { x: 0, y: 0, w: SW, h: SH };
  const r = app.recipe;
  if (!grid.avoidBar || !r.bar.enabled) return area;
  const res = barReserve();
  switch (r.bar.position) {
    case 'top': return { ...area, y: res, h: SH - res };
    case 'bottom': return { ...area, h: SH - res };
    case 'left': return { ...area, x: res, w: SW - res };
    case 'right': return { ...area, w: SW - res };
  }
  return area;
}

/** Ids of the selected widgets (the group, else the selected widget). */
export function selectedIds(): string[] {
  const s = app.selected;
  if (s?.kind !== 'widget') return [];
  // The group counts while it holds the selected widget (other panels select one widget alone).
  return app.group.includes(s.id) ? app.group : [s.id];
}
export function selectedWidgets(): Widget[] {
  const ids = selectedIds();
  return app.recipe.widgets.filter((w) => ids.includes(w.id));
}
/** The widget the inspector shows: the last one clicked. */
export function primaryWidget(): Widget | undefined {
  const s = app.selected;
  return s?.kind === 'widget' ? app.recipe.widgets.find((w) => w.id === s.id) : undefined;
}

export function selectOnly(id: string) {
  app.selected = { kind: 'widget', id };
  app.group = [id];
}
export function selectMany(ids: string[]) {
  app.group = ids;
  app.selected = ids.length ? { kind: 'widget', id: ids[ids.length - 1] } : null;
}
export function toggleInGroup(id: string) {
  const ids = selectedIds();
  selectMany(ids.includes(id) ? ids.filter((x) => x !== id) : [...ids, id]);
}
export function clearSelection() {
  app.selected = null;
  app.group = [];
}

function apply(fn: (boxes: Box[]) => Box[]) {
  const ws = selectedWidgets();
  if (!ws.length) return;
  const out = fn(ws.map(boxOf));
  ws.forEach((w, i) => setBox(w, out[i]));
}

export const alignSelection = (mode: AlignMode) => apply((b) => align(b, mode, gridArea()));
export const distributeSelection = (axis: 'x' | 'y') => apply((b) => distribute(b, axis));
export function matchSelection(dim: 'w' | 'h') {
  const p = primaryWidget();
  if (p) apply((b) => matchSize(b, dim, boxOf(p)));
}
export const fitSelectionToGrid = () => apply((b) => b.map((x) => fitToGrid(x, gridArea())));

/** Move the selection by pixels. */
export const nudgeSelection = (dx: number, dy: number) => apply((b) => b.map((x) => clampBox({ ...x, x: x.x + dx, y: x.y + dy })));

/** Copies of the selection, offset (or mirrored across the screen's middle). */
export function duplicateSelection(how: 'offset' | 'mirror' = 'offset') {
  const r = app.recipe;
  const ids: string[] = [];
  for (const w of selectedWidgets()) {
    const copy: Widget = JSON.parse(JSON.stringify(w));
    copy.id = newWidgetId(r, w.kind);
    const b = boxOf(w);
    setBox(copy, how === 'mirror' ? mirror(b) : { ...b, x: b.x + 24, y: b.y + 24 });
    r.widgets.push(copy);
    ids.push(copy.id);
  }
  if (ids.length) selectMany(ids);
}
/** Flip the selection's positions across the screen's vertical middle. */
export const mirrorSelection = () => apply((b) => b.map((x) => mirror(x)));

export function deleteSelection() {
  const ids = selectedIds();
  app.recipe.widgets = app.recipe.widgets.filter((w) => !ids.includes(w.id));
  clearSelection();
}

/** Stacking order: widgets later in the list are drawn on top. */
export function restack(to: 'front' | 'back') {
  const ids = selectedIds();
  const r = app.recipe;
  const sel = r.widgets.filter((w) => ids.includes(w.id));
  const rest = r.widgets.filter((w) => !ids.includes(w.id));
  r.widgets = to === 'front' ? [...rest, ...sel] : [...sel, ...rest];
}
