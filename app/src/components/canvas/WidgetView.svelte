<script lang="ts">
  // Live rendering of a desktop widget (mirrors the Quickshell templates).
  import Icon from '../Icon.svelte';
  import { app, now, palette, tr, wallpaperUrl } from '../../lib/state.svelte';
  import { SONGS } from '../../lib/sim';
  import type { Widget } from '../../lib/types';

  let { widget, width, height }: { widget: Widget; width: number; height: number } = $props();

  const p = $derived(palette());
  const r = $derived(app.recipe);
  const rounding = $derived(Math.max(r.appearance.windows.rounding, 4) + 4);
  const unit = $derived(Math.min(width / 10, height / 4.5));
  const pad2 = (n: number) => String(n).padStart(2, '0');
  const time = $derived.by(() => {
    const h = now.date.getHours();
    return r.bar.clock_24h ? `${pad2(h)}:${pad2(now.date.getMinutes())}` : `${((h + 11) % 12) + 1}:${pad2(now.date.getMinutes())}`;
  });

  let tick = $state(0);
  $effect(() => {
    if (widget.kind !== 'visualizer' && widget.kind !== 'sysmon') return;
    const id = setInterval(() => tick++, 160);
    return () => clearInterval(id);
  });
  const wave = (i: number) => 0.15 + 0.85 * ((Math.sin(i * 0.9 + tick * 0.7) + Math.sin(i * 0.37 + tick * 1.1) + 2) / 4);

  const cal = $derived.by(() => {
    const d = now.date;
    const first = new Date(d.getFullYear(), d.getMonth(), 1);
    const offset = (first.getDay() + 6) % 7;
    const days = new Date(d.getFullYear(), d.getMonth() + 1, 0).getDate();
    return { offset, days, today: d.getDate(), month: d.toLocaleDateString(app.lang, { month: 'long', year: 'numeric' }) };
  });
  const weekdays = $derived(app.lang === 'fr' ? ['L', 'M', 'M', 'J', 'V', 'S', 'D'] : ['M', 'T', 'W', 'T', 'F', 'S', 'S']);

  let imageUrl = $state('');
  $effect(() => {
    const src = widget.options?.path || '';
    if (widget.kind === 'image' && src) wallpaperUrl(src).then((u) => (imageUrl = u));
    else imageUrl = '';
  });

  const bg = $derived(
    widget.style === 'transparent' ? 'transparent' : widget.style === 'solid' ? p.surface : `${p.surface}8c`,
  );
</script>

<div
  class="widget {widget.style}"
  style="--bg:{bg}; --r:{rounding}px; --u:{unit}px; color:{p.foreground}; --a:{p.accent}; --a2:{p.accent2}; --m:{p.muted}; --s:{p.surface}"
>
  {#if widget.kind === 'clock'}
    <div class="center">
      <div class="big">{time}</div>
      <div class="sub">{now.date.toLocaleDateString(app.lang, { weekday: 'long', day: 'numeric', month: 'long' })}</div>
    </div>
  {:else if widget.kind === 'weather'}
    <div class="weather">
      <div class="wl">
        <div class="sub">{widget.options?.city || r.bar.weather_city || tr('Ma ville', 'My city')}</div>
        <div class="big">18°</div>
        <div class="sub">{tr('Ensoleillé', 'Sunny')} · 21° / 9°</div>
      </div>
      <div class="wi" style="color:{p.accent2}"><Icon name="sun" size={unit * 1.8} stroke={1.5} /></div>
    </div>
  {:else if widget.kind === 'music'}
    <div class="music">
      <div class="art" style="background:linear-gradient(135deg, {p.accent}, {p.accent2})"><Icon name="music" size={unit * 0.9} /></div>
      <div class="meta">
        <div class="t">{SONGS[0].title}</div>
        <div class="sub">{SONGS[0].artist}</div>
        <div class="prog"><span style="width:38%; background:{p.accent}"></span></div>
        <div class="ctl"><Icon name="prev" size={unit * 0.45} /><Icon name="pause" size={unit * 0.55} /><Icon name="next" size={unit * 0.45} /></div>
      </div>
    </div>
  {:else if widget.kind === 'sysmon'}
    <div class="sysmon">
      {#each [['CPU', 0.12 + 0.3 * wave(1)], ['RAM', 0.42], [tr('Disque', 'Disk'), 0.41], ['GPU', 0.1 + 0.2 * wave(4)]] as [label, v]}
        <div class="sm-row">
          <span class="sm-l">{label}</span>
          <span class="bar"><span style="width:{(v as number) * 100}%; background:linear-gradient(90deg, {p.accent2}, {p.accent})"></span></span>
          <span class="sm-v">{Math.round((v as number) * 100)}%</span>
        </div>
      {/each}
    </div>
  {:else if widget.kind === 'calendar'}
    <div class="cal">
      <div class="cal-h">{cal.month}</div>
      <div class="grid">
        {#each weekdays as d}<span class="wd">{d}</span>{/each}
        {#each Array.from({ length: cal.offset }) as _}<span></span>{/each}
        {#each Array.from({ length: cal.days }, (_, i) => i + 1) as d}
          <span class:today={d === cal.today}>{d}</span>
        {/each}
      </div>
    </div>
  {:else if widget.kind === 'visualizer'}
    <div class="viz">
      {#each Array.from({ length: 28 }) as _, i}
        <span style="height:{wave(i) * 100}%; background:linear-gradient(0deg, {p.accent2}, {p.accent})"></span>
      {/each}
    </div>
  {:else if widget.kind === 'notes'}
    <div class="notes">
      <div class="nh"><Icon name="note" size={unit * 0.4} /> Notes</div>
      <div class="nt">{widget.options?.text || tr('Notes…', 'Notes…')}</div>
    </div>
  {:else if widget.kind === 'quote'}
    <div class="quote">
      <div class="q">« {widget.options?.text || 'Talk is cheap. Show me the code.'} »</div>
      <div class="sub">— {widget.options?.author || (widget.options?.text ? '' : 'Linus Torvalds')}</div>
    </div>
  {:else if widget.kind === 'image'}
    <div class="img" style="background-image:{imageUrl ? `url(${imageUrl})` : `linear-gradient(135deg, ${p.accent}, ${p.accent2})`}">
      {#if !imageUrl}<Icon name="image" size={unit} />{/if}
    </div>
  {/if}
</div>

<style>
  .widget { width: 100%; height: 100%; box-sizing: border-box; border-radius: var(--r); background: var(--bg); padding: calc(var(--u) * 0.35); overflow: hidden;
    font-size: calc(var(--u) * 0.32); font-family: Inter, system-ui, sans-serif; }
  .widget.glass { backdrop-filter: blur(14px) saturate(1.3); border: 1px solid rgba(255, 255, 255, 0.14); box-shadow: 0 8px 30px rgba(0, 0, 0, 0.25); }
  .widget.solid { box-shadow: 0 8px 26px rgba(0, 0, 0, 0.3); }
  .center { display: flex; flex-direction: column; justify-content: center; align-items: center; height: 100%; }
  .big { font-size: calc(var(--u) * 1.25); font-weight: 700; letter-spacing: -0.02em; line-height: 1.05; }
  .sub { color: var(--m); font-size: calc(var(--u) * 0.3); text-transform: capitalize; }
  .weather { display: flex; justify-content: space-between; align-items: center; height: 100%; }
  .music { display: flex; gap: calc(var(--u) * 0.3); height: 100%; align-items: center; }
  .art { height: 100%; aspect-ratio: 1; border-radius: calc(var(--r) * 0.7); display: grid; place-items: center; color: #fff; flex-shrink: 0; }
  .meta { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 3px; }
  .t { font-weight: 700; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .prog { height: 4px; border-radius: 4px; background: rgba(127, 127, 127, 0.3); overflow: hidden; margin: 4px 0; }
  .prog span { display: block; height: 100%; }
  .ctl { display: flex; gap: calc(var(--u) * 0.3); align-items: center; }
  .sysmon { display: flex; flex-direction: column; justify-content: space-around; height: 100%; }
  .sm-row { display: flex; align-items: center; gap: 8px; }
  .sm-l { width: 3.2em; color: var(--m); }
  .sm-v { width: 2.6em; text-align: right; }
  .bar { flex: 1; height: calc(var(--u) * 0.16); border-radius: 99px; background: rgba(127, 127, 127, 0.25); overflow: hidden; }
  .bar span { display: block; height: 100%; border-radius: 99px; transition: width 0.16s linear; }
  .cal { height: 100%; display: flex; flex-direction: column; }
  .cal-h { font-weight: 700; text-transform: capitalize; margin-bottom: 4px; }
  .grid { display: grid; grid-template-columns: repeat(7, 1fr); flex: 1; text-align: center; align-items: center; font-size: 0.9em; }
  .wd { color: var(--a2); font-weight: 600; }
  .today { background: var(--a); color: #111; border-radius: 99px; font-weight: 700; }
  .viz { display: flex; align-items: flex-end; gap: 3px; height: 100%; }
  .viz span { flex: 1; border-radius: 3px 3px 0 0; transition: height 0.16s linear; }
  .notes .nh { display: flex; gap: 6px; align-items: center; color: var(--a); font-weight: 700; margin-bottom: 6px; }
  .nt { white-space: pre-wrap; opacity: 0.9; }
  .quote { display: flex; flex-direction: column; justify-content: center; height: 100%; gap: 6px; }
  .q { font-style: italic; font-size: 1.05em; }
  .img { height: 100%; border-radius: calc(var(--r) * 0.7); background-size: cover; background-position: center; display: grid; place-items: center; color: #fff; }
  .widget.image { padding: calc(var(--u) * 0.15); }
</style>
