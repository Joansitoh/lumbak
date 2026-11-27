<script lang="ts">
  // "Add widget" view: it replaces the list while choosing. Each card shows the widget live, the
  // way it will look on the dock; picking one adds it and goes back.
  import { fly } from "svelte/transition";
  import { cubicOut } from "svelte/easing";
  import { t } from "$lib/i18n.svelte";
  import { Button } from "$lib/ui";
  import { WIDGET_TYPES } from "$lib/widgets";
  import Icon from "./Icon.svelte";
  import { ms } from "./state.svelte";

  let { onadd, onclose }: { onadd: (type: string) => void; onclose: () => void } = $props();

  const PREVIEW_ICON = 32;
  // One set of default options per type, for the previews.
  const samples = WIDGET_TYPES.map((def) => ({ def, opts: def.defaults() }));
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && onclose()} />

<div class="view" in:fly={{ x: 24, duration: ms(220), easing: cubicOut }}>
  <div class="bar">
    <Button variant="ghost" onclick={onclose}>
      <span class="back"><Icon name="chevron" size={14} stroke={2.2} /></span>{t("app.widgets.back")}
    </Button>
    <span>{t("app.widgets.gallerySub")}</span>
  </div>

  <div class="grid">
    {#each samples as { def, opts } (def.type)}
      <div class="item">
        <div class="stage" inert>
          <div class="pill" style:--i="{PREVIEW_ICON}px">
            <svelte:boundary>
              <def.View {opts} iconSize={PREVIEW_ICON} barHeight={PREVIEW_ICON + 14} top={false} preview />
              {#snippet failed()}<span class="icon">{@html def.icon}</span>{/snippet}
            </svelte:boundary>
          </div>
        </div>
        <div class="info">
          <span class="icon">{@html def.icon}</span>
          <b>{t(def.nameKey)}</b>
          <small>{t(def.descKey)}</small>
        </div>
        <!-- Covers the card: all of it adds the widget. -->
        <button class="add" aria-label="{t('app.widgets.addOne')}: {t(def.nameKey)}" onclick={() => onadd(def.type)}>
          <span><Icon name="plus" size={14} stroke={2.4} />{t("app.widgets.addOne")}</span>
        </button>
      </div>
    {:else}
      <p class="none">{t("app.widgets.none")}</p>
    {/each}
  </div>
</div>

<style>
  .bar {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 6px 14px;
    margin-bottom: 14px;
    font-size: 12.5px;
    color: var(--text-2);
  }
  .back {
    display: grid;
    rotate: 90deg;
  }
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(220px, 1fr));
    gap: 12px;
  }
  .item {
    position: relative;
    display: flex;
    flex-direction: column;
    overflow: hidden;
    border-radius: 14px;
    background: var(--surface);
    border: 1px solid var(--line);
    transition:
      border-color 0.15s ease-out,
      translate 0.2s ease-out,
      box-shadow 0.2s ease-out;
  }
  .item:hover,
  .item:focus-within {
    border-color: color-mix(in srgb, var(--accent) 70%, transparent);
    box-shadow: 0 10px 28px rgb(0 0 0 / 0.3);
    translate: 0 -2px;
  }
  /* A bit of wallpaper behind the glass pill. */
  .stage {
    display: grid;
    place-items: center;
    height: 96px;
    padding: 0 12px;
    overflow: hidden;
    background:
      radial-gradient(circle at 20% 10%, color-mix(in srgb, var(--accent) 45%, transparent), transparent 60%),
      radial-gradient(circle at 85% 100%, rgb(138 92 255 / 0.35), transparent 60%),
      #17181d;
  }
  .pill {
    --fg: #fff;
    display: flex;
    align-items: center;
    max-width: 100%;
    height: 48px;
    padding: 0 12px;
    overflow: hidden;
    border-radius: 18px;
    background: rgb(20 22 28 / 0.55);
    box-shadow:
      inset 0 1px 0 rgb(255 255 255 / 0.18),
      inset 0 0 0 1px rgb(255 255 255 / 0.1),
      0 8px 20px rgb(0 0 0 / 0.35);
    color: #fff;
    white-space: nowrap;
    pointer-events: none;
  }
  .info {
    display: grid;
    grid-template-columns: auto 1fr;
    align-items: center;
    gap: 4px 8px;
    padding: 12px 14px 14px;
  }
  .icon {
    display: grid;
    place-items: center;
    width: 18px;
    height: 18px;
    color: var(--accent);
  }
  .icon :global(svg) {
    width: 100%;
    height: 100%;
  }
  small {
    grid-column: 1 / -1;
    font-size: 12px;
    line-height: 1.35;
    color: var(--text-2);
  }
  .add {
    position: absolute;
    inset: 0;
    display: flex;
    justify-content: flex-end;
    align-items: flex-start;
    padding: 8px;
    border: 0;
    border-radius: 14px;
    background: none;
    color: #fff;
    font: inherit;
    font-size: 12px;
    font-weight: 600;
    cursor: pointer;
  }
  .add span {
    display: flex;
    align-items: center;
    gap: 5px;
    padding: 5px 11px 5px 9px;
    border-radius: 99px;
    background: var(--accent);
    opacity: 0;
    translate: 0 -4px;
    transition:
      opacity 0.15s ease-out,
      translate 0.15s ease-out;
  }
  .add:hover span,
  .add:focus-visible span {
    opacity: 1;
    translate: 0 0;
  }
  .add:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: -2px;
  }
  .none {
    grid-column: 1 / -1;
    margin: 20px 0;
    text-align: center;
    color: var(--text-2);
  }
</style>
