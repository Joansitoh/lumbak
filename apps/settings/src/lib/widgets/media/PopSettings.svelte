<script lang="ts">
  // The panel's options (widgets/media.rs `pop_view` reads them). Nothing here touches the widget.
  import { t } from "$lib/i18n.svelte";
  import { Group, Row, Switch, Segmented, Slider, Select } from "$lib/components";
  import type { SettingsProps } from "../types";
  import type { MediaOpts } from "./index";
  import VizGroup from "./VizGroup.svelte";

  let { opts }: SettingsProps<MediaOpts> = $props();
  const h = $derived(opts.hover);
  const pct = (x: number) => `${Math.round(x)}%`;
  const px = (x: number) => `${x} px`;
</script>

<Group title={t("media.pop.grp.main")}>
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
  <Row label={t("media.pop.detach")} hint={t("media.pop.detach.hint")}><Switch bind:checked={opts.hover.detach} /></Row>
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

<Group title={t("media.pop.grp.lyrics")}>
  <Row label={t("media.pop.lyrics")} hint={t("media.pop.lyrics.hint")}><Switch bind:checked={opts.hover.lyrics} /></Row>
  {#if h.lyrics}
    <Row label={t("media.pop.lyricsHeight")}>
      <Slider bind:value={opts.hover.lyricsHeight} min={120} max={360} step={8} format={px} />
    </Row>
    <Row label={t("media.pop.lyricsSize")}>
      <Slider bind:value={opts.hover.lyricsSize} min={12} max={24} step={1} format={px} />
    </Row>
    <Row label={t("media.pop.lyricsGlow")}>
      <Slider bind:value={opts.hover.lyricsGlow} min={0} max={100} step={5} format={pct} />
    </Row>
    <Row label={t("media.pop.lyricsJump")} hint={t("media.pop.lyricsJump.hint")}>
      <Slider bind:value={opts.hover.lyricsJump} min={0} max={6} step={0.5} format={px} />
    </Row>
  {/if}
</Group>

<Group title={t("media.pop.grp.look")}>
  <Row label={t("media.pop.backdrop")} hint={t("media.pop.backdrop.hint")}><Switch bind:checked={opts.hover.backdrop} /></Row>
  {#if h.backdrop}
    <Row label={t("media.pop.backdropOpacity")}>
      <Slider bind:value={opts.hover.backdropOpacity} min={5} max={100} step={5} format={pct} />
    </Row>
  {/if}
</Group>

{#snippet vizPlaceRow()}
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
{/snippet}
{#snippet vizSize()}
  <Row label={t("media.pop.viz.height")}>
    <Slider bind:value={opts.hover.viz.height} min={12} max={120} step={2} format={px} />
  </Row>
{/snippet}

<VizGroup
  viz={opts.hover.viz}
  title={t("media.pop.grp.viz")}
  label={t("media.pop.viz.on")}
  hint={t("media.pop.viz.hint")}
  place={vizPlaceRow}
  size={vizSize}
/>
