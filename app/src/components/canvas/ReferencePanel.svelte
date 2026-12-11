<script lang="ts">
  // The reference layer's controls: a screenshot or a video frame to trace,
  // its placement, the eyedropper and palette extraction.
  import Row from '../ui/Row.svelte';
  import Slider from '../ui/Slider.svelte';
  import Toggle from '../ui/Toggle.svelte';
  import Segmented from '../ui/Segmented.svelte';
  import Icon from '../Icon.svelte';
  import { call } from '../../lib/api';
  import { app, palette, toast, tr } from '../../lib/state.svelte';
  import { SH, SW, clearReference, freezeReference, loadReference, reference, referencePixels } from '../../lib/layout.svelte';
  import { primaryWidget } from '../../lib/arrange';
  import type { Palette } from '../../lib/types';

  let { onclose }: { onclose: () => void } = $props();
  let fileEl = $state<HTMLInputElement>();
  let busy = $state(false);

  async function onFile(e: Event) {
    const f = (e.target as HTMLInputElement).files?.[0];
    (e.target as HTMLInputElement).value = '';
    if (!f) return;
    try {
      await loadReference(f);
    } catch {
      toast(tr('Ce fichier n’est ni une image ni une vidéo.', 'This file is neither an image nor a video.'), 'error');
    }
  }

  type Slot = Exclude<keyof Palette, 'terminal'>;
  const SLOTS: [Slot, string, string][] = [
    ['background', 'Fond', 'Background'],
    ['surface', 'Surface', 'Surface'],
    ['foreground', 'Texte', 'Text'],
    ['muted', 'Discret', 'Muted'],
    ['accent', 'Accent', 'Accent'],
    ['accent2', 'Accent 2', 'Accent 2'],
    ['urgent', 'Alerte', 'Urgent'],
  ];
  function manualPalette() {
    const a = app.recipe.appearance;
    if (a.palette_from_wallpaper) {
      a.colors = { ...palette(), terminal: [] };
      a.palette_from_wallpaper = false;
    }
    return a.colors;
  }
  function toSlot(slot: Slot) {
    manualPalette()[slot] = reference.picked;
    toast(tr(`Couleur « ${slot} » de la palette mise à jour`, `Palette color “${slot}” updated`), 'ok', 2000);
  }
  const widget = $derived(primaryWidget());
  function toWidget(key: 'accent' | 'color') {
    if (widget) widget.options = { ...widget.options, [key]: reference.picked };
  }

  async function extract() {
    const px = referencePixels();
    if (!px?.length) return;
    busy = true;
    try {
      let lum = 0;
      for (let i = 0; i < px.length; i += 3) lum += 0.2126 * px[i] + 0.7152 * px[i + 1] + 0.0722 * px[i + 2];
      const dark = lum / (px.length / 3) < 140;
      const p = await call<Palette>('palette_from_pixels', { rgb: px, dark });
      const a = app.recipe.appearance;
      a.colors = { ...p, terminal: [] };
      a.palette_from_wallpaper = false;
      a.dark = dark;
      toast(tr(`Palette ${dark ? 'sombre' : 'claire'} extraite de la référence`, `${dark ? 'Dark' : 'Light'} palette extracted from the reference`), 'ok');
    } catch (e) {
      toast(String(e), 'error');
    } finally {
      busy = false;
    }
  }

  const fmt = (t: number) => `${Math.floor(t / 60)}:${(t % 60).toFixed(1).padStart(4, '0')}`;
</script>

<div class="panel" role="dialog" aria-label={tr('Référence', 'Reference')}>
  <header>
    <Icon name="scan" size={14} /> <b>{tr('Calque de référence', 'Reference layer')}</b>
    <button class="x" onclick={onclose} title={tr('Fermer', 'Close')}><Icon name="x" size={13} /></button>
  </header>
  <input bind:this={fileEl} type="file" accept="image/*,video/*" hidden onchange={onFile} />

  {#if !reference.src}
    <button class="drop" onclick={() => fileEl?.click()}>
      <Icon name="image" size={22} />
      <span>{tr('Choisir une capture ou une vidéo…', 'Choose a screenshot or a video…')}</span>
      <small>{tr('ou colle une image (Ctrl+V) sur le bureau', 'or paste an image (Ctrl+V) on the desktop')}</small>
    </button>
    <p class="hint">{tr('Pose la capture d’un bureau que tu veux reproduire par-dessus l’aperçu, puis cale les widgets dessus avec la grille et les guides. Elle reste dans l’éditeur : elle n’entre jamais dans l’image.', 'Lay a screenshot of a desktop you want to reproduce over the preview, then line widgets up on it with the grid and guides. It stays in the editor: it never goes into the image.')}</p>
  {:else}
    <div class="file">
      <Icon name={reference.kind === 'video' ? 'play' : 'image'} size={13} />
      <span title={reference.name}>{reference.name || tr('Image collée', 'Pasted image')}</span>
      {#if reference.iw}<small>{reference.iw}×{reference.ih}</small>{/if}
      <button class="ic" onclick={() => fileEl?.click()} title={tr('Remplacer', 'Replace')}><Icon name="refresh" size={13} /></button>
      <button class="ic" onclick={clearReference} title={tr('Retirer', 'Remove')}><Icon name="trash" size={13} /></button>
    </div>
    <div class="toggles">
      <Toggle bind:checked={reference.show} label={tr('Visible (R)', 'Visible (R)')} />
    </div>
    <Row label={tr('Opacité', 'Opacity')}><Slider bind:value={reference.opacity} min={0.05} max={1} step={0.05} /></Row>
    <Row label={tr('Position', 'Position')}>
      <Segmented bind:value={reference.above} options={[{ value: true, label: tr('Dessus', 'Over') }, { value: false, label: tr('Dessous', 'Under') }]} />
    </Row>
    <Row label={tr('Mélange', 'Blend')} hint={tr('Différence : ce qui est bien aligné devient noir.', 'Difference: whatever lines up turns black.')}>
      <Segmented bind:value={reference.blend} options={[{ value: 'normal', label: 'Normal' }, { value: 'difference', label: tr('Différence', 'Difference') }]} />
    </Row>
    <Row label={tr('Cadrage', 'Fit')}>
      <Segmented bind:value={reference.fit} options={[{ value: 'contain', label: tr('Entière', 'Contain') }, { value: 'cover', label: tr('Remplir', 'Cover') }, { value: 'fill', label: tr('Étirer', 'Stretch') }]} />
    </Row>
    <Row label={tr('Zoom', 'Zoom')}><Slider bind:value={reference.zoom} min={0.25} max={4} step={0.01} /></Row>
    <Row label={tr('Décalage X', 'Offset X')}><Slider bind:value={reference.dx} min={-SW} max={SW} unit="px" /></Row>
    <Row label={tr('Décalage Y', 'Offset Y')}><Slider bind:value={reference.dy} min={-SH} max={SH} unit="px" /></Row>
    {#if reference.zoom !== 1 || reference.dx || reference.dy}
      <button class="link" onclick={() => Object.assign(reference, { zoom: 1, dx: 0, dy: 0 })}><Icon name="undo" size={12} /> {tr('Recentrer', 'Recenter')}</button>
    {/if}

    {#if reference.kind === 'video'}
      <Row label={tr('Image', 'Frame')} stack>
        <div class="scrub">
          <button class="ic" onclick={() => (reference.time = Math.max(0, reference.time - 1 / 30))} title={tr('Image précédente', 'Previous frame')}><Icon name="chevLeft" size={13} /></button>
          <input type="range" min="0" max={reference.duration || 0} step="0.01" bind:value={reference.time} />
          <button class="ic" onclick={() => (reference.time = Math.min(reference.duration, reference.time + 1 / 30))} title={tr('Image suivante', 'Next frame')}><Icon name="chevRight" size={13} /></button>
          <span class="t">{fmt(reference.time)}</span>
        </div>
      </Row>
      <button class="btn" onclick={() => freezeReference() && toast(tr('Image figée : elle sera gardée à la prochaine ouverture', 'Frame frozen: it will be kept next time'), 'ok')}>
        <Icon name="image" size={13} /> {tr('Figer cette image', 'Freeze this frame')}
      </button>
    {/if}

    <div class="sep"></div>
    <div class="pick">
      <button class="btn" class:on={reference.picking} onclick={() => (reference.picking = !reference.picking)} title={tr('Clique ensuite sur la référence (I)', 'Then click the reference (I)')}>
        <Icon name="pipette" size={13} /> {reference.picking ? tr('Clique sur la référence…', 'Click the reference…') : tr('Pipette', 'Eyedropper')}
      </button>
      <button class="btn" onclick={extract} disabled={busy || !reference.iw}>
        <Icon name="palette" size={13} /> {tr('Palette depuis la référence', 'Palette from the reference')}
      </button>
    </div>
    {#if reference.picked}
      <div class="picked">
        <span class="sw" style="background:{reference.picked}"></span>
        <code>{reference.picked}</code>
        <button class="ic" onclick={() => navigator.clipboard?.writeText(reference.picked)} title={tr('Copier', 'Copy')}><Icon name="copy" size={12} /></button>
      </div>
      <div class="slots">
        {#each SLOTS as [k, fr, en]}
          <button onclick={() => toSlot(k)} title={tr('Mettre dans la palette', 'Set in the palette')}><span class="dot" style="background:{palette()[k]}"></span>{tr(fr, en)}</button>
        {/each}
        {#if widget}
          <button onclick={() => toWidget('accent')}><Icon name="widgets" size={11} /> {tr('Accent du widget', 'Widget accent')}</button>
          <button onclick={() => toWidget('color')}><Icon name="widgets" size={11} /> {tr('Texte du widget', 'Widget text')}</button>
        {/if}
      </div>
    {/if}
  {/if}
</div>

<style>
  .panel { position: absolute; top: 10px; right: 10px; z-index: 30; width: 318px; max-height: calc(100% - 20px); overflow: auto; display: flex; flex-direction: column; gap: 8px; padding: 10px 12px 12px; border-radius: 10px; background: var(--panel); border: 1px solid var(--line-2); box-shadow: var(--shadow-lg, 0 12px 40px rgba(0, 0, 0, 0.45)); }
  header { display: flex; align-items: center; gap: 6px; font-size: 12px; }
  header b { flex: 1; font-weight: 600; }
  .x, .ic { border: 0; background: transparent; color: var(--fg-2); cursor: pointer; display: grid; place-items: center; width: 22px; height: 22px; border-radius: 5px; flex: 0 0 auto; }
  .x:hover, .ic:hover { background: var(--bg-3); color: var(--fg); }
  .drop { display: flex; flex-direction: column; align-items: center; gap: 6px; padding: 18px 10px; border-radius: 8px; border: 1px dashed var(--line-2); background: var(--bg-0); color: var(--fg); cursor: pointer; font-size: 12px; }
  .drop:hover { border-color: var(--accent); }
  .drop small { color: var(--muted); font-size: 11px; }
  .hint { margin: 0; color: var(--muted); font-size: 11px; line-height: 1.45; }
  .file { display: flex; align-items: center; gap: 6px; font-size: 12px; min-width: 0; }
  .file span { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .file small { color: var(--muted); font-variant-numeric: tabular-nums; }
  .toggles { display: flex; flex-direction: column; gap: 6px; }
  .link { align-self: flex-start; display: flex; align-items: center; gap: 4px; border: 0; background: transparent; color: var(--accent-2); font-size: 11.5px; cursor: pointer; padding: 0; }
  .scrub { display: flex; align-items: center; gap: 4px; }
  .scrub input { flex: 1; min-width: 0; }
  .t { font-family: var(--mono); font-size: 11px; color: var(--fg-2); min-width: 44px; text-align: right; }
  .btn { display: flex; align-items: center; justify-content: center; gap: 6px; height: 28px; padding: 0 10px; border-radius: 6px; border: 1px solid var(--line); background: var(--bg-0); color: var(--fg); font-size: 12px; cursor: pointer; }
  .btn:hover:not(:disabled) { background: var(--bg-3); }
  .btn:disabled { opacity: 0.45; cursor: default; }
  .btn.on { border-color: var(--accent); background: color-mix(in srgb, var(--accent) 18%, transparent); }
  .sep { height: 1px; background: var(--line); margin: 2px 0; }
  .pick { display: grid; grid-template-columns: auto 1fr; gap: 6px; }
  .picked { display: flex; align-items: center; gap: 8px; }
  .sw { width: 26px; height: 26px; border-radius: 6px; border: 1px solid var(--line-2); }
  .picked code { flex: 1; font-family: var(--mono); font-size: 12px; }
  .slots { display: flex; flex-wrap: wrap; gap: 4px; }
  .slots button { display: flex; align-items: center; gap: 5px; height: 24px; padding: 0 8px; border-radius: 999px; border: 1px solid var(--line); background: transparent; color: var(--fg-2); font-size: 11px; cursor: pointer; }
  .slots button:hover { color: var(--fg); border-color: var(--accent); }
  .dot { width: 10px; height: 10px; border-radius: 50%; border: 1px solid rgba(255, 255, 255, 0.25); }
</style>
