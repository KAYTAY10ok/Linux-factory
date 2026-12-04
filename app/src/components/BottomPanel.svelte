<script lang="ts">
  // Bottom drawer: generated files, issues, build log.
  import Icon from './Icon.svelte';
  import { app, issues, runVm, tr } from '../lib/state.svelte';

  const files = $derived(app.preview?.files ?? []);
  const current = $derived(files.find((f) => f.path === app.codeFile) ?? files[0]);
  const list = $derived(issues());
  let logEl = $state<HTMLElement>();
  let filter = $state('');

  // Tree-ish grouping: show the path relative to the image root for readability.
  const shown = $derived(files.filter((f) => !filter || f.path.toLowerCase().includes(filter.toLowerCase())));
  const pretty = (p: string) => p.replace(/^mkosi\.extra\/etc\/skel\//, '~/').replace(/^mkosi\.extra\//, '/');

  $effect(() => {
    void app.build?.lines.length;
    if (logEl) logEl.scrollTop = logEl.scrollHeight;
  });

  const levelIcon: Record<string, string> = { error: 'alert', warning: 'alert', info: 'info' };
  function goTo(path: string) {
    const top = path.split(/[.[]/)[0];
    const map: Record<string, string> = {
      base: 'system', users: 'system', meta: 'system', desktop: 'desktop', keybinds: 'desktop', appearance: 'appearance',
      bar: 'bar', dock: 'dock', widgets: 'widgets', startup: 'startup', packages: 'apps', security: 'security',
      disk: 'disk', installer: 'disk', output: 'output', extras: 'output',
    };
    app.section = map[top] ?? app.section;
  }
</script>

<div class="bottom">
  <div class="tabs">
    <button class:on={app.bottom === 'code'} onclick={() => (app.bottom = 'code')}><Icon name="code" size={14} /> {tr('Code généré', 'Generated code')} <small>{files.length}</small></button>
    <button class:on={app.bottom === 'issues'} onclick={() => (app.bottom = 'issues')}>
      <Icon name="alert" size={14} /> {tr('Vérifications', 'Checks')}
      {#if list.filter((i) => i.level === 'error').length}<span class="pill err">{list.filter((i) => i.level === 'error').length}</span>{/if}
      {#if list.filter((i) => i.level === 'warning').length}<span class="pill warn">{list.filter((i) => i.level === 'warning').length}</span>{/if}
    </button>
    <button class:on={app.bottom === 'build'} onclick={() => (app.bottom = 'build')}>
      <Icon name="hammer" size={14} /> {tr('Construction', 'Build')}
      {#if app.build?.state === 'running'}<span class="spin"></span>{/if}
    </button>
    <span class="grow"></span>
    <button class="close" onclick={() => (app.bottom = '')} aria-label="close"><Icon name="x" size={14} /></button>
  </div>

  {#if app.bottom === 'code'}
    <div class="code">
      <div class="files">
        <input placeholder={tr('Filtrer…', 'Filter…')} bind:value={filter} />
        {#each shown as f (f.path)}
          <button class:on={current?.path === f.path} onclick={() => (app.codeFile = f.path)} title={f.path}>
            {pretty(f.path)}
          </button>
        {/each}
      </div>
      <pre class="viewer">{#if current}{current.text ?? `(${tr('fichier binaire', 'binary file')}, ${current.size} o)`}{:else}{app.preview?.error ?? '…'}{/if}</pre>
    </div>
  {:else if app.bottom === 'issues'}
    <div class="issues">
      {#each list as i}
        <button class="issue {i.level}" onclick={() => goTo(i.path)}>
          <Icon name={levelIcon[i.level]} size={14} />
          <code>{i.path}</code>
          <span>{app.lang === 'fr' ? i.fr : i.en}</span>
        </button>
      {:else}
        <p class="ok"><Icon name="check" size={14} /> {tr('Aucun problème : la recette est prête à être construite.', 'No issue: the recipe is ready to build.')}</p>
      {/each}
    </div>
  {:else if app.bottom === 'build'}
    <div class="build">
      {#if app.build}
        <div class="status {app.build.state}">
          {app.build.state === 'running' ? tr('Construction en cours…', 'Building…') : app.build.state === 'done' ? tr('Image prête', 'Image ready') : tr('Échec', 'Failed')}
          <code>{app.build.artifact ?? app.build.dir}</code>
          {#if app.build.state === 'done'}<button onclick={() => runVm()}><Icon name="play" size={13} /> {tr('Démarrer la VM', 'Start VM')}</button>{/if}
        </div>
        <pre class="log" bind:this={logEl}>{app.build.lines.join('\n')}</pre>
      {:else}
        <p class="ok">{tr('Aucune construction lancée. Va dans « Sortie » pour construire l’image.', 'No build yet. Open “Output” to build the image.')}</p>
      {/if}
    </div>
  {/if}
</div>

<style>
  .bottom { display: flex; flex-direction: column; height: 100%; background: var(--panel); border-top: 1px solid var(--line); }
  .tabs { display: flex; align-items: center; gap: 2px; padding: 4px 8px; border-bottom: 1px solid var(--line); }
  .tabs button { display: flex; align-items: center; gap: 6px; border: 0; background: transparent; color: var(--fg-2); padding: 5px 10px; border-radius: 7px; cursor: pointer; font-size: 12.5px; }
  .tabs button.on { background: var(--bg-2); color: var(--fg); }
  .tabs small { color: var(--muted); }
  .grow { flex: 1; }
  .pill { font-size: 10.5px; padding: 0 6px; border-radius: 99px; font-weight: 700; }
  .pill.err { background: var(--err); color: #fff; }
  .pill.warn { background: var(--warn); color: #111; }
  .spin { width: 10px; height: 10px; border-radius: 99px; border: 2px solid var(--accent); border-right-color: transparent; animation: spin 0.8s linear infinite; }
  @keyframes spin { to { transform: rotate(360deg); } }
  .code { flex: 1; display: grid; grid-template-columns: 300px 1fr; min-height: 0; }
  .files { overflow: auto; border-right: 1px solid var(--line); padding: 6px; display: flex; flex-direction: column; gap: 1px; }
  .files input { margin-bottom: 4px; }
  .files button { all: unset; flex-shrink: 0; cursor: pointer; padding: 3px 7px; border-radius: 5px; font: 11.5px ui-monospace, Menlo, monospace; color: var(--fg-2); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .files button.on { background: var(--accent); color: var(--accent-fg); }
  .viewer, .log { margin: 0; overflow: auto; padding: 10px 14px; font: 12px/1.5 ui-monospace, 'JetBrains Mono', Menlo, monospace; color: var(--fg); background: var(--bg); white-space: pre; tab-size: 4; }
  .issues { overflow: auto; padding: 6px; display: flex; flex-direction: column; gap: 2px; }
  .issue { all: unset; cursor: pointer; display: grid; grid-template-columns: 18px auto 1fr; align-items: center; gap: 8px; padding: 6px 8px; border-radius: 7px; font-size: 12.5px; }
  .issue:hover { background: var(--bg-2); }
  .issue.error { color: var(--err); }
  .issue.warning { color: var(--warn); }
  .issue.info { color: var(--info); }
  .issue span { color: var(--fg); }
  .issue code { font: 11px ui-monospace, Menlo, monospace; color: var(--muted); }
  .ok { display: flex; gap: 6px; align-items: center; color: var(--muted); font-size: 12.5px; padding: 10px 12px; margin: 0; }
  .build { flex: 1; display: flex; flex-direction: column; min-height: 0; }
  .status { display: flex; align-items: center; gap: 10px; padding: 6px 12px; font-size: 12.5px; font-weight: 600; }
  .status.done { color: var(--ok); }
  .status.failed { color: var(--err); }
  .status code { font: 11px ui-monospace, Menlo, monospace; color: var(--muted); font-weight: 400; flex: 1; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .status button { display: flex; align-items: center; gap: 5px; border: 0; border-radius: 7px; padding: 4px 10px; background: var(--accent); color: var(--accent-fg); cursor: pointer; font-weight: 600; }
  .log { flex: 1; }
</style>
