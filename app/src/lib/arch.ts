// Shared vocabulary of the architecture views (diagram, 3D stack, list): layer colours,
// zones, icons, and the per-node state they all show (issues, risk, changed values).
import { app, issues } from './state.svelte';
import { LOW_ZONES, atLeast, knobValue, riskOf } from './knobs';
import type { Knob, RiskLevel, StackLayer, StackNode } from './types';

/** One colour per layer. As in the classic diagrams, applications are red, the kernel
 *  blue and the hardware green; the layers in between take Linear's decoration colours. */
export const LAYER_COLOR: Record<string, string> = {
  apps: '#eb5757', session: '#bb87fc', users: '#f2994a', services: '#f2c94c',
  kernel: '#4ea7fc', boot: '#00b2bf', storage: '#8f98ec', hardware: '#4cb782',
};
export const layerColor = (id: string) => LAYER_COLOR[id] ?? 'var(--accent)';

export const ZONE: Record<string, { fr: string; en: string; dfr: string; den: string }> = {
  user: { fr: 'Espace utilisateur', en: 'User space', dfr: 'Programmes et services : une erreur se voit et se corrige facilement.', den: 'Programs and services: mistakes show up and are easy to fix.' },
  kernel: { fr: 'Espace noyau', en: 'Kernel space', dfr: 'Le noyau Linux gère processeurs, mémoire, pilotes et réseau pour tout le reste.', den: 'The Linux kernel runs processors, memory, drivers and network for everything else.' },
  boot: { fr: 'Chaîne de démarrage', en: 'Boot chain', dfr: 'Micrologiciel → chargeur → initramfs → noyau. Si un maillon casse, rien ne démarre.', den: 'Firmware → bootloader → initramfs → kernel. If one link breaks, nothing boots.' },
  storage: { fr: 'Disque', en: 'Disk', dfr: 'Partitions et système de fichiers : difficiles à changer après l’installation.', den: 'Partitions and file system: hard to change after installing.' },
  hardware: { fr: 'Matériel', en: 'Hardware', dfr: 'Ce que l’image sait piloter : processeur, graphique, micrologiciels.', den: 'What the image can drive: processor, graphics, firmware.' },
};

export const ICON: Record<string, string> = {
  packs: 'apps', sources: 'package', terminal: 'terminal', startup: 'windows', 'display-manager': 'lock', compositor: 'desktop',
  bar: 'bar', 'shell-widgets': 'widgets', notifications: 'bell', lock: 'lock', look: 'palette', users: 'user', privilege: 'key',
  locale: 'globe', 'security-profile': 'shield', init: 'gear', network: 'network', dns: 'globe', firewall: 'shield', audio: 'volume',
  time: 'clock', journal: 'files', oomd: 'memory', kernel: 'kernel', sched: 'gauge', memory: 'memory', netstack: 'network',
  modules: 'chip', sysctl: 'sliders', lsm: 'shield', uefi: 'firmware', bootloader: 'power', initramfs: 'package', cmdline: 'terminal',
  splash: 'image', disk: 'disk', filesystem: 'folder', encryption: 'lock', swap: 'memory', snapshots: 'refresh', cpu: 'cpu', gpu: 'chip',
  firmware: 'firmware',
};
export const nodeIcon = (id: string) => ICON[id] ?? 'gear';

/** Problems (errors and warnings) reported on the recipe keys of a node. */
export const nodeIssues = (n: StackNode) =>
  issues().filter((i) => i.level !== 'info' && n.keys.some((k) => i.path === k || i.path.startsWith(k + '.') || i.path.startsWith(k)));
export const isLow = (l?: StackLayer) => !!l && LOW_ZONES.includes(l.zone);
export const changed = (k: Knob) => knobValue(k) !== k.default;
export const nodeChanged = (n: StackNode) => n.knobs.some(changed);
/** Highest risk among the values currently set on a node. */
export const nodeSetRisk = (n: StackNode): RiskLevel =>
  n.knobs.reduce<RiskLevel>((m, k) => { const l = riskOf(k, knobValue(k)).level; return atLeast(l, m) ? l : m; }, 'safe');

export type ArchView = 'diagram' | 'iso' | 'list';
export function setArchView(v: ArchView) {
  app.archView = v;
  localStorage.setItem('lf.archView', v);
}
