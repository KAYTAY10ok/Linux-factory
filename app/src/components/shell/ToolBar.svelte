<script lang="ts">
  // Options bar (Photoshop-like): file actions, history, the base system at a glance, build.
  import Icon from '../Icon.svelte';
  import {
    app, applyTheme, i18n, issues, openRecipe, redo, runVm, saveRecipe, startBuild, tr, undo,
  } from '../../lib/state.svelte';
  import { label } from '../../lib/labels';

  const r = $derived(app.recipe);
  const distro = $derived(app.catalog?.distros[r.base.distro]);
  const errors = $derived(issues().filter((i) => i.level === 'error').length);
  const warnings = $derived(issues().filter((i) => i.level === 'warning').length);
  const building = $derived(app.build?.state === 'running');

  function setDistro(d: string) {
    r.base.distro = d;
    r.base.release = '';
    if (!Object.keys(app.catalog?.distros[d]?.kernels ?? {}).includes(r.base.kernel)) r.base.kernel = 'default';
  }
  async function setTheme(id: string) {
    if (id === r.appearance.theme) return;
    if (!confirm(tr('Appliquer ce thème ? L’apparence, la barre, les widgets et la scène seront remplacés.', 'Apply this theme? Look, bar, widgets and scene will be replaced.'))) return;
    await applyTheme(id);
  }
</script>

<div class="toolbar">
  <div class="grp">
    <button class="ic" title={tr('Nouveau projet (Ctrl+N)', 'New project (Ctrl+N)')} onclick={() => (app.dialog = 'new')}><Icon name="plus" size={15} /></button>
    <button class="ic" title={tr('Ouvrir (Ctrl+O)', 'Open (Ctrl+O)')} onclick={() => openRecipe()}><Icon name="open" size={15} /></button>
    <button class="ic" title={tr('Enregistrer (Ctrl+S)', 'Save (Ctrl+S)')} onclick={() => saveRecipe()}><Icon name="save" size={15} /></button>
  </div>
  <div class="grp">
    <button class="ic" title={tr('Annuler (Ctrl+Z)', 'Undo (Ctrl+Z)')} onclick={undo} disabled={!app.canUndo}><Icon name="undo" size={15} /></button>
    <button class="ic" title={tr('Rétablir (Ctrl+Y)', 'Redo (Ctrl+Y)')} onclick={redo} disabled={!app.canRedo}><Icon name="redo" size={15} /></button>
  </div>

  <div class="grp fields">
    <label class="fld">
      <span>{tr('Base', 'Base')}</span>
      <select value={r.base.distro} onchange={(e) => setDistro((e.target as HTMLSelectElement).value)}>
        {#each Object.entries(app.catalog?.distros ?? {}) as [id, d]}<option value={id}>{d.name}</option>{/each}
      </select>
    </label>
    <label class="fld">
      <span>{tr('Version', 'Release')}</span>
      <select value={r.base.release || distro?.default_release} onchange={(e) => (r.base.release = (e.target as HTMLSelectElement).value)}>
        {#each distro?.releases ?? [] as x}<option value={x.id}>{x.name}</option>{/each}
      </select>
    </label>
    <label class="fld narrow">
      <span>{tr('Cible', 'Target')}</span>
      <select bind:value={r.base.arch}>
        <option value="x86_64">x86_64</option>
        <option value="aarch64" disabled={!distro?.aarch64}>aarch64</option>
      </select>
    </label>
    <label class="fld">
      <span>{tr('Noyau', 'Kernel')}</span>
      <select bind:value={r.base.kernel}>
        {#each Object.keys(distro?.kernels ?? {}) as k}<option value={k}>{label(k, app.lang)}</option>{/each}
      </select>
    </label>
    <label class="fld">
      <span>{tr('Session', 'Session')}</span>
      <select bind:value={r.desktop.environment}>
        {#each app.enums.Environment ?? [] as e}<option value={e}>{label(e, app.lang)}</option>{/each}
      </select>
    </label>
    <label class="fld">
      <span>{tr('Thème', 'Theme')}</span>
      <select value={r.appearance.theme} onchange={(e) => setTheme((e.target as HTMLSelectElement).value)}>
        {#if !app.catalog?.themes.some((t) => t.theme.id === r.appearance.theme)}<option value={r.appearance.theme}>{r.appearance.theme}</option>{/if}
        {#each app.catalog?.themes ?? [] as t}<option value={t.theme.id}>{i18n(t.theme.name)}</option>{/each}
      </select>
    </label>
  </div>

  <div class="grow"></div>

  <button class="check" class:err={errors} class:warn={!errors && warnings} onclick={() => (app.bottom = 'problems')} title={tr('Problèmes', 'Problems')}>
    <Icon name={errors ? 'alert' : warnings ? 'alert' : 'check'} size={13} />
    {#if errors}{errors} {tr('erreur(s)', 'error(s)')}{:else if warnings}{warnings} {tr('avert.', 'warn.')}{:else}{tr('Valide', 'Valid')}{/if}
  </button>
  <button class="btn" onclick={() => runVm()} disabled={!app.build?.artifact} title={tr('Démarrer la VM (F6)', 'Start the VM (F6)')}><Icon name="play" size={13} /> VM</button>
  <button class="btn primary build" onclick={() => startBuild()} disabled={building} title={tr('Construire l’image (F5)', 'Build the image (F5)')}>
    {#if building}<span class="spin"></span>{:else}<Icon name="hammer" size={13} />{/if}
    {building ? tr('Construction…', 'Building…') : tr('Construire', 'Build')}
  </button>
</div>

<style>
  .toolbar { display: flex; align-items: center; height: 40px; padding: 0 8px 0 4px; gap: 4px; background: var(--bg-1); border-bottom: 1px solid var(--line); overflow: hidden; }
  .grp { display: flex; align-items: center; gap: 1px; padding: 0 6px; border-right: 1px solid var(--line); height: 22px; }
  .ic { display: grid; place-items: center; width: 26px; height: 26px; border: 0; border-radius: var(--r); background: transparent; color: var(--fg-2); cursor: pointer; }
  .ic:hover:not(:disabled) { background: var(--bg-3); color: var(--fg); }
  .ic:disabled { opacity: 0.35; cursor: default; }
  .fields { gap: 10px; border-right: 0; min-width: 0; }
  .fld { display: flex; align-items: center; gap: 6px; font-size: 11px; color: var(--muted); white-space: nowrap; }
  .fld select { width: auto; max-width: 180px; height: 26px; font-size: 11.5px; padding-top: 0; padding-bottom: 0; background-color: var(--bg-2); border-color: var(--line); }
  .fld.narrow select { max-width: 90px; }
  .grow { flex: 1; }
  .check { display: inline-flex; align-items: center; gap: 6px; height: 26px; padding: 0 10px; border: 1px solid var(--line-2); border-radius: 999px; background: transparent; color: var(--ok); font-size: 11.5px; cursor: pointer; white-space: nowrap; }
  .check.err { color: var(--err); border-color: color-mix(in srgb, var(--err) 50%, transparent); background: color-mix(in srgb, var(--err) 10%, transparent); }
  .check.warn { color: var(--warn); }
  .build { min-width: 104px; }
  .spin { width: 10px; height: 10px; border: 2px solid currentColor; border-right-color: transparent; border-radius: 50%; animation: spin 0.8s linear infinite; }
  @keyframes spin { to { transform: rotate(360deg); } }
  @media (max-width: 1380px) { .fld span { display: none; } }
  @media (max-width: 1180px) { .fld:nth-child(n + 5) { display: none; } }
</style>
