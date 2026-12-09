<script lang="ts">
  import Section from '../ui/Section.svelte';
  import Row from '../ui/Row.svelte';
  import { app, i18n, tr } from '../../lib/state.svelte';

  const r = $derived(app.recipe);
  const distro = $derived(app.catalog?.distros[r.base.distro]);
  const LOGO: Record<string, string> = { arch: '#1793d1', debian: '#d70a53', ubuntu: '#e95420', fedora: '#51a2da' };

  function setDistro(d: string) {
    r.base.distro = d;
    r.base.release = '';
    // Arch Linux has no ARM build: back to x86_64.
    if (r.base.arch === 'aarch64' && !app.catalog?.distros[d]?.aarch64) r.base.arch = 'x86_64';
    if (!Object.keys(app.catalog?.distros[d]?.kernels ?? {}).includes(r.base.kernel)) r.base.kernel = 'default';
  }
</script>

<Section title={tr('Base', 'Base')} hint={tr('La distribution fournit le gestionnaire de paquets, les dépôts et le rythme des mises à jour. Les noms de paquets sont traduits automatiquement.', 'The distribution provides the package manager, repositories and update cadence. Package names are translated automatically.')}>
  <div class="distros">
    {#each Object.entries(app.catalog?.distros ?? {}) as [id, d]}
      <button class="distro" class:on={r.base.distro === id} onclick={() => setDistro(id)} title={i18n(d.desc)}>
        <span class="logo" style="background:{LOGO[id] ?? '#888'}">{d.name.slice(0, 1)}</span>
        <span class="t"><b>{d.name}</b><small class="mono">{d.package_manager}{r.base.arch === 'aarch64' && !d.aarch64 ? ' · x86_64' : ''}</small></span>
      </button>
    {/each}
  </div>
  {#if distro}<p class="desc">{i18n(distro.desc)}</p>{/if}
  <Row label={tr('Version', 'Release')} path="base.release">
    <select value={r.base.release || distro?.default_release} onchange={(e) => (r.base.release = (e.target as HTMLSelectElement).value)}>
      {#each distro?.releases ?? [] as x}<option value={x.id}>{x.name}{x.id === distro?.default_release ? ' ★' : ''}</option>{/each}
    </select>
  </Row>
  <Row label={tr('Architecture', 'Architecture')} path="base.arch">
    <select bind:value={r.base.arch}>
      <option value="x86_64">x86_64 (Intel, AMD)</option>
      <option value="aarch64" disabled={!distro?.aarch64}>aarch64 (ARM64){distro?.aarch64 ? '' : ` — ${tr('x86_64 seulement', 'x86_64 only')}`}</option>
    </select>
  </Row>
</Section>

<Section title={tr('Identité', 'Identity')}>
  <Row label={tr('Nom du système', 'System name')} path="meta.name"><input bind:value={r.meta.name} spellcheck="false" /></Row>
  <Row label={tr('Version', 'Version')} path="meta.version"><input bind:value={r.meta.version} spellcheck="false" /></Row>
  <Row label={tr('Nom de machine', 'Hostname')} path="base.hostname"><input bind:value={r.base.hostname} spellcheck="false" /></Row>
  <Row label={tr('Auteur', 'Author')} path="meta.author"><input bind:value={r.meta.author} /></Row>
  <Row label={tr('Description', 'Description')} stack path="meta.description"><textarea rows="2" bind:value={r.meta.description}></textarea></Row>
</Section>

{#if distro}
  <Section title={tr('Paquets de base', 'Base packages')} count={distro.base.length} open={false} hint={tr('Toujours installés par Linux Factory sur cette distribution (le reste dépend de tes choix).', 'Always installed by Linux Factory on this distribution (the rest depends on your choices).')}>
    <div class="chips">{#each distro.base as p}<span class="mono">{p}</span>{/each}</div>
  </Section>
{/if}

<style>
  .distros { display: grid; grid-template-columns: 1fr 1fr; gap: 4px; }
  .distro { border-radius: var(--r-lg); display: flex; align-items: center; gap: 8px; padding: 6px 8px; border: 1px solid var(--line-2); background: var(--bg-2); color: var(--fg); cursor: pointer; text-align: left; }
  .distro:hover { border-color: var(--bg-4); }
  .distro.on { border-color: var(--accent); background: var(--accent-bg); box-shadow: var(--ring); }
  .logo { width: 22px; height: 22px; display: grid; place-items: center; color: #fff; font-weight: 800; font-size: 12px; flex: 0 0 auto; }
  .t { display: flex; flex-direction: column; line-height: 1.2; }
  .t b { font-size: 12px; }
  .t small { font-size: 10px; color: var(--muted); }
  .desc { margin: 0; color: var(--muted); font-size: 11.5px; line-height: 1.45; }
  .chips { display: flex; flex-wrap: wrap; gap: 3px; }
  .chips span { font-size: 10.5px; padding: 1px 5px; background: var(--bg-0); border: 1px solid var(--line); color: var(--fg-2); }
</style>
