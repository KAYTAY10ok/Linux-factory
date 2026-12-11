// Wallpaper media: pictures, GIFs and videos picked, dropped or pasted in the
// editor. The browser never tells a file's path, so the file is uploaded to the
// engine's media library (~/LinuxFactory/media) and the recipe points at the copy.

import { call, isTauri, pickFile } from './api';
import { app, toast, tr } from './state.svelte';

export type MediaKind = 'image' | 'gif' | 'video';
export interface MediaItem { path: string; name: string; kind: MediaKind; size: number; poster?: string | null }
interface Imported { path: string; kind: MediaKind; poster?: string | null; size: number }

export const IMAGE_EXTS = ['png', 'jpg', 'jpeg', 'webp', 'svg'];
export const VIDEO_EXTS = ['mp4', 'webm', 'mkv', 'mov', 'm4v', 'avi'];
export const MEDIA_ACCEPT = 'image/png,image/jpeg,image/webp,image/svg+xml,image/gif,video/*,.mkv,.gif,.svg';

export const media = $state({ items: [] as MediaItem[], dir: '', busy: '' });

export function kindOf(name: string): MediaKind | null {
  const ext = name.split('.').pop()?.toLowerCase() ?? '';
  if (ext === 'gif') return 'gif';
  if (IMAGE_EXTS.includes(ext)) return 'image';
  if (VIDEO_EXTS.includes(ext)) return 'video';
  return null;
}

function apiBase(): string {
  const env = (import.meta as any).env?.VITE_LF_API as string | undefined;
  if (env) return env;
  if (location.port === '5173') return 'http://127.0.0.1:7878';
  return '';
}

/** URL the preview can play a media file from ('' when it cannot be reached). */
let convert: ((p: string) => string) | null = null;
if (isTauri) import('@tauri-apps/api/core').then((m) => (convert = m.convertFileSrc));
export function mediaUrl(path: string): string {
  if (!path || path.startsWith('builtin:')) return '';
  if (isTauri) return convert ? convert(path) : '';
  // `lf serve` only serves files of the media library.
  if (!media.dir || !path.startsWith(media.dir)) return '';
  return `${apiBase()}/media?path=${encodeURIComponent(path)}`;
}

export async function refreshMedia() {
  try {
    const r = await call<{ dir: string; items: MediaItem[] }>('media_list');
    media.dir = r.dir;
    media.items = r.items;
  } catch {
    /* no library yet */
  }
}

function toBase64(buf: ArrayBuffer): string {
  const bytes = new Uint8Array(buf);
  let s = '';
  for (let i = 0; i < bytes.length; i += 0x8000) s += String.fromCharCode(...bytes.subarray(i, i + 0x8000));
  return btoa(s);
}

/** Keep a picked file in the media library. */
async function upload(file: File | Blob, name: string): Promise<Imported> {
  if (isTauri) return call<Imported>('media_import', { name, data: toBase64(await file.arrayBuffer()) });
  const res = await fetch(`${apiBase()}/api/media_upload?name=${encodeURIComponent(name)}`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/octet-stream' },
    body: file,
  });
  const json = await res.json();
  if (!json.ok) throw new Error(json.error ?? 'upload failed');
  return json.data as Imported;
}

/** A still frame of a video (a third in, at most 2 s), as a PNG. */
export function captureFrame(url: string): Promise<Blob> {
  return new Promise((resolve, reject) => {
    const v = document.createElement('video');
    v.crossOrigin = 'anonymous';
    v.muted = true;
    v.preload = 'auto';
    v.src = url;
    const fail = () => reject(new Error('cannot read the video'));
    const timer = setTimeout(fail, 15000);
    v.onerror = () => { clearTimeout(timer); fail(); };
    v.onloadedmetadata = () => { v.currentTime = Math.min(2, (v.duration || 0) / 3); };
    v.onseeked = () => {
      clearTimeout(timer);
      const c = document.createElement('canvas');
      c.width = v.videoWidth || 1920;
      c.height = v.videoHeight || 1080;
      try {
        c.getContext('2d')!.drawImage(v, 0, 0, c.width, c.height);
        c.toBlob((b) => (b ? resolve(b) : fail()), 'image/png');
      } catch {
        fail();
      }
    };
  });
}

/** Still image standing for a video: captured once and kept next to it. */
async function videoPoster(path: string): Promise<string | null> {
  const url = mediaUrl(path);
  if (!url) return null;
  try {
    const png = await captureFrame(url);
    const r = await call<{ poster: string }>('media_poster', { path, data: toBase64(await png.arrayBuffer()) });
    return r.poster;
  } catch {
    return null;
  }
}

/** Use a library file (or any path) as the wallpaper, by its kind. */
export async function useAsWallpaper(path: string, poster?: string | null) {
  const a = app.recipe.appearance;
  const bg = a.background;
  const kind = kindOf(path);
  if (kind === 'image') {
    a.wallpaper = path;
    if (bg.mode === 'animated' && bg.video) { bg.mode = 'image'; bg.video = ''; }
    toast(tr('Fond d’écran : image', 'Wallpaper: picture'), 'ok');
    return;
  }
  if (!kind) return toast(tr('Format non pris en charge', 'Unsupported format'), 'err');
  bg.mode = 'animated';
  bg.video = path;
  const still = poster ?? (kind === 'video' ? await videoPoster(path) : null);
  if (still) a.wallpaper = still;
  toast(kind === 'gif' ? tr('Fond d’écran : GIF animé', 'Wallpaper: animated GIF') : tr('Fond d’écran : vidéo en boucle', 'Wallpaper: looping video'), 'ok');
}

/** Keep the first usable file (picked, dropped or pasted) in the library. */
export async function importMedia(files: FileList | File[], only?: MediaKind[]): Promise<Imported | null> {
  const ok = (f: File) => {
    const k = kindOf(f.name) ?? (f.type === 'image/gif' ? 'gif' : f.type.startsWith('image/') ? 'image' : f.type.startsWith('video/') ? 'video' : null);
    return k && (!only || only.includes(k));
  };
  const file = Array.from(files).find(ok);
  if (!file) {
    toast(only?.length === 1 && only[0] === 'image' ? tr('Choisis une image', 'Pick a picture') : tr('Choisis une image, un GIF ou une vidéo', 'Pick a picture, a GIF or a video'), 'err');
    return null;
  }
  // Pasted pictures have no useful name.
  const name = kindOf(file.name) ? file.name : `colle.${(file.type.split('/')[1] || 'png').replace('jpeg', 'jpg')}`;
  media.busy = name;
  try {
    const m = await upload(file, name);
    await refreshMedia();
    return m;
  } catch (e) {
    toast(`${tr('Import impossible', 'Import failed')} : ${(e as Error).message}`, 'err');
    return null;
  } finally {
    media.busy = '';
  }
}

/** Import files and use the first one as the wallpaper. */
export async function importFiles(files: FileList | File[]): Promise<string | null> {
  const m = await importMedia(files);
  if (m) await useAsWallpaper(m.path, m.poster);
  return m?.path ?? null;
}

/** Open the browser's file chooser (the desktop app uses native dialogs). */
export function chooseFiles(accept = MEDIA_ACCEPT): Promise<FileList | null> {
  return new Promise((resolve) => {
    const input = document.createElement('input');
    input.type = 'file';
    input.accept = accept;
    input.onchange = () => resolve(input.files && input.files.length ? input.files : null);
    input.oncancel = () => resolve(null);
    input.click();
  });
}

/** Pick a wallpaper file: native dialog in the desktop app (the file is used
 *  where it is), the browser's chooser otherwise (the file is uploaded). */
export async function pickMedia() {
  if (!isTauri) {
    const files = await chooseFiles();
    if (files) await importFiles(files);
    return;
  }
  const path = await pickFile({
    title: tr('Image, GIF ou vidéo pour le fond d’écran', 'Picture, GIF or video for the wallpaper'),
    filters: [{ name: tr('Images, GIF et vidéos', 'Pictures, GIFs and videos'), extensions: [...IMAGE_EXTS, 'gif', ...VIDEO_EXTS] }],
  });
  if (path) await useAsWallpaper(path);
}

export async function removeMedia(item: MediaItem) {
  await call('media_remove', { path: item.path });
  const a = app.recipe.appearance;
  if (a.background.video === item.path) { a.background.video = ''; a.background.mode = 'image'; }
  await refreshMedia();
}

export function formatSize(n: number): string {
  if (n >= 1 << 20) return `${(n / (1 << 20)).toFixed(1)} Mo`;
  return `${Math.max(1, Math.round(n / 1024))} Ko`;
}
