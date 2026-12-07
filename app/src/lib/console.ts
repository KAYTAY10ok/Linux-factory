// The editor's terminal: runs `lf` commands against the open recipe, through the
// same engine API as the command line (`get`, `set`, `stack`…). Every change made
// with the mouse is echoed here as the equivalent `lf set` line.

import { call } from './api';
import {
  app, applyTheme, diffAssignments, i18n, openTab, print, runVm, saveRecipe, startBuild, toast, tr,
} from './state.svelte';
import type { Recipe, UsbDevice } from './types';

const clone = <T>(v: T): T => JSON.parse(JSON.stringify(v));

export const COMMANDS: { name: string; args: string; fr: string; en: string }[] = [
  { name: 'help', args: '', fr: 'cette aide', en: 'this help' },
  { name: 'get', args: '[clé]', fr: 'lire une valeur (ex. get system.network)', en: 'read a value (e.g. get system.network)' },
  { name: 'set', args: 'clé=valeur …', fr: 'modifier (=, += ajoute, -= retire)', en: 'change (=, += appends, -= removes)' },
  { name: 'stack', args: '[-v]', fr: 'architecture du système, couche par couche', en: 'system architecture, layer by layer' },
  { name: 'validate', args: '', fr: 'vérifier la recette', en: 'check the recipe' },
  { name: 'packages', args: '', fr: 'paquets résolus pour la distribution', en: 'packages resolved for the distribution' },
  { name: 'files', args: '[filtre]', fr: 'fichiers générés', en: 'generated files' },
  { name: 'cat', args: '<fichier>', fr: 'afficher un fichier généré', en: 'print a generated file' },
  { name: 'open', args: '<fichier>', fr: 'ouvrir un fichier généré dans un onglet', en: 'open a generated file in a tab' },
  { name: 'theme', args: '<id>', fr: 'appliquer un thème', en: 'apply a theme' },
  { name: 'list', args: 'distros|themes|packs|apps|options', fr: 'catalogue', en: 'catalog' },
  { name: 'build', args: '', fr: 'construire l’image', en: 'build the image' },
  { name: 'run', args: '', fr: 'démarrer la VM (ou l’ISO)', en: 'start the VM (or the ISO)' },
  { name: 'usb', args: '[list]', fr: 'clés USB : liste, ou fenêtre d’écriture', en: 'USB sticks: list, or the write dialog' },
  { name: 'install', args: '[list]', fr: 'installer sur un autre disque de ce PC : disques, ou fenêtre d’installation', en: 'install on another disk of this PC: disks, or the install dialog' },
  { name: 'save', args: '', fr: 'enregistrer la recette', en: 'save the recipe' },
  { name: 'clear', args: '', fr: 'vider le terminal', en: 'clear the terminal' },
];

/** Split a command line, honoring '…' and "…". */
export function words(line: string): string[] {
  const out: string[] = [];
  let cur = '';
  let q: string | null = null;
  let any = false;
  for (const c of line) {
    if (q) {
      if (c === q) q = null;
      else cur += c;
    } else if (c === '"' || c === "'") {
      q = c;
      any = true;
    } else if (/\s/.test(c)) {
      if (cur || any) out.push(cur);
      cur = '';
      any = false;
    } else cur += c;
  }
  if (cur || any) out.push(cur);
  return out;
}

const pretty = (p: string) => p.replace(/^mkosi\.extra\/etc\/skel\//, '~/').replace(/^mkosi\.extra\//, '/');
function findFile(q: string) {
  const files = app.preview?.files ?? [];
  return files.find((f) => f.path === q || pretty(f.path) === q) ?? files.find((f) => f.path.endsWith(q) || pretty(f.path).endsWith(q));
}

/** When the console itself changes the recipe, the GUI echo stays quiet. */
let applying = false;

async function setRecipe(assignments: string[]) {
  const r = await call<Recipe>('set', { recipe: clone(app.recipe), assignments, lang: app.lang });
  applying = true;
  app.recipe = r;
  for (const a of assignments) print(`✓ ${a}`, 'ok');
}

function printStack(verbose: boolean) {
  const s = app.preview?.stack;
  if (!s) return print(tr('Aperçu en cours de calcul…', 'Preview is being computed…'), 'err');
  print(`${s.name} — ${s.distro} ${s.release} · ${s.arch}`);
  for (const l of s.layers) {
    print(`▌${i18n(l.title).toUpperCase()}`);
    for (const n of l.nodes) {
      print(`  ${n.off ? '○' : '●'} ${i18n(n.title).padEnd(22)} ${n.value}   ${i18n(n.detail)}`);
      if (verbose) {
        if (n.packages.length) print(`      pkg  ${n.packages.join(' ')}`);
        if (n.units.length) print(`      unit ${n.units.join(' ')}`);
        if (n.files.length) print(`      file ${n.files.map(pretty).join(' ')}`);
      }
    }
  }
  const t = s.totals;
  print(`${t.packages} ${tr('paquets', 'packages')} · ${t.first_boot} ${tr('au 1er démarrage', 'at first boot')} · ${t.units} units · ${t.files} ${tr('fichiers', 'files')}`);
}

export async function exec(line: string) {
  const trimmed = line.trim();
  if (!trimmed) return;
  print(trimmed, 'in');
  let w = words(trimmed);
  if (w[0] === 'lf') w = w.slice(1);
  const [cmd, ...args] = w;
  try {
    switch (cmd) {
      case undefined:
      case 'help':
        print(tr('Commandes (le préfixe « lf » est facultatif) :', 'Commands (the “lf” prefix is optional):'));
        for (const c of COMMANDS) print(`  ${(c.name + ' ' + c.args).padEnd(38)} ${tr(c.fr, c.en)}`);
        print(tr('Ex. : set system.kernel.cmdline+=nowatchdog   set disk.swap=file   get system', 'E.g.: set system.kernel.cmdline+=nowatchdog   set disk.swap=file   get system'));
        break;
      case 'clear':
        app.console = [];
        break;
      case 'get': {
        const v = await call('get', { recipe: clone(app.recipe), key: args[0] ?? '', lang: app.lang });
        print(typeof v === 'string' ? v : JSON.stringify(v, null, 2));
        break;
      }
      case 'set':
        if (!args.length) throw new Error(tr('usage : set clé=valeur …', 'usage: set key=value …'));
        await setRecipe(args);
        break;
      case 'stack':
        printStack(args.includes('-v') || args.includes('--verbose'));
        break;
      case 'validate':
      case 'check': {
        const list = app.preview?.issues ?? [];
        if (!list.length) print(tr('✓ Aucun problème.', '✓ No issue.'), 'ok');
        for (const i of list) print(`${i.level === 'error' ? '✖' : i.level === 'warning' ? '⚠' : 'ℹ'} ${i.path}: ${app.lang === 'fr' ? i.fr : i.en}`, i.level === 'error' ? 'err' : 'out');
        break;
      }
      case 'packages': {
        const r = app.preview?.resolved;
        if (!r) break;
        const groups: [string, string[]][] = [
          [tr('natifs', 'native'), r.native ?? []], ['backports', r.backports ?? []], ['flatpak', r.flatpak ?? []],
          ['pipx', r.pipx ?? []], ['aur', r.aur ?? []], ['scripts', r.scripts ?? []],
          ['copr', Object.entries(r.copr ?? {}).flatMap(([repo, p]) => (p as string[]).map((x) => `${repo}/${x}`))],
        ];
        for (const [name, list] of groups) if (list.length) print(`${name} (${list.length}): ${list.join(' ')}`);
        if (r.unavailable?.length) print(`${tr('indisponibles', 'unavailable')}: ${r.unavailable.join(' ')}`, 'err');
        break;
      }
      case 'files':
        for (const f of app.preview?.files ?? []) if (!args[0] || f.path.includes(args[0])) print(`${f.mode.toString(8).padStart(4, '0')}  ${String(f.size).padStart(6)}  ${pretty(f.path)}`);
        break;
      case 'cat': {
        const f = findFile(args[0] ?? '');
        if (!f) throw new Error(tr('fichier introuvable', 'file not found'));
        print(f.text ?? `(${tr('binaire', 'binary')}, ${f.size} o)`);
        break;
      }
      case 'open': {
        const f = findFile(args[0] ?? '');
        if (!f) throw new Error(tr('fichier introuvable', 'file not found'));
        openTab('file', f.path);
        break;
      }
      case 'theme':
        if (!args[0]) {
          for (const t of app.catalog?.themes ?? []) print(`  ${t.theme.id.padEnd(14)} ${i18n(t.theme.name)}`);
          break;
        }
        if (!app.catalog?.themes.some((t) => t.theme.id === args[0])) throw new Error(tr('thème inconnu', 'unknown theme'));
        applying = true;
        await applyTheme(args[0]);
        print(`✓ theme ${args[0]}`, 'ok');
        break;
      case 'list': {
        const c = app.catalog!;
        const what = args[0] ?? 'distros';
        if (what === 'distros') for (const [id, d] of Object.entries(c.distros)) print(`  ${id.padEnd(8)} ${d.name.padEnd(14)} ${d.releases.map((x) => x.id).join(', ')}`);
        else if (what === 'themes') for (const t of c.themes) print(`  ${t.theme.id.padEnd(14)} ${i18n(t.theme.name)}`);
        else if (what === 'packs') for (const [id, p] of Object.entries(c.packs)) print(`  ${id.padEnd(14)} ${i18n(p.name)} (${p.apps.length})`);
        else if (what === 'apps') for (const [id, a] of Object.entries(c.apps)) { if (!a.hidden) print(`  ${id.padEnd(22)} ${a.name}`); }
        else if (what === 'options') for (const [k, v] of Object.entries(app.enums)) print(`  ${k.padEnd(16)} ${v.join(' | ')}`);
        else throw new Error('list distros|themes|packs|apps|options');
        break;
      }
      case 'build':
        await startBuild();
        break;
      case 'run':
        if (!app.build?.artifact) throw new Error(tr('aucune image construite', 'no image built yet'));
        await runVm();
        break;
      case 'save':
        await saveRecipe();
        break;
      case 'usb':
      case 'install': {
        if (args[0] !== 'list') {
          app.dialog = cmd === 'install' ? 'install' : 'usb';
          break;
        }
        const r = await call<{ devices: UsbDevice[]; error?: string }>('usb_devices', { purpose: cmd === 'install' ? 'install' : 'stick' });
        if (r.error) throw new Error(r.error);
        if (!r.devices.length) print(tr('aucun disque trouvé', 'no disk found'));
        for (const d of r.devices) {
          const why = d.refused ? `  — ${i18n(d.refused)}` : '';
          print(`${d.refused ? '○' : '●'} ${d.path.padEnd(14)} ${(d.size / 1e9).toFixed(1).padStart(6)} GB  ${(d.bus || '?').padEnd(5)} ${d.model}${why}`);
        }
        print(cmd === 'install'
          ? tr('● utilisable · ○ refusé. Installer : install (ouvre la fenêtre)', '● usable · ○ refused. Install: install (opens the dialog)')
          : tr('● utilisable · ○ refusé. Écrire : usb (ouvre la fenêtre)', '● usable · ○ refused. Write: usb (opens the dialog)'));
        break;
      }
      default:
        throw new Error(`${tr('commande inconnue', 'unknown command')} « ${cmd} » — help`);
    }
  } catch (e) {
    print(String(e instanceof Error ? e.message : e).replace(/^Error: /, ''), 'err');
  }
}

/** Value at a dotted path of the open recipe (for completion). */
export function valueAt(path: string): any {
  let v: any = app.recipe;
  for (const k of path.split('.')) v = v?.[k];
  return v;
}

/** Completion: commands, then dotted recipe keys after get/set. */
export function complete(line: string): string[] {
  const w = words(line);
  const trailing = /\s$/.test(line);
  const lfPrefix = w[0] === 'lf';
  const parts = lfPrefix ? w.slice(1) : w;
  if (parts.length === 0 || (parts.length === 1 && !trailing)) {
    const p = parts[0] ?? '';
    return COMMANDS.map((c) => c.name).filter((n) => n.startsWith(p));
  }
  if (!['get', 'set'].includes(parts[0])) return [];
  const cur = trailing ? '' : parts[parts.length - 1];
  if (/[+-]?=/.test(cur)) return [];
  const dot = cur.lastIndexOf('.');
  const base = dot < 0 ? '' : cur.slice(0, dot);
  const leaf = cur.slice(dot + 1);
  let v: any = app.recipe;
  for (const k of base ? base.split('.') : []) v = v?.[k];
  if (!v || typeof v !== 'object') return [];
  return Object.keys(v).filter((k) => k.startsWith(leaf)).map((k) => (base ? `${base}.${k}` : k));
}

// ---------------------------------------------------------- GUI echo

let base = '';
let timer: ReturnType<typeof setTimeout> | undefined;

/** Called on every recipe change: prints the equivalent `lf set` lines (coalesced). */
export function echo(json: string) {
  if (!base) {
    base = json;
    return;
  }
  if (applying) {
    applying = false;
    base = json;
    return;
  }
  if (timer) return;
  timer = setTimeout(() => {
    timer = undefined;
    const now = JSON.stringify(app.recipe);
    const diff = diffAssignments(JSON.parse(base), JSON.parse(now));
    base = now;
    if (!diff.length) return;
    const shown = diff.slice(0, 6);
    print(`lf set ${shown.join(' ')}${diff.length > 6 ? ` … (+${diff.length - 6})` : ''}`, 'gui');
  }, 600);
}

/** Recipe replaced wholesale (open, new, undo): resync without echoing. */
export function resyncEcho() {
  base = JSON.stringify(app.recipe);
}

export function copyLine(text: string) {
  navigator.clipboard?.writeText(text).then(() => toast(tr('Copié', 'Copied'), 'ok', 1200));
}
