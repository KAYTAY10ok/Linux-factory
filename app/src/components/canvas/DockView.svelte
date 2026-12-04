<script lang="ts">
  import Icon from '../Icon.svelte';
  import { app, palette } from '../../lib/state.svelte';
  import { appLabel, hashHue } from '../../lib/sim';

  const r = $derived(app.recipe);
  const d = $derived(r.dock);
  const p = $derived(palette());
  const size = $derived(d.icon_size);
  const radius = $derived(Math.min(r.appearance.windows.rounding + 6, size));
  const vertical = $derived(d.position === 'left' || d.position === 'right');
  const iconFor: Record<string, string> = { files: 'open', browser: 'globe', terminal: 'terminal' };
</script>

<div
  class="dock {d.position}"
  class:vertical
  class:selected={app.selected?.kind === 'dock'}
  class:autohide={d.autohide}
  style="--s:{size}px; --r:{radius}px; background:{p.surface}99; --line:{p.accent}"
  onpointerdown={(e) => {
    e.stopPropagation();
    app.selected = { kind: 'dock' };
    app.section = 'dock';
  }}
  role="toolbar"
  tabindex="-1"
>
  {#each d.apps as id, i (id + i)}
    {@const hue = hashHue(id)}
    <div class="app" title={appLabel(id, app.catalog?.apps)}>
      <div class="icon" style="background:linear-gradient(145deg, hsl({hue} 70% 62%), hsl({(hue + 40) % 360} 65% 45%))">
        {#if iconFor[id]}<Icon name={iconFor[id]} size={size * 0.5} stroke={2} />{:else}<span>{appLabel(id, app.catalog?.apps).slice(0, 1).toUpperCase()}</span>{/if}
      </div>
      {#if i < 2}<i class="dot" style="background:{p.foreground}"></i>{/if}
    </div>
  {/each}
</div>

<style>
  .dock { position: absolute; display: flex; gap: calc(var(--s) * 0.22); padding: calc(var(--s) * 0.2); border-radius: calc(var(--r) + 6px);
    backdrop-filter: blur(16px) saturate(1.4); border: 1px solid rgba(255, 255, 255, 0.16); z-index: 25; cursor: pointer; box-shadow: 0 10px 40px rgba(0, 0, 0, 0.3); }
  .dock.bottom { bottom: 14px; left: 50%; transform: translateX(-50%); }
  .dock.top { top: 60px; left: 50%; transform: translateX(-50%); }
  .dock.left { left: 14px; top: 50%; transform: translateY(-50%); flex-direction: column; }
  .dock.right { right: 14px; top: 50%; transform: translateY(-50%); flex-direction: column; }
  .dock.autohide { opacity: 0.55; }
  .dock.selected { outline: 2px dashed var(--line); outline-offset: 3px; }
  .app { position: relative; display: flex; flex-direction: column; align-items: center; }
  .icon { width: var(--s); height: var(--s); border-radius: calc(var(--s) * 0.26); display: grid; place-items: center; color: #fff; font-weight: 800;
    font-size: calc(var(--s) * 0.45); box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.35), 0 4px 10px rgba(0, 0, 0, 0.25); transition: transform 0.15s; }
  .icon:hover { transform: translateY(-6px) scale(1.12); }
  .dot { width: 5px; height: 5px; border-radius: 9px; position: absolute; bottom: calc(var(--s) * -0.16); }
  .vertical .dot { bottom: auto; left: calc(var(--s) * -0.16); top: 50%; }
</style>
