<script lang="ts">
  import Section from '../ui/Section.svelte';
  import Row from '../ui/Row.svelte';
  import Toggle from '../ui/Toggle.svelte';
  import Icon from '../Icon.svelte';
  import { app, appSource, tr } from '../../lib/state.svelte';
  import { label } from '../../lib/labels';

  const r = $derived(app.recipe);
  const distro = $derived(app.catalog?.distros[r.base.distro]);
  const run0Old = $derived((r.base.distro === 'debian' && (r.base.release || distro?.default_release) === 'bookworm') || (r.base.distro === 'ubuntu' && (r.base.release || distro?.default_release) === 'noble'));
  const PRIV: Record<string, [string, string]> = {
    sudo: ['Le standard, très configurable.', 'The standard, very configurable.'],
    doas: ['Minimal, configuration en une ligne.', 'Minimal, one-line configuration.'],
    run0: ['Intégré à systemd ≥ 256, sans setuid.', 'Built into systemd ≥ 256, no setuid.'],
  };
  const disabled = (p: string) => (p === 'doas' && appSource('doas') === 'unavailable') || (p === 'run0' && run0Old);
  function addUser() {
    r.users.push({ name: `user${r.users.length + 1}`, full_name: '', admin: false, autologin: false });
  }
</script>

<Section title={tr('Élévation de privilèges', 'Privilege escalation')} hint={`${tr('Groupe administrateur', 'Admin group')} : ${distro?.admin_group ?? 'wheel'}`}>
  <div class="privs">
    {#each app.enums.Privilege ?? ['sudo', 'doas', 'run0'] as p}
      <button class="priv" class:on={r.system.privilege === p} disabled={disabled(p)} onclick={() => (r.system.privilege = p)}>
        <b class="mono">{label(p, app.lang)}</b><small>{disabled(p) ? tr('indisponible sur cette version', 'not available on this release') : tr(...PRIV[p])}</small>
      </button>
    {/each}
  </div>
</Section>

<Section title={tr('Comptes', 'Accounts')} count={r.users.length} hint={tr('Les mots de passe sont hachés (SHA-512) avant d’être enregistrés.', 'Passwords are hashed (SHA-512) before being saved.')}>
  {#each r.users as u, i}
    <div class="user">
      <div class="uh">
        <Icon name="user" size={13} /> <b class="mono">{u.name || '…'}</b>
        {#if u.admin}<span class="badge accent">admin</span>{/if}
        <span class="grow"></span>
        {#if r.users.length > 1}<button class="del" onclick={() => r.users.splice(i, 1)} title={tr('Supprimer', 'Remove')}><Icon name="trash" size={12} /></button>{/if}
      </div>
      <div class="ub">
        <Row label={tr('Identifiant', 'Login')} path={`users.${i}.name`}><input bind:value={u.name} spellcheck="false" class="mono" /></Row>
        <Row label={tr('Nom complet', 'Full name')}><input bind:value={u.full_name} /></Row>
        <Row label={tr('Mot de passe', 'Password')}>
          <input type="password" placeholder={u.password_hash ? tr('(inchangé)', '(unchanged)') : tr('vide = « factory »', 'empty = "factory"')} value={u.password ?? ''} oninput={(e) => (u.password = (e.target as HTMLInputElement).value || null)} autocomplete="new-password" />
        </Row>
        <Row label="Shell" path={`users.${i}.shell`}>
          <select value={u.shell ?? ''} onchange={(e) => (u.shell = (e.target as HTMLSelectElement).value || null)}>
            <option value="">{tr('Celui du bureau', 'Desktop default')} ({r.desktop.shell})</option>
            {#each app.enums.Shell ?? ['bash', 'zsh', 'fish'] as s}<option value={s}>{s}</option>{/each}
          </select>
        </Row>
        <Toggle bind:checked={u.admin} label={tr(`Administrateur (${r.system.privilege})`, `Administrator (${r.system.privilege})`)} />
        <Toggle bind:checked={u.autologin} label={tr('Connexion automatique', 'Automatic login')} />
      </div>
    </div>
  {/each}
  <button class="btn block" onclick={addUser}><Icon name="plus" size={12} /> {tr('Ajouter un utilisateur', 'Add a user')}</button>
</Section>

<style>
  .privs { display: flex; flex-direction: column; border: 1px solid var(--line-2); }
  .priv { border-radius: var(--r); display: flex; align-items: baseline; gap: 10px; padding: 6px 8px; border: 0; border-bottom: 1px solid var(--line); background: var(--bg-0); color: var(--fg); cursor: pointer; text-align: left; }
  .priv:last-child { border-bottom: 0; }
  .priv:hover:not(:disabled) { background: var(--bg-2); }
  .priv.on { background: var(--accent-bg); box-shadow: inset 0 0 0 1px var(--accent-line); }
  .priv:disabled { opacity: 0.45; cursor: default; }
  .priv b { width: 44px; font-size: 12px; }
  .priv small { color: var(--muted); font-size: 11px; }
  .user { border: 1px solid var(--line-2); background: var(--bg-0); }
  .uh { display: flex; align-items: center; gap: 6px; height: 26px; padding: 0 4px 0 8px; background: var(--bg-2); border-bottom: 1px solid var(--line); }
  .uh :global(svg) { color: var(--accent-2); }
  .grow { flex: 1; }
  .del { display: grid; place-items: center; width: 22px; height: 20px; border: 0; background: transparent; color: var(--muted); cursor: pointer; }
  .del:hover { color: var(--err); }
  .ub { display: flex; flex-direction: column; gap: 6px; padding: 8px; }
</style>
