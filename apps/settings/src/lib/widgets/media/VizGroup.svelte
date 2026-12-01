<script lang="ts">
  // The audio waves' group, for the widget (`opts.viz`) and the panel (`opts.hover.viz`), each with
  // its own values: on / off, where (`place`, the rows that differ), style and colour; "More
  // options" while on: bands, sensitivity, smoothness, frame rate, its size (`size`, also
  // different) and opacity.
  import type { Snippet } from "svelte";
  import { t } from "$lib/i18n.svelte";
  import { ColorPicker, Group, Row, Select, Slider, Switch } from "$lib/components";
  import type { Viz } from "./index";

  type Knobs = Pick<Viz, "on" | "style" | "color" | "custom" | "bands" | "gain" | "smooth" | "fps" | "opacity">;

  let {
    viz,
    title,
    label,
    hint,
    place,
    size,
  }: { viz: Knobs; title: string; label: string; hint: string; place: Snippet; size: Snippet } = $props();

  const pct = (x: number) => `${Math.round(x)}%`;
</script>

{#snippet more()}
  <Row label={t("media.viz.bands")}><Slider bind:value={viz.bands} min={6} max={64} step={1} /></Row>
  <Row label={t("media.viz.gain")} hint={t("media.viz.gain.hint")}>
    <Slider bind:value={viz.gain} min={0.5} max={2.5} step={0.05} format={(x) => pct(x * 100)} />
  </Row>
  <Row label={t("media.viz.smooth")} hint={t("media.viz.smooth.hint")}>
    <Slider bind:value={viz.smooth} min={0} max={1} step={0.05} format={(x) => pct(x * 100)} />
  </Row>
  <Row label={t("media.viz.fps")} hint={t("media.viz.fps.hint")}>
    <Slider bind:value={viz.fps} min={10} max={60} step={5} format={(x) => `${x} fps`} />
  </Row>
  {@render size()}
  <Row label={t("media.viz.opacity")}>
    <Slider bind:value={viz.opacity} min={10} max={100} step={5} format={pct} />
  </Row>
{/snippet}

<Group {title} more={viz.on ? more : undefined}>
  <Row {label} {hint}><Switch bind:checked={viz.on} /></Row>
  {#if viz.on}
    {@render place()}
    <Row label={t("media.viz.style")}>
      <Select
        bind:value={viz.style}
        options={[
          { value: "wave", label: t("media.viz.wave") },
          { value: "bars", label: t("media.viz.bars") },
          { value: "classic", label: t("media.viz.classic") },
          { value: "line", label: t("media.viz.line") },
          { value: "dots", label: t("media.viz.dots") },
        ]}
      />
    </Row>
    <Row label={t("media.viz.color")}>
      <div class="color">
        <Select
          bind:value={viz.color}
          options={[
            { value: "accent", label: t("media.viz.accent") },
            { value: "cover", label: t("media.viz.cover") },
            { value: "text", label: t("media.viz.text") },
            { value: "rainbow", label: t("media.viz.rainbow") },
            { value: "custom", label: t("media.viz.custom") },
          ]}
        />
        {#if viz.color === "custom"}<ColorPicker bind:value={viz.custom} />{/if}
      </div>
    </Row>
  {/if}
</Group>

<style>
  .color {
    display: flex;
    align-items: center;
    gap: 8px;
  }
</style>
