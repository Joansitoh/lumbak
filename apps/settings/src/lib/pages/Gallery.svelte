<script lang="ts">
  // "Add widget" view: it replaces the list while choosing. A searchable table of widget types,
  // filtered by category; a row opens a live preview and where to put it, so it lands placed.
  import { fly, slide } from "svelte/transition";
  import { cubicOut } from "svelte/easing";
  import { t } from "$lib/i18n.svelte";
  import { Button, Segmented, Select } from "$lib/components";
  import { WIDGET_TYPES, cardKey, cardOf, loadErrors, widgetDef } from "$lib/widgets";
  import type { Place, WidgetDef, WidgetInstance } from "$lib/widgets/types";
  import Fit from "./Fit.svelte";
  import Icon from "./Icon.svelte";
  import Search, { fold } from "./Search.svelte";
  import WidgetSafe from "./WidgetSafe.svelte";
  import { cfg, ms, trayIcon } from "./state.svelte";

  let { onadd, onclose }: { onadd: (type: string, place: Place, mate?: WidgetInstance) => void; onclose: () => void } = $props();

  const PREVIEW_ICON = 32;
  // Categories come from the widgets: the known ones first, then any new one in registry order.
  const KNOWN_CATS = ["time", "media", "system", "ai"];
  const CATS = [...new Set([...KNOWN_CATS, ...WIDGET_TYPES.map((d) => d.category)])];
  // `t` returns the key itself when a string is missing: show the category id then.
  const catName = (c: string) => {
    const k = `app.widgets.cat.${c}`;
    return t(k) === k ? c : t(k);
  };

  let query = $state("");
  let cat = $state<string>("all");
  let sel = $state<string | null>(null);
  let place = $state<Place>("bubble");
  let mate = $state("");

  const used = (d: WidgetDef) => cfg.widgets.filter((w) => w.type === d.type).length;
  const inCat = (d: WidgetDef, c: string) => c === "all" || d.category === c || (c === "unused" && !used(d));
  const shown = $derived(
    WIDGET_TYPES.filter(
      (d) => inCat(d, cat) && fold(`${t(d.nameKey)} ${t(d.descKey)} ${catName(d.category)}`).includes(fold(query.trim())),
    ),
  );
  const chips = $derived(
    ["all", ...CATS.filter((c) => WIDGET_TYPES.some((d) => d.category === c)), "unused"].map((c) => ({
      c,
      n: WIDGET_TYPES.filter((d) => inCat(d, c)).length,
    })),
  );

  // "Together with": the bubble cards already on the dock, by the names inside them.
  const nameOf = (x: WidgetInstance) => t(widgetDef(x.type)?.nameKey ?? x.type);
  const cards = $derived([...new Map(cfg.widgets.filter((x) => x.place === "bubble").map((x) => [cardKey(x), x])).values()]);
  const mateOpts = $derived([
    { value: "", label: t("app.widgets.card.own") },
    ...cards.map((x) => ({ value: x.id, label: cardOf(cfg, x).map(nameOf).join(" + ") })),
  ]);

  function pick(type: string) {
    sel = sel === type ? null : type;
    [place, mate] = ["bubble", ""];
  }
  const add = (type: string) => onadd(type, place, place === "bubble" ? cards.find((x) => x.id === mate) : undefined);
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && onclose()} />

<div class="view" in:fly|global={{ x: 24, duration: ms(220), easing: cubicOut }}>
  <div class="bar">
    <Button variant="ghost" onclick={onclose}>
      <span class="back"><Icon name="chevron" size={14} stroke={2.2} /></span>{t("app.widgets.back")}
    </Button>
    <Search bind:value={query} placeholder={t("app.widgets.search")} />
  </div>

  <!-- Types that failed to load (widgets/index.ts): not addable, said so instead of missing. -->
  {#each Object.entries(loadErrors) as [type, err] (type)}
    <p class="broken" title={err}>⚠ {t("app.widgets.failedType", { name: type })}</p>
  {/each}

  <div class="chips" role="radiogroup">
    {#each chips as { c, n } (c)}
      <button role="radio" aria-checked={cat === c} class:on={cat === c} onclick={() => (cat = c)}>
        {c === "all" || c === "unused" ? t(`app.widgets.cat.${c}`) : catName(c)}<b>{n}</b>
      </button>
    {/each}
  </div>

  <div class="table">
    <div class="th" aria-hidden="true">
      <span>{t("app.widgets.col.widget")}</span><span>{t("app.widgets.col.cat")}</span><span class="num">{t("app.widgets.col.used")}</span><span></span>
    </div>
    {#each shown as def (def.type)}
      {@const n = used(def)}
      <div class="tr" class:sel={sel === def.type}>
        <button class="pick" aria-expanded={sel === def.type} onclick={() => pick(def.type)}>
          <span class="icbox">{@html def.icon}</span>
          <span class="txt"><b>{t(def.nameKey)}</b><small>{t(def.descKey)}</small></span>
        </button>
        <span class="cat">{catName(def.category)}</span>
        <span class="num" class:zero={!n}>{n || "—"}</span>
        <button class="add" aria-label="{t('app.widgets.addOne')}: {t(def.nameKey)}" onclick={() => add(def.type)}>
          <Icon name="plus" size={13} stroke={2.4} />{t("app.widgets.addOne")}
        </button>
      </div>
      {#if sel === def.type}
        {@const opts = def.defaults()}
        <div class="detail" transition:slide={{ duration: ms(200) }}>
          <div class="inner">
            <!-- The new widget as the dock will show it, scaled down (not cut) if it's wide. -->
            <div class="stage" inert>
              <div class="pill" style:--i="{PREVIEW_ICON}px">
                <Fit>
                  <WidgetSafe compact name={def.type} icon={def.icon}>
                    <def.View {opts} iconSize={PREVIEW_ICON} barHeight={PREVIEW_ICON + 14} trayIcon={trayIcon()} />
                  </WidgetSafe>
                </Fit>
              </div>
            </div>
            <div class="opts">
              <div class="field">
                <span class="lbl">{t("app.widgets.addTo")}</span>
                <Segmented
                  bind:value={place}
                  options={[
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
                <Button variant="accent" onclick={() => add(def.type)}>
                  <Icon name="plus" size={14} stroke={2.2} />{t("app.widgets.addNamed", { name: t(def.nameKey) })}
                </Button>
              </div>
            </div>
          </div>
        </div>
      {/if}
    {:else}
      <p class="none">{t("app.widgets.noMatch", { q: query })}</p>
    {/each}
  </div>
</div>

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
  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin: 12px 0;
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
  .pick:focus-visible,
  .add:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 1px;
  }
  .table {
    overflow: hidden;
    border-radius: 14px;
    border: 1px solid var(--line);
    background: var(--surface);
  }
  .th,
  .tr {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 110px 52px auto;
    align-items: center;
    gap: 8px;
    padding: 0 12px 0 6px;
  }
  .th {
    padding-block: 8px;
    border-bottom: 1px solid var(--line);
    font-size: 11px;
    letter-spacing: 0.03em;
    text-transform: uppercase;
    color: var(--text-3);
  }
  .th > :first-child {
    padding-left: 6px;
  }
  .tr {
    transition: background 0.15s ease-out;
  }
  .tr:hover {
    background: rgb(255 255 255 / 0.025);
  }
  .tr + .tr,
  .detail + .tr {
    border-top: 1px solid var(--line);
  }
  .tr.sel {
    background: color-mix(in srgb, var(--accent) 9%, transparent);
  }
  .pick {
    display: flex;
    align-items: center;
    gap: 10px;
    min-width: 0;
    padding: 8px 6px;
    border: 0;
    border-radius: 10px;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .icbox {
    display: grid;
    place-items: center;
    width: 30px;
    height: 30px;
    flex: none;
    border-radius: 9px;
    background: color-mix(in srgb, var(--accent) 16%, transparent);
    color: var(--accent);
  }
  .icbox :global(svg) {
    width: 17px;
    height: 17px;
  }
  .txt {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .txt b {
    font-weight: 600;
  }
  .txt small {
    overflow: hidden;
    font-size: 12px;
    color: var(--text-2);
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .cat {
    justify-self: start;
    padding: 2px 8px;
    border-radius: 99px;
    background: rgb(255 255 255 / 0.07);
    font-size: 11px;
    color: var(--text-2);
    white-space: nowrap;
  }
  .num {
    text-align: center;
    font-variant-numeric: tabular-nums;
    color: var(--text-2);
  }
  .num.zero {
    color: var(--text-3);
  }
  .add {
    display: flex;
    align-items: center;
    gap: 4px;
    padding: 5px 11px 5px 9px;
    border: 0;
    border-radius: 8px;
    background: rgb(255 255 255 / 0.07);
    color: var(--text);
    font: inherit;
    font-size: 12px;
    font-weight: 600;
    cursor: pointer;
    transition: background 0.15s ease-out;
  }
  .add:hover,
  .sel .add {
    background: var(--accent);
    color: var(--on-accent, #fff);
  }
  .detail {
    background: color-mix(in srgb, var(--accent) 5%, transparent);
  }
  /* Preview on top, full width; then where to add it and the button, on one line when they fit. */
  .inner {
    display: grid;
    gap: 12px;
    padding: 4px 14px 14px 52px;
  }
  /* A bit of wallpaper behind the glass pill. */
  .stage {
    display: grid;
    place-items: center;
    height: 96px;
    padding: 0 24px;
    overflow: hidden;
    border-radius: 12px;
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
    height: 52px;
    padding: 0 14px;
    overflow: hidden;
    border-radius: 18px;
    background: rgb(20 22 28 / 0.55);
    box-shadow:
      inset 0 1px 0 rgb(255 255 255 / 0.18),
      inset 0 0 0 1px rgb(255 255 255 / 0.1),
      0 8px 20px rgb(0 0 0 / 0.35);
    color: #fff;
    white-space: nowrap;
  }
  .opts {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 10px 20px;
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
  .broken {
    margin: 0 0 10px;
    font-size: 12px;
    color: #e5534b;
  }
  .none {
    margin: 20px 0;
    text-align: center;
    color: var(--text-2);
  }
</style>
