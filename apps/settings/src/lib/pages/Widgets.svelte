<script lang="ts">
  // The user's widgets, grouped the way the dock shows them: a map of the bubbles (drag to
  // reorder), then bubbles (one box per card, in dock order), inside the dock, and in the tray.
  // Windows' tray icons taken out onto the bar are listed (and moved) with them; their editor is
  // the Tray page's (TrayIconEditor), the one home of their options.
  import { flushSync, tick } from "svelte";
  import { flip } from "svelte/animate";
  import { fade, fly, slide } from "svelte/transition";
  import { t } from "$lib/i18n.svelte";
  import { Button } from "$lib/components";
  import { bubbleKeys, cardKey, joinCard, leaveCard, moveBubble, newWidget, widgetDef } from "$lib/widgets";
  import { iconOf, putBack } from "$lib/settings";
  import type { Place, WidgetInstance } from "$lib/widgets/types";
  import DockMap from "./DockMap.svelte";
  import Gallery from "./Gallery.svelte";
  import Icon from "./Icon.svelte";
  import Search, { fold } from "./Search.svelte";
  import TrayIconEditor, { TRAY_ICON_DEFS } from "./TrayIconEditor.svelte";
  import WidgetCard from "./WidgetCard.svelte";
  import WidgetEditor from "./WidgetEditor.svelte";
  import { cfg, closeView, focus, ms, nav, navigate, replaceView } from "./state.svelte";

  const SEARCH_FROM = 6; // the search box shows up from this many widgets

  /** The widget whose editor is showing (a view of its own, like "Add widget"). */
  const edit = $derived(nav.view?.startsWith("widget:") ? nav.view.slice(7) : null);
  const editing = $derived(cfg.widgets.find((w) => w.id === edit));
  // A tray icon taken out: its editor is the Tray page's (put back in the tray, it leaves this list).
  const editingIcon = $derived(editing && TRAY_ICON_DEFS.find((ic) => ic.k === iconOf(editing.type)));
  const gallery = $derived(nav.view === "gallery");
  let dragId = $state<string | null>(null);
  let dragDy = $state(0); // the dragged row follows the pointer by this much
  /** Drop target: another card ("card:<key>"), "place:<place>" or "own" (a bubble of its own).
   *  Null: reordering where it is. */
  let drop = $state<string | null>(null);
  const dragged = $derived(dragId ? cfg.widgets.find((w) => w.id === dragId) : undefined);
  const homeOf = (w: WidgetInstance) => (w.place === "bubble" ? `card:${cardKey(w)}` : `place:${w.place}`);
  let removed = $state<{ w: WidgetInstance; at: number } | null>(null);
  let undoTimer: ReturnType<typeof setTimeout>;
  let list = $state<HTMLElement>();
  let query = $state("");

  // "Configure widget…" from the dock: open that widget's editor.
  $effect(() => {
    const id = focus.widget;
    if (!id) return;
    focus.widget = null;
    show(id);
  });

  const indexOf = (id: string) => cfg.widgets.findIndex((w) => w.id === id);
  const cardOf = (id: string) => list?.querySelector<HTMLElement>(`[data-id="${id}"]`);
  const matches = (w: WidgetInstance) => {
    const def = widgetDef(w.type);
    return !query.trim() || fold(def ? `${t(def.nameKey)} ${t(def.descKey)}` : w.type).includes(fold(query.trim()));
  };
  const at = (p: Place) => cfg.widgets.filter((w) => w.place === p);
  const inCard = (k: string) => cfg.widgets.filter((w) => w.place === "bubble" && cardKey(w) === k);
  /** The widgets `w` is reordered among: its card, or its row (dock / tray). */
  const peers = (w: WidgetInstance) => (w.place === "bubble" ? inCard(cardKey(w)) : at(w.place));

  /** It could get a bubble of its own: it's in the dock / tray, or shares its card. */
  const canOwn = $derived(!!dragged && (dragged.place !== "bubble" || inCard(cardKey(dragged)).length > 1));
  const keys = $derived(bubbleKeys(cfg));
  const cards = $derived(keys.filter((k) => k.startsWith("w:") || k.startsWith("g:")));

  function show(id: string) {
    navigate(nav.page, `widget:${id}`);
    document.querySelector("main")?.scrollTo({ top: 0 });
  }

  // Back to the list (the button or back), with the row just edited in view.
  const back = closeView;
  let last: string | null = null;
  $effect(() => {
    const id = edit;
    if (id) last = id;
    else if (last) {
      const was = last;
      last = null;
      tick().then(() => cardOf(was)?.scrollIntoView({ block: "nearest" }));
    }
  });

  function add(type: string, place: Place, mate?: WidgetInstance) {
    const w = newWidget(type);
    w.place = place;
    cfg.widgets.push(w);
    if (mate) joinCard(cfg, cfg.widgets[cfg.widgets.length - 1], mate);
    query = "";
    // The editor takes "Add widget"'s place in history: back goes to the list.
    replaceView(`widget:${w.id}`);
    document.querySelector("main")?.scrollTo({ top: 0 });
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

  // Swap with the neighbour among its peers (they need not be next to each other in the list).
  function move(id: string, delta: number) {
    const w = cfg.widgets[indexOf(id)];
    const p = peers(w);
    const other = p[p.indexOf(w) + delta];
    if (!other) return;
    const [i, j] = [indexOf(id), indexOf(other.id)];
    [cfg.widgets[i], cfg.widgets[j]] = [other, w];
  }

  // Keyboard reorder: the moved card's DOM node is re-inserted, so give its handle focus back.
  async function keyMove(id: string, delta: number) {
    move(id, delta);
    await tick();
    cardOf(id)?.querySelector("button")?.focus();
  }

  // Pointer reorder: the row follows the pointer and swaps with a neighbour once its middle
  // passes the neighbour's. Measured with offsetTop (layout, not the flip transforms).
  // Listens on window, not the handle: a swap re-inserts the card's DOM node, which drops pointer
  // capture, so the handle stopped getting moves and the pointerup (drag stuck "selected").
  /** Drop `id` on `target` (see `drop`): join that card, move to the dock / tray, or stand alone.
   *  A tray icon taken out, dropped by the tray, goes back in it (as on the dock: bar/arrange.rs). */
  function dropOn(id: string, target: string) {
    const w = cfg.widgets[indexOf(id)];
    const icon = iconOf(w.type);
    if (target === "place:tray" && icon) {
      putBack(cfg, icon);
    } else if (target.startsWith("card:")) {
      const mate = inCard(target.slice(5))[0];
      if (mate) joinCard(cfg, w, mate);
    } else if (target === "own") {
      if (w.place === "bubble") leaveCard(cfg, w);
      else Object.assign(w, { place: "bubble", group: undefined });
    } else {
      // Last in its new row, out of any card.
      const [x] = cfg.widgets.splice(indexOf(id), 1);
      delete x.group;
      x.place = target.slice(6) as Place;
      cfg.widgets.push(x);
    }
  }

  function grab(e: PointerEvent, id: string) {
    if (e.button !== 0 || dragId) return;
    e.preventDefault(); // no text selection while dragging
    dragId = id;
    dragDy = 0;
    const el = (x: string) => cardOf(x)!;
    const [y0, top0] = [e.clientY, el(id).offsetTop];
    const mid = (x: string) => el(x).offsetTop + el(x).offsetHeight / 2;
    const home = homeOf(cfg.widgets[indexOf(id)]);
    const onmove = (ev: PointerEvent) => {
      dragDy = ev.clientY - y0 - (el(id).offsetTop - top0);
      // Over another card / section: that's where it goes (no reordering meanwhile).
      const over = document
        .elementsFromPoint(ev.clientX, ev.clientY)
        .find((x) => !el(id).contains(x))
        ?.closest<HTMLElement>("[data-drop]")?.dataset.drop;
      drop = over && over !== home ? over : null;
      if (drop) return;
      const p = peers(cfg.widgets[indexOf(id)]).filter(matches);
      const i = p.findIndex((x) => x.id === id);
      const center = top0 + ev.clientY - y0 + el(id).offsetHeight / 2;
      if (i > 0 && center < mid(p[i - 1].id)) flushSync(() => move(id, -1));
      else if (i < p.length - 1 && center > mid(p[i + 1].id)) flushSync(() => move(id, 1));
      dragDy = ev.clientY - y0 - (el(id).offsetTop - top0);
    };
    const end = () => {
      if (drop) dropOn(id, drop);
      dragId = null;
      dragDy = 0;
      drop = null;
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

{#snippet rows(ws: WidgetInstance[])}
  {#each ws.filter(matches) as w (w.id)}
    <!-- The dragged row doesn't flip: it is already where the pointer is. -->
    <div class="row" data-id={w.id} animate:flip={{ duration: dragId === w.id ? 0 : ms(200) }} transition:slide={{ duration: ms(200) }}>
      <WidgetCard
        {w}
        dragging={dragId === w.id}
        dy={dragId === w.id ? dragDy : 0}
        onopen={() => show(w.id)}
        ongrab={(e) => grab(e, w.id)}
        onkeymove={(d) => keyMove(w.id, d)}
      />
    </div>
  {/each}
{/snippet}

{#if gallery}
  <Gallery onadd={add} onclose={closeView} />
{:else if editingIcon}
  {#key editingIcon.k}
    <TrayIconEditor ic={editingIcon} onback={back} />
  {/key}
{:else if editing}
  {#key editing.id}
    <WidgetEditor
      w={editing}
      onback={back}
      onremove={() => {
        remove(editing.id);
        closeView();
      }}
    />
  {/key}
{:else if cfg.widgets.length}
  <!-- Slides back in from the side the "add" view left through. -->
  <div in:fly|global={{ x: -24, duration: ms(220) }}>
    <div class="toolbar">
      {#if cfg.widgets.length >= SEARCH_FROM}<Search bind:value={query} placeholder={t("app.widgets.searchMine")} />{/if}
      <Button variant="accent" onclick={() => navigate(nav.page, "gallery")}><Icon name="plus" size={14} stroke={2.2} />{t("app.widgets.add")}</Button>
    </div>

    <DockMap active={edit} onpick={show} />

    <div bind:this={list}>
      {#if cards.some((k) => inCard(k).some(matches))}
        <section>
          <h2>{t("app.widgets.sec.bubble")}<span>· {cards.length}</span></h2>
          {#each cards.filter((k) => inCard(k).some(matches)) as k (k)}
              {@const i = keys.indexOf(k)}
              {@const n = cards.indexOf(k)}
              <div class="group" class:target={drop === `card:${k}`} data-drop="card:{k}" animate:flip={{ duration: ms(200) }}>
                <div class="gh">
                  {t("app.widgets.bubbleN", { n: n + 1 })} · {t(i < keys.indexOf("main") ? "app.widgets.leftOf" : "app.widgets.rightOf")}
                  <span class="moves">
                    <button aria-label={t("app.widgets.moveLeft")} title={t("app.widgets.moveLeft")} disabled={i === 0} onclick={() => moveBubble(cfg, k, -1)}>
                      <span class="l"><Icon name="chevron" size={13} stroke={2.2} /></span>
                    </button>
                    <button aria-label={t("app.widgets.moveRight")} title={t("app.widgets.moveRight")} disabled={i === keys.length - 1} onclick={() => moveBubble(cfg, k, 1)}>
                      <span class="r"><Icon name="chevron" size={13} stroke={2.2} /></span>
                    </button>
                  </span>
                </div>
                {@render rows(inCard(k))}
              </div>
          {/each}
          {#if canOwn}
            <p class="hint drop" class:target={drop === "own"} data-drop="own" transition:slide={{ duration: ms(160) }}>{t("app.widgets.sec.own")}</p>
          {/if}
        </section>
      {/if}

      {#if at("beforeStart").some(matches) || (dragged && dragged.place !== "beforeStart")}
        <section>
          <h2>{t("app.widgets.beforeStart")}<span>· {at("beforeStart").length}</span></h2>
          {#if at("beforeStart").length}
            <div class="group" class:target={drop === "place:beforeStart"} data-drop="place:beforeStart">{@render rows(at("beforeStart"))}</div>
          {:else}
            <p class="hint" class:target={drop === "place:beforeStart"} data-drop="place:beforeStart">{t("app.widgets.beforeStartEmpty")}</p>
          {/if}
        </section>
      {/if}

      {#if !query.trim() || at("dock").some(matches)}
        <section>
          <h2>{t("app.widgets.sec.dock")}<span>· {at("dock").length}</span></h2>
          {#if at("dock").length}
            <div class="group" class:target={drop === "place:dock"} data-drop="place:dock">{@render rows(at("dock"))}</div>
          {:else}
            <p class="hint" class:target={drop === "place:dock"} data-drop="place:dock">{t("app.widgets.sec.dockEmpty")}</p>
          {/if}
        </section>
      {/if}

      {#if at("tray").some(matches) || (dragged && dragged.place !== "tray")}
        <section>
          <h2>{t("app.widgets.sec.tray")}<span>· {at("tray").length}</span></h2>
          {#if at("tray").length}
            <div class="group" class:target={drop === "place:tray"} data-drop="place:tray">{@render rows(at("tray"))}</div>
          {:else}
            <p class="hint" class:target={drop === "place:tray"} data-drop="place:tray">{t("app.widgets.sec.trayEmpty")}</p>
          {/if}
        </section>
      {/if}

      {#if !cfg.widgets.some(matches)}
        <p class="hint none">{t("app.widgets.noMatch", { q: query })}</p>
      {/if}
    </div>
  </div>
{:else}
  <div class="empty" in:fade={{ duration: ms(200) }}>
    <div class="art">
      <Icon name="widgets" size={40} stroke={1.5} />
    </div>
    <h2>{t("app.widgets.emptyTitle")}</h2>
    <p>{t("app.widgets.emptyText")}</p>
    <Button variant="accent" onclick={() => navigate(nav.page, "gallery")}><Icon name="plus" size={14} stroke={2.2} />{t("app.widgets.add")}</Button>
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
    justify-content: flex-end;
    gap: 10px;
    margin-bottom: 12px;
  }
  section {
    margin-bottom: 16px;
  }
  section h2 {
    display: flex;
    gap: 6px;
    margin: 0 2px 7px;
    font-size: 11.5px;
    font-weight: 600;
    letter-spacing: 0.03em;
    text-transform: uppercase;
    color: var(--text-2);
  }
  section h2 span {
    font-weight: 500;
    letter-spacing: 0;
    text-transform: none;
    color: var(--text-3);
  }
  .group {
    border-radius: 14px;
    background: var(--surface);
    border: 1px solid var(--line);
    box-shadow: 0 1px 2px rgb(0 0 0 / 0.12);
  }
  /* A drop target under the dragged row. */
  .group,
  .hint {
    transition:
      background-color 0.15s ease-out,
      border-color 0.15s ease-out,
      box-shadow 0.15s ease-out;
  }
  .target {
    border-color: color-mix(in srgb, var(--accent) 70%, transparent);
    background-color: color-mix(in srgb, var(--accent) 10%, transparent);
    box-shadow: 0 0 0 3px color-mix(in srgb, var(--accent) 18%, transparent);
  }
  .drop {
    margin-top: 8px;
    text-align: center;
  }
  .group + .group {
    margin-top: 8px;
  }
  .gh {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 6px 8px 0 14px;
    font-size: 11.5px;
    color: var(--text-3);
  }
  .moves {
    display: flex;
    gap: 2px;
    margin-left: auto;
  }
  .moves button {
    display: grid;
    place-items: center;
    width: 24px;
    height: 22px;
    padding: 0;
    border: 0;
    border-radius: 6px;
    background: none;
    color: var(--text-2);
    cursor: pointer;
  }
  .moves button:hover:not(:disabled) {
    background: rgb(255 255 255 / 0.07);
    color: var(--text);
  }
  .moves button:disabled {
    opacity: 0.3;
    cursor: default;
  }
  .moves button:focus-visible {
    outline: 2px solid var(--accent);
  }
  .l,
  .r {
    display: grid;
    rotate: 90deg;
  }
  .r {
    rotate: -90deg;
  }
  .row + .row {
    border-top: 1px solid var(--line);
  }
  .hint {
    margin: 0;
    padding: 10px 14px;
    border-radius: 12px;
    border: 1px dashed rgb(255 255 255 / 0.12);
    font-size: 12px;
    color: var(--text-3);
  }
  .none {
    text-align: center;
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
