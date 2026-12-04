// Bridge to the Linux Factory engine (lf-core).
// - Desktop app: Tauri command `api` (in-process, no network).
// - Browser: `lf serve` HTTP API (POST /api/<command>).

export const isTauri = typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;

function apiBase(): string {
  const env = (import.meta as any).env?.VITE_LF_API as string | undefined;
  if (env) return env;
  // Vite dev server: the API runs separately on `lf serve`.
  if (location.port === '5173') return 'http://127.0.0.1:7878';
  return '';
}

export async function call<T = any>(cmd: string, args: Record<string, unknown> = {}): Promise<T> {
  if (isTauri) {
    const { invoke } = await import('@tauri-apps/api/core');
    return invoke<T>('api', { cmd, args });
  }
  const res = await fetch(`${apiBase()}/api/${cmd}`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(args),
  });
  const json = await res.json();
  if (!json.ok) throw new Error(json.error ?? `API error (${cmd})`);
  return json.data as T;
}

/** Native file dialogs in the desktop app, a path prompt in the browser. */
export async function pickFile(opts: { title: string; save?: boolean; filters?: { name: string; extensions: string[] }[]; defaultPath?: string }): Promise<string | null> {
  if (isTauri) {
    const dialog = await import('@tauri-apps/plugin-dialog');
    if (opts.save) {
      return dialog.save({ title: opts.title, filters: opts.filters, defaultPath: opts.defaultPath });
    }
    const r = await dialog.open({ title: opts.title, filters: opts.filters, multiple: false, directory: false });
    return typeof r === 'string' ? r : null;
  }
  const p = window.prompt(opts.title, opts.defaultPath ?? '');
  return p && p.trim() ? p.trim() : null;
}

/** Files dropped on the window (desktop app only: browsers hide file paths). */
export async function onFileDrop(handler: (paths: string[]) => void): Promise<() => void> {
  if (!isTauri) return () => {};
  const { getCurrentWebview } = await import('@tauri-apps/api/webview');
  return getCurrentWebview().onDragDropEvent((e) => {
    if (e.payload.type === 'drop') handler(e.payload.paths);
  });
}
