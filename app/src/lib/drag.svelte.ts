// Pointer-based drag and drop (works in every webview, unlike HTML5 DnD which
// conflicts with native file drops on Windows).
//
//   onpointerdown={(e) => startDrag(e, { type: 'widget-kind', payload: 'clock', label: 'Clock' })}
//   <div use:dropzone={{ accept: ['widget-kind'], onDrop: (d, e) => ... }}>

export interface DragData {
  type: string;
  payload: any;
  label: string;
}

export const drag = $state({
  active: false,
  data: null as DragData | null,
  x: 0,
  y: 0,
  over: null as HTMLElement | null,
});

interface Zone {
  accept: string[];
  onDrop: (data: DragData, pos: { x: number; y: number; el: HTMLElement }) => void;
}
const zones = new WeakMap<HTMLElement, Zone>();

function zoneAt(x: number, y: number, type: string): HTMLElement | null {
  for (const el of document.elementsFromPoint(x, y)) {
    const z = zones.get(el as HTMLElement);
    if (z && z.accept.includes(type)) return el as HTMLElement;
  }
  return null;
}

export function startDrag(e: PointerEvent, data: DragData) {
  if (e.button !== 0) return;
  const sx = e.clientX;
  const sy = e.clientY;
  let started = false;
  const move = (ev: PointerEvent) => {
    if (!started && Math.hypot(ev.clientX - sx, ev.clientY - sy) < 5) return;
    if (!started) {
      started = true;
      drag.active = true;
      drag.data = data;
      document.body.classList.add('dragging');
    }
    drag.x = ev.clientX;
    drag.y = ev.clientY;
    drag.over = zoneAt(ev.clientX, ev.clientY, data.type);
  };
  const up = (ev: PointerEvent) => {
    window.removeEventListener('pointermove', move);
    window.removeEventListener('pointerup', up);
    document.body.classList.remove('dragging');
    if (started) {
      const el = zoneAt(ev.clientX, ev.clientY, data.type);
      if (el) zones.get(el)!.onDrop(data, { x: ev.clientX, y: ev.clientY, el });
    }
    drag.active = false;
    drag.data = null;
    drag.over = null;
  };
  window.addEventListener('pointermove', move);
  window.addEventListener('pointerup', up);
}

/** Svelte action: make an element a drop target. */
export function dropzone(node: HTMLElement, zone: Zone) {
  zones.set(node, zone);
  return {
    update(z: Zone) {
      zones.set(node, z);
    },
    destroy() {
      zones.delete(node);
    },
  };
}

/** Index where an item dropped at clientX/Y lands among `[data-index]` children (horizontal or vertical lists). */
export function dropIndex(container: HTMLElement, x: number, y: number, vertical = false): number {
  const items = Array.from(container.querySelectorAll<HTMLElement>(':scope > [data-index]'));
  for (let i = 0; i < items.length; i++) {
    const r = items[i].getBoundingClientRect();
    if (vertical ? y < r.top + r.height / 2 : x < r.left + r.width / 2) return i;
  }
  return items.length;
}

/** Move/resize helper for canvas items: reports deltas in screen pixels. */
export function track(e: PointerEvent, onMove: (dx: number, dy: number, ev: PointerEvent) => void, onEnd?: (ev: PointerEvent) => void) {
  if (e.button !== 0) return;
  e.stopPropagation();
  e.preventDefault();
  const sx = e.clientX;
  const sy = e.clientY;
  const move = (ev: PointerEvent) => onMove(ev.clientX - sx, ev.clientY - sy, ev);
  const up = (ev: PointerEvent) => {
    window.removeEventListener('pointermove', move);
    window.removeEventListener('pointerup', up);
    document.body.classList.remove('dragging');
    onEnd?.(ev);
  };
  document.body.classList.add('dragging');
  window.addEventListener('pointermove', move);
  window.addEventListener('pointerup', up);
}
