<script lang="ts">
  // The tray battery icon's hover panel (`traySystem.power.opts.hover`), in the panel's order,
  // wherever the icon is. widgets/battery.rs reads them.
  // With all of them off there's no panel (`popEmpty`, which the editor tells).
  import { t } from "$lib/i18n.svelte";
  import { Group, Row, Slider, Switch } from "$lib/components";
  import type { SettingsProps } from "../types";
  import { BATTERY_PARTS, type BatteryOpts } from "./index";

  let { opts }: SettingsProps<BatteryOpts> = $props();

  const HINTS: readonly string[] = ["status", "power", "saver", "uptime", "mode", "top"];
</script>

<Group title={t("battery.panel")}>
  {#each BATTERY_PARTS as k (k)}
    <Row label={t(`battery.h.${k}`)} hint={HINTS.includes(k) ? t(`battery.h.${k}.hint`) : undefined}>
      <Switch bind:checked={opts.hover[k]} />
    </Row>
    {#if k === "top" && opts.hover.top}
      <Row label={t("battery.h.topMax")}>
        <Slider bind:value={opts.hover.topMax} min={1} max={12} step={1} />
      </Row>
      <Row label={t("battery.h.topRows")} hint={t("battery.h.topRows.hint")}>
        <Slider bind:value={opts.hover.topRows} min={2} max={8} step={1} />
      </Row>
    {/if}
  {/each}
</Group>
