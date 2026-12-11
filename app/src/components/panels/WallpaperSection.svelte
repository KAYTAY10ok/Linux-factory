<script lang="ts">
  // The wallpaper: a still image, a slideshow, an animated scene or video,
  // or effects that react to the sound.
  import Section from '../ui/Section.svelte';
  import Row from '../ui/Row.svelte';
  import Toggle from '../ui/Toggle.svelte';
  import Slider from '../ui/Slider.svelte';
  import Segmented from '../ui/Segmented.svelte';
  import Icon from '../Icon.svelte';
  import LiveWallpaper from '../canvas/LiveWallpaper.svelte';
  import { app, palette, tr, wallpaperUrl } from '../../lib/state.svelte';
  import { isTauri, pickFile } from '../../lib/api';
  import { media, mediaUrl, refreshMedia, pickMedia, importFiles, importMedia, chooseFiles, useAsWallpaper, removeMedia, formatSize, type MediaItem } from '../../lib/media.svelte';
  import type { Background } from '../../lib/types';

  const r = $derived(app.recipe);
  const a = $derived(r.appearance);
  const bg = $derived(a.background);
  const p = $derived(palette());
  const comps = $derived(app.preview?.components);
  const distroName = $derived(app.catalog?.distros[r.base.distro]?.name ?? r.base.distro);

  let thumbs: Record<string, string> = $state({});
  $effect(() => {
    for (const wp of app.catalog?.wallpapers ?? []) wallpaperUrl(`builtin:${wp.id}`).then((u) => (thumbs[wp.id] = u));
  });
  let stillUrl = $state('');
  $effect(() => {
    const src = a.wallpaper;
    wallpaperUrl(src).then((u) => (stillUrl = u));
  });
  let slideUrls: Record<string, string> = $state({});
  $effect(() => {
    for (const s of bg.slides) if (!(s in slideUrls)) wallpaperUrl(s).then((u) => (slideUrls[s] = u));
  });

  const IMAGES = ['png', 'jpg', 'jpeg', 'webp', 'svg'];
  async function addSlide() {
    if (!isTauri) {
      const files = await chooseFiles('image/png,image/jpeg,image/webp,image/svg+xml,.svg');
      const m = files ? await importMedia(files, ['image']) : null;
      if (m) bg.slides.push(m.path);
      return;
    }
    const path = await pickFile({ title: tr('Ajouter une image', 'Add an image'), filters: [{ name: 'Images', extensions: IMAGES }] });
    if (path) bg.slides.push(path);
  }
  async function chooseVideo(): Promise<boolean> {
    if (!isTauri) {
      const files = await chooseFiles('image/gif,video/*,.mkv,.gif');
      const m = files ? await importMedia(files, ['gif', 'video']) : null;
      if (m) await useAsWallpaper(m.path, m.poster);
      return !!m;
    }
    const path = await pickFile({
      title: tr('Choisir une vidéo ou un GIF', 'Choose a video or a GIF'),
      filters: [{ name: tr('Vidéos et GIF', 'Videos and GIFs'), extensions: ['mp4', 'webm', 'mkv', 'mov', 'm4v', 'avi', 'gif'] }],
    });
    if (path) await useAsWallpaper(path);
    return !!path;
  }

  // ── The media library: everything imported so far ──
  $effect(() => {
    refreshMedia();
  });
  const isCurrent = (m: MediaItem) => a.wallpaper === m.path || (bg.mode === 'animated' && bg.video === m.path);
  let dropOver = $state(false);
  function onDragOver(e: DragEvent) {
    if (!Array.from(e.dataTransfer?.types ?? []).includes('Files')) return;
    e.preventDefault();
    dropOver = true;
  }
  function onDropFiles(e: DragEvent) {
    if (!e.dataTransfer?.files.length) return;
    e.preventDefault();
    dropOver = false;
    importFiles(e.dataTransfer.files);
  }
  const KIND_LABEL: Record<string, [string, string]> = { image: ['Image', 'Picture'], gif: ['GIF', 'GIF'], video: ['Vidéo', 'Video'] };
  function moveSlide(i: number, by: number) {
    const j = i + by;
    if (j < 0 || j >= bg.slides.length) return;
    [bg.slides[i], bg.slides[j]] = [bg.slides[j], bg.slides[i]];
  }
  function slideName(s: string): string {
    const id = s.startsWith('builtin:') ? s.slice(8) : '';
    return app.catalog?.wallpapers.find((w) => w.id === id)?.name ?? s.split(/[\\/]/).pop() ?? s;
  }

  const MODES: { value: Background['mode']; icon: string; fr: [string, string]; en: [string, string] }[] = [
    { value: 'image', icon: 'image', fr: ['Image', 'Une image fixe'], en: ['Image', 'A still image'] },
    { value: 'slideshow', icon: 'layers', fr: ['Diaporama', 'Plusieurs images en fondu'], en: ['Slideshow', 'Images that fade into each other'] },
    { value: 'animated', icon: 'sparkles', fr: ['Animé', 'Une scène ou une vidéo'], en: ['Animated', 'A scene or a video'] },
    { value: 'reactive', icon: 'music', fr: ['Réactif', 'Danse avec le son'], en: ['Reactive', 'Moves with the sound'] },
  ];
  const SCENES: { value: Background['scene']; fr: string; en: string }[] = [
    { value: 'aurora', fr: 'Aurore', en: 'Aurora' },
    { value: 'waves', fr: 'Vagues', en: 'Waves' },
    { value: 'particles', fr: 'Particules', en: 'Particles' },
    { value: 'gradient', fr: 'Dégradé', en: 'Gradient' },
    { value: 'orbs', fr: 'Orbes', en: 'Orbs' },
  ];
  const STYLES: { value: Background['reactive']; fr: string; en: string }[] = [
    { value: 'bars', fr: 'Barres', en: 'Bars' },
    { value: 'wave', fr: 'Onde', en: 'Wave' },
    { value: 'pulse', fr: 'Pulsation', en: 'Pulse' },
    { value: 'glow', fr: 'Lueur', en: 'Glow' },
  ];

  // Where the motion runs: Quickshell on Hyprland (Arch, Fedora).
  const notice = $derived.by((): { warn: boolean; text: string } | null => {
    if (bg.mode === 'image' || !comps) return null;
    if (r.desktop.environment !== 'hyprland')
      return { warn: false, text: tr('Diaporama, fonds animés et réactifs s’appliquent à Hyprland uniquement : ce bureau garde l’image fixe.', 'Slideshows, animated and reactive wallpapers only apply to Hyprland: this desktop keeps the still image.') };
    if (comps.live_wallpaper) return null;
    if (bg.mode === 'slideshow')
      return { warn: false, text: tr(`Sans Quickshell sur ${distroName}, les images changent sans transition.`, `Without Quickshell on ${distroName}, the images change without a transition.`) };
    return { warn: true, text: tr(`Quickshell n’existe pas sur ${distroName} : l’image fixe sera utilisée. Choisis Arch ou Fedora pour un fond animé.`, `Quickshell does not exist on ${distroName}: the still image will be used. Pick Arch or Fedora for a live wallpaper.`) };
  });
  const stillTitle = $derived(
    bg.mode === 'slideshow' ? tr('Première image', 'First image')
    : bg.mode === 'image' ? tr('Image', 'Image')
    : tr('Image de fond, sous l’animation', 'Background image, under the motion'),
  );
</script>

<Section title={tr('Fond d’écran', 'Wallpaper')} hint={tr('Glisse une image, un GIF ou une vidéo sur l’aperçu ou ici.', 'Drag a picture, a GIF or a video onto the preview or here.')}>
  <div class="modes" role="radiogroup" aria-label={tr('Type de fond d’écran', 'Wallpaper type')}>
    {#each MODES as md (md.value)}
      <button class="mode" class:on={bg.mode === md.value} role="radio" aria-checked={bg.mode === md.value} onclick={() => (bg.mode = md.value)}>
        <Icon name={md.icon} size={16} />
        <span><b>{tr(md.fr[0], md.en[0])}</b>{tr(md.fr[1], md.en[1])}</span>
      </button>
    {/each}
  </div>
  {#if notice}
    <p class="notice" class:warn={notice.warn}><Icon name={notice.warn ? 'alert' : 'sparkles'} size={14} /> {notice.text}</p>
  {/if}

  <button
    class="import"
    class:over={dropOver}
    onclick={pickMedia}
    ondragover={onDragOver}
    ondragleave={() => (dropOver = false)}
    ondrop={onDropFiles}
    disabled={!!media.busy}
  >
    <Icon name="open" size={18} />
    <span>
      <b>{media.busy ? tr('Import en cours…', 'Importing…') : tr('Importer mon fond d’écran', 'Import my wallpaper')}</b>
      {media.busy || tr('Image (PNG, JPEG, WebP, SVG), GIF animé ou vidéo (MP4, WebM, MKV, MOV)', 'Picture (PNG, JPEG, WebP, SVG), animated GIF or video (MP4, WebM, MKV, MOV)')}
    </span>
  </button>

  {#if media.items.length}
    <span class="sub">{tr('Mes médias', 'My media')} · {media.items.length}</span>
    <div class="walls">
      {#each media.items as m (m.path)}
        {@const thumb = m.kind === 'video' ? (m.poster ? mediaUrl(m.poster) : '') : mediaUrl(m.path)}
        <div class="wall lib" class:on={isCurrent(m)} title="{m.name} · {formatSize(m.size)}">
          <button class="pick" onclick={() => useAsWallpaper(m.path, m.poster)} aria-label={m.name}>
            {#if m.kind === 'video' && !thumb && mediaUrl(m.path)}
              <!-- svelte-ignore a11y_media_has_caption -->
              <video src={mediaUrl(m.path)} muted preload="metadata"></video>
            {:else if thumb}
              <img src={thumb} alt="" loading="lazy" />
            {/if}
          </button>
          {#if m.kind !== 'image'}<span class="badge"><Icon name={m.kind === 'video' ? 'play' : 'sparkles'} size={9} /> {tr(KIND_LABEL[m.kind][0], KIND_LABEL[m.kind][1])}</span>{/if}
          <button class="del" onclick={() => removeMedia(m)} title={tr('Retirer de la bibliothèque', 'Remove from the library')}><Icon name="x" size={10} /></button>
        </div>
      {/each}
    </div>
  {/if}

  <span class="sub">{stillTitle}</span>
  <div class="walls">
    {#each app.catalog?.wallpapers ?? [] as wp (wp.id)}
      <button class="wall" class:on={a.wallpaper === `builtin:${wp.id}`} style="background-image:url({thumbs[wp.id] ?? ''})" title={wp.name} onclick={() => (a.wallpaper = `builtin:${wp.id}`)}></button>
    {/each}
  </div>
  {#if !a.wallpaper.startsWith('builtin:')}<Row label={tr('Fichier', 'File')}><input bind:value={a.wallpaper} spellcheck="false" /></Row>{/if}
</Section>

{#if bg.mode === 'slideshow'}
  <Section title={tr('Diaporama', 'Slideshow')} count={bg.slides.length + 1}>
    <span class="sub">{tr('Images suivantes, dans l’ordre', 'Next images, in order')}</span>
    {#if bg.slides.length}
      <div class="slides">
        {#each bg.slides as s, i (i)}
          <div class="slide" style="background-image:url({slideUrls[s] ?? ''})" title={slideName(s)}>
            <span class="num">{i + 2}</span>
            <div class="tools">
              <button onclick={() => moveSlide(i, -1)} disabled={i === 0} title={tr('Avancer', 'Move earlier')}><Icon name="chevLeft" size={12} /></button>
              <button onclick={() => moveSlide(i, 1)} disabled={i === bg.slides.length - 1} title={tr('Reculer', 'Move later')}><Icon name="chevRight" size={12} /></button>
              <button onclick={() => bg.slides.splice(i, 1)} title={tr('Retirer', 'Remove')}><Icon name="x" size={12} /></button>
            </div>
          </div>
        {/each}
      </div>
    {:else}
      <p class="hint">{tr('Ajoute au moins une image : le fond d’écran ouvre le diaporama.', 'Add at least one image: the wallpaper opens the slideshow.')}</p>
    {/if}
    <div class="add-row">
      {#each app.catalog?.wallpapers ?? [] as wp (wp.id)}
        <button class="mini-wall" style="background-image:url({thumbs[wp.id] ?? ''})" title={tr(`Ajouter ${wp.name}`, `Add ${wp.name}`)} onclick={() => bg.slides.push(`builtin:${wp.id}`)}><Icon name="plus" size={12} /></button>
      {/each}
      <button class="mini-wall file" onclick={addSlide} title={tr('Ajouter mon image…', 'Add my image…')}><Icon name="image" size={14} /></button>
    </div>
    <Row label={tr('Changer toutes les', 'Change every')}><Slider bind:value={bg.interval_min} min={1} max={240} unit="min" /></Row>
    <Toggle bind:checked={bg.shuffle} label={tr('Ordre aléatoire', 'Shuffle')} />
    <Row label={tr('Transition', 'Transition')} stack>
      <Segmented bind:value={bg.transition} options={[{ value: 'fade', label: tr('Fondu', 'Fade') }, { value: 'slide', label: tr('Glisser', 'Slide') }, { value: 'zoom', label: 'Zoom' }, { value: 'none', label: tr('Aucune', 'None') }]} />
    </Row>
    {#if bg.transition !== 'none'}<Row label={tr('Durée', 'Duration')}><Slider bind:value={bg.transition_ms} min={100} max={3000} step={50} unit="ms" /></Row>{/if}
  </Section>
{:else if bg.mode === 'animated'}
  <Section title={tr('Fond animé', 'Animated wallpaper')}>
    <Segmented
      bind:value={() => (bg.video ? 'video' : 'scene'), (v) => { if (v === 'scene') bg.video = ''; else if (!bg.video) chooseVideo(); }}
      options={[{ value: 'scene', label: tr('Scène', 'Scene') }, { value: 'video', label: tr('Vidéo ou GIF', 'Video or GIF') }]}
    />
    {#if bg.video}
      <Row label={tr('Fichier', 'File')}>
        <input bind:value={bg.video} spellcheck="false" />
        <button class="icon-btn" onclick={chooseVideo} title={tr('Choisir…', 'Choose…')}><Icon name="open" size={15} /></button>
      </Row>
      <p class="hint">{tr('MP4, WebM, MKV, MOV ou GIF, joué en boucle et sans son. La vidéo est copiée dans l’image.', 'MP4, WebM, MKV, MOV or GIF, looped and muted. The video is copied into the image.')}</p>
    {:else}
      <div class="cards">
        {#each SCENES as s (s.value)}
          <button class="card" class:on={bg.scene === s.value} onclick={() => (bg.scene = s.value)} aria-pressed={bg.scene === s.value}>
            <div class="thumb" style="background-color:{p.background}; background-image:url({stillUrl})">
              <LiveWallpaper {bg} pal={p} mini mode="animated" scene={s.value} />
            </div>
            <span>{tr(s.fr, s.en)}</span>
          </button>
        {/each}
      </div>
    {/if}
    <Row label={tr('Vitesse', 'Speed')}><Slider bind:value={bg.speed} min={0.1} max={4} step={0.05} unit="×" /></Row>
    {#if !bg.video}<Row label={tr('Images par seconde', 'Frames per second')} hint={tr('Moins d’images : moins de batterie.', 'Fewer frames: less battery.')}><Slider bind:value={bg.fps} min={10} max={144} /></Row>{/if}
    <Toggle bind:checked={bg.pause_fullscreen} label={tr('Figer pendant un jeu ou une vidéo en plein écran', 'Freeze during a fullscreen game or video')} />
  </Section>
{:else if bg.mode === 'reactive'}
  <Section title={tr('Réactif au son', 'Sound-reactive')} hint={tr('Réagit au son joué par l’ordinateur (cava, via PipeWire), par-dessus le fond d’écran.', 'Reacts to the sound the computer plays (cava, through PipeWire), over the wallpaper.')}>
    <div class="cards four">
      {#each STYLES as s (s.value)}
        <button class="card" class:on={bg.reactive === s.value} onclick={() => (bg.reactive = s.value)} aria-pressed={bg.reactive === s.value}>
          <div class="thumb" style="background-color:{p.background}; background-image:url({stillUrl})">
            <LiveWallpaper {bg} pal={p} mini mode="reactive" reactive={s.value} />
          </div>
          <span>{tr(s.fr, s.en)}</span>
        </button>
      {/each}
    </div>
    <Row label={tr('Sensibilité', 'Sensitivity')}><Slider bind:value={bg.sensitivity} min={0.1} max={5} step={0.1} unit="×" /></Row>
    <Row label={tr('Images par seconde', 'Frames per second')}><Slider bind:value={bg.fps} min={10} max={144} /></Row>
    <Toggle bind:checked={bg.pause_fullscreen} label={tr('Figer pendant un jeu ou une vidéo en plein écran', 'Freeze during a fullscreen game or video')} />
  </Section>
{/if}

<style>
  .modes { display: grid; grid-template-columns: 1fr 1fr; gap: 6px; }
  .mode { display: flex; gap: 8px; align-items: flex-start; text-align: left; padding: 8px 9px; border-radius: var(--r); border: 1px solid var(--line-2); background: var(--bg-2); color: var(--fg-2); cursor: pointer; font-size: 11px; line-height: 1.35; }
  .mode :global(svg) { flex-shrink: 0; margin-top: 1px; }
  .mode span { display: flex; flex-direction: column; gap: 1px; }
  .mode b { color: var(--fg); font-weight: 600; font-size: 12.5px; }
  .mode:hover:not(.on) { background: var(--bg-3); }
  .mode.on { border-color: var(--accent); background: var(--accent-bg); color: var(--fg); }
  .mode.on :global(svg) { color: var(--accent); }
  .notice { display: flex; gap: 6px; align-items: flex-start; margin: 0; padding: 7px 9px; border-radius: var(--r); background: var(--accent-bg); border: 1px solid var(--accent-line); color: var(--fg-2); font-size: 11.5px; line-height: 1.4; }
  .notice.warn { background: rgba(242, 201, 76, 0.08); border-color: rgba(242, 201, 76, 0.35); }
  .notice :global(svg) { flex-shrink: 0; margin-top: 2px; }
  .sub { font-size: 11px; color: var(--muted); text-transform: uppercase; letter-spacing: 0.04em; }
  .hint { margin: 0; color: var(--muted); font-size: 11.5px; line-height: 1.4; }
  .walls { display: grid; grid-template-columns: repeat(3, 1fr); gap: 6px; }
  .wall { aspect-ratio: 16 / 10; border-radius: var(--r); border: 2px solid transparent; background-size: cover; background-position: center; cursor: pointer; background-color: var(--bg-2); color: var(--fg-2); display: grid; place-items: center; }
  .wall.on { border-color: var(--accent); }
  .wall.lib { position: relative; padding: 0; overflow: hidden; }
  .wall.lib .pick { position: absolute; inset: 0; border: 0; padding: 0; background: var(--bg-2); cursor: pointer; }
  .wall.lib img, .wall.lib video { width: 100%; height: 100%; object-fit: cover; display: block; }
  .wall.lib .badge { position: absolute; left: 3px; bottom: 3px; display: flex; align-items: center; gap: 2px; padding: 1px 4px; border-radius: 4px; background: rgba(0, 0, 0, 0.62); color: #fff; font-size: 9px; pointer-events: none; }
  .wall.lib .del { position: absolute; right: 2px; top: 2px; width: 16px; height: 16px; border: 0; border-radius: 4px; background: rgba(0, 0, 0, 0.6); color: #fff; display: grid; place-items: center; cursor: pointer; opacity: 0; transition: opacity 0.12s; }
  .wall.lib:hover .del, .wall.lib:focus-within .del { opacity: 1; }
  .import { display: flex; gap: 10px; align-items: center; text-align: left; padding: 10px; border-radius: var(--r); border: 1px dashed var(--line-2); background: var(--bg-2); color: var(--fg-2); cursor: pointer; font-size: 11px; line-height: 1.35; }
  .import span { display: flex; flex-direction: column; gap: 2px; }
  .import b { color: var(--fg); font-size: 12.5px; font-weight: 600; }
  .import :global(svg) { flex-shrink: 0; color: var(--accent); }
  .import:hover, .import.over { border-color: var(--accent); background: var(--accent-bg); }
  .import:disabled { opacity: 0.7; cursor: progress; }
  .slides { display: grid; grid-template-columns: repeat(3, 1fr); gap: 6px; }
  .slide { position: relative; aspect-ratio: 16 / 10; border-radius: var(--r); background-size: cover; background-position: center; background-color: var(--bg-2); border: 1px solid var(--line-2); overflow: hidden; }
  .slide .num { position: absolute; left: 4px; top: 4px; min-width: 16px; height: 16px; padding: 0 4px; border-radius: 8px; background: rgba(0, 0, 0, 0.55); color: #fff; font-size: 10px; display: grid; place-items: center; }
  .slide .tools { position: absolute; right: 3px; bottom: 3px; display: flex; gap: 2px; opacity: 0; transition: opacity 0.12s; }
  .slide:hover .tools, .slide:focus-within .tools { opacity: 1; }
  .slide .tools button { width: 20px; height: 20px; border: 0; border-radius: 4px; background: rgba(0, 0, 0, 0.6); color: #fff; display: grid; place-items: center; cursor: pointer; }
  .slide .tools button:disabled { opacity: 0.35; cursor: default; }
  .add-row { display: flex; flex-wrap: wrap; gap: 4px; }
  .mini-wall { width: 38px; height: 24px; border-radius: 4px; border: 1px solid var(--line-2); background-size: cover; background-position: center; background-color: var(--bg-2); color: #fff; display: grid; place-items: center; cursor: pointer; }
  .mini-wall :global(svg) { opacity: 0; filter: drop-shadow(0 0 2px #000); transition: opacity 0.12s; }
  .mini-wall:hover :global(svg), .mini-wall.file :global(svg) { opacity: 1; }
  .mini-wall.file { color: var(--fg-2); border-style: dashed; }
  .cards { display: grid; grid-template-columns: repeat(3, 1fr); gap: 6px; }
  .cards.four { grid-template-columns: 1fr 1fr; }
  .card { display: flex; flex-direction: column; gap: 4px; padding: 3px 3px 5px; border-radius: var(--r); border: 1px solid var(--line-2); background: var(--bg-2); color: var(--fg-2); cursor: pointer; font-size: 11.5px; }
  .card.on { border-color: var(--accent); color: var(--fg); background: var(--accent-bg); }
  .thumb { position: relative; aspect-ratio: 16 / 10; border-radius: 4px; overflow: hidden; background-size: cover; background-position: center; }
  .icon-btn { border: 0; background: transparent; color: var(--muted); cursor: pointer; display: flex; align-items: center; flex: 0 0 auto !important; }
</style>
