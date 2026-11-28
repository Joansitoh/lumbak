<script lang="ts">
  // Widget wrapper: the compact view plus a hover popover (above the bar, below it when `top`).
  // No popover in preview. `only`: just the popover, open and static (Settings' hover preview).
  import type { Snippet } from "svelte";

  let {
    top = false,
    preview = false,
    width = 240,
    iconSize,
    children,
    pop,
    only = false,
    bare = false,
  }: { top?: boolean; preview?: boolean; width?: number; iconSize: number; children: Snippet; pop?: Snippet; only?: boolean; bare?: boolean } =
    $props();

  // Right-click opens the widget's own menu: hide the popover until the pointer leaves.
  let closed = $state(false);

  // The content only exists while the pointer is over the widget (and for the close animation):
  // hidden popovers (charts, lists) would otherwise re-render on every poll. `shown` lags a beat
  // behind `mounted` so the opening transition has a closed state to start from.
  let mounted = $state(false);
  let shown = $state(false);
  let timer: ReturnType<typeof setTimeout> | undefined;
  function enter() {
    clearTimeout(timer);
    mounted = true;
    timer = setTimeout(() => (shown = true), 30);
  }
  function leave() {
    closed = false;
    clearTimeout(timer);
    shown = false;
    timer = setTimeout(() => (mounted = false), 350);
  }
</script>

{#if only}
  {#if pop}
    <div class="pop solo" class:bare style:--i="{iconSize}px" style:width="{width}px"><div class="in">{@render pop()}</div></div>
  {/if}
{:else}
<div
  class="w"
  class:closed
  style:--i="{iconSize}px"
  oncontextmenucapture={() => (closed = true)}
  onpointerenter={enter}
  onpointerleave={leave}
  role="presentation"
>
  {@render children()}
  {#if pop && !preview && mounted}
    <div class="pop" class:top class:shown class:bare style:width="{width}px">
      <div class="in">{@render pop()}</div>
    </div>
  {/if}
</div>
{/if}

<style>
  .w {
    position: relative;
    display: flex;
    align-items: center;
    height: 100%;
    color: var(--fg, #fff);
  }
  .pop {
    position: absolute;
    z-index: 10;
    left: 50%;
    bottom: calc(100% + 18px);
    translate: -50% 6px;
    padding: 10px 12px;
    border-radius: 14px;
    background: rgb(24 26 34 / 0.97);
    border: 1px solid rgb(255 255 255 / 0.1);
    box-shadow: 0 10px 30px rgb(0 0 0 / 0.35);
    color: #fff;
    color-scheme: dark;
    font-size: 12px;
    line-height: 1.35;
    white-space: normal; /* the dock is nowrap */
    text-align: left;
    opacity: 0;
    visibility: hidden;
    pointer-events: none;
    transition:
      opacity 0.16s,
      translate 0.2s cubic-bezier(0.2, 0.8, 0.3, 1),
      visibility 0s 0.2s;
  }
  /* Invisible bridge over the gap so the pointer can reach the popover (it has buttons sometimes). */
  .pop::before {
    content: "";
    position: absolute;
    left: 0;
    right: 0;
    top: 100%;
    height: 20px;
  }
  .pop.top {
    bottom: auto;
    top: calc(100% + 18px);
    translate: -50% -6px;
  }
  .pop.top::before {
    top: auto;
    bottom: 100%;
  }
  .w:not(.closed) .pop.shown {
    opacity: 1;
    visibility: visible;
    pointer-events: auto;
    translate: -50% 0;
    transition-delay: 0.2s;
  }
  /* `bare`: the content pads itself (a backdrop that reaches the frame's edge). */
  .pop.bare {
    padding: 0;
    overflow: hidden;
  }
  .pop.solo {
    position: static;
    translate: none;
    opacity: 1;
    visibility: visible;
    transition: none;
  }
  .pop.solo::before {
    content: none;
  }
  /* The dock's popover has no height cap: neither has its preview. */
  .pop.solo .in {
    max-height: none;
  }
  .in {
    max-height: 320px; /* TRAY_ROOM in the dock page must hold it */
    overflow: hidden auto;
    scrollbar-width: thin;
    scrollbar-color: rgb(255 255 255 / 0.18) transparent;
  }
</style>
