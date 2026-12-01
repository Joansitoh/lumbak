<script lang="ts">
  // The tray Bluetooth icon's hover panel (`traySystem.bluetooth.opts.hover`), in the panel's
  // order, wherever the icon is. widgets/bluetooth.rs reads them. With all of them off there's no
  // panel (`popEmpty`, which the editor tells).
  import { t } from "$lib/i18n.svelte";
  import { Group, Row, Switch } from "$lib/components";
  import PopRows from "../shared/PopRows.svelte";
  import type { SettingsProps } from "../types";
  import { BLUETOOTH_PARTS, type BluetoothOpts } from "./index";

  let { opts }: SettingsProps<BluetoothOpts> = $props();

  const HINTS: readonly string[] = ["status", "paired"];
</script>

<Group title={t("bluetooth.panel")}>
  {#each BLUETOOTH_PARTS as k (k)}
    <Row label={t(`bluetooth.h.${k}`)} hint={HINTS.includes(k) ? t(`bluetooth.h.${k}.hint`) : undefined}>
      <Switch bind:checked={opts.hover[k]} />
    </Row>
    <!-- The battery is a detail of the device rows: only with some of them listed. -->
    {#if k === "paired" && (opts.hover.devices || opts.hover.paired)}
      <Row label={t("bluetooth.h.battery")} hint={t("bluetooth.h.battery.hint")}>
        <Switch bind:checked={opts.hover.battery} />
      </Row>
      <PopRows bind:value={opts.hover.devRows} min={2} max={8} />
    {/if}
  {/each}
</Group>
