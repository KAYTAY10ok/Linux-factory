<script lang="ts">
  // Desktop layers (Photoshop): z-ordered from the top (windows) to the wallpaper.
  import Icon from '../../Icon.svelte';
  import { app, goTo, openTab, palette, tr, wallpaperUrl } from '../../../lib/state.svelte';
  import { WIDGETS } from '../../../lib/modules';
  import { appLabel } from '../../../lib/sim';

  const r = $derived(app.recipe);
  const p = $derived(palette());
  let wall = $state('');
  $effect(() => {
    wallpaperUrl(r.appearance.wallpaper).then((u) => (wall = u));
  });

  function select(sel: typeof app.selected, section: string) {
    app.selected = sel;
    goTo(section);
    openTab('desktop');
  }
  const isSel = (kind: string, key?: string | number) => {
    const s = app.selected as any;
    return s?.kind === kind && (key === undefined || s.id === key || s.index === key);
  };
  const wname = (k: string) => (app.lang === 'fr' ? WIDGETS[k]?.fr : WIDGETS[k]?.en) ?? k;
  const workspaces = $derived(Array.from(new Set(r.startup.map((s) => s.workspace))).sort((a, b) => a - b));
</script>

<div class="layers">
  <div class="head caps">{tr('Fenêtres de démarrage', 'Startup windows')} <span class="n">{r.startup.length}</span></div>
  {#each workspaces as ws}
    <div class="ws">{tr('Espace', 'Workspace')} {ws}</div>
    {#each r.startup.map((s, i) => [s, i] as const).filter(([s]) => s.workspace === ws) as [s, i] (i)}
      <div class="layer" class:on={isSel('window', i)}>
        <span class="eye on" title={app.workspace === ws ? tr('Visible', 'Visible') : tr('Autre espace', 'Other workspace')}><Icon name="eye" size={13} /></span>
        <button class="body" onclick={() => { app.workspace = ws; select({ kind: 'window', index: i }, 'startup'); }}>
          <span class="thumb" style="background:{p.background}; border-color:{r.appearance.windows.border_active[0] ?? p.accent}"><Icon name={s.terminal ? 'terminal' : 'window'} size={11} /></span>
          <span class="name">{s.terminal ? s.command.split(' ')[0] : appLabel(s.command, app.catalog?.apps)}</span>
          <span class="tag">{s.placement === 'float' ? tr('flottante', 'float') : tr('tuile', 'tile')}</span>
        </button>
        <button class="del" title={tr('Supprimer', 'Delete')} onclick={() => { r.startup.splice(i, 1); app.selected = null; }}><Icon name="trash" size={12} /></button>
      </div>
    {/each}
  {/each}

  <div class="head caps">{tr('Widgets', 'Widgets')} <span class="n">{r.widgets.length}</span></div>
  {#each r.widgets as w, i (w.id)}
    <div class="layer" class:on={isSel('widget', w.id)}>
      <span class="eye on"><Icon name="eye" size={13} /></span>
      <button class="body" onclick={() => select({ kind: 'widget', id: w.id }, 'widgets')}>
        <span class="thumb" style="background:{p.surface}"><Icon name={WIDGETS[w.kind]?.icon ?? 'widgets'} size={11} /></span>
        <span class="name">{wname(w.kind)}</span>
        <span class="tag mono">{Math.round(w.x * 1920)},{Math.round(w.y * 1080)}</span>
      </button>
      <button class="del" title={tr('Supprimer', 'Delete')} onclick={() => { r.widgets.splice(i, 1); app.selected = null; }}><Icon name="trash" size={12} /></button>
    </div>
  {:else}
    <div class="empty">{tr('Aucun widget — glisse-en depuis la bibliothèque.', 'No widget — drag one from the library.')}</div>
  {/each}

  <div class="head caps">{tr('Interface', 'Shell')}</div>
  <div class="layer" class:on={isSel('bar')}>
    <button class="eye" class:on={r.bar.enabled} onclick={() => (r.bar.enabled = !r.bar.enabled)} title={tr('Afficher / masquer', 'Show / hide')}><Icon name="eye" size={13} /></button>
    <button class="body" onclick={() => select({ kind: 'bar' }, 'bar')}>
      <span class="thumb" style="background:{p.surface}"><Icon name="bar" size={11} /></span>
      <span class="name">{tr('Barre', 'Bar')}</span>
      <span class="tag">{r.bar.engine} · {r.bar.position}</span>
    </button>
  </div>
  <div class="layer" class:on={isSel('dock')}>
    <button class="eye" class:on={r.dock.enabled} onclick={() => (r.dock.enabled = !r.dock.enabled)} title={tr('Afficher / masquer', 'Show / hide')}><Icon name="eye" size={13} /></button>
    <button class="body" onclick={() => select({ kind: 'dock' }, 'dock')}>
      <span class="thumb" style="background:{p.surface}"><Icon name="dock" size={11} /></span>
      <span class="name">Dock</span>
      <span class="tag">{r.dock.apps.length} apps</span>
    </button>
  </div>
  <div class="layer locked">
    <span class="eye on"><Icon name="eye" size={13} /></span>
    <button class="body" onclick={() => { app.selected = null; goTo('appearance'); openTab('desktop'); }}>
      <span class="thumb wall" style="background-image:url({wall}); background-color:{p.background}"></span>
      <span class="name">{tr('Fond d’écran', 'Wallpaper')}</span>
      <span class="tag"><Icon name="lock" size={11} /></span>
    </button>
  </div>
</div>

<style>
  .layers { display: flex; flex-direction: column; padding-bottom: 12px; }
  .head { display: flex; align-items: center; justify-content: space-between; height: 26px; padding: 0 10px; margin-top: 4px; border-bottom: 1px solid var(--line); }
  .n { font: 10px var(--mono); color: var(--dim); }
  .ws { padding: 5px 10px 2px 34px; font-size: 10.5px; color: var(--dim); }
  .layer { border-radius: var(--r); display: flex; align-items: center; height: 30px; border-bottom: 1px solid var(--line); }
  .layer:hover { background: var(--bg-3); }
  .layer.on { background: var(--accent-bg); box-shadow: inset 0 0 0 1px var(--accent-line); }
  .eye { display: grid; place-items: center; width: 28px; height: 100%; border: 0; border-right: 1px solid var(--line); background: transparent; color: var(--dim); cursor: pointer; padding: 0; }
  .eye.on { color: var(--fg-2); }
  .body { flex: 1; min-width: 0; display: flex; align-items: center; gap: 8px; height: 100%; padding: 0 6px 0 7px; border: 0; background: transparent; color: var(--fg); cursor: pointer; text-align: left; font-size: 12px; }
  .thumb { width: 30px; height: 20px; flex: 0 0 auto; display: grid; place-items: center; border: 1px solid var(--line-2); color: var(--fg-2); background-size: cover; background-position: center; }
  .name { flex: 1; min-width: 0; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .tag { font-size: 10.5px; color: var(--dim); white-space: nowrap; display: flex; }
  .tag.mono { font-family: var(--mono); }
  .del { display: grid; place-items: center; width: 26px; height: 100%; border: 0; background: transparent; color: var(--dim); cursor: pointer; opacity: 0; }
  .layer:hover .del { opacity: 1; }
  .del:hover { color: var(--err); }
  .empty { padding: 8px 10px; color: var(--dim); font-size: 11.5px; }
</style>
