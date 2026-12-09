<script lang="ts">
  // Bottom status bar: system identity, checks, packages, build, language.
  import Icon from '../Icon.svelte';
  import { app, issues, tr } from '../../lib/state.svelte';

  const r = $derived(app.recipe);
  const errors = $derived(issues().filter((i) => i.level === 'error').length);
  const warnings = $derived(issues().filter((i) => i.level === 'warning').length);
  const t = $derived(app.preview?.stack?.totals);
  const distro = $derived(app.catalog?.distros[r.base.distro]);
</script>

<footer class="status">
  <button class="seg strong" onclick={() => (app.dialog = 'new')} title={tr('Nouveau projet', 'New project')}>
    <Icon name="system" size={12} /> {distro?.name} {r.base.release || distro?.default_release}
  </button>
  <span class="seg">{r.base.arch}</span>
  <button class="seg" onclick={() => (app.bottom = 'problems')} title={tr('Problèmes', 'Problems')}>
    <Icon name="alert" size={12} /> {errors} <Icon name="info" size={12} /> {warnings}
  </button>
  {#if t}
    <button class="seg" onclick={() => { app.view = 'software'; app.sideOpen = true; }}>
      <Icon name="package" size={12} /> {`${t.packages} ${tr('paquets', 'packages')}${t.first_boot ? ` · ${t.first_boot} ${tr('au 1er démarrage', 'at first boot')}` : ''}`}
    </button>
    <span class="seg"><Icon name="gear" size={12} /> {t.units} units</span>
    <button class="seg" onclick={() => { app.view = 'files'; app.sideOpen = true; }}><Icon name="files" size={12} /> {t.files} {tr('fichiers', 'files')}</button>
  {/if}
  {#if app.previewing}<span class="seg"><span class="spin"></span> {tr('aperçu…', 'preview…')}</span>{/if}
  <div class="grow"></div>
  {#if app.build}
    <button class="seg" onclick={() => (app.bottom = 'output')}>
      <Icon name="hammer" size={12} />
      {app.build.state === 'running' ? tr('construction…', 'building…') : app.build.state === 'done' ? tr('image prête', 'image ready') : tr('échec', 'failed')}
    </button>
  {/if}
  <span class="seg">{r.desktop.environment} · {r.appearance.theme}</span>
  <span class="seg">{app.host?.os ?? ''}{app.host?.os ? ' · ' : ''}lf {app.version}</span>
  <span class="seg">{app.lang.toUpperCase()}</span>
</footer>

<style>
  .status { display: flex; align-items: center; height: 24px; background: var(--bg-0); border-top: 1px solid var(--line); color: var(--muted); font-size: 11.5px; overflow: hidden; white-space: nowrap; }
  .seg { display: inline-flex; align-items: center; gap: 5px; height: 100%; padding: 0 8px; border: 0; background: transparent; color: inherit; font: inherit; }
  button.seg { cursor: pointer; }
  button.seg:hover { background: var(--bg-3); color: var(--fg); }
  .strong { color: var(--fg); font-weight: 500; padding: 0 10px; }
  .strong::before { content: ''; width: 7px; height: 7px; border-radius: 50%; background: var(--accent); box-shadow: 0 0 0 3px var(--accent-bg); }
  .grow { flex: 1; }
  .spin { width: 9px; height: 9px; border: 2px solid currentColor; border-right-color: transparent; border-radius: 50%; animation: spin 0.8s linear infinite; }
  @keyframes spin { to { transform: rotate(360deg); } }
</style>
