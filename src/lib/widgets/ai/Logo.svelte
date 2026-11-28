<script lang="ts">
  // A provider's mark (logos.ts), sized like the text around it by default.
  import type { AiSource } from "../types";
  import { logoSvg } from "./logos";

  let { source, size = "1em" }: { source: AiSource; size?: string } = $props();
</script>

<span style:width={size} style:height={size}>{@html logoSvg(source)}</span>

<style>
  span {
    display: inline-grid;
    flex: none;
  }
</style>
