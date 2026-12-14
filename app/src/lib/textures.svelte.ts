// Textures (grain, paper, scanlines…): the engine's own tiles, so that the
// preview shows the pattern the installed system draws.
import { call } from './api';

export type TextureTile = { url: string; size: number; tinted: boolean };

const tiles = $state<Record<string, TextureTile>>({});
let asked = false;

/** A texture's tile, once loaded (asked for on first use). */
export function textureTile(name: string): TextureTile | undefined {
  if (!name || name === 'none') return undefined;
  if (!asked) {
    asked = true;
    call<Record<string, TextureTile>>('textures')
      .then((t) => Object.assign(tiles, t))
      .catch(() => {});
  }
  return tiles[name];
}

/**
 * CSS for a layer that draws the texture: `k` editor pixels per screen pixel.
 * Tinted patterns are painted in `tint` through the tile as a mask.
 */
export function textureCss(name: string, strength: number, tint: string, k: number): string {
  const t = textureTile(name);
  if (!t || strength <= 0) return 'display:none';
  const size = `${t.size * k}px ${t.size * k}px`;
  if (t.tinted) {
    return `background:${tint}; -webkit-mask-image:url(${t.url}); mask-image:url(${t.url}); -webkit-mask-size:${size}; mask-size:${size}; mask-repeat:repeat; -webkit-mask-repeat:repeat; opacity:${strength}`;
  }
  return `background-image:url(${t.url}); background-size:${size}; background-repeat:repeat; opacity:${strength}`;
}

/**
 * CSS for the texture over the frame around the screen: a box whose border
 * is the frame (`t`, `r`, `b`, `l` thick, the hole's corners `rad` round),
 * its inside masked out.
 */
export function frameTextureCss(name: string, strength: number, tint: string, f: { t: number; r: number; b: number; l: number; rad: number }): string {
  const t = textureTile(name);
  if (!t || strength <= 0) return 'display:none';
  const size = `${t.size}px ${t.size}px`;
  const box =
    `box-sizing:border-box; border:solid transparent; border-width:${f.t}px ${f.r}px ${f.b}px ${f.l}px; ` +
    `border-radius:${f.rad + f.l}px ${f.rad + f.r}px ${f.rad + f.r}px ${f.rad + f.l}px / ${f.rad + f.t}px ${f.rad + f.t}px ${f.rad + f.b}px ${f.rad + f.b}px; opacity:${strength}`;
  const hole = 'linear-gradient(#000 0 0) padding-box, linear-gradient(#000 0 0) border-box';
  if (t.tinted) {
    const m = `url(${t.url}) 0 0 / ${size} repeat border-box, ${hole}`;
    return `${box}; background:${tint}; background-clip:border-box; -webkit-mask:${m}; mask:${m}; -webkit-mask-composite:source-in, xor; mask-composite:intersect, exclude`;
  }
  return `${box}; background:url(${t.url}) 0 0 / ${size} repeat border-box; -webkit-mask:${hole}; mask:${hole}; -webkit-mask-composite:xor; mask-composite:exclude`;
}
