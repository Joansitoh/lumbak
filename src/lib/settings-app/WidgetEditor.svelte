<script lang="ts">
  // One widget's settings, as a view of its own (like "Add widget"): a live preview on top,
  // where it goes on the dock, its own options, and removal at the bottom.
  import { fly } from "svelte/transition";
  import { cubicOut } from "svelte/easing";
  import { t } from "$lib/i18n.svelte";
  import { Button, Group, Row, Segmented, Select } from "$lib/ui";
  import { cardKey, cardOf, joinCard, leaveCard, widgetDef } from "$lib/widgets";
  import type { WidgetInstance } from "$lib/widgets/types";
  import Fit from "./Fit.svelte";
  import Icon from "./Icon.svelte";
  import { cfg, ms } from "./state.svelte";

  let { w, onback, onremove }: { w: WidgetInstance; onback: () => void; onremove: () => void } = $props();

  const def = $derived(widgetDef(w.type));
  const PREVIEW_ICON = 34;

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

{#if def}
  <div class="view" in:fly={{ x: 24, duration: ms(220), easing: cubicOut }}>
    <div class="bar">
      <Button variant="ghost" onclick={onback}>
        <span class="back"><Icon name="chevron" size={14} stroke={2.2} /></span>{t("app.widgets.back")}
      </Button>
    </div>

    <header>
      <span class="icon">{@html def.icon}</span>
      <div>
        <h2>{t(def.nameKey)}</h2>
        <p>{t(def.descKey)}</p>
      </div>
    </header>

    <!-- Live, the way the dock shows it, on a bit of wallpaper. -->
    <div class="stage" inert>
      <div class="pill" style:--i="{PREVIEW_ICON}px">
        <Fit>
          <svelte:boundary>
            <def.View opts={w.opts} iconSize={PREVIEW_ICON} barHeight={PREVIEW_ICON + 14} top={false} preview />
            {#snippet failed()}<span class="icon">{@html def.icon}</span>{/snippet}
          </svelte:boundary>
        </Fit>
      </div>
    </div>

    <Group>
      <Row label={t("app.widgets.place")} hint={w.place === "tray" ? t("app.widgets.inTray.hint") : undefined}>
        <Segmented
          bind:value={w.place}
          options={[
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

    <def.Settings opts={w.opts} />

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
  .stage {
    display: grid;
    place-items: center;
    height: 104px;
    margin-bottom: 22px;
    padding: 0 16px;
    overflow: hidden;
    border-radius: 14px;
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
    pointer-events: none;
  }
  .actions {
    display: flex;
    justify-content: flex-end;
    margin-top: 22px;
  }
</style>
