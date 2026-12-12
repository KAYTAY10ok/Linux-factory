// Bar modules and widget kinds: labels, icons, editing helpers.

import type { Recipe, WidgetSchema } from './types';

export const MODULES: Record<string, { icon: string; fr: string; en: string }> = {
  launcher: { icon: 'launcher', fr: 'Lanceur', en: 'Launcher' },
  workspaces: { icon: 'layout', fr: 'Espaces de travail', en: 'Workspaces' },
  'window-title': { icon: 'window_title', fr: 'Titre de fenêtre', en: 'Window title' },
  media: { icon: 'music', fr: 'Musique', en: 'Media' },
  clock: { icon: 'clock', fr: 'Horloge', en: 'Clock' },
  date: { icon: 'calendar', fr: 'Date', en: 'Date' },
  weather: { icon: 'sun', fr: 'Météo', en: 'Weather' },
  cpu: { icon: 'cpu', fr: 'Processeur', en: 'CPU' },
  memory: { icon: 'memory', fr: 'Mémoire', en: 'Memory' },
  temperature: { icon: 'temp', fr: 'Température', en: 'Temperature' },
  disk: { icon: 'disk2', fr: 'Disque', en: 'Disk' },
  network: { icon: 'wifi', fr: 'Réseau', en: 'Network' },
  bluetooth: { icon: 'bluetooth', fr: 'Bluetooth', en: 'Bluetooth' },
  volume: { icon: 'volume', fr: 'Volume', en: 'Volume' },
  battery: { icon: 'battery', fr: 'Batterie', en: 'Battery' },
  backlight: { icon: 'brightness', fr: 'Luminosité', en: 'Brightness' },
  tray: { icon: 'tray', fr: 'Zone de notification', en: 'System tray' },
  notifications: { icon: 'bell', fr: 'Notifications', en: 'Notifications' },
  'keyboard-layout': { icon: 'keyboard', fr: 'Clavier', en: 'Keyboard' },
  'idle-inhibitor': { icon: 'idle', fr: 'Anti-veille', en: 'Idle inhibitor' },
  power: { icon: 'power', fr: 'Alimentation', en: 'Power menu' },
};

export const WIDGETS: Record<string, { icon: string; fr: string; en: string; w: number; h: number }> = {
  clock: { icon: 'clock', fr: 'Horloge', en: 'Clock', w: 0.14, h: 0.15 },
  weather: { icon: 'cloud', fr: 'Météo', en: 'Weather', w: 0.16, h: 0.15 },
  music: { icon: 'music', fr: 'Musique', en: 'Music', w: 0.2, h: 0.14 },
  sysmon: { icon: 'gauge', fr: 'Moniteur système', en: 'System monitor', w: 0.16, h: 0.2 },
  calendar: { icon: 'calendar', fr: 'Calendrier', en: 'Calendar', w: 0.15, h: 0.25 },
  visualizer: { icon: 'wave', fr: 'Visualiseur audio', en: 'Audio visualizer', w: 0.25, h: 0.12 },
  notes: { icon: 'note', fr: 'Notes', en: 'Notes', w: 0.15, h: 0.18 },
  quote: { icon: 'quote', fr: 'Citation', en: 'Quote', w: 0.22, h: 0.1 },
  image: { icon: 'image', fr: 'Image', en: 'Image', w: 0.14, h: 0.2 },
  launcher: { icon: 'launcher', fr: 'Lanceur', en: 'Launcher', w: 0.16, h: 0.2 },
  battery: { icon: 'battery', fr: 'Batterie', en: 'Battery', w: 0.1, h: 0.16 },
  sysinfo: { icon: 'chip', fr: 'Infos système', en: 'System info', w: 0.2, h: 0.18 },
  workspaces: { icon: 'layout', fr: 'Bureaux virtuels', en: 'Workspaces', w: 0.18, h: 0.07 },
  profile: { icon: 'user', fr: 'Profil', en: 'Profile', w: 0.2, h: 0.12 },
  activity: { icon: 'grid', fr: 'Activité', en: 'Activity', w: 0.24, h: 0.16 },
};

/** A widget's setting: its value in the recipe, else its default. */
export function widgetOpt(w: { kind: string; options: Record<string, string> }, key: string, schema: WidgetSchema): string {
  const v = w.options?.[key];
  if (v !== undefined) return v.trim();
  const spec = schema.kinds[w.kind]?.options.find((o) => o.key === key) ?? schema.common.find((o) => o.key === key);
  return spec?.default ?? '';
}

export type Zone = 'left' | 'center' | 'right';

/** Move (or insert) a module into a bar zone at `index`. */
export function placeModule(bar: Recipe['bar'], module: string, to: Zone, index: number, from?: { zone: Zone; index: number }) {
  if (from) {
    bar[from.zone].splice(from.index, 1);
    if (from.zone === to && from.index < index) index--;
  } else {
    // A module appears once in the bar.
    for (const z of ['left', 'center', 'right'] as Zone[]) {
      const i = bar[z].indexOf(module);
      if (i >= 0) {
        bar[z].splice(i, 1);
        if (z === to && i < index) index--;
      }
    }
  }
  bar[to].splice(Math.max(0, Math.min(index, bar[to].length)), 0, module);
}

export function newWidgetId(r: Recipe, kind: string): string {
  let n = 1;
  while (r.widgets.some((w) => w.id === `${kind}-${n}`)) n++;
  return `${kind}-${n}`;
}

export const clamp = (v: number, lo: number, hi: number) => Math.min(hi, Math.max(lo, v));
export const round3 = (v: number) => Math.round(v * 1000) / 1000;
