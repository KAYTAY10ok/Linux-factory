<script lang="ts">
  import Section from '../ui/Section.svelte';
  import Row from '../ui/Row.svelte';
  import Toggle from '../ui/Toggle.svelte';
  import Slider from '../ui/Slider.svelte';
  import ListEditor from '../ui/ListEditor.svelte';
  import KeyValue from '../ui/KeyValue.svelte';
  import { app, i18n, tr } from '../../lib/state.svelte';

  const r = $derived(app.recipe);
  const s = $derived(r.system);
  const svc = $derived(s.services);
  // Units the engine enables, with the component that brings them.
  const units = $derived.by(() => {
    const seen = new Map<string, string>();
    // The most specific component wins: "init" lists every unit, so it comes last.
    const nodes = (app.preview?.stack?.layers ?? []).flatMap((l) => l.nodes).sort((a, b) => Number(a.id === 'init') - Number(b.id === 'init'));
    for (const n of nodes) for (const u of n.units) if (!seen.has(u)) seen.set(u, i18n(n.title));
    for (const u of svc.enable) if (!seen.has(u)) seen.set(u, tr('ajouté', 'added'));
    // Disabled or masked units leave the engine's list: keep them here to re-enable.
    for (const u of [...svc.disable, ...svc.mask]) if (!seen.has(u)) seen.set(u, tr('recette', 'recipe'));
    return [...seen.entries()].sort((a, b) => a[0].localeCompare(b[0]));
  });
  function state(u: string) {
    if (svc.mask.includes(u)) return 'masked';
    if (svc.disable.includes(u)) return 'disabled';
    return 'enabled';
  }
  function cycle(u: string) {
    const st = state(u);
    svc.disable = svc.disable.filter((x) => x !== u);
    svc.mask = svc.mask.filter((x) => x !== u);
    if (st === 'enabled') svc.disable.push(u);
    else if (st === 'disabled') svc.mask.push(u);
  }
  const LABEL: Record<string, [string, string]> = { enabled: ['activé', 'enabled'], disabled: ['désactivé', 'disabled'], masked: ['masqué', 'masked'] };
</script>

<Section title={tr('Units systemd', 'systemd units')} count={units.length} hint={tr('Activées dans l’image. Clique sur l’état pour désactiver puis masquer.', 'Enabled in the image. Click the state to disable, then mask.')}>
  <div class="units">
    {#each units as [u, from]}
      {@const st = state(u)}
      <div class="unit">
        <span class="dot {st}"></span>
        <span class="un mono" title={u}>{u}</span>
        <span class="from">{from}</span>
        <button class="st {st}" onclick={() => cycle(u)}>{tr(...LABEL[st])}</button>
      </div>
    {/each}
  </div>
</Section>

<Section title={tr('Units supplémentaires', 'Extra units')} open={svc.enable.length + svc.disable.length + svc.mask.length > 0}>
  <Row label={tr('Activer', 'Enable')} stack path="system.services.enable"><ListEditor bind:items={svc.enable} placeholder="sshd.service" suggestions={['sshd.service', 'docker.service', 'libvirtd.service', 'cups.service', 'avahi-daemon.service', 'tlp.service', 'power-profiles-daemon.service', 'paccache.timer', 'reflector.timer']} /></Row>
  <Row label={tr('Désactiver', 'Disable')} stack path="system.services.disable"><ListEditor bind:items={svc.disable} placeholder="ModemManager.service" /></Row>
  <Row label={tr('Masquer', 'Mask')} stack path="system.services.mask"><ListEditor bind:items={svc.mask} placeholder="systemd-networkd-wait-online.service" suggestions={['systemd-networkd-wait-online.service', 'NetworkManager-wait-online.service', 'ModemManager.service']} /></Row>
</Section>

<Section title={tr('Journal & mémoire', 'Journal & memory')}>
  <Toggle bind:checked={s.journal.persistent} label={tr('Journal persistant (survit au redémarrage)', 'Persistent journal (survives reboots)')} />
  <Row label={tr('Taille max', 'Max size')} path="system.journal.max_use_mb"><Slider bind:value={s.journal.max_use_mb} min={16} max={4096} step={16} unit="M" /></Row>
  <Toggle bind:checked={s.oomd} label={tr('systemd-oomd (évite les gels quand la mémoire manque)', 'systemd-oomd (avoids freezes when memory runs out)')} />
  <Toggle bind:checked={s.ntp} label={tr('Synchronisation de l’heure (NTP)', 'Time synchronization (NTP)')} />
</Section>

<Section title={tr('Variables d’environnement', 'Environment variables')} count={Object.keys(s.environment).length} hint={tr('Pour toutes les sessions (environment.d, profile.d et Hyprland).', 'For every session (environment.d, profile.d and Hyprland).')}>
  <KeyValue bind:map={s.environment} keyPlaceholder={tr('NOM (ex. EDITOR)', 'NAME (e.g. EDITOR)')} valuePlaceholder={tr('valeur', 'value')} />
</Section>

<style>
  .units { display: flex; flex-direction: column; border: 1px solid var(--line-2); background: var(--bg-0); max-height: 320px; overflow-y: auto; }
  .unit { display: grid; grid-template-columns: 8px 1fr auto auto; align-items: center; gap: 7px; height: 24px; padding: 0 4px 0 8px; border-bottom: 1px solid var(--line); }
  .unit:last-child { border-bottom: 0; }
  .unit:hover { background: var(--bg-2); }
  .dot { width: 6px; height: 6px; background: var(--ok); }
  .dot.disabled { background: var(--dim); }
  .dot.masked { background: var(--err); }
  .un { font-size: 11px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .from { font-size: 10.5px; color: var(--dim); white-space: nowrap; max-width: 90px; overflow: hidden; text-overflow: ellipsis; }
  .st { border: 1px solid var(--line-2); background: transparent; font-size: 10px; padding: 1px 5px; cursor: pointer; width: 64px; }
  .st.enabled { color: var(--ok); }
  .st.disabled { color: var(--muted); }
  .st.masked { color: var(--err); }
  .st:hover { background: var(--bg-3); }
</style>
