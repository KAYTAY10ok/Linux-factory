<script lang="ts">
  // One widget setting, drawn from the engine's description of it (lf-core widgets.rs).
  import Row from '../ui/Row.svelte';
  import Toggle from '../ui/Toggle.svelte';
  import Slider from '../ui/Slider.svelte';
  import Segmented from '../ui/Segmented.svelte';
  import ColorField from '../ui/ColorField.svelte';
  import Icon from '../Icon.svelte';
  import { allApps, app, palette, tr } from '../../lib/state.svelte';
  import { pickFile } from '../../lib/api';
  import type { Widget, WidgetOpt } from '../../lib/types';

  let { widget, spec }: { widget: Widget; spec: WidgetOpt } = $props();

  const L = (o: { fr: string; en: string }) => (app.lang === 'fr' ? o.fr : o.en);
  const hint = $derived((app.lang === 'fr' ? spec.hint_fr : spec.hint_en) ?? '');
  const raw = $derived(widget.options?.[spec.key]);
  const isSet = $derived(raw !== undefined && raw.trim() !== '');
  const value = $derived(isSet ? raw!.trim() : spec.default);

  /** Store a value; the default (or nothing) removes the key to keep the recipe short. */
  function set(v: string) {
    const next = { ...widget.options };
    if (v === '' || v === spec.default) delete next[spec.key];
    else next[spec.key] = v;
    widget.options = next;
  }
  function reset() {
    set('');
  }

  // Numbers without a default follow the theme: start from what the theme gives.
  function themeNumber(): number {
    const r = app.recipe;
    if (spec.key === 'radius') return Math.max(r.appearance.windows.rounding, 4) + 4;
    if (spec.key === 'opacity') return 0.55;
    return ((spec.min ?? 0) + (spec.max ?? 1)) / 2;
  }
  const num = $derived(value === '' ? themeNumber() : Number(value));

  const list = $derived(value.split(',').map((s) => s.trim()).filter(Boolean));
  function toggleChoice(v: string) {
    const order = (spec.choices ?? []).map((c) => c.value);
    const next = list.includes(v) ? list.filter((x) => x !== v) : [...list, v];
    set(next.sort((a, b) => order.indexOf(a) - order.indexOf(b)).join(','));
  }

  const ALIASES = ['terminal', 'browser', 'files'];
  const appName = (id: string) =>
    ({ terminal: tr('Terminal', 'Terminal'), browser: tr('Navigateur', 'Browser'), files: tr('Fichiers', 'Files') })[id] ??
    app.catalog?.apps[id]?.name ??
    id;
  const addable = $derived([...ALIASES, ...allApps()].filter((a, i, all) => all.indexOf(a) === i && !list.includes(a)));
  function moveApp(i: number, d: number) {
    const next = [...list];
    const j = i + d;
    if (j < 0 || j >= next.length) return;
    [next[i], next[j]] = [next[j], next[i]];
    set(next.join(','));
  }

  async function chooseImage() {
    const p = await pickFile({ title: tr('Choisir une image', 'Choose an image'), filters: [{ name: 'Images', extensions: ['png', 'jpg', 'jpeg', 'webp', 'svg'] }] });
    if (p) set(p);
  }
  // Few short choices: buttons, on their own line when the labels are long; else a list.
  const shortChoices = $derived((spec.choices ?? []).length <= 3 && (spec.choices ?? []).every((c) => L(c).length <= 12));
  const wideChoices = $derived((spec.choices ?? []).reduce((n, c) => n + L(c).length, 0) > 16);
</script>

{#if spec.type === 'bool'}
  <Row label={L(spec)} {hint}>
    <Toggle bind:checked={() => value === 'true', (v) => set(String(v))} />
  </Row>
{:else if spec.type === 'int' || spec.type === 'float'}
  <Row label={L(spec)} {hint}>
    {#if value === ''}
      <button class="auto" onclick={() => set(String(spec.type === 'int' ? Math.round(themeNumber()) : themeNumber()))}>
        <span>{tr('Thème', 'Theme')}</span><small>{tr('personnaliser', 'customize')}</small>
      </button>
    {:else}
      <Slider
        bind:value={() => num, (v) => set(String(spec.type === 'int' ? Math.round(v) : Math.round(v * 1000) / 1000))}
        min={spec.min}
        max={spec.max}
        step={spec.type === 'int' ? 1 : (spec.step ?? 0.05)}
      />
      {#if spec.default === '' || isSet}
        <button class="icon-btn" title={tr('Valeur par défaut', 'Default value')} onclick={reset}><Icon name="undo" size={13} /></button>
      {/if}
    {/if}
  </Row>
{:else if spec.type === 'choice'}
  <Row label={L(spec)} {hint} stack={shortChoices && wideChoices}>
    {#if shortChoices}
      <Segmented bind:value={() => value, (v) => set(v)} options={(spec.choices ?? []).map((c) => ({ value: c.value, label: L(c) }))} />
    {:else}
      <select value={value} onchange={(e) => set((e.target as HTMLSelectElement).value)}>
        {#each spec.choices ?? [] as c}<option value={c.value}>{L(c)}</option>{/each}
      </select>
    {/if}
  </Row>
{:else if spec.type === 'multi'}
  <Row label={L(spec)} {hint} stack>
    <div class="chips">
      {#each spec.choices ?? [] as c}
        <button class="chip" class:on={list.includes(c.value)} onclick={() => toggleChoice(c.value)}>{L(c)}</button>
      {/each}
    </div>
  </Row>
{:else if spec.type === 'text'}
  <Row label={L(spec)} {hint}>
    <input value={raw ?? ''} placeholder={spec.default || hint || ''} oninput={(e) => set((e.target as HTMLInputElement).value)} spellcheck="false" />
  </Row>
{:else if spec.type === 'font'}
  <Row label={L(spec)} {hint}>
    <input
      list="lf-fonts"
      value={raw ?? ''}
      placeholder={app.recipe.appearance.fonts.ui}
      oninput={(e) => set((e.target as HTMLInputElement).value)}
      spellcheck="false"
      style={raw ? `font-family:'${raw}', inherit` : ''}
    />
    <datalist id="lf-fonts">{#each app.widgets.fonts ?? [] as f}<option value={f}></option>{/each}</datalist>
  </Row>
{:else if spec.type === 'long_text'}
  <Row label={L(spec)} {hint} stack>
    <textarea rows="3" value={raw ?? ''} placeholder={hint} oninput={(e) => set((e.target as HTMLTextAreaElement).value)}></textarea>
  </Row>
{:else if spec.type === 'color'}
  <Row label={L(spec)} {hint}>
    {#if value === ''}
      {@const themed = spec.key === 'color' ? palette().foreground : palette().accent}
      <button class="auto" onclick={() => set(themed)}>
        <span class="dot" style="background:{themed}"></span><span>{tr('Thème', 'Theme')}</span><small>{tr('personnaliser', 'customize')}</small>
      </button>
    {:else}
      <ColorField bind:value={() => value, (v) => set(v)} />
      <button class="icon-btn" title={tr('Couleur du thème', 'Theme color')} onclick={reset}><Icon name="undo" size={13} /></button>
    {/if}
  </Row>
{:else if spec.type === 'image'}
  <Row label={L(spec)} {hint} stack>
    <div class="img">
      <select value={value.startsWith('builtin:') ? value : ''} onchange={(e) => set((e.target as HTMLSelectElement).value)}>
        <option value="">{value && !value.startsWith('builtin:') ? tr('Mon image', 'My image') : tr('Aucune', 'None')}</option>
        {#each app.catalog?.wallpapers ?? [] as w}<option value={`builtin:${w.id}`}>{w.name}</option>{/each}
      </select>
      <button class="icon-btn" title={tr('Choisir un fichier', 'Choose a file')} onclick={chooseImage}><Icon name="open" size={15} /></button>
    </div>
    {#if value && !value.startsWith('builtin:')}<small class="path" title={value}>{value}</small>{/if}
  </Row>
{:else if spec.type === 'apps'}
  <Row label={L(spec)} {hint} stack>
    <div class="apps">
      {#each list as a, i (a)}
        <div class="app">
          <span>{appName(a)}</span>
          <button class="icon-btn" disabled={i === 0} onclick={() => moveApp(i, -1)} title={tr('Monter', 'Move up')}><Icon name="chevLeft" size={12} /></button>
          <button class="icon-btn" disabled={i === list.length - 1} onclick={() => moveApp(i, 1)} title={tr('Descendre', 'Move down')}><Icon name="chevRight" size={12} /></button>
          <button class="icon-btn" onclick={() => set(list.filter((x) => x !== a).join(','))} title={tr('Retirer', 'Remove')}><Icon name="x" size={12} /></button>
        </div>
      {/each}
      <select value="" onchange={(e) => { const v = (e.target as HTMLSelectElement).value; if (v) set([...list, v].join(',')); (e.target as HTMLSelectElement).value = ''; }}>
        <option value="">{tr('+ Ajouter une application', '+ Add an application')}</option>
        {#each addable as a}<option value={a}>{appName(a)}</option>{/each}
      </select>
    </div>
  </Row>
{/if}

<style>
  .auto { display: flex; align-items: center; gap: 6px; height: 26px; padding: 0 8px; border-radius: var(--r); border: 1px dashed var(--line-2); background: transparent; color: var(--fg-2); cursor: pointer; font-size: 11.5px; }
  .auto:hover { border-color: var(--accent); color: var(--fg); }
  .auto small { margin-left: auto; color: var(--muted); }
  .dot { width: 12px; height: 12px; border-radius: 50%; flex: 0 0 12px; }
  .icon-btn { border: 0; background: transparent; color: var(--muted); cursor: pointer; display: flex; align-items: center; justify-content: center; flex: 0 0 auto !important; padding: 2px; }
  .icon-btn:hover:not(:disabled) { color: var(--fg); }
  .icon-btn:disabled { opacity: 0.3; cursor: default; }
  .chips { display: flex; flex-wrap: wrap; gap: 4px; }
  .chip { padding: 3px 9px; border-radius: 99px; border: 1px solid var(--line-2); background: transparent; color: var(--fg-2); font-size: 11.5px; cursor: pointer; flex: 0 0 auto !important; }
  .chip.on { background: color-mix(in srgb, var(--accent) 22%, transparent); border-color: var(--accent); color: var(--fg); }
  .img { display: flex; gap: 6px; align-items: center; }
  .img select { flex: 1; min-width: 0; }
  .path { color: var(--muted); font-size: 11px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; direction: rtl; text-align: left; }
  .apps { display: flex; flex-direction: column; gap: 3px; }
  .app { display: flex; align-items: center; gap: 2px; padding: 3px 4px 3px 8px; border-radius: var(--r); background: var(--bg-2); border: 1px solid var(--line); font-size: 12px; }
  .app span { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .app .icon-btn :global(svg) { transform: rotate(90deg); }
  .app .icon-btn:last-child :global(svg) { transform: none; }
  textarea { resize: vertical; font: inherit; font-size: 12px; }
</style>
