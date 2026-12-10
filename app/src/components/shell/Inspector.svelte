<script lang="ts">
  // Properties of the selected section (After Effects-like inspector).
  import Icon from '../Icon.svelte';
  import DistroPanel from '../panels/DistroPanel.svelte';
  import HardwarePanel from '../panels/HardwarePanel.svelte';
  import StoragePanel from '../panels/StoragePanel.svelte';
  import BootPanel from '../panels/BootPanel.svelte';
  import KernelPanel from '../panels/KernelPanel.svelte';
  import ServicesPanel from '../panels/ServicesPanel.svelte';
  import NetworkPanel from '../panels/NetworkPanel.svelte';
  import AudioPanel from '../panels/AudioPanel.svelte';
  import SecurityPanel from '../panels/SecurityPanel.svelte';
  import UsersPanel from '../panels/UsersPanel.svelte';
  import LocalePanel from '../panels/LocalePanel.svelte';
  import AppsPanel from '../panels/AppsPanel.svelte';
  import DesktopPanel from '../panels/DesktopPanel.svelte';
  import AppearancePanel from '../panels/AppearancePanel.svelte';
  import EffectsPanel from '../panels/EffectsPanel.svelte';
  import BarPanel from '../panels/BarPanel.svelte';
  import WidgetsPanel from '../panels/WidgetsPanel.svelte';
  import DockPanel from '../panels/DockPanel.svelte';
  import StartupPanel from '../panels/StartupPanel.svelte';
  import OutputPanel from '../panels/OutputPanel.svelte';
  import { SECTIONS, app, goTo, sectionIssues, tr } from '../../lib/state.svelte';

  const PANELS: Record<string, any> = {
    distro: DistroPanel, hardware: HardwarePanel, storage: StoragePanel, boot: BootPanel, kernel: KernelPanel,
    services: ServicesPanel, network: NetworkPanel, audio: AudioPanel, security: SecurityPanel, users: UsersPanel,
    locale: LocalePanel, apps: AppsPanel, desktop: DesktopPanel, appearance: AppearancePanel, effects: EffectsPanel, bar: BarPanel,
    widgets: WidgetsPanel, dock: DockPanel, startup: StartupPanel, output: OutputPanel,
  };
  const s = $derived(SECTIONS.find((x) => x.id === app.section) ?? SECTIONS[0]);
  const Panel = $derived(PANELS[s.id]);
  const iss = $derived(sectionIssues(s.id));
  let bodyEl = $state<HTMLElement>();
  $effect(() => {
    void app.section;
    if (bodyEl) bodyEl.scrollTop = 0;
  });
  const GROUPS: [string, string, string][] = [['system', 'Système', 'System'], ['session', 'Session & bureau', 'Session & desktop'], ['output', 'Sortie', 'Output']];
</script>

<aside class="inspector">
  <div class="head">
    <span class="caps">{tr('Propriétés', 'Properties')}</span>
    <button class="x" onclick={() => (app.inspectorOpen = false)} title={tr('Masquer (Ctrl+I)', 'Hide (Ctrl+I)')}><Icon name="panelRight" size={13} /></button>
  </div>
  <div class="pick">
    <span class="ico"><Icon name={s.icon} size={15} /></span>
    <select value={s.id} onchange={(e) => goTo((e.target as HTMLSelectElement).value)} aria-label={tr('Section', 'Section')}>
      {#each GROUPS as [g, fr, en]}
        <optgroup label={tr(fr, en)}>
          {#each SECTIONS.filter((x) => x.group === g) as o}<option value={o.id}>{tr(o.fr, o.en)}</option>{/each}
        </optgroup>
      {/each}
    </select>
  </div>
  <div class="keys mono" title={tr('Clés de la recette (lf get / lf set)', 'Recipe keys (lf get / lf set)')}>
    {#each s.keys.slice(0, 4) as k}<span>{k}</span>{/each}{#if s.keys.length > 4}<span>+{s.keys.length - 4}</span>{/if}
  </div>
  {#if iss.length}
    <div class="issues">
      {#each iss as i}
        <div class="iss {i.level}"><Icon name="alert" size={12} /><span>{app.lang === 'fr' ? i.fr : i.en}</span></div>
      {/each}
    </div>
  {/if}
  <div class="body" bind:this={bodyEl}>
    {#key s.id}<Panel />{/key}
  </div>
</aside>

<style>
  .inspector { display: flex; flex-direction: column; height: 100%; background: var(--bg-1); border-left: 1px solid var(--line); min-width: 0; }
  .head { display: flex; align-items: center; justify-content: space-between; height: 32px; padding: 0 6px 0 12px; flex: 0 0 auto; }
  .x { display: grid; place-items: center; width: 24px; height: 24px; border: 0; border-radius: var(--r); background: transparent; color: var(--dim); cursor: pointer; }
  .x:hover { color: var(--fg); background: var(--bg-3); }
  .pick { display: flex; align-items: center; gap: 0; margin: 0 10px 6px; }
  .ico { display: grid; place-items: center; width: 28px; height: 28px; margin-right: 6px; border-radius: var(--r); background: var(--accent-bg); color: var(--accent-2); flex: 0 0 auto; }
  .pick select { height: 28px; font-weight: 500; font-size: 13px; background-color: var(--bg-2); }
  .keys { display: flex; flex-wrap: wrap; gap: 3px; padding: 0 10px 8px; font-size: 10px; }
  .keys span { padding: 1px 6px; border-radius: 4px; background: var(--bg-0); border: 1px solid var(--line); color: var(--muted); font-family: var(--mono); }
  .issues { display: flex; flex-direction: column; border-top: 1px solid var(--line); }
  .iss { display: flex; gap: 7px; align-items: flex-start; padding: 6px 10px; font-size: 11.5px; line-height: 1.35; border-bottom: 1px solid var(--line); }
  .iss :global(svg) { flex: 0 0 auto; margin-top: 1px; }
  .iss.error { color: var(--err); background: color-mix(in srgb, var(--err) 8%, transparent); }
  .iss.warning { color: var(--warn); background: color-mix(in srgb, var(--warn) 6%, transparent); }
  .iss span { color: var(--fg-2); }
  .body { flex: 1; overflow-y: auto; overflow-x: hidden; min-height: 0; border-top: 1px solid var(--line); }
</style>
