<script lang="ts">
  // Everything the image installs, resolved for the chosen distribution.
  import Icon from '../../Icon.svelte';
  import { app, goTo, tr } from '../../../lib/state.svelte';

  let filter = $state('');
  let open = $state<Record<string, boolean>>({ native: true });
  const res = $derived(app.preview?.resolved);
  const pm = $derived(app.catalog?.distros[app.recipe.base.distro]?.package_manager ?? 'native');
  const groups = $derived.by(() => {
    if (!res) return [];
    const copr = Object.entries(res.copr ?? {}).flatMap(([repo, p]) => (p as string[]).map((x) => `${x}  (${repo})`));
    return [
      { id: 'native', label: `${pm} — ${tr('dans l’image', 'in the image')}`, items: res.native ?? [] },
      { id: 'backports', label: 'backports', items: res.backports ?? [] },
      { id: 'aur', label: tr('AUR — 1er démarrage', 'AUR — first boot'), items: res.aur ?? [] },
      { id: 'copr', label: tr('COPR — 1er démarrage', 'COPR — first boot'), items: copr },
      { id: 'flatpak', label: tr('Flatpak — 1er démarrage', 'Flatpak — first boot'), items: res.flatpak ?? [] },
      { id: 'pipx', label: tr('pipx — 1er démarrage', 'pipx — first boot'), items: res.pipx ?? [] },
      { id: 'scripts', label: tr('Scripts officiels', 'Official scripts'), items: res.scripts ?? [] },
      { id: 'unavailable', label: tr('Indisponibles', 'Unavailable'), items: res.unavailable ?? [] },
    ].filter((g) => g.items.length);
  });
  const q = $derived(filter.trim().toLowerCase());
</script>

<div class="search"><Icon name="search" size={12} /><input bind:value={filter} placeholder={tr('Chercher un paquet…', 'Find a package…')} spellcheck="false" /></div>
<div class="actions"><button class="btn block" onclick={() => goTo('apps')}><Icon name="plus" size={12} /> {tr('Ajouter des logiciels', 'Add software')}</button></div>

{#each groups as g (g.id)}
  {@const items = g.items.filter((x: string) => !q || x.toLowerCase().includes(q))}
  {#if items.length}
    <button class="group" class:bad={g.id === 'unavailable'} onclick={() => (open[g.id] = !open[g.id])}>
      <Icon name={open[g.id] || q ? 'chevDown' : 'chevRight'} size={11} />
      <span>{g.label}</span>
      <span class="n">{items.length}</span>
    </button>
    {#if open[g.id] || q}
      <div class="list">
        {#each items as p}<div class="pkg" class:bad={g.id === 'unavailable'}>{p}</div>{/each}
      </div>
    {/if}
  {/if}
{:else}
  <p class="empty">{tr('Calcul…', 'Computing…')}</p>
{/each}

<style>
  .search { display: flex; align-items: center; gap: 6px; margin: 6px 8px; padding-left: 7px; border: 1px solid var(--line-2); background: var(--bg-0); color: var(--dim); }
  .search input { border: 0; box-shadow: none; background: transparent; height: 22px; padding-left: 0; }
  .actions { padding: 0 8px 6px; }
  .group { display: flex; align-items: center; gap: 5px; width: 100%; height: 24px; padding: 0 10px 0 8px; border: 0; border-top: 1px solid var(--line); background: var(--bg-2); color: var(--fg-2); font-size: 11.5px; font-weight: 600; cursor: pointer; text-align: left; }
  .group span:nth-child(2) { flex: 1; }
  .group.bad { color: var(--err); }
  .n { font: 10.5px var(--mono); color: var(--dim); }
  .list { display: flex; flex-direction: column; padding: 2px 0 6px; }
  .pkg { padding: 0 10px 0 26px; height: 19px; line-height: 19px; font: 11.5px var(--mono); color: var(--fg-2); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .pkg:hover { background: var(--bg-3); color: var(--fg); }
  .pkg.bad { color: var(--err); }
  .empty { color: var(--dim); padding: 8px 10px; margin: 0; }
</style>
