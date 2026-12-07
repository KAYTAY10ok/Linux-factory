<script lang="ts">
  import Section from '../ui/Section.svelte';
  import Row from '../ui/Row.svelte';
  import Toggle from '../ui/Toggle.svelte';
  import Slider from '../ui/Slider.svelte';
  import Segmented from '../ui/Segmented.svelte';
  import Icon from '../Icon.svelte';
  import { allApps, app, tr } from '../../lib/state.svelte';
  import { startDrag } from '../../lib/drag.svelte';

  const r = $derived(app.recipe);
  const sel = $derived(app.selected?.kind === 'window' ? (app.selected as any).index as number : -1);
  const s = $derived(sel >= 0 ? r.startup[sel] : undefined);

  // Classic "rice" programs + terminal tools from the chosen packs.
  const presets = $derived.by(() => {
    const base = ['fastfetch', 'btop', 'cava', 'cmatrix', 'tty-clock -c -s', 'cbonsai -l -i', 'nvim'];
    const fromPacks = allApps().filter((id) => app.catalog?.apps[id]?.terminal).map((id) => app.catalog!.apps[id].command ?? id);
    return Array.from(new Set([...base, ...fromPacks]));
  });
  const guiApps = $derived(allApps().filter((id) => app.catalog?.apps[id] && !app.catalog.apps[id].terminal && !app.catalog.apps[id].hidden));

  function add(command: string, terminal: boolean) {
    r.startup.push({ command, terminal, keep_shell: true, workspace: app.workspace, placement: 'tile', x: 0.3, y: 0.25, w: 0.4, h: 0.45 });
    app.selected = { kind: 'window', index: r.startup.length - 1 };
  }
</script>

<Section title={tr('Scène de démarrage', 'Startup scene')} hint={tr('Les fenêtres ouvertes à la connexion, comme sur les captures « rice » : fastfetch, btop, cava, horloge… Glisse-les sur le bureau ou clique pour les ajouter à l’espace affiché.', 'Windows opened at login, like the "rice" screenshots: fastfetch, btop, cava, clock… Drag them onto the desktop or click to add them to the shown workspace.')}>
  <div class="label">{tr('Programmes de terminal', 'Terminal programs')}</div>
  <div class="chips">
    {#each presets as c}
      <button class="chip" onpointerdown={(e) => startDrag(e, { type: 'startup-app', payload: { command: c, terminal: true }, label: c })} onclick={() => add(c, true)}>
        <Icon name="terminal" size={13} /> {c.split(' ')[0]}
      </button>
    {/each}
  </div>
  {#if guiApps.length}
    <div class="label">{tr('Applications', 'Apps')}</div>
    <div class="chips">
      {#each guiApps as id}
        {@const a = app.catalog!.apps[id]}
        <button class="chip" onpointerdown={(e) => startDrag(e, { type: 'startup-app', payload: { command: a.command ?? id, terminal: false }, label: a.name })} onclick={() => add(a.command ?? id, false)}>
          <Icon name="window" size={13} /> {a.name}
        </button>
      {/each}
    </div>
  {/if}
</Section>

{#if s}
  <Section title={`${tr('Fenêtre', 'Window')} · ${s.command.split(' ')[0]}`}>
    <Row label={tr('Commande', 'Command')}><input bind:value={s.command} spellcheck="false" /></Row>
    <Toggle bind:checked={s.terminal} label={tr('S’exécute dans un terminal', 'Runs in a terminal')} />
    {#if s.terminal}<Toggle bind:checked={s.keep_shell} label={tr('Garder le shell ouvert après', 'Keep the shell open afterwards')} />{/if}
    <Row label={tr('Espace', 'Workspace')}>
      <Slider bind:value={s.workspace} min={1} max={9} />
    </Row>
    <Row label={tr('Placement', 'Placement')}>
      <Segmented bind:value={s.placement} options={[{ value: 'tile', label: tr('Mosaïque', 'Tiled') }, { value: 'float', label: tr('Flottante', 'Floating') }]} />
    </Row>
    {#if s.placement === 'float'}
      <Row label="X"><Slider bind:value={s.x} min={0} max={1 - s.w} step={0.001} /></Row>
      <Row label="Y"><Slider bind:value={s.y} min={0} max={1 - s.h} step={0.001} /></Row>
      <Row label={tr('Largeur', 'Width')}><Slider bind:value={s.w} min={0.08} max={1} step={0.001} /></Row>
      <Row label={tr('Hauteur', 'Height')}><Slider bind:value={s.h} min={0.08} max={1} step={0.001} /></Row>
    {/if}
    <div class="row-btns">
      <button class="btn" disabled={sel === 0} onclick={() => { const [x] = r.startup.splice(sel, 1); r.startup.splice(sel - 1, 0, x); app.selected = { kind: 'window', index: sel - 1 }; }}>↑ {tr('Avant', 'Earlier')}</button>
      <button class="btn" disabled={sel === r.startup.length - 1} onclick={() => { const [x] = r.startup.splice(sel, 1); r.startup.splice(sel + 1, 0, x); app.selected = { kind: 'window', index: sel + 1 }; }}>↓ {tr('Après', 'Later')}</button>
      <button class="danger" onclick={() => { r.startup.splice(sel, 1); app.selected = null; }}><Icon name="trash" size={14} /></button>
    </div>
  </Section>
{/if}

<Section title={tr('Toutes les fenêtres', 'All windows')}>
  {#each r.startup as st, i}
    <button class="item" class:on={sel === i} onclick={() => { app.selected = { kind: 'window', index: i }; app.workspace = st.workspace; }}>
      <Icon name={st.terminal ? 'terminal' : 'window'} size={14} />
      <span>{st.command}</span>
      <small>{tr('espace', 'ws')} {st.workspace}{st.placement === 'float' ? ' · ⧉' : ''}</small>
    </button>
  {:else}
    <p class="muted">{tr('Aucune fenêtre au démarrage.', 'No window at startup.')}</p>
  {/each}
</Section>

<style>
  .label { font-size: 11.5px; color: var(--muted); }
  .chips { display: flex; flex-wrap: wrap; gap: 5px; }
  .chip { display: inline-flex; align-items: center; gap: 5px; padding: 5px 9px; border-radius: var(--r); border: 1px solid var(--line-2); background: var(--bg-2); color: var(--fg); cursor: grab; font-size: 12px; user-select: none; }
  .chip:hover { border-color: var(--accent); }
  .item { display: flex; align-items: center; gap: 8px; padding: 6px 8px; border-radius: var(--r); border: 1px solid transparent; background: transparent; color: var(--fg); cursor: pointer; text-align: left; font-size: 12.5px; }
  .item span { flex: 1; font-family: ui-monospace, Menlo, monospace; font-size: 12px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .item small { color: var(--muted); white-space: nowrap; }
  .item.on { border-color: var(--accent); background: var(--bg-2); }
  .muted { color: var(--muted); font-size: 12px; margin: 0; }
  .row-btns { display: flex; gap: 6px; }
  .btn { flex: 1; padding: 6px; border-radius: var(--r); border: 1px solid var(--line-2); background: var(--bg-2); color: var(--fg); cursor: pointer; font-size: 12px; }
  .btn:disabled { opacity: 0.4; }
  .danger { padding: 6px 10px; border-radius: var(--r); border: 1px solid color-mix(in srgb, var(--err) 50%, transparent); background: transparent; color: var(--err); cursor: pointer; display: flex; align-items: center; }
</style>
