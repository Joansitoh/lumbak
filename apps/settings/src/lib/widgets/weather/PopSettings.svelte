<script lang="ts">
  // The panel's options (widgets/weather.rs `parse` reads them from opts.hover): what applies to
  // all of it (city line, units, icon style, update line), then its blocks top to bottom (now, the
  // next hours). A block's own options show only while it's on.
  import { t } from "$lib/i18n.svelte";
  import { Group, Note, Row, Segmented, Slider, Switch } from "$lib/components";
  import type { SettingsProps } from "../types";
  import type { WeatherOpts } from "./index";

  let { opts }: SettingsProps<WeatherOpts> = $props();
  const h = $derived(opts.hover);
</script>

<Group title={t("weather.pop.general")}>
  <Row label={t("weather.cityOpt")}><Switch bind:checked={opts.hover.city} /></Row>
  <Row label={t("weather.pop.units")}>
    <Segmented
      bind:value={opts.hover.units}
      options={[
        { value: "c", label: "°C" },
        { value: "f", label: "°F" },
      ]}
    />
  </Row>
  <Row label={t("weather.iconStyle")}>
    <Segmented
      bind:value={opts.hover.iconStyle}
      options={[
        { value: "color", label: t("weather.color") },
        { value: "mono", label: t("weather.mono") },
      ]}
    />
  </Row>
  <Row label={t("weather.pop.updated")}><Switch bind:checked={opts.hover.updated} /></Row>
  {#snippet more()}
    <Row label={t("weather.decimals")}>
      <Segmented
        bind:value={opts.hover.decimals}
        options={[
          { value: 0, label: "0" },
          { value: 1, label: "1" },
        ]}
      />
    </Row>
  {/snippet}
</Group>

<Group title={t("weather.pop.now")}>
  <Row label={t("weather.pop.current")} hint={t("weather.pop.currentHint")}><Switch bind:checked={opts.hover.current} /></Row>
  {#if h.current}
    <Row label={t("weather.iconOpt")}><Switch bind:checked={opts.hover.icon} /></Row>
    <Row label={t("weather.pop.cond")}><Switch bind:checked={opts.hover.cond} /></Row>
    <Row label={t("weather.feelsOpt")}><Switch bind:checked={opts.hover.feels} /></Row>
    <Row label={t("weather.hiLoOpt")}><Switch bind:checked={opts.hover.hiLo} /></Row>
  {/if}
</Group>

<Group title={t("weather.pop.next")}>
  <Row label={t("weather.pop.hourly")}><Switch bind:checked={opts.hover.hourly} /></Row>
  {#if h.hourly}
    <Row label={t("weather.pop.hours")}>
      <Slider bind:value={opts.hover.hours} min={1} max={12} step={1} />
    </Row>
    <Row label={t("weather.pop.hourIcons")}><Switch bind:checked={opts.hover.hourIcons} /></Row>
  {/if}
</Group>

<Note at="free">{t("weather.pop.hint")}</Note>
