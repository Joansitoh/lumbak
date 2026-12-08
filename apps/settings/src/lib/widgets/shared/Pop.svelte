<script lang="ts">
  // Widget wrapper for Settings' previews: the compact view, or with `only` just its hover popover,
  // open and static (the "Panel" tab). The dock draws the real popovers natively.
  //
  // `width` is the panel's CONTENT width: the same number as the Rust widget's `PopView.w` (its
  // POP_W, or the width its columns add up to: shared/cols.ts). The frame (5 / 6 px of padding
  // and a 1 px border, as the dock's) goes around it, so never add the frame to it. `bare`: the
  // content pads itself out to the frame's edge (a backdrop that fills the whole panel), so the box
  // is that width plus the frame's 12 px of side padding.
  // A panel wider than the room the page gives it (one that grew columns) is shown smaller, whole,
  // never cut off nor with a scrollbar; what's inside it is never clipped either.
  import type { Snippet } from "svelte";
  // Windows 11's flyout look (the dock's fluent.slint): tokens and the shared `fl-` classes.
  import "./fluent.css";

  let {
    width = 240,
    iconSize,
    children,
    pop,
    only = false,
    bare = false,
  }: { width?: number; iconSize: number; children: Snippet; pop?: Snippet; only?: boolean; bare?: boolean } = $props();

  let room = $state(0);
  // The whole panel: content, padding, border.
  const outer = $derived(width + 14);
  const zoom = $derived(room > 0 && room < outer ? room / outer : null);
</script>

{#if only}
  {#if pop}
    <div class="fit" bind:clientWidth={room}>
      <div class="pop" class:bare style:--i="{iconSize}px" style:width="{bare ? width + 12 : width}px" style:zoom>{@render pop()}</div>
    </div>
  {/if}
{:else}
  <div class="w" style:--i="{iconSize}px">{@render children()}</div>
{/if}

<style>
  .w {
    position: relative;
    display: flex;
    align-items: center;
    height: 100%;
    color: var(--fg, #fff);
  }
  /* As wide as the room it's given, not its content (`min-width: 0`: a wide panel can't push a grid
     or flex parent wider), the panel centred in it. Nothing clips: the shadow stays whole. */
  .fit {
    display: flex;
    justify-content: center;
    width: 100%;
    min-width: 0;
  }
  .pop {
    /* `width` is the content's: the padding and border go outside it. */
    flex: none;
    box-sizing: content-box;
    /* Windows 11's dark flyout (the dock's WidgetPop). */
    padding: var(--fl-py) var(--fl-px);
    border-radius: 8px;
    background: rgb(43 43 43 / 0.97);
    border: 1px solid var(--fl-edge);
    box-shadow: 0 8px 24px rgb(0 0 0 / 0.4);
    color: #fff;
    color-scheme: dark;
    font-size: 12px;
    line-height: 1.35;
    white-space: normal; /* the dock is nowrap */
    text-align: left;
    pointer-events: none;
  }
  /* Windows 8.1's flat look (the dock's Panel.flat, fluent.css): square, a 2 px accent frame
     (--fl-edge), Windows 8.1's dark page, no soft shadow. */
  :global([data-flyout="flat"]) .pop {
    border-width: 2px;
    border-radius: 0;
    background: rgb(29 29 29 / 0.97);
    box-shadow: none;
  }
  /* `bare`: the content pads itself (a backdrop that reaches the frame's edge). */
  .pop.bare {
    padding: 0;
    overflow: hidden;
  }
</style>
