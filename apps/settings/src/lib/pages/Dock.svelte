<script lang="ts">
  import { t } from "$lib/i18n.svelte";
  import { Group, Row, Segmented, Slider, Switch } from "$lib/components";
  import Templates from "./Templates.svelte";
  import { iconThickness } from "$lib/settings";
  import { newWidget } from "$lib/widgets";
  import { cfg } from "./state.svelte";

  const px = (v: number) => `${v} px`;
  // Forma: Centrada = floating, not full width; Separada = Centrada with the bubbles at the edges;
  // Ancho completo = floating, full width; Pegada = flush, full width.
  const shape = $derived(!cfg.floating ? "attached" : cfg.fullWidth ? "full" : cfg.spread ? "spread" : "centered");
  // At the left or right edge the bar runs down the screen: "full width" is its whole height.
  const side = $derived(cfg.position === "left" || cfg.position === "right");
  // Button tiles and the magnifier don't mix: turning the magnifier on drops the buttons.
  $effect(() => {
    if (cfg.magnify && cfg.indicator !== "dots") cfg.indicator = "dots";
  });
  // The bar's thickness: from what its icons need (Auto, stored as 0) up; icons keep their size.
  const fit = $derived(iconThickness(cfg));
  const thick = () => Math.max(cfg.barSize ?? 0, fit);
  const setThick = (v: number) => (cfg.barSize = v <= fit ? 0 : v);
  // "Show desktop": nowhere, Windows' strip at the bar's end (`showDesktop`), or the widget, which
  // goes anywhere a widget goes (Arrange the bar). One or the other: picking one drops the other.
  const desktopAt = $derived(cfg.widgets.some((w) => w.type === "desktop") ? "widget" : cfg.showDesktop ? "end" : "off");
  function setDesktop(v: string) {
    cfg.showDesktop = v === "end";
    if (v !== "widget") cfg.widgets = cfg.widgets.filter((w) => w.type !== "desktop");
    // In the tray row after the clock: where the strip was, to be moved from there.
    else if (desktopAt !== "widget") cfg.widgets = [...cfg.widgets, { ...newWidget("desktop"), place: "tray" }];
  }
  function setShape(v: string) {
    cfg.floating = v !== "attached";
    cfg.fullWidth = v === "full" || v === "attached";
    cfg.spread = v === "spread";
  }
</script>

<Templates />

<Group title={t("app.dock.layout")}>
  <Row label={t("app.dock.position")}>
    <Segmented
      bind:value={cfg.position}
      options={[
        { value: "bottom", label: t("app.dock.bottom") },
        { value: "top", label: t("app.dock.top") },
        { value: "left", label: t("app.dock.left") },
        { value: "right", label: t("app.dock.right") },
      ]}
    />
  </Row>
  <Row label={t("app.dock.shape")} hint={shape === "attached" ? t("app.dock.attached.hint") : undefined}>
    <Segmented
      bind:value={() => shape, setShape}
      options={[
        { value: "centered", label: t("app.dock.centered") },
        { value: "spread", label: t("app.dock.spread") },
        { value: "full", label: t(side ? "app.dock.full.side" : "app.dock.full") },
        { value: "attached", label: t("app.dock.attached") },
      ]}
    />
  </Row>
  <Row label={t("app.dock.indicator")} hint={cfg.magnify ? t("app.dock.indicator.hint") : undefined} warn>
    <Segmented
      bind:value={cfg.indicator}
      options={[
        { value: "dots", label: t("app.dock.indicator.dots") },
        { value: "button", label: t("app.dock.indicator.button"), disabled: cfg.magnify, why: t("app.dock.indicator.hint") },
        { value: "line", label: t("app.dock.indicator.line"), disabled: cfg.magnify, why: t("app.dock.indicator.hint") },
        { value: "flat", label: t("app.dock.indicator.flat"), disabled: cfg.magnify, why: t("app.dock.indicator.hint") },
      ]}
    />
  </Row>
  <Row label={t("app.dock.showDesktop")} hint={t(`app.dock.showDesktop.${desktopAt}.hint`)}>
    <Segmented
      bind:value={() => desktopAt, setDesktop}
      options={[
        { value: "off", label: t("app.dock.showDesktop.off") },
        { value: "end", label: t("app.dock.showDesktop.end") },
        { value: "widget", label: t("app.dock.showDesktop.widget") },
      ]}
    />
  </Row>
  <Row label={t("app.dock.iconSize")}>
    <Slider bind:value={cfg.iconSize} min={18} max={64} step={2} format={px} />
  </Row>
  <Row label={t(side ? "app.dock.barSize.side" : "app.dock.barSize")} hint={t("app.dock.barSize.hint")}>
    <Slider bind:value={thick, setThick} min={fit} max={240} step={2} format={(v) => (v <= fit ? t("app.dock.barSize.auto") : px(v))} />
  </Row>
  <Row label={t("app.dock.radius")} hint={shape === "attached" ? t("app.dock.radius.hint") : undefined} disabled={shape === "attached"}>
    <Slider bind:value={cfg.radius} min={0} max={32} format={px} disabled={shape === "attached"} />
  </Row>
</Group>

{#if shape === "centered" || shape === "spread"}
  <Group title={t("app.dock.bubbles")}>
    <Row label={t("app.dock.splitStart")} hint={t("app.dock.splitStart.hint")}>
      <Switch bind:checked={cfg.splitStart} />
    </Row>
    <Row label={t("app.dock.splitTray")}>
      <Switch bind:checked={cfg.splitTray} />
    </Row>
  </Group>
{/if}

<Group title={t("app.dock.hover")}>
  <Row label={t("app.dock.magnify")} hint={t("app.dock.magnify.hint")}>
    <Switch bind:checked={cfg.magnify} />
  </Row>
  {#if cfg.magnify}
    <Row label={t("app.dock.magnifyScale")}>
      <Slider bind:value={cfg.magnifyScale} min={1.2} max={2} step={0.05} format={(v) => `${Math.round(v * 100)}%`} />
    </Row>
  {:else}
    <Row label={t("app.dock.hoverStyle")} hint={t("app.dock.hoverStyle.hint")}>
      <Segmented
        bind:value={cfg.hoverStyle}
        options={[
          { value: "slide", label: t("app.dock.hoverStyle.slide") },
          { value: "button", label: t("app.dock.hoverStyle.button") },
        ]}
      />
    </Row>
  {/if}
  <Row label={t("app.dock.hoverLabel")}>
    <Switch bind:checked={cfg.hoverLabel} />
  </Row>
  <Row label={t("app.dock.previews")} hint={t("app.dock.previews.hint")}>
    <Switch bind:checked={cfg.previews} />
  </Row>
  <Row label={t("app.dock.peek")} hint={t("app.dock.peek.hint")} disabled={!cfg.previews}>
    <Switch bind:checked={cfg.peek} disabled={!cfg.previews} />
  </Row>
  <Row label={t("app.dock.previewMedia")} hint={t("app.dock.previewMedia.hint")} disabled={!cfg.previews}>
    <Switch bind:checked={cfg.previewMedia} disabled={!cfg.previews} />
  </Row>
  <Row label={t("app.dock.previewVolume")} hint={t("app.dock.previewVolume.hint")} disabled={!cfg.previews}>
    <Switch bind:checked={cfg.previewVolume} disabled={!cfg.previews} />
  </Row>
  {#snippet more()}
    <Row label={t("app.dock.previewDelay")} disabled={!cfg.previews}>
      <Slider bind:value={cfg.previewDelay} min={0} max={1500} step={50} format={(v) => `${v} ms`} disabled={!cfg.previews} />
    </Row>
  {/snippet}
</Group>

<Group title={t("app.dock.menu")}>
  <Row label={t("app.dock.menuEndTask")} hint={t("app.dock.menuEndTask.hint")}>
    <Switch bind:checked={cfg.menuEndTask} />
  </Row>
  <Row label={t("app.dock.menuProperties")}>
    <Switch bind:checked={cfg.menuProperties} />
  </Row>
  <!-- The bar's own menu has Windows' switches (apps/dock/src/popups/menu/items.rs `dock_items`). -->
  <p class="foot">{t("app.dock.menu.bar")}</p>
</Group>

<Group title={t("app.dock.monitors")}>
  <Row label={t("app.dock.showOn")}>
    <Segmented
      bind:value={cfg.monitors}
      options={[
        { value: "all", label: t("app.dock.showOn.all") },
        { value: "primary", label: t("app.dock.showOn.primary") },
      ]}
    />
  </Row>
  <Row label={t("app.dock.perMonitor")} hint={t("app.dock.perMonitor.hint")} disabled={cfg.monitors === "primary"}>
    <Switch bind:checked={cfg.perMonitor} disabled={cfg.monitors === "primary"} />
  </Row>
</Group>

<style>
  .foot {
    margin: 0;
    padding: 12px 16px;
    font-size: 12px;
    color: var(--text-2);
    border-top: 1px solid var(--line);
  }
</style>
