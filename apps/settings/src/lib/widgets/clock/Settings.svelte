<script lang="ts">
  // The widget's options (widgets/clock.rs `configure`); the panel's are in PopSettings. Rows that
  // mean nothing with the current choice (seconds without the time…) are hidden, not disabled.
  import { t } from "$lib/i18n.svelte";
  import { Group, Row, Switch, Segmented, Select, Slider, TextField } from "$lib/components";
  import type { SettingsProps } from "../types";
  import type { ClockOpts } from "./index";
  import { ZONES, city } from "./zones";

  let { opts }: SettingsProps<ClockOpts> = $props();

  const zoneOpts = $derived([{ value: "", label: t("clock.none") }, ...ZONES.map((z) => ({ value: z, label: city(z) }))]);
  const noTime = $derived(opts.show === "date");
  const noDate = $derived(opts.show === "time");
</script>

<Group title={t("clock.content")}>
  <Row label={t("clock.show")}>
    <Segmented
      bind:value={opts.show}
      options={[
        { value: "time", label: t("clock.time") },
        { value: "both", label: t("clock.both") },
        { value: "date", label: t("clock.date") },
      ]}
    />
  </Row>
  {#if !noTime}
    <Row label={t("clock.hours")}>
      <Segmented
        bind:value={opts.hours}
        options={[
          { value: "auto", label: t("clock.auto") },
          { value: "12", label: t("clock.h12") },
          { value: "24", label: t("clock.h24") },
        ]}
      />
    </Row>
    <Row label={t("clock.seconds")}><Switch bind:checked={opts.seconds} /></Row>
    <Row label={t("clock.blink")} hint={t("clock.blinkHint")}><Switch bind:checked={opts.blink} /></Row>
  {/if}
</Group>

{#if !noDate}
  <Group title={t("clock.dateTitle")}>
    <Row label={t("clock.dateStyle")}>
      <Select
        bind:value={opts.dateStyle}
        options={[
          { value: "short", label: t("clock.short") },
          { value: "long", label: t("clock.long") },
          { value: "numeric", label: t("clock.numeric") },
          { value: "dayMonth", label: t("clock.dayMonth") },
          { value: "dayMonthNum", label: t("clock.dayMonthNum") },
          { value: "day", label: t("clock.day") },
        ]}
      />
    </Row>
    {#if opts.dateStyle !== "numeric"}
      <Row label={t("clock.weekday")} hint={t("clock.weekdayHint")}>
        <Switch bind:checked={opts.weekday} />
      </Row>
    {/if}
  </Group>
{/if}

<Group title={t("clock.look")}>
  {#if opts.show === "both"}
    <Row label={t("clock.layout")} hint={t("clock.layoutHint")}>
      <Segmented
        bind:value={opts.layout}
        options={[
          { value: "stack", label: t("clock.stack") },
          { value: "stackUp", label: t("clock.stackUp") },
          { value: "inline", label: t("clock.inline") },
        ]}
      />
    </Row>
  {/if}
  {#if !(opts.show === "both" && opts.layout === "inline")}
    <Row label={t("clock.align")}>
      <Segmented
        bind:value={opts.align}
        options={[
          { value: "left", label: t("clock.left") },
          { value: "center", label: t("clock.center") },
          { value: "right", label: t("clock.right") },
        ]}
      />
    </Row>
  {/if}
  {#snippet more()}
    <Row label={t("clock.weight")}>
      <Segmented
        bind:value={opts.weight}
        options={[
          { value: "normal", label: t("clock.normal") },
          { value: "medium", label: t("clock.medium") },
          { value: "bold", label: t("clock.bold") },
        ]}
      />
    </Row>
    <Row label={t("clock.size")}>
      <Slider bind:value={opts.scale} min={0.8} max={1.5} step={0.05} format={(v) => Math.round(v * 100) + "%"} />
    </Row>
    <Row label={t("clock.highlight")}><Switch bind:checked={opts.highlight} /></Row>
  {/snippet}
</Group>

<Group title={t("clock.zoneTitle")}>
  <Row label={t("clock.tz2")} hint={t("clock.tz2Hint")}><Select bind:value={opts.tz2} options={zoneOpts} /></Row>
  {#if opts.tz2}
    <Row label={t("clock.tz2Label")} hint={t("clock.tz2LabelHint")}>
      <TextField bind:value={opts.tz2Label} />
    </Row>
  {/if}
</Group>

{#if !(opts as { popClick?: boolean }).popClick}<!-- else its click opens its panel (Panel tab) -->
<Group title={t("clock.actions")}>
  <Row label={t("clock.click")} hint={t("clock.clickHint")}><Switch bind:checked={opts.click} /></Row>
</Group>
{/if}
