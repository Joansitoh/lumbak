<script lang="ts">
  // Settings preview only (the dock draws the real one: apps/dock/ui/widgets/desktop.slint): the
  // slim pill, 6 px by 56 % of the bar, or the desktop icon at 0.8 of the icon size.
  import type { ViewProps } from "../types";
  import type { DesktopOpts } from "./index";

  let { opts, iconSize, barHeight }: ViewProps<DesktopOpts> = $props();
  const px = $derived(Math.round(iconSize * 0.8));
</script>

{#if opts.look === "icon"}
  <svg class="icon" style:width="{px}px" style:height="{px}px" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"
    ><path d="M5 4.5h14a1.5 1.5 0 0 1 1.5 1.5v9a1.5 1.5 0 0 1-1.5 1.5H5A1.5 1.5 0 0 1 3.5 15V6A1.5 1.5 0 0 1 5 4.5z M9 20h6 M12 16.5V20" /></svg
  >
{:else}
  <span class="pill" style:height="{Math.round(barHeight * 0.56)}px"></span>
{/if}

<style>
  .icon {
    margin: 0 2px;
    opacity: 0.78;
  }
  .pill {
    width: 6px;
    margin: 0 2px;
    border-radius: 3px;
    background: currentColor;
    opacity: 0.2;
  }
</style>
