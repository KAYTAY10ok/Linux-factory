<script lang="ts">
  // A screenshot or a video frame laid over (or under) the desktop preview,
  // to trace a desktop seen elsewhere. Editor only: never in the image.
  import { reference, referenceRect, refMedia } from '../../lib/layout.svelte';

  let img = $state<HTMLImageElement>();
  let video = $state<HTMLVideoElement>();
  const rect = $derived(referenceRect());

  $effect(() => {
    refMedia.el = (reference.kind === 'video' ? video : img) ?? null;
    return () => (refMedia.el = null);
  });
  // Seek the video to the chosen frame.
  $effect(() => {
    const t = reference.time;
    if (video && reference.kind === 'video' && Math.abs(video.currentTime - t) > 0.01) video.currentTime = t;
  });
</script>

{#if reference.src}
  <div
    class="ref"
    class:above={reference.above}
    style="opacity:{reference.show ? reference.opacity : 0}; mix-blend-mode:{reference.blend}"
    aria-hidden="true"
  >
    {#if reference.kind === 'video'}
      <video
        bind:this={video}
        src={reference.src}
        muted
        playsinline
        preload="auto"
        style="left:{rect.x}px; top:{rect.y}px; width:{rect.w}px; height:{rect.h}px"
        onloadedmetadata={() => {
          reference.iw = video!.videoWidth;
          reference.ih = video!.videoHeight;
          reference.duration = video!.duration || 0;
          video!.currentTime = reference.time;
        }}
      ></video>
    {:else}
      <img
        bind:this={img}
        src={reference.src}
        alt=""
        style="left:{rect.x}px; top:{rect.y}px; width:{rect.w}px; height:{rect.h}px"
        onload={() => {
          reference.iw = img!.naturalWidth;
          reference.ih = img!.naturalHeight;
        }}
      />
    {/if}
  </div>
{/if}

<style>
  .ref { position: absolute; inset: 0; z-index: 4; pointer-events: none; overflow: hidden; transition: opacity 0.15s; }
  .ref.above { z-index: 45; }
  img, video { position: absolute; max-width: none; object-fit: fill; user-select: none; }
</style>
