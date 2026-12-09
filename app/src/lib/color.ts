// Small color helpers for the preview.

export function parseHex(hex: string): [number, number, number, number] {
  let h = (hex || '').trim().replace(/^#/, '');
  if (h.length === 3 || h.length === 4) h = h.split('').map((c) => c + c).join('');
  const n = (i: number) => parseInt(h.slice(i, i + 2), 16);
  if (!/^[0-9a-fA-F]{6}([0-9a-fA-F]{2})?$/.test(h)) return [128, 128, 128, 1];
  return [n(0), n(2), n(4), h.length === 8 ? n(6) / 255 : 1];
}

/** CSS rgba() of a hex color with an extra alpha factor. */
export function alpha(hex: string, a: number): string {
  const [r, g, b, a0] = parseHex(hex);
  return `rgba(${r}, ${g}, ${b}, ${Math.round(a0 * a * 1000) / 1000})`;
}

/** Normalize a color to #rrggbb for <input type="color">. */
export function toInputColor(hex: string): string {
  const [r, g, b] = parseHex(hex);
  return '#' + [r, g, b].map((v) => v.toString(16).padStart(2, '0')).join('');
}

/** Keep the alpha suffix of `original` when the user picks a new color. */
export function withOriginalAlpha(picked: string, original: string): string {
  const h = (original || '').replace(/^#/, '');
  return h.length === 8 ? picked + h.slice(6) : picked;
}
