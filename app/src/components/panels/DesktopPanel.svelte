<script lang="ts">
  import Section from '../ui/Section.svelte';
  import Row from '../ui/Row.svelte';
  import Choice from '../ui/Choice.svelte';
  import Toggle from '../ui/Toggle.svelte';
  import Slider from '../ui/Slider.svelte';
  import Icon from '../Icon.svelte';
  import { app, tr } from '../../lib/state.svelte';

  const r = $derived(app.recipe);
  const d = $derived(r.desktop);
</script>

<Section title={tr('Environnement', 'Environment')} hint={tr('Hyprland est le gestionnaire de fenêtres en mosaïque des captures de référence : animations, flou, bordures, tout est réglable.', 'Hyprland is the tiling window manager of the reference shots: animations, blur, borders, everything is adjustable.')}>
  <Row label={tr('Bureau', 'Desktop')}><Choice bind:value={d.environment} enumName="Environment" /></Row>
  <Row label={tr('Écran de connexion', 'Login screen')}><Choice bind:value={d.display_manager} enumName="DisplayManager" /></Row>
  <Row label={tr('Verrouillage', 'Lock screen')}><Choice bind:value={d.lock_screen} enumName="LockScreen" /></Row>
</Section>

<Section title={tr('Applications de base', 'Core apps')}>
  <Row label="Terminal"><Choice bind:value={d.terminal} enumName="Terminal" /></Row>
  <Row label="Shell"><Choice bind:value={d.shell} enumName="Shell" /></Row>
  <Row label={tr('Invite', 'Prompt')}><Choice bind:value={d.prompt} enumName="Prompt" /></Row>
  <Row label={tr('Lanceur', 'Launcher')}><Choice bind:value={d.launcher} enumName="Launcher" /></Row>
  <Row label={tr('Fichiers', 'Files')}><Choice bind:value={d.file_manager} enumName="FileManager" /></Row>
  <Row label="Notifications"><Choice bind:value={d.notifications} enumName="Notifications" /></Row>
</Section>

<Section title={tr('Mise en veille', 'Idle')}>
  <Toggle bind:checked={d.idle.enabled} label={tr('Verrouiller et éteindre l’écran après inactivité', 'Lock and turn off the screen when idle')} />
  {#if d.idle.enabled}
    <Row label={tr('Verrouiller après', 'Lock after')}><Slider bind:value={d.idle.lock_after_min} min={1} max={60} unit="min" /></Row>
    <Row label={tr('Écran éteint après', 'Screen off after')}><Slider bind:value={d.idle.screen_off_after_min} min={1} max={90} unit="min" /></Row>
  {/if}
</Section>

<Section title={tr('Raccourcis clavier', 'Keyboard shortcuts')} hint={tr('Les raccourcis par défaut : Super+Entrée terminal, Super+D lanceur, Super+Q fermer, Super+1…9 espaces.', 'Defaults: Super+Enter terminal, Super+D launcher, Super+Q close, Super+1…9 workspaces.')}>
  <Row label={tr('Touche principale', 'Main modifier')}>
    <select bind:value={r.keybinds.modifier}>{#each ['SUPER', 'ALT', 'CTRL'] as m}<option>{m}</option>{/each}</select>
  </Row>
  <Row label={tr('Disposition', 'Layout')}><input bind:value={r.keybinds.keyboard_layout} placeholder={r.base.keymap} spellcheck="false" /></Row>
  {#each r.keybinds.custom as kb, i}
    <div class="kb">
      <input bind:value={kb.keys} placeholder="SUPER, B" spellcheck="false" />
      <input bind:value={kb.action} placeholder="exec, firefox" spellcheck="false" />
      <button class="icon-btn" onclick={() => r.keybinds.custom.splice(i, 1)}><Icon name="trash" size={14} /></button>
    </div>
  {/each}
  <button class="add" onclick={() => r.keybinds.custom.push({ keys: 'SUPER, B', action: 'exec, firefox' })}><Icon name="plus" size={14} /> {tr('Ajouter un raccourci', 'Add a shortcut')}</button>
</Section>

<style>
  .kb { display: grid; grid-template-columns: 1fr 1.3fr auto; gap: 6px; }
  .add { display: flex; align-items: center; justify-content: center; gap: 6px; padding: 7px; border-radius: var(--r); border: 1px dashed var(--line-2); background: transparent; color: var(--fg-2); cursor: pointer; }
  .icon-btn { border: 0; background: transparent; color: var(--muted); cursor: pointer; display: flex; align-items: center; }
</style>
