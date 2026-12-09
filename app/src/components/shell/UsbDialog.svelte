<script lang="ts">
  // Write an image (ISO or USB image) to a USB stick, or install the system on another
  // disk of this PC (raw image, UEFI boot entry). The engine checks every rule again
  // before writing; this dialog only explains them and asks for the typed confirmation.
  import Icon from '../Icon.svelte';
  import { call, pickFile } from '../../lib/api';
  import { app, clone, startBuild, startUsbWrite, tr } from '../../lib/state.svelte';
  import type { UsbDevice } from '../../lib/types';

  type Img = { path: string; exists: boolean; size: number; problem: { fr: string; en: string } | null };

  let devices: UsbDevice[] = $state([]);
  let listError = $state('');
  let loading = $state(false);
  let image = $state<Img | null>(null);
  let chosen = $state('');
  let confirm = $state('');
  let logEl: HTMLElement | undefined = $state();

  const open = $derived(app.dialog === 'usb' || app.dialog === 'install');
  const install = $derived(app.dialog === 'install');
  let bootEntrySupported = $state(false);
  let bootEntry = $state('next');
  const flash = $derived(app.flash);
  const writing = $derived(flash?.state === 'running');
  const dev = $derived(devices.find((d) => d.path === chosen) ?? null);
  const tooSmall = (d: UsbDevice) => !!image && image.size > 0 && d.size < image.size;
  const usable = (d: UsbDevice) => !d.refused && !tooSmall(d);
  const ready = $derived(!!dev && usable(dev) && !!image && !image.problem && confirm.trim() === dev.id && !writing);
  const L = (t: { fr: string; en: string } | null | undefined) => (t ? (app.lang === 'fr' ? t.fr : t.en) : '');

  function size(b: number) {
    if (b >= 1e9) return `${(b / 1e9).toFixed(1)} ${tr('Go', 'GB')}`;
    return `${Math.max(1, Math.round(b / 1e6))} ${tr('Mo', 'MB')}`;
  }

  async function refresh() {
    loading = true;
    try {
      const r = await call<{ os: string; devices: UsbDevice[]; error?: string; boot_entry?: boolean }>('usb_devices', { purpose: install ? 'install' : 'stick' });
      devices = r.devices;
      bootEntrySupported = !!r.boot_entry;
      listError = r.error ?? '';
      if (!devices.some((d) => d.path === chosen && usable(d))) {
        const ok = devices.filter(usable);
        chosen = ok.length === 1 ? ok[0].path : '';
      }
    } catch (e) {
      listError = String(e);
    }
    loading = false;
  }

  async function loadImage(path = '') {
    try {
      image = await call<Img>('usb_image', { path, recipe: clone(app.recipe), purpose: install ? 'install' : 'stick' });
    } catch (e) {
      image = { path, exists: false, size: 0, problem: { fr: String(e), en: String(e) } };
    }
  }

  async function browse() {
    const p = await pickFile({
      title: tr('Choisir une image', 'Choose an image'),
      filters: [install ? { name: 'image', extensions: ['raw', 'img'] } : { name: 'ISO / image', extensions: ['iso', 'raw', 'img'] }],
    });
    if (p) await loadImage(p);
  }

  $effect(() => {
    if (!open) return;
    confirm = '';
    chosen = '';
    bootEntry = app.recipe.output.install?.boot_entry ?? 'next';
    const kinds = install ? /\.(raw|img)$/i : /\.(iso|raw|img)$/i;
    const built = app.build?.state === 'done' && app.build.artifact && kinds.test(app.build.artifact) ? app.build.artifact : '';
    loadImage(built).then(refresh);
  });

  $effect(() => {
    // Keep the end of the log in view while writing.
    void flash?.lines.length;
    if (logEl) logEl.scrollTop = logEl.scrollHeight;
  });

  // dd: "123456 bytes (…) copied"; Windows worker: "42% (…)". macOS gives no progress.
  const progress = $derived.by(() => {
    if (!flash) return null;
    if (flash.state === 'done') return 1;
    for (let i = flash.lines.length - 1; i >= 0; i--) {
      const l = flash.lines[i];
      const pct = /^(\d{1,3})% \(/.exec(l);
      if (pct) return Math.min(1, +pct[1] / 100);
      const dd = /^(\d+) bytes/.exec(l.trim());
      if (dd && image?.size) return Math.min(1, +dd[1] / image.size);
    }
    return null;
  });

  function build() {
    if (install) app.recipe.output.target = 'install';
    app.dialog = '';
    startBuild();
  }

  function write() {
    if (!ready || !dev || !image) return;
    const label = app.recipe.meta.name || 'Linux Factory';
    startUsbWrite(image.path, dev.path, confirm.trim(), install ? { label, boot_entry: bootEntry } : undefined);
  }
  const title = $derived(install ? tr('Installer sur ce PC', 'Install on this PC') : tr('Écrire sur une clé USB', 'Write to a USB stick'));
</script>

{#if open}
  <div class="scrim" onpointerdown={() => (app.dialog = '')} role="presentation"></div>
  <div class="dialog" role="dialog" aria-label={title}>
    <header>
      <Icon name={install ? 'download' : 'usb'} size={14} /> {title}
      <button class="x" onclick={() => (app.dialog = '')} aria-label={tr('Fermer', 'Close')}><Icon name="x" size={13} /></button>
    </header>

    {#if flash}
      <div class="body">
        <div class="caps">{writing ? tr('Écriture en cours', 'Writing') : flash.state === 'done' ? tr('Terminé', 'Done') : tr('Échec', 'Failed')} · <code>{flash.dir}</code></div>
        <div class="progress" class:indet={progress === null && writing} class:err={flash.state === 'failed'}>
          <span style="width:{progress === null ? (writing ? 30 : 100) : progress * 100}%"></span>
        </div>
        {#if progress !== null && writing}<div class="pct">{Math.floor(progress * 100)} %</div>{/if}
        {#if writing}
          <p class="note warn"><Icon name="warn" size={12} /> {install
            ? tr('N’éteins pas l’ordinateur et ne ferme pas Linux Factory. Ton mot de passe administrateur peut être demandé dans une autre fenêtre.', 'Do not turn the computer off or quit Linux Factory. Your administrator password may be asked in another window.')
            : tr('Ne retire pas la clé et ne ferme pas Linux Factory. Ton mot de passe administrateur peut être demandé dans une autre fenêtre.', 'Do not remove the stick or quit Linux Factory. Your administrator password may be asked in another window.')}</p>
        {:else if flash.state === 'done' && install}
          <p class="note ok"><Icon name="check" size={12} /> {bootEntry === 'none' || !bootEntrySupported
            ? tr('Le système est installé. Redémarre et choisis ce disque dans le menu de démarrage UEFI (F12, F11, Échap ou F8 selon le fabricant).', 'The system is installed. Restart and pick this disk from the UEFI boot menu (F12, F11, Esc or F8 depending on the maker).')
            : tr('Le système est installé. Redémarre l’ordinateur : il démarrera sur le nouveau système (voir le journal pour l’entrée UEFI).', 'The system is installed. Restart the computer: it will start the new system (see the log for the UEFI entry).')}</p>
        {:else if flash.state === 'done'}
          <p class="note ok"><Icon name="check" size={12} /> {tr('La clé est prête. Tu peux la retirer et démarrer un PC dessus (menu de démarrage UEFI : F12, F11, Échap ou F8 selon le fabricant).', 'The stick is ready. You can remove it and boot a PC from it (UEFI boot menu: F12, F11, Esc or F8 depending on the maker).')}</p>
        {:else if flash.error}
          <p class="note err">{flash.error}</p>
        {/if}
        <pre class="log" bind:this={logEl}>{flash.lines.slice(-200).join('\n')}</pre>
      </div>
      <footer>
        {#if !writing && !install}<button class="btn" onclick={() => { app.flash = null; refresh(); }}>{tr('Écrire une autre clé', 'Write another stick')}</button>{/if}
        {#if !writing && install && flash.state !== 'done'}<button class="btn" onclick={() => { app.flash = null; refresh(); }}>{tr('Réessayer', 'Try again')}</button>{/if}
        <button class="btn" onclick={() => (app.dialog = '')}>{writing ? tr('Masquer', 'Hide') : tr('Fermer', 'Close')}</button>
      </footer>
    {:else}
      <div class="body">
        <div class="caps">1 · {tr('Image', 'Image')}</div>
        <div class="img">
          <Icon name={image?.path.endsWith('.iso') ? 'disc' : 'disk2'} size={18} />
          <div class="ip">
            <code>{image?.path ?? '…'}</code>
            {#if image && !image.problem}<small>{size(image.size)} · {image.path.endsWith('.iso') ? tr('ISO live hybride (UEFI)', 'hybrid live ISO (UEFI)') : tr('image disque', 'disk image')}</small>{/if}
            {#if image?.problem}<small class="bad">{L(image.problem)}</small>{/if}
          </div>
          <button class="btn sm" onclick={browse}>{tr('Choisir…', 'Choose…')}</button>
          {#if image && !image.exists}<button class="btn sm accent" onclick={build}><Icon name="hammer" size={12} /> {tr('Construire', 'Build')}</button>{/if}
        </div>

        <div class="caps row">2 · {install ? tr('Disque de ce PC', 'Disk of this PC') : tr('Clé USB', 'USB stick')}
          <button class="btn sm" onclick={refresh} disabled={loading}><Icon name="refresh" size={12} /> {tr('Actualiser', 'Refresh')}</button>
        </div>
        {#if listError}<p class="note err">{listError}</p>{/if}
        <div class="devs">
          {#each devices as d (d.path)}
            <label class="dev" class:on={chosen === d.path} class:off={!usable(d)}>
              <input type="radio" name="usbdev" value={d.path} bind:group={chosen} disabled={!usable(d)} onchange={() => (confirm = '')} />
              <Icon name={d.bus === 'usb' || d.removable ? 'usb' : 'disk2'} size={17} />
              <span class="dn">
                <b>{d.model || tr('Disque sans nom', 'Unnamed disk')} <em>{size(d.size)}</em></b>
                <small>{d.path} · {d.bus || '?'}{d.mounts.length ? ` · ${tr('monté', 'mounted')} ${d.mounts.join(', ')}` : ''}</small>
                {#if d.refused}<small class="bad"><Icon name="lock" size={10} /> {L(d.refused)}</small>
                {:else if tooSmall(d)}<small class="bad">{tr(`trop petite pour l’image (${size(image?.size ?? 0)})`, `too small for the image (${size(image?.size ?? 0)})`)}</small>{/if}
              </span>
            </label>
          {:else}
            <p class="note">{loading ? tr('Recherche…', 'Looking…') : install ? tr('Aucun disque trouvé.', 'No disk found.') : tr('Aucun disque trouvé. Branche une clé USB puis clique sur Actualiser.', 'No disk found. Plug in a USB stick, then click Refresh.')}</p>
          {/each}
        </div>
        {#if install}
          <p class="note">{tr('Le disque du système en cours, les disques montés (en cours d’utilisation) et les supports protégés en écriture sont toujours refusés. Pour remplacer le système actuel, utilise l’ISO live et son installeur.', 'The disk of the running system, mounted disks (in use) and write-protected media are always refused. To replace the current system, use the live ISO and its installer.')}</p>
          <div class="caps">3 · {tr('Démarrage', 'Start')}</div>
          <div class="boot" role="radiogroup" aria-label={tr('Démarrage', 'Start')}>
            {#each [
              { v: 'next', fr: 'Une fois', en: 'Once', dfr: 'au prochain démarrage ; le système actuel reste par défaut', den: 'at the next start; the current system stays the default' },
              { v: 'first', fr: 'Par défaut', en: 'Default', dfr: 'le nouveau système démarre à chaque fois', den: 'the new system starts every time' },
              { v: 'none', fr: 'Menu firmware', en: 'Firmware menu', dfr: 'aucune entrée ajoutée', den: 'no entry added' },
            ] as b}
              <label class="dev" class:on={bootEntry === b.v} class:off={!bootEntrySupported && b.v !== 'none'}>
                <input type="radio" name="bootentry" value={b.v} bind:group={bootEntry} disabled={!bootEntrySupported && b.v !== 'none'} />
                <span class="dn"><b>{tr(b.fr, b.en)}</b><small>{tr(b.dfr, b.den)}</small></span>
              </label>
            {/each}
          </div>
          {#if !bootEntrySupported}
            <p class="note">{tr('Cet ordinateur ne peut pas ajouter l’entrée lui-même (Linux avec efibootmgr requis) : après l’installation, choisis le disque dans le menu de démarrage UEFI.', 'This computer cannot add the entry itself (Linux with efibootmgr needed): after installing, pick the disk from the UEFI boot menu.')}</p>
          {/if}
        {:else}
          <p class="note">{tr('Seules les clés et cartes amovibles sont proposées. Le disque du système, les disques internes et les supports protégés en écriture sont toujours refusés.', 'Only removable sticks and cards are offered. The system disk, internal disks and write-protected media are always refused.')}</p>
        {/if}

        {#if dev && usable(dev)}
          <div class="danger">
            <div class="dh"><Icon name="warn" size={16} /> {install ? tr('Tout le contenu du disque sera effacé', 'Everything on the disk will be erased') : tr('Tout le contenu de la clé sera effacé', 'Everything on the stick will be erased')}</div>
            <p>{install
              ? tr(
                  `« ${dev.model || dev.path} » (${size(dev.size)}) : partitions, fichiers et tout autre système présent sur ce disque sont remplacés par le nouveau système. Il n’y a pas d’annulation possible. Vérifie que c’est le bon disque et que tes données sont sauvegardées.`,
                  `“${dev.model || dev.path}” (${size(dev.size)}): partitions, files and any other system on this disk are replaced by the new system. This cannot be undone. Make sure it is the right disk and your data is backed up.`,
                )
              : tr(
                  `« ${dev.model || dev.path} » (${size(dev.size)}) : fichiers, partitions et données sont remplacés par l’image. Il n’y a pas d’annulation possible. Vérifie que c’est la bonne clé.`,
                  `“${dev.model || dev.path}” (${size(dev.size)}): files, partitions and data are replaced by the image. This cannot be undone. Make sure it is the right stick.`,
                )}</p>
            <label class="cf">{tr('Pour confirmer, tape', 'To confirm, type')} <code>{dev.id}</code>
              <input type="text" spellcheck="false" autocomplete="off" bind:value={confirm} placeholder={dev.id} onkeydown={(e) => e.key === 'Enter' && write()} />
            </label>
          </div>
        {/if}
      </div>
      <footer>
        <span class="muted">{tr('Le moteur revérifie tout juste avant d’écrire.', 'The engine checks everything again just before writing.')}</span>
        <button class="btn" onclick={() => (app.dialog = '')}>{tr('Annuler', 'Cancel')}</button>
        <button class="btn danger" disabled={!ready} onclick={write}><Icon name={install ? 'download' : 'usb'} size={13} /> {install ? tr('Effacer et installer', 'Erase and install') : tr('Effacer et écrire', 'Erase and write')}</button>
      </footer>
    {/if}
  </div>
{/if}

<style>
  .scrim { position: fixed; inset: 0; z-index: 90; background: rgba(9, 10, 16, 0.6); }
  .dialog { position: fixed; z-index: 91; top: 50%; left: 50%; transform: translate(-50%, -50%); width: min(640px, 94vw); max-height: 88vh; display: flex; flex-direction: column; background: var(--bg-1); border: 1px solid var(--line-2); border-radius: var(--r-xl); box-shadow: var(--shadow-lg); overflow: hidden; }
  header { display: flex; align-items: center; gap: 8px; height: 32px; padding: 0 6px 0 12px; background: var(--bg-0); border-bottom: 1px solid var(--line); font-weight: 600; }
  header :global(svg) { color: var(--accent-2); }
  .x { margin-left: auto; display: grid; place-items: center; width: 24px; height: 22px; border: 0; background: transparent; color: var(--muted); cursor: pointer; }
  .x:hover { background: var(--bg-3); color: var(--fg); }
  .body { display: flex; flex-direction: column; gap: 8px; padding: 12px; overflow-y: auto; min-height: 0; }
  .caps.row { display: flex; align-items: center; justify-content: space-between; margin-top: 6px; }
  .img { display: flex; align-items: center; gap: 10px; padding: 8px; border: 1px solid var(--line); background: var(--bg-2); }
  .img > :global(svg) { color: var(--accent-2); flex-shrink: 0; }
  .ip { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 2px; }
  .ip small { color: var(--muted); font-size: 11px; }
  .devs, .boot { display: flex; flex-direction: column; gap: 4px; }
  .dev { border-radius: var(--r-lg); display: flex; align-items: center; gap: 10px; padding: 7px 9px; border: 1px solid var(--line); background: var(--bg-2); cursor: pointer; }
  .dev:hover:not(.off) { border-color: var(--line-2); }
  .dev.on { border-color: var(--accent); background: var(--accent-bg); box-shadow: var(--ring); }
  .dev.off { opacity: 0.6; cursor: not-allowed; }
  .dev input { accent-color: var(--accent); flex: 0 0 auto; width: 14px; height: 14px; margin: 0; padding: 0; }
  .dev > :global(svg) { color: var(--muted); flex-shrink: 0; }
  .dev.on > :global(svg) { color: var(--accent-2); }
  .dn { flex: 1; display: flex; flex-direction: column; align-items: flex-start; gap: 1px; min-width: 0; text-align: left; }
  .dn b { font-size: 12.5px; }
  .dn em { font-style: normal; color: var(--fg-2); font-weight: 400; margin-left: 6px; }
  .dn small { color: var(--muted); font: 10.5px var(--mono); overflow: hidden; text-overflow: ellipsis; }
  .bad { color: var(--err) !important; font-family: inherit !important; display: inline-flex; align-items: center; gap: 4px; }
  .danger { border: 1px solid var(--err); background: color-mix(in srgb, var(--err) 9%, transparent); padding: 10px 12px; display: flex; flex-direction: column; gap: 6px; }
  .dh { display: flex; align-items: center; gap: 8px; color: var(--err); font-weight: 700; }
  .danger p { margin: 0; color: var(--fg-2); font-size: 12px; line-height: 1.45; }
  .cf { display: flex; align-items: center; gap: 8px; font-size: 12px; color: var(--fg-2); flex-wrap: wrap; }
  .cf input { flex: 1; min-width: 140px; font-family: var(--mono); }
  .note { margin: 0; color: var(--muted); font-size: 11.5px; line-height: 1.45; display: flex; gap: 6px; align-items: flex-start; }
  .note :global(svg) { flex-shrink: 0; margin-top: 2px; }
  .note.err { color: var(--err); }
  .note.warn { color: var(--warn); }
  .note.ok { color: var(--ok); }
  .progress { height: 8px; background: var(--bg-0); border: 1px solid var(--line-2); overflow: hidden; }
  .progress span { display: block; height: 100%; background: var(--accent); transition: width 0.4s; }
  .progress.err span { background: var(--err); }
  .progress.indet span { animation: indet 1.2s ease-in-out infinite; }
  @keyframes indet { from { transform: translateX(-100%); } to { transform: translateX(340%); } }
  .pct { font: 600 12px var(--mono); color: var(--fg-2); }
  .log { margin: 0; max-height: 180px; overflow: auto; padding: 8px; background: var(--bg-0); border: 1px solid var(--line); font: 11px/1.45 var(--mono); color: var(--fg-2); white-space: pre-wrap; }
  footer { display: flex; align-items: center; gap: 8px; padding: 10px 12px; border-top: 1px solid var(--line); background: var(--bg-0); }
  footer .muted { margin-right: auto; font-size: 11px; color: var(--muted); }
  footer .btn:first-child { margin-left: auto; }
  footer .muted + .btn { margin-left: 0; }
  .btn { display: inline-flex; align-items: center; gap: 6px; height: 28px; padding: 0 12px; border: 1px solid var(--line-2); background: var(--bg-2); color: var(--fg); cursor: pointer; font-size: 12px; }
  .btn:hover:not(:disabled) { background: var(--bg-3); }
  .btn:disabled { opacity: 0.45; cursor: default; }
  .btn.sm { padding: 3px 8px; font-size: 11px; }
  .btn.accent { background: var(--accent); border-color: var(--accent); color: var(--accent-fg); }
  .btn.danger { background: var(--err); border-color: var(--err); color: #fff; font-weight: 700; }
  .btn.danger:hover:not(:disabled) { background: color-mix(in srgb, var(--err) 85%, #fff); }
  code { font-family: var(--mono); font-size: 11px; word-break: break-all; color: var(--fg-2); }
  .cf code { color: var(--err); font-weight: 700; font-size: 12px; }
</style>
