<script lang="ts">
  // Effects and animations: blur styles, glow, shadows, wobbly windows,
  // per-animation settings and custom curves. What the distribution's
  // Hyprland lacks is marked, and left out of its configuration.
  import Section from '../ui/Section.svelte';
  import Row from '../ui/Row.svelte';
  import Choice from '../ui/Choice.svelte';
  import Toggle from '../ui/Toggle.svelte';
  import Slider from '../ui/Slider.svelte';
  import ColorField from '../ui/ColorField.svelte';
  import Segmented from '../ui/Segmented.svelte';
  import CurveEditor from '../ui/CurveEditor.svelte';
  import Icon from '../Icon.svelte';
  import { app, palette, tr } from '../../lib/state.svelte';
  import { label as enumLabel } from '../../lib/labels';
  import { ANIMATED_BLUR as ANIMATED, LEAF_GROUPS, blurSwatch, curveNames, hyprMinor, styleOk, styleSuggestions } from '../../lib/anim';
  import type { AnimEvent, Curve } from '../../lib/types';

  const r = $derived(app.recipe);
  const a = $derived(r.appearance);
  const an = $derived(a.animations);
  const fx = $derived(a.effects);
  const w = $derived(a.windows);
  const p = $derived(palette());
  const release = $derived(r.base.release || app.catalog?.distros[r.base.distro]?.default_release || '');
  const minor = $derived(hyprMinor(r.base.distro, release));
  const has = (v: number) => minor === null || minor >= v;
  const distroName = $derived(app.catalog?.distros[r.base.distro]?.name ?? r.base.distro);

  const swatch = (s: string) => blurSwatch(s, p);

  function addEvent() {
    const used = new Set(an.events.map((e) => e.leaf));
    const leaf = ['windowsIn', 'windowsOut', 'workspaces', 'layersIn', 'specialWorkspace', 'windowsMove'].find((l) => !used.has(l)) ?? 'fadeIn';
    const e: AnimEvent = { leaf, enabled: true, duration_ms: 400, curve: '', style: '' };
    an.events.push(e);
  }
  function addCurve() {
    let n = 1;
    while (an.curves.some((c) => c.name === `curve${n}`)) n++;
    const c: Curve = { name: `curve${n}`, kind: 'bezier', points: [0.16, 1, 0.3, 1], mass: 1, stiffness: 170, damping: 14 };
    an.curves.push(c);
  }
  const names = $derived(curveNames(r));
  const LAYERS = ['bar', 'dock', 'widgets', 'launcher', 'notifications'];
  function toggleLayer(l: string) {
    const i = fx.blur_layers.indexOf(l);
    if (i >= 0) fx.blur_layers.splice(i, 1);
    else fx.blur_layers.push(l);
  }
</script>

{#snippet ver(v: number)}
  <span class="ver" class:no={!has(v)} title={has(v) ? tr(`Hyprland 0.${v} et plus`, `Hyprland 0.${v} and later`) : tr(`Ignoré : ${distroName} installe Hyprland 0.${minor}`, `Ignored: ${distroName} installs Hyprland 0.${minor}`)}>0.{v}+</span>
{/snippet}

<div class="banner" class:old={minor !== null && minor < 57}>
  <Icon name="sparkles" size={14} />
  {#if minor !== null}
    <span>{tr(`${distroName} installe Hyprland 0.${minor}.`, `${distroName} installs Hyprland 0.${minor}.`)}
      {#if minor < 57}{tr('Les réglages marqués d’une version plus récente sont ignorés.', 'Settings marked with a newer version are ignored.')}{:else}{tr('Tous les effets sont disponibles.', 'Every effect is available.')}{/if}</span>
  {:else}
    <span>{tr('Version de Hyprland inconnue pour cette version de la distribution.', 'Unknown Hyprland version for this release.')}</span>
  {/if}
</div>

<Section title={tr('Animations', 'Animations')}>
  <Toggle bind:checked={an.enabled} label={tr('Activer les animations', 'Enable animations')} />
  {#if an.enabled}
    <Row label={tr('Préréglage', 'Preset')}><Choice bind:value={an.preset} enumName="AnimPreset" /></Row>
    <Row label={tr('Ouverture', 'Window open')}><Choice bind:value={an.window} enumName="WindowAnim" /></Row>
    <Row label={tr('Espaces', 'Workspaces')}><Choice bind:value={an.workspace} enumName="WorkspaceAnim" /></Row>
    <Row label={tr('Panneaux', 'Panels')} hint={tr('Barre, dock, widgets, lanceur, notifications', 'Bar, dock, widgets, launcher, notifications')}><Choice bind:value={an.layers} enumName="LayerAnim" /></Row>
    <Row label={tr('Vitesse', 'Speed')}><Slider bind:value={an.speed} min={0.25} max={3} step={0.05} unit="×" /></Row>
    <Toggle bind:checked={an.border_loop} label={tr('Bordure au dégradé tournant', 'Looping gradient border')} />
    {#if an.border_loop}
      <Row label={tr('Un tour en', 'One turn in')}><Slider bind:value={an.border_loop_seconds} min={0.5} max={30} step={0.5} unit="s" /></Row>
      {#if w.border_active.length < 2 && !a.palette_from_wallpaper}
        <p class="warn">{tr('Il faut un dégradé de bordure (au moins deux couleurs).', 'It needs a border gradient (at least two colors).')}
          <button class="link" onclick={() => w.border_active.push(p.accent2)}>{tr('Ajouter une couleur', 'Add a color')}</button></p>
      {/if}
    {/if}
    <button class="btn" onclick={() => app.animTick++}><Icon name="play" size={14} /> {tr('Prévisualiser', 'Preview')}</button>
  {/if}
</Section>

{#if an.enabled && an.preset !== 'none'}
  <Section title={tr('Réglages par animation', 'Per-animation settings')} count={an.events.length || undefined}
    hint={tr('Remplace le préréglage pour une animation précise : durée, courbe, style, ou la couper.', 'Overrides the preset for one animation: duration, curve, style, or turn it off.')}>
    {#each an.events as e, i}
      {@const bad = !styleOk(e.leaf, e.style)}
      <div class="event" class:off={!e.enabled}>
        <div class="ev-head">
          <select bind:value={e.leaf} aria-label={tr('Animation', 'Animation')}>
            {#each LEAF_GROUPS as g}
              <optgroup label={tr(g.fr, g.en)}>{#each g.leaves as l}<option value={l}>{enumLabel(l, app.lang)}</option>{/each}</optgroup>
            {/each}
          </select>
          <Toggle bind:checked={e.enabled} />
          <button class="icon-btn" onclick={() => an.events.splice(i, 1)} title={tr('Retirer', 'Remove')}><Icon name="x" size={13} /></button>
        </div>
        {#if e.enabled}
          <Row label={tr('Durée', 'Duration')}><Slider bind:value={e.duration_ms} min={50} max={2000} step={10} unit="ms" /></Row>
          <Row label={tr('Courbe', 'Curve')}>
            <select bind:value={e.curve}>
              <option value="">{tr('Celle du préréglage', 'The preset’s')}</option>
              {#each names as n}<option value={n}>{n}</option>{/each}
            </select>
          </Row>
          {#if styleSuggestions(e.leaf).length}
            <Row label={tr('Style', 'Style')}>
              <input bind:value={e.style} list="styles-{i}" placeholder={tr('celui du préréglage', 'the preset’s')} class:bad spellcheck="false" />
              <datalist id="styles-{i}">{#each styleSuggestions(e.leaf) as s}<option value={s}></option>{/each}</datalist>
            </Row>
            {#if bad}<p class="warn">{tr('Style inconnu pour cette animation : celui du préréglage sera utilisé.', 'Unknown style for this animation: the preset’s will be used.')}</p>{/if}
          {/if}
        {/if}
      </div>
    {/each}
    <button class="btn" onclick={addEvent}><Icon name="plus" size={14} /> {tr('Régler une animation', 'Set an animation')}</button>
  </Section>

  <Section title={tr('Courbes', 'Curves')} count={an.curves.length || undefined} open={an.curves.length > 0}
    hint={tr('Tes propres courbes : Bézier (glisse les points) ou ressort (rebond physique, Hyprland 0.55+).', 'Your own curves: Bézier (drag the points) or spring (physical bounce, Hyprland 0.55+).')}>
    {#each an.curves as c, i}
      <div class="curve-item">
        <div class="ev-head">
          <input bind:value={c.name} class="mono" spellcheck="false" aria-label={tr('Nom', 'Name')} oninput={() => (c.name = c.name.replace(/[^A-Za-z0-9_]/g, ''))} />
          <Segmented bind:value={c.kind} options={[{ value: 'bezier', label: 'Bézier' }, { value: 'spring', label: tr('Ressort', 'Spring') }]} />
          <button class="icon-btn" onclick={() => an.curves.splice(i, 1)} title={tr('Retirer', 'Remove')}><Icon name="x" size={13} /></button>
        </div>
        <CurveEditor bind:curve={an.curves[i]} />
      </div>
    {/each}
    <button class="btn" onclick={addCurve}><Icon name="plus" size={14} /> {tr('Nouvelle courbe', 'New curve')}</button>
  </Section>
{/if}

<Section title={tr('Flou', 'Blur')}>
  <Toggle bind:checked={w.blur} label={tr('Flou derrière les fenêtres et panneaux transparents', 'Blur behind transparent windows and panels')} />
  {#if w.blur}
    <Row label={tr('Taille', 'Size')}><Slider bind:value={w.blur_size} min={1} max={20} /></Row>
    <Row label={tr('Passes', 'Passes')}><Slider bind:value={w.blur_passes} min={1} max={6} /></Row>
    <div class="lbl">{tr('Style du flou', 'Blur style')} {@render ver(57)}</div>
    <div class="styles">
      {#each app.enums.BlurStyle ?? [] as s}
        <button class="style" class:on={fx.blur_style === s} onclick={() => (fx.blur_style = s)} title={enumLabel(s, app.lang)}>
          <span class="sw" class:anim={ANIMATED.includes(s)} style="background:{swatch(s)}"></span>
          <span class="nm">{enumLabel(s, app.lang).replace(/ \(.*\)$/, '')}</span>
        </button>
      {/each}
    </div>
    {#if fx.blur_style !== 'classic'}
      <Row label={tr('Intensité', 'Intensity')}><Slider bind:value={fx.blur_intensity} min={0} max={3} step={0.05} unit="×" /></Row>
      {#if ANIMATED.includes(fx.blur_style)}<Row label={tr('Vitesse', 'Speed')}><Slider bind:value={fx.blur_speed} min={0.1} max={5} step={0.05} unit="×" /></Row>{/if}
    {/if}
    <Row label={tr('Grain', 'Noise')}><Slider bind:value={fx.blur_noise} min={0} max={0.2} step={0.001} /></Row>
    <Row label={tr('Contraste', 'Contrast')}><Slider bind:value={fx.blur_contrast} min={0} max={2} step={0.01} /></Row>
    <Row label={tr('Luminosité', 'Brightness')}><Slider bind:value={fx.blur_brightness} min={0} max={2} step={0.01} /></Row>
    <Row label={tr('Saturation', 'Vibrancy')}><Slider bind:value={fx.blur_vibrancy} min={0} max={1} step={0.01} /></Row>
    <Toggle bind:checked={fx.blur_xray} label={tr('Rayons X : les fenêtres flottantes montrent le fond d’écran', 'X-ray: floating windows show the wallpaper')} />
    <Toggle bind:checked={fx.blur_popups} label={tr('Flouter aussi les menus et popups', 'Blur menus and popups too')} />
    <div class="lbl">{tr('Surfaces floutées', 'Blurred surfaces')}</div>
    <div class="chips">
      {#each LAYERS as l}<button class="chip" class:on={fx.blur_layers.includes(l)} onclick={() => toggleLayer(l)}>{enumLabel(l, app.lang)}</button>{/each}
    </div>
  {/if}
</Section>

<Section title={tr('Lueur et ombres', 'Glow and shadows')}>
  <div class="line"><Toggle bind:checked={fx.glow} label={tr('Lueur des fenêtres', 'Window glow')} /> {@render ver(55)}</div>
  {#if fx.glow}
    <Row label={tr('Portée', 'Range')}><Slider bind:value={fx.glow_range} min={1} max={60} unit="px" /></Row>
    <Row label={tr('Couleur', 'Color')}>
      {#if fx.glow_color}<ColorField bind:value={fx.glow_color} /><button class="icon-btn" onclick={() => (fx.glow_color = '')} title={tr('Couleur d’accent', 'Accent color')}><Icon name="x" size={13} /></button>
      {:else}<button class="btn small" onclick={() => (fx.glow_color = p.accent)}>{tr('Accent (changer)', 'Accent (change)')}</button>{/if}
    </Row>
  {/if}
  <Toggle bind:checked={w.shadow} label={tr('Ombres', 'Shadows')} />
  {#if w.shadow}
    <Row label={tr('Portée', 'Range')}><Slider bind:value={w.shadow_range} min={2} max={80} unit="px" /></Row>
    <Row label={tr('Décalage X', 'Offset X')}><Slider bind:value={fx.shadow_offset[0]} min={-40} max={40} unit="px" /></Row>
    <Row label={tr('Décalage Y', 'Offset Y')}><Slider bind:value={fx.shadow_offset[1]} min={-40} max={40} unit="px" /></Row>
    <Row label={tr('Dureté', 'Hardness')}><Slider bind:value={fx.shadow_power} min={1} max={4} /></Row>
    <Row label={tr('Couleur', 'Color')}>
      {#if fx.shadow_color}<ColorField bind:value={fx.shadow_color} /><button class="icon-btn" onclick={() => (fx.shadow_color = '')} title={tr('Couleur du fond', 'Background color')}><Icon name="x" size={13} /></button>
      {:else}<button class="btn small" onclick={() => (fx.shadow_color = '#000000aa')}>{tr('Fond (changer)', 'Background (change)')}</button>{/if}
    </Row>
  {/if}
  <Toggle bind:checked={w.dim_inactive} label={tr('Assombrir les fenêtres inactives', 'Dim inactive windows')} />
  {#if w.dim_inactive}<Row label={tr('Force', 'Strength')}><Slider bind:value={fx.dim_strength} min={0} max={1} step={0.01} /></Row>{/if}
</Section>

<Section title={tr('Formes et mouvement', 'Shapes and motion')}>
  <Row label={tr('Forme des coins', 'Corner shape')} hint={tr('2 = arrondi, 3–4 = squircle (comme les téléphones)', '2 = round, 3–4 = squircle (like phones)')}>
    <Slider bind:value={fx.rounding_power} min={1} max={6} step={0.1} />
  </Row>
  <div class="line"><Toggle bind:checked={fx.wobble} label={tr('Fenêtres élastiques (gelée)', 'Wobbly windows (jelly)')} /> {@render ver(57)}</div>
  {#if fx.wobble}<Row label={tr('Élasticité', 'Wobbliness')}><Slider bind:value={fx.wobble_intensity} min={0.05} max={1} step={0.01} /></Row>{/if}
  <div class="line"><Toggle bind:checked={fx.motion_blur} label={tr('Flou de mouvement', 'Motion blur')} /> {@render ver(57)}</div>
  <Toggle bind:checked={w.snap} label={tr('Aimanter les fenêtres flottantes (bords et autres fenêtres)', 'Snap floating windows (edges and other windows)')} />
</Section>

<style>
  .banner { display: flex; gap: 8px; align-items: flex-start; margin: 10px 12px 2px; padding: 8px 10px; border-radius: var(--r); background: var(--accent-bg); border: 1px solid var(--accent-line); font-size: 11.5px; color: var(--fg-2); }
  .banner.old { background: rgba(242, 201, 76, 0.08); border-color: rgba(242, 201, 76, 0.35); }
  .ver { display: inline-block; margin-left: 4px; padding: 0 5px; border-radius: 999px; font-size: 10px; line-height: 15px; color: var(--accent-2); border: 1px solid var(--accent-line); vertical-align: middle; }
  .ver.no { color: var(--warn); border-color: rgba(242, 201, 76, 0.45); text-decoration: line-through; }
  .line { display: flex; align-items: center; gap: 4px; }
  .lbl { font-size: 11.5px; color: var(--fg-2); margin-top: 4px; }
  .styles { display: grid; grid-template-columns: repeat(4, 1fr); gap: 6px; }
  .style { display: flex; flex-direction: column; gap: 3px; padding: 3px; border-radius: var(--r); border: 1px solid var(--line); background: var(--bg-0); cursor: pointer; color: var(--fg-2); }
  .style.on { border-color: var(--accent); box-shadow: var(--ring); }
  .sw { height: 30px; border-radius: 4px; background-size: 200% 200% !important; }
  .sw.anim { animation: drift 6s linear infinite alternate; }
  @keyframes drift { from { background-position: 0% 50%; } to { background-position: 100% 50%; } }
  .nm { font-size: 10px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .chips { display: flex; flex-wrap: wrap; gap: 4px; }
  .chip { padding: 3px 9px; border-radius: 999px; border: 1px solid var(--line-2); background: var(--bg-2); color: var(--fg-2); font-size: 11.5px; cursor: pointer; }
  .chip.on { background: var(--accent-bg); border-color: var(--accent-line); color: var(--fg); }
  .event, .curve-item { display: flex; flex-direction: column; gap: 6px; padding: 8px; border-radius: var(--r); border: 1px solid var(--line); background: var(--bg-0); }
  .event.off { opacity: 0.65; }
  .ev-head { display: flex; align-items: center; gap: 8px; }
  .ev-head select, .ev-head input { flex: 1; min-width: 0; }
  .ev-head :global(.seg) { flex: 0 0 auto; }
  input.bad { border-color: var(--warn) !important; }
  .warn { margin: 0; font-size: 11px; color: var(--warn); }
  .link { border: 0; background: none; color: var(--accent-2); cursor: pointer; padding: 0; font-size: 11px; text-decoration: underline; }
  .btn { display: inline-flex; align-items: center; justify-content: center; gap: 6px; padding: 7px 10px; border-radius: var(--r); border: 1px solid var(--line-2); background: var(--bg-2); color: var(--fg); cursor: pointer; font-size: 12.5px; }
  .btn.small { padding: 4px 8px; font-size: 12px; }
  .icon-btn { border: 0; background: transparent; color: var(--muted); cursor: pointer; display: flex; align-items: center; flex: 0 0 auto !important; }
</style>
