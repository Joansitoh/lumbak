<script lang="ts">
  // Widget wrapper for Settings' previews: the compact view, or with `only` just its hover popover,
  // open and static (the "Panel" tab). The dock draws the real popovers natively.
  //
  // `width` is the panel's CONTENT width: the same number as the Rust widget's `PopView.w` (its
  // POP_W). The frame (10 / 12 px of padding and a 1 px border, as the dock's) goes around it, so
  // never add the frame to it. `bare`: the content pads itself out to the frame's edge (a backdrop
  // that fills the whole panel), so the box is that width plus the frame's 24 px of side padding.
  import type { Snippet } from "svelte";

  let {
    width = 240,
    iconSize,
    children,
    pop,
    only = false,
    bare = false,
  }: { width?: number; iconSize: number; children: Snippet; pop?: Snippet; only?: boolean; bare?: boolean } = $props();
</script>

{#if only}
  {#if pop}
    <div class="pop" class:bare style:--i="{iconSize}px" style:width="{bare ? width + 24 : width}px"><div class="in">{@render pop()}</div></div>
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
  .pop {
    /* `width` is the content's: the padding and border go outside it. */
    box-sizing: content-box;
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
    pointer-events: none;
  }
  /* `bare`: the content pads itself (a backdrop that reaches the frame's edge). */
  .pop.bare {
    padding: 0;
    overflow: hidden;
  }
  /* The dock's popover has no height cap: neither has its preview. */
  .in {
    overflow: hidden auto;
    scrollbar-width: thin;
    scrollbar-color: rgb(255 255 255 / 0.18) transparent;
  }
</style>
