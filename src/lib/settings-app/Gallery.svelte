<script lang="ts">
  import { fade, fly } from "svelte/transition";
  import { cubicOut } from "svelte/easing";
  import { t } from "$lib/i18n.svelte";
  import { WIDGET_TYPES } from "$lib/widgets";
  import Icon from "./Icon.svelte";
  import { ms } from "./state.svelte";

  let { onadd, onclose }: { onadd: (type: string) => void; onclose: () => void } = $props();

  const PREVIEW_ICON = 30;
  // One set of default options per type, for the previews.
  const samples = WIDGET_TYPES.map((def) => ({ def, opts: def.defaults() }));

  let panel: HTMLElement;
  $effect(() => panel.querySelector<HTMLElement>(".add, .close")?.focus());
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && onclose()} />

<div class="backdrop" transition:fade={{ duration: ms(180) }} onclick={onclose} role="presentation"></div>
<div
  class="sheet"
  role="dialog"
  aria-modal="true"
  aria-labelledby="gallery-title"
  bind:this={panel}
  transition:fly={{ x: 460, duration: ms(260), opacity: 1, easing: cubicOut }}
>
  <header>
    <div>
      <h2 id="gallery-title">{t("app.widgets.galleryTitle")}</h2>
      <p>{t("app.widgets.gallerySub")}</p>
    </div>
    <button class="close" aria-label={t("app.widgets.close")} onclick={onclose}><Icon name="close" /></button>
  </header>

  <div class="list">
    {#each samples as { def, opts } (def.type)}
      <div class="item">
        <div class="info">
          <span class="icon">{@html def.icon}</span>
          <span class="text">
            <b>{t(def.nameKey)}</b>
            <small>{t(def.descKey)}</small>
          </span>
          <span class="plus"><Icon name="plus" size={16} stroke={2.2} /></span>
        </div>
        <!-- What lands on the dock, live. -->
        <div class="preview" style:--i="{PREVIEW_ICON}px" inert>
          <svelte:boundary>
            <def.View {opts} iconSize={PREVIEW_ICON} barHeight={PREVIEW_ICON + 12} top={false} preview />
            {#snippet failed()}<span class="icon">{@html def.icon}</span>{/snippet}
          </svelte:boundary>
        </div>
        <!-- Covers the row: the whole of it adds the widget. -->
        <button class="add" aria-label="{t("app.widgets.addOne")}: {t(def.nameKey)}" onclick={() => onadd(def.type)}></button>
      </div>
    {:else}
      <p class="none">{t("app.widgets.none")}</p>
    {/each}
  </div>
</div>

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    z-index: 10;
    background: rgb(8 9 12 / 0.6);
    backdrop-filter: blur(3px);
  }
  .sheet {
    position: fixed;
    z-index: 11;
    top: 0;
    right: 0;
    bottom: 0;
    display: flex;
    flex-direction: column;
    width: min(420px, 100% - 48px);
    background: #24252b;
    border-left: 1px solid rgb(255 255 255 / 0.1);
    box-shadow: -24px 0 64px rgb(0 0 0 / 0.4);
  }
  header {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 16px;
    padding: 18px 18px 12px 20px;
  }
  h2 {
    margin: 0;
    font: 600 17px/1.3 var(--display);
  }
  header p {
    margin: 2px 0 0;
    font-size: 12.5px;
    color: var(--text-2);
  }
  .close {
    display: grid;
    place-items: center;
    width: 30px;
    height: 30px;
    flex: none;
    padding: 0;
    border: 0;
    border-radius: 8px;
    background: rgb(255 255 255 / 0.06);
    color: inherit;
    cursor: pointer;
    transition: background 0.15s ease-out;
  }
  .close:hover {
    background: rgb(255 255 255 / 0.12);
  }
  .close:focus-visible {
    outline: 2px solid var(--accent);
  }
  .list {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 6px 20px 20px;
    overflow-y: auto;
  }
  .item {
    position: relative;
    flex: none;
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 12px;
    border-radius: 12px;
    background: rgb(255 255 255 / 0.04);
    border: 1px solid var(--line);
    transition:
      border-color 0.15s ease-out,
      background 0.15s ease-out;
  }
  .item:hover,
  .item:focus-within {
    background: rgb(255 255 255 / 0.07);
    border-color: color-mix(in srgb, var(--accent) 60%, transparent);
  }
  .info {
    display: flex;
    align-items: center;
    gap: 12px;
  }
  .icon {
    display: grid;
    place-items: center;
    width: 36px;
    height: 36px;
    flex: none;
    border-radius: 10px;
    background: color-mix(in srgb, var(--accent) 18%, transparent);
    color: var(--accent);
  }
  .icon :global(svg) {
    width: 20px;
    height: 20px;
  }
  .text {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }
  small {
    font-size: 12px;
    line-height: 1.35;
    color: var(--text-2);
  }
  .plus {
    display: grid;
    place-items: center;
    width: 28px;
    height: 28px;
    flex: none;
    border-radius: 50%;
    background: rgb(255 255 255 / 0.07);
    transition: background 0.15s ease-out;
  }
  .item:hover .plus {
    background: var(--accent);
    color: #fff;
  }
  .preview {
    --fg: #fff;
    display: flex;
    justify-content: center;
    align-items: center;
    height: 50px;
    padding: 0 12px;
    overflow: hidden;
    border-radius: 12px;
    background:
      radial-gradient(circle at 15% 0%, color-mix(in srgb, var(--accent) 30%, transparent), transparent 70%),
      rgb(0 0 0 / 0.25);
    color: #fff;
    white-space: nowrap;
    pointer-events: none;
  }
  .add {
    position: absolute;
    inset: 0;
    border: 0;
    border-radius: 12px;
    background: none;
    cursor: pointer;
  }
  .add:focus-visible {
    outline: 2px solid var(--accent);
  }
  .none {
    margin: 20px 0;
    text-align: center;
    color: var(--text-2);
  }
</style>
