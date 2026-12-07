<script lang="ts">
  // Warning at the top of the panels that edit the low layers (kernel, boot, storage, hardware).
  import Icon from '../Icon.svelte';
  import { app, openTab, tr } from '../../lib/state.svelte';

  let { node, what }: { node: string; what: { fr: string; en: string } } = $props();
</script>

<div class="low" role="note">
  <Icon name="warn" size={14} />
  <div>
    <b>{tr('Couche basse', 'Low layer')}</b> · {tr(what.fr, what.en)}
    {tr('Une mauvaise valeur peut empêcher le système construit de démarrer. Ton ordinateur n’est pas touché : teste l’image en VM avant de l’installer.', 'A bad value can stop the built system from booting. Your computer is not touched: test the image in a VM before installing it.')}
    <button class="lnk" onclick={() => { app.archNode = node; openTab('architecture'); }}>{tr('Voir les risques', 'See the risks')} →</button>
  </div>
</div>

<style>
  .low { display: flex; gap: 8px; align-items: flex-start; margin: 8px 10px 2px; padding: 7px 9px; border: 1px solid color-mix(in srgb, var(--warn) 45%, transparent); border-left: 3px solid var(--warn); background: color-mix(in srgb, var(--warn) 7%, transparent); font-size: 11.5px; line-height: 1.45; color: var(--fg-2); }
  .low > :global(svg) { color: var(--warn); flex-shrink: 0; margin-top: 2px; }
  b { color: var(--warn); }
  .lnk { border: 0; background: transparent; color: var(--accent-2); cursor: pointer; padding: 0; font-size: 11.5px; }
  .lnk:hover { text-decoration: underline; }
</style>
