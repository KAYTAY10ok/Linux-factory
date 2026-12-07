<script lang="ts">
  // The whole operating system as a layered diagram, from the applications down to the
  // kernel and the hardware boundary. Every block is a component of the image: selecting it
  // shows what it does, what a wrong value can break, and its quick options. The low layers
  // (kernel, boot, storage, hardware) are locked until the user has read the warning, and a
  // risky value always asks for confirmation.
  import Icon from '../Icon.svelte';
  import PartitionBar from './PartitionBar.svelte';
  import { app, goTo, i18n, issues, openTab, tr } from '../../lib/state.svelte';
  import { exec } from '../../lib/console';
  import { LOW_ZONES, RISK, atLeast, knobCommand, knobValue, riskLabel, riskOf, setKnob } from '../../lib/knobs';
  import type { Knob, RiskLevel, StackLayer, StackNode } from '../../lib/types';

  const stack = $derived(app.preview?.stack);
  const r = $derived(app.recipe);
  const LAYER_COLOR: Record<string, string> = {
    apps: '#a78bfa', session: '#c084fc', users: '#818cf8', services: '#60a5fa',
    kernel: '#e879f9', boot: '#f0abfc', storage: '#7dd3fc', hardware: '#9b93b0',
  };
  const ZONE: Record<string, { fr: string; en: string; dfr: string; den: string }> = {
    user: { fr: 'Espace utilisateur', en: 'User space', dfr: 'Programmes et services : une erreur se voit et se corrige facilement.', den: 'Programs and services: mistakes show up and are easy to fix.' },
    kernel: { fr: 'Espace noyau', en: 'Kernel space', dfr: 'Le noyau Linux gère processeurs, mémoire, pilotes et réseau pour tout le reste.', den: 'The Linux kernel runs processors, memory, drivers and network for everything else.' },
    boot: { fr: 'Chaîne de démarrage', en: 'Boot chain', dfr: 'Micrologiciel → chargeur → initramfs → noyau. Si un maillon casse, rien ne démarre.', den: 'Firmware → bootloader → initramfs → kernel. If one link breaks, nothing boots.' },
    storage: { fr: 'Disque', en: 'Disk', dfr: 'Partitions et système de fichiers : difficiles à changer après l’installation.', den: 'Partitions and file system: hard to change after installing.' },
    hardware: { fr: 'Matériel', en: 'Hardware', dfr: 'Ce que l’image sait piloter : processeur, graphique, micrologiciels.', den: 'What the image can drive: processor, graphics, firmware.' },
  };
  const ICON: Record<string, string> = {
    packs: 'apps', sources: 'package', terminal: 'terminal', startup: 'windows', 'display-manager': 'lock', compositor: 'desktop',
    bar: 'bar', 'shell-widgets': 'widgets', notifications: 'bell', lock: 'lock', look: 'palette', users: 'user', privilege: 'key',
    locale: 'globe', 'security-profile': 'shield', init: 'gear', network: 'network', dns: 'globe', firewall: 'shield', audio: 'volume',
    time: 'clock', journal: 'files', oomd: 'memory', kernel: 'kernel', sched: 'gauge', memory: 'memory', netstack: 'network',
    modules: 'chip', sysctl: 'sliders', lsm: 'shield', uefi: 'firmware', bootloader: 'power', initramfs: 'package', cmdline: 'terminal',
    splash: 'image', disk: 'disk', filesystem: 'folder', encryption: 'lock', swap: 'memory', snapshots: 'refresh', cpu: 'cpu', gpu: 'chip',
    firmware: 'firmware',
  };

  const nodeIssues = (n: StackNode) => issues().filter((i) => i.level !== 'info' && n.keys.some((k) => i.path === k || i.path.startsWith(k + '.') || i.path.startsWith(k)));
  const layerOf = (id: string) => stack?.layers.find((l) => l.nodes.some((n) => n.id === id));
  const selected = $derived(stack?.layers.flatMap((l) => l.nodes).find((n) => n.id === app.archNode));
  const selLayer = $derived(selected ? layerOf(selected.id) : undefined);
  const low = (l?: StackLayer) => !!l && LOW_ZONES.includes(l.zone);
  const locked = $derived(low(selLayer) && !app.unlocked[selLayer!.zone]);
  const pretty = (p: string) => p.replace(/^mkosi\.extra\/etc\/skel\//, '~/').replace(/^mkosi\.extra\//, '/');
  const changed = (k: Knob) => knobValue(k) !== k.default;
  const nodeChanged = (n: StackNode) => n.knobs.some(changed);
  // Highest risk among the values currently set on a node.
  const nodeSetRisk = (n: StackNode): RiskLevel =>
    n.knobs.reduce<RiskLevel>((m, k) => { const l = riskOf(k, knobValue(k)).level; return atLeast(l, m) ? l : m; }, 'safe');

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
          <div class="sub mono">{app.catalog?.distros[stack.distro]?.name ?? stack.distro} {stack.release} · {stack.arch} · systemd · {r.desktop.environment}</div>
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
      <div class="legend">
        <span class="lg-t">{tr('Risque si on modifie', 'Risk when changed')}</span>
        {#each ['safe', 'low', 'medium', 'high', 'critical'] as l}
          <span class="lg"><i style="background:{RISK[l as RiskLevel].color}"></i>{riskLabel(l as RiskLevel)}</span>
        {/each}
        <span class="lg-t right">{tr('Les couches sous la ligne des appels système sont verrouillées : sélectionne un composant pour lire les risques.', 'Layers below the system-call line are locked: select a component to read the risks.')}</span>
      </div>

      <div class="depth">
        <div class="gauge" aria-hidden="true">
          <span class="g-top">{tr('surface', 'surface')}</span>
          <span class="g-bar"></span>
          <span class="g-bot">{tr('matériel', 'hardware')}</span>
        </div>
        <div class="layers">
          {#each stack.layers as l, li (l.id)}
            {@const prev = stack.layers[li - 1]}
            {#if prev && prev.zone === 'user' && l.zone !== 'user'}
              <div class="boundary sys">
                <Icon name="split" size={13} />
                <b>{tr('Appels système', 'System calls')}</b>
                <span>{tr('frontière espace utilisateur ↔ espace noyau : les programmes ne parlent au matériel qu’à travers le noyau (syscalls, /proc, /sys, /dev).', 'user space ↔ kernel space boundary: programs reach the hardware only through the kernel (syscalls, /proc, /sys, /dev).')}</span>
              </div>
            {:else if li > 0}
              <div class="link"><span></span></div>
            {/if}
            <section class="layer" class:lowz={low(l)} style="--lc:{LAYER_COLOR[l.id] ?? 'var(--accent)'}">
              <div class="lhead">
                <span class="idx mono">L{stack.layers.length - li - 1} · {tr(ZONE[l.zone].fr, ZONE[l.zone].en)}</span>
                <span class="lt">{i18n(l.title)}</span>
                <span class="lr" style="color:{RISK[l.risk].color}">{#if atLeast(l.risk, 'high')}<Icon name="warn" size={10} />{/if} {riskLabel(l.risk)}</span>
                {#if low(l)}
                  <button class="lock" class:open={app.unlocked[l.zone]} onclick={() => (app.unlocked[l.zone] = !app.unlocked[l.zone])} title={app.unlocked[l.zone] ? tr('Reverrouiller', 'Lock again') : tr('Verrouillée : sélectionne un composant pour lire les risques', 'Locked: select a component to read the risks')}>
                    <Icon name="lock" size={10} /> {app.unlocked[l.zone] ? tr('déverrouillée', 'unlocked') : tr('verrouillée', 'locked')}
                  </button>
                {/if}
              </div>
              <div class="nodes">
                {#each l.nodes as n (n.id)}
                  {@const iss = nodeIssues(n)}
                  {@const err = iss.some((i) => i.level === 'error')}
                  {@const setRisk = nodeSetRisk(n)}
                  <button class="node" class:on={app.archNode === n.id} class:off={n.off} class:err class:warn={!err && iss.length} onclick={() => pick(n)} ondblclick={() => { pick(n); app.inspectorOpen = true; }} title={i18n(n.detail)}>
                    <span class="nt"><Icon name={ICON[n.id] ?? 'gear'} size={12} /> {i18n(n.title)}
                      <span class="pip" style="background:{RISK[n.risk.level].color}" title={riskLabel(n.risk.level)}></span>
                      {#if iss.length}<span class="flag"><Icon name="alert" size={11} /></span>{/if}
                    </span>
                    <span class="nv mono">{n.value || '—'}</span>
                    <span class="nd">{i18n(n.detail)}</span>
                    <span class="nm2 mono">
                      {#if n.knobs.length}<i class="ko" title={tr('options rapides', 'quick options')}>opt {n.knobs.length}</i>{/if}
                      {#if n.packages.length}<i title={tr('paquets', 'packages')}>pkg {n.packages.length}</i>{/if}
                      {#if n.units.length}<i title="units">unit {n.units.length}</i>{/if}
                      {#if n.files.length}<i title={tr('fichiers', 'files')}>file {n.files.length}</i>{/if}
                      {#if nodeChanged(n)}<i class="mod" style="color:{atLeast(setRisk, 'medium') ? RISK[setRisk].color : 'var(--accent-2)'}" title={tr('modifié', 'changed')}>●</i>{/if}
                    </span>
                  </button>
                {/each}
                {#if l.id === 'storage'}
                  <div class="disk"><PartitionBar /></div>
                {/if}
              </div>
            </section>
          {/each}
          <div class="boundary hw">
            <Icon name="firmware" size={13} />
            <b>{tr('Micrologiciel (UEFI · ACPI)', 'Firmware (UEFI · ACPI)')}</b>
            <span>{tr('frontière logiciel ↔ matériel. Linux Factory ne modifie jamais le micrologiciel ni le matériel.', 'software ↔ hardware boundary. Linux Factory never changes the firmware or the hardware.')}</span>
          </div>
          <div class="metal">
            <span><Icon name="cpu" size={14} /> {tr('Processeur', 'Processor')}</span>
            <span><Icon name="memory" size={14} /> RAM</span>
            <span><Icon name="disk2" size={14} /> {tr('Disque', 'Disk')}</span>
            <span><Icon name="chip" size={14} /> GPU</span>
            <span><Icon name="wifi" size={14} /> {tr('Réseau', 'Network')}</span>
            <span><Icon name="usb" size={14} /> USB</span>
            <em>{tr('Matériel physique', 'Physical hardware')}</em>
          </div>
        </div>
      </div>
    </div>

    {#if selected && selLayer}
      {@const risk = selected.risk}
      <div class="detail" style="--rc:{RISK[risk.level].color}">
        <div class="dh">
          <span class="dl" style="color:{LAYER_COLOR[selLayer.id] ?? 'var(--accent)'}">{tr(ZONE[selLayer.zone].fr, ZONE[selLayer.zone].en)} › {i18n(selLayer.title)}</span>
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
  .scroll { flex: 1; overflow: auto; min-height: 0; padding: 16px 20px 28px;
    background-image: radial-gradient(circle at 1px 1px, #ffffff0c 1px, transparent 0); background-size: 18px 18px; }
  .empty { padding: 30px; color: var(--muted); }
  .top { display: flex; align-items: flex-end; justify-content: space-between; gap: 20px; flex-wrap: wrap; margin-bottom: 10px; }
  .nm { font-size: 20px; font-weight: 700; letter-spacing: -0.01em; }
  .sub { color: var(--muted); font-size: 11.5px; margin-top: 2px; }
  .totals { display: flex; border: 1px solid var(--line-2); background: var(--bg-1); }
  .tot { display: flex; flex-direction: column; padding: 5px 12px; border-right: 1px solid var(--line); }
  .tot:last-child { border-right: 0; }
  .tot b { font: 600 15px var(--mono); color: var(--accent-2); }
  .tot span { font-size: 10px; color: var(--muted); text-transform: uppercase; letter-spacing: 0.05em; }
  .legend { display: flex; align-items: center; gap: 12px; flex-wrap: wrap; margin-bottom: 12px; font-size: 10.5px; color: var(--muted); }
  .lg-t { text-transform: uppercase; letter-spacing: 0.05em; color: var(--dim); }
  .lg-t.right { margin-left: auto; text-transform: none; letter-spacing: 0; }
  .lg { display: inline-flex; align-items: center; gap: 5px; }
  .lg i { width: 8px; height: 8px; display: inline-block; }

  .depth { display: grid; grid-template-columns: 22px 1fr; gap: 10px; }
  .gauge { display: flex; flex-direction: column; align-items: center; gap: 4px; font-size: 9px; color: var(--dim); text-transform: uppercase; letter-spacing: 0.08em; }
  .g-top, .g-bot { writing-mode: vertical-rl; transform: rotate(180deg); }
  .g-bar { flex: 1; width: 4px; background: linear-gradient(180deg, #6ee7b7 0%, #93c5fd 30%, #e8b64c 48%, #f59e6b 70%, #f2637e 100%); }
  .layers { display: flex; flex-direction: column; min-width: 0; }
  .layer { display: grid; grid-template-columns: 150px 1fr; border: 1px solid var(--line-2); background: var(--bg-1); }
  .layer.lowz { background: color-mix(in srgb, var(--lc) 3%, var(--bg-1)); }
  .lhead { display: flex; flex-direction: column; gap: 2px; padding: 8px 10px; border-right: 1px solid var(--line); box-shadow: inset 3px 0 0 var(--lc); background: color-mix(in srgb, var(--lc) 6%, var(--bg-1)); }
  .idx { font-size: 9.5px; color: var(--lc); text-transform: uppercase; letter-spacing: 0.04em; }
  .lt { font-size: 12px; font-weight: 700; text-transform: uppercase; letter-spacing: 0.06em; color: var(--fg); }
  .lr { font-size: 10px; display: flex; align-items: center; gap: 3px; }
  .lock { margin-top: auto; align-self: flex-start; display: inline-flex; align-items: center; gap: 4px; padding: 1px 6px; border: 1px solid var(--line-2); background: var(--bg-0); color: var(--muted); font-size: 10px; cursor: pointer; }
  .lock.open { color: var(--warn); border-color: color-mix(in srgb, var(--warn) 50%, transparent); }
  .nodes { display: flex; flex-wrap: wrap; gap: 6px; padding: 8px; align-items: stretch; }
  .node { display: flex; flex-direction: column; gap: 2px; width: 168px; min-height: 74px; padding: 6px 8px; border: 1px solid var(--line-2); border-top: 2px solid var(--lc); background: var(--bg-2); color: var(--fg); text-align: left; cursor: pointer; position: relative; }
  .node:hover { background: var(--bg-3); border-color: var(--bg-4); border-top-color: var(--lc); }
  .node.on { border-color: var(--accent); border-top-color: var(--accent); box-shadow: 0 0 0 1px var(--accent), 0 6px 20px rgba(139, 92, 246, 0.25); background: color-mix(in srgb, var(--accent) 12%, var(--bg-2)); }
  .node.off { opacity: 0.5; border-style: dashed; border-top-style: solid; }
  .node.err { border-color: color-mix(in srgb, var(--err) 70%, transparent); }
  .nt { display: flex; align-items: center; gap: 5px; font-size: 10px; font-weight: 700; text-transform: uppercase; letter-spacing: 0.05em; color: var(--muted); }
  .nt :global(svg) { color: var(--lc); flex-shrink: 0; }
  .pip { width: 7px; height: 7px; margin-left: auto; flex-shrink: 0; }
  .flag { color: var(--warn); display: flex; }
  .node.err .flag { color: var(--err); }
  .nv { font-size: 12.5px; color: var(--fg); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .nd { font-size: 10.5px; color: var(--muted); line-height: 1.3; display: -webkit-box; -webkit-line-clamp: 2; line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden; }
  .nm2 { display: flex; gap: 6px; margin-top: auto; padding-top: 3px; font-size: 9.5px; color: var(--dim); }
  .nm2 i { font-style: normal; }
  .nm2 .ko { color: var(--accent-2); }
  .nm2 .mod { margin-left: auto; font-size: 10px; }
  .disk { flex: 1 1 320px; min-width: 260px; padding: 6px 8px; border: 1px dashed var(--line-2); }
  .link { height: 12px; display: flex; padding-left: 74px; }
  .link span { width: 1px; background: repeating-linear-gradient(180deg, var(--line-2) 0 3px, transparent 3px 6px); }
  .boundary { display: flex; align-items: center; gap: 8px; margin: 10px 0; padding: 6px 10px; font-size: 11px; color: var(--fg-2); border-top: 1px dashed var(--line-2); border-bottom: 1px dashed var(--line-2); flex-wrap: wrap; }
  .boundary b { text-transform: uppercase; letter-spacing: 0.06em; font-size: 10.5px; }
  .boundary span { color: var(--muted); }
  .boundary.sys { border-color: color-mix(in srgb, #e879f9 45%, transparent); background: linear-gradient(90deg, color-mix(in srgb, #e879f9 10%, transparent), transparent 70%); }
  .boundary.sys :global(svg), .boundary.sys b { color: #e879f9; }
  .boundary.hw { border-color: color-mix(in srgb, var(--err) 45%, transparent); background: linear-gradient(90deg, color-mix(in srgb, var(--err) 9%, transparent), transparent 70%); margin-bottom: 0; }
  .boundary.hw :global(svg), .boundary.hw b { color: var(--err); }
  .metal { display: flex; align-items: center; gap: 18px; flex-wrap: wrap; padding: 12px 14px; border: 1px solid var(--line); border-top: 0;
    background: repeating-linear-gradient(135deg, #ffffff06 0 6px, transparent 6px 12px), var(--bg-0); color: var(--dim); font-size: 11px; }
  .metal span { display: inline-flex; align-items: center; gap: 5px; }
  .metal em { margin-left: auto; font-style: normal; text-transform: uppercase; letter-spacing: 0.08em; font-size: 10px; }

  .detail { flex: 0 0 auto; max-height: 56%; overflow: auto; border-top: 1px solid var(--line-2); box-shadow: inset 0 2px 0 var(--rc); background: var(--bg-1); padding: 8px 14px 12px; }
  .dh { display: flex; align-items: center; gap: 8px; font-size: 12.5px; flex-wrap: wrap; }
  .dh :global(svg) { color: var(--dim); }
  .dl { font-size: 10.5px; font-weight: 700; text-transform: uppercase; letter-spacing: 0.06em; }
  .val { color: var(--accent-2); }
  .rchip { font-size: 10.5px; font-weight: 700; padding: 1px 7px; color: #160f22; background: var(--rc); }
  .grow { flex: 1; }
  .dbody { display: grid; grid-template-columns: minmax(240px, 0.9fr) 2fr; gap: 14px; margin-top: 8px; }
  .riskbox { display: flex; flex-direction: column; gap: 8px; padding: 8px 10px; border: 1px solid var(--line); background: var(--bg-0); border-left: 3px solid var(--rc); }
  .dd { margin: 0; color: var(--fg-2); font-size: 11.5px; }
  .rb b { display: flex; align-items: center; gap: 5px; font-size: 10.5px; text-transform: uppercase; letter-spacing: 0.05em; color: var(--rc); }
  .rb b :global(svg) { color: var(--rc); }
  .rb p { margin: 3px 0 0; font-size: 11.5px; line-height: 1.45; color: var(--fg-2); }
  .knobs { display: flex; flex-direction: column; gap: 8px; min-width: 0; }
  .gate { border: 1px solid var(--rc); background: color-mix(in srgb, var(--rc) 9%, transparent); padding: 10px 12px; display: flex; flex-direction: column; gap: 6px; }
  .gh { display: flex; align-items: center; gap: 8px; font-weight: 700; color: var(--rc); }
  .gate p { margin: 0; font-size: 11.5px; line-height: 1.45; color: var(--fg-2); }
  .kgrid { display: grid; grid-template-columns: repeat(auto-fill, minmax(230px, 1fr)); gap: 8px; }
  .kgrid.dim { opacity: 0.55; }
  .knob { display: flex; flex-direction: column; gap: 4px; padding: 7px 8px; border: 1px solid var(--line); background: var(--bg-2); }
  .knob.changed { border-color: color-mix(in srgb, var(--accent) 45%, var(--line)); }
  .kl { display: flex; align-items: center; gap: 6px; font-size: 11.5px; font-weight: 600; }
  .reset { margin-left: auto; display: grid; place-items: center; width: 20px; height: 18px; border: 0; background: transparent; color: var(--accent-2); cursor: pointer; }
  .reset:hover { background: var(--bg-3); }
  .kc { display: flex; }
  .kc > * { flex: 1; min-width: 0; }
  .seg { display: flex; border: 1px solid var(--line-2); background: var(--bg-0); height: 24px; }
  .seg button { flex: 1; border: 0; border-right: 1px solid var(--line-2); background: transparent; color: var(--fg-2); font-size: 11px; cursor: pointer; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .seg button:last-child { border-right: 0; }
  .seg button:hover:not(.on):not(:disabled) { background: var(--bg-3); color: var(--fg); }
  .seg button.on { background: var(--accent); color: var(--accent-fg); font-weight: 600; }
  .seg button.risky:not(.on) { box-shadow: inset 0 -2px 0 var(--cr); }
  .seg button.on.risky { background: var(--cr); color: #160f22; }
  .seg button:disabled { cursor: default; }
  .kh { font-size: 10.5px; color: var(--muted); line-height: 1.35; }
  .kw { display: inline; }
  .kw :global(svg) { vertical-align: -1px; }
  .tech { margin-top: 10px; }
  .tech summary { cursor: pointer; font-size: 11px; color: var(--muted); padding: 3px 0; }
  .dgrid { display: grid; grid-template-columns: 1fr 1.4fr 1fr 1.4fr; gap: 14px; margin-top: 6px; }
  .dcol { display: flex; flex-direction: column; gap: 2px; min-width: 0; }
  .dcol .caps { margin-bottom: 3px; }
  .key, .file { border: 0; background: transparent; padding: 1px 0; text-align: left; font-size: 11px; color: var(--accent-2); cursor: pointer; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .key:hover, .file:hover { text-decoration: underline; }
  .file { color: var(--fg-2); }
  .chips { display: flex; flex-wrap: wrap; gap: 3px; }
  .chip { font-size: 10.5px; padding: 1px 5px; background: var(--bg-0); border: 1px solid var(--line); color: var(--fg-2); }
  .unit { font-size: 11px; color: var(--fg-2); }
  .none { color: var(--dim); font-size: 11.5px; margin: 0; }
  .btn.warnb { align-self: flex-start; border-color: var(--rc); color: var(--rc); background: transparent; }
  .btn.warnb:hover { background: color-mix(in srgb, var(--rc) 14%, transparent); }
  .btn.danger { background: var(--err); border-color: var(--err); color: #1a0710; font-weight: 700; }
  .btn.danger:hover:not(:disabled) { background: color-mix(in srgb, var(--err) 85%, #fff); border-color: var(--err); color: #1a0710; }

  .scrim { position: fixed; inset: 0; z-index: 90; background: rgba(8, 6, 14, 0.55); }
  .confirm { position: fixed; z-index: 91; top: 50%; left: 50%; transform: translate(-50%, -50%); width: min(520px, 92vw); display: flex; flex-direction: column; gap: 8px; padding: 14px 16px; background: var(--bg-1); border: 1px solid var(--rc); box-shadow: 0 30px 80px rgba(0, 0, 0, 0.6), inset 0 3px 0 var(--rc); }
  .ch { display: flex; align-items: center; gap: 8px; font-weight: 800; color: var(--rc); text-transform: uppercase; letter-spacing: 0.05em; font-size: 13px; }
  .confirm p { margin: 0; font-size: 12px; line-height: 1.5; color: var(--fg-2); }
  .cq b { color: var(--fg); }
  .cq .to { color: var(--rc); }
  .cw { color: var(--fg) !important; }
  .cn { color: var(--muted) !important; font-size: 11.5px !important; }
  .cc { font: 11px var(--mono); color: var(--accent-2); background: var(--bg-0); border: 1px solid var(--line); padding: 5px 8px; }
  .cf { display: flex; justify-content: flex-end; gap: 8px; margin-top: 4px; }
</style>
