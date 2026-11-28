<script lang="ts">
  // The dock's bubbles in the order it draws them, with the widgets inside each. Drag a bubble
  // sideways to reorder (saved as bubbleOrder); click a widget to open its settings below.
  import { flushSync } from "svelte";
  import { flip } from "svelte/animate";
  import { t } from "$lib/i18n.svelte";
  import { bubbleKeys, cardKey, moveBubble, widgetDef } from "$lib/widgets";
  import type { WidgetInstance } from "$lib/widgets/types";
  import { cfg, ms } from "./state.svelte";

  let { active, onpick }: { active: string | null; onpick: (id: string) => void } = $props();

  const APPS = ["#ff7a59, #e2425c", "#5aa9ff, #3a5bff", "#3fd68a, #129e6b"];
  const keys = $derived(bubbleKeys(cfg));
  const at = (p: WidgetInstance["place"]) => cfg.widgets.filter((w) => w.place === p);
  const inCard = (k: string) => cfg.widgets.filter((w) => w.place === "bubble" && cardKey(w) === k);

  let row = $state<HTMLElement>();
  let dragging = $state<string | null>(null);
  let dragDx = $state(0); // the dragged bubble follows the pointer by this much
  let dragged = false; // swallows the click that ends a drag

  // The mouse wheel scrolls the strip sideways when it overflows (not passive: it stops the page).
  $effect(() => {
    const r = row;
    if (!r) return;
    const wheel = (e: WheelEvent) => {
      if (e.deltaX || r.scrollWidth <= r.clientWidth) return;
      r.scrollLeft += e.deltaY;
      e.preventDefault();
    };
    r.addEventListener("wheel", wheel, { passive: false });
    return () => r.removeEventListener("wheel", wheel);
  });

  // Like the list's grab(): the bubble follows the pointer and swaps with a neighbour once its
  // middle passes the neighbour's (offsetLeft: layout, not the flip transforms). Listens on window
  // because a swap re-inserts the node (pointer capture would be lost).
  function grab(e: PointerEvent, key: string) {
    if (e.button !== 0) return;
    const el = (k: string) => row!.querySelector<HTMLElement>(`[data-k="${k}"]`)!;
    const [x0, left0] = [e.clientX, el(key).offsetLeft];
    const mid = (k: string) => el(k).offsetLeft + el(k).offsetWidth / 2;
    dragged = false;
    const onmove = (ev: PointerEvent) => {
      if (!dragged && Math.abs(ev.clientX - x0) < 5) return;
      dragged = true;
      dragging = key;
      const i = keys.indexOf(key);
      const center = left0 + ev.clientX - x0 + el(key).offsetWidth / 2;
      if (i > 0 && center < mid(keys[i - 1])) flushSync(() => moveBubble(cfg, key, -1));
      else if (i < keys.length - 1 && center > mid(keys[i + 1])) flushSync(() => moveBubble(cfg, key, 1));
      dragDx = ev.clientX - x0 - (el(key).offsetLeft - left0);
    };
    const end = () => {
      dragging = null;
      dragDx = 0;
      removeEventListener("pointermove", onmove);
      removeEventListener("pointerup", end);
      removeEventListener("pointercancel", end);
      removeEventListener("blur", end);
    };
    addEventListener("pointermove", onmove);
    addEventListener("pointerup", end);
    addEventListener("pointercancel", end);
    addEventListener("blur", end);
  }
</script>

{#snippet chips(list: WidgetInstance[])}
  {#each list as w (w.id)}
    {@const def = widgetDef(w.type)}
    <button class="chip" class:on={active === w.id} onclick={() => dragged || onpick(w.id)}>
      <span class="ic">{@html def?.icon ?? ""}</span>{def ? t(def.nameKey) : w.type}
    </button>
  {/each}
{/snippet}

{#snippet start()}<span class="tile start"></span>{/snippet}

<div class="map">
  <div class="lbl"><span>{t("app.widgets.map")}</span><span>{t("app.widgets.count", { n: cfg.widgets.length })}</span></div>
  <div class="row" bind:this={row}>
    {#each keys as k (k)}
      <div
        class="bub"
        class:dragging={dragging === k}
        style:translate={dragging === k ? `${dragDx}px 0` : null}
        data-k={k}
        role="presentation"
        onpointerdown={(e) => grab(e, k)}
        animate:flip={{ duration: dragging === k ? 0 : ms(180) }}
      >
        {#if k === "start"}
          {@render start()}<span class="dim">{t("app.widgets.start")}</span>
        {:else if k === "tray"}
          {#if at("tray").length}{@render chips(at("tray"))}{:else}<span class="dim">{t("app.widgets.tray")}</span>{/if}
        {:else if k === "main"}
          {#if !cfg.splitStart}{@render start()}{/if}
          {#each APPS as c (c)}<span class="tile" style:background="linear-gradient(135deg, {c})"></span>{/each}
          <span class="dim">{t("app.widgets.apps")}</span>
          {#if at("dock").length}<i class="sep"></i>{@render chips(at("dock"))}{/if}
          {#if !cfg.splitTray && at("tray").length}<i class="sep"></i>{@render chips(at("tray"))}{/if}
        {:else}
          {@render chips(inCard(k))}
        {/if}
      </div>
    {/each}
  </div>
</div>

<style>
  /* One level of boxes: a strip like the screen's edge, the bubbles as glass pills on it. */
  .map {
    margin-bottom: 18px;
  }
  .lbl {
    display: flex;
    justify-content: space-between;
    gap: 12px;
    margin: 0 2px 8px;
    font-size: 11.5px;
    color: var(--text-3);
  }
  /* One line, like the dock: scrolls sideways when it doesn't fit ("safe": no clipped start). */
  .row {
    position: relative;
    display: flex;
    justify-content: safe center;
    align-items: center;
    gap: 8px;
    overflow-x: auto;
    padding: 14px 10px;
    border-radius: 14px;
    border: 1px solid rgb(255 255 255 / 0.06);
    background: linear-gradient(180deg, rgb(255 255 255 / 0.025), rgb(255 255 255 / 0.045));
  }
  .row::-webkit-scrollbar {
    height: 8px;
  }
  .bub {
    flex: none;
    display: flex;
    align-items: center;
    gap: 2px;
    height: 34px;
    padding: 0 5px;
    border-radius: 13px;
    background: rgb(255 255 255 / 0.075);
    box-shadow:
      inset 0 1px 0 rgb(255 255 255 / 0.1),
      0 2px 8px rgb(0 0 0 / 0.25);
    cursor: grab;
    touch-action: none;
    transition:
      box-shadow 0.15s ease-out,
      scale 0.15s ease-out,
      translate 0.18s ease-out;
  }
  .bub.dragging {
    transition:
      box-shadow 0.15s ease-out,
      scale 0.15s ease-out;
    position: relative;
    z-index: 1;
    scale: 1.06;
    cursor: grabbing;
    box-shadow:
      inset 0 1px 0 rgb(255 255 255 / 0.1),
      inset 0 0 0 1px color-mix(in srgb, var(--accent) 70%, transparent),
      0 8px 20px rgb(0 0 0 / 0.45);
  }
  .tile {
    width: 18px;
    height: 18px;
    flex: none;
    margin: 0 2px;
    border-radius: 6px;
  }
  .tile.start {
    background: color-mix(in srgb, var(--accent) 70%, #fff 10%);
  }
  .dim {
    padding: 0 6px 0 4px;
    font-size: 12px;
    color: var(--text-3);
  }
  .sep {
    width: 1px;
    height: 16px;
    margin: 0 4px;
    background: rgb(255 255 255 / 0.14);
  }
  .chip {
    display: flex;
    align-items: center;
    gap: 6px;
    height: 26px;
    padding: 0 8px;
    border: 0;
    border-radius: 9px;
    background: none;
    color: var(--text);
    font: inherit;
    font-size: 12px;
    cursor: pointer;
    transition: background 0.15s ease-out;
  }
  .chip:hover {
    background: rgb(255 255 255 / 0.08);
  }
  .chip.on {
    background: color-mix(in srgb, var(--accent) 24%, transparent);
  }
  .chip:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 1px;
  }
  .ic {
    display: grid;
    width: 14px;
    height: 14px;
    color: var(--accent);
  }
  .chip.on .ic {
    color: var(--text);
  }
  .ic :global(svg) {
    width: 100%;
    height: 100%;
  }
</style>
