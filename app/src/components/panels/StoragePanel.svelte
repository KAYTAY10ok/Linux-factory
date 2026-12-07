<script lang="ts">
  import Section from '../ui/Section.svelte';
  import Row from '../ui/Row.svelte';
  import Choice from '../ui/Choice.svelte';
  import Toggle from '../ui/Toggle.svelte';
  import Slider from '../ui/Slider.svelte';
  import ListEditor from '../ui/ListEditor.svelte';
  import PartitionBar from '../arch/PartitionBar.svelte';
  import { app, tr } from '../../lib/state.svelte';

  const r = $derived(app.recipe);
  const d = $derived(r.disk);
  const inst = $derived(r.installer);
  const autoOpts = $derived(d.filesystem === 'btrfs' ? 'compress=zstd:1,noatime' : 'noatime');
  import LowLayerBanner from '../ui/LowLayerBanner.svelte';
</script>

<LowLayerBanner node="disk" what={{ fr: "Les partitions se changent difficilement après l’installation.", en: "Partitions are hard to change after installing." }} />

<Section title={tr('Disposition', 'Layout')} hint={tr('Table GPT créée par systemd-repart. Sur une clé USB persistante et après installation, la dernière partition s’agrandit au premier démarrage pour remplir le disque.', 'GPT table created by systemd-repart. On a persistent USB stick and after installing, the last partition grows on first boot to fill the disk.')}>
  <PartitionBar />
  <Row label={tr('Taille de l’image', 'Image size')} path="disk.size_gb"><Slider bind:value={d.size_gb} min={8} max={256} unit="G" /></Row>
  <Row label={tr('Partition EFI', 'EFI partition')} path="disk.esp_size_mb"><Slider bind:value={d.esp_size_mb} min={256} max={4096} step={64} unit="M" /></Row>
  <Toggle bind:checked={d.home_partition} label={tr('Partition /home séparée', 'Separate /home partition')} />
  {#if d.home_partition}<Row label={tr('Taille /home', '/home size')} path="disk.home_size_gb"><Slider bind:value={d.home_size_gb} min={1} max={200} unit="G" /></Row>{/if}
</Section>

<Section title={tr('Système de fichiers', 'File system')}>
  <Row label={tr('Racine', 'Root')} path="disk.filesystem"><Choice bind:value={d.filesystem} enumName="Filesystem" /></Row>
  {#if d.filesystem === 'btrfs'}
    <Toggle bind:checked={d.snapshots} label={tr('Instantanés automatiques (snapper)', 'Automatic snapshots (snapper)')} />
    <Row label={tr('Sous-volumes', 'Subvolumes')} stack path="disk.subvolumes"><ListEditor bind:items={d.subvolumes} placeholder="/var/lib/docker" suggestions={['/home', '/var/log', '/var/cache', '/var/tmp', '/var/lib/docker', '/var/lib/libvirt', '/opt', '/srv', '/.snapshots']} /></Row>
  {/if}
  <Row label={tr('Options de montage', 'Mount options')} path="disk.mount_options"><input bind:value={d.mount_options} placeholder={`auto : ${autoOpts}`} spellcheck="false" class="mono" /></Row>
  <Toggle bind:checked={d.encryption} label={tr('Chiffrement LUKS2 (racine, swap et /home)', 'LUKS2 encryption (root, swap and /home)')} />
</Section>

<Section title="Swap">
  <Row label={tr('Type', 'Type')} path="disk.swap"><Choice bind:value={d.swap} enumName="Swap" /></Row>
  {#if d.swap !== 'none'}<Row label={tr('Taille', 'Size')} path="disk.swap_size_gb"><Slider bind:value={d.swap_size_gb} min={1} max={64} unit="G" /></Row>{/if}
</Section>

<Section title={tr('Installateur (clé USB)', 'Installer (USB stick)')} open={false} hint={tr('Ce que l’installateur demandera lors d’une installation depuis une clé. Rien n’est effacé sans confirmation.', 'What the installer asks when installing from a USB stick. Nothing is wiped without confirmation.')}>
  <Row label={tr('Mode', 'Mode')} path="installer.mode"><Choice bind:value={inst.mode} enumName="InstallerMode" /></Row>
  <Toggle bind:checked={inst.ask_disk} label={tr('Choisir le disque et les partitions', 'Choose disk and partitions')} />
  <Toggle bind:checked={inst.ask_network} label={tr('Configurer le réseau (Wi-Fi…)', 'Set up the network (Wi-Fi…)')} />
  <Toggle bind:checked={inst.ask_user} label={tr('Créer / modifier l’utilisateur', 'Create / edit the user')} />
  <Toggle bind:checked={inst.ask_locale} label={tr('Langue, clavier, fuseau', 'Language, keyboard, time zone')} />
</Section>
