<script lang="ts">
  // Live rendering of a desktop widget, following its settings (mirrors the Quickshell templates).
  import Icon from '../Icon.svelte';
  import { app, now, palette, tr, wallpaperUrl } from '../../lib/state.svelte';
  import { appLabel, hashHue, SONGS, DISTRO_NAMES } from '../../lib/sim';
  import { widgetOpt } from '../../lib/modules';
  import { textureCss } from '../../lib/textures.svelte';
  import type { Widget } from '../../lib/types';

  let { widget, width, height }: { widget: Widget; width: number; height: number } = $props();

  const p = $derived(palette());
  const r = $derived(app.recipe);
  const o = (k: string) => widgetOpt(widget, k, app.widgets);
  const on = (k: string) => o(k) === 'true';
  const n = (k: string, d: number) => {
    const v = parseFloat(o(k));
    return Number.isFinite(v) ? v : d;
  };
  const list = (k: string) => o(k).split(',').map((s) => s.trim()).filter(Boolean);

  // Editor pixels per screen pixel (the real screen is taken as 1920 wide).
  const k = $derived(width / Math.max(1, widget.w * 1920));
  const textScale = $derived(n('text_scale', 1));
  const px = (base: number) => Math.max(6, Math.round((r.appearance.fonts.ui_size + base) * textScale)) * k;
  const pad = $derived(n('padding', 14) * k);
  const shadow = $derived(on('shadow') && widget.style !== 'transparent');
  const inset = $derived(shadow ? 16 * k : 0);
  const innerW = $derived(Math.max(1, width - 2 * (pad + inset)));
  const innerH = $derived(Math.max(1, height - 2 * (pad + inset)));
  const radius = $derived(n('radius', r.appearance.windows.rounding) * k);
  const opacity = $derived(n('opacity', r.appearance.windows.blur ? 0.55 : 0.85));
  const accent = $derived(o('accent') || p.accent);
  // Text color and font: the widget's, else the theme's.
  const fg = $derived(o('color') || p.foreground);
  const muted = $derived(o('color') ? `color-mix(in srgb, ${fg} 62%, transparent)` : p.muted);
  const font = $derived(o('font') || r.appearance.fonts.ui);
  const bg = $derived(
    widget.style === 'transparent'
      ? 'transparent'
      : widget.style === 'solid'
        ? p.surface
        : `color-mix(in srgb, ${p.surface} ${Math.round(opacity * 100)}%, transparent)`,
  );
  const border = $derived(widget.style !== 'transparent' && on('border'));
  /** Text height as a share of the inside of the card (the clock's sizes). */
  const fit = (share: number) => Math.max(8 * k, innerH * share * textScale);

  // Dates in the recipe's language.
  const locale = $derived((r.base.locale || 'en_US').split('.')[0].replace('_', '-'));
  function qtDate(d: Date, fmt: string): string {
    const part = (opts: Intl.DateTimeFormatOptions) => d.toLocaleDateString(locale, opts);
    return fmt.replace(/dddd|ddd|dd|d|MMMM|MMM|MM|M|yyyy|yy/g, (t) => {
      switch (t) {
        case 'dddd': return part({ weekday: 'long' });
        case 'ddd': return part({ weekday: 'short' });
        case 'dd': return String(d.getDate()).padStart(2, '0');
        case 'd': return String(d.getDate());
        case 'MMMM': return part({ month: 'long' });
        case 'MMM': return part({ month: 'short' });
        case 'MM': return String(d.getMonth() + 1).padStart(2, '0');
        case 'M': return String(d.getMonth() + 1);
        case 'yyyy': return String(d.getFullYear());
        default: return String(d.getFullYear()).slice(2);
      }
    });
  }
  const pad2 = (x: number) => String(x).padStart(2, '0');
  // The pixel clock's 5×7 dot-matrix font (as in ClockWidget.qml).
  const GLYPHS: Record<string, string[]> = {
    '0': ['01110', '10001', '10011', '10101', '11001', '10001', '01110'],
    '1': ['00100', '01100', '00100', '00100', '00100', '00100', '01110'],
    '2': ['01110', '10001', '00001', '00010', '00100', '01000', '11111'],
    '3': ['11110', '00001', '00001', '01110', '00001', '00001', '11110'],
    '4': ['00010', '00110', '01010', '10010', '11111', '00010', '00010'],
    '5': ['11111', '10000', '11110', '00001', '00001', '10001', '01110'],
    '6': ['00110', '01000', '10000', '11110', '10001', '10001', '01110'],
    '7': ['11111', '00001', '00010', '00100', '01000', '01000', '01000'],
    '8': ['01110', '10001', '10001', '01110', '10001', '10001', '01110'],
    '9': ['01110', '10001', '10001', '01111', '00001', '00010', '01100'],
    ':': ['0', '0', '1', '0', '1', '0', '0'],
    ' ': ['00', '00', '00', '00', '00', '00', '00'],
    A: ['01110', '10001', '10001', '11111', '10001', '10001', '10001'],
    P: ['11110', '10001', '10001', '11110', '10000', '10000', '10000'],
    M: ['10001', '11011', '10101', '10101', '10001', '10001', '10001'],
  };
  const h24 = $derived(o('hours') === 'bar' ? r.bar.clock_24h : o('hours') === '24');
  const hh = $derived(h24 ? pad2(now.date.getHours()) : String(((now.date.getHours() + 11) % 12) + 1));
  const time = $derived(
    `${hh}:${pad2(now.date.getMinutes())}${on('seconds') ? ':' + pad2(now.date.getSeconds()) : ''}${h24 ? '' : now.date.getHours() < 12 ? ' AM' : ' PM'}`,
  );
  const dateText = $derived(qtDate(now.date, o('date_format') || 'dddd d MMMM'));
  const user = $derived(r.users[0]?.full_name || r.users[0]?.name || 'user');
  const greeting = $derived.by(() => {
    const h = now.date.getHours();
    if (app.lang === 'fr') return h < 5 || h >= 18 ? 'Bonsoir' : 'Bonjour';
    return h < 5 || h >= 18 ? 'Good evening' : h < 12 ? 'Good morning' : 'Good afternoon';
  });

  // Moving values for the monitor and the visualizer.
  let tick = $state(0);
  $effect(() => {
    if (!['visualizer', 'sysmon'].includes(widget.kind)) return;
    const id = setInterval(() => tick++, 160);
    return () => clearInterval(id);
  });
  const wave = (i: number) => 0.12 + 0.88 * ((Math.sin(i * 0.9 + tick * 0.7) + Math.sin(i * 0.37 + tick * 1.1) + 2) / 4);
  const sens = $derived(n('sensitivity', 1));
  const bars = $derived.by(() => {
    const v = Array.from({ length: Math.round(n('bars', 24)) }, (_, i) => Math.min(1, wave(i) * sens));
    if (!on('symmetric')) return v;
    const half = v.slice(0, Math.ceil(v.length / 2));
    return [...half.slice().reverse(), ...half];
  });
  const wavePath = $derived.by(() => {
    const pts = bars.map((v, i) => [(i / Math.max(1, bars.length - 1)) * 100, 100 - v * 90]);
    return 'M' + pts.map(([x, y]) => `${x.toFixed(1)},${y.toFixed(1)}`).join(' L');
  });

  const METRIC: Record<string, [string, string, () => number]> = {
    cpu: ['CPU', 'CPU', () => 0.12 + 0.3 * wave(1)],
    mem: ['RAM', 'RAM', () => 0.42],
    swap: ['Swap', 'Swap', () => 0.04],
    disk: ['Disque', 'Disk', () => 0.52],
    temp: ['Temp.', 'Temp.', () => 0.38 + 0.05 * wave(3)],
  };
  const metrics = $derived(list('metrics').filter((m) => METRIC[m]));
  const metricText = (m: string, v: number) => (m === 'temp' ? `${Math.round(v * 100)}°` : `${Math.round(v * 100)}%`);

  const cal = $derived.by(() => {
    const d = now.date;
    const sunday = o('first_day') === 'sunday';
    const first = new Date(d.getFullYear(), d.getMonth(), 1);
    const offset = sunday ? first.getDay() : (first.getDay() + 6) % 7;
    const days = new Date(d.getFullYear(), d.getMonth() + 1, 0).getDate();
    const names = app.lang === 'fr' ? ['D', 'L', 'M', 'M', 'J', 'V', 'S'] : ['S', 'M', 'T', 'W', 'T', 'F', 'S'];
    const heads = sunday ? names : [...names.slice(1), names[0]];
    const cells: { day: number; weekend: boolean }[] = [];
    for (let i = 0; i < offset; i++) cells.push({ day: 0, weekend: false });
    for (let day = 1; day <= days; day++) {
      const wd = new Date(d.getFullYear(), d.getMonth(), day).getDay();
      cells.push({ day, weekend: wd === 0 || wd === 6 });
    }
    const rows: (typeof cells)[] = [];
    for (let i = 0; i < cells.length; i += 7) rows.push(cells.slice(i, i + 7));
    // ISO week of each row's Thursday (or of its first day).
    const week = (row: number) => {
      const day = Math.max(1, row * 7 - offset + 1);
      const t = new Date(Date.UTC(d.getFullYear(), d.getMonth(), day));
      t.setUTCDate(t.getUTCDate() + 4 - (t.getUTCDay() || 7));
      const y0 = new Date(Date.UTC(t.getUTCFullYear(), 0, 1));
      return Math.ceil(((t.getTime() - y0.getTime()) / 86400000 + 1) / 7);
    };
    return { heads, rows, week, today: d.getDate(), month: qtDate(d, 'MMMM yyyy') };
  });

  // Quotes: the main one, or the first of the list.
  const quote = $derived.by(() => {
    const text = o('text');
    const more = o('more').split('\n').map((l) => l.trim()).filter(Boolean);
    if (text) return { text, author: o('author') };
    if (more.length) {
      const [t, a = ''] = more[0].split(/\s+[—–-]\s+/);
      return { text: t, author: a };
    }
    return { text: 'Talk is cheap. Show me the code.', author: 'Linus Torvalds' };
  });

  let imageUrl = $state('');
  $effect(() => {
    const src = widget.kind === 'image' ? o('path') : widget.kind === 'profile' ? o('avatar') : '';
    if (src) wallpaperUrl(src).then((u) => (imageUrl = u));
    else imageUrl = '';
  });

  const launcherApps = $derived(list('apps'));
  const ALIAS_ICON: Record<string, string> = { files: 'open', browser: 'globe', terminal: 'terminal' };

  const sysinfo = $derived.by(() => {
    const L = (fr: string, en: string) => (app.lang === 'fr' ? fr : en);
    const rows: Record<string, [string, string]> = {
      os: [L('Système', 'OS'), DISTRO_NAMES[r.base.distro] ?? r.base.distro],
      kernel: [L('Noyau', 'Kernel'), '6.12.8'],
      uptime: [L('Allumé', 'Uptime'), '2 h 14 min'],
      packages: [L('Paquets', 'Packages'), '1024'],
      desktop: [L('Bureau', 'Desktop'), r.desktop.environment === 'hyprland' ? 'Hyprland' : r.desktop.environment],
      shell: ['Shell', r.desktop.shell],
      host: [L('Machine', 'Host'), r.base.hostname],
      user: [L('Utilisateur', 'User'), r.users[0]?.name ?? 'user'],
    };
    return list('lines').filter((l) => rows[l]).map((l) => rows[l]);
  });

  const wsCount = $derived(Math.round(n('count', 5)));
  const wsActive = $derived(((app.workspace || 1) - 1) % Math.max(1, wsCount));
  const initials = $derived(
    (o('name') || user)
      .split(/\s+/)
      .map((s) => s[0] ?? '')
      .join('')
      .slice(0, 2)
      .toUpperCase(),
  );
  const subtitle = $derived(
    ({ greeting: `${greeting} !`, uptime: tr('Allumé depuis 2 h 14', 'Up for 2 h 14'), host: r.base.hostname, none: '' } as Record<string, string>)[o('subtitle')] ?? '',
  );
  const align = $derived(o('align') || 'left');

  // Texture over the card (none on a transparent one).
  const texture = $derived(widget.style === 'transparent' ? 'none' : o('texture') || 'none');

  // Segments clock: seven segments a to g per digit (as in ClockWidget.qml).
  const SEGMENTS = ['1111110', '0110000', '1101101', '1111001', '0110011', '1011011', '1011111', '1110000', '1111111', '1111011'];
  const segGroups = $derived([h24 ? pad2(now.date.getHours()) : pad2(((now.date.getHours() + 11) % 12) + 1), pad2(now.date.getMinutes())].concat(on('seconds') ? [pad2(now.date.getSeconds())] : []));
  // x, y, width, height of each segment in a 10 × 18 digit, 1.7 thick.
  const SEG_BOXES: [number, number, number, number][] = (() => {
    const t = 1.7, g = 0.3, half = (18 - 3 * t) / 2;
    return [
      [t + g, 0, 10 - 2 * (t + g), t],
      [10 - t, t + g, t, half - 2 * g],
      [10 - t, (18 + t) / 2 + g, t, half - 2 * g],
      [t + g, 18 - t, 10 - 2 * (t + g), t],
      [0, (18 + t) / 2 + g, t, half - 2 * g],
      [0, t + g, t, half - 2 * g],
      [t + g, (18 - t) / 2, 10 - 2 * (t + g), t],
    ];
  })();

  // Calendar week: this week's days in a strip.
  const weekDays = $derived.by(() => {
    const d0 = now.date;
    const start = o('first_day') === 'sunday' ? 0 : 1;
    const d = new Date(d0.getFullYear(), d0.getMonth(), d0.getDate());
    d.setDate(d.getDate() - ((d.getDay() - start + 7) % 7));
    return Array.from({ length: 7 }, () => {
      const day = { name: d.toLocaleDateString(locale, { weekday: 'short' }).replace(/\.$/, ''), day: d.getDate(), weekend: d.getDay() === 0 || d.getDay() === 6, today: d.getDate() === d0.getDate() && d.getMonth() === d0.getMonth() };
      d.setDate(d.getDate() + 1);
      return day;
    });
  });

  // Activity: a made-up but steady year of contributions (weekdays busier).
  const activity = $derived.by(() => {
    const cols = Math.max(4, Math.min(53, Math.round(n('weeks', 18))));
    const d0 = now.date;
    const today = new Date(d0.getFullYear(), d0.getMonth(), d0.getDate());
    const fr = app.lang === 'fr';
    // A GitHub source without an account shows nothing, as on the desktop.
    const missing = o('source') === 'github' && !o('user');
    const d = new Date(today);
    d.setDate(d.getDate() - (fr ? (d.getDay() + 6) % 7 : d.getDay()) - (cols - 1) * 7);
    let total = 0;
    const cells = Array.from({ length: cols * 7 }, () => {
      const future = d > today;
      const seed = Math.sin(d.getFullYear() * 400 + d.getMonth() * 31 + d.getDate()) * 10000;
      const r = seed - Math.floor(seed);
      const weekend = d.getDay() === 0 || d.getDay() === 6;
      const count = future || missing ? 0 : Math.max(0, Math.round((r - (weekend ? 0.55 : 0.25)) * 12));
      total += count;
      d.setDate(d.getDate() + 1);
      return { count, future };
    });
    const max = Math.max(1, ...cells.map((c) => c.count));
    return { cols, total, cells: cells.map((c) => ({ ...c, level: c.count ? Math.max(1, Math.min(4, Math.ceil((4 * c.count) / max))) : 0 })) };
  });
  const shade = (level: number) => (level <= 0 ? `color-mix(in srgb, ${fg} 9%, transparent)` : `color-mix(in srgb, ${accent} ${[30, 50, 75, 100][Math.min(4, level) - 1]}%, transparent)`);
</script>

<div
  class="widget {widget.style} {widget.kind}"
  class:shadow
  class:border
  style="--bg:{bg}; --r:{radius}px; --pad:{pad}px; --inset:{inset}px; color:{fg}; --a:{accent}; --a2:{p.accent2}; --m:{muted}; --s:{p.surface}; --fg:{fg}; font-size:{px(1)}px; font-family:'{font}', Inter, system-ui, sans-serif"
>
  {#if texture !== 'none'}
    <div class="tex" style="inset:{inset}px; border-radius:{radius}px; {textureCss(texture, n('texture_strength', 0.35), fg, k)}"></div>
  {/if}
  <div class="inner">
    {#if widget.kind === 'clock'}
      {@const layout = o('layout')}
      {#if layout === 'segments'}
        {@const groups = segGroups.length}
        {@const w = Math.max(6 * k, Math.min(innerW / (groups * 2.25 + (groups - 1) * 0.7 + (h24 ? 0 : 1.4)), (innerH * (on('date') ? 0.68 : 0.95)) / 1.8))}
        <div class="col center fill" style="gap:{w * 0.3}px">
          <div class="row" style="gap:{w * 0.7}px; align-items:flex-end">
            {#each segGroups as grp}
              <div class="row" style="gap:{w * 0.25}px">
                {#each Array.from(grp) as ch}
                  {@const lit = SEGMENTS[parseInt(ch)] ?? '0000000'}
                  <svg width={w} height={w * 1.8} viewBox="0 0 10 18">
                    {#each SEG_BOXES as [x, y, bw, bh], si}
                      <rect {x} {y} width={bw} height={bh} rx="0.5" fill={fg} opacity={lit[si] === '1' ? 1 : 0.07} />
                    {/each}
                  </svg>
                {/each}
              </div>
            {/each}
            {#if !h24}<span class="b" style="color:{accent}; font-size:{Math.max(8 * k, w * 0.5)}px; line-height:1">{now.date.getHours() < 12 ? 'AM' : 'PM'}</span>{/if}
          </div>
          {#if on('date')}<div class="muted cap ell" style="max-width:100%; font-size:{Math.max(8 * k, Math.min(w * 0.55, innerH * 0.13) * textScale)}px; letter-spacing:{w * 0.04}px">{dateText}</div>{/if}
        </div>
      {:else if layout === 'analog'}
        {@const side = Math.min(innerW, innerH - (on('date') ? px(0) + 6 * k : 0))}
        {@const h = now.date.getHours() % 12}
        {@const m = now.date.getMinutes()}
        {@const s = now.date.getSeconds()}
        <div class="col center">
          <svg width={side} height={side} viewBox="-50 -50 100 100">
            {#each Array.from({ length: 12 }) as _, i}
              {@const a = (i / 12) * Math.PI * 2}
              <line x1={Math.sin(a) * 40} y1={-Math.cos(a) * 40} x2={Math.sin(a) * (i % 3 ? 44 : 46)} y2={-Math.cos(a) * (i % 3 ? 44 : 46)} stroke={muted} stroke-width={i % 3 ? 1.5 : 2.5} stroke-linecap="round" />
            {/each}
            <line x1="0" y1="0" x2={Math.sin(((h + m / 60) / 12) * Math.PI * 2) * 24} y2={-Math.cos(((h + m / 60) / 12) * Math.PI * 2) * 24} stroke={fg} stroke-width="4" stroke-linecap="round" />
            <line x1="0" y1="0" x2={Math.sin((m / 60) * Math.PI * 2) * 36} y2={-Math.cos((m / 60) * Math.PI * 2) * 36} stroke={fg} stroke-width="2.5" stroke-linecap="round" />
            {#if on('seconds')}<line x1="0" y1="0" x2={Math.sin((s / 60) * Math.PI * 2) * 40} y2={-Math.cos((s / 60) * Math.PI * 2) * 40} stroke={accent} stroke-width="1.2" />{/if}
            <circle r="3" fill={accent} />
          </svg>
          {#if on('date')}<div class="muted cap" style="font-size:{px(0)}px">{dateText}</div>{/if}
        </div>
      {:else if layout === 'pixel'}
        {@const chars = Array.from(time.toUpperCase()).filter((c) => GLYPHS[c])}
        {@const cols = chars.reduce((a, c) => a + GLYPHS[c][0].length + 1, -1)}
        {@const dot = Math.max(2 * k, Math.min(innerW / Math.max(1, cols), (innerH * (on('date') ? 0.7 : 1)) / 7))}
        <div class="col center fill" style="gap:{dot}px">
          <svg width={cols * dot} height={7 * dot} viewBox="0 0 {cols} 7">
            {#each chars as c, ci}
              {@const x0 = chars.slice(0, ci).reduce((a, ch) => a + GLYPHS[ch][0].length + 1, 0)}
              {#each GLYPHS[c] as row, y}
                {#each Array.from(row) as bit, x}
                  <rect x={x0 + x + 0.08} y={y + 0.08} width="0.84" height="0.84" rx="0.12" fill={fg} opacity={bit === '1' ? 1 : 0.07} />
                {/each}
              {/each}
            {/each}
          </svg>
          {#if on('date')}<div class="muted cap ell" style="max-width:100%; font-size:{Math.max(8 * k, Math.min(dot * 1.5, innerH * 0.13) * textScale)}px; letter-spacing:{dot * 0.15}px">{dateText}</div>{/if}
        </div>
      {:else if layout === 'date'}
        <div class="row center" style="gap:{innerW * 0.04}px">
          <span style="font-size:{fit(0.78)}px; font-weight:300; line-height:1">{now.date.getDate()}</span>
          <div class="col" style="gap:{2 * k}px">
            <span style="color:{accent}; font-weight:600; font-size:{fit(0.15)}px; letter-spacing:{fit(0.15) * 0.18}px; text-transform:uppercase">{qtDate(now.date, 'MMMM')}</span>
            <span class="muted cap" style="font-size:{fit(0.11)}px">{qtDate(now.date, 'dddd')}</span>
          </div>
        </div>
      {:else if layout === 'stacked'}
        <div class="row center" style="gap:{innerW * 0.06}px">
          <div class="col" style="line-height:0.92">
            <span class="b" style="font-size:{fit(0.44)}px">{hh.padStart(2, '0')}</span>
            <span class="b" style="font-size:{fit(0.44)}px; color:{accent}">{pad2(now.date.getMinutes())}</span>
          </div>
          {#if on('date')}
            <div class="col" style="font-size:{fit(0.11)}px">
              <span style="color:{accent}; font-weight:600">{qtDate(now.date, 'dddd')}</span>
              <span class="muted">{qtDate(now.date, 'd')}</span>
              <span class="muted">{qtDate(now.date, 'MMMM')}</span>
            </div>
          {/if}
        </div>
      {:else}
        <div class="col center fill" style="gap:{2 * k}px">
          {#if layout === 'greeting'}<div style="color:{accent}; font-weight:600; font-size:{fit(0.15)}px">{greeting}, {o('name') || user}</div>{/if}
          <div class="b" class:thin={layout === 'minimal'} style="font-size:{fit(layout === 'minimal' ? 0.62 : layout === 'greeting' ? 0.36 : 0.46)}px">{time}</div>
          {#if on('date') && layout !== 'minimal'}<div class="muted cap" style="font-size:{fit(0.12)}px">{dateText}</div>{/if}
        </div>
      {/if}
    {:else if widget.kind === 'weather'}
      {@const metric = o('units') !== 'imperial'}
      <div class="row fill" style="gap:{innerW * 0.06}px; justify-content:center">
        <span style="color:{p.accent2}"><Icon name="sun" size={innerH * 0.55} stroke={1.5} /></span>
        <div class="col">
          <span class="b" style="font-size:{innerH * 0.36 * textScale}px">{metric ? '18°C' : '64°F'}</span>
          <span class="muted" style="font-size:{px(-1)}px">{tr('Ensoleillé', 'Sunny')}</span>
          {#if on('details')}<span class="muted" style="font-size:{px(-2)}px">💧 62 % · 💨 {metric ? '12 km/h' : '7 mph'}</span>{/if}
          {#if on('place')}<span style="color:{accent}; font-size:{px(-2)}px">{o('city') || r.bar.weather_city || tr('Ma ville', 'My city')}</span>{/if}
        </div>
      </div>
    {:else if widget.kind === 'music'}
      {@const card = o('layout') === 'card'}
      <div class="music fill" class:card>
        {#if on('art')}
          {@const shape = o('art_shape')}
          {#if shape === 'vinyl'}
            <div class="art vinyl" style="border-color:color-mix(in srgb, {fg} 20%, transparent)">
              <div class="label" style="background:linear-gradient(135deg, {accent}, {p.accent2})"><Icon name="music" size={Math.min(innerW, innerH) * 0.14} /></div>
              <span class="hole" style="background:{p.background}"></span>
            </div>
          {:else}
            <div class="art" style="background:linear-gradient(135deg, {accent}, {p.accent2}); border-radius:{shape === 'round' ? '50%' : `${Math.max(4, radius * 0.6)}px`}"><Icon name="music" size={Math.min(innerW, innerH) * 0.25} /></div>
          {/if}
        {/if}
        <div class="col meta" style="gap:{3 * k}px">
          <div class="b ell" style="font-size:{px(2)}px">{SONGS[0].title}</div>
          <div class="muted ell" style="font-size:{px(0)}px">{SONGS[0].artist}</div>
          {#if on('progress')}<div class="prog"><span style="width:38%; background:{accent}"></span></div>{/if}
          {#if on('controls')}
            <div class="row ctl" style="gap:{18 * k}px">
              <Icon name="prev" size={px(4)} /><Icon name="pause" size={px(4)} /><Icon name="next" size={px(4)} />
            </div>
          {/if}
        </div>
      </div>
    {:else if widget.kind === 'sysmon'}
      {@const layout = o('layout')}
      {#if layout === 'rings'}
        <div class="row fill" style="justify-content:space-around">
          {#each metrics as m}
            {@const v = METRIC[m][2]()}
            {@const size = Math.min(innerH * 0.8, (innerW / metrics.length) * 0.85)}
            <svg width={size} height={size} viewBox="0 0 40 40">
              <circle cx="20" cy="20" r="16" fill="none" stroke="color-mix(in srgb, {fg} 14%, transparent)" stroke-width="3.5" />
              <circle cx="20" cy="20" r="16" fill="none" stroke={accent} stroke-width="3.5" stroke-linecap="round" stroke-dasharray={`${v * 100.5} 100.5`} transform="rotate(-90 20 20)" />
              <text x="20" y="20" text-anchor="middle" fill={fg} font-size="8" font-weight="700">{metricText(m, v)}</text>
              <text x="20" y="27.5" text-anchor="middle" fill={muted} font-size="4.5">{app.lang === 'fr' ? METRIC[m][0] : METRIC[m][1]}</text>
            </svg>
          {/each}
        </div>
      {:else if layout === 'tiles'}
        <div class="row fill" style="gap:{Math.max(4 * k, innerW * 0.03)}px; align-items:stretch">
          {#each metrics as m}
            {@const v = METRIC[m][2]()}
            {@const tw = innerW / Math.max(1, metrics.length)}
            <div class="tile" style="border-radius:{Math.max(4 * k, radius * 0.6)}px; background:color-mix(in srgb, {fg} 7%, transparent)">
              <span class="tfill" style="height:{v * 100}%; background:linear-gradient(180deg, {accent}, color-mix(in srgb, {accent} 55%, transparent))"></span>
              <span class="muted tl" style="font-size:{px(0)}px; left:{tw * 0.1}px; top:{tw * 0.08}px">{app.lang === 'fr' ? METRIC[m][0] : METRIC[m][1]}</span>
              <span class="b tv" style="font-size:{Math.min(tw * 0.28, innerH * 0.3) * textScale}px; left:{tw * 0.1}px; bottom:{tw * 0.08}px">{metricText(m, v)}</span>
            </div>
          {/each}
        </div>
      {:else if layout === 'graph'}
        <div class="col fill" style="gap:{Math.max(4 * k, innerH * 0.05)}px">
          {#each metrics as m, mi}
            {@const v = METRIC[m][2]()}
            {@const pts = Array.from({ length: 48 }, (_, i) => Math.min(1, METRIC[m][2]() * (0.75 + 0.5 * wave(i * 0.6 + mi * 7) - 0.25)))}
            <div class="col" style="flex:1; min-height:0">
              <div class="row" style="justify-content:space-between; font-size:{px(0)}px"><span class="muted">{app.lang === 'fr' ? METRIC[m][0] : METRIC[m][1]}</span><span class="b">{metricText(m, v)}</span></div>
              <svg class="graph" viewBox="0 0 47 100" preserveAspectRatio="none">
                <path d={'M' + pts.map((y, i) => `${i},${100 - y * 98}`).join(' L') + ' L47,100 L0,100 Z'} fill={accent} fill-opacity="0.22" />
                <path d={'M' + pts.map((y, i) => `${i},${100 - y * 98}`).join(' L')} fill="none" stroke={accent} stroke-width="2" vector-effect="non-scaling-stroke" stroke-linejoin="round" />
              </svg>
            </div>
          {/each}
        </div>
      {:else if layout === 'text'}
        <div class="row fill" style="justify-content:space-around">
          {#each metrics as m}
            {@const v = METRIC[m][2]()}
            <div class="col center">
              <span class="b" style="color:{accent}; font-size:{px(6)}px">{metricText(m, v)}</span>
              <span class="muted" style="font-size:{px(-1)}px">{app.lang === 'fr' ? METRIC[m][0] : METRIC[m][1]}</span>
            </div>
          {/each}
        </div>
      {:else}
        <div class="col fill" style="justify-content:space-around">
          {#each metrics as m}
            {@const v = METRIC[m][2]()}
            <div class="col" style="gap:{3 * k}px">
              <div class="row" style="justify-content:space-between; font-size:{px(0)}px"><span class="muted">{app.lang === 'fr' ? METRIC[m][0] : METRIC[m][1]}</span><span class="b">{metricText(m, v)}</span></div>
              <span class="bar"><span style="width:{v * 100}%; background:linear-gradient(90deg, {p.accent2}, {accent})"></span></span>
            </div>
          {/each}
        </div>
      {/if}
    {:else if widget.kind === 'calendar' && o('layout') === 'week'}
      <div class="col fill" style="gap:{6 * k}px">
        {#if on('header')}<div class="b cap ell" style="color:{accent}; font-size:{px(1)}px">{cal.month}{on('week_numbers') ? `  ·  ${app.lang === 'fr' ? 'S' : 'W'}${cal.week(Math.floor((now.date.getDate() - 1 + ((new Date(now.date.getFullYear(), now.date.getMonth(), 1).getDay() - (o('first_day') === 'sunday' ? 0 : 1) + 7) % 7)) / 7))}` : ''}</div>{/if}
        <div class="row" style="flex:1; min-height:0; align-items:stretch">
          {#each weekDays as d}
            <div class="wday col center" style="flex:1; gap:{Math.max(2 * k, innerH * 0.05)}px; margin:{Math.max(1, (innerW / 7) * 0.06)}px; border-radius:{Math.min(radius, innerW / 14)}px; {d.today ? `background:${accent}` : ''}">
              <span style="font-size:{px(-3)}px; letter-spacing:0.05em; text-transform:uppercase; color:{d.today ? p.background : muted}">{d.name}</span>
              <span class="b" style="font-size:{Math.max(px(1), Math.min(px(8), innerH * 0.3))}px; color:{d.today ? p.background : d.weekend && on('weekends') ? p.accent2 : fg}">{d.day}</span>
            </div>
          {/each}
        </div>
      </div>
    {:else if widget.kind === 'activity'}
      {@const a = activity}
      {@const missing = o('source') === 'github' && !o('user')}
      {@const headH = o('title') || on('summary') ? px(1) + 6 * k : 0}
      {@const room = innerH - headH - (on('legend') ? px(-2) + 8 * k : 0)}
      {@const unit = Math.max(3 * k, Math.min(innerW / (a.cols - 0.2), room / 6.8))}
      {@const gap = Math.max(1, unit * 0.2)}
      {@const cell = Math.max(2, unit - gap)}
      {@const cr = o('shape') === 'round' ? cell / 2 : Math.min(3 * k, cell / 4)}
      <div class="col fill">
        {#if headH}
          <div class="row" style="height:{headH}px; justify-content:space-between; gap:{8 * k}px">
            <span class="b ell" style="font-size:{px(1)}px">{o('title')}</span>
            {#if on('summary')}<span class="muted" style="font-size:{px(-1)}px; white-space:nowrap">{missing ? tr('Compte GitHub ?', 'GitHub account?') : `${a.total} contribution${a.total > 1 ? 's' : ''}`}</span>{/if}
          </div>
        {/if}
        <div class="row" style="flex:1; min-height:0; justify-content:center">
          <div class="act" style="grid-template-rows:repeat(7, {cell}px); grid-auto-columns:{cell}px; gap:{gap}px">
            {#each a.cells as c}<span style="border-radius:{cr}px; background:{shade(c.level)}; opacity:{c.future ? 0 : 1}"></span>{/each}
          </div>
        </div>
        {#if on('legend')}
          <div class="row" style="justify-content:flex-end; gap:{Math.max(2 * k, gap)}px; font-size:{px(-2)}px">
            <span class="muted">{tr('Moins', 'Less')}</span>
            {#each [0, 1, 2, 3, 4] as l}<span style="width:{Math.min(cell, px(-2))}px; height:{Math.min(cell, px(-2))}px; border-radius:{o('shape') === 'round' ? '50%' : `${Math.min(3 * k, cell / 4)}px`}; background:{shade(l)}"></span>{/each}
            <span class="muted">{tr('Plus', 'More')}</span>
          </div>
        {/if}
      </div>
    {:else if widget.kind === 'calendar'}
      {@const weeks = on('week_numbers')}
      <div class="col fill">
        {#if on('header')}<div class="b cap" style="color:{accent}; font-size:{px(2)}px; margin-bottom:{4 * k}px">{cal.month}</div>{/if}
        <div class="cal" style="grid-template-columns:repeat({weeks ? 8 : 7}, 1fr); font-size:{px(0)}px">
          {#if weeks}<span></span>{/if}
          {#each cal.heads as d}<span class="muted">{d}</span>{/each}
          {#each cal.rows as row, ri}
            {#if weeks}<span class="muted wk">{cal.week(ri)}</span>{/if}
            {#each Array.from({ length: 7 }, (_, i) => row[i]) as c}
              {#if c && c.day}
                <span class:today={c.day === cal.today} style={c.day === cal.today ? `background:${accent}` : c.weekend && on('weekends') ? `color:${p.accent2}` : ''}>{c.day}</span>
              {:else}<span></span>{/if}
            {/each}
          {/each}
        </div>
      </div>
    {:else if widget.kind === 'visualizer'}
      {@const style = o('style')}
      {#if style === 'steps'}
        <svg class="fill" viewBox="0 0 {bars.length} 100" preserveAspectRatio="none">
          <defs><linearGradient id="st-{widget.id}" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color={accent} /><stop offset="1" stop-color={p.accent2} /></linearGradient></defs>
          <path d={'M0,100 ' + bars.map((v, i) => `L${i},${100 - Math.max(2, v * 100)} L${i + 1},${100 - Math.max(2, v * 100)}`).join(' ') + ` L${bars.length},100 Z`} fill="url(#st-{widget.id})" fill-opacity="0.85" />
        </svg>
      {:else if style === 'wave'}
        <svg class="fill" viewBox="0 0 100 100" preserveAspectRatio="none">
          <path d={wavePath} fill="none" stroke={accent} stroke-width="2.5" vector-effect="non-scaling-stroke" stroke-linejoin="round" />
        </svg>
      {:else}
        <div class="viz fill" class:mirror={style === 'mirror'} style="gap:{n('gap', 3) * k}px">
          {#each bars as v}
            {#if style === 'dots'}
              <span class="slot"><i class="dot" style="bottom:{v * 85}%; background:{accent}"></i></span>
            {:else}
              <span class="slot"><i style="height:{Math.max(4, v * 100)}%; background:linear-gradient(0deg, {p.accent2}, {accent})"></i></span>
            {/if}
          {/each}
        </div>
      {/if}
    {:else if widget.kind === 'notes' && on('vertical')}
      <div class="row fill" style="align-items:flex-start; justify-content:{align === 'center' ? 'center' : align === 'right' ? 'flex-end' : 'flex-start'}; gap:{px(2) * 0.8}px">
        {#if o('title')}
          <div class="vt b" style="color:{accent}; font-size:{Math.max(8 * k, Math.min(innerH / Math.max(1, Array.from(o('title')).length) / 1.15, innerW * 0.5) * Math.min(1, textScale))}px">{o('title')}</div>
        {/if}
        <div class="vt" class:mono={on('mono')} style="font-size:{px(1)}px">{o('text') || tr('Notes…', 'Notes…')}</div>
      </div>
    {:else if widget.kind === 'quote' && on('vertical')}
      <div class="row fill" style="align-items:flex-start; justify-content:{align === 'center' ? 'center' : align === 'right' ? 'flex-end' : 'flex-start'}; gap:{px(4) * 0.6}px">
        <div class="vt" style="font-size:{px(4)}px">{quote.text}</div>
        {#if quote.author}<div class="vt" style="color:{accent}; font-size:{px(1)}px">{quote.author}</div>{/if}
      </div>
    {:else if widget.kind === 'notes'}
      <div class="col fill" style="text-align:{align}; gap:{8 * k}px">
        {#if o('title')}<div class="b ell" style="color:{accent}; font-size:{px(3)}px">{o('title')}</div>{/if}
        <div class="nt" class:mono={on('mono')} style="font-size:{px(2)}px">{o('text') || tr('Notes…', 'Notes…')}</div>
      </div>
    {:else if widget.kind === 'quote'}
      <div class="col fill" style="justify-content:center; text-align:{align}; gap:{6 * k}px">
        <div class="q" style="font-size:{px(3)}px">“{quote.text}”</div>
        {#if quote.author}<div style="color:{accent}; font-size:{px(0)}px">— {quote.author}</div>{/if}
      </div>
    {:else if widget.kind === 'image'}
      {@const fit = ({ cover: 'cover', contain: 'contain', stretch: '100% 100%' } as Record<string, string>)[o('fit')] ?? 'cover'}
      {@const circle = on('circle')}
      <div class="row center fill">
        <div
          class="img"
          style="background-image:{imageUrl ? `url(${imageUrl})` : `linear-gradient(135deg, ${accent}, ${p.accent2})`}; background-size:{fit};
            border-radius:{circle ? '50%' : `${Math.max(0, radius - pad)}px`}; {circle ? `width:${Math.min(innerW, innerH)}px; height:${Math.min(innerW, innerH)}px` : 'width:100%; height:100%'}"
        >
          {#if !imageUrl}<Icon name="image" size={Math.min(innerW, innerH) * 0.3} />{/if}
        </div>
      </div>
    {:else if widget.kind === 'launcher'}
      {@const cols = Math.max(1, Math.round(n('columns', 3)))}
      {@const size = n('icon_size', 44) * k}
      <div class="launch fill" style="grid-template-columns:repeat({cols}, 1fr); row-gap:{10 * k}px">
        {#each launcherApps as id}
          {@const hue = hashHue(id)}
          <div class="col center" style="gap:{4 * k}px">
            <div class="ico" style="width:{size}px; height:{size}px; border-radius:{size * 0.26}px; background:linear-gradient(145deg, hsl({hue} 70% 62%), hsl({(hue + 40) % 360} 65% 45%)); font-size:{size * 0.45}px">
              {#if ALIAS_ICON[id]}<Icon name={ALIAS_ICON[id]} size={size * 0.5} stroke={2} />{:else}{appLabel(id, app.catalog?.apps).slice(0, 1).toUpperCase()}{/if}
            </div>
            {#if on('labels')}<span class="ell" style="font-size:{px(-1)}px; max-width:100%">{appLabel(id, app.catalog?.apps)}</span>{/if}
          </div>
        {/each}
      </div>
    {:else if widget.kind === 'battery'}
      {@const level = 0.76}
      {@const layout = o('layout')}
      {#if layout === 'bar'}
        <div class="col fill" style="justify-content:center; gap:{6 * k}px">
          <div class="row" style="justify-content:space-between; font-size:{px(1)}px"><span class="b">{Math.round(level * 100)} %</span>{#if on('time')}<span class="muted">{tr('2 h 40 restantes', '2 h 40 left')}</span>{/if}</div>
          <span class="bar"><span style="width:{level * 100}%; background:{accent}"></span></span>
        </div>
      {:else if layout === 'text'}
        <div class="col center fill">
          <span class="b" style="color:{accent}; font-size:{fit(0.4)}px">{Math.round(level * 100)} %</span>
          {#if on('time')}<span class="muted" style="font-size:{px(-1)}px">{tr('2 h 40 restantes', '2 h 40 left')}</span>{/if}
        </div>
      {:else}
        {@const size = Math.min(innerW, innerH)}
        <div class="row center fill">
          <svg width={size} height={size} viewBox="0 0 40 40">
            <circle cx="20" cy="20" r="16" fill="none" stroke="color-mix(in srgb, {fg} 14%, transparent)" stroke-width="3" />
            <circle cx="20" cy="20" r="16" fill="none" stroke={accent} stroke-width="3" stroke-linecap="round" stroke-dasharray={`${level * 100.5} 100.5`} transform="rotate(-90 20 20)" />
            <text x="20" y={on('time') ? 20 : 22.5} text-anchor="middle" fill={fg} font-size="8" font-weight="700">{Math.round(level * 100)}%</text>
            {#if on('time')}<text x="20" y="27" text-anchor="middle" fill={muted} font-size="4">2 h 40</text>{/if}
          </svg>
        </div>
      {/if}
    {:else if widget.kind === 'sysinfo'}
      <div class="row fill" style="gap:{innerW * 0.05}px">
        {#if on('logo')}
          <div class="logo" style="color:{accent}; font-size:{Math.min(innerH * 0.7, innerW * 0.3) * textScale}px">{(DISTRO_NAMES[r.base.distro] ?? r.base.distro).slice(0, 1)}</div>
        {/if}
        <div class="col mono" style="gap:{3 * k}px; min-width:0; font-size:{px(0)}px">
          {#each sysinfo as [key, val]}
            <div class="row ell" style="gap:{8 * k}px"><span class="b" style="color:{accent}">{key}</span><span class="ell">{val}</span></div>
          {/each}
        </div>
      </div>
    {:else if widget.kind === 'workspaces'}
      {@const vertical = on('vertical')}
      {@const style = o('style')}
      {@const cell = Math.min(vertical ? innerW : innerH, ((vertical ? innerH : innerW) / wsCount) * 0.8)}
      <div class="ws fill" class:vertical style="gap:{cell * 0.25}px">
        {#each Array.from({ length: wsCount }, (_, i) => i) as i}
          {@const active = i === wsActive}
          {#if style === 'dots'}
            <span class="wsd" style="width:{cell * (active ? 0.55 : 0.35)}px; height:{cell * (active ? 0.55 : 0.35)}px; background:{active ? accent : `color-mix(in srgb, ${fg} 25%, transparent)`}"></span>
          {:else if style === 'pills'}
            <span class="wsp" style="{vertical ? 'height' : 'width'}:{cell * (active ? 1.8 : 0.7)}px; {vertical ? 'width' : 'height'}:{cell * 0.7}px; background:{active ? accent : `color-mix(in srgb, ${fg} 18%, transparent)`}"></span>
          {:else}
            <span class="wsn" style="width:{cell}px; height:{cell}px; border-radius:{cell * 0.25}px; font-size:{cell * 0.42}px; background:{active ? accent : `color-mix(in srgb, ${fg} 10%, transparent)`}; color:{active ? p.background : fg}">{i + 1}</span>
          {/if}
        {/each}
      </div>
    {:else if widget.kind === 'profile'}
      {@const size = innerH * 0.9}
      <div class="row fill" style="gap:{innerW * 0.06}px">
        <div class="avatar" style="width:{size}px; height:{size}px; font-size:{size * 0.4}px; background:{imageUrl ? `center / cover url(${imageUrl})` : `linear-gradient(135deg, ${accent}, ${p.accent2})`}">
          {#if !imageUrl}{initials}{/if}
        </div>
        <div class="col" style="gap:{3 * k}px; min-width:0">
          <div class="b ell" style="font-size:{px(4)}px">{o('name') || user}</div>
          {#if subtitle}<div class="muted ell" style="font-size:{px(0)}px">{subtitle}</div>{/if}
          {#if on('buttons')}
            <div class="row" style="gap:{8 * k}px; margin-top:{3 * k}px">
              {#each ['lock', 'power'] as b}<span class="pbtn" style="width:{px(10)}px; height:{px(10)}px; color:{accent}"><Icon name={b} size={px(2)} /></span>{/each}
            </div>
          {/if}
        </div>
      </div>
    {/if}
  </div>
</div>

<style>
  .widget { position: relative; width: 100%; height: 100%; box-sizing: border-box; font-family: Inter, system-ui, sans-serif; line-height: 1.2; }
  .widget::before { content: ''; position: absolute; inset: var(--inset); border-radius: var(--r); background: var(--bg); }
  .widget.glass::before { backdrop-filter: blur(14px) saturate(1.3); }
  .widget.border::before { box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--fg) 14%, transparent); }
  .widget.shadow::before { box-shadow: 0 5px 18px rgba(0, 0, 0, 0.55); }
  .widget.shadow.border::before { box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--fg) 14%, transparent), 0 5px 18px rgba(0, 0, 0, 0.55); }
  .tex { position: absolute; pointer-events: none; }
  .wday { justify-content: center; }
  .act { display: grid; grid-auto-flow: column; align-content: center; }
  .inner { position: absolute; inset: calc(var(--inset) + var(--pad)); overflow: hidden; }
  .fill { width: 100%; height: 100%; }
  .row { display: flex; align-items: center; }
  .col { display: flex; flex-direction: column; }
  .center { align-items: center; justify-content: center; }
  .col.center { text-align: center; }
  .row.center { height: 100%; }
  .b { font-weight: 700; letter-spacing: -0.01em; }
  .thin { font-weight: 300; }
  .muted { color: var(--m); }
  .cap { text-transform: capitalize; }
  .ell { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .mono { font-family: 'JetBrains Mono', ui-monospace, monospace; }
  .music { display: flex; align-items: center; gap: 10%; }
  .music .art { height: 100%; aspect-ratio: 1; display: grid; place-items: center; color: #fff; flex-shrink: 0; }
  .music .meta { flex: 1; min-width: 0; }
  .music.card { flex-direction: column; gap: 6%; }
  .music .art.vinyl { position: relative; border-radius: 50%; background: radial-gradient(circle, transparent 52%, rgba(255, 255, 255, 0.06) 53%, transparent 55%, transparent 62%, rgba(255, 255, 255, 0.06) 63%, transparent 65%), #141418; border: 1px solid; animation: lf-spin 9s linear infinite; }
  .music .art.vinyl .label { width: 62%; height: 62%; border-radius: 50%; display: grid; place-items: center; }
  .music .art.vinyl .hole { position: absolute; left: 50%; top: 50%; width: 7%; height: 7%; border-radius: 50%; transform: translate(-50%, -50%); }
  .tile { position: relative; flex: 1; overflow: hidden; }
  .tile .tfill { position: absolute; left: 0; right: 0; bottom: 0; transition: height 0.4s ease-out; }
  .tile .tl, .tile .tv { position: absolute; }
  .graph { flex: 1; width: 100%; min-height: 0; }
  .vt { writing-mode: vertical-lr; text-orientation: upright; white-space: pre; line-height: 1.4; letter-spacing: 0.15em; }
  .music.card .art { height: auto; width: 58%; }
  .music.card .meta { align-items: center; text-align: center; width: 100%; }
  .prog { height: 4px; border-radius: 4px; background: rgba(127, 127, 127, 0.3); overflow: hidden; width: 100%; }
  .prog span { display: block; height: 100%; }
  .bar { display: block; height: 6px; border-radius: 99px; background: rgba(127, 127, 127, 0.25); overflow: hidden; width: 100%; }
  .bar span { display: block; height: 100%; border-radius: 99px; transition: width 0.16s linear; }
  .cal { display: grid; flex: 1; text-align: center; align-items: center; }
  .cal .today { color: #111; border-radius: 99px; font-weight: 700; }
  .cal .wk { font-size: 0.8em; }
  .viz { display: flex; align-items: stretch; }
  .viz .slot { flex: 1; position: relative; }
  .viz .slot i { position: absolute; bottom: 0; left: 0; right: 0; border-radius: 3px 3px 0 0; transition: height 0.16s linear; }
  .viz.mirror .slot i { bottom: auto; top: 50%; transform: translateY(-50%); border-radius: 3px; }
  .viz .slot i.dot { height: auto; aspect-ratio: 1; border-radius: 50%; transition: bottom 0.16s linear; }
  .nt { white-space: pre-wrap; overflow: hidden; flex: 1; }
  .q { font-style: italic; }
  .img { display: grid; place-items: center; background-position: center; background-repeat: no-repeat; color: #fff; }
  .launch { display: grid; align-content: center; justify-items: center; }
  .ico { display: grid; place-items: center; color: #fff; font-weight: 800; box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.35); }
  .logo { font-weight: 800; line-height: 1; flex-shrink: 0; }
  .ws { display: flex; align-items: center; justify-content: center; }
  .ws.vertical { flex-direction: column; }
  .wsd, .wsp { border-radius: 99px; transition: all 0.2s; }
  .wsn { display: grid; place-items: center; font-weight: 700; }
  .avatar { border-radius: 50%; display: grid; place-items: center; color: #fff; font-weight: 800; flex-shrink: 0; }
  .pbtn { display: grid; place-items: center; border-radius: 50%; background: color-mix(in srgb, var(--a) 18%, transparent); }
</style>
