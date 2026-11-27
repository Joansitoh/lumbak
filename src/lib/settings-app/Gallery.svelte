<script lang="ts">
  import { fade, scale } from "svelte/transition";
  import { cubicOut } from "svelte/easing";
  import { t } from "$lib/i18n.svelte";
  import { Button } from "$lib/ui";
  import { WIDGET_TYPES } from "$lib/widgets";
  import Icon from "./Icon.svelte";
  import { ms } from "./state.svelte";

  let { onadd, onclose }: { onadd: (type: string) => void; onclose: () => void } = $props();

  let panel: HTMLElement;
  $effect(() => panel.querySelector<HTMLElement>(".item button, .close")?.focus());
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && onclose()} />

<div class="backdrop" transition:fade={{ duration: ms(180) }} onclick={onclose} role="presentation"></div>
<div
  class="sheet"
  role="dialog"
  aria-modal="true"
  aria-labelledby="gallery-title"
  bind:this={panel}
  transition:scale={{ duration: ms(220), start: 0.96, opacity: 0, easing: cubicOut }}
>
  <header>
    <div>
      <h2 id="gallery-title">{t("app.widgets.galleryTitle")}</h2>
      <p>{t("app.widgets.gallerySub")}</p>
    </div>
    <button class="close" aria-label={t("app.widgets.close")} onclick={onclose}><Icon name="close" /></button>
  </header>

  <div class="grid">
    {#each WIDGET_TYPES as def (def.type)}
      <div class="item">
        <span class="icon">{@html def.icon}</span>
        <b>{t(def.nameKey)}</b>
        <small>{t(def.descKey)}</small>
        <Button variant="accent" onclick={() => onadd(def.type)}><Icon name="plus" size={14} stroke={2.2} />{t("app.widgets.addOne")}</Button>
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
    inset: 0;
    display: flex;
    flex-direction: column;
    width: min(600px, 100% - 48px);
    height: fit-content;
    max-height: calc(100% - 80px);
    margin: auto;
    border-radius: 16px;
    background: #24252b;
    border: 1px solid rgb(255 255 255 / 0.1);
    box-shadow: 0 24px 64px rgb(0 0 0 / 0.5);
    overflow: hidden;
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
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(160px, 1fr));
    gap: 10px;
    padding: 6px 20px 20px;
    overflow-y: auto;
  }
  .item {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 4px;
    padding: 14px;
    border-radius: 12px;
    background: rgb(255 255 255 / 0.04);
    border: 1px solid var(--line);
    transition:
      border-color 0.15s ease-out,
      background 0.15s ease-out,
      translate 0.2s ease-out;
  }
  .item:hover {
    background: rgb(255 255 255 / 0.07);
    border-color: color-mix(in srgb, var(--accent) 50%, transparent);
    translate: 0 -2px;
  }
  .icon {
    display: grid;
    place-items: center;
    width: 38px;
    height: 38px;
    margin-bottom: 6px;
    border-radius: 10px;
    background: color-mix(in srgb, var(--accent) 18%, transparent);
    color: var(--accent);
  }
  .icon :global(svg) {
    width: 22px;
    height: 22px;
  }
  small {
    flex: 1;
    margin-bottom: 10px;
    font-size: 12px;
    line-height: 1.35;
    color: var(--text-2);
  }
  .none {
    grid-column: 1 / -1;
    margin: 20px 0;
    text-align: center;
    color: var(--text-2);
  }
</style>
