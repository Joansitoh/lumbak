<script lang="ts">
  import { tick } from "svelte";
  import { flip } from "svelte/animate";
  import { fade, fly, slide } from "svelte/transition";
  import { t } from "$lib/i18n.svelte";
  import { Button } from "$lib/ui";
  import { newWidget, widgetDef } from "$lib/widgets";
  import type { WidgetInstance } from "$lib/widgets/types";
  import Gallery from "./Gallery.svelte";
  import Icon from "./Icon.svelte";
  import WidgetCard from "./WidgetCard.svelte";
  import { cfg, focus, ms } from "./state.svelte";

  let open = $state<string | null>(null);
  let gallery = $state(false);
  let dragId = $state<string | null>(null);
  let removed = $state<{ w: WidgetInstance; at: number } | null>(null);
  let undoTimer: ReturnType<typeof setTimeout>;
  let list = $state<HTMLElement>();

  // "Configure widget…" from the dock: open that card and bring it into view.
  $effect(() => {
    const id = focus.widget;
    if (!id) return;
    focus.widget = null;
    open = id;
    tick().then(() => cardOf(id)?.scrollIntoView({ behavior: "smooth", block: "start" }));
  });

  const indexOf = (id: string) => cfg.widgets.findIndex((w) => w.id === id);
  const cardOf = (id: string) => list?.querySelector<HTMLElement>(`[data-id="${id}"]`);

  function add(type: string) {
    const w = newWidget(type);
    cfg.widgets.push(w);
    open = w.id;
    gallery = false;
  }

  function remove(id: string) {
    const at = indexOf(id);
    const [w] = cfg.widgets.splice(at, 1);
    removed = { w: $state.snapshot(w), at };
    clearTimeout(undoTimer);
    undoTimer = setTimeout(() => (removed = null), 6000);
  }

  function undo() {
    if (!removed) return;
    cfg.widgets.splice(Math.min(removed.at, cfg.widgets.length), 0, removed.w);
    removed = null;
  }

  function move(id: string, delta: number) {
    const from = indexOf(id);
    const to = from + delta;
    if (to < 0 || to >= cfg.widgets.length) return;
    const [w] = cfg.widgets.splice(from, 1);
    cfg.widgets.splice(to, 0, w);
  }

  // Keyboard reorder: the moved card's DOM node is re-inserted, so give its handle focus back.
  async function keyMove(id: string, delta: number) {
    move(id, delta);
    await tick();
    cardOf(id)?.querySelector("button")?.focus();
  }

  // Pointer reorder: swap with a neighbour once the pointer passes its middle. Neighbours are
  // mid-flip right after a swap, which keeps this from bouncing back.
  // Listens on window, not the handle: a swap re-inserts the card's DOM node, which drops pointer
  // capture, so the handle stopped getting moves and the pointerup (drag stuck "selected").
  function grab(e: PointerEvent, id: string) {
    if (e.button !== 0 || dragId) return;
    e.preventDefault(); // no text selection while dragging
    dragId = id;
    const mid = (i: number) => {
      const r = cardOf(cfg.widgets[i].id)!.getBoundingClientRect();
      return r.top + r.height / 2;
    };
    const onmove = (ev: PointerEvent) => {
      const i = indexOf(id);
      if (i > 0 && ev.clientY < mid(i - 1)) move(id, -1);
      else if (i < cfg.widgets.length - 1 && ev.clientY > mid(i + 1)) move(id, 1);
    };
    const end = () => {
      dragId = null;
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

{#if gallery}
  <Gallery onadd={add} onclose={() => (gallery = false)} />
{:else if cfg.widgets.length}
  <!-- Slides back in from the side the "add" view left through. -->
  <div in:fly={{ x: -24, duration: ms(220) }}>
  <div class="toolbar">
    <span>{t("app.widgets.reorder")}</span>
    <Button variant="accent" onclick={() => (gallery = true)}><Icon name="plus" size={14} stroke={2.2} />{t("app.widgets.add")}</Button>
  </div>
  <div class="list" bind:this={list}>
    {#each cfg.widgets as w (w.id)}
      <div data-id={w.id} animate:flip={{ duration: ms(200) }} transition:slide={{ duration: ms(200) }}>
        <WidgetCard
          {w}
          open={open === w.id}
          dragging={dragId === w.id}
          ontoggle={() => (open = open === w.id ? null : w.id)}
          onremove={() => remove(w.id)}
          ongrab={(e) => grab(e, w.id)}
          onkeymove={(d) => keyMove(w.id, d)}
        />
      </div>
    {/each}
  </div>
  </div>
{:else}
  <div class="empty" in:fade={{ duration: ms(200) }}>
    <div class="art">
      <Icon name="widgets" size={40} stroke={1.5} />
    </div>
    <h2>{t("app.widgets.emptyTitle")}</h2>
    <p>{t("app.widgets.emptyText")}</p>
    <Button variant="accent" onclick={() => (gallery = true)}><Icon name="plus" size={14} stroke={2.2} />{t("app.widgets.add")}</Button>
  </div>
{/if}

{#if removed}
  {@const def = widgetDef(removed.w.type)}
  <div class="toast" role="status" transition:fly={{ y: 16, duration: ms(200) }}>
    <span>{t("app.widgets.removed", { name: def ? t(def.nameKey) : removed.w.type })}</span>
    <button onclick={undo}>{t("app.widgets.undo")}</button>
  </div>
{/if}


<style>
  .toolbar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    margin-bottom: 12px;
    font-size: 12px;
    color: var(--text-3);
  }
  .list {
    display: flex;
    flex-direction: column;
  }
  /* Spacing as padding, so the slide transition collapses it too. */
  .list > div {
    padding-bottom: 10px;
  }
  .empty {
    display: flex;
    flex-direction: column;
    align-items: center;
    padding: 48px 24px;
    border-radius: 16px;
    border: 1px dashed rgb(255 255 255 / 0.14);
    text-align: center;
  }
  .art {
    display: grid;
    place-items: center;
    width: 84px;
    height: 84px;
    margin-bottom: 16px;
    border-radius: 24px;
    background:
      linear-gradient(135deg, rgb(255 255 255 / 0.14), rgb(255 255 255 / 0.03)),
      radial-gradient(circle at 30% 20%, color-mix(in srgb, var(--accent) 55%, transparent), transparent 70%);
    box-shadow:
      inset 0 1px 0 rgb(255 255 255 / 0.2),
      0 10px 30px color-mix(in srgb, var(--accent) 25%, transparent);
    color: #fff;
  }
  .empty h2 {
    margin: 0 0 4px;
    font: 600 16px/1.3 var(--display);
  }
  .empty p {
    max-width: 320px;
    margin: 0 0 18px;
    color: var(--text-2);
  }
  .toast {
    position: fixed;
    z-index: 5;
    bottom: 20px;
    left: calc(50% + var(--nav-w) / 2);
    translate: -50% 0;
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 8px 8px 8px 16px;
    border-radius: 12px;
    background: #2e2f36;
    border: 1px solid rgb(255 255 255 / 0.1);
    box-shadow: 0 10px 30px rgb(0 0 0 / 0.45);
    white-space: nowrap;
  }
  .toast button {
    padding: 5px 12px;
    border: 0;
    border-radius: 8px;
    background: none;
    color: var(--accent);
    font: inherit;
    font-weight: 600;
    cursor: pointer;
  }
  .toast button:hover {
    background: rgb(255 255 255 / 0.08);
  }
  .toast button:focus-visible {
    outline: 2px solid var(--accent);
  }
</style>
