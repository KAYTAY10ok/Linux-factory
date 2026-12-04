// Global editor state (Svelte 5 runes) and actions.

import { call, pickFile, isTauri } from './api';
import type { BuildState, Catalog, I18n, Issue, Lang, Palette, Preview, Recipe, Selection } from './types';

interface Toast { id: number; text: string; kind: 'info' | 'ok' | 'error' }

export const app = $state({
  ready: false,
  error: '' as string,
  lang: (localStorage.getItem('lf.lang') as Lang) || (navigator.language.startsWith('fr') ? 'fr' : 'en'),
  catalog: null as Catalog | null,
  enums: {} as Record<string, string[]>,
  version: '',
  recipe: null as unknown as Recipe,
  preview: null as Preview | null,
  previewing: false,
  section: 'themes',
  selected: null as Selection,
  workspace: 1,
  path: '' as string,
  savedJson: '' as string,
  bottom: '' as '' | 'code' | 'issues' | 'build',
  codeFile: 'mkosi.conf',
  build: null as BuildState | null,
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

const clone = <T>(v: T): T => JSON.parse(JSON.stringify(v));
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
    const cat = await call<{ catalog: Catalog; enums: Record<string, string[]>; version: string }>('catalog');
    app.catalog = cat.catalog;
    app.enums = cat.enums;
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

export async function applyTheme(id: string) {
  app.recipe = await call<Recipe>('apply_theme', { recipe: clone(app.recipe), theme: id });
  app.selected = null;
  app.workspace = Math.min(...app.recipe.startup.map((s) => s.workspace), 1) || 1;
  toast(tr('Thème appliqué', 'Theme applied'), 'ok');
}

export async function newRecipe(theme = 'catppuccin') {
  if (dirty() && !confirm(tr('Abandonner les modifications non enregistrées ?', 'Discard unsaved changes?'))) return;
  app.recipe = await call<Recipe>('default_recipe', { theme });
  app.path = '';
  app.savedJson = recipeJson();
  app.selected = null;
  resetHistory();
}

export async function openRecipe() {
  const path = await pickFile({ title: tr('Ouvrir une recette', 'Open a recipe'), filters: [{ name: 'Linux Factory', extensions: ['toml'] }] });
  if (!path) return;
  try {
    app.recipe = await call<Recipe>('load_recipe', { path });
    app.path = path;
    app.savedJson = recipeJson();
    app.selected = null;
    resetHistory();
    toast(tr('Recette ouverte', 'Recipe opened'), 'ok');
  } catch (e) {
    toast(String(e), 'error', 6000);
  }
}

export async function saveRecipe(saveAs = false) {
  let path = app.path;
  if (!path || saveAs) {
    const name = `${app.recipe.meta.name || 'factory-os'}.lf.toml`.replace(/[^\w.-]+/g, '-');
    path = (await pickFile({ title: tr('Enregistrer la recette', 'Save the recipe'), save: true, defaultPath: name, filters: [{ name: 'Linux Factory', extensions: ['toml'] }] })) ?? '';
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

export async function downloadToml() {
  const toml = await call<string>('recipe_to_toml', { recipe: clone(app.recipe), seal: true });
  const blob = new Blob([toml], { type: 'application/toml' });
  const a = document.createElement('a');
  a.href = URL.createObjectURL(blob);
  a.download = `${app.recipe.meta.name || 'factory-os'}.lf.toml`;
  a.click();
  URL.revokeObjectURL(a.href);
}

let pollTimer: ReturnType<typeof setTimeout> | undefined;
export async function startBuild(runner = 'auto') {
  if (app.build?.state === 'running') return;
  if (issues().some((i) => i.level === 'error')) {
    app.bottom = 'issues';
    toast(tr('Corrige les erreurs avant de construire', 'Fix the errors before building'), 'error');
    return;
  }
  try {
    const r = await call<{ id: number; dir: string }>('build_start', { recipe: clone(app.recipe), runner });
    app.build = { id: r.id, state: 'running', lines: [], next: 0, dir: r.dir, artifact: null, error: null };
    app.bottom = 'build';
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
    else toast(s.state === 'done' ? tr('Image prête !', 'Image ready!') : tr('La construction a échoué', 'The build failed'), s.state === 'done' ? 'ok' : 'error', 6000);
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
