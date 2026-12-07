<script lang="ts">
  import Section from '../ui/Section.svelte';
  import Toggle from '../ui/Toggle.svelte';
  import Row from '../ui/Row.svelte';
  import Slider from '../ui/Slider.svelte';
  import Choice from '../ui/Choice.svelte';
  import Icon from '../Icon.svelte';
  import { app, appSource, i18n, tr } from '../../lib/state.svelte';

  const r = $derived(app.recipe);
  const cat = $derived(app.catalog!);
  let category = $state('all');
  let query = $state('');

  const categories = $derived(Object.entries(cat.categories));
  const packs = $derived(Object.entries(cat.packs).filter(([, p]) => category === 'all' || p.category === category));
  const inPacks = $derived(new Set(r.packages.packs.flatMap((p) => cat.packs[p]?.apps ?? [])));
  const apps = $derived(
    Object.entries(cat.apps)
      .filter(([, a]) => !a.hidden)
      .filter(([, a]) => category === 'all' || a.category === category)
      .filter(([id, a]) => !query || `${id} ${a.name} ${i18n(a.desc)}`.toLowerCase().includes(query.toLowerCase())),
  );
  const resolved = $derived(app.preview?.resolved);

  const SRC: Record<string, [string, string, string]> = {
    native: ['natif', 'native', 'ok'],
    backports: ['backports', 'backports', 'ok'],
    flatpak: ['Flatpak', 'Flatpak', 'alt'],
    pipx: ['pipx', 'pipx', 'alt'],
    script: ['script officiel', 'vendor script', 'alt'],
    aur: ['AUR', 'AUR', 'alt'],
    copr: ['COPR', 'COPR', 'alt'],
    unavailable: ['indisponible', 'unavailable', 'no'],
  };

  function togglePack(id: string) {
    const i = r.packages.packs.indexOf(id);
    if (i >= 0) r.packages.packs.splice(i, 1);
    else r.packages.packs.push(id);
  }
  function toggleApp(id: string) {
    const i = r.packages.apps.indexOf(id);
    if (i >= 0) r.packages.apps.splice(i, 1);
    else r.packages.apps.push(id);
  }
  const extraNative = $derived((r.packages.extra[r.base.distro] ?? []).join(' '));
</script>

<div class="cats">
  <button class:on={category === 'all'} onclick={() => (category = 'all')}>{tr('Tout', 'All')}</button>
  {#each categories as [id, c]}
    <button class:on={category === id} onclick={() => (category = id)}>{app.lang === 'fr' ? c.fr : c.en}</button>
  {/each}
</div>

{#if resolved}
  <div class="summary">
    <span><b>{resolved.native.length + resolved.backports.length}</b> {tr('paquets natifs', 'native packages')}</span>
    {#if resolved.flatpak.length}<span><b>{resolved.flatpak.length}</b> Flatpak</span>{/if}
    {#if resolved.pipx.length}<span><b>{resolved.pipx.length}</b> pipx</span>{/if}
    {#if resolved.unavailable.length}<span class="no"><b>{resolved.unavailable.length}</b> {tr('indisponible(s)', 'unavailable')}</span>{/if}
  </div>
{/if}

<Section title={tr('Packs d’outils', 'Tool packs')} hint={tr('Des ensembles prêts à l’emploi. Chaque outil est installé depuis la meilleure source pour ta distribution.', 'Ready-made sets. Each tool is installed from the best source for your distribution.')}>
  {#each packs as [id, p]}
    {@const on = r.packages.packs.includes(id)}
    <button class="pack" class:on onclick={() => togglePack(id)}>
      <div class="pack-head">
        <span class="check" class:on>{#if on}<Icon name="check" size={12} stroke={3} />{/if}</span>
        <b>{i18n(p.name)}</b>
        <small>{p.apps.length}</small>
      </div>
      <div class="pack-desc">{i18n(p.desc)}</div>
      <div class="pack-apps">
        {#each p.apps as a}<span class="src-{SRC[appSource(a)]?.[2]}">{cat.apps[a]?.name ?? a}</span>{/each}
      </div>
    </button>
  {/each}
</Section>

<Section title={tr('Applications', 'Apps')}>
  <div class="search"><Icon name="search" size={14} /><input bind:value={query} placeholder={tr('Rechercher (nmap, gimp, vscodium…)', 'Search (nmap, gimp, vscodium…)')} /></div>
  <div class="apps">
    {#each apps as [id, a] (id)}
      {@const src = appSource(id)}
      {@const via = inPacks.has(id)}
      {@const on = via || r.packages.apps.includes(id)}
      <label class="app" class:on class:dim={src === 'unavailable'}>
        <input type="checkbox" checked={on} disabled={via || src === 'unavailable'} onchange={() => toggleApp(id)} />
        <div class="app-main">
          <div class="app-name">{a.name} {#if a.terminal}<span class="tag">CLI</span>{/if}</div>
          <div class="app-desc">{i18n(a.desc)}</div>
        </div>
        <span class="src src-{SRC[src]?.[2]}" title={via ? tr('inclus dans un pack', 'included in a pack') : ''}>{via ? tr('pack', 'pack') : tr(SRC[src][0], SRC[src][1])}</span>
      </label>
    {/each}
  </div>
</Section>

<Section title={tr('Gestionnaire de paquets', 'Package manager')} open={false}>
  {#if r.base.distro === 'arch' || r.base.distro === 'fedora'}
    <Row label={tr('Téléchargements parallèles', 'Parallel downloads')} path="system.package_manager.parallel_downloads"><Slider bind:value={r.system.package_manager.parallel_downloads} min={1} max={20} /></Row>
  {/if}
  {#if r.base.distro === 'arch'}
    <Toggle bind:checked={r.system.package_manager.multilib} label={tr('Dépôt multilib (32 bits)', 'multilib repository (32-bit)')} />
    <Row label={tr('Assistant AUR', 'AUR helper')} path="system.package_manager.aur_helper"><Choice bind:value={r.system.package_manager.aur_helper} enumName="AurHelper" /></Row>
  {:else}
    <Toggle bind:checked={r.system.package_manager.nonfree} label={r.base.distro === 'fedora' ? tr('RPM Fusion (free + nonfree)', 'RPM Fusion (free + nonfree)') : tr('Dépôts non libres (contrib, non-free…)', 'Non-free repositories (contrib, non-free…)')} />
  {/if}
</Section>

<Section title={tr('Avancé', 'Advanced')} open={false}>
  <Toggle bind:checked={r.packages.enable_flathub} label={tr('Activer Flathub', 'Enable Flathub')} />
  <label class="field">
    <span>{tr('Paquets natifs supplémentaires', 'Extra native packages')} ({r.base.distro})</span>
    <input value={extraNative} placeholder="htop tree ripgrep" spellcheck="false" oninput={(e) => (r.packages.extra[r.base.distro] = (e.target as HTMLInputElement).value.split(/\s+/).filter(Boolean))} />
  </label>
  <label class="field">
    <span>Flatpak (IDs)</span>
    <input value={r.packages.flatpak.join(' ')} placeholder="org.gimp.GIMP" spellcheck="false" oninput={(e) => (r.packages.flatpak = (e.target as HTMLInputElement).value.split(/\s+/).filter(Boolean))} />
  </label>
  <label class="field">
    <span>pipx</span>
    <input value={r.packages.pipx.join(' ')} placeholder="impacket" spellcheck="false" oninput={(e) => (r.packages.pipx = (e.target as HTMLInputElement).value.split(/\s+/).filter(Boolean))} />
  </label>
</Section>

<style>
  .cats { display: flex; flex-wrap: wrap; gap: 4px; padding: 12px 14px 6px; }
  .cats button { padding: 4px 9px; border-radius: var(--r); border: 1px solid var(--line); background: transparent; color: var(--fg-2); cursor: pointer; font-size: 12px; }
  .cats button.on { background: var(--accent); color: var(--accent-fg); border-color: transparent; }
  .summary { display: flex; flex-wrap: wrap; gap: 10px; padding: 4px 14px 8px; font-size: 12px; color: var(--fg-2); }
  .summary .no { color: var(--warn); }
  .pack { all: unset; display: flex; flex-direction: column; gap: 5px; padding: 10px; border-radius: var(--r); border: 1px solid var(--line); background: var(--bg-2); cursor: pointer; }
  .pack.on { border-color: var(--accent); }
  .pack-head { display: flex; align-items: center; gap: 8px; font-size: 13px; }
  .pack-head b { flex: 1; }
  .pack-head small { color: var(--muted); }
  .check { width: 16px; height: 16px; border-radius: var(--r); border: 1.5px solid var(--line-2); display: grid; place-items: center; }
  .check.on { background: var(--accent); border-color: var(--accent); color: var(--accent-fg); }
  .pack-desc { color: var(--muted); font-size: 12px; line-height: 1.4; }
  .pack-apps { display: flex; flex-wrap: wrap; gap: 4px; }
  .pack-apps span { font-size: 11px; padding: 1px 6px; border-radius: var(--r); background: var(--chip); }
  .pack-apps span.src-alt { box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--warn) 60%, transparent); }
  .pack-apps span.src-no { opacity: 0.45; text-decoration: line-through; }
  .search { display: flex; align-items: center; gap: 6px; color: var(--muted); }
  .apps { display: flex; flex-direction: column; gap: 3px; max-height: none; }
  .app { display: flex; align-items: center; gap: 9px; padding: 6px 7px; border-radius: var(--r); cursor: pointer; }
  .app:hover { background: var(--bg-2); }
  .app.dim { opacity: 0.5; cursor: default; }
  .app input { accent-color: var(--accent); }
  .app-main { flex: 1; min-width: 0; }
  .app-name { font-size: 12.5px; font-weight: 600; }
  .app-desc { font-size: 11.5px; color: var(--muted); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .tag { font-size: 9.5px; padding: 0 4px; border-radius: var(--r); background: var(--chip); color: var(--fg-2); font-weight: 600; }
  .src { font-size: 10.5px; padding: 1px 6px; border-radius: var(--r); white-space: nowrap; }
  .src-ok { color: var(--ok); background: color-mix(in srgb, var(--ok) 14%, transparent); }
  .src-alt { color: var(--warn); background: color-mix(in srgb, var(--warn) 14%, transparent); }
  .src-no { color: var(--err); background: color-mix(in srgb, var(--err) 14%, transparent); }
  .field { display: flex; flex-direction: column; gap: 5px; font-size: 12px; color: var(--fg-2); }
</style>
