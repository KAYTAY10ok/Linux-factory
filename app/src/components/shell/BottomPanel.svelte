<script lang="ts">
  // Bottom panel: Problems · Output (build log) · Terminal (lf console).
  import Icon from '../Icon.svelte';
  import { SECTIONS, app, goTo, issues, runVm, tr } from '../../lib/state.svelte';
  import { complete, copyLine, exec, valueAt } from '../../lib/console';

  const list = $derived(issues());
  const errors = $derived(list.filter((i) => i.level === 'error').length);
  const warnings = $derived(list.filter((i) => i.level === 'warning').length);
  let logEl = $state<HTMLElement>();
  let termEl = $state<HTMLElement>();
  let inputEl = $state<HTMLInputElement>();
  let line = $state('');
  let hist: string[] = JSON.parse(localStorage.getItem('lf.history') ?? '[]');
  let hi = -1;
  let hints = $state<string[]>([]);
  let showInfo = $state(true);

  $effect(() => {
    void app.build?.lines.length;
    if (logEl) logEl.scrollTop = logEl.scrollHeight;
  });
  $effect(() => {
    void app.console.length;
    if (termEl) queueMicrotask(() => termEl && (termEl.scrollTop = termEl.scrollHeight));
  });
  $effect(() => {
    if (app.bottom === 'terminal' && !app.console.length) {
      app.console.push(
        { kind: 'out', text: tr('Linux Factory — terminal de la recette. Tape « help ». Chaque modification faite à la souris s’affiche ici en commande « lf set ».', 'Linux Factory — recipe terminal. Type “help”. Every change made with the mouse is shown here as an “lf set” command.') },
      );
    }
    if (app.bottom === 'terminal') queueMicrotask(() => inputEl?.focus());
  });

  /** Section that owns a recipe path (for clickable problems). */
  function sectionOf(path: string): string {
    let best = '';
    let len = -1;
    for (const s of SECTIONS) for (const k of s.keys) if ((path === k || path.startsWith(k + '.') || path.startsWith(k + '[') || path.startsWith(k)) && k.length > len) { best = s.id; len = k.length; }
    return best || app.section;
  }

  async function submit() {
    const l = line;
    line = '';
    hints = [];
    if (l.trim()) {
      hist = [l, ...hist.filter((h) => h !== l)].slice(0, 100);
      localStorage.setItem('lf.history', JSON.stringify(hist));
    }
    hi = -1;
    await exec(l);
  }
  function key(e: KeyboardEvent) {
    if (e.key === 'Enter') submit();
    else if (e.key === 'ArrowUp') {
      if (hi < hist.length - 1) line = hist[++hi];
      e.preventDefault();
    } else if (e.key === 'ArrowDown') {
      hi = Math.max(-1, hi - 1);
      line = hi < 0 ? '' : hist[hi];
      e.preventDefault();
    } else if (e.key === 'Tab') {
      e.preventDefault();
      const c = complete(line);
      if (c.length === 1) {
        const isCmd = !/\s/.test(line.trimStart().replace(/^lf\s+/, ''));
        let suffix = ' ';
        if (!isCmd) {
          const v = valueAt(c[0]);
          suffix = v && typeof v === 'object' && !Array.isArray(v) ? '.' : /^(lf\s+)?get\b/.test(line.trim()) ? '' : '=';
        }
        line = line.replace(/\S*$/, c[0]) + suffix;
        hints = [];
      } else if (c.length > 1) {
        let p = c[0];
        for (const x of c) while (!x.startsWith(p)) p = p.slice(0, -1);
        line = line.replace(/\S*$/, p);
        hints = c.slice(0, 40);
      }
    } else if (e.key === 'l' && e.ctrlKey) {
      app.console = [];
      e.preventDefault();
    } else hints = [];
  }
</script>

<section class="bottom">
  <div class="tabs">
    <button class:on={app.bottom === 'problems'} onclick={() => (app.bottom = 'problems')}>
      {tr('Problèmes', 'Problems')}
      {#if errors}<span class="badge err">{errors}</span>{/if}{#if warnings}<span class="badge warn">{warnings}</span>{/if}
    </button>
    <button class:on={app.bottom === 'output'} onclick={() => (app.bottom = 'output')}>
      {tr('Sortie', 'Output')} {#if app.build?.state === 'running'}<span class="spin"></span>{/if}
    </button>
    <button class:on={app.bottom === 'terminal'} onclick={() => (app.bottom = 'terminal')}>{tr('Terminal', 'Terminal')}</button>
    <div class="grow"></div>
    {#if app.bottom === 'problems'}
      <label class="opt"><input type="checkbox" bind:checked={showInfo} /> {tr('infos', 'info')}</label>
    {:else if app.bottom === 'terminal'}
      <button class="ic" title={tr('Vider', 'Clear')} onclick={() => (app.console = [])}><Icon name="trash" size={13} /></button>
    {/if}
    <button class="ic" title={tr('Fermer (Ctrl+J)', 'Close (Ctrl+J)')} onclick={() => (app.bottom = '')}><Icon name="x" size={13} /></button>
  </div>

  {#if app.bottom === 'problems'}
    <div class="problems">
      {#each list.filter((i) => showInfo || i.level !== 'info') as i}
        <button class="issue {i.level}" onclick={() => goTo(sectionOf(i.path))}>
          <Icon name={i.level === 'info' ? 'info' : 'alert'} size={13} />
          <span class="msg">{app.lang === 'fr' ? i.fr : i.en}</span>
          <span class="path mono">{i.path}</span>
          <span class="code mono">{i.code}</span>
        </button>
      {:else}
        <p class="ok"><Icon name="check" size={13} /> {tr('Aucun problème : la recette est prête à être construite.', 'No problem: the recipe is ready to build.')}</p>
      {/each}
    </div>
  {:else if app.bottom === 'output'}
    <div class="output">
      {#if app.build}
        <div class="bstatus {app.build.state}">
          <b>{app.build.state === 'running' ? tr('Construction en cours…', 'Building…') : app.build.state === 'done' ? tr('Image prête', 'Image ready') : tr('Échec', 'Failed')}</b>
          <code class="mono">{app.build.artifact ?? app.build.dir}</code>
          {#if app.build.state === 'done'}<button class="btn primary" onclick={() => runVm()}><Icon name="play" size={12} /> {tr('Démarrer la VM', 'Start VM')}</button>{/if}
        </div>
        <pre class="log" bind:this={logEl}>{app.build.lines.join('\n')}{#if app.build.error}{'\n'}{app.build.error}{/if}</pre>
      {:else}
        <p class="ok">{tr('Aucune construction. Lance « Construire » (F5) pour produire l’image disque.', 'No build yet. Run “Build” (F5) to produce the disk image.')}</p>
      {/if}
    </div>
  {:else if app.bottom === 'terminal'}
    <div class="term" bind:this={termEl} onclick={() => window.getSelection()?.toString() || inputEl?.focus()} role="presentation">
      {#each app.console as l}
        <div class="ln {l.kind}">
          {#if l.kind === 'in'}<span class="ps">lf ›</span>{:else if l.kind === 'gui'}<span class="ps gui" title={tr('Changement fait dans l’interface', 'Change made in the interface')}># GUI ›</span>{/if}<span class="tx">{l.text}</span>
          {#if l.kind === 'gui'}<button class="cp" onclick={() => copyLine(l.text)} title={tr('Copier', 'Copy')}><Icon name="files" size={11} /></button>{/if}
        </div>
      {/each}
      {#if hints.length}<div class="ln hints">{hints.join('   ')}</div>{/if}
      <div class="prompt">
        <span class="ps">lf ›</span>
        <input bind:this={inputEl} bind:value={line} onkeydown={key} spellcheck="false" autocomplete="off" placeholder={tr('set system.kernel.cmdline+=nowatchdog   (Tab complète, ↑ historique)', 'set system.kernel.cmdline+=nowatchdog   (Tab completes, ↑ history)')} />
      </div>
    </div>
  {/if}
</section>

<style>
  .bottom { display: flex; flex-direction: column; height: 100%; background: var(--bg); border-top: 1px solid var(--line); min-height: 0; }
  .tabs { display: flex; align-items: center; height: 30px; padding: 0 6px 0 4px; flex: 0 0 auto; }
  .tabs > button:not(.ic) { display: flex; align-items: center; gap: 6px; height: 100%; padding: 0 10px; border: 0; border-bottom: 1px solid transparent; background: transparent; color: var(--muted); font-size: 11px; font-weight: 600; letter-spacing: 0.05em; text-transform: uppercase; cursor: pointer; }
  .tabs > button:not(.ic):hover { color: var(--fg); }
  .tabs > button.on { color: var(--fg); border-bottom-color: var(--accent); }
  .grow { flex: 1; }
  .ic { display: grid; place-items: center; width: 24px; height: 22px; border: 0; background: transparent; color: var(--muted); cursor: pointer; }
  .ic:hover { background: var(--bg-3); color: var(--fg); }
  .opt { display: flex; align-items: center; gap: 5px; color: var(--muted); font-size: 11px; margin-right: 6px; }
  .spin { width: 9px; height: 9px; border: 2px solid var(--accent-2); border-right-color: transparent; border-radius: 50%; animation: spin 0.8s linear infinite; }
  @keyframes spin { to { transform: rotate(360deg); } }
  .problems, .output, .term { flex: 1; min-height: 0; overflow: auto; }
  .issue { display: grid; grid-template-columns: 16px 1fr auto auto; align-items: center; gap: 8px; width: 100%; min-height: 22px; padding: 2px 12px; border: 0; background: transparent; color: var(--fg); font-size: 12px; text-align: left; cursor: pointer; }
  .issue:hover { background: var(--bg-3); }
  .issue.error :global(svg) { color: var(--err); }
  .issue.warning :global(svg) { color: var(--warn); }
  .issue.info :global(svg) { color: var(--info); }
  .msg { min-width: 0; }
  .path { font-size: 11px; color: var(--muted); }
  .code { font-size: 10.5px; color: var(--dim); }
  .ok { display: flex; align-items: center; gap: 6px; margin: 0; padding: 8px 12px; color: var(--muted); }
  .output { display: flex; flex-direction: column; }
  .bstatus { display: flex; align-items: center; gap: 10px; padding: 4px 12px; border-bottom: 1px solid var(--line); }
  .bstatus.done b { color: var(--ok); }
  .bstatus.failed b { color: var(--err); }
  .bstatus code { flex: 1; color: var(--muted); font-size: 11px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .log { flex: 1; margin: 0; padding: 6px 12px; overflow: auto; font: 11.5px/1.5 var(--mono); color: var(--fg-2); white-space: pre; }
  .term { padding: 4px 0 8px; font: 12px/1.55 var(--mono); cursor: text; background: var(--bg-0); }
  .ln { display: flex; gap: 8px; padding: 0 12px; white-space: pre-wrap; word-break: break-word; }
  .ln:hover .cp { opacity: 1; }
  .ln.in .tx { color: var(--fg); }
  .ln.out .tx { color: var(--fg-2); }
  .ln.err .tx { color: var(--err); }
  .ln.ok .tx { color: var(--ok); }
  .ln.gui .tx { color: var(--accent-2); }
  .ln.hints { color: var(--muted); }
  .ps { color: var(--accent); flex: 0 0 auto; user-select: none; }
  .ps.gui { color: var(--dim); }
  .cp { opacity: 0; border: 0; background: transparent; color: var(--muted); cursor: pointer; padding: 0 4px; }
  .cp:hover { color: var(--fg); }
  .prompt { display: flex; align-items: center; gap: 8px; padding: 0 12px; }
  .prompt input { border: 0; background: transparent; box-shadow: none; padding: 0; height: 20px; font: 12px var(--mono); color: var(--fg); }
  .prompt input::placeholder { color: var(--dim); }
</style>
