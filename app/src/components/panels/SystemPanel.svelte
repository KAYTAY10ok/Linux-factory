<script lang="ts">
  import Section from '../ui/Section.svelte';
  import Row from '../ui/Row.svelte';
  import Choice from '../ui/Choice.svelte';
  import Toggle from '../ui/Toggle.svelte';
  import Icon from '../Icon.svelte';
  import { app, i18n, tr } from '../../lib/state.svelte';

  const r = $derived(app.recipe);
  const distro = $derived(app.catalog?.distros[r.base.distro]);
  const releases = $derived((distro?.releases ?? []).map((x) => ({ value: x.id, label: x.id === distro?.default_release ? `${x.name} ★` : x.name })));
  const kernels = $derived(Object.keys(distro?.kernels ?? {}));
  const LOGO_COLORS: Record<string, string> = { arch: '#1793d1', debian: '#d70a53', ubuntu: '#e95420', fedora: '#51a2da' };

  function setDistro(d: string) {
    r.base.distro = d;
    r.base.release = '';
    if (!Object.keys(app.catalog?.distros[d]?.kernels ?? {}).includes(r.base.kernel)) r.base.kernel = 'default';
  }
  function addUser() {
    r.users.push({ name: `user${r.users.length + 1}`, full_name: '', admin: false, autologin: false });
  }
</script>

<Section title={tr('Distribution', 'Distribution')} hint={tr('La base de ton système. Les paquets sont traduits automatiquement pour chaque distribution.', 'The base of your system. Packages are translated automatically for each distribution.')}>
  <div class="distros">
    {#each Object.entries(app.catalog?.distros ?? {}) as [id, d]}
      <button class="distro" class:on={r.base.distro === id} onclick={() => setDistro(id)} title={i18n(d.desc)}>
        <span class="logo" style="background:{LOGO_COLORS[id] ?? '#888'}">{d.name.slice(0, 1)}</span>
        <span>{d.name}</span>
      </button>
    {/each}
  </div>
  {#if distro}<p class="desc">{i18n(distro.desc)}</p>{/if}
  <Row label={tr('Version', 'Release')}>
    <select value={r.base.release || distro?.default_release} onchange={(e) => (r.base.release = (e.target as HTMLSelectElement).value)}>
      {#each releases as o}<option value={o.value}>{o.label}</option>{/each}
    </select>
  </Row>
  <Row label={tr('Noyau', 'Kernel')}><Choice bind:value={r.base.kernel} options={kernels} /></Row>
  <Row label={tr('Architecture', 'Architecture')}>
    <select bind:value={r.base.arch}><option value="x86_64">x86_64</option><option value="aarch64" disabled>aarch64 (ARM) — {tr('bientôt', 'soon')}</option></select>
  </Row>
  <Row label="Microcode"><Toggle bind:checked={r.base.microcode} label={tr('Correctifs CPU Intel/AMD', 'Intel/AMD CPU fixes')} /></Row>
</Section>

<Section title={tr('Identité', 'Identity')}>
  <Row label={tr('Nom du système', 'System name')}><input bind:value={r.meta.name} /></Row>
  <Row label={tr('Nom de machine', 'Hostname')}><input bind:value={r.base.hostname} spellcheck="false" /></Row>
  <Row label={tr('Auteur', 'Author')}><input bind:value={r.meta.author} /></Row>
  <Row label={tr('Description', 'Description')} stack><textarea rows="2" bind:value={r.meta.description}></textarea></Row>
</Section>

<Section title={tr('Langue et région', 'Language and region')}>
  <Row label="Locale"><input bind:value={r.base.locale} list="locales" spellcheck="false" /></Row>
  <Row label={tr('Clavier', 'Keyboard')}><input bind:value={r.base.keymap} list="keymaps" spellcheck="false" /></Row>
  <Row label={tr('Fuseau horaire', 'Time zone')}><input bind:value={r.base.timezone} list="zones" spellcheck="false" /></Row>
  <datalist id="locales">{#each ['fr_FR.UTF-8', 'fr_BE.UTF-8', 'fr_CA.UTF-8', 'fr_CH.UTF-8', 'en_US.UTF-8', 'en_GB.UTF-8', 'de_DE.UTF-8', 'es_ES.UTF-8', 'it_IT.UTF-8', 'pt_BR.UTF-8'] as l}<option value={l}></option>{/each}</datalist>
  <datalist id="keymaps">{#each ['fr', 'be', 'ch-fr', 'ca', 'us', 'uk', 'de', 'es', 'it', 'br-abnt2'] as l}<option value={l}></option>{/each}</datalist>
  <datalist id="zones">{#each ['Europe/Paris', 'Europe/Brussels', 'Europe/Zurich', 'America/Montreal', 'America/New_York', 'Europe/London', 'UTC'] as l}<option value={l}></option>{/each}</datalist>
</Section>

<Section title={tr('Utilisateurs', 'Users')} hint={tr('Les mots de passe sont chiffrés (SHA-512) avant d’être enregistrés : ils ne sont jamais écrits en clair.', 'Passwords are hashed (SHA-512) before being saved: they are never written in clear text.')}>
  {#each r.users as u, i}
    <div class="user">
      <div class="user-head">
        <Icon name="user" size={15} /> <b>{u.name || '…'}</b>
        {#if r.users.length > 1}<button class="icon-btn" onclick={() => r.users.splice(i, 1)} title={tr('Supprimer', 'Remove')}><Icon name="trash" size={14} /></button>{/if}
      </div>
      <Row label={tr('Identifiant', 'Login')}><input bind:value={u.name} spellcheck="false" /></Row>
      <Row label={tr('Nom complet', 'Full name')}><input bind:value={u.full_name} /></Row>
      <Row label={tr('Mot de passe', 'Password')}>
        <input type="password" placeholder={u.password_hash ? tr('(inchangé)', '(unchanged)') : tr('vide = « factory »', 'empty = "factory"')} value={u.password ?? ''} oninput={(e) => (u.password = (e.target as HTMLInputElement).value || null)} autocomplete="new-password" />
      </Row>
      <div class="toggles">
        <Toggle bind:checked={u.admin} label={tr('Administrateur (sudo)', 'Administrator (sudo)')} />
        <Toggle bind:checked={u.autologin} label={tr('Connexion automatique', 'Automatic login')} />
      </div>
    </div>
  {/each}
  <button class="add" onclick={addUser}><Icon name="plus" size={14} /> {tr('Ajouter un utilisateur', 'Add a user')}</button>
</Section>

<style>
  .distros { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; }
  .distro { display: flex; align-items: center; gap: 9px; padding: 9px 10px; border-radius: 10px; border: 1px solid var(--line); background: var(--bg-2); color: var(--fg); cursor: pointer; font-weight: 600; font-size: 13px; }
  .distro.on { border-color: var(--accent); box-shadow: 0 0 0 1px var(--accent); }
  .logo { width: 26px; height: 26px; border-radius: 8px; display: grid; place-items: center; color: #fff; font-weight: 800; }
  .desc { margin: 0; color: var(--muted); font-size: 12px; line-height: 1.45; }
  .user { border: 1px solid var(--line); border-radius: 10px; padding: 10px; display: flex; flex-direction: column; gap: 8px; background: var(--bg-2); }
  .user-head { display: flex; align-items: center; gap: 6px; }
  .user-head b { flex: 1; }
  .toggles { display: flex; flex-direction: column; gap: 7px; }
  .add { display: flex; align-items: center; justify-content: center; gap: 6px; padding: 7px; border-radius: 8px; border: 1px dashed var(--line-2); background: transparent; color: var(--fg-2); cursor: pointer; }
  .icon-btn { border: 0; background: transparent; color: var(--muted); cursor: pointer; display: flex; }
</style>
