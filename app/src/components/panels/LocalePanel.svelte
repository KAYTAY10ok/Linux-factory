<script lang="ts">
  import Section from '../ui/Section.svelte';
  import Row from '../ui/Row.svelte';
  import { app, tr } from '../../lib/state.svelte';

  const r = $derived(app.recipe);
</script>

<Section title={tr('Langue et région', 'Language and region')}>
  <Row label="Locale" path="base.locale"><input bind:value={r.base.locale} list="lf-locales" spellcheck="false" class="mono" /></Row>
  <Row label={tr('Fuseau horaire', 'Time zone')} path="base.timezone"><input bind:value={r.base.timezone} list="lf-zones" spellcheck="false" class="mono" /></Row>
</Section>

<Section title={tr('Clavier', 'Keyboard')}>
  <Row label={tr('Console (TTY)', 'Console (TTY)')} path="base.keymap"><input bind:value={r.base.keymap} list="lf-keymaps" spellcheck="false" class="mono" /></Row>
  <Row label={tr('Session graphique', 'Graphical session')} path="keybinds.keyboard_layout"><input bind:value={r.keybinds.keyboard_layout} list="lf-xkb" spellcheck="false" class="mono" placeholder={`${tr('comme la console', 'same as console')} (${r.base.keymap})`} /></Row>
</Section>

<datalist id="lf-locales">{#each ['fr_FR.UTF-8', 'fr_BE.UTF-8', 'fr_CA.UTF-8', 'fr_CH.UTF-8', 'en_US.UTF-8', 'en_GB.UTF-8', 'de_DE.UTF-8', 'es_ES.UTF-8', 'it_IT.UTF-8', 'pt_BR.UTF-8'] as l}<option value={l}></option>{/each}</datalist>
<datalist id="lf-keymaps">{#each ['fr', 'fr-latin9', 'be-latin1', 'ch-fr', 'cf', 'us', 'uk', 'de', 'es', 'it', 'br-abnt2'] as l}<option value={l}></option>{/each}</datalist>
<datalist id="lf-xkb">{#each ['fr', 'fr(oss)', 'be', 'ch(fr)', 'ca', 'us', 'us(intl)', 'gb', 'de', 'es', 'it', 'br'] as l}<option value={l}></option>{/each}</datalist>
<datalist id="lf-zones">{#each ['Europe/Paris', 'Europe/Brussels', 'Europe/Zurich', 'America/Montreal', 'America/New_York', 'America/Los_Angeles', 'Europe/London', 'Africa/Casablanca', 'UTC'] as l}<option value={l}></option>{/each}</datalist>
