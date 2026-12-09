<script lang="ts">
  // The whole operating system as a layered diagram, from the applications down to the
  // kernel and the hardware boundary. Every block is a component of the image: selecting it
  // shows what it does, what a wrong value can break, and its quick options. The low layers
  // (kernel, boot, storage, hardware) are locked until the user has read the warning, and a
  // risky value always asks for confirmation.
  import Icon from '../Icon.svelte';
  import StackDiagram from './StackDiagram.svelte';
  import StackIso from './StackIso.svelte';
  import StackList from './StackList.svelte';
  import { app, goTo, i18n, openTab, tr } from '../../lib/state.svelte';
  import { exec } from '../../lib/console';
  import { RISK, atLeast, knobCommand, knobValue, riskLabel, riskOf, setKnob } from '../../lib/knobs';
  import { ZONE, isLow, layerColor, setArchView, type ArchView } from '../../lib/arch';
  import type { Knob, StackLayer, StackNode } from '../../lib/types';

  const stack = $derived(app.preview?.stack);
  const r = $derived(app.recipe);
  const VIEWS: { id: ArchView; icon: string; fr: string; en: string }[] = [
    { id: 'diagram', icon: 'layers', fr: 'Schéma', en: 'Diagram' },
    { id: 'iso', icon: 'stack', fr: 'Pile 3D', en: '3D stack' },
    { id: 'list', icon: 'layout', fr: 'Liste', en: 'List' },
  ];

  const layerOf = (id: string) => stack?.layers.find((l) => l.nodes.some((n) => n.id === id));
  const selected = $derived(stack?.layers.flatMap((l) => l.nodes).find((n) => n.id === app.archNode));
  const selLayer = $derived(selected ? layerOf(selected.id) : undefined);
  const locked = $derived(isLow(selLayer) && !app.unlocked[selLayer!.zone]);
  const pretty = (p: string) => p.replace(/^mkosi\.extra\/etc\/skel\//, '~/').replace(/^mkosi\.extra\//, '/');

  let pending = $state<{ k: Knob; v: string; el?: HTMLSelectElement | HTMLInputElement } | null>(null);
  const pendingRisk = $derived(pending ? riskOf(pending.k, pending.v) : null);

  function pick(n: StackNode) {
    app.archNode = n.id;
    goTo(n.section);
  }
  /** Apply a value; a high or critical one asks first. */
  function request(k: Knob, v: string, el?: HTMLSelectElement | HTMLInputElement) {
    if (v === knobValue(k)) return;
    if (atLeast(riskOf(k, v).level, 'high')) pending = { k, v, el };
    else setKnob(k, v);
  }
  function confirm(ok: boolean) {
    if (!pending) return;
    if (ok) setKnob(pending.k, pending.v);
    else if (pending.el) pending.el.value = knobValue(pending.k);
    pending = null;
  }
  function key(e: KeyboardEvent) {
    const t = e.target as HTMLElement;
    if (pending) {
      if (e.key === 'Escape') { confirm(false); e.preventDefault(); }
      return;
    }
    if (!stack || !app.archNode || app.palette || app.dialog || e.ctrlKey || e.metaKey || e.altKey) return;
    if (t && (t.tagName === 'INPUT' || t.tagName === 'TEXTAREA' || t.tagName === 'SELECT')) return;
    const flat = stack.layers.flatMap((l) => l.nodes);
    const i = flat.findIndex((n) => n.id === app.archNode);
    if (e.key === 'ArrowRight' || e.key === 'ArrowDown') { pick(flat[Math.min(flat.length - 1, i + 1)]); e.preventDefault(); }
    if (e.key === 'ArrowLeft' || e.key === 'ArrowUp') { pick(flat[Math.max(0, i - 1)]); e.preventDefault(); }
    if (e.key === 'Escape') app.archNode = '';
  }
  const label = (k: Knob, v: string) => {
    const c = k.choices.find((x) => x.value === v);
    return c ? i18n(c.label) : v || tr('par défaut', 'default');
  };
</script>

<svelte:window onkeydown={key} />

<div class="arch">
  {#if !stack}
    <div class="empty">{app.preview?.error ?? tr('Calcul de l’architecture…', 'Computing the architecture…')}</div>
  {:else}
    <div class="scroll">
      <header class="top">
        <div class="id">
          <div class="nm">{stack.name}</div>
          <div class="sub">{app.catalog?.distros[stack.distro]?.name ?? stack.distro} {stack.release} · {stack.arch} · systemd · {r.desktop.environment}</div>
        </div>
        <div class="totals">
          <div class="tot"><b>{stack.layers.length}</b><span>{tr('couches', 'layers')}</span></div>
          <div class="tot"><b>{stack.layers.reduce((a, l) => a + l.nodes.length, 0)}</b><span>{tr('composants', 'components')}</span></div>
          <div class="tot"><b>{stack.totals.packages}</b><span>{tr('paquets', 'packages')}</span></div>
          <div class="tot"><b>{stack.totals.units}</b><span>units systemd</span></div>
          <div class="tot"><b>{stack.totals.files}</b><span>{tr('fichiers', 'files')}</span></div>
          {#if stack.totals.first_boot}<div class="tot"><b>{stack.totals.first_boot}</b><span>{tr('au 1er boot', 'first boot')}</span></div>{/if}
        </div>
      </header>
      <div class="bar">
        <div class="views" role="tablist" aria-label={tr('Vue', 'View')}>
          {#each VIEWS as v (v.id)}
            <button role="tab" aria-selected={app.archView === v.id} class:on={app.archView === v.id} onclick={() => setArchView(v.id)}><Icon name={v.icon} size={13} /> {tr(v.fr, v.en)}</button>
          {/each}
        </div>
        <div class="legend">
          <span class="lg-t">{tr('Risque si on modifie', 'Risk when changed')}</span>
          {#each ['safe', 'low', 'medium', 'high', 'critical'] as l}
            <span class="lg"><i style="background:{RISK[l as keyof typeof RISK].color}"></i>{riskLabel(l as keyof typeof RISK)}</span>
          {/each}
        </div>
      </div>

      {#if app.archView === 'iso'}
        <StackIso {stack} onpick={pick} />
      {:else if app.archView === 'list'}
        <StackList {stack} onpick={pick} />
      {:else}
        <StackDiagram {stack} onpick={pick} />
      {/if}
    </div>

    {#if selected && selLayer}
      {@const risk = selected.risk}
      <div class="detail" style="--rc:{RISK[risk.level].color}">
        <div class="dh">
          <span class="dl" style="color:{layerColor(selLayer.id)}">{tr(ZONE[selLayer.zone].fr, ZONE[selLayer.zone].en)} › {i18n(selLayer.title)}</span>
          <Icon name="chevRight" size={11} />
          <b>{i18n(selected.title)}</b>
          <span class="mono val">{selected.value}</span>
          <span class="rchip">{riskLabel(risk.level)}</span>
          <span class="grow"></span>
          <button class="btn" onclick={() => { goTo(selected.section); app.inspectorOpen = true; }}><Icon name="sliders" size={12} /> {tr('Toutes les propriétés', 'All properties')}</button>
          <button class="btn ghost" onclick={() => (app.archNode = '')} aria-label="close"><Icon name="x" size={12} /></button>
        </div>

        <div class="dbody">
          <div class="riskbox" class:big={atLeast(risk.level, 'medium')}>
            <p class="dd">{i18n(selected.detail)}</p>
            {#if atLeast(risk.level, 'low')}
              <div class="rb"><b><Icon name="warn" size={12} /> {tr('Ce qui peut casser', 'What can break')}</b><p>{i18n(risk.breaks)}</p></div>
              <div class="rb"><b><Icon name="refresh" size={12} /> {tr('Pour s’en sortir', 'How to recover')}</b><p>{i18n(risk.recover)}</p></div>
            {:else}
              <div class="rb"><p>{i18n(risk.breaks)}</p></div>
            {/if}
          </div>

          <div class="knobs">
            {#if locked}
              <div class="gate" style="--rc:{RISK[selLayer.risk].color}">
                <div class="gh"><Icon name="warn" size={16} /> {tr('Couche basse', 'Low layer')} : {tr(ZONE[selLayer.zone].fr, ZONE[selLayer.zone].en)}</div>
                <p>{tr(ZONE[selLayer.zone].dfr, ZONE[selLayer.zone].den)}</p>
                <p>{tr(
                  'Une mauvaise valeur ici peut empêcher le système construit de démarrer, ou le rendre instable. Ton ordinateur actuel n’est pas touché : seule l’image est concernée. Teste toujours en VM avant d’installer ou d’écrire une clé.',
                  'A bad value here can stop the built system from booting, or make it unstable. Your current computer is not touched: only the image is. Always test in a VM before installing or writing a stick.',
                )}</p>
                <button class="btn warnb" onclick={() => (app.unlocked[selLayer.zone] = true)}><Icon name="lock" size={12} /> {tr('J’ai compris, déverrouiller cette couche', 'I understand, unlock this layer')}</button>
              </div>
            {/if}
            {#if selected.knobs.length}
              <div class="kgrid" class:dim={locked}>
                {#each selected.knobs as k (k.id)}
                  {@const v = knobValue(k)}
                  {@const rk = riskOf(k, v)}
                  <div class="knob" class:changed={v !== k.default}>
                    <div class="kl" title={i18n(k.help)}>
                      <span>{i18n(k.label)}</span>
                      {#if v !== k.default}<button class="reset" disabled={locked} onclick={() => request(k, k.default)} title={`${tr('Revenir à', 'Back to')} « ${label(k, k.default)} »`}><Icon name="undo" size={11} /></button>{/if}
                    </div>
                    <div class="kc">
                      {#if k.ty === 'bool'}
                        <div class="seg">
                          {#each k.choices as c}
                            <button class:on={v === c.value} disabled={locked} onclick={() => request(k, c.value)} style={atLeast(c.risk, 'medium') ? `--cr:${RISK[c.risk].color}` : ''} class:risky={atLeast(c.risk, 'medium')}>{i18n(c.label)}</button>
                          {/each}
                        </div>
                      {:else if k.ty === 'number'}
                        <input type="number" min={k.min} max={k.max} value={v} disabled={locked} onchange={(e) => request(k, (e.target as HTMLInputElement).value, e.target as HTMLInputElement)} />
                      {:else}
                        <select value={v} disabled={locked} onchange={(e) => request(k, (e.target as HTMLSelectElement).value, e.target as HTMLSelectElement)}>
                          {#each k.choices as c}
                            <option value={c.value}>{i18n(c.label)}{atLeast(c.risk, 'high') ? '  ▲' : atLeast(c.risk, 'medium') ? '  △' : ''}</option>
                          {/each}
                          {#if v && !k.choices.some((c) => c.value === v)}<option value={v}>{v}</option>{/if}
                        </select>
                      {/if}
                    </div>
                    <div class="kh">
                      {#if atLeast(rk.level, 'medium') && rk.why}
                        <span class="kw" style="color:{RISK[rk.level].color}"><Icon name="warn" size={10} /> {rk.why}</span>
                      {:else}
                        <span>{i18n(k.help)}</span>
                      {/if}
                    </div>
                  </div>
                {/each}
              </div>
            {:else}
              <p class="none">{tr('Pas d’option rapide pour ce composant : utilise « Toutes les propriétés ».', 'No quick option for this component: use “All properties”.')}</p>
            {/if}
          </div>
        </div>

        <details class="tech">
          <summary>{tr('Détails techniques', 'Technical details')} · {selected.packages.length} {tr('paquets', 'packages')} · {selected.units.length} units · {selected.files.length} {tr('fichiers', 'files')}</summary>
          <div class="dgrid">
            <div class="dcol">
              <div class="caps">{tr('Clés de la recette', 'Recipe keys')}</div>
              {#each selected.keys as k}
                <button class="key mono" onclick={() => { app.bottom = 'terminal'; exec(`get ${k}`); }} title={`lf get ${k}`}>{k}</button>
              {/each}
            </div>
            <div class="dcol">
              <div class="caps">{tr('Paquets', 'Packages')} <span class="mono">{selected.packages.length}</span></div>
              <div class="chips">{#each selected.packages as p}<span class="chip mono">{p}</span>{:else}<span class="none">—</span>{/each}</div>
            </div>
            <div class="dcol">
              <div class="caps">Units <span class="mono">{selected.units.length}</span></div>
              {#each selected.units as u}<span class="unit mono">{u}</span>{:else}<span class="none">—</span>{/each}
            </div>
            <div class="dcol">
              <div class="caps">{tr('Fichiers générés', 'Generated files')} <span class="mono">{selected.files.length}</span></div>
              {#each selected.files as f}<button class="file mono" onclick={() => openTab('file', f)} title={f}>{pretty(f)}</button>{:else}<span class="none">—</span>{/each}
            </div>
          </div>
        </details>
      </div>
    {/if}

    {#if pending && pendingRisk}
      <div class="scrim" role="presentation" onpointerdown={() => confirm(false)}></div>
      <div class="confirm" role="alertdialog" aria-label={tr('Confirmer un réglage risqué', 'Confirm a risky setting')} style="--rc:{RISK[pendingRisk.level].color}">
        <div class="ch"><Icon name="warn" size={18} /> {riskLabel(pendingRisk.level)}</div>
        <p class="cq">{i18n(pending.k.label)} : <b>{label(pending.k, knobValue(pending.k))}</b> → <b class="to">{label(pending.k, pending.v)}</b></p>
        <p class="cw">{pendingRisk.why}</p>
        <p class="cn">{tr('Seule l’image construite est concernée. Teste-la en VM avant de l’installer ou de l’écrire sur une clé. Tu pourras revenir en arrière avec Ctrl+Z ou le bouton ↶.', 'Only the built image is affected. Test it in a VM before installing it or writing it to a stick. You can go back with Ctrl+Z or the ↶ button.')}</p>
        <code class="cc">{knobCommand(pending.k, pending.v)}</code>
        <div class="cf">
          <button class="btn" onclick={() => confirm(false)}>{tr('Annuler', 'Cancel')}</button>
          <button class="btn danger" onclick={() => confirm(true)}>{tr('Appliquer quand même', 'Apply anyway')}</button>
        </div>
      </div>
    {/if}
  {/if}
</div>

<style>
  .arch { display: flex; flex-direction: column; height: 100%; min-height: 0; outline: none; background: var(--bg); position: relative; }
  .scroll { flex: 1; overflow: auto; min-height: 0; padding: 18px 24px 32px;
    background-image: radial-gradient(circle at 1px 1px, #ffffff0b 1px, transparent 0); background-size: 18px 18px; }
  .empty { padding: 30px; color: var(--muted); }
  .top { display: flex; align-items: flex-end; justify-content: space-between; gap: 20px; flex-wrap: wrap; margin-bottom: 14px; }
  .nm { font-size: 20px; font-weight: 600; letter-spacing: -0.015em; }
  .sub { color: var(--muted); font-size: 12px; margin-top: 3px; }
  .totals { display: flex; border: 1px solid var(--line-2); border-radius: var(--r-lg); background: var(--bg-1); overflow: hidden; box-shadow: var(--shadow-sm); }
  .tot { display: flex; flex-direction: column; gap: 1px; padding: 6px 14px; border-right: 1px solid var(--line); }
  .tot:last-child { border-right: 0; }
  .tot b { font-size: 15px; font-weight: 600; color: var(--fg); font-variant-numeric: tabular-nums; }
  .tot span { font-size: 11px; color: var(--muted); }
  .bar { display: flex; align-items: center; gap: 16px; flex-wrap: wrap; margin-bottom: 16px; }
  /* shadcn tabs: a well with the active tab raised. */
  .views { display: inline-flex; gap: 2px; padding: 3px; border-radius: var(--r-lg); background: var(--bg-0); border: 1px solid var(--line); }
  .views button { display: inline-flex; align-items: center; gap: 6px; height: 26px; padding: 0 12px; border: 0; border-radius: var(--r); background: transparent; color: var(--muted); font-size: 12px; font-weight: 500; cursor: pointer; }
  .views button:hover { color: var(--fg); }
  .views button.on { background: var(--bg-3); color: var(--fg); box-shadow: var(--shadow-sm), inset 0 0 0 1px var(--line-2); }
  .legend { display: flex; align-items: center; gap: 12px; flex-wrap: wrap; margin-left: auto; font-size: 11.5px; color: var(--muted); }
  .lg-t { color: var(--dim); }
  .lg { display: inline-flex; align-items: center; gap: 6px; }
  .lg i { width: 7px; height: 7px; border-radius: 50%; display: inline-block; }

  .detail { flex: 0 0 auto; max-height: 56%; overflow: auto; border-top: 1px solid var(--line-2); background: var(--bg-1); padding: 10px 16px 14px; box-shadow: 0 -8px 24px rgba(0, 0, 0, 0.25); }
  .dh { display: flex; align-items: center; gap: 8px; font-size: 13px; flex-wrap: wrap; }
  .dh :global(svg) { color: var(--dim); }
  .dl { font-size: 12px; font-weight: 500; }
  .val { color: var(--accent-2); font-size: 12px; }
  .rchip { display: inline-flex; align-items: center; height: 20px; padding: 0 8px; border-radius: 999px; font-size: 11px; font-weight: 500; color: var(--rc); background: color-mix(in srgb, var(--rc) 14%, transparent); }
  .grow { flex: 1; }
  .dbody { display: grid; grid-template-columns: minmax(240px, 0.9fr) 2fr; gap: 14px; margin-top: 10px; }
  .riskbox { display: flex; flex-direction: column; gap: 10px; padding: 10px 12px; border: 1px solid var(--line-2); border-radius: var(--r-lg); background: var(--bg-0); box-shadow: inset 3px 0 0 var(--rc); }
  .dd { margin: 0; color: var(--fg-2); font-size: 12px; line-height: 1.5; }
  .rb b { display: flex; align-items: center; gap: 6px; font-size: 11.5px; font-weight: 600; color: var(--rc); }
  .rb b :global(svg) { color: var(--rc); }
  .rb p { margin: 3px 0 0; font-size: 12px; line-height: 1.5; color: var(--fg-2); }
  .knobs { display: flex; flex-direction: column; gap: 8px; min-width: 0; }
  .gate { border: 1px solid color-mix(in srgb, var(--rc) 55%, transparent); border-radius: var(--r-lg); background: color-mix(in srgb, var(--rc) 8%, transparent); padding: 12px 14px; display: flex; flex-direction: column; gap: 6px; }
  .gh { display: flex; align-items: center; gap: 8px; font-weight: 600; color: var(--rc); }
  .gate p { margin: 0; font-size: 12px; line-height: 1.5; color: var(--fg-2); }
  .kgrid { display: grid; grid-template-columns: repeat(auto-fill, minmax(230px, 1fr)); gap: 8px; }
  .kgrid.dim { opacity: 0.55; }
  .knob { display: flex; flex-direction: column; gap: 5px; padding: 9px 10px; border: 1px solid var(--line-2); border-radius: var(--r-lg); background: var(--bg-2); }
  .knob.changed { border-color: color-mix(in srgb, var(--accent) 50%, var(--line-2)); }
  .kl { display: flex; align-items: center; gap: 6px; font-size: 12px; font-weight: 500; }
  .reset { margin-left: auto; display: grid; place-items: center; width: 22px; height: 20px; border: 0; border-radius: 5px; background: transparent; color: var(--accent-2); cursor: pointer; }
  .reset:hover { background: var(--bg-3); }
  .kc { display: flex; }
  .kc > * { flex: 1; min-width: 0; }
  .seg { display: flex; gap: 2px; padding: 2px; border: 1px solid var(--line); border-radius: var(--r); background: var(--bg-0); height: 28px; }
  .seg button { flex: 1; border: 0; border-radius: 4px; background: transparent; color: var(--fg-2); font-size: 11.5px; cursor: pointer; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .seg button:hover:not(.on):not(:disabled) { background: var(--bg-3); color: var(--fg); }
  .seg button.on { background: var(--bg-3); color: var(--fg); font-weight: 500; box-shadow: inset 0 0 0 1px var(--line-2); }
  .seg button.risky:not(.on) { box-shadow: inset 0 -2px 0 var(--cr); }
  .seg button.on.risky { background: color-mix(in srgb, var(--cr) 22%, var(--bg-3)); color: var(--fg); box-shadow: inset 0 0 0 1px var(--cr); }
  .seg button:disabled { cursor: default; }
  .kh { font-size: 11px; color: var(--muted); line-height: 1.4; }
  .kw { display: inline; }
  .kw :global(svg) { vertical-align: -1px; }
  .tech { margin-top: 12px; }
  .tech summary { cursor: pointer; font-size: 12px; color: var(--muted); padding: 3px 0; }
  .dgrid { display: grid; grid-template-columns: 1fr 1.4fr 1fr 1.4fr; gap: 14px; margin-top: 6px; }
  .dcol { display: flex; flex-direction: column; gap: 2px; min-width: 0; }
  .dcol .caps { margin-bottom: 3px; }
  .key, .file { border: 0; background: transparent; padding: 1px 0; text-align: left; font-size: 11px; color: var(--accent-2); cursor: pointer; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .key:hover, .file:hover { text-decoration: underline; }
  .file { color: var(--fg-2); }
  .chips { display: flex; flex-wrap: wrap; gap: 4px; }
  .chip { font-size: 10.5px; padding: 1px 6px; border-radius: 4px; background: var(--bg-0); border: 1px solid var(--line); color: var(--fg-2); }
  .unit { font-size: 11px; color: var(--fg-2); }
  .none { color: var(--dim); font-size: 12px; margin: 0; }
  .btn.warnb { align-self: flex-start; border-color: color-mix(in srgb, var(--rc) 60%, transparent); color: var(--rc); background: transparent; }
  .btn.warnb:hover { background: color-mix(in srgb, var(--rc) 12%, transparent); }
  .btn.danger { background: var(--err); border-color: transparent; color: #fff; }
  .btn.danger:hover:not(:disabled) { background: color-mix(in srgb, var(--err) 88%, #fff); border-color: transparent; color: #fff; }

  .scrim { position: fixed; inset: 0; z-index: 90; background: rgba(9, 10, 16, 0.6); }
  .confirm { position: fixed; z-index: 91; top: 50%; left: 50%; transform: translate(-50%, -50%); width: min(520px, 92vw); display: flex; flex-direction: column; gap: 10px; padding: 18px 20px; background: var(--bg-1); border: 1px solid var(--line-2); border-radius: var(--r-xl); box-shadow: var(--shadow-lg); }
  .ch { display: flex; align-items: center; gap: 8px; font-weight: 600; color: var(--rc); font-size: 14px; }
  .confirm p { margin: 0; font-size: 12.5px; line-height: 1.55; color: var(--fg-2); }
  .cq b { color: var(--fg); font-weight: 600; }
  .cq .to { color: var(--rc); }
  .cw { color: var(--fg) !important; }
  .cn { color: var(--muted) !important; font-size: 12px !important; }
  .cc { font: 11.5px var(--mono); color: var(--accent-2); background: var(--bg-0); border: 1px solid var(--line); border-radius: var(--r); padding: 6px 9px; }
  .cf { display: flex; justify-content: flex-end; gap: 8px; margin-top: 4px; }
</style>
