<script lang="ts">
  // Editor tab strip + breadcrumb.
  import Icon from '../Icon.svelte';
  import { SECTIONS, app, closeTab, dirty, tr } from '../../lib/state.svelte';

  const ICON: Record<string, string> = { architecture: 'stack', desktop: 'desktop', recipe: 'code', file: 'file' };
  const name = (t: (typeof app.tabs)[number]) =>
    t.kind === 'architecture' ? tr('Architecture', 'Architecture')
    : t.kind === 'desktop' ? tr('Bureau', 'Desktop')
    : t.kind === 'recipe' ? `${app.recipe.meta.name || 'factory-os'}.lf.toml`
    : (t.path ?? '').split('/').pop();
  const current = $derived(app.tabs.find((t) => t.id === app.tab));
  const crumbs = $derived.by(() => {
    const t = current;
    if (!t) return [];
    if (t.kind === 'file') return ['build', ...(t.path ?? '').split('/')];
    const s = SECTIONS.find((x) => x.id === app.section);
    if (t.kind === 'recipe') return [app.recipe.meta.name || 'factory-os', 'recipe.toml'];
    return [app.recipe.meta.name || 'factory-os', t.kind === 'architecture' ? tr('architecture', 'architecture') : tr('bureau', 'desktop'), s ? tr(s.fr, s.en) : ''];
  });
</script>

<div class="tabs">
  {#each app.tabs as t (t.id)}
    <div class="tab" class:on={t.id === app.tab} class:file={t.kind === 'file'}>
      <button class="lbl" onclick={() => (app.tab = t.id)} onauxclick={(e) => e.button === 1 && closeTab(t.id)} title={t.path ?? ''}>
        <Icon name={ICON[t.kind]} size={13} />
        <span>{name(t)}</span>
        {#if t.kind === 'recipe' && dirty()}<span class="dot">●</span>{/if}
      </button>
      {#if t.kind === 'file'}<button class="close" onclick={() => closeTab(t.id)} aria-label="close"><Icon name="x" size={11} /></button>{/if}
    </div>
  {/each}
  <div class="fill"></div>
</div>
<div class="crumbs">
  {#each crumbs.filter(Boolean) as c, i}
    {#if i}<Icon name="chevRight" size={10} />{/if}<span>{c}</span>
  {/each}
</div>

<style>
  .tabs { display: flex; height: 32px; background: var(--bg-0); overflow-x: auto; overflow-y: hidden; flex: 0 0 auto; scrollbar-width: none; }
  .tab { display: flex; align-items: center; height: 100%; border-right: 1px solid var(--line); background: var(--bg-1); color: var(--muted); position: relative; flex: 0 0 auto; }
  .tab.on { background: var(--bg); color: var(--fg); }
  .tab.on::before { content: ''; position: absolute; left: 0; right: 0; top: 0; height: 1px; background: var(--accent); }
  .lbl { display: flex; align-items: center; gap: 7px; height: 100%; padding: 0 12px; border: 0; background: transparent; color: inherit; font-size: 12px; cursor: pointer; white-space: nowrap; }
  .tab.file .lbl { padding-right: 4px; font-family: var(--mono); font-size: 11.5px; }
  .lbl :global(svg) { color: var(--accent-2); }
  .tab:not(.on) .lbl :global(svg) { color: var(--dim); }
  .dot { color: var(--accent-2); font-size: 9px; }
  .close { display: grid; place-items: center; width: 20px; height: 20px; margin-right: 6px; border: 0; background: transparent; color: var(--muted); cursor: pointer; }
  .close:hover { background: var(--bg-4); color: var(--fg); }
  .fill { flex: 1; border-bottom: 1px solid var(--line); }
  .tab:not(.on) { border-bottom: 1px solid var(--line); }
  .crumbs { display: flex; align-items: center; gap: 4px; height: 22px; padding: 0 12px; background: var(--bg); color: var(--muted); font-size: 11.5px; border-bottom: 1px solid var(--line); flex: 0 0 auto; white-space: nowrap; overflow: hidden; }
  .crumbs :global(svg) { color: var(--dim); }
  .crumbs span:last-child { color: var(--fg-2); }
</style>
