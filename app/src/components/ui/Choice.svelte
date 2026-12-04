<script lang="ts">
  import { app } from '../../lib/state.svelte';
  import { label as enumLabel } from '../../lib/labels';
  let {
    value = $bindable(),
    options = [],
    enumName = '',
    labels = {},
  }: { value: any; options?: (string | { value: string; label: string })[]; enumName?: string; labels?: Record<string, string> } = $props();

  const opts = $derived.by(() => {
    const src = options.length ? options : (app.enums[enumName] ?? []);
    return src.map((o) => (typeof o === 'string' ? { value: o, label: labels[o] ?? enumLabel(o, app.lang) } : o));
  });
</script>

<select bind:value>
  {#each opts as o}<option value={o.value}>{o.label}</option>{/each}
</select>
