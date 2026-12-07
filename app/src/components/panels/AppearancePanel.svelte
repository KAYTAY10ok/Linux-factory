<script lang="ts">
  import Section from '../ui/Section.svelte';
  import Row from '../ui/Row.svelte';
  import Choice from '../ui/Choice.svelte';
  import Toggle from '../ui/Toggle.svelte';
  import Slider from '../ui/Slider.svelte';
  import ColorField from '../ui/ColorField.svelte';
  import Segmented from '../ui/Segmented.svelte';
  import Icon from '../Icon.svelte';
  import { app, palette, toast, tr, wallpaperUrl } from '../../lib/state.svelte';
  import { call, isTauri, pickFile } from '../../lib/api';
  import type { Palette } from '../../lib/types';

  const r = $derived(app.recipe);
  const a = $derived(r.appearance);
  const w = $derived(a.windows);

  let thumbs: Record<string, string> = $state({});
  $effect(() => {
    for (const wp of app.catalog?.wallpapers ?? []) wallpaperUrl(`builtin:${wp.id}`).then((u) => (thumbs[wp.id] = u));
  });

  async function chooseImage() {
    const path = await pickFile({ title: tr('Choisir une image', 'Choose an image'), filters: [{ name: 'Images', extensions: ['png', 'jpg', 'jpeg', 'webp', 'svg'] }] });
    if (path) a.wallpaper = path;
  }
  async function chooseFetchImage() {
    const path = await pickFile({ title: tr('Image pour fastfetch', 'Image for fastfetch'), filters: [{ name: 'Images', extensions: ['png', 'jpg', 'jpeg', 'webp'] }] });
    if (path) a.terminal.fastfetch_image = path;
  }
  async function extract() {
    try {
      const p = await call<Palette>('palette_from_wallpaper', { source: a.wallpaper, dark: a.dark });
      a.colors = { ...p, terminal: [] };
      a.palette_from_wallpaper = false;
      toast(tr('Palette extraite : tu peux maintenant l’ajuster', 'Palette extracted: you can now fine-tune it'), 'ok');
    } catch (e) {
      toast(String(e), 'error');
    }
  }
  const COLOR_KEYS: [Exclude<keyof Palette, 'terminal'>, string, string][] = [
    ['background', 'Fond', 'Background'],
    ['surface', 'Surface', 'Surface'],
    ['foreground', 'Texte', 'Text'],
    ['muted', 'Texte discret', 'Muted text'],
    ['accent', 'Accent', 'Accent'],
    ['accent2', 'Accent 2', 'Accent 2'],
    ['urgent', 'Alerte', 'Urgent'],
  ];
  const effective = $derived(palette());
</script>

<Section title={tr('Fond d’écran', 'Wallpaper')} hint={isTauri ? tr('Astuce : glisse une image depuis ton explorateur de fichiers sur la fenêtre.', 'Tip: drag an image from your file manager onto the window.') : ''}>
  <div class="walls">
    {#each app.catalog?.wallpapers ?? [] as wp}
      <button class="wall" class:on={a.wallpaper === `builtin:${wp.id}`} style="background-image:url({thumbs[wp.id] ?? ''})" title={wp.name} onclick={() => (a.wallpaper = `builtin:${wp.id}`)}></button>
    {/each}
    <button class="wall add" class:on={!a.wallpaper.startsWith('builtin:')} onclick={chooseImage} title={tr('Mon image…', 'My image…')}><Icon name="image" size={20} /></button>
  </div>
  {#if !a.wallpaper.startsWith('builtin:')}<Row label={tr('Fichier', 'File')}><input bind:value={a.wallpaper} spellcheck="false" /></Row>{/if}
</Section>

<Section title={tr('Couleurs', 'Colors')}>
  <Segmented bind:value={a.dark} options={[{ value: true, label: tr('Sombre', 'Dark') }, { value: false, label: tr('Clair', 'Light') }]} />
  <Toggle bind:checked={a.palette_from_wallpaper} label={tr('Générer depuis le fond d’écran (style pywal)', 'Generate from the wallpaper (pywal style)')} />
  {#if a.palette_from_wallpaper}
    <div class="sw-row">
      {#each COLOR_KEYS as [k]}<span style="background:{effective[k]}" title={String(k)}></span>{/each}
    </div>
    <button class="btn" onclick={extract}><Icon name="palette" size={14} /> {tr('Figer et ajuster cette palette', 'Freeze and tweak this palette')}</button>
  {:else}
    {#each COLOR_KEYS as [k, fr, en]}
      <Row label={tr(fr, en)}><ColorField bind:value={a.colors[k]} /></Row>
    {/each}
    <button class="btn" onclick={extract}><Icon name="sparkles" size={14} /> {tr('Extraire du fond d’écran', 'Extract from wallpaper')}</button>
  {/if}
</Section>

<Section title={tr('Fenêtres', 'Windows')}>
  <Row label={tr('Disposition', 'Layout')}><Choice bind:value={w.layout} enumName="Layout" /></Row>
  <Row label={tr('Coins', 'Corners')}>
    <Segmented bind:value={w.rounding} options={[{ value: 0, label: tr('Carrés', 'Square') }, { value: 6, label: '6' }, { value: 12, label: '12' }, { value: 18, label: '18' }]} />
  </Row>
  <Row label={tr('Arrondi', 'Radius')}><Slider bind:value={w.rounding} min={0} max={30} unit="px" /></Row>
  <Row label={tr('Bordure', 'Border')}><Slider bind:value={w.border_width} min={0} max={8} unit="px" /></Row>
  <Row label={tr('Espace intérieur', 'Inner gaps')}><Slider bind:value={w.gaps_in} min={0} max={30} unit="px" /></Row>
  <Row label={tr('Marge extérieure', 'Outer gaps')}><Slider bind:value={w.gaps_out} min={0} max={60} unit="px" /></Row>
  <Row label={tr('Bordure active', 'Active border')} stack>
    <div class="grad">
      {#each w.border_active as _, i}
        <div class="grad-item">
          <ColorField bind:value={w.border_active[i]} />
          {#if w.border_active.length > 1}<button class="icon-btn" onclick={() => w.border_active.splice(i, 1)}><Icon name="x" size={13} /></button>{/if}
        </div>
      {/each}
      {#if w.border_active.length < 4}<button class="btn small" onclick={() => w.border_active.push(effective.accent2)}><Icon name="plus" size={13} /> {tr('Dégradé', 'Gradient')}</button>{/if}
    </div>
  </Row>
  {#if w.border_active.length > 1}<Row label={tr('Angle', 'Angle')}><Slider bind:value={w.border_angle} min={0} max={360} unit="°" /></Row>{/if}
  <Row label={tr('Bordure inactive', 'Inactive border')}><ColorField bind:value={w.border_inactive} /></Row>
  <Row label={tr('Opacité active', 'Active opacity')}><Slider bind:value={w.opacity_active} min={0.3} max={1} step={0.01} /></Row>
  <Row label={tr('Opacité inactive', 'Inactive opacity')}><Slider bind:value={w.opacity_inactive} min={0.3} max={1} step={0.01} /></Row>
  <Toggle bind:checked={w.blur} label={tr('Flou d’arrière-plan', 'Background blur')} />
  {#if w.blur}
    <Row label={tr('Taille du flou', 'Blur size')}><Slider bind:value={w.blur_size} min={1} max={20} /></Row>
    <Row label={tr('Passes', 'Passes')}><Slider bind:value={w.blur_passes} min={1} max={6} /></Row>
  {/if}
  <Toggle bind:checked={w.shadow} label={tr('Ombres', 'Shadows')} />
  {#if w.shadow}<Row label={tr('Portée', 'Range')}><Slider bind:value={w.shadow_range} min={2} max={60} unit="px" /></Row>{/if}
  <Toggle bind:checked={w.dim_inactive} label={tr('Assombrir les fenêtres inactives', 'Dim inactive windows')} />
</Section>

<Section title={tr('Animations et transitions', 'Animations and transitions')}>
  <Toggle bind:checked={a.animations.enabled} label={tr('Activer les animations', 'Enable animations')} />
  {#if a.animations.enabled}
    <Row label={tr('Style', 'Style')}><Choice bind:value={a.animations.preset} enumName="AnimPreset" /></Row>
    <Row label={tr('Ouverture', 'Window open')}><Choice bind:value={a.animations.window} enumName="WindowAnim" /></Row>
    <Row label={tr('Espaces', 'Workspaces')}><Choice bind:value={a.animations.workspace} enumName="WorkspaceAnim" /></Row>
    <Row label={tr('Vitesse', 'Speed')}><Slider bind:value={a.animations.speed} min={0.25} max={3} step={0.05} unit="×" /></Row>
    <button class="btn" onclick={() => app.animTick++}><Icon name="play" size={14} /> {tr('Prévisualiser', 'Preview')}</button>
  {/if}
</Section>

<Section title={tr('Polices', 'Fonts')}>
  <Row label={tr('Interface', 'Interface')}><input bind:value={a.fonts.ui} list="ui-fonts" /></Row>
  <Row label={tr('Taille', 'Size')}><Slider bind:value={a.fonts.ui_size} min={8} max={18} unit="pt" /></Row>
  <Row label={tr('Terminal', 'Terminal')}><input bind:value={a.fonts.mono} list="mono-fonts" /></Row>
  <Row label={tr('Taille', 'Size')}><Slider bind:value={a.fonts.mono_size} min={8} max={20} unit="pt" /></Row>
  <datalist id="ui-fonts">{#each ['Inter', 'Noto Sans', 'Cantarell', 'Roboto', 'JetBrainsMono Nerd Font'] as f}<option value={f}></option>{/each}</datalist>
  <datalist id="mono-fonts">{#each ['JetBrainsMono Nerd Font', 'FiraCode Nerd Font', 'Hack Nerd Font', 'CaskaydiaCove Nerd Font', 'Iosevka Nerd Font'] as f}<option value={f}></option>{/each}</datalist>
</Section>

<Section title={tr('Terminal et fastfetch', 'Terminal and fastfetch')} open={false}>
  <Row label={tr('Opacité', 'Opacity')}><Slider bind:value={a.terminal.opacity} min={0.3} max={1} step={0.01} /></Row>
  <Row label={tr('Marges', 'Padding')}><Slider bind:value={a.terminal.padding} min={0} max={40} unit="px" /></Row>
  <Row label={tr('Logo', 'Logo')}><Choice bind:value={a.terminal.fastfetch_logo} enumName="FastfetchLogo" /></Row>
  {#if a.terminal.fastfetch_logo === 'image'}
    <Row label={tr('Image', 'Image')}>
      <input bind:value={a.terminal.fastfetch_image} placeholder="builtin:crimson" spellcheck="false" />
      <button class="icon-btn" onclick={chooseFetchImage}><Icon name="open" size={15} /></button>
    </Row>
  {/if}
  <Row label={tr('Style', 'Style')}><Choice bind:value={a.terminal.fastfetch_style} enumName="FastfetchStyle" /></Row>
  <Toggle bind:checked={a.terminal.fetch_on_open} label={tr('Afficher fastfetch à chaque terminal', 'Show fastfetch in every terminal')} />
</Section>

<Section title={tr('Icônes et curseur', 'Icons and cursor')} open={false}>
  <Row label={tr('Icônes', 'Icons')}><input bind:value={a.icons.icon_theme} list="icon-themes" /></Row>
  <Row label="GTK"><input bind:value={a.icons.gtk_theme} list="gtk-themes" /></Row>
  <Row label={tr('Curseur', 'Cursor')}><input bind:value={a.icons.cursor_theme} list="cursors" /></Row>
  <Row label={tr('Taille', 'Size')}><Slider bind:value={a.icons.cursor_size} min={16} max={64} unit="px" /></Row>
  <datalist id="icon-themes">{#each ['Papirus-Dark', 'Papirus', 'Adwaita'] as f}<option value={f}></option>{/each}</datalist>
  <datalist id="gtk-themes">{#each ['Adwaita-dark', 'Adwaita'] as f}<option value={f}></option>{/each}</datalist>
  <datalist id="cursors">{#each ['breeze_cursors', 'Adwaita'] as f}<option value={f}></option>{/each}</datalist>
</Section>

<Section title={tr('Démarrage', 'Boot')} open={false}>
  <Toggle bind:checked={a.boot.plymouth} label={tr('Écran de démarrage animé (Plymouth)', 'Animated boot screen (Plymouth)')} />
  {#if a.boot.plymouth}<Row label={tr('Thème', 'Theme')}><input bind:value={a.boot.plymouth_theme} list="ply" /></Row>{/if}
  <datalist id="ply">{#each ['spinner', 'bgrt', 'tribar', 'script'] as f}<option value={f}></option>{/each}</datalist>
  <Toggle bind:checked={a.boot.quiet} label={tr('Démarrage silencieux', 'Quiet boot')} />
</Section>

<style>
  .walls { display: grid; grid-template-columns: repeat(3, 1fr); gap: 6px; }
  .wall { aspect-ratio: 16 / 10; border-radius: var(--r); border: 2px solid transparent; background-size: cover; background-position: center; cursor: pointer; background-color: var(--bg-2); color: var(--fg-2); display: grid; place-items: center; }
  .wall.on { border-color: var(--accent); }
  .wall.add { border: 1px dashed var(--line-2); }
  .sw-row { display: flex; gap: 4px; }
  .sw-row span { flex: 1; height: 22px; border-radius: var(--r); border: 1px solid rgba(255, 255, 255, 0.1); }
  .btn { display: inline-flex; align-items: center; justify-content: center; gap: 6px; padding: 7px 10px; border-radius: var(--r); border: 1px solid var(--line-2); background: var(--bg-2); color: var(--fg); cursor: pointer; font-size: 12.5px; }
  .btn.small { padding: 4px 8px; font-size: 12px; }
  .grad { display: flex; flex-direction: column; gap: 6px; }
  .grad-item { display: flex; align-items: center; gap: 6px; }
  .icon-btn { border: 0; background: transparent; color: var(--muted); cursor: pointer; display: flex; align-items: center; flex: 0 0 auto !important; }
</style>
