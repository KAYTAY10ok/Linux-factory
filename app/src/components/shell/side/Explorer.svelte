<script lang="ts">
  // System explorer: every part of the OS as a tree (sections → architecture components).
  import Icon from '../../Icon.svelte';
  import { SECTIONS, app, goTo, i18n, openTab, sectionIssues, tr } from '../../../lib/state.svelte';

  const r = $derived(app.recipe);
  const stack = $derived(app.preview?.stack);
  let expanded = $state<Record<string, boolean>>({ system: true, session: true, output: true });
  let filter = $state('');

  function hint(id: string): string {
    const d = app.catalog?.distros[r.base.distro];
    switch (id) {
      case 'distro': return `${d?.name ?? r.base.distro} ${r.base.release || d?.default_release}`;
      case 'hardware': return `${r.base.arch} · ${r.system.graphics.drivers.join('+') || '—'}`;
      case 'storage': return `${r.disk.filesystem}${r.disk.encryption ? '+luks' : ''} · ${r.disk.size_gb}G`;
      case 'boot': return r.disk.bootloader;
      case 'kernel': return r.base.kernel;
      case 'services': return stack ? `${stack.totals.units} units` : '';
      case 'network': return r.system.network.manager;
      case 'audio': return r.system.audio.server;
      case 'security': return r.security.profile;
      case 'users': return `${r.users.map((u) => u.name).join(', ')}`;
      case 'locale': return r.base.locale;
      case 'apps': return stack ? `${stack.totals.packages} pkg` : `${r.packages.packs.length} packs`;
      case 'desktop': return r.desktop.environment;
      case 'appearance': return r.appearance.theme;
      case 'effects': return r.appearance.animations.enabled ? `${r.appearance.animations.preset} · ${r.appearance.effects.blur_style}` : r.appearance.effects.blur_style;
      case 'bar': return r.bar.enabled ? r.bar.engine : 'off';
      case 'widgets': return String(r.widgets.length);
      case 'dock': return r.dock.enabled ? String(r.dock.apps.length) : 'off';
      case 'startup': return String(r.startup.length);
      case 'output': return r.output.target === 'vm' ? `vm · ${r.output.image_format}` : r.output.target;
    }
    return '';
  }
  const nodesOf = (id: string) => (stack?.layers ?? []).flatMap((l) => l.nodes).filter((n) => n.section === id);
  const GROUPS = $derived([
    { id: 'system', label: tr('Système', 'System') },
    { id: 'session', label: tr('Session & bureau', 'Session & desktop') },
    { id: 'output', label: tr('Sortie', 'Output') },
  ]);
  const match = (s: (typeof SECTIONS)[number]) => {
    const q = filter.trim().toLowerCase();
    if (!q) return true;
    return [s.fr, s.en, s.id, hint(s.id), ...nodesOf(s.id).flatMap((n) => [i18n(n.title), n.value])].some((x) => x.toLowerCase().includes(q));
  };
  function pickNode(section: string, node: string) {
    app.archNode = node;
    goTo(section);
    openTab('architecture');
  }
</script>

<div class="search"><Icon name="search" size={12} /><input bind:value={filter} placeholder={tr('Filtrer…', 'Filter…')} spellcheck="false" /></div>

<div class="tree">
  <div class="root"><Icon name="system" size={13} /> <b>{r.meta.name || 'factory-os'}</b><span class="muted mono">.lf.toml</span></div>
  {#each GROUPS as g}
    <button class="group" onclick={() => (expanded[g.id] = !expanded[g.id])}>
      <Icon name={expanded[g.id] ? 'chevDown' : 'chevRight'} size={12} /> {g.label}
    </button>
    {#if expanded[g.id] || filter}
      {#each SECTIONS.filter((s) => s.group === g.id && match(s)) as s (s.id)}
        {@const iss = sectionIssues(s.id)}
        {@const errs = iss.filter((i) => i.level === 'error').length}
        {@const nodes = nodesOf(s.id)}
        <div class="item" class:on={app.section === s.id}>
          <button class="tw" onclick={() => (expanded[s.id] = !expanded[s.id])} style:visibility={nodes.length ? 'visible' : 'hidden'} aria-label="expand">
            <Icon name={expanded[s.id] ? 'chevDown' : 'chevRight'} size={11} />
          </button>
          <button class="main" onclick={() => goTo(s.id)}>
            <Icon name={s.icon} size={14} />
            <span class="lbl">{tr(s.fr, s.en)}</span>
            <span class="hint">{hint(s.id)}</span>
            {#if errs}<span class="badge err">{errs}</span>{:else if iss.length}<span class="badge warn">{iss.length}</span>{/if}
          </button>
        </div>
        {#if expanded[s.id] || (filter && nodes.length)}
          {#each nodes as n (n.id)}
            <button class="node" class:on={app.archNode === n.id} class:off={n.off} onclick={() => pickNode(s.id, n.id)}>
              <span class="bullet"></span>
              <span class="lbl">{i18n(n.title)}</span>
              <span class="hint">{n.value}</span>
            </button>
          {/each}
        {/if}
      {/each}
    {/if}
  {/each}
</div>

<style>
  .search { display: flex; align-items: center; gap: 6px; margin: 6px 8px; padding-left: 8px; border: 1px solid var(--line-2); border-radius: var(--r); background: var(--bg-0); color: var(--dim); }
  .search:focus-within { border-color: var(--accent); box-shadow: var(--ring); }
  .search input { border: 0; box-shadow: none; background: transparent; height: 26px; padding-left: 0; }
  .tree { display: flex; flex-direction: column; padding-bottom: 12px; }
  .root { display: flex; align-items: center; gap: 6px; height: 24px; padding: 0 10px; color: var(--fg-2); font-size: 12px; }
  .root .mono { font-size: 11px; }
  .group { display: flex; align-items: center; gap: 4px; height: 24px; padding: 0 8px; border: 0; background: transparent; color: var(--muted); font-size: 11.5px; font-weight: 500; cursor: pointer; text-align: left; }
  .group:hover { color: var(--fg); }
  .item { display: flex; align-items: center; height: 26px; margin: 0 6px; padding-left: 4px; border-radius: var(--r); }
  .item:hover { background: var(--bg-2); }
  .item.on { background: var(--bg-3); }
  .tw { display: grid; place-items: center; width: 16px; height: 22px; border: 0; background: transparent; color: var(--dim); cursor: pointer; padding: 0; }
  .main { flex: 1; min-width: 0; display: flex; align-items: center; gap: 7px; height: 100%; padding: 0 8px 0 2px; border: 0; background: transparent; color: var(--fg); font-size: 12px; cursor: pointer; text-align: left; }
  .main :global(svg) { color: var(--accent-2); flex: 0 0 auto; }
  .lbl { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; flex: 0 1 auto; }
  .hint { flex: 1; min-width: 0; text-align: right; font: 10.5px var(--mono); color: var(--dim); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .node { display: flex; align-items: center; gap: 8px; height: 24px; margin: 0 6px; padding: 0 8px 0 40px; border: 0; border-radius: var(--r); background: transparent; color: var(--fg-2); font-size: 11.5px; cursor: pointer; text-align: left; position: relative; }
  .node::before { content: ''; position: absolute; left: 27px; top: 0; bottom: 0; width: 1px; background: var(--line-2); }
  .node:hover { background: var(--bg-2); color: var(--fg); }
  .node.on { background: var(--bg-3); color: var(--fg); }
  .node.off { color: var(--dim); }
  .bullet { width: 6px; height: 6px; border-radius: 50%; background: var(--accent); flex: 0 0 auto; }
  .node.off .bullet { background: transparent; border: 1px solid var(--dim); }
  .badge { flex: 0 0 auto; }
</style>
