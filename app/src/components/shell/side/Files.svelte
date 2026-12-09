<script lang="ts">
  // The generated build context as a file tree (mkosi project + files placed in the image).
  import Icon from '../../Icon.svelte';
  import { app, openTab, tr } from '../../../lib/state.svelte';

  interface Dir { name: string; path: string; dirs: Dir[]; files: { name: string; path: string; size: number }[] }
  let open = $state<Record<string, boolean>>({ 'mkosi.extra': true, 'mkosi.extra/etc': true });
  let filter = $state('');

  const tree = $derived.by(() => {
    const root: Dir = { name: '', path: '', dirs: [], files: [] };
    for (const f of app.preview?.files ?? []) {
      const parts = f.path.split('/');
      let d = root;
      for (let i = 0; i < parts.length - 1; i++) {
        const path = parts.slice(0, i + 1).join('/');
        let next = d.dirs.find((x) => x.name === parts[i]);
        if (!next) d.dirs.push((next = { name: parts[i], path, dirs: [], files: [] }));
        d = next;
      }
      d.files.push({ name: parts[parts.length - 1], path: f.path, size: f.size });
    }
    const sort = (d: Dir) => {
      d.dirs.sort((a, b) => a.name.localeCompare(b.name));
      d.files.sort((a, b) => a.name.localeCompare(b.name));
      d.dirs.forEach(sort);
    };
    sort(root);
    return root;
  });
  const matches = $derived(filter.trim() ? (app.preview?.files ?? []).filter((f) => f.path.toLowerCase().includes(filter.trim().toLowerCase())) : []);
  const current = $derived(app.tabs.find((t) => t.id === app.tab)?.path);
  const ext = (n: string) => (n.match(/\.([a-z0-9]+)$/i)?.[1] ?? (n.startsWith('mkosi') ? 'conf' : '')).toLowerCase();
  const COLORS: Record<string, string> = { conf: '#8f98ec', toml: '#e8b64c', json: '#e8b64c', jsonc: '#e8b64c', css: '#72a7ff', sh: '#4fd1a5', qml: '#4fd1a5', service: '#f2637e', ini: '#a78bfa', png: '#e89a4c', svg: '#e89a4c' };
</script>

{#snippet dir(d: Dir, depth: number)}
  {#each d.dirs as sub (sub.path)}
    <button class="row" style="padding-left:{8 + depth * 12}px" onclick={() => (open[sub.path] = !open[sub.path])}>
      <Icon name={open[sub.path] ? 'chevDown' : 'chevRight'} size={11} />
      <Icon name="folder" size={13} />
      <span class="nm">{sub.name}</span>
    </button>
    {#if open[sub.path]}{@render dir(sub, depth + 1)}{/if}
  {/each}
  {#each d.files as f (f.path)}
    <button class="row file" class:on={current === f.path} style="padding-left:{20 + depth * 12}px" onclick={() => openTab('file', f.path)} title={f.path}>
      <span class="ext" style="color:{COLORS[ext(f.name)] ?? 'var(--muted)'}">{ext(f.name).slice(0, 4) || '·'}</span>
      <span class="nm">{f.name}</span>
    </button>
  {/each}
{/snippet}

<div class="search"><Icon name="search" size={12} /><input bind:value={filter} placeholder={tr('Filtrer les fichiers…', 'Filter files…')} spellcheck="false" /></div>
<div class="meta">{app.preview?.files?.length ?? 0} {tr('fichiers', 'files')} · <span class="mono">{app.preview?.image_id ?? ''}</span></div>
<div class="tree">
  {#if filter.trim()}
    {#each matches as f (f.path)}
      <button class="row file" class:on={current === f.path} style="padding-left:10px" onclick={() => openTab('file', f.path)} title={f.path}>
        <span class="ext" style="color:{COLORS[ext(f.path)] ?? 'var(--muted)'}">{ext(f.path).slice(0, 4) || '·'}</span>
        <span class="nm">{f.path}</span>
      </button>
    {/each}
  {:else}
    {@render dir(tree, 0)}
  {/if}
</div>

<style>
  .search { display: flex; align-items: center; gap: 6px; margin: 6px 8px; padding-left: 7px; border: 1px solid var(--line-2); background: var(--bg-0); color: var(--dim); }
  .search input { border: 0; box-shadow: none; background: transparent; height: 22px; padding-left: 0; }
  .meta { padding: 0 10px 6px; color: var(--dim); font-size: 10.5px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .tree { display: flex; flex-direction: column; padding-bottom: 12px; }
  .row { border-radius: var(--r); display: flex; align-items: center; gap: 5px; height: 22px; padding-right: 8px; border: 0; background: transparent; color: var(--fg-2); font-size: 12px; cursor: pointer; text-align: left; white-space: nowrap; }
  .row :global(svg) { flex: 0 0 auto; color: var(--muted); }
  .row:hover { background: var(--bg-3); color: var(--fg); }
  .row.on { background: var(--accent-bg); color: var(--fg); box-shadow: inset 0 0 0 1px var(--accent-line); }
  .nm { overflow: hidden; text-overflow: ellipsis; }
  .file .nm { font-family: var(--mono); font-size: 11.5px; }
  .ext { width: 26px; flex: 0 0 26px; font: 700 8.5px var(--mono); text-transform: uppercase; text-align: center; }
</style>
