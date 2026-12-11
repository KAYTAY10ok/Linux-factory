// Global editor state (Svelte 5 runes) and actions.

import { call, pickFile, isTauri } from './api';
import type { BuildState, Catalog, I18n, Issue, Lang, Palette, Preview, Recipe, Selection, Theme, WidgetSchema } from './types';

interface Toast { id: number; text: string; kind: 'info' | 'ok' | 'error' }
export type SideView = 'explorer' | 'layers' | 'library' | 'files' | 'software';
export type BottomTab = '' | 'problems' | 'output' | 'terminal';
export interface Tab { id: string; kind: 'architecture' | 'desktop' | 'recipe' | 'file'; path?: string }
export interface ConsoleLine { kind: 'in' | 'out' | 'err' | 'gui' | 'ok'; text: string }

const savedLayout = (() => {
  try {
    return JSON.parse(localStorage.getItem('lf.layout') ?? '{}');
  } catch {
    return {};
  }
})();

export const app = $state({
  ready: false,
  error: '' as string,
  lang: (localStorage.getItem('lf.lang') as Lang) || (navigator.language.startsWith('fr') ? 'fr' : 'en'),
  catalog: null as Catalog | null,
  enums: {} as Record<string, string[]>,
  /** Every widget kind's settings. */
  widgets: { kinds: {}, common: [] } as WidgetSchema,
  version: '',
  recipe: null as unknown as Recipe,
  preview: null as Preview | null,
  previewing: false,
  section: 'distro',
  selected: null as Selection,
  /** Widgets selected together on the canvas (shift-click or lasso); includes the selected one. */
  group: [] as string[],
  /** Side bar view (activity bar). */
  view: 'explorer' as SideView,
  sideOpen: true,
  inspectorOpen: true,
  tabs: [
    { id: 'architecture', kind: 'architecture' },
    { id: 'desktop', kind: 'desktop' },
    { id: 'recipe', kind: 'recipe' },
  ] as Tab[],
  tab: 'architecture',
  /** Node selected in the architecture diagram. */
  archNode: '' as string,
  /** How the architecture tab draws the system: layered diagram, 3D stack or list. */
  archView: ((v) => (v === 'iso' || v === 'list' ? v : 'diagram'))(localStorage.getItem('lf.archView')) as 'diagram' | 'iso' | 'list',
  /** Low architecture zones (kernel, boot, storage, hardware) unlocked for editing this session. */
  unlocked: {} as Record<string, boolean>,
  palette: false,
  dialog: '' as '' | 'new' | 'about' | 'usb' | 'install' | 'gallery' | 'dotfiles' | 'import',
  console: [] as ConsoleLine[],
  layout: { side: savedLayout.side ?? 260, inspector: savedLayout.inspector ?? 340, bottom: savedLayout.bottom ?? 210 },
  workspace: 1,
  path: '' as string,
  savedJson: '' as string,
  bottom: 'problems' as BottomTab,
  build: null as BuildState | null,
  /** USB stick being written. */
  flash: null as BuildState | null,
  host: null as any,
  workdir: '',
  toasts: [] as Toast[],
  animTick: 0,
  canUndo: false,
  canRedo: false,
});

export const now = $state({ date: new Date() });
setInterval(() => (now.date = new Date()), 1000);

/** Bilingual text: tr('Bonjour', 'Hello'). */
export function tr(fr: string, en: string): string {
  return app.lang === 'fr' ? fr : en;
}
export function i18n(v?: I18n | null): string {
  if (!v) return '';
  return (app.lang === 'fr' ? v.fr || v.en : v.en || v.fr) ?? '';
}
export function setLang(l: Lang) {
  app.lang = l;
  localStorage.setItem('lf.lang', l);
  document.documentElement.lang = l;
}

let toastId = 0;
export function toast(text: string, kind: Toast['kind'] = 'info', ms = 3500) {
  const id = ++toastId;
  app.toasts.push({ id, text, kind });
  setTimeout(() => (app.toasts = app.toasts.filter((t) => t.id !== id)), ms);
}

export const clone = <T>(v: T): T => JSON.parse(JSON.stringify(v));
export const recipeJson = () => JSON.stringify(app.recipe);
export const dirty = () => app.ready && recipeJson() !== app.savedJson;

// ------------------------------------------------------------ history

let undoStack: string[] = [];
let redoStack: string[] = [];
let lastJson = '';
let restoring = false;

/** Record the current recipe in the undo history (called on every change). */
export function recordHistory(json: string) {
  if (restoring) {
    restoring = false;
    lastJson = json;
    return;
  }
  if (json === lastJson) return;
  if (lastJson) undoStack.push(lastJson);
  if (undoStack.length > 150) undoStack.shift();
  redoStack = [];
  lastJson = json;
  app.canUndo = undoStack.length > 0;
  app.canRedo = false;
}
function restore(json: string) {
  restoring = true;
  app.recipe = JSON.parse(json);
}
export function undo() {
  const prev = undoStack.pop();
  if (!prev) return;
  redoStack.push(lastJson);
  restore(prev);
  app.canUndo = undoStack.length > 0;
  app.canRedo = true;
}
export function redo() {
  const next = redoStack.pop();
  if (!next) return;
  undoStack.push(lastJson);
  restore(next);
  app.canUndo = true;
  app.canRedo = redoStack.length > 0;
}
function resetHistory() {
  undoStack = [];
  redoStack = [];
  lastJson = '';
  app.canUndo = app.canRedo = false;
}

// ------------------------------------------------------------ engine calls

export async function init() {
  try {
    const cat = await call<{ catalog: Catalog; enums: Record<string, string[]>; widgets: WidgetSchema; version: string }>('catalog');
    app.catalog = cat.catalog;
    app.enums = cat.enums;
    if (cat.widgets) app.widgets = cat.widgets;
    app.version = cat.version;
    const saved = localStorage.getItem('lf.autosave');
    let recipe: Recipe | null = null;
    if (saved) {
      try {
        recipe = await call<Recipe>('recipe_from_toml', { toml: saved });
      } catch {
        recipe = null;
      }
    }
    app.recipe = recipe ?? (await call<Recipe>('default_recipe', { theme: 'catppuccin' }));
    app.savedJson = recipe ? '' : recipeJson();
    app.ready = true;
    call('doctor').then((d: any) => {
      app.host = d.host;
      app.workdir = d.workdir;
    });
  } catch (e) {
    app.error = String(e);
  }
}

let previewTimer: ReturnType<typeof setTimeout> | undefined;
let previewSeq = 0;
export function schedulePreview() {
  clearTimeout(previewTimer);
  previewTimer = setTimeout(refreshPreview, 250);
}
export async function refreshPreview() {
  if (!app.recipe) return;
  const seq = ++previewSeq;
  app.previewing = true;
  try {
    const p = await call<Preview>('render_preview', { recipe: clone(app.recipe) });
    if (seq === previewSeq) app.preview = p;
  } catch (e) {
    if (seq === previewSeq) app.preview = { ok: false, error: String(e), issues: [] };
  } finally {
    if (seq === previewSeq) app.previewing = false;
  }
}

/** Autosave a TOML copy in the browser storage (survives reloads). */
let autosaveTimer: ReturnType<typeof setTimeout> | undefined;
export function scheduleAutosave() {
  clearTimeout(autosaveTimer);
  autosaveTimer = setTimeout(async () => {
    try {
      // Plain passwords are sealed (hashed) by the engine before serialization.
      const toml = await call<string>('recipe_to_toml', { recipe: clone(app.recipe), seal: true });
      localStorage.setItem('lf.autosave', toml);
    } catch {
      /* ignore */
    }
  }, 1500);
}

export function issues(): Issue[] {
  return app.preview?.issues ?? [];
}

/** Palette actually used (from the wallpaper when enabled). */
export function palette(): Palette {
  const r = app.recipe;
  if (r?.appearance.palette_from_wallpaper && app.preview?.palette) return app.preview.palette;
  return r?.appearance.colors ?? {
    background: '#1e1e2e', surface: '#313244', foreground: '#cdd6f4', muted: '#7f849c',
    accent: '#cba6f7', accent2: '#89b4fa', urgent: '#f38ba8',
  };
}
/** 16 ANSI colors. */
export function termColors(): string[] {
  const t = app.preview?.terminal;
  if (t && t.length === 16) return t;
  const p = palette();
  return [p.surface, p.urgent, '#a6e3a1', '#f9e2af', p.accent2, p.accent, '#94e2d5', p.foreground,
    p.muted, p.urgent, '#a6e3a1', '#f9e2af', p.accent2, p.accent, '#94e2d5', p.foreground];
}

const wallCache = new Map<string, Promise<string>>();
export function wallpaperUrl(source: string): Promise<string> {
  if (!source) return Promise.resolve('');
  if (!wallCache.has(source)) {
    wallCache.set(source, call<string>('wallpaper_image', { source }).catch(() => ''));
  }
  return wallCache.get(source)!;
}

// ------------------------------------------------------------ catalog helpers

/** Where an app comes from on a distribution (port of lf-core's AppInfo::source). */
export function appSource(id: string, distro = app.recipe?.base.distro): string {
  const a = app.catalog?.apps[id];
  if (!a || !distro) return 'unavailable';
  const spec = (a as any)[distro] ?? a.all;
  if (Array.isArray(spec)) return 'native';
  if (typeof spec === 'string') {
    const w = spec.trim();
    if (w === 'flatpak') return a.flatpak ? 'flatpak' : 'unavailable';
    if (w === 'pipx') return a.pipx ? 'pipx' : 'unavailable';
    if (w === 'script') return a.script ? 'script' : 'unavailable';
    if (w.startsWith('aur:')) return 'aur';
    if (w.startsWith('backports:')) return 'backports';
    if (w.startsWith('copr:')) return 'copr';
    return 'unavailable';
  }
  return a.flatpak ? 'flatpak' : 'unavailable';
}

export function allApps(): string[] {
  const r = app.recipe;
  const c = app.catalog;
  if (!r || !c) return [];
  const out: string[] = [];
  for (const p of r.packages.packs) for (const a of c.packs[p]?.apps ?? []) if (!out.includes(a)) out.push(a);
  for (const a of r.packages.apps) if (!out.includes(a)) out.push(a);
  return out;
}

// ------------------------------------------------------------ actions

/** Reload the theme list (built-in + library) after the library changed. */
export async function reloadThemes() {
  const cat = await call<{ catalog: Catalog }>('catalog');
  if (app.catalog) app.catalog.themes = cat.catalog.themes;
}
type Notes = { fr: string; en: string }[];
function showNotes(notes: Notes) {
  for (const n of notes) toast(app.lang === 'fr' ? n.fr : n.en, 'info', 8000);
}
/** Save the current look as a theme of the library. */
export async function saveLookAsTheme() {
  const name = window.prompt(tr('Nom du thème', 'Theme name'), app.recipe.meta.name || '');
  if (!name?.trim()) return;
  try {
    const r = await call<{ id: string; path: string }>('theme_save', { recipe: clone(app.recipe), name: name.trim(), lang: app.lang });
    await reloadThemes();
    app.recipe.appearance.theme = r.id;
    toast(tr(`Thème enregistré : ${r.path}`, `Theme saved: ${r.path}`), 'ok', 8000);
  } catch (e) {
    toast(String(e).replace(/^Error: /, ''), 'error', 8000);
  }
}
/** Import a theme file (or an https:// address in the browser prompt). */
export async function importTheme(source?: string) {
  const src = source ?? (await pickFile({ title: tr('Thème à importer (.toml, ou adresse https://)', 'Theme to import (.toml, or https:// address)'), filters: [{ name: 'Linux Factory theme', extensions: ['toml'] }] }));
  if (!src) return null;
  try {
    const r = await call<{ theme: Theme; notes: Notes }>('theme_import', { source: src, lang: app.lang });
    await reloadThemes();
    showNotes(r.notes);
    toast(tr(`Thème importé : ${i18n(r.theme.theme.name)}`, `Theme imported: ${i18n(r.theme.theme.name)}`), 'ok');
    return r.theme;
  } catch (e) {
    toast(String(e).replace(/^Error: /, ''), 'error', 8000);
    return null;
  }
}
export async function installFromGallery(id: string) {
  const r = await call<{ theme: Theme; notes: Notes }>('gallery_install', { id, lang: app.lang });
  await reloadThemes();
  showNotes(r.notes);
  return r.theme;
}
export async function removeTheme(id: string) {
  await call('theme_remove', { id, lang: app.lang });
  await reloadThemes();
}

export async function applyTheme(id: string) {
  app.recipe = await call<Recipe>('apply_theme', { recipe: clone(app.recipe), theme: id });
  app.selected = null;
  app.workspace = Math.min(...app.recipe.startup.map((s) => s.workspace), 1) || 1;
  toast(tr('Thème appliqué', 'Theme applied'), 'ok');
}

export async function newRecipe(theme = 'catppuccin', base?: { distro: string; release: string }) {
  if (dirty() && !confirm(tr('Abandonner les modifications non enregistrées ?', 'Discard unsaved changes?'))) return;
  const r = await call<Recipe>('default_recipe', { theme });
  if (base) {
    r.base.distro = base.distro;
    r.base.release = base.release;
  }
  app.recipe = r;
  app.path = '';
  app.savedJson = recipeJson();
  app.selected = null;
  resetHistory();
}

/** Recipe files: TOML (`*.lf.toml`) or JSON. */
export const RECIPE_FILTERS = [{ name: 'Linux Factory (TOML, JSON)', extensions: ['toml', 'json'] }];

export async function openRecipe(file?: string) {
  const path = file ?? (await pickFile({ title: tr('Ouvrir une recette (.toml ou .json)', 'Open a recipe (.toml or .json)'), filters: RECIPE_FILTERS }));
  if (!path) return;
  if (file && dirty() && !confirm(tr('Abandonner les modifications non enregistrées ?', 'Discard unsaved changes?'))) return;
  try {
    const r = await call<{ recipe: Recipe; unknown: string[] }>('recipe_parse', { path, lang: app.lang });
    useRecipe(r.recipe, path);
    toast(tr('Recette ouverte', 'Recipe opened'), 'ok');
    showUnknown(r.unknown);
  } catch (e) {
    toast(String(e).replace(/^Error: /, ''), 'error', 8000);
  }
}

/** Replace the edited recipe (opened or imported): a new history starts. */
export function useRecipe(r: Recipe, path = '') {
  app.recipe = r;
  app.path = path;
  app.savedJson = path ? recipeJson() : '';
  app.selected = null;
  app.workspace = Math.min(...r.startup.map((s) => s.workspace), 1) || 1;
  resetHistory();
}

/** Keys of an opened or imported recipe that the engine did not know. */
export function showUnknown(unknown: string[]) {
  if (!unknown.length) return;
  const list = unknown.slice(0, 6).join(', ') + (unknown.length > 6 ? ` (+${unknown.length - 6})` : '');
  toast(tr(`Clés inconnues, ignorées : ${list}`, `Unknown keys, ignored: ${list}`), 'info', 10000);
}

export async function saveRecipe(saveAs = false) {
  let path = app.path;
  if (!path || saveAs) {
    const name = `${app.recipe.meta.name || 'factory-os'}.lf.toml`.replace(/[^\w.-]+/g, '-');
    path = (await pickFile({ title: tr('Enregistrer la recette (.toml, ou .json)', 'Save the recipe (.toml, or .json)'), save: true, defaultPath: name, filters: RECIPE_FILTERS })) ?? '';
    if (!path) return;
  }
  try {
    const r = await call<{ path: string }>('save_recipe', { recipe: clone(app.recipe), path });
    app.path = r.path;
    // The saved file holds the password hash: mirror it so passwords are not re-hashed every time.
    app.recipe = await call<Recipe>('load_recipe', { path: r.path });
    app.savedJson = recipeJson();
    toast(`${tr('Enregistré', 'Saved')} : ${r.path}`, 'ok');
  } catch (e) {
    toast(String(e), 'error', 6000);
  }
}

/** Download the recipe as a file: TOML (`*.lf.toml`) or JSON (`*.lf.json`). */
export async function downloadRecipe(format: 'toml' | 'json' = 'toml') {
  const text = await call<string>(format === 'json' ? 'recipe_to_json' : 'recipe_to_toml', { recipe: clone(app.recipe), seal: true });
  const blob = new Blob([text], { type: format === 'json' ? 'application/json' : 'application/toml' });
  const a = document.createElement('a');
  a.href = URL.createObjectURL(blob);
  a.download = `${app.recipe.meta.name || 'factory-os'}.lf.${format}`.replace(/[^\w.-]+/g, '-');
  a.click();
  URL.revokeObjectURL(a.href);
}
export const downloadToml = () => downloadRecipe('toml');

/** Secrets typed for a build: kept in memory only, never in the recipe or the saved state. */
export const secret = $state({ luks: '', confirm: '' });
/** mkosi encrypts the image itself (VM, persistent stick); live media stay clear. */
export const encryptedImage = () => app.recipe.disk.encryption && outputKind() !== 'iso';
export function passphraseProblem(): string | null {
  if (!encryptedImage()) return null;
  if (secret.luks.length < 8) return tr('Phrase de passe du chiffrement : 8 caractères au moins.', 'Encryption passphrase: at least 8 characters.');
  if (secret.luks !== secret.confirm) return tr('Les deux phrases de passe diffèrent.', 'The two passphrases differ.');
  return null;
}

let pollTimer: ReturnType<typeof setTimeout> | undefined;
export async function startBuild(runner = 'auto') {
  if (app.build?.state === 'running') return;
  if (issues().some((i) => i.level === 'error')) {
    app.bottom = 'problems';
    toast(tr('Corrige les erreurs avant de construire', 'Fix the errors before building'), 'error');
    return;
  }
  const bad = passphraseProblem();
  if (bad) {
    goTo('output');
    toast(bad, 'error', 6000);
    return;
  }
  try {
    const args: Record<string, unknown> = { recipe: clone(app.recipe), runner };
    if (encryptedImage()) args.passphrase = secret.luks;
    const r = await call<{ id: number; dir: string }>('build_start', args);
    app.build = { id: r.id, state: 'running', lines: [], next: 0, dir: r.dir, artifact: null, error: null };
    app.bottom = 'output';
    poll();
  } catch (e) {
    toast(String(e), 'error', 8000);
  }
}
async function poll() {
  const b = app.build;
  if (!b) return;
  try {
    const s = await call<BuildState>('build_status', { id: b.id, since: b.next });
    b.lines.push(...s.lines);
    if (b.lines.length > 5000) b.lines.splice(0, b.lines.length - 5000);
    b.next = s.next;
    b.state = s.state;
    b.artifact = s.artifact;
    b.error = s.error;
    if (s.state === 'running') pollTimer = setTimeout(poll, 700);
    else toast(s.state === 'done' ? (s.artifact?.endsWith('.iso') ? tr('ISO prête !', 'ISO ready!') : tr('Image prête !', 'Image ready!')) : tr('La construction a échoué', 'The build failed'), s.state === 'done' ? 'ok' : 'error', 6000);
  } catch (e) {
    toast(String(e), 'error');
  }
}
export function stopPolling() {
  clearTimeout(pollTimer);
}

export async function runVm(path?: string) {
  const image = path ?? app.build?.artifact;
  if (!image) return;
  try {
    await call('vm_start', { path: image, vm: clone(app.recipe.output.vm) });
    toast(tr('Machine virtuelle démarrée', 'Virtual machine started'), 'ok');
  } catch (e) {
    toast(String(e), 'error', 8000);
  }
}

/** What the build produces, for buttons and menus. */
export function outputKind(): 'vm' | 'iso' | 'usb' | 'install' {
  const o = app.recipe.output;
  if (o.target === 'iso' || (o.target === 'usb' && o.usb.mode === 'live')) return 'iso';
  return o.target === 'usb' ? 'usb' : o.target === 'install' ? 'install' : 'vm';
}

/** Write an image to a USB stick. The engine checks every rule again. */
/// Write an image to a USB stick, or (`install`) install it on a disk of this PC.
let flashPurpose: 'stick' | 'install' = 'stick';
export async function startUsbWrite(image: string, device: string, confirm: string, install?: { label: string; boot_entry: string }) {
  if (app.flash?.state === 'running') return;
  try {
    flashPurpose = install ? 'install' : 'stick';
    const r = await call<{ id: number }>('usb_write_start', { image, device, confirm, lang: app.lang, purpose: flashPurpose, ...install });
    app.flash = { id: r.id, state: 'running', lines: [], next: 0, dir: device, artifact: null, error: null };
    pollFlash();
  } catch (e) {
    toast(String(e).replace(/^Error: /, ''), 'error', 8000);
  }
}
async function pollFlash() {
  const f = app.flash;
  if (!f) return;
  try {
    const s = await call<BuildState>('build_status', { id: f.id, since: f.next });
    f.lines.push(...s.lines);
    if (f.lines.length > 2000) f.lines.splice(0, f.lines.length - 2000);
    f.next = s.next;
    f.state = s.state;
    f.error = s.error;
    f.artifact = s.artifact;
    if (s.state === 'running') setTimeout(pollFlash, 600);
    else {
      const ok = flashPurpose === 'install' ? tr('Installé : redémarre l’ordinateur pour lancer le nouveau système', 'Installed: restart the computer to start the new system') : tr('Clé USB prête : tu peux la retirer', 'USB stick ready: you can remove it');
      toast(s.state === 'done' ? ok : tr('L’écriture a échoué', 'Writing failed'), s.state === 'done' ? 'ok' : 'error', 8000);
    }
  } catch (e) {
    toast(String(e), 'error');
  }
}

export async function exportContext() {
  const dir = await pickFile({ title: tr('Dossier du contexte de build', 'Build context folder'), save: true, defaultPath: app.recipe.meta.name });
  if (!dir) return;
  try {
    const r = await call<{ dir: string; files: number }>('render_context', { recipe: clone(app.recipe), dir });
    toast(`${r.files} ${tr('fichiers écrits dans', 'files written to')} ${r.dir}`, 'ok', 6000);
  } catch (e) {
    toast(String(e), 'error', 8000);
  }
}

export { isTauri };

// ------------------------------------------------------------ workbench

export function saveLayout() {
  localStorage.setItem('lf.layout', JSON.stringify(app.layout));
}

/** Open (or focus) an editor tab. */
export function openTab(kind: Tab['kind'], path?: string) {
  const id = kind === 'file' ? `file:${path}` : kind;
  if (!app.tabs.some((t) => t.id === id)) app.tabs.push({ id, kind, path });
  app.tab = id;
}
export function closeTab(id: string) {
  const i = app.tabs.findIndex((t) => t.id === id);
  if (i < 0 || app.tabs[i].kind !== 'file') return;
  app.tabs.splice(i, 1);
  if (app.tab === id) app.tab = app.tabs[Math.max(0, i - 1)]?.id ?? 'architecture';
}

/** Sections of the inspector, grouped like the explorer. */
export const SECTIONS: { id: string; group: 'system' | 'session' | 'output'; icon: string; fr: string; en: string; keys: string[] }[] = [
  { id: 'distro', group: 'system', icon: 'system', fr: 'Distribution', en: 'Distribution', keys: ['base.distro', 'base.release', 'meta', 'base.hostname'] },
  { id: 'hardware', group: 'system', icon: 'cpu', fr: 'Matériel & pilotes', en: 'Hardware & drivers', keys: ['base.arch', 'base.microcode', 'system.graphics', 'system.package_manager.nonfree'] },
  { id: 'storage', group: 'system', icon: 'disk', fr: 'Stockage & partitions', en: 'Storage & partitions', keys: ['disk.size_gb', 'disk.filesystem', 'disk.encryption', 'disk.snapshots', 'disk.swap', 'disk.esp_size_mb', 'disk.home', 'disk.subvolumes', 'disk.mount_options'] },
  { id: 'boot', group: 'system', icon: 'power', fr: 'Démarrage', en: 'Boot', keys: ['disk.bootloader', 'disk.secure_boot', 'system.boot', 'system.kernel.initramfs', 'system.kernel.cmdline', 'appearance.boot'] },
  { id: 'kernel', group: 'system', icon: 'chip', fr: 'Noyau', en: 'Kernel', keys: ['base.kernel', 'system.kernel.modules', 'system.kernel.blacklist', 'system.kernel.sysctl'] },
  { id: 'services', group: 'system', icon: 'gear', fr: 'Services (systemd)', en: 'Services (systemd)', keys: ['system.services', 'system.journal', 'system.ntp', 'system.oomd', 'system.environment'] },
  { id: 'network', group: 'system', icon: 'network', fr: 'Réseau & DNS', en: 'Network & DNS', keys: ['system.network', 'security.dns'] },
  { id: 'audio', group: 'system', icon: 'volume', fr: 'Audio & Bluetooth', en: 'Audio & Bluetooth', keys: ['system.audio'] },
  { id: 'security', group: 'system', icon: 'shield', fr: 'Sécurité', en: 'Security', keys: ['security.profile', 'security.firewall', 'security.apparmor', 'security.fail2ban', 'security.mac', 'security.kernel_hardening', 'security.usbguard', 'security.firejail', 'security.auto_updates', 'security.ssh', 'security.wireguard', 'security.tor'] },
  { id: 'users', group: 'system', icon: 'user', fr: 'Utilisateurs & accès', en: 'Users & access', keys: ['users', 'system.privilege'] },
  { id: 'locale', group: 'system', icon: 'globe', fr: 'Langue & région', en: 'Language & region', keys: ['base.locale', 'base.keymap', 'base.timezone', 'keybinds.keyboard_layout'] },
  { id: 'apps', group: 'system', icon: 'apps', fr: 'Logiciels', en: 'Software', keys: ['packages', 'system.package_manager'] },
  { id: 'desktop', group: 'session', icon: 'desktop', fr: 'Session', en: 'Session', keys: ['desktop'] },
  { id: 'appearance', group: 'session', icon: 'palette', fr: 'Apparence', en: 'Look', keys: ['appearance'] },
  { id: 'effects', group: 'session', icon: 'sparkles', fr: 'Effets & animations', en: 'Effects & animations', keys: ['appearance.effects', 'appearance.animations', 'appearance.windows.blur', 'appearance.windows.shadow', 'appearance.windows.snap'] },
  { id: 'bar', group: 'session', icon: 'bar', fr: 'Barre', en: 'Bar', keys: ['bar'] },
  { id: 'widgets', group: 'session', icon: 'widgets', fr: 'Widgets', en: 'Widgets', keys: ['widgets'] },
  { id: 'dock', group: 'session', icon: 'dock', fr: 'Dock', en: 'Dock', keys: ['dock'] },
  { id: 'startup', group: 'session', icon: 'windows', fr: 'Scène de démarrage', en: 'Startup scene', keys: ['startup'] },
  { id: 'output', group: 'output', icon: 'rocket', fr: 'Sortie : VM, ISO, USB', en: 'Output: VM, ISO, USB', keys: ['output', 'installer', 'extras'] },
];

/** Issues that concern a section. */
export function sectionIssues(id: string): Issue[] {
  const s = SECTIONS.find((x) => x.id === id);
  if (!s) return [];
  return issues().filter((i) => i.level !== 'info' && s.keys.some((k) => i.path === k || i.path.startsWith(k)));
}

/** Show a section in the inspector, and the editor that previews it. */
export function goTo(section: string) {
  app.section = section;
  app.inspectorOpen = true;
  const s = SECTIONS.find((x) => x.id === section);
  if (!s) return;
  const current = app.tabs.find((t) => t.id === app.tab);
  if (current && current.kind !== 'file' && current.kind !== 'recipe') {
    openTab(s.group === 'session' ? 'desktop' : 'architecture');
  }
}

// ------------------------------------------------------------ console (lf in the editor)

export function print(text: string, kind: ConsoleLine['kind'] = 'out') {
  for (const line of text.split('\n')) app.console.push({ kind, text: line });
  if (app.console.length > 2000) app.console.splice(0, app.console.length - 2000);
}

/** Dotted-path changes between two recipes, as `lf set` assignments. */
export function diffAssignments(a: any, b: any, prefix = '', out: string[] = []): string[] {
  if (out.length > 40) return out;
  const isObj = (v: any) => v && typeof v === 'object';
  // Same-length lists of objects (widgets, windows, users): compare item by item.
  if (Array.isArray(a) && Array.isArray(b) && a.length === b.length && a.some(isObj)) {
    a.forEach((x, i) => diffAssignments(x, b[i], `${prefix}.${i}`, out));
    return out;
  }
  if (Array.isArray(a) || Array.isArray(b) || !isObj(a) || !isObj(b)) {
    if (JSON.stringify(a) === JSON.stringify(b)) return out;
    // Lists of plain values: express the change as += / -=.
    if (Array.isArray(a) && Array.isArray(b) && !a.some(isObj) && !b.some(isObj)) {
      const added = b.filter((x) => !a.includes(x));
      const removed = a.filter((x) => !b.includes(x));
      const plain = (l: any[]) => l.every((x) => typeof x !== 'string' || !/[\s,"'$;&|]/.test(x));
      if (added.length + removed.length > 0 && plain(added) && plain(removed) && a.length - removed.length + added.length === b.length
        && b.filter((x) => a.includes(x)).every((x, i) => x === a.filter((y) => b.includes(y))[i])
        && b.slice(b.length - added.length).every((x, i) => x === added[i])) {
        if (removed.length) out.push(`${prefix}-=${removed.join(',')}`);
        if (added.length) out.push(`${prefix}+=${added.join(',')}`);
        return out;
      }
    }
    let v = typeof b === 'string' ? b : JSON.stringify(b) ?? 'null';
    if (typeof b === 'number' && !Number.isInteger(b)) v = String(Math.round(b * 1000) / 1000);
    if (v.length > 90) v = `${v.slice(0, 87)}…`;
    out.push(`${prefix}=${/[\s"'$;&|]/.test(v) || v === '' ? `'${v.replace(/'/g, "'\\''")}'` : v}`);
    return out;
  }
  const keys = new Set([...Object.keys(a), ...Object.keys(b)]);
  for (const k of keys) {
    if (k === 'password' || k === 'password_hash') continue;
    diffAssignments(a[k], b[k], prefix ? `${prefix}.${k}` : k, out);
  }
  return out;
}
