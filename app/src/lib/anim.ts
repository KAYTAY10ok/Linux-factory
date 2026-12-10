// Animation curves, styles and Hyprland versions, as the engine sees them
// (crates/lf-core/src/gen/hyprland.rs), for the editor and the preview.
import type { AnimEvent, Curve, Recipe } from './types';

export type Points = [number, number, number, number];

/** Curves every generated configuration defines. */
export const BUILTIN_CURVES: Record<string, Points> = {
  lfEase: [0.25, 0.1, 0.25, 1],
  linear: [0, 0, 1, 1],
  easeOutQuint: [0.23, 1, 0.32, 1],
  easeInOutCubic: [0.65, 0.05, 0.36, 1],
  easeOutBack: [0.34, 1.56, 0.64, 1],
  easeOutExpo: [0.16, 1, 0.3, 1],
  snappy: [0.05, 0.9, 0.1, 1],
};
/** The built-in `spring` curve: mass, stiffness, damping. */
export const BUILTIN_SPRING: [number, number, number] = [1, 200, 20];

/** Each preset's main curve and base duration (Hyprland speed: 1 = 100 ms). */
export const PRESETS: Record<string, { main: Points; base: number }> = {
  smooth: { main: [0.16, 1, 0.3, 1], base: 6 },
  snappy: { main: [0.05, 0.9, 0.1, 1], base: 3 },
  bouncy: { main: [0.34, 1.56, 0.64, 1], base: 6 },
  slide: { main: [0.22, 1, 0.36, 1], base: 5 },
  fade: { main: [0.4, 0, 0.2, 1], base: 4 },
};

/** Animation leaves, grouped for the editor. */
export const LEAF_GROUPS: { fr: string; en: string; leaves: string[] }[] = [
  { fr: 'Fenêtres', en: 'Windows', leaves: ['windowsIn', 'windowsOut', 'windowsMove'] },
  { fr: 'Espaces de travail', en: 'Workspaces', leaves: ['workspaces', 'workspacesIn', 'workspacesOut', 'specialWorkspace'] },
  { fr: 'Panneaux (barre, dock…)', en: 'Panels (bar, dock…)', leaves: ['layersIn', 'layersOut', 'fadeLayersIn', 'fadeLayersOut'] },
  { fr: 'Fondus', en: 'Fades', leaves: ['fadeIn', 'fadeOut', 'fadeSwitch', 'fadeShadow', 'fadeDim'] },
  { fr: 'Bordures et zoom', en: 'Borders and zoom', leaves: ['border', 'borderangle', 'zoomFactor'] },
];

type Kind = 'window' | 'layer' | 'workspace' | 'borderangle' | 'none';
function kindOf(leaf: string): Kind {
  if (leaf.startsWith('windows')) return 'window';
  if (leaf === 'layersIn' || leaf === 'layersOut') return 'layer';
  if (leaf.startsWith('workspaces') || leaf === 'specialWorkspace') return 'workspace';
  if (leaf === 'borderangle') return 'borderangle';
  return 'none';
}

/** Ready-made styles of a leaf, for suggestions. */
export function styleSuggestions(leaf: string): string[] {
  switch (kindOf(leaf)) {
    case 'window': return ['popin 80%', 'popin 60%', 'slide', 'slide left', 'slide right', 'slide top', 'slide bottom', 'gnomed'];
    case 'layer': return ['fade', 'slide', 'slide top', 'slide bottom', 'popin 90%'];
    case 'workspace': return ['slide', 'slidevert', 'fade', 'slidefade 20%', 'slidefadevert 20%'];
    case 'borderangle': return ['loop', 'once'];
    default: return [];
  }
}

/** Whether Hyprland takes this style for this leaf (empty: the preset's). */
export function styleOk(leaf: string, style: string): boolean {
  const s = style.trim();
  if (!s) return true;
  const [head, ...rest] = s.split(/\s+/);
  const pct = rest.length === 0 || (rest.length === 1 && /^-?\d+(\.\d+)?%$/.test(rest[0]));
  const side = rest.length === 0 || (rest.length === 1 && ['top', 'bottom', 'left', 'right'].includes(rest[0]));
  switch (kindOf(leaf)) {
    case 'window': return head === 'slide' ? side : head === 'popin' ? pct : head === 'gnomed' && rest.length === 0;
    case 'layer': return head === 'slide' ? side : head === 'popin' ? pct : head === 'fade' && rest.length === 0;
    case 'workspace':
      return ['slide', 'slidevert', 'fade'].includes(head) ? rest.length === 0 : ['slidefade', 'slidefadevert'].includes(head) && pct;
    case 'borderangle': return s === 'loop' || s === 'once';
    default: return false;
  }
}

/** Every curve name a recipe can use in `events[].curve`. */
export function curveNames(r: Recipe): string[] {
  return ['lfMain', ...Object.keys(BUILTIN_CURVES), 'spring', ...r.appearance.animations.curves.map((c) => c.name).filter(Boolean)];
}

/** Position over time of a spring released from 0 towards 1, sampled until it settles. */
export function springSamples(mass: number, stiffness: number, damping: number, n = 48): { values: number[]; seconds: number } {
  const m = Math.max(0.01, mass), k = Math.max(1, stiffness), c = Math.max(0.1, damping);
  const dt = 1 / 600;
  let x = 0, v = 0, t = 0, settled = 0;
  const trace: number[] = [0];
  while (t < 5) {
    const a = (-k * (x - 1) - c * v) / m;
    v += a * dt;
    x += v * dt;
    t += dt;
    trace.push(x);
    if (Math.abs(x - 1) < 0.002 && Math.abs(v) < 0.02) {
      if (++settled > 30) break;
    } else settled = 0;
  }
  const values = Array.from({ length: n + 1 }, (_, i) => trace[Math.round((i / n) * (trace.length - 1))]);
  values[n] = 1;
  return { values, seconds: t };
}

/** A CSS easing for a curve: `cubic-bezier()` or, for a spring, `linear()`. */
export function cssEasing(curve: { kind?: string; points: Points; mass?: number; stiffness?: number; damping?: number }): string {
  if (curve.kind === 'spring') {
    const { values } = springSamples(curve.mass ?? 1, curve.stiffness ?? 200, curve.damping ?? 20);
    return `linear(${values.map((v) => +v.toFixed(4)).join(', ')})`;
  }
  const [a, b, c, d] = curve.points;
  return `cubic-bezier(${a}, ${b}, ${c}, ${d})`;
}

/** The curve a name stands for in a recipe (falls back to the preset's). */
export function resolveCurve(r: Recipe, name: string): { kind: string; points: Points; mass?: number; stiffness?: number; damping?: number } {
  const an = r.appearance.animations;
  const main = (PRESETS[an.preset] ?? PRESETS.smooth).main;
  const own = an.curves.find((c: Curve) => c.name === name);
  if (own) return own;
  if (name === 'spring') return { kind: 'spring', points: BUILTIN_CURVES.easeOutBack, mass: BUILTIN_SPRING[0], stiffness: BUILTIN_SPRING[1], damping: BUILTIN_SPRING[2] };
  if (BUILTIN_CURVES[name]) return { kind: 'bezier', points: BUILTIN_CURVES[name] };
  return { kind: 'bezier', points: main };
}

/** How the preview plays a leaf: duration (s), easing and style, with the recipe's own events applied. */
export function leafAnim(r: Recipe, leaf: string): { on: boolean; seconds: number; easing: string; style: string } {
  const an = r.appearance.animations;
  const preset = PRESETS[an.preset];
  if (!an.enabled || !preset) return { on: false, seconds: 0, easing: 'linear', style: '' };
  const speed = Math.max(0.1, an.speed);
  const winStyle = an.preset === 'fade' || an.window === 'fade' ? '' : an.preset === 'slide' || an.window === 'slide' ? 'slide' : an.window === 'gnomed' ? 'gnomed' : 'popin 80%';
  const wsStyle: Record<string, string> = { slide: 'slide', slidevert: 'slidevert', fade: 'fade', slidefade: 'slidefade 20%', slidefadevert: 'slidefadevert 20%' };
  const base: Record<string, [number, string, string]> = {
    windowsIn: [preset.base, 'lfMain', winStyle],
    windowsOut: [preset.base * 0.8, 'lfEase', winStyle],
    workspaces: [preset.base, 'lfMain', wsStyle[an.workspace] ?? 'slide'],
    layersIn: [preset.base * 0.8, 'lfMain', an.layers === 'popin' ? 'popin 90%' : an.layers],
  };
  let [ds, curve, style] = base[leaf] ?? base.windowsIn;
  let seconds = ds / 10 / speed;
  const ev = [...an.events].reverse().find((e: AnimEvent) => e.leaf === leaf);
  if (ev) {
    if (!ev.enabled) return { on: false, seconds: 0, easing: 'linear', style: '' };
    seconds = ev.duration_ms / 1000;
    if (ev.curve.trim()) curve = ev.curve.trim();
    if (ev.style.trim() && styleOk(leaf, ev.style)) style = ev.style.trim();
  }
  return { on: true, seconds, easing: cssEasing(resolveCurve(r, curve)), style };
}

/** The Hyprland minor version a distribution release installs, when known. */
export function hyprMinor(distro: string, release: string): number | null {
  if (distro === 'arch' || distro === 'fedora') return 57;
  if (distro === 'debian') return release === 'trixie' ? 55 : release === 'sid' ? 57 : null;
  if (distro === 'ubuntu') return release === 'resolute' ? 53 : null;
  return null;
}

/** Blur styles that move by themselves. */
export const ANIMATED_BLUR = ['aurora', 'drops', 'water', 'heat_shimmer', 'fluid_jar', 'haze', 'ripple'];

/** A CSS background that suggests a blur style, in the palette's colors. */
export function blurSwatch(style: string, p: { accent: string; accent2: string; surface: string }): string {
  const a1 = p.accent, a2 = p.accent2, bg = p.surface;
  switch (style) {
    case 'frost': return `radial-gradient(circle at 30% 30%, rgba(255,255,255,.35), transparent 40%), repeating-radial-gradient(circle at 70% 60%, rgba(255,255,255,.12) 0 1px, transparent 1px 3px), ${bg}`;
    case 'prism': return `conic-gradient(from 40deg, ${a1}, #f472b6, #facc15, #34d399, ${a2}, ${a1})`;
    case 'acrylic': return `linear-gradient(135deg, ${a1}55, ${a2}33), repeating-linear-gradient(45deg, rgba(255,255,255,.05) 0 2px, transparent 2px 4px), ${bg}`;
    case 'aurora': return `linear-gradient(120deg, ${a1}, ${a2}, #34d399, ${a1})`;
    case 'haze': return `radial-gradient(circle at 30% 40%, #f0abfc88, transparent 50%), radial-gradient(circle at 70% 60%, #7dd3fc88, transparent 50%), ${bg}`;
    case 'ripple': return `repeating-radial-gradient(circle at 50% 50%, ${a2}55 0 2px, transparent 2px 7px), ${bg}`;
    case 'drops': return `radial-gradient(circle at 25% 30%, ${a2}aa 0 3px, transparent 4px), radial-gradient(circle at 70% 65%, ${a1}aa 0 4px, transparent 5px), radial-gradient(circle at 55% 25%, #ffffff66 0 2px, transparent 3px), ${bg}`;
    case 'water': return `repeating-linear-gradient(170deg, ${a2}44 0 3px, transparent 3px 8px), linear-gradient(${a1}44, ${a2}44), ${bg}`;
    case 'heat_shimmer': return `repeating-linear-gradient(90deg, rgba(255,255,255,.06) 0 2px, transparent 2px 5px), linear-gradient(${bg}, #f9731655)`;
    case 'fluid_jar': return `radial-gradient(circle at 30% 70%, ${a1}cc, transparent 40%), radial-gradient(circle at 70% 30%, ${a2}cc, transparent 45%), ${bg}`;
    default: return `linear-gradient(135deg, ${a1}44, ${a2}33), ${bg}`;
  }
}

/** CSS classes and variables that play a Hyprland style in the preview. */
export function styleCss(style: string): { cls: string; vars: string } {
  const [head = '', arg = ''] = style.trim().split(/\s+/);
  const pct = arg.endsWith('%') ? parseFloat(arg) / 100 : NaN;
  switch (head) {
    case 'popin': return { cls: 'popin', vars: `--pop:${Number.isNaN(pct) ? 0.8 : pct}` };
    case 'slide': {
      const d: Record<string, string> = { top: '0px, -60px', bottom: '0px, 60px', left: '-60px, 0px', right: '60px, 0px' };
      return { cls: 'slide', vars: `--from:${d[arg] ?? '0px, 60px'}` };
    }
    case 'gnomed': return { cls: 'gnomed', vars: '' };
    case 'slidevert': case 'fade': return { cls: head, vars: '' };
    case 'slidefade': case 'slidefadevert': return { cls: head, vars: `--part:${Number.isNaN(pct) ? 0.2 : pct}` };
    case '': return { cls: 'fade', vars: '' };
    default: return { cls: head, vars: '' };
  }
}
