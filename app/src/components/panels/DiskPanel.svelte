<script lang="ts">
  import Section from '../ui/Section.svelte';
  import Row from '../ui/Row.svelte';
  import Choice from '../ui/Choice.svelte';
  import Toggle from '../ui/Toggle.svelte';
  import Slider from '../ui/Slider.svelte';
  import { app, tr } from '../../lib/state.svelte';

  const r = $derived(app.recipe);
  const d = $derived(r.disk);
  const inst = $derived(r.installer);
</script>

<Section title={tr('Disque', 'Disk')} hint={tr('Disposition de l’image : partition EFI de 1 Go + partition système.', 'Image layout: 1 GB EFI partition + system partition.')}>
  <Row label={tr('Taille', 'Size')}><Slider bind:value={d.size_gb} min={8} max={256} unit={tr('Go', 'GB')} /></Row>
  <Row label={tr('Système de fichiers', 'File system')}><Choice bind:value={d.filesystem} enumName="Filesystem" /></Row>
  {#if d.filesystem === 'btrfs'}<Toggle bind:checked={d.snapshots} label={tr('Instantanés automatiques (snapper)', 'Automatic snapshots (snapper)')} />{/if}
  <Toggle bind:checked={d.encryption} label={tr('Chiffrement du disque (LUKS)', 'Disk encryption (LUKS)')} />
  <Row label={tr('Chargeur', 'Boot loader')}><Choice bind:value={d.bootloader} options={['systemd-boot', 'grub']} /></Row>
  <Toggle bind:checked={d.secure_boot} label="Secure Boot" />
  <Row label="Swap"><Choice bind:value={d.swap} enumName="Swap" /></Row>
  {#if d.swap !== 'none'}<Row label={tr('Taille du swap', 'Swap size')}><Slider bind:value={d.swap_size_gb} min={1} max={32} unit={tr('Go', 'GB')} /></Row>{/if}
</Section>

<Section title={tr('Installateur (clé USB)', 'Installer (USB stick)')} hint={tr('Pour l’installation depuis une clé : ce que l’installateur demandera. Le système en cours n’est jamais effacé sans confirmation.', 'For installing from a USB stick: what the installer will ask. The running system is never wiped without confirmation.')}>
  <Row label={tr('Mode', 'Mode')}><Choice bind:value={inst.mode} enumName="InstallerMode" /></Row>
  <Toggle bind:checked={inst.ask_disk} label={tr('Choisir le disque et les partitions', 'Choose disk and partitions')} />
  <Toggle bind:checked={inst.ask_network} label={tr('Configurer le réseau (Wi-Fi…)', 'Set up the network (Wi-Fi…)')} />
  <Toggle bind:checked={inst.ask_user} label={tr('Créer / modifier l’utilisateur', 'Create / edit the user')} />
  <Toggle bind:checked={inst.ask_locale} label={tr('Langue, clavier, fuseau', 'Language, keyboard, time zone')} />
</Section>
