<script lang="ts">
  import { t } from "$lib/i18n.svelte";
  import { Group, Row, Segmented, Slider, Switch } from "$lib/components";
  import Templates from "./Templates.svelte";
  import { cfg } from "./state.svelte";

  const px = (v: number) => `${v} px`;
  // Forma: Centrada = floating, not full width; Ancho completo = floating, full width;
  // Pegada = flush, full width. Spread (bubbles at the edges) only exists on Centrada.
  const shape = $derived(!cfg.floating ? "attached" : cfg.fullWidth ? "full" : "centered");
  function setShape(v: string) {
    cfg.floating = v !== "attached";
    cfg.fullWidth = v !== "centered";
    if (v !== "centered") cfg.spread = false;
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
      ]}
    />
  </Row>
  <Row label={t("app.dock.shape")} hint={shape === "attached" ? t("app.dock.attached.hint") : undefined}>
    <Segmented
      bind:value={() => shape, setShape}
      options={[
        { value: "centered", label: t("app.dock.centered") },
        { value: "full", label: t("app.dock.full") },
        { value: "attached", label: t("app.dock.attached") },
      ]}
    />
  </Row>
  <Row label={t("app.dock.indicator")}>
    <Segmented
      bind:value={cfg.indicator}
      options={[
        { value: "dots", label: t("app.dock.indicator.dots") },
        { value: "button", label: t("app.dock.indicator.button") },
      ]}
    />
  </Row>
  {#if shape === "attached"}
    <Row label={t("app.dock.showDesktop")} hint={t("app.dock.showDesktop.hint")}>
      <Switch bind:checked={cfg.showDesktop} />
    </Row>
  {/if}
  <Row label={t("app.dock.iconSize")}>
    <Slider bind:value={cfg.iconSize} min={18} max={64} step={2} format={px} />
  </Row>
  <Row label={t("app.dock.radius")} hint={shape === "attached" ? t("app.dock.radius.hint") : undefined} disabled={shape === "attached"}>
    <Slider bind:value={cfg.radius} min={0} max={32} format={px} disabled={shape === "attached"} />
  </Row>
</Group>

{#if shape === "centered"}
  <Group title={t("app.dock.bubbles")}>
    <Row label={t("app.dock.splitStart")} hint={t("app.dock.splitStart.hint")}>
      <Switch bind:checked={cfg.splitStart} />
    </Row>
    <Row label={t("app.dock.splitTray")}>
      <Switch bind:checked={cfg.splitTray} />
    </Row>
    <Row label={t("app.dock.spread")} hint={t("app.dock.spread.hint")}>
      <Switch bind:checked={cfg.spread} />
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
  {#snippet more()}
    <Row label={t("app.dock.previewDelay")} disabled={!cfg.previews}>
      <Slider bind:value={cfg.previewDelay} min={0} max={1500} step={50} format={(v) => `${v} ms`} disabled={!cfg.previews} />
    </Row>
  {/snippet}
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
