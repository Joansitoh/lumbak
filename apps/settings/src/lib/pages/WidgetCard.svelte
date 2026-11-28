<script lang="ts">
  // A widget in the list: drag handle, name, live preview; clicking it opens its editor.
  import { t } from "$lib/i18n.svelte";
  import { widgetDef } from "$lib/widgets";
  import type { WidgetInstance } from "$lib/widgets/types";
  import Fit from "./Fit.svelte";
  import Icon from "./Icon.svelte";

  let {
    w,
    dragging,
    dy = 0,
    onopen,
    ongrab,
    onkeymove,
  }: {
    w: WidgetInstance;
    dragging: boolean;
    /** Follows the pointer while dragged (px). */
    dy?: number;
    onopen: () => void;
    ongrab: (e: PointerEvent) => void;
    onkeymove: (delta: number) => void;
  } = $props();

  const def = $derived(widgetDef(w.type));
  const PREVIEW_ICON = 26;
</script>

{#if def}
  <div class="card" class:dragging style:translate="0 {dy}px">
    <div class="head">
      <button
        class="grip"
        aria-label={t("app.widgets.reorder")}
        title={t("app.widgets.reorder")}
        onpointerdown={ongrab}
        onkeydown={(e) => {
          if (e.key === "ArrowUp" || e.key === "ArrowDown") {
            e.preventDefault();
            onkeymove(e.key === "ArrowUp" ? -1 : 1);
          }
        }}
      >
        <Icon name="grip" />
      </button>

      <button class="title" onclick={onopen}>
        <span class="icon">{@html def.icon}</span>
        <span class="text">
          <b>{t(def.nameKey)}</b>
          <small>{t(def.descKey)}</small>
        </span>
      </button>

      <!-- Live preview on a glass-like pill, the way the dock would show it. -->
      <div class="preview" style:--i="{PREVIEW_ICON}px">
        <Fit>
          <svelte:boundary>
            <def.View opts={w.opts} iconSize={PREVIEW_ICON} barHeight={PREVIEW_ICON + 12} top={false} preview />
            {#snippet failed()}
              <span class="icon">{@html def.icon}</span>
            {/snippet}
          </svelte:boundary>
        </Fit>
      </div>

      <button class="chev" aria-label={t(def.nameKey)} onclick={onopen}><span class="go"><Icon name="chevron" /></span></button>
    </div>

  </div>
{/if}

<style>
  /* A row of a section box (Widgets.svelte draws the frame). */
  .card {
    border-radius: 13px;
    transition:
      background 0.2s ease-out,
      box-shadow 0.2s ease-out,
      scale 0.2s ease-out,
      translate 0.2s ease-out;
  }
  .card.dragging {
    position: relative;
    z-index: 2;
    scale: 1.02;
    cursor: grabbing;
    transition:
      background 0.2s ease-out,
      box-shadow 0.2s ease-out,
      scale 0.2s ease-out;
    background: #26272d;
    box-shadow:
      inset 0 0 0 1px color-mix(in srgb, var(--accent) 60%, transparent),
      0 12px 32px rgb(0 0 0 / 0.45);
  }
  .head {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 6px 10px 6px 6px;
  }
  .grip {
    display: grid;
    place-items: center;
    width: 24px;
    height: 36px;
    flex: none;
    padding: 0;
    border: 0;
    border-radius: 6px;
    background: none;
    color: var(--text-3);
    cursor: grab;
    touch-action: none;
    transition:
      color 0.15s ease-out,
      background 0.15s ease-out;
  }
  .grip:hover {
    color: var(--text);
    background: rgb(255 255 255 / 0.06);
  }
  .dragging .grip {
    cursor: grabbing;
  }
  .preview {
    --fg: #fff;
    display: flex;
    align-items: center;
    flex: none;
    max-width: 46%;
    height: 40px;
    padding: 0 10px;
    overflow: hidden;
    border-radius: 16px;
    background:
      linear-gradient(135deg, rgb(255 255 255 / 0.14), rgb(255 255 255 / 0.04)),
      radial-gradient(circle at 15% 0%, color-mix(in srgb, var(--accent) 35%, transparent), transparent 70%);
    box-shadow:
      inset 0 1px 0 rgb(255 255 255 / 0.18),
      inset 0 0 0 1px rgb(255 255 255 / 0.08);
    color: #fff;
    white-space: nowrap;
    pointer-events: none;
  }
  .title {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 6px 8px;
    border: 0;
    border-radius: 10px;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
    transition: background 0.15s ease-out;
  }
  .title:hover {
    background: rgb(255 255 255 / 0.05);
  }
  .title:focus-visible,
  .chev:focus-visible,
  .grip:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 1px;
  }
  .icon {
    display: grid;
    place-items: center;
    width: 30px;
    height: 30px;
    flex: none;
    border-radius: 9px;
    background: color-mix(in srgb, var(--accent) 16%, transparent);
    color: var(--accent);
  }
  .icon :global(svg) {
    width: 17px;
    height: 17px;
  }
  .text {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }
  .text b {
    font-weight: 600;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .text small {
    overflow: hidden;
    font-size: 12px;
    color: var(--text-2);
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .chev {
    display: grid;
    place-items: center;
    width: 28px;
    height: 28px;
    flex: none;
    padding: 0;
    border: 0;
    border-radius: 8px;
    background: none;
    color: var(--text-2);
    cursor: pointer;
    transition:
      rotate 0.22s ease-out,
      background 0.15s ease-out;
  }
  .chev:hover {
    background: rgb(255 255 255 / 0.06);
  }
  .go {
    display: grid;
    rotate: -90deg;
  }
</style>
