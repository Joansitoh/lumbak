<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { t } from "$lib/i18n.svelte";
  import { Group, Row, Switch, Segmented } from "$lib/ui";
  import type { SettingsProps, SystemStats } from "../types";
  import { CARDS, METRICS, type CardKey, type MetricKey, type SystemOpts } from "./index";

  let { opts }: SettingsProps<SystemOpts> = $props();

  // What this PC has (no battery on desktops, no temperature sensor without a driver…).
  let s = $state<SystemStats | null>(null);
  $effect(() => {
    invoke<SystemStats>("system_stats", { want: ["gpu", "temp"] }).then((v) => (s = v), () => {});
  });
  const missing = (k: MetricKey): string | null => {
    if (!s) return null;
    if (k === "battery" && s.battery == null) return t("system.missing.battery");
    if (k === "cpuTemp" && s.cpuTemp == null) return t("system.missing.cpuTemp");
    if (k === "gpuTemp" && s.gpuTemp == null) return t("system.missing.sensor");
    if ((k === "gpu" || k === "gpuMem") && s.gpuMemTotal == null) return t("system.missing.gpu");
    return null;
  };

  const toggle = (k: MetricKey, on: boolean) =>
    (opts.show = on ? [...opts.show.filter((x) => x !== k), k] : opts.show.filter((x) => x !== k));
  const toggleCard = (k: CardKey, on: boolean) =>
    (opts.cards = on ? [...opts.cards.filter((x) => x !== k), k] : opts.cards.filter((x) => x !== k));
</script>

<Group title={t("system.show")}>
  {#each METRICS as k (k)}
    {@const why = missing(k)}
    <Row label={t(`system.metric.${k}`)} hint={why ?? undefined} disabled={!!why}>
      <Switch bind:checked={() => opts.show.includes(k), (on) => toggle(k, on)} disabled={!!why} />
    </Row>
  {/each}
</Group>

<Group title={t("system.cards")}>
  <Row label={t("system.cardStyle")}>
    <Segmented
      bind:value={opts.cardStyle}
      options={[
        { value: "graph", label: t("system.graph") },
        { value: "bar", label: t("system.bars") },
      ]}
    />
  </Row>
  {#each CARDS as k (k)}
    <Row label={t(`system.card.${k}`)}>
      <Switch bind:checked={() => opts.cards.includes(k), (on) => toggleCard(k, on)} />
    </Row>
  {/each}
</Group>

<Group>
  <Row label={t("system.format")} hint={t("system.format.hint")}>
    <Segmented
      bind:value={opts.format}
      options={[
        { value: "rings", label: t("system.rings") },
        { value: "bars", label: t("system.bars") },
        { value: "text", label: t("system.text") },
        { value: "graph", label: t("system.graph") },
      ]}
    />
  </Row>
</Group>
