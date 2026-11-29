<script lang="ts">
  // The panel: its own metrics (not tied to the widget), block style, details and colors.
  import { t } from "$lib/i18n.svelte";
  import { Group, Row, Switch, Segmented, Slider } from "$lib/components";
  import type { SettingsProps } from "../types";
  import { FOOTER, METRICS, type SystemOpts } from "./index";
  import MetricList from "./MetricList.svelte";
  import LookGroup from "./LookGroup.svelte";
  import { useMissing } from "./missing.svelte";

  let { opts }: SettingsProps<SystemOpts> = $props();
  const h = $derived(opts.hover);
  const missing = useMissing();
  const graph = $derived(h.style === "graph");
</script>

<Group title={t("system.pop.tiles")}>
  <MetricList bind:list={opts.hover.metrics} all={METRICS} label={(k) => t(`system.metric.${k}`)} why={missing} />
</Group>

<Group title={t("system.pop.look")}>
  <Row label={t("system.pop.style")}>
    <Segmented
      bind:value={opts.hover.style}
      options={[
        { value: "graph", label: t("system.graph") },
        { value: "bar", label: t("system.bars") },
        { value: "number", label: t("system.number") },
      ]}
    />
  </Row>
  <Row label={t("system.labels")}><Switch bind:checked={opts.hover.labels} /></Row>
  {#snippet more()}
    {#if graph}
      <Row label={t("system.history")} hint={t("system.history.hint")}>
        <Slider bind:value={opts.hover.history} min={10} max={60} step={5} format={(v) => t("system.history.fmt", { s: v * 2 })} />
      </Row>
    {/if}
    <Row label={t("system.pop.columns")}>
      <Segmented
        bind:value={opts.hover.columns}
        options={[
          { value: 0, label: t("system.auto") },
          { value: 1, label: "1" },
          { value: 2, label: "2" },
          { value: 3, label: "3" },
        ]}
      />
    </Row>
    <Row label={t("system.pop.precision")}>
      <Segmented bind:value={opts.hover.precision} options={[{ value: 0, label: "12%" }, { value: 1, label: "12.3%" }]} />
    </Row>
  {/snippet}
</Group>

<Group title={t("system.pop.details")} >
  <Row label={t("system.pop.detTemp")}><Switch bind:checked={opts.hover.detTemp} /></Row>
  <Row label={t("system.pop.detUsed")}><Switch bind:checked={opts.hover.detUsed} /></Row>
  <Row label={t("system.pop.detDisk")}>
    <Segmented
      bind:value={opts.hover.detDisk}
      options={[
        { value: "pct", label: t("system.pop.diskPct") },
        { value: "free", label: t("system.pop.diskFree") },
        { value: "off", label: t("system.off") },
      ]}
    />
  </Row>
  <Row label={t("system.pop.detNetUp")}><Switch bind:checked={opts.hover.detNetUp} /></Row>
  <Row label={t("system.pop.detCharging")}><Switch bind:checked={opts.hover.detCharging} /></Row>
</Group>

<Group title={t("system.pop.footer")}>
  <MetricList bind:list={opts.hover.footer} all={FOOTER} label={(k) => t(`system.foot.${k}`)} />
</Group>

<Group title={t("system.units")}>
  <Row label={t("system.showUnits")} hint={t("system.showUnits.hint")}><Switch bind:checked={opts.hover.units} /></Row>
  {#snippet more()}
    <Row label={t("system.tempUnit")}>
      <Segmented bind:value={opts.hover.tempUnit} options={[{ value: "c", label: "°C" }, { value: "f", label: "°F" }]} />
    </Row>
    <Row label={t("system.netUnit")}>
      <Segmented bind:value={opts.hover.netUnit} options={[{ value: "bytes", label: t("system.bytes") }, { value: "bits", label: t("system.bits") }]} />
    </Row>
  {/snippet}
</Group>

<LookGroup look={opts.hover} title={t("system.colorsTitle")} />
