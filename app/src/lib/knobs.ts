// Quick options of the architecture components: read and write them in the recipe.
// The engine (lf-core `knobs`) describes them; values are read here from the live
// recipe so controls react at once, before the next preview.
import { app, tr } from './state.svelte';
import type { Knob, KnobChoice, RiskLevel } from './types';

export const RISK_ORDER: RiskLevel[] = ['safe', 'low', 'medium', 'high', 'critical'];
export const RISK: Record<RiskLevel, { fr: string; en: string; color: string }> = {
  safe: { fr: 'sans risque', en: 'safe', color: '#6ee7b7' },
  low: { fr: 'risque faible', en: 'low risk', color: '#93c5fd' },
  medium: { fr: 'risque modéré', en: 'medium risk', color: '#e8b64c' },
  high: { fr: 'risque élevé', en: 'high risk', color: '#f59e6b' },
  critical: { fr: 'risque critique', en: 'critical risk', color: '#f2637e' },
};
export const riskLabel = (l: RiskLevel) => tr(RISK[l].fr, RISK[l].en);
export const atLeast = (l: RiskLevel, min: RiskLevel) => RISK_ORDER.indexOf(l) >= RISK_ORDER.indexOf(min);

/** Zones under the system-call boundary: a mistake there can stop the image from booting. */
export const LOW_ZONES = ['kernel', 'boot', 'storage', 'hardware'];

function walk(path: string): [any, string] | null {
  const parts = path.split('.');
  let o: any = app.recipe;
  for (const p of parts.slice(0, -1)) {
    if (o == null || typeof o !== 'object') return null;
    o = o[p];
  }
  return o == null ? null : [o, parts[parts.length - 1]];
}

/** Kernel parameter value: '' when absent, 'on' for a bare flag (last one wins). */
export function cmdlineValue(cmdline: string[], param: string): string {
  for (let i = cmdline.length - 1; i >= 0; i--) {
    const t = cmdline[i];
    if (t === param) return 'on';
    if (t.startsWith(param + '=')) return t.slice(param.length + 1);
  }
  return '';
}

/** Current value of a knob, from the recipe being edited. */
export function knobValue(k: Knob): string {
  const sys = app.recipe.system;
  switch (k.kind) {
    case 'cmdline':
      return cmdlineValue(sys.kernel.cmdline, k.target);
    case 'sysctl':
      return sys.kernel.sysctl[k.target] ?? '';
    case 'member': {
      const w = walk(k.target);
      const list = w ? w[0][w[1]] : [];
      return String(Array.isArray(list) && list.includes(k.item));
    }
    default: {
      const w = walk(k.target);
      const v = w ? w[0][w[1]] : undefined;
      return v === undefined || v === null ? '' : String(v);
    }
  }
}

/** Write a knob value into the recipe (the terminal echoes the matching `lf set`). */
export function setKnob(k: Knob, v: string) {
  const sys = app.recipe.system;
  switch (k.kind) {
    case 'cmdline': {
      const list = sys.kernel.cmdline.filter((t) => t !== k.target && !t.startsWith(k.target + '='));
      if (v === 'on') list.push(k.target);
      else if (v) list.push(`${k.target}=${v}`);
      sys.kernel.cmdline = list;
      break;
    }
    case 'sysctl': {
      const m = { ...sys.kernel.sysctl };
      if (v) m[k.target] = v;
      else delete m[k.target];
      sys.kernel.sysctl = m;
      break;
    }
    case 'member': {
      const w = walk(k.target);
      if (!w) return;
      const list: string[] = w[0][w[1]] ?? [];
      const on = v === 'true';
      if (on && !list.includes(k.item!)) w[0][w[1]] = [...list, k.item];
      if (!on && list.includes(k.item!)) w[0][w[1]] = list.filter((x) => x !== k.item);
      break;
    }
    default: {
      const w = walk(k.target);
      if (!w) return;
      w[0][w[1]] = k.ty === 'bool' ? v === 'true' : k.ty === 'number' ? Math.max(k.min, Math.min(k.max || Infinity, Number(v) || 0)) : v;
    }
  }
}

/** Risk of setting `v`, and why (the choice's own reason first). */
export function riskOf(k: Knob, v: string): { level: RiskLevel; why: string; choice?: KnobChoice } {
  const c = k.choices.find((x) => x.value === v);
  const i18n = (t: { fr: string; en: string }) => (app.lang === 'fr' ? t.fr : t.en);
  if (c) return { level: c.risk, why: i18n(c.why.fr ? c.why : k.why), choice: c };
  if (v === k.default) return { level: 'safe', why: '' };
  return { level: k.risk, why: i18n(k.why) };
}

/** Text of the `lf set` that does the same, for the confirmation dialog. */
export function knobCommand(k: Knob, v: string): string {
  switch (k.kind) {
    case 'cmdline':
      return v ? `lf set system.kernel.cmdline+=${v === 'on' ? k.target : `${k.target}=${v}`}` : `lf set system.kernel.cmdline-=${k.target}`;
    case 'sysctl':
      return v ? `lf set system.kernel.sysctl.${k.target}=${v}` : `lf set system.kernel.sysctl-=${k.target}`;
    case 'member':
      return `lf set ${k.target}${v === 'true' ? '+=' : '-='}${k.item}`;
    default:
      return `lf set ${k.target}=${v}`;
  }
}
