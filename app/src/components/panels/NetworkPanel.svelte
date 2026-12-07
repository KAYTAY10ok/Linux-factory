<script lang="ts">
  import Section from '../ui/Section.svelte';
  import Row from '../ui/Row.svelte';
  import Choice from '../ui/Choice.svelte';
  import Toggle from '../ui/Toggle.svelte';
  import ListEditor from '../ui/ListEditor.svelte';
  import HostsEditor from '../ui/HostsEditor.svelte';
  import { app, tr } from '../../lib/state.svelte';

  const r = $derived(app.recipe);
  const n = $derived(r.system.network);
  const dns = $derived(r.security.dns);
</script>

<Section title={tr('Pile réseau', 'Network stack')} hint={tr('NetworkManager convient aux portables et aux bureaux ; systemd-networkd est minimal (serveurs, machines fixes).', 'NetworkManager suits laptops and desktops; systemd-networkd is minimal (servers, fixed machines).')}>
  <Row label={tr('Gestionnaire', 'Manager')} path="system.network.manager"><Choice bind:value={n.manager} enumName="NetManager" /></Row>
  <Row label="Wi-Fi" path="system.network.wifi"><Choice bind:value={n.wifi} enumName="WifiBackend" /></Row>
  <Toggle bind:checked={n.ipv6} label="IPv6" />
  <Toggle bind:checked={r.security.mac_randomization} label={tr('Adresse MAC aléatoire', 'Random MAC address')} />
</Section>

<Section title="DNS" hint={tr('Résolution par systemd-resolved. Chiffrée (DoT), ton fournisseur d’accès ne voit plus les sites visités.', 'Resolution by systemd-resolved. Encrypted (DoT), your ISP no longer sees the sites you visit.')}>
  <Row label={tr('Fournisseur', 'Provider')} path="security.dns.provider"><Choice bind:value={dns.provider} enumName="DnsProvider" /></Row>
  {#if dns.provider !== 'system'}
    <Row label={tr('Chiffrement', 'Encryption')} path="security.dns.protocol"><Choice bind:value={dns.protocol} enumName="DnsProtocol" /></Row>
    <Row label="DNSSEC" path="security.dns.dnssec"><Choice bind:value={dns.dnssec} enumName="Dnssec" /></Row>
  {/if}
  {#if dns.provider === 'custom'}
    <Row label={tr('Serveurs', 'Servers')} stack path="security.dns.servers"><ListEditor bind:items={dns.servers} placeholder="1.1.1.1#cloudflare-dns.com" /></Row>
  {/if}
  {#if dns.provider === 'nextdns'}
    <Row label="NextDNS ID" path="security.dns.nextdns_id"><input bind:value={dns.nextdns_id} spellcheck="false" class="mono" /></Row>
  {/if}
</Section>

<Section title="/etc/hosts" count={n.hosts.length} open={n.hosts.length > 0} hint={tr('Une entrée par ligne : adresse puis noms (ex. 192.168.1.10 nas nas.lan).', 'One entry per line: address then names (e.g. 192.168.1.10 nas nas.lan).')}>
  <HostsEditor bind:hosts={n.hosts} />
</Section>
