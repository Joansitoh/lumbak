<script lang="ts">
  // One widget's settings, as a view of its own (like "Add widget"): a live preview on top,
  // where it goes on the dock, its own options, and removal at the bottom.
  // `compact`: the quick editor beside the widget on the bar (routes/quick): the bar and the panel
  // it holds open are the preview, the bar's menu removes it, Escape closes it (`onback`).
  import { fade, fly } from "svelte/transition";
  import { cubicOut } from "svelte/easing";
  import { t } from "$lib/i18n.svelte";
  import { Button, Group, Note, Row, Segmented, Select } from "$lib/components";
  import { cardKey, cardOf, joinCard, leaveCard, widgetDef, widgetError } from "$lib/widgets";
  import type { WidgetInstance } from "$lib/widgets/types";
  import Fit from "./Fit.svelte";
  import Icon from "./Icon.svelte";
  import { cfg, ms, trayIcon } from "./state.svelte";
  import WidgetSafe from "./WidgetSafe.svelte";

  let { w, onback, onremove, compact = false }: { w: WidgetInstance; onback: () => void; onremove: () => void; compact?: boolean } = $props();

  const def = $derived(widgetDef(w.type));
  // Its type didn't load or its options didn't migrate: the error and "remove" instead of its tabs.
  const err = $derived(widgetError(w));
  const PREVIEW_ICON = 34;
  // Every part of its panel switched off: the dock shows none, and the Panel tab says so.
  const popEmpty = $derived(!!def?.popEmpty?.(w.opts));
  /** "widget": the card and where it goes; "hover": its popover. */
  let tab = $state<"widget" | "hover">("widget");

  // "Together with": the other bubble cards this widget can share, by the names inside them.
  const nameOf = (x: WidgetInstance) => t(widgetDef(x.type)?.nameKey ?? x.type);
  const mates = $derived(cardOf(cfg, w).filter((x) => x.id !== w.id));
  const others = $derived([
    ...new Map(
      cfg.widgets.filter((x) => x.place === "bubble" && x.id !== w.id && !mates.includes(x)).map((x) => [cardKey(x), x]),
    ).values(),
  ]);
  const cardOpts = $derived([
    { value: "", label: t("app.widgets.card.own") },
    ...(mates.length ? [{ value: "=", label: mates.map(nameOf).join(" + ") }] : []),
    ...others.map((x) => ({ value: x.id, label: cardOf(cfg, x).map(nameOf).join(" + ") })),
  ]);
  function setCard(v: string) {
    const target = others.find((x) => x.id === v);
    if (target) joinCard(cfg, w, target);
    else if (!v) leaveCard(cfg, w);
  }
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && !document.querySelector("[role=listbox]") && onback()} />

{#if def && !err}
  <!-- |global: it also slides in when the page switches from the list to it. -->
  <div class="view" in:fly|global={{ x: compact ? 0 : 24, duration: ms(220), easing: cubicOut }}>
    {#if !compact}
      <div class="bar">
        <Button variant="ghost" onclick={onback}>
          <span class="back"><Icon name="chevron" size={14} stroke={2.2} /></span>{t("app.widgets.back")}
        </Button>
      </div>
    {/if}

    <header>
      <span class="icon">{@html def.icon}</span>
      <div>
        <h2>{t(def.nameKey)}</h2>
        {#if !compact}<p>{t(def.descKey)}</p>{/if}
      </div>
    </header>

    <div class="tabs" role="tablist">
      {#each [["widget", "app.widgets.tab.widget"], ["hover", "app.widgets.tab.hover"]] as const as [k, label] (k)}
        <button role="tab" aria-selected={tab === k} class:on={tab === k} onclick={() => (tab = k)}>{t(label)}</button>
      {/each}
    </div>

    {#key tab}
      <div class="pane" in:fade={{ duration: ms(140) }}>
        {#if tab === "widget"}
          <!-- Live, the way the dock shows it, on a bit of wallpaper. Sticky like the dock page's
               preview, so it stays in sight while you change options further down. -->
          {#if !compact}
          <div class="sticky">
            <div class="stage" inert>
              <div class="pill" style:--i="{PREVIEW_ICON}px">
                <Fit>
                  <WidgetSafe compact name={def.type} icon={def.icon}>
                    <def.View opts={w.opts} iconSize={PREVIEW_ICON} barHeight={PREVIEW_ICON + 14} trayIcon={trayIcon()} />
                  </WidgetSafe>
                </Fit>
              </div>
            </div>
          </div>
          {/if}

          <Group>
            <Row label={t("app.widgets.place")} hint={w.place === "tray" ? t("app.widgets.inTray.hint") : undefined}>
              <Select
                bind:value={w.place}
                options={[
                  { value: "beforeStart", label: t("app.widgets.beforeStart") },
                  { value: "dock", label: t("app.widgets.inDock") },
                  { value: "bubble", label: t("app.widgets.bubble") },
                  { value: "tray", label: t("app.widgets.inTray") },
                ]}
              />
            </Row>
            {#if w.place === "bubble" && cardOpts.length > 1}
              <Row label={t("app.widgets.card")} hint={t("app.widgets.card.hint")}>
                <Select bind:value={() => (mates.length ? "=" : ""), setCard} options={cardOpts} />
              </Row>
            {/if}
          </Group>

          <WidgetSafe name={def.type}>
            <def.Settings opts={w.opts} />
          </WidgetSafe>

          {#if !compact}
            <div class="actions">
              <Button variant="danger" onclick={onremove}><Icon name="trash" size={14} />{t("app.widgets.remove")}</Button>
            </div>
          {/if}
        {:else}
          {#if w.opts.pop !== false && popEmpty}
            <!-- In the preview's place (and sticky like it), so it shows as the last part goes. -->
            <div class="sticky"><Note at="free" warn>{t("app.widgets.pop.empty")}</Note></div>
          {:else if w.opts.pop !== false && !compact}
            <!-- The popover as the dock shows it on hover, open; sticky like the card's preview. -->
            <div class="sticky">
              <div class="stage tall" inert>
                <WidgetSafe compact name={def.type} icon={def.icon}>
                  <def.View opts={w.opts} iconSize={PREVIEW_ICON} barHeight={PREVIEW_ICON + 14} trayIcon={trayIcon()} hoverPreview />
                </WidgetSafe>
              </div>
            </div>
          {/if}
          <Group>
            <!-- `pop` false: none; `popClick`: the card's click opens it instead of its own action. -->
            <Row label={t("app.widgets.pop.on")} hint={w.opts.popClick && w.opts.pop !== false ? t("app.widgets.pop.clickHint") : undefined}>
              <Segmented
                bind:value={() => (w.opts.pop === false ? "off" : w.opts.popClick ? "click" : "hover"), (v) => ((w.opts.pop = v !== "off"), (w.opts.popClick = v === "click"))}
                options={(["hover", "click", "off"] as const).map((v) => ({ value: v, label: t(`app.widgets.pop.${v}`) }))}
              />
            </Row>
          </Group>
          {#if w.opts.pop !== false}
            {#if def.PopSettings}
              <WidgetSafe name={def.type}>
                <def.PopSettings opts={w.opts} />
              </WidgetSafe>
            {:else}
              <p class="none">{t("app.widgets.pop.none")}</p>
            {/if}
          {/if}
        {/if}
      </div>
    {/key}
  </div>
{:else}
  <!-- Can't be opened: why, and a way out. Its settings stay as saved meanwhile. -->
  <div class="view" in:fly|global={{ x: 24, duration: ms(220), easing: cubicOut }}>
    <div class="bar">
      <Button variant="ghost" onclick={onback}>
        <span class="back"><Icon name="chevron" size={14} stroke={2.2} /></span>{t("app.widgets.back")}
      </Button>
    </div>
    <header>
      <div>
        <h2>{def ? t(def.nameKey) : w.type}</h2>
        <p class="bad">{t("app.widgets.failed")}</p>
      </div>
    </header>
    <code class="err">{err}</code>
    <p class="none">{t("app.widgets.failed.hint")}</p>
    <div class="actions">
      <Button variant="danger" onclick={onremove}><Icon name="trash" size={14} />{t("app.widgets.remove")}</Button>
    </div>
  </div>
{/if}

<style>
  .bar {
    margin-bottom: 14px;
  }
  .back {
    display: grid;
    rotate: 90deg;
  }
  header {
    display: flex;
    align-items: center;
    gap: 12px;
    margin-bottom: 14px;
  }
  header h2 {
    margin: 0;
    font: 600 17px/1.25 var(--display);
  }
  header p {
    margin: 2px 0 0;
    font-size: 12.5px;
    color: var(--text-2);
  }
  .icon {
    display: grid;
    place-items: center;
    width: 40px;
    height: 40px;
    flex: none;
    border-radius: 12px;
    background: color-mix(in srgb, var(--accent) 16%, transparent);
    color: var(--accent);
  }
  .icon :global(svg) {
    width: 22px;
    height: 22px;
  }
  .tabs {
    display: flex;
    gap: 4px;
    margin-bottom: 18px;
    border-bottom: 1px solid var(--line);
  }
  .tabs button {
    position: relative;
    padding: 8px 12px 10px;
    border: 0;
    background: none;
    color: var(--text-2);
    font: inherit;
    font-weight: 500;
    cursor: pointer;
    transition: color 0.15s ease-out;
  }
  .tabs button:hover {
    color: var(--text);
  }
  .tabs button.on {
    color: var(--text);
  }
  /* The accent underline of the current tab. */
  .tabs button::after {
    content: "";
    position: absolute;
    left: 10px;
    right: 10px;
    bottom: -1px;
    height: 2px;
    border-radius: 2px;
    background: var(--accent);
    scale: 0 1;
    transition: scale 0.2s ease-out;
  }
  .tabs button.on::after {
    scale: 1 1;
  }
  .tabs button:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: -2px;
    border-radius: 8px;
  }
  .pane > :global(.wrap) + :global(.wrap),
  .sticky + :global(.wrap) {
    margin-top: 4px;
  }
  .sticky {
    position: sticky;
    top: 0;
    z-index: 3;
    margin: 0 -6px;
    padding: 8px 6px 18px;
    background: linear-gradient(var(--bg) 85%, transparent);
  }
  .bad {
    color: #e5534b;
  }
  .err {
    display: block;
    margin: 12px 0;
    padding: 10px 12px;
    border-radius: 10px;
    background: color-mix(in srgb, #e5534b 10%, transparent);
    font-size: 12px;
    white-space: pre-wrap;
    word-break: break-word;
  }
  .none {
    margin: 18px 4px 0;
    font-size: 12.5px;
    color: var(--text-3);
  }
  .stage {
    display: grid;
    place-items: center;
    height: 112px;
    padding: 0 32px;
    overflow: hidden;
    border-radius: 14px;
    background:
      radial-gradient(circle at 20% 10%, color-mix(in srgb, var(--accent) 45%, transparent), transparent 60%),
      radial-gradient(circle at 85% 100%, rgb(138 92 255 / 0.35), transparent 60%),
      #17181d;
  }
  /* The hover preview: as tall as the popover (uncapped, like the dock's). */
  .stage.tall {
    height: auto;
    min-height: 112px;
    padding: 16px 32px;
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
    pointer-events: none;
  }
  .actions {
    display: flex;
    justify-content: flex-end;
    margin-top: 22px;
  }
</style>
