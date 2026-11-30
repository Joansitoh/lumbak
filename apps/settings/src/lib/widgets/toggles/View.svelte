<script lang="ts">
  // Settings preview only (the dock draws the real one: apps/dock/src/widgets/toggles.rs). The
  // bar's switches as the dock draws them off; those shown only while on are faded, as a hint.
  import type { ViewProps } from "../types";
  import type { TogglesOpts } from "./index";
  import { TOGGLE_ICONS } from "./icons";

  let { opts, iconSize }: ViewProps<TogglesOpts> = $props();
  // toggles.rs: icon = round(tile × 0.5), the button 6 px wider each side, 2 px apart.
  const sz = $derived(Math.round((iconSize + 10) * 0.5));
</script>

<span class="row" style:--sz="{sz}px">
  {#each opts.items as id (id)}
    <span class="b" class:only={opts.onlyActive.includes(id)}>
      <svg viewBox="0 0 24 24"><path d={TOGGLE_ICONS[id]} /></svg>
    </span>
  {/each}
</span>

<style>
  .row {
    display: inline-flex;
    align-items: center;
    gap: 2px;
    padding: 0 4px;
  }
  .b {
    display: grid;
    place-items: center;
    width: calc(var(--sz) + 12px);
    height: calc(var(--sz) + 16px);
    border-radius: 8px;
  }
  .b.only {
    opacity: 0.4;
  }
  svg {
    width: var(--sz);
    height: var(--sz);
    fill: none;
    stroke: currentColor;
    stroke-width: 1.8;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
</style>
