<script lang="ts">
  // The widget (the view on the bar). The panel's options are in PopSettings.
  import { t } from "$lib/i18n.svelte";
  import { Group, Row, Switch, Segmented, Slider, Select } from "$lib/components";
  import type { SettingsProps } from "../types";
  import { coverLike, vizPlace, type MediaOpts } from "./index";
  import VizGroup from "./VizGroup.svelte";

  let { opts }: SettingsProps<MediaOpts> = $props();
  const v = $derived(opts.viz);
  const pct = (x: number) => `${Math.round(x)}%`;
  const fmt = $derived(opts.format === "cover");
  const bare = $derived(coverLike(opts));
  const place = $derived(vizPlace(opts));
  // Why a row is off, shown as its hint.
  const progressOff = $derived(place === "below" ? t("media.why.below") : null);
  const appOff = $derived(fmt ? t("media.why.cover") : place === "replace" ? t("media.why.replace") : null);
  const vizWidthOff = $derived(
    place === "below" || place === "replace" ? t("media.why.vizWidth") : place === "behind" ? t("media.why.behind") : null,
  );
  const noText = $derived(bare ? (fmt ? t("media.why.cover") : t("media.why.noText")) : undefined);
</script>

<Group title={t("media.grp.main")}>
  <Row label={t("media.format")}>
    <Segmented
      bind:value={opts.format}
      options={[
        { value: "compact", label: t("media.compact") },
        { value: "cover", label: t("media.cover") },
      ]}
    />
  </Row>
  <Row label={t("media.progress")} hint={progressOff ?? (bare ? t("media.progress.ring") : undefined)} disabled={!!progressOff}>
    <Switch bind:checked={opts.progress} disabled={!!progressOff} />
  </Row>
  <Row label={t("media.idle")}>
    <Segmented
      bind:value={opts.idle}
      options={[
        { value: "placeholder", label: t("media.placeholder") },
        { value: "hide", label: t("media.hide") },
      ]}
    />
  </Row>
</Group>

<Group title={t("media.grp.text")}>
  <Row label={t("media.showTitle")} hint={fmt ? t("media.why.cover") : undefined} disabled={fmt}>
    <Switch bind:checked={opts.showTitle} disabled={fmt} />
  </Row>
  <Row label={t("media.showArtist")} hint={fmt ? t("media.why.cover") : undefined} disabled={fmt}>
    <Switch bind:checked={opts.showArtist} disabled={fmt} />
  </Row>
  <Row label={t("media.showApp")} hint={appOff ?? undefined} disabled={!!appOff}>
    <Switch bind:checked={opts.showApp} disabled={!!appOff} />
  </Row>
  <Row label={t("media.maxWidth")} hint={noText} disabled={bare}>
    <Slider bind:value={opts.maxWidth} min={80} max={320} step={10} format={(x) => `${x} px`} />
  </Row>
  <Row label={t("media.textOverflow")} hint={noText} disabled={bare}>
    <Segmented
      bind:value={opts.textOverflow}
      options={[
        { value: "ellipsis", label: t("media.overflow.ellipsis") },
        { value: "scroll", label: t("media.overflow.scroll") },
      ]}
    />
  </Row>
</Group>

<Group title={t("media.grp.cover")}>
  <Row label={t("media.showCover")} hint={fmt ? t("media.why.noCover") : undefined} disabled={fmt}>
    <Switch bind:checked={opts.showCover} disabled={fmt} />
  </Row>
  <Row label={t("media.coverRadius.auto")} hint={t("media.coverRadius.autoHint")}>
    <Switch bind:checked={() => opts.coverRadius === null, (a) => (opts.coverRadius = a ? null : 30)} />
  </Row>
  {#if opts.coverRadius !== null}
    <Row label={t("media.coverRadius")}>
      <Slider bind:value={opts.coverRadius} min={0} max={50} step={1} format={pct} />
    </Row>
  {/if}
</Group>

<Group title={t("media.grp.buttons")}>
  <Row label={t("media.btn.on")} hint={t("media.btn.hint")}><Switch bind:checked={opts.buttons.on} /></Row>
  {#if opts.buttons.on}
    <Row label={t("media.btn.prev")}><Switch bind:checked={opts.buttons.prev} /></Row>
    <Row label={t("media.btn.play")}><Switch bind:checked={opts.buttons.play} /></Row>
    <Row label={t("media.btn.next")}><Switch bind:checked={opts.buttons.next} /></Row>
  {/if}
</Group>

{#snippet vizPlaceRow()}
  <Row label={t("media.viz.place")} hint={bare && place !== v.place ? t("media.why.coverPlace") : undefined}>
    <Select
      bind:value={opts.viz.place}
      options={[
        { value: "beside", label: t("media.viz.beside") },
        { value: "below", label: t("media.viz.below") },
        { value: "replace", label: t("media.viz.replace") },
        { value: "behind", label: t("media.viz.behind") },
      ]}
    />
  </Row>
{/snippet}
{#snippet vizSize()}
  <Row label={t("media.viz.width")} hint={vizWidthOff ?? undefined} disabled={!!vizWidthOff}>
    <Slider bind:value={opts.viz.width} min={30} max={300} step={5} format={(x) => `${x} px`} />
  </Row>
  <Row label={t("media.viz.height")}>
    <Slider bind:value={opts.viz.height} min={20} max={100} step={5} format={pct} />
  </Row>
{/snippet}

<VizGroup viz={opts.viz} title={t("media.viz")} label={t("media.viz.on")} hint={t("media.viz.hint")} place={vizPlaceRow} size={vizSize} />

{#if !(opts as { popClick?: boolean }).popClick}<!-- else its click opens its panel (Panel tab) -->
<Group title={t("media.actions")}>
  <Row label={t("media.click")}>
    <Select
      bind:value={opts.click}
      options={[
        { value: "none", label: t("media.click.none") },
        { value: "playpause", label: t("media.click.playpause") },
        { value: "next", label: t("media.click.next") },
        { value: "previous", label: t("media.click.previous") },
      ]}
    />
  </Row>
</Group>
{/if}
