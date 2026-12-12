<script lang="ts">
  import Section from '../ui/Section.svelte';
  import Row from '../ui/Row.svelte';
  import Choice from '../ui/Choice.svelte';
  import Icon from '../Icon.svelte';
  import { app, tr } from '../../lib/state.svelte';
  import { startDrag } from '../../lib/drag.svelte';
  import { WIDGETS, newWidgetId } from '../../lib/modules';
  import WidgetOption from './WidgetOption.svelte';
  import { alignSelection, boxOf, duplicateSelection, fitSelectionToGrid, mirrorSelection, selectOnly, setBox } from '../../lib/arrange';

  const r = $derived(app.recipe);
  const selected = $derived(app.selected?.kind === 'widget' ? r.widgets.find((w) => w.id === (app.selected as any).id) : undefined);
  const comps = $derived(app.preview?.components);
  const name = (k: string) => (app.lang === 'fr' ? WIDGETS[k]?.fr : WIDGETS[k]?.en) ?? k;

  function add(kind: string) {
    const d = WIDGETS[kind];
    const id = newWidgetId(r, kind);
    const n = r.widgets.length;
    r.widgets.push({ id, kind, style: 'glass', options: {}, w: d.w, h: d.h, x: Math.min(0.02 + (n % 5) * 0.18, 1 - d.w), y: Math.min(0.08 + Math.floor(n / 5) * 0.22, 1 - d.h) });
    selectOnly(id);
  }
</script>

<Section title={tr('Ajouter un widget', 'Add a widget')} hint={tr('Glisse un widget sur le bureau, ou clique pour l’ajouter. Déplace-le et redimensionne-le directement dans l’aperçu.', 'Drag a widget onto the desktop, or click to add it. Move and resize it directly in the preview.')}>
  {#if comps?.quickshell_missing}
    <p class="warn"><Icon name="alert" size={14} /> {tr('Les widgets utilisent Quickshell, indisponible sur cette distribution : ils ne seront pas installés.', 'Widgets use Quickshell, which is not available on this distribution: they will not be installed.')}</p>
  {/if}
  <div class="kinds">
    {#each Object.keys(WIDGETS) as k}
      <button class="kind" onpointerdown={(e) => startDrag(e, { type: 'widget-kind', payload: k, label: name(k) })} onclick={() => add(k)}>
        <Icon name={WIDGETS[k].icon} size={20} />
        <span>{name(k)}</span>
      </button>
    {/each}
  </div>
</Section>

{#if selected}
  <Section title={`${tr('Widget', 'Widget')} · ${name(selected.kind)}`}>
    <Row label={tr('Style', 'Style')}><Choice bind:value={selected.style} enumName="WidgetStyle" /></Row>
    {#each app.widgets.kinds[selected.kind]?.options ?? [] as spec (selected.id + spec.key)}
      <WidgetOption widget={selected} {spec} />
    {/each}
  </Section>
  <Section title={tr('Carte', 'Card')} hint={tr('Le cadre du widget : arrondi, fond, couleur, marges, taille du texte.', 'The widget’s frame: corners, background, color, padding, text size.')}>
    {#each app.widgets.common as spec (selected.id + spec.key)}
      <WidgetOption widget={selected} {spec} />
    {/each}
  </Section>
  <Section title={tr('Position et taille', 'Position and size')} hint={tr('En pixels d’un écran 1920 × 1080 : le widget garde ses proportions sur les autres écrans. Glisse-le dans l’aperçu, avec la grille (G) et les guides.', 'In pixels of a 1920 × 1080 screen: the widget keeps its proportions on other screens. Drag it in the preview, with the grid (G) and guides.')}>
    {@const b = boxOf(selected)}
    <div class="px">
      {#each [['x', 'X'], ['y', 'Y'], ['w', tr('Larg.', 'W')], ['h', tr('Haut.', 'H')]] as [k, label] (k)}
        <label>
          <span>{label}</span>
          <input
            type="number"
            step="1"
            value={Math.round(b[k as keyof typeof b])}
            onchange={(e) => {
              const v = parseFloat((e.target as HTMLInputElement).value);
              if (!Number.isNaN(v)) setBox(selected!, { ...boxOf(selected!), [k]: v });
            }}
          />
        </label>
      {/each}
    </div>
    <div class="arrange">
      <button onclick={() => alignSelection('hcenter')} title={tr('Centrer horizontalement sur l’écran', 'Center horizontally on the screen')}><Icon name="alignHCenter" size={15} /></button>
      <button onclick={() => alignSelection('vcenter')} title={tr('Centrer verticalement sur l’écran', 'Center vertically on the screen')}><Icon name="alignVCenter" size={15} /></button>
      <button onclick={fitSelectionToGrid} title={tr('Caler sur la grille', 'Fit to the grid')}><Icon name="fitGrid" size={15} /></button>
      <button onclick={mirrorSelection} title={tr('Retourner (symétrie gauche / droite)', 'Flip (left / right symmetry)')}><Icon name="mirror" size={15} /></button>
      <button onclick={() => duplicateSelection('mirror')} title={tr('Copie symétrique', 'Symmetric copy')}><Icon name="split" size={15} /></button>
      <button onclick={() => duplicateSelection()} title={tr('Dupliquer (Ctrl+D)', 'Duplicate (Ctrl+D)')}><Icon name="copy" size={15} /></button>
    </div>
    <div class="acts">
      <button class="ghost" onclick={() => { selected!.options = {}; }}>
        <Icon name="undo" size={14} /> {tr('Réglages par défaut', 'Default settings')}
      </button>
      <button class="danger" onclick={() => { r.widgets = r.widgets.filter((w) => w.id !== selected!.id); app.selected = null; }}>
        <Icon name="trash" size={14} /> {tr('Supprimer', 'Delete')}
      </button>
    </div>
  </Section>
{/if}

<Section title={tr('Sur le bureau', 'On the desktop')}>
  {#each r.widgets as w (w.id)}
    <button class="item" class:on={selected?.id === w.id} onclick={() => selectOnly(w.id)}>
      <Icon name={WIDGETS[w.kind]?.icon ?? 'widgets'} size={15} /> <span>{name(w.kind)}</span><small>{w.id}</small>
    </button>
  {:else}
    <p class="muted">{tr('Aucun widget pour l’instant.', 'No widget yet.')}</p>
  {/each}
</Section>

<style>
  .warn { display: flex; gap: 6px; align-items: flex-start; margin: 0; color: var(--warn); font-size: 12px; line-height: 1.4; }
  .kinds { display: grid; grid-template-columns: repeat(3, 1fr); gap: 6px; }
  .kind { display: flex; flex-direction: column; align-items: center; gap: 6px; padding: 10px 4px; border-radius: var(--r); border: 1px solid var(--line); background: var(--bg-2); color: var(--fg); cursor: grab; font-size: 11.5px; text-align: center; user-select: none; }
  .kind:hover { border-color: var(--accent); }
  .item { display: flex; align-items: center; gap: 8px; padding: 6px 8px; border-radius: var(--r); border: 1px solid transparent; background: transparent; color: var(--fg); cursor: pointer; text-align: left; font-size: 12.5px; }
  .item span { flex: 1; }
  .item small { color: var(--muted); }
  .item.on { border-color: var(--accent); background: var(--bg-2); }
  .muted { color: var(--muted); font-size: 12px; margin: 0; }
  .acts { display: flex; gap: 6px; }
  .px { display: grid; grid-template-columns: repeat(4, 1fr); gap: 6px; }
  .px label { display: flex; flex-direction: column; gap: 3px; font-size: 10.5px; color: var(--muted); }
  .px input { width: 100%; min-width: 0; font-variant-numeric: tabular-nums; }
  .arrange { display: flex; gap: 2px; padding: 2px; border: 1px solid var(--line); border-radius: var(--r); }
  .arrange button { flex: 1; height: 26px; display: grid; place-items: center; border: 0; border-radius: 4px; background: transparent; color: var(--fg-2); cursor: pointer; }
  .arrange button:hover { background: var(--bg-3); color: var(--fg); }
  .acts > button { flex: 1; }
  .ghost { display: flex; align-items: center; justify-content: center; gap: 6px; padding: 7px; border-radius: var(--r); border: 1px solid var(--line-2); background: transparent; color: var(--fg-2); cursor: pointer; }
  .ghost:hover { color: var(--fg); border-color: var(--accent); }
  .danger { display: flex; align-items: center; justify-content: center; gap: 6px; padding: 7px; border-radius: var(--r); border: 1px solid color-mix(in srgb, var(--err) 50%, transparent); background: transparent; color: var(--err); cursor: pointer; }
</style>
