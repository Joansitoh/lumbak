<script lang="ts">
  // The tray battery icon's look, in the tray and taken out onto the bar alike (the Tray page's
  // editor shows it; its click and hover are the editor's own): what goes with it and its colours.
  // The hover panel's parts are in PopSettings. widgets/battery.rs and sysicons.rs read them.
  import { t } from "$lib/i18n.svelte";
  import { Group, Row, Segmented, Select, Slider } from "$lib/components";
  import type { SettingsProps } from "../types";
  import type { BatteryOpts } from "./index";
  import { enumOpts } from "../shared/util";

  let { opts }: SettingsProps<BatteryOpts> = $props();

  const pct = (v: number) => `${v} %`;
</script>

<Group title={t("battery.look")}>
  <Row label={t("battery.text")} hint={opts.text === "time" ? t("battery.text.hint") : undefined}>
    <Select bind:value={opts.text} options={enumOpts("battery", "text", ["none", "inside", "beside", "time"] as const)} />
  </Row>
  <Row label={t("battery.colors")} hint={t(`battery.colors.hint.${opts.colors}`)}>
    <Segmented bind:value={opts.colors} options={enumOpts("battery", "colors", ["auto", "level", "mono"] as const)} />
  </Row>
  <!-- In the order the colours come as it drains: amber, then red. -->
  {#if opts.colors === "level"}
    <Row label={t("battery.warn")}>
      <Slider bind:value={opts.warn} min={10} max={60} step={5} format={pct} />
    </Row>
  {/if}
  {#if opts.colors !== "mono"}
    <Row label={t("battery.crit")}>
      <Slider bind:value={opts.crit} min={5} max={40} step={5} format={pct} />
    </Row>
  {/if}
</Group>
