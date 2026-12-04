<script lang="ts">
  import Section from '../ui/Section.svelte';
  import Row from '../ui/Row.svelte';
  import Choice from '../ui/Choice.svelte';
  import Toggle from '../ui/Toggle.svelte';
  import Icon from '../Icon.svelte';
  import { app, tr } from '../../lib/state.svelte';
  import { call } from '../../lib/api';

  const r = $derived(app.recipe);
  const s = $derived(r.security);

  const PROFILES: [string, string, string, string, string][] = [
    ['standard', 'Standard', 'Standard', 'Pare-feu, AppArmor : le bon équilibre au quotidien.', 'Firewall, AppArmor: the everyday balance.'],
    ['hardened', 'Renforcé', 'Hardened', 'DNS chiffré Cloudflare, fail2ban, MAC aléatoire, noyau durci, mises à jour auto.', 'Encrypted Cloudflare DNS, fail2ban, random MAC, hardened kernel, auto updates.'],
    ['paranoid', 'Paranoïaque', 'Paranoid', 'Quad9 + DNSSEC, USBGuard, Firejail, Tor. Peut gêner l’usage courant.', 'Quad9 + DNSSEC, USBGuard, Firejail, Tor. May get in the way.'],
    ['custom', 'Sur mesure', 'Custom', 'Tu choisis chaque option ci-dessous.', 'You choose every option below.'],
  ];
  async function setProfile(p: string) {
    if (p === 'custom') {
      s.profile = 'custom';
      return;
    }
    r.security = await call('security_preset', { profile: p });
  }
  function markCustom() {
    if (s.profile !== 'custom') s.profile = 'custom';
  }
  const TOGGLES: [string, string, string, string, string][] = [
    ['apparmor', 'AppArmor', 'AppArmor', 'Confinement des applications', 'Application confinement'],
    ['fail2ban', 'fail2ban', 'fail2ban', 'Bannit les IP qui forcent les connexions', 'Bans IPs that brute-force logins'],
    ['mac_randomization', 'Adresse MAC aléatoire', 'Random MAC address', 'Plus difficile à pister sur les Wi-Fi publics', 'Harder to track on public Wi-Fi'],
    ['kernel_hardening', 'Noyau durci', 'Kernel hardening', 'sysctl et options de démarrage restrictives', 'Restrictive sysctl and boot options'],
    ['usbguard', 'USBGuard', 'USBGuard', 'Bloque les nouveaux périphériques USB', 'Blocks new USB devices'],
    ['firejail', 'Firejail', 'Firejail', 'Bac à sable pour navigateurs et lecteurs', 'Sandbox for browsers and players'],
    ['auto_updates', 'Mises à jour auto', 'Auto updates', 'Correctifs de sécurité automatiques', 'Automatic security fixes'],
    ['ssh_server', 'Serveur SSH', 'SSH server', 'Accès à distance (configuration durcie)', 'Remote access (hardened config)'],
    ['wireguard', 'WireGuard', 'WireGuard', 'Outils VPN modernes', 'Modern VPN tools'],
    ['tor', 'Tor', 'Tor', 'Service Tor local', 'Local Tor service'],
  ];
  let ports = $derived(s.firewall.allow_incoming.join(', '));
</script>

<Section title={tr('Profil', 'Profile')}>
  <div class="profiles">
    {#each PROFILES as [id, fr, en, dfr, den]}
      <button class="profile" class:on={s.profile === id} onclick={() => setProfile(id)}>
        <b><Icon name="shield" size={14} /> {tr(fr, en)}</b>
        <span>{tr(dfr, den)}</span>
      </button>
    {/each}
  </div>
</Section>

<Section title={tr('Pare-feu', 'Firewall')}>
  <Row label={tr('Pare-feu', 'Firewall')}><Choice bind:value={s.firewall.backend} enumName="FirewallBackend" /></Row>
  <Row label={tr('Ports ouverts', 'Open ports')} hint={tr('Connexions entrantes autorisées (ex. 22, 8080)', 'Allowed incoming connections (e.g. 22, 8080)')}>
    <input value={ports} placeholder={tr('aucun', 'none')} oninput={(e) => { s.firewall.allow_incoming = (e.target as HTMLInputElement).value.split(/[\s,]+/).map(Number).filter((n) => n > 0 && n < 65536); markCustom(); }} />
  </Row>
</Section>

<Section title="DNS" hint={tr('Résolution des noms de domaine. Chiffrée (DoT/DoH), elle empêche ton fournisseur d’accès de voir les sites visités.', 'Domain name resolution. When encrypted (DoT/DoH), your ISP cannot see which sites you visit.')}>
  <Row label={tr('Fournisseur', 'Provider')}><Choice bind:value={s.dns.provider} enumName="DnsProvider" /></Row>
  {#if s.dns.provider !== 'system'}
    <Row label={tr('Chiffrement', 'Encryption')}><Choice bind:value={s.dns.protocol} enumName="DnsProtocol" /></Row>
    <Row label="DNSSEC"><Choice bind:value={s.dns.dnssec} enumName="Dnssec" /></Row>
  {/if}
  {#if s.dns.provider === 'custom'}
    <Row label={tr('Serveurs', 'Servers')}><input value={s.dns.servers.join(' ')} placeholder="1.1.1.1 9.9.9.9" oninput={(e) => (s.dns.servers = (e.target as HTMLInputElement).value.split(/[\s,]+/).filter(Boolean))} /></Row>
  {/if}
  {#if s.dns.provider === 'nextdns'}
    <Row label="NextDNS ID"><input bind:value={s.dns.nextdns_id} spellcheck="false" /></Row>
  {/if}
</Section>

<Section title={tr('Protections', 'Protections')}>
  {#each TOGGLES as [key, fr, en, dfr, den]}
    <div class="tg" onchange={markCustom} role="group">
      <Toggle bind:checked={s[key]} label={tr(fr, en)} />
      <small>{tr(dfr, den)}</small>
    </div>
  {/each}
</Section>

<style>
  .profiles { display: grid; grid-template-columns: 1fr 1fr; gap: 6px; }
  .profile { display: flex; flex-direction: column; gap: 4px; text-align: left; padding: 9px; border-radius: 10px; border: 1px solid var(--line); background: var(--bg-2); color: var(--fg); cursor: pointer; }
  .profile b { display: flex; align-items: center; gap: 6px; font-size: 12.5px; }
  .profile span { font-size: 11.5px; color: var(--muted); line-height: 1.35; }
  .profile.on { border-color: var(--accent); box-shadow: 0 0 0 1px var(--accent); }
  .tg { display: flex; flex-direction: column; gap: 2px; }
  .tg small { color: var(--muted); font-size: 11.5px; padding-left: 41px; }
</style>
