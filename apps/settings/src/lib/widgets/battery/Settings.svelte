<script lang="ts">
  // The card on the bar: what goes beside the battery, a click, the colours. The hover panel's
  // parts are in PopSettings (the "Panel" tab). widgets/battery.rs reads the same options.
  import { t } from "$lib/i18n.svelte";
  import { Group, Row, Segmented, Select, Slider } from "$lib/components";
  import type { SettingsProps } from "../types";
  import type { BatteryOpts } from "./index";

  let { opts }: SettingsProps<BatteryOpts> = $props();

  const opt = <K extends string>(k: string, vals: readonly K[]) => vals.map((v) => ({ value: v, label: t(`battery.${k}.${v}`) }));
  const pct = (v: number) => `${v} %`;
</script>

<Group title={t("battery.card")}>
  <Row label={t("battery.text")} hint={t("battery.text.hint")}>
    <Segmented bind:value={opts.text} options={opt("text", ["pct", "time", "none"] as const)} />
  </Row>
  <Row label={t("battery.click")}>
    <Select bind:value={opts.click} options={opt("click", ["flyout", "settings", "mode", "none"] as const)} />
  </Row>
  <Row label={t("battery.colors")} hint={t("battery.colors.hint")}>
    <Segmented bind:value={opts.colors} options={opt("colors", ["status", "mono"] as const)} />
  </Row>
  {#if opts.colors === "status"}
    <Row label={t("battery.warn")}>
      <Slider bind:value={opts.warn} min={10} max={60} step={5} format={pct} />
    </Row>
    <Row label={t("battery.crit")}>
      <Slider bind:value={opts.crit} min={5} max={40} step={5} format={pct} />
    </Row>
  {/if}
</Group>
