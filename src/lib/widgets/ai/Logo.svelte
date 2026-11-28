<script lang="ts">
  // A provider's mark (logos.ts), sized like the text around it by default.
  import type { AiSource } from "../types";
  import { logoOf } from "./logos";

  let { source, size = "1em" }: { source: AiSource; size?: string } = $props();
  const l = $derived(logoOf(source));
</script>

<svg width={size} height={size} viewBox="0 0 24 24" aria-hidden="true">
  {#if l.color === "url(#ag-grad)"}
    <defs>
      <linearGradient id="ag-grad">
        <stop offset="0" stop-color="#3186ff" /><stop offset=".38" stop-color="#00b95c" /><stop offset=".66" stop-color="#fbbc04" /><stop offset="1" stop-color="#fc413d" />
      </linearGradient>
    </defs>
  {/if}
  <path fill={l.color} fill-rule={l.rule} d={l.d} />
</svg>

<style>
  svg {
    flex: none;
  }
</style>
