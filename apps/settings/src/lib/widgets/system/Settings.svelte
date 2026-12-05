<script lang="ts">
  // The widget in the dock: which metrics, how each one looks, units and colors.
  import { t } from "$lib/i18n.svelte";
  import { Group, Row, Switch, Segmented, Slider, Select } from "$lib/components";
  import type { SettingsProps } from "../types";
  import { METRICS, type Format, type MetricKey, type SystemOpts } from "./index";
  import MetricList from "./MetricList.svelte";
  import LookGroup from "./LookGroup.svelte";
  import { useMissing } from "./missing.svelte";

  let { opts }: SettingsProps<SystemOpts> = $props();
  const missing = useMissing();

  const FORMATS: Format[] = ["rings", "bars", "text", "graph"];
  const fmtOpts = FORMATS.map((f) => ({ value: f as string, label: t(`system.${f}`) }));
  const styleOf = (k: MetricKey) => opts.styles[k] ?? "";
  const setStyle = (k: MetricKey, v: string) => {
    const next = { ...opts.styles };
    if (v) next[k] = v as Format;
    else delete next[k];
    opts.styles = next;
  };
</script>

<Group title={t("system.show")}>
  <MetricList bind:list={opts.show} all={METRICS} label={(k) => t(`system.metric.${k}`)} why={missing} />
</Group>

<Group title={t("system.look")}>
  <Row label={t("system.format")} hint={t("system.format.hint")}>
    <Segmented bind:value={opts.format} options={fmtOpts as { value: Format; label: string }[]} />
  </Row>
  <Row label={t("system.labels")}><Switch bind:checked={opts.labels} /></Row>
  {#snippet more()}
    <Row label={t("system.spacing")}>
      <Segmented
        bind:value={opts.spacing}
        options={[
          { value: "compact", label: t("system.compact") },
          { value: "normal", label: t("system.normal") },
          { value: "wide", label: t("system.wide") },
        ]}
      />
    </Row>
    {#if opts.format === "graph" || Object.values(opts.styles).includes("graph")}
      <Row label={t("system.history")} hint={t("system.history.hint")}>
        <Slider bind:value={opts.history} min={10} max={60} step={5} format={(v) => t("system.history.fmt", { s: v * 2 })} />
      </Row>
    {/if}
  {/snippet}
</Group>

<Group title={t("system.perMetric")}>
  <!-- "cores" always draws its columns: no format to pick. -->
  {#each opts.show.filter((k) => k !== "cores") as k (k)}
    <Row label={t(`system.metric.${k}`)}>
      <Select
        bind:value={() => styleOf(k), (v) => setStyle(k, v)}
        options={[{ value: "", label: t("system.sameAsAbove") }, ...fmtOpts]}
      />
    </Row>
  {/each}
</Group>

<Group title={t("system.units")}>
  <Row label={t("system.showUnits")} hint={t("system.showUnits.hint")}><Switch bind:checked={opts.units} /></Row>
  {#snippet more()}
    <Row label={t("system.tempUnit")}>
      <Segmented bind:value={opts.tempUnit} options={[{ value: "c", label: "°C" }, { value: "f", label: "°F" }]} />
    </Row>
    <Row label={t("system.netUnit")}>
      <Segmented bind:value={opts.netUnit} options={[{ value: "bytes", label: t("system.bytes") }, { value: "bits", label: t("system.bits") }]} />
    </Row>
    <Row label={t("system.netDir")}>
      <Segmented
        bind:value={opts.netDir}
        options={[
          { value: "down", label: "↓" },
          { value: "up", label: "↑" },
          { value: "total", label: "↕" },
        ]}
      />
    </Row>
  {/snippet}
</Group>

<LookGroup look={opts} title={t("system.colorsTitle")} />
