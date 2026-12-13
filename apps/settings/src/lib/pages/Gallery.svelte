<script lang="ts">
  // "Add widget" view: it replaces the list while choosing. A gallery of widget types: each card
  // shows the widget live on sample data (`demo`: nothing of the user's is read), grouped by
  // category under "All", filtered by the chips and the search. A card opens its detail (a modal
  // dialog): the widget and its panel bigger, the whole description, and where to put it, so it
  // lands placed. Nothing here is per widget: a new type in the registry just shows up. Except
  // Windows' tray icons (volume, network, battery, Bluetooth, notifications: `sysIcon`): not widgets to add, they're taken out
  // of the tray from their menu or the Tray page.
  import { tick } from "svelte";
  import { fade, fly } from "svelte/transition";
  import { cubicOut } from "svelte/easing";
  import { t } from "$lib/i18n.svelte";
  import { Button, Select } from "$lib/components";
  import { WIDGET_TYPES as ALL_TYPES, cardKey, cardOf, errorText, loadErrors, widgetDef } from "$lib/widgets";
  import type { Place, WidgetDef, WidgetInstance } from "$lib/widgets/types";
  import Fit from "./Fit.svelte";
  import Icon from "./Icon.svelte";
  import Search, { fold } from "./Search.svelte";
  import WidgetSafe from "./WidgetSafe.svelte";
  import { cfg, ms, trayIcon } from "./state.svelte";

  let { onadd, onclose }: { onadd: (type: string, place: Place, mate?: WidgetInstance) => void; onclose: () => void } = $props();

  const WIDGET_TYPES = ALL_TYPES.filter((d) => !d.sysIcon);
  const CARD_ICON = 32; // previews in the grid
  const BIG_ICON = 34; // in the detail, as big as the widget editor's
  // Categories come from the widgets: the known ones first, then any new one in registry order.
  const KNOWN_CATS = ["time", "media", "system", "ai"];
  const CATS = [...new Set([...KNOWN_CATS, ...WIDGET_TYPES.map((d) => d.category)])];
  // A tint per category for its cards' icon and wallpaper; a new category gets the accent.
  const CAT_TINT: Record<string, string> = { time: "#4ea8ff", media: "#ff5f8f", system: "#38c98a", ai: "#a77bff" };
  const tint = (c: string) => CAT_TINT[c] ?? "var(--accent)";
  // `t` returns the key itself when a string is missing: show the category id then.
  const catName = (c: string) => {
    const k = `app.widgets.cat.${c}`;
    return t(k) === k ? c : t(k);
  };

  // Each type's preview options: its defaults, made once. A type whose defaults throw shows its
  // icon with the error (and can't be added) instead of taking the gallery down.
  const demoOpts: Record<string, any> = {};
  const optsErr: Record<string, string> = {};
  for (const d of WIDGET_TYPES) {
    try {
      demoOpts[d.type] = d.defaults();
    } catch (e) {
      optsErr[d.type] = errorText(e);
      console.error(`widget ${d.type}: defaults failed`, e);
    }
  }

  let query = $state("");
  let cat = $state<string>("all");
  let sel = $state<string | null>(null);
  let place = $state<Place>("bubble");
  let mate = $state("");
  let dlg = $state<HTMLDialogElement>();
  let fromBackdrop = false;

  const used = (d: WidgetDef) => cfg.widgets.filter((w) => w.type === d.type).length;
  const inCat = (d: WidgetDef, c: string) => c === "all" || d.category === c || (c === "unused" && !used(d));
  const q = $derived(fold(query.trim()));
  const shown = $derived(
    WIDGET_TYPES.filter((d) => inCat(d, cat) && fold(`${t(d.nameKey)} ${t(d.descKey)} ${catName(d.category)}`).includes(q)),
  );
  // "All" without a search: a section per category. Otherwise one grid (the category on each card).
  const grouped = $derived(cat === "all" && !q);
  const sections = $derived(
    !shown.length
      ? []
      : grouped
        ? CATS.map((c) => ({ c, defs: shown.filter((d) => d.category === c) })).filter((s) => s.defs.length)
        : [{ c: "", defs: shown }],
  );
  const showCat = $derived(!grouped && (cat === "all" || cat === "unused"));
  const chips = $derived(
    ["all", ...CATS.filter((c) => WIDGET_TYPES.some((d) => d.category === c)), "unused"].map((c) => ({
      c,
      n: WIDGET_TYPES.filter((d) => inCat(d, c)).length,
    })),
  );
  const seldef = $derived(sel ? widgetDef(sel) : undefined);

  // "Together with": the bubble cards already on the dock, by the names inside them.
  const nameOf = (x: WidgetInstance) => t(widgetDef(x.type)?.nameKey ?? x.type);
  const cards = $derived([...new Map(cfg.widgets.filter((x) => x.place === "bubble").map((x) => [cardKey(x), x])).values()]);
  const mateOpts = $derived([
    { value: "", label: t("app.widgets.card.own") },
    ...cards.map((x) => ({ value: x.id, label: cardOf(cfg, x).map(nameOf).join(" + ") })),
  ]);

  async function open(type: string) {
    sel = type;
    [place, mate] = ["bubble", ""];
    await tick();
    if (!dlg || dlg.open) return;
    dlg.showModal();
    // Straight to "Add": Enter adds it as shown, Tab reaches the options. Closing gives the
    // focus back to the card (the dialog's own behaviour).
    dlg.querySelector<HTMLElement>(".go button")?.focus();
  }
  // From the detail: where it chose. From a card's "+": a bubble of its own, like a new widget.
  function add(type: string, p: Place = place, m: string = mate) {
    dlg?.close();
    onadd(type, p, p === "bubble" ? cards.find((x) => x.id === m) : undefined);
  }
  // Escape: the detail and open lists take their own; otherwise back to the list.
  function key(e: KeyboardEvent) {
    if (e.key === "Escape" && !dlg?.open && !document.querySelector("[role=listbox]")) onclose();
  }
</script>

<svelte:window onkeydown={key} />

<!-- A type whose defaults threw: its icon with a warning, the error in the tooltip. -->
{#snippet broken(def: WidgetDef)}
  <span class="broke" title="{t('app.widgets.failed')}: {optsErr[def.type]}">{@html def.icon}<i>!</i></span>
{/snippet}

{#snippet card(def: WidgetDef)}
  {@const n = used(def)}
  {@const opts = demoOpts[def.type]}
  <article class="card" style:--cat={tint(def.category)} in:fade={{ duration: ms(160) }}>
    <!-- The widget as the dock shows it, on sample data, scaled down (not cut) if it's wide. -->
    <div class="stage" inert>
      <div class="pill" style:--i="{CARD_ICON}px">
        {#if opts}
          <Fit>
            <WidgetSafe compact name={def.type} icon={def.icon}>
              <def.View {opts} iconSize={CARD_ICON} barHeight={CARD_ICON + 14} trayIcon={trayIcon()} demo />
            </WidgetSafe>
          </Fit>
        {:else}
          {@render broken(def)}
        {/if}
      </div>
    </div>
    {#if n}
      <span class="badge"><Icon name="check" size={11} stroke={2.6} />{t("app.widgets.inUse")}{n > 1 ? ` ×${n}` : ""}</span>
    {/if}
    <div class="info">
      <span class="icbox">{@html def.icon}</span>
      <!-- The name is the card's button; its ::after covers the whole card. -->
      <h3><button class="open" aria-haspopup="dialog" onclick={() => open(def.type)}>{t(def.nameKey)}</button></h3>
      {#if showCat}<span class="cat">{catName(def.category)}</span>{/if}
    </div>
    <p class="desc">{t(def.descKey)}</p>
    {#if opts}
      <button class="quick" aria-label={t("app.widgets.quickAdd", { name: t(def.nameKey) })} title={t("app.widgets.quickAdd", { name: t(def.nameKey) })} onclick={() => add(def.type, "bubble", "")}>
        <Icon name="plus" size={14} stroke={2.4} />
      </button>
    {/if}
  </article>
{/snippet}

<div class="view" in:fly|global={{ x: 24, duration: ms(220), easing: cubicOut }}>
  <div class="bar">
    <Button variant="ghost" onclick={onclose}>
      <span class="back"><Icon name="chevron" size={14} stroke={2.2} /></span>{t("app.widgets.back")}
    </Button>
    <Search bind:value={query} placeholder={t("app.widgets.search")} />
  </div>

  <!-- Types that failed to load (widgets/index.ts): not addable, said so instead of missing. -->
  {#each Object.entries(loadErrors) as [type, err] (type)}
    <p class="failed" title={err}>⚠ {t("app.widgets.failedType", { name: type })}</p>
  {/each}

  <div class="chips" role="radiogroup">
    {#each chips as { c, n } (c)}
      <button role="radio" aria-checked={cat === c} class:on={cat === c} onclick={() => (cat = c)}>
        {c === "all" || c === "unused" ? t(`app.widgets.cat.${c}`) : catName(c)}<b>{n}</b>
      </button>
    {/each}
  </div>

  {#each sections as s (s.c)}
    <section>
      {#if s.c}
        <h2 style:--cat={tint(s.c)}><i></i>{catName(s.c)}<span>· {s.defs.length}</span></h2>
      {/if}
      <div class="grid">
        {#each s.defs as def (def.type)}
          {@render card(def)}
        {/each}
      </div>
    </section>
  {:else}
    <p class="none">{t("app.widgets.noMatch", { q: query })}</p>
  {/each}
</div>

<!-- The detail: a modal dialog (focus kept inside, Escape and the backdrop close it). Always in the
     page so closing it can give the focus back; its content only while a type is chosen. -->
<!-- svelte-ignore a11y_click_events_have_key_events a11y_no_noninteractive_element_interactions -->
<dialog
  bind:this={dlg}
  class="sheet"
  aria-labelledby="gallery-title"
  onclose={() => (sel = null)}
  oncancel={(e) => document.querySelector("[role=listbox]") && e.preventDefault()}
  onpointerdown={(e) => (fromBackdrop = e.target === dlg)}
  onclick={(e) => fromBackdrop && e.target === dlg && dlg?.close()}
>
  {#if seldef}
    {@const def = seldef}
    {@const n = used(def)}
    {@const opts = demoOpts[def.type]}
    <div class="body" style:--cat={tint(def.category)} in:fly={{ y: 10, duration: ms(200), easing: cubicOut }}>
      <header>
        <span class="icbox big">{@html def.icon}</span>
        <div class="ht">
          <h2 id="gallery-title">{t(def.nameKey)}</h2>
          <p>
            <span class="cat">{catName(def.category)}</span>
            {#if n}<span class="used"><Icon name="check" size={11} stroke={2.6} />{t("app.widgets.inUse")}{n > 1 ? ` ×${n}` : ""}</span>{/if}
          </p>
        </div>
        <button class="x" aria-label={t("app.widgets.close")} title={t("app.widgets.close")} onclick={() => dlg?.close()}>
          <Icon name="close" size={14} stroke={2.2} />
        </button>
      </header>

      <!-- The widget and, if it has one, its panel as the pointer shows it: sample data, not yours. -->
      <div class="stage big" inert>
        {#if opts}
          <figure>
            <div class="pill" style:--i="{BIG_ICON}px">
              <Fit>
                <WidgetSafe compact name={def.type} icon={def.icon}>
                  <def.View {opts} iconSize={BIG_ICON} barHeight={BIG_ICON + 14} trayIcon={trayIcon()} demo />
                </WidgetSafe>
              </Fit>
            </div>
            <figcaption>{t("app.widgets.preview.card")}</figcaption>
          </figure>
          {#if opts.pop !== false}
            <figure>
              <WidgetSafe compact name={def.type} icon={def.icon}>
                <def.View {opts} iconSize={BIG_ICON} barHeight={BIG_ICON + 14} trayIcon={trayIcon()} hoverPreview demo />
              </WidgetSafe>
              <figcaption>{t("app.widgets.preview.hover")}</figcaption>
            </figure>
          {/if}
        {:else}
          <div class="pill" style:--i="{BIG_ICON}px">{@render broken(def)}</div>
        {/if}
      </div>
      <p class="note">{t("app.widgets.demoNote")}</p>

      <p class="desc">{t(def.descKey)}</p>

      <div class="opts">
        <div class="field">
          <span class="lbl">{t("app.widgets.place")}</span>
          <Select
            bind:value={place}
            options={[
              { value: "beforeStart", label: t("app.widgets.beforeStart") },
              { value: "dock", label: t("app.widgets.inDock") },
              { value: "bubble", label: t("app.widgets.bubble") },
              { value: "tray", label: t("app.widgets.inTray") },
            ]}
          />
        </div>
        {#if place === "bubble" && cards.length}
          <div class="field" transition:fly={{ x: -6, duration: ms(160) }}>
            <span class="lbl">{t("app.widgets.card")}</span>
            <Select bind:value={mate} options={mateOpts} />
          </div>
        {/if}
        <div class="go">
          <Button variant="accent" disabled={!opts} onclick={() => add(def.type)}>
            <Icon name="plus" size={14} stroke={2.2} />{t("app.widgets.addNamed", { name: t(def.nameKey) })}
          </Button>
        </div>
        {#if place === "tray"}
          <p class="hint" transition:fade={{ duration: ms(140) }}>{t("app.widgets.inTray.hint")}</p>
        {/if}
      </div>
    </div>
  {/if}
</dialog>

<style>
  .bar {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .back {
    display: grid;
    rotate: 90deg;
  }
  .failed {
    margin: 10px 0 0;
    font-size: 12px;
    color: #e5534b;
  }

  /* ---- Category chips ---- */
  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin: 12px 0 16px;
  }
  .chips button {
    padding: 4px 11px;
    border: 1px solid transparent;
    border-radius: 99px;
    background: rgb(255 255 255 / 0.06);
    color: var(--text-2);
    font: inherit;
    font-size: 12px;
    cursor: pointer;
    transition:
      background 0.15s ease-out,
      color 0.15s ease-out,
      border-color 0.15s ease-out;
  }
  .chips button:hover {
    background: rgb(255 255 255 / 0.1);
    color: var(--text);
  }
  .chips b {
    margin-left: 5px;
    font-weight: 600;
    color: var(--text-3);
  }
  .chips .on {
    border-color: color-mix(in srgb, var(--accent) 55%, transparent);
    background: color-mix(in srgb, var(--accent) 20%, transparent);
    color: var(--text);
  }
  .chips .on b {
    color: var(--text-2);
  }
  .chips button:focus-visible,
  .quick:focus-visible,
  .x:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 1px;
  }

  /* ---- Sections and grid ---- */
  section + section {
    margin-top: 20px;
  }
  section h2 {
    display: flex;
    align-items: center;
    gap: 7px;
    margin: 0 2px 8px;
    font-size: 11.5px;
    font-weight: 600;
    letter-spacing: 0.03em;
    text-transform: uppercase;
    color: var(--text-2);
  }
  section h2 i {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--cat);
  }
  section h2 span {
    font-weight: 500;
    letter-spacing: 0;
    text-transform: none;
    color: var(--text-3);
  }
  /* Three columns from ~650 px of content (a 950 px window), two below. */
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(210px, 1fr));
    gap: 12px;
  }

  /* ---- A card: preview banner, then icon, name and two lines of description ---- */
  .card {
    position: relative;
    display: flex;
    flex-direction: column;
    overflow: hidden;
    border-radius: 14px;
    border: 1px solid var(--line);
    background: var(--surface);
    box-shadow: 0 1px 2px rgb(0 0 0 / 0.12);
    transition:
      border-color 0.15s ease-out,
      background-color 0.15s ease-out,
      box-shadow 0.2s ease-out,
      translate 0.2s ease-out;
  }
  .card:hover {
    border-color: color-mix(in srgb, var(--cat) 45%, var(--line));
    background-color: rgb(255 255 255 / 0.065);
    box-shadow: 0 10px 24px rgb(0 0 0 / 0.3);
    translate: 0 -2px;
  }
  .card:has(.open:focus-visible) {
    outline: 2px solid var(--accent);
    outline-offset: 2px;
  }
  /* A bit of wallpaper behind the glass pill, tinted by the category. */
  .stage {
    display: grid;
    place-items: center;
    height: 96px;
    padding: 0 14px;
    overflow: hidden;
    background:
      radial-gradient(circle at 18% 0%, color-mix(in srgb, var(--accent) 38%, transparent), transparent 62%),
      radial-gradient(circle at 88% 110%, color-mix(in srgb, var(--cat) 42%, transparent), transparent 60%),
      #17181d;
  }
  .pill {
    --fg: #fff;
    display: flex;
    align-items: center;
    max-width: 100%;
    height: calc(var(--i) + 18px);
    padding: 0 12px;
    overflow: hidden;
    border-radius: 16px;
    background: rgb(20 22 28 / 0.55);
    box-shadow:
      inset 0 1px 0 rgb(255 255 255 / 0.18),
      inset 0 0 0 1px rgb(255 255 255 / 0.1),
      0 8px 20px rgb(0 0 0 / 0.35);
    color: #fff;
    white-space: nowrap;
    pointer-events: none;
  }
  .badge {
    position: absolute;
    z-index: 2;
    top: 8px;
    left: 8px;
    display: flex;
    align-items: center;
    gap: 4px;
    padding: 2px 8px 2px 6px;
    border-radius: 99px;
    background: rgb(20 22 28 / 0.62);
    box-shadow: inset 0 0 0 1px rgb(255 255 255 / 0.12);
    color: #fff;
    font-size: 11px;
    font-weight: 600;
    pointer-events: none;
  }
  .info {
    display: flex;
    align-items: center;
    gap: 9px;
    padding: 11px 12px 0;
  }
  .icbox {
    display: grid;
    place-items: center;
    width: 28px;
    height: 28px;
    flex: none;
    border-radius: 8px;
    background: color-mix(in srgb, var(--cat) 18%, transparent);
    color: var(--cat);
  }
  .icbox :global(svg) {
    width: 16px;
    height: 16px;
  }
  h3 {
    min-width: 0;
    margin: 0;
    font-size: 13px;
    font-weight: 600;
    line-height: 1.25;
  }
  .open {
    padding: 0;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
    outline: none;
  }
  /* The whole card is the button. */
  .open::after {
    content: "";
    position: absolute;
    z-index: 1;
    inset: 0;
  }
  .cat {
    flex: none;
    margin-left: auto;
    padding: 2px 8px;
    border-radius: 99px;
    background: rgb(255 255 255 / 0.07);
    font-size: 11px;
    color: var(--text-2);
    white-space: nowrap;
  }
  /* Two lines at most here; the detail has all of it. */
  .card .desc {
    display: -webkit-box;
    min-height: calc(2em * 1.4);
    margin: 6px 12px 12px;
    overflow: hidden;
    font-size: 12px;
    line-height: 1.4;
    color: var(--text-2);
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
  }
  /* Add as is, without the detail: shows on hover (and keyboard focus). */
  .quick {
    position: absolute;
    z-index: 2;
    top: 8px;
    right: 8px;
    display: grid;
    place-items: center;
    width: 28px;
    height: 28px;
    padding: 0;
    border: 0;
    border-radius: 50%;
    background: var(--accent);
    color: var(--on-accent, #fff);
    box-shadow: 0 4px 12px rgb(0 0 0 / 0.35);
    cursor: pointer;
    opacity: 0;
    scale: 0.85;
    transition:
      opacity 0.15s ease-out,
      scale 0.15s ease-out;
  }
  .card:hover .quick,
  .quick:focus-visible {
    opacity: 1;
    scale: 1;
  }
  .broke {
    position: relative;
    display: inline-grid;
    place-items: center;
    width: var(--i);
    height: var(--i);
  }
  .broke :global(svg) {
    width: 70%;
    height: 70%;
  }
  .broke i {
    position: absolute;
    right: -2px;
    bottom: -2px;
    display: grid;
    place-items: center;
    width: 13px;
    height: 13px;
    border-radius: 50%;
    background: #e5534b;
    font: 700 9px/1 system-ui;
  }
  .none {
    margin: 28px 0;
    text-align: center;
    color: var(--text-2);
  }

  /* ---- The detail ---- */
  .sheet {
    max-width: none;
    max-height: none;
    padding: 0;
    overflow: visible;
    border: 0;
    background: none;
    color: var(--text);
  }
  .sheet::backdrop {
    background: rgb(8 9 12 / 0.55);
  }
  .body {
    display: flex;
    flex-direction: column;
    box-sizing: border-box;
    width: min(680px, calc(100vw - 48px));
    max-height: calc(100vh - 48px);
    overflow-y: auto;
    border-radius: 16px;
    border: 1px solid rgb(255 255 255 / 0.1);
    background: #24252b;
    box-shadow: 0 24px 60px rgb(0 0 0 / 0.5);
  }
  .body header {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 18px 18px 14px 20px;
  }
  .icbox.big {
    width: 40px;
    height: 40px;
    border-radius: 12px;
  }
  .icbox.big :global(svg) {
    width: 22px;
    height: 22px;
  }
  .ht {
    flex: 1;
    min-width: 0;
  }
  .ht h2 {
    margin: 0;
    font: 600 17px/1.25 var(--display);
  }
  .ht p {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
    margin: 4px 0 0;
  }
  .ht .cat {
    margin: 0;
  }
  .used {
    display: flex;
    align-items: center;
    gap: 4px;
    font-size: 11.5px;
    font-weight: 600;
    color: var(--cat);
  }
  .x {
    display: grid;
    place-items: center;
    align-self: flex-start;
    width: 30px;
    height: 30px;
    flex: none;
    padding: 0;
    border: 0;
    border-radius: 8px;
    background: none;
    color: var(--text-2);
    cursor: pointer;
    transition:
      background 0.15s ease-out,
      color 0.15s ease-out;
  }
  .x:hover {
    background: rgb(255 255 255 / 0.08);
    color: var(--text);
  }
  /* The widget and its panel side by side when they fit, one over the other when not. */
  .stage.big {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: center;
    gap: 20px 36px;
    flex: none;
    height: auto;
    min-height: 150px;
    margin: 0 20px;
    padding: 22px 24px 18px;
    border-radius: 14px;
  }
  figure {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 10px;
    min-width: 0;
    max-width: 100%;
    margin: 0;
  }
  figcaption {
    font-size: 11px;
    letter-spacing: 0.02em;
    color: rgb(255 255 255 / 0.55);
  }
  .note {
    margin: 6px 20px 0;
    font-size: 11px;
    color: var(--text-3);
  }
  .body .desc {
    margin: 12px 20px 4px;
    font-size: 13px;
    line-height: 1.5;
    color: var(--text-2);
  }
  /* Where it goes and the button: kept in sight at the bottom if the preview is tall. */
  .opts {
    position: sticky;
    bottom: 0;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 10px 20px;
    margin-top: 12px;
    padding: 14px 20px 16px;
    border-top: 1px solid var(--line);
    background: #24252b;
    font-size: 12.5px;
  }
  .field {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .lbl {
    color: var(--text-2);
    white-space: nowrap;
  }
  .go {
    margin-left: auto;
  }
  .hint {
    flex-basis: 100%;
    margin: 0;
    font-size: 12px;
    color: var(--text-3);
  }
</style>
