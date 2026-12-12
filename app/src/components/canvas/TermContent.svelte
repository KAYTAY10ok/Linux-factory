<script lang="ts">
  // Simulated output of terminal programs shown in the preview windows.
  import { app, now, palette, termColors, wallpaperUrl } from '../../lib/state.svelte';
  import { BONSAI, CODE_LINES, DISTRO_LOGOS, DISTRO_NAMES, DISTRO_SMALL, bigText } from '../../lib/sim';
  import { call } from '../../lib/api';

  let { command, width = 900, height = 400 }: { command: string; width?: number; height?: number } = $props();

  const prog = $derived(command.trim().split(/\s+/)[0]?.split('/').pop() ?? '');
  const p = $derived(palette());
  const tc = $derived(termColors());
  const r = $derived(app.recipe);
  const user = $derived(r.users[0]?.name ?? 'user');

  // Animated values (cava, btop).
  let tick = $state(0);
  $effect(() => {
    if (!['cava', 'btop', 'htop', 'cmatrix', 'unimatrix'].includes(prog)) return;
    const id = setInterval(() => tick++, 140);
    return () => clearInterval(id);
  });
  const noise = (i: number, t: number) => (Math.sin(i * 1.7 + t * 0.6) + Math.sin(i * 0.53 + t * 0.9) + 2) / 4;

  const cavaBars = $derived(Array.from({ length: 36 }, (_, i) => 0.12 + 0.88 * noise(i, tick) * (0.6 + 0.4 * Math.abs(Math.sin(tick * 0.3 + i)))));

  // fastfetch content
  // The `text` logo: a word in outlined letters, drawn by the engine.
  let outlined = $state('');
  $effect(() => {
    const t = r.appearance.terminal;
    if (t.fastfetch_logo !== 'text') return;
    const word = t.fastfetch_text.trim() || r.base.distro;
    call<{ text: string }>('outline_text', { word }).then((o) => (outlined = o.text)).catch(() => (outlined = word));
  });
  const logo = $derived.by(() => {
    const t = r.appearance.terminal;
    if (t.fastfetch_logo === 'none' || t.fastfetch_logo === 'image') return [] as string[];
    if (t.fastfetch_logo === 'text') return outlined.trimEnd().split('\n');
    return (t.fastfetch_logo === 'small' ? DISTRO_SMALL : DISTRO_LOGOS)[r.base.distro] ?? [];
  });
  const logoTop = $derived(r.appearance.terminal.fastfetch_logo === 'text');
  const info = $derived.by(() => {
    const d = r.desktop;
    const rows: [string, string][] = [
      ['OS', `${DISTRO_NAMES[r.base.distro] ?? r.base.distro} x86_64`],
      ['Kernel', r.base.distro === 'arch' ? '6.17.9-arch1-1' : '6.17.0'],
      ['WM', r.desktop.environment === 'hyprland' ? 'Hyprland' : r.desktop.environment],
      ['Shell', d.shell],
      ['Terminal', d.terminal],
      ['Theme', r.appearance.icons.gtk_theme],
      ['Font', r.appearance.fonts.mono],
      ['CPU', 'AMD Ryzen 7 7840U (16)'],
      ['Memory', '3.12 GiB / 15.4 GiB'],
    ];
    return r.appearance.terminal.fastfetch_style === 'minimal' ? rows.slice(0, 5) : rows;
  });
  const style = $derived(r.appearance.terminal.fastfetch_style);
  let ffImage = $state('');
  $effect(() => {
    const src = r.appearance.terminal.fastfetch_image;
    if (r.appearance.terminal.fastfetch_logo === 'image' && src) wallpaperUrl(src).then((u) => (ffImage = u));
    else ffImage = '';
  });
  const glyph: Record<string, string> = { OS: '◆', Kernel: '⚙', WM: '▦', Shell: '❯', Terminal: '▣', Theme: '◐', Font: 'ƒ', CPU: '▤', Memory: '▥' };

  // cmatrix
  let matrixCanvas = $state<HTMLCanvasElement>();
  let drops: number[] = [];
  $effect(() => {
    if (prog !== 'cmatrix' && prog !== 'unimatrix') return;
    const c = matrixCanvas;
    if (!c) return;
    const ctx = c.getContext('2d')!;
    const cols = Math.floor(c.width / 14);
    if (drops.length !== cols) drops = Array.from({ length: cols }, () => Math.random() * -40);
    const color = p.accent;
    ctx.fillStyle = 'rgba(0,0,0,0.25)';
    void tick;
    ctx.fillRect(0, 0, c.width, c.height);
    ctx.font = '14px monospace';
    for (let i = 0; i < cols; i++) {
      const ch = String.fromCharCode(0x30a0 + Math.floor(Math.random() * 96));
      ctx.fillStyle = Math.random() > 0.95 ? '#ffffff' : color;
      ctx.fillText(ch, i * 14, drops[i] * 16);
      if (drops[i] * 16 > c.height && Math.random() > 0.95) drops[i] = 0;
      drops[i] += 1;
    }
  });

  const time = $derived(
    `${String(now.date.getHours()).padStart(2, '0')}:${String(now.date.getMinutes()).padStart(2, '0')}`,
  );
  const cpuRows = $derived(Array.from({ length: 8 }, (_, i) => Math.round(8 + 80 * noise(i + 3, tick))));
</script>

<div class="term" style="color:{p.foreground}; --a:{p.accent}; --a2:{p.accent2}; --m:{p.muted}; --u:{p.urgent}">
  {#if prog === 'fastfetch' || prog === 'neofetch'}
    <div class="ff" class:boxed={style === 'boxed'} class:top={logoTop}>
      {#if r.appearance.terminal.fastfetch_logo === 'image'}
        <div class="ff-img" style="background-image:{ffImage ? `url(${ffImage})` : `linear-gradient(135deg, ${p.accent}, ${p.accent2})`}"></div>
      {:else if logo.length}
        <pre class="logo" class:outline={logoTop} style="color:{p.accent}">{logo.join('\n')}</pre>
      {/if}
      <div class="ff-info">
        {#if style !== 'boxed'}
          <div><b style="color:{p.accent}">{user}</b>@<b style="color:{p.accent}">{r.base.hostname}</b></div>
          <div class="sep">{'─'.repeat(user.length + r.base.hostname.length + 1)}</div>
        {/if}
        {#each info as [k, v], i}
          {#if style === 'tree'}
            <div><span style="color:{p.accent2}">{i === info.length - 1 ? '└─' : '├─'} {k}</span> <span>{v}</span></div>
          {:else if style === 'boxed'}
            <div><span style="color:{p.accent}">{k.padEnd(9)}</span> {v}</div>
          {:else if style === 'icons'}
            <div><span style="color:{p.accent2}">{glyph[k]} </span><span style="color:{p.accent}">{k.padEnd(9)}</span> {v}</div>
          {:else}
            <div><span style="color:{p.accent}">{k}</span>: {v}</div>
          {/if}
        {/each}
        <div class="colors">
          {#each tc.slice(0, 8) as c}<span style="background:{c}"></span>{/each}
        </div>
      </div>
    </div>
  {:else if prog === 'btop' || prog === 'htop'}
    <div class="btop">
      <div class="box cpu">
        <span class="bt">cpu</span>
        {#each cpuRows as v, i}
          <div class="row">C{i} <span class="meter"><span style="width:{v}%; background:linear-gradient(90deg, {p.accent2}, {p.accent}, {p.urgent})"></span></span> {String(v).padStart(3)}%</div>
        {/each}
      </div>
      <div class="box mem"><span class="bt">mem</span>
        <div class="row">Used <span class="meter"><span style="width:{30 + 20 * noise(1, tick)}%; background:{p.accent}"></span></span></div>
        <div class="row">Cache <span class="meter"><span style="width:42%; background:{p.accent2}"></span></span></div>
        <div class="row">Swap <span class="meter"><span style="width:6%; background:{p.urgent}"></span></span></div>
      </div>
      <div class="box net"><span class="bt">net</span>
        <div class="spark">
          {#each Array.from({ length: 24 }) as _, i}<span style="height:{10 + 85 * noise(i, tick + 4)}%; background:{p.accent2}"></span>{/each}
        </div>
      </div>
      <div class="box proc"><span class="bt">proc</span>
        {#each ['Hyprland', 'kitty', 'quickshell', 'firefox', 'pipewire', 'btop'] as name, i}
          <div class="row"><span style="color:{p.muted}">{1200 + i * 37}</span> {name.padEnd(11)} <span style="color:{p.accent}">{(noise(i, tick) * 9).toFixed(1)}%</span></div>
        {/each}
      </div>
    </div>
  {:else if prog === 'cava'}
    <div class="cava">
      {#each cavaBars as v}
        <span style="height:{v * 100}%; background:linear-gradient(0deg, {p.accent2}, {p.accent})"></span>
      {/each}
    </div>
  {:else if prog === 'cmatrix' || prog === 'unimatrix'}
    <canvas bind:this={matrixCanvas} width={Math.max(120, Math.round(width))} height={Math.max(120, Math.round(height))}></canvas>
  {:else if prog === 'tty-clock' || prog === 'clock' || prog === 'peaclock'}
    <div class="clock">
      <pre style="color:{p.accent}">{bigText(time).join('\n')}</pre>
      <div style="color:{p.muted}">{now.date.toLocaleDateString(app.lang, { weekday: 'long', day: 'numeric', month: 'long' })}</div>
    </div>
  {:else if prog === 'cbonsai'}
    <pre class="bonsai"><span style="color:{p.accent2}">{BONSAI.slice(0, 7).join('\n')}</span>
<span style="color:{p.urgent}">{BONSAI.slice(7).join('\n')}</span></pre>
  {:else if prog === 'nvim' || prog === 'vim' || prog === 'neovim' || prog === 'helix' || prog === 'hx'}
    <div class="code">
      {#each CODE_LINES as [k, line], i}
        <div><span class="ln" style="color:{p.muted}">{i + 1}</span><span style="color:{k === 'kw' ? p.accent : k === 'cm' ? p.muted : p.foreground}">{line}</span></div>
      {/each}
      <div class="status" style="background:{p.accent}; color:{p.background}"> NORMAL <span style="background:{p.surface}; color:{p.foreground}"> main.rs </span></div>
    </div>
  {:else}
    <div class="prompt">
      <span class="seg" style="background:{p.accent}; color:{p.background}"> {user} </span><span class="seg" style="background:{p.surface}"> ~ </span>
      <span style="color:{p.accent}"> ❯ </span><span>{command}</span><span class="cursor" style="background:{p.foreground}"></span>
    </div>
  {/if}
</div>

<style>
  .term { font-family: 'JetBrains Mono', ui-monospace, 'Cascadia Code', Menlo, monospace; font-size: var(--fs, 15px); line-height: 1.32; height: 100%; overflow: hidden; white-space: pre; }
  pre { margin: 0; font: inherit; }
  .ff { display: flex; gap: 22px; align-items: flex-start; }
  .ff.top { flex-direction: column; gap: 10px; }
  .ff.boxed .ff-info { border: 1px solid var(--a); border-right: none; border-radius: 8px 0 0 8px; padding: 8px 12px; }
  .logo.outline { font-weight: 400; font-size: 0.78em; line-height: 1.05; }
  .ff-img { width: 13em; height: 13em; flex-shrink: 0; border-radius: 6px; background-size: cover; background-position: center; }
  .logo { font-size: 0.82em; line-height: 1.15; font-weight: 700; }
  .sep { color: var(--m); }
  .colors { display: flex; gap: 0; margin-top: 8px; }
  .colors span { width: 22px; height: 14px; }
  .btop { display: grid; grid-template-columns: 1.4fr 1fr; grid-template-rows: 1fr 1fr; gap: 6px; height: 100%; font-size: 13px; }
  .box { border: 1px solid var(--a); border-radius: 6px; padding: 12px 8px 6px; position: relative; overflow: hidden; }
  .bt { position: absolute; top: -1px; left: 10px; color: var(--a); background: inherit; font-weight: 700; padding: 0 4px; }
  .row { display: flex; align-items: center; gap: 6px; }
  .meter { flex: 1; height: 7px; background: rgba(127, 127, 127, 0.18); border-radius: 4px; overflow: hidden; display: flex; }
  .meter span { height: 100%; border-radius: 4px; transition: width 0.14s linear; }
  .spark { display: flex; align-items: flex-end; gap: 2px; height: calc(100% - 4px); }
  .spark span { flex: 1; border-radius: 2px 2px 0 0; transition: height 0.14s linear; }
  .cava { display: flex; align-items: flex-end; gap: 4px; height: 100%; padding: 4px; }
  .cava span { flex: 1; border-radius: 3px 3px 0 0; transition: height 0.14s linear; }
  canvas { width: 100%; height: 100%; display: block; }
  .clock { display: flex; flex-direction: column; align-items: center; justify-content: center; height: 100%; gap: 10px; }
  .clock pre { font-size: 15px; line-height: 1.05; }
  .bonsai { font-size: 14px; display: flex; flex-direction: column; justify-content: flex-end; height: 100%; }
  .code .ln { display: inline-block; width: 28px; text-align: right; margin-right: 12px; }
  .status { margin-top: 14px; display: inline-block; font-weight: 700; }
  .prompt { display: flex; align-items: center; }
  .seg { padding: 1px 2px; }
  .cursor { width: 9px; height: 18px; margin-left: 4px; animation: blink 1s steps(1) infinite; }
  @keyframes blink { 50% { opacity: 0; } }
</style>
