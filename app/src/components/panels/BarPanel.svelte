<script lang="ts">
  import Section from '../ui/Section.svelte';
  import Row from '../ui/Row.svelte';
  import Choice from '../ui/Choice.svelte';
  import Toggle from '../ui/Toggle.svelte';
  import Slider from '../ui/Slider.svelte';
  import Icon from '../Icon.svelte';
  import { app, tr } from '../../lib/state.svelte';
  import { drag, dropzone, dropIndex, startDrag } from '../../lib/drag.svelte';
  import { MODULES, placeModule, type Zone } from '../../lib/modules';

  const r = $derived(app.recipe);
  const b = $derived(r.bar);
  const used = $derived(new Set([...b.left, ...b.center, ...b.right]));
  const available = $derived(Object.keys(MODULES).filter((m) => !used.has(m)));
  const ZONES: [Zone, string, string][] = [['left', 'Gauche', 'Left'], ['center', 'Centre', 'Center'], ['right', 'Droite', 'Right']];
  let zoneEls: Record<string, HTMLElement> = $state({});

  const name = (m: string) => (app.lang === 'fr' ? MODULES[m]?.fr : MODULES[m]?.en) ?? m;
  const comps = $derived(app.preview?.components);
</script>

<Section title={tr('Barre', 'Bar')}>
  <Toggle bind:checked={b.enabled} label={tr('Afficher une barre de statut', 'Show a status bar')} />
  {#if b.enabled}
    <Row label={tr('Moteur', 'Engine')}><Choice bind:value={b.engine} enumName="BarEngine" /></Row>
    {#if comps && b.engine === 'quickshell' && comps.bar_engine === 'waybar'}
      <p class="warn"><Icon name="alert" size={14} /> {tr('Quickshell n’est pas disponible sur cette distribution : Waybar sera utilisé.', 'Quickshell is not available on this distribution: Waybar will be used.')}</p>
    {/if}
    <Row label={tr('Position', 'Position')}><Choice bind:value={b.position} enumName="Edge" /></Row>
    <Row label={tr('Style', 'Style')}><Choice bind:value={b.style} enumName="BarStyle" /></Row>
    {#if b.style === 'frame' && comps && comps.bar_engine !== 'quickshell'}
      <p class="warn"><Icon name="alert" size={14} /> {tr('Le cadre est dessiné par Quickshell : avec Waybar, la barre reste pleine.', 'The frame is drawn by Quickshell: with Waybar the bar stays solid.')}</p>
    {/if}
    <Row label={b.position === 'left' || b.position === 'right' ? tr('Largeur', 'Width') : tr('Hauteur', 'Height')}><Slider bind:value={b.height} min={20} max={64} unit="px" /></Row>
    {#if b.style === 'frame'}
      <Row label={tr('Épaisseur du cadre', 'Frame thickness')}><Slider bind:value={b.frame} min={2} max={40} unit="px" /></Row>
    {:else}
      <Row label={tr('Marge', 'Margin')}><Slider bind:value={b.margin} min={0} max={30} unit="px" /></Row>
    {/if}
    {#if b.style !== 'pills' && b.style !== 'minimal'}
      <Row label={tr('Opacité du fond', 'Background opacity')}><Slider bind:value={b.opacity} min={0} max={1} step={0.01} /></Row>
    {/if}
    {#if b.style !== 'minimal'}
      <Row label={tr('Texture', 'Texture')}><Choice bind:value={b.texture} enumName="Texture" /></Row>
      {#if b.texture !== 'none'}
        <Row label={tr('Force de la texture', 'Texture strength')}><Slider bind:value={b.texture_strength} min={0} max={1} step={0.05} /></Row>
      {/if}
    {/if}
    <Toggle bind:checked={b.clock_24h} label={tr('Horloge 24 h', '24-hour clock')} />
    <Row label={tr('Ville (météo)', 'City (weather)')}><input bind:value={b.weather_city} placeholder={tr('automatique', 'automatic')} /></Row>
  {/if}
</Section>

{#if b.enabled}
  <Section title={tr('Modules', 'Modules')} hint={tr('Glisse les modules entre les zones, ou directement sur la barre de l’aperçu. Glisse un module hors de la barre pour le retirer.', 'Drag modules between zones, or straight onto the preview bar. Drag a module out of the bar to remove it.')}>
    {#each ZONES as [zone, fr, en]}
      <div class="zone-label">{tr(fr, en)}</div>
      <div
        class="zone"
        class:over={drag.over != null && drag.over === zoneEls[zone]}
        bind:this={zoneEls[zone]}
        use:dropzone={{ accept: ['bar-module'], onDrop: (d, pos) => placeModule(r.bar, d.payload.module, zone, dropIndex(pos.el, pos.x, pos.y), d.payload.from) }}
      >
        {#each b[zone] as m, i (m + i)}
          <div class="chip" data-index={i} onpointerdown={(e) => startDrag(e, { type: 'bar-module', payload: { module: m, from: { zone, index: i } }, label: name(m) })} role="button" tabindex="0">
            <Icon name={MODULES[m]?.icon ?? 'info'} size={13} /> {name(m)}
            <button class="x" onpointerdown={(e) => e.stopPropagation()} onclick={() => b[zone].splice(i, 1)} aria-label="remove"><Icon name="x" size={11} /></button>
          </div>
        {/each}
        {#if !b[zone].length}<span class="empty">{tr('vide', 'empty')}</span>{/if}
      </div>
    {/each}

    <div class="zone-label">{tr('Disponibles', 'Available')}</div>
    <div class="zone palette" use:dropzone={{ accept: ['bar-module'], onDrop: (d) => d.payload.from && b[d.payload.from.zone as Zone].splice(d.payload.from.index, 1) }}>
      {#each available as m}
        <div class="chip ghost" onpointerdown={(e) => startDrag(e, { type: 'bar-module', payload: { module: m }, label: name(m) })} role="button" tabindex="0">
          <Icon name={MODULES[m].icon} size={13} /> {name(m)}
        </div>
      {/each}
    </div>
  </Section>
{/if}

<style>
  .warn { display: flex; gap: 6px; align-items: flex-start; margin: 0; color: var(--warn); font-size: 12px; line-height: 1.4; }
  .zone-label { font-size: 11.5px; color: var(--muted); margin-top: 2px; }
  .zone { display: flex; flex-wrap: wrap; gap: 5px; min-height: 34px; padding: 6px; border-radius: var(--r); border: 1px dashed var(--line-2); background: var(--bg-2); align-items: center; }
  .zone.over { border-color: var(--accent); background: color-mix(in srgb, var(--accent) 12%, var(--bg-2)); }
  .zone.palette { border-style: solid; border-color: var(--line); }
  .chip { display: inline-flex; align-items: center; gap: 5px; padding: 4px 6px 4px 8px; border-radius: var(--r); background: var(--chip); font-size: 12px; cursor: grab; user-select: none; }
  .chip.ghost { background: transparent; border: 1px solid var(--line-2); padding-right: 8px; }
  .x { border: 0; background: transparent; color: var(--muted); cursor: pointer; display: flex; padding: 1px; }
  .empty { color: var(--muted); font-size: 11.5px; padding: 0 4px; }
</style>
