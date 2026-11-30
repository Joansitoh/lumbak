<script lang="ts">
  // Settings preview only (the dock draws the real one: apps/dock/src/widgets/__kind__.rs).
  import type { ViewProps } from "../types";
  import type { __Kind__Opts } from "./index";

  let { opts, iconSize }: ViewProps<__Kind__Opts> = $props();
</script>

<!-- Same size as the dock's: 0.42 of the icon size, weight 500. -->
<span style:font-size="{Math.round(iconSize * 0.42)}px">{opts.text}</span>

<style>
  span {
    padding: 0 4px;
    font-weight: 500;
    white-space: nowrap;
  }
</style>
