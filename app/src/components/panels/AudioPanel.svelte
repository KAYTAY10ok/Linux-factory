<script lang="ts">
  import Section from '../ui/Section.svelte';
  import Toggle from '../ui/Toggle.svelte';
  import Segmented from '../ui/Segmented.svelte';
  import { app, tr } from '../../lib/state.svelte';
  import { label } from '../../lib/labels';

  const a = $derived(app.recipe.system.audio);
  const opts = $derived((app.enums.AudioServer ?? ['pipewire', 'pulseaudio', 'none']).map((v) => ({ value: v, label: label(v, app.lang) })));
</script>

<Section title={tr('Serveur audio', 'Sound server')} hint={tr('PipeWire gère le son, le Bluetooth et le partage d’écran (portails Wayland). PulseAudio reste disponible pour la compatibilité.', 'PipeWire handles sound, Bluetooth and screen sharing (Wayland portals). PulseAudio stays available for compatibility.')}>
  <Segmented bind:value={a.server} options={opts} />
  {#if a.server === 'pipewire'}
    <Toggle bind:checked={a.low_latency} label={tr('Basse latence (quantum 64 — MAO, jeux)', 'Low latency (quantum 64 — music production, games)')} />
  {/if}
</Section>

<Section title="Bluetooth">
  <Toggle bind:checked={a.bluetooth} label={tr('Bluetooth (BlueZ + applet)', 'Bluetooth (BlueZ + applet)')} />
</Section>
