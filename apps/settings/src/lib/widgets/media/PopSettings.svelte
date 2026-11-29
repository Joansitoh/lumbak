<script lang="ts">
  // The panel's options (widgets/media.rs `pop_view` reads them). Nothing here touches the widget.
  import { t } from "$lib/i18n.svelte";
  import { Group, Row, Switch, Segmented, Slider, Select, ColorPicker } from "$lib/components";
  import type { SettingsProps } from "../types";
  import type { MediaOpts } from "./index";

  let { opts }: SettingsProps<MediaOpts> = $props();
  const h = $derived(opts.hover);
  const v = $derived(opts.hover.viz);
  const pct = (x: number) => `${Math.round(x)}%`;
  const px = (x: number) => `${x} px`;
</script>

<Group>
  <Row label={t("media.pop.layout")} hint={t("media.pop.layout.hint")}>
    <Segmented
      bind:value={opts.hover.layout}
      options={[
        { value: "row", label: t("media.pop.layout.row") },
        { value: "stack", label: t("media.pop.layout.stack") },
      ]}
    />
  </Row>
  <Row label={t("media.pop.width")}>
    <Slider bind:value={opts.hover.width} min={220} max={420} step={4} format={px} />
  </Row>
  <Row label={t("media.pop.cover")}><Switch bind:checked={opts.hover.cover} /></Row>
  {#if h.cover}
    <Row label={t("media.pop.coverSize")}>
      <Slider bind:value={opts.hover.coverSize} min={40} max={180} step={4} format={px} />
    </Row>
    <Row label={t("media.pop.coverRadius")}>
      <Slider bind:value={opts.hover.coverRadius} min={0} max={90} step={1} format={px} />
    </Row>
  {/if}
</Group>

<Group title={t("media.pop.grp.text")}>
  <Row label={t("media.pop.title")}><Switch bind:checked={opts.hover.title} /></Row>
  {#if h.title}
    <Row label={t("media.pop.titleLines")} hint={t("media.pop.titleLines.hint")}>
      <Slider bind:value={opts.hover.titleLines} min={1} max={3} step={1} />
    </Row>
  {/if}
  <Row label={t("media.pop.artist")}><Switch bind:checked={opts.hover.artist} /></Row>
  <Row label={t("media.pop.album")}><Switch bind:checked={opts.hover.album} /></Row>
  <Row label={t("media.pop.app")}><Switch bind:checked={opts.hover.app} /></Row>
</Group>

<Group title={t("media.pop.grp.progress")}>
  <Row label={t("media.pop.progress")} hint={t("media.pop.progress.hint")}><Switch bind:checked={opts.hover.progress} /></Row>
  {#if h.progress}
    <Row label={t("media.pop.time")}><Switch bind:checked={opts.hover.time} /></Row>
  {/if}
</Group>

<Group title={t("media.pop.grp.buttons")}>
  <Row label={t("media.btn.prev")}><Switch bind:checked={opts.hover.buttons.prev} /></Row>
  <Row label={t("media.btn.play")}><Switch bind:checked={opts.hover.buttons.play} /></Row>
  <Row label={t("media.btn.next")}><Switch bind:checked={opts.hover.buttons.next} /></Row>
  <Row label={t("media.pop.btnSize")}>
    <Slider bind:value={opts.hover.btnSize} min={14} max={36} step={1} format={px} />
  </Row>
</Group>

<Group title={t("media.pop.grp.look")}>
  <Row label={t("media.pop.backdrop")} hint={t("media.pop.backdrop.hint")}><Switch bind:checked={opts.hover.backdrop} /></Row>
  {#if h.backdrop}
    <Row label={t("media.pop.backdropOpacity")}>
      <Slider bind:value={opts.hover.backdropOpacity} min={5} max={100} step={5} format={pct} />
    </Row>
  {/if}
</Group>

{#snippet vizMore()}
  <Row label={t("media.viz.bands")}><Slider bind:value={opts.hover.viz.bands} min={6} max={64} step={1} /></Row>
  <Row label={t("media.viz.gain")} hint={t("media.viz.gain.hint")}>
    <Slider bind:value={opts.hover.viz.gain} min={0.5} max={2.5} step={0.05} format={(x) => pct(x * 100)} />
  </Row>
  <Row label={t("media.viz.smooth")} hint={t("media.viz.smooth.hint")}>
    <Slider bind:value={opts.hover.viz.smooth} min={0} max={1} step={0.05} format={(x) => pct(x * 100)} />
  </Row>
  <Row label={t("media.viz.fps")} hint={v.fps > 60 ? t("media.viz.fps.warn") : t("media.viz.fps.hint")}>
    <Slider bind:value={opts.hover.viz.fps} min={10} max={120} step={5} warnFrom={60} format={(x) => `${x} fps`} />
  </Row>
  <Row label={t("media.pop.viz.height")}>
    <Slider bind:value={opts.hover.viz.height} min={12} max={120} step={2} format={px} />
  </Row>
  <Row label={t("media.viz.opacity")}>
    <Slider bind:value={opts.hover.viz.opacity} min={10} max={100} step={5} format={pct} />
  </Row>
{/snippet}

<Group title={t("media.pop.grp.viz")} more={v.on ? vizMore : undefined}>
  <Row label={t("media.pop.viz.on")} hint={t("media.pop.viz.hint")}><Switch bind:checked={opts.hover.viz.on} /></Row>
  {#if v.on}
    <Row label={t("media.pop.viz.place")}>
      <Select
        bind:value={opts.hover.viz.place}
        options={[
          { value: "middle", label: t("media.pop.viz.middle") },
          { value: "bottom", label: t("media.pop.viz.bottom") },
          { value: "behind", label: t("media.pop.viz.behind") },
        ]}
      />
    </Row>
    <Row label={t("media.viz.style")}>
      <Select
        bind:value={opts.hover.viz.style}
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
          bind:value={opts.hover.viz.color}
          options={[
            { value: "accent", label: t("media.viz.accent") },
            { value: "cover", label: t("media.viz.cover") },
            { value: "text", label: t("media.viz.text") },
            { value: "rainbow", label: t("media.viz.rainbow") },
            { value: "custom", label: t("media.viz.custom") },
          ]}
        />
        {#if v.color === "custom"}<ColorPicker bind:value={opts.hover.viz.custom} />{/if}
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
