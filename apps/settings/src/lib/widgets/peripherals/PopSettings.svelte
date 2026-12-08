<script lang="ts">
  // The panel's parts (`opts.hover`), in the panel's order; widgets/peripherals.rs reads them. With
  // all of them off there's no panel (`popEmpty`, which the editor tells).
  import { t } from "$lib/i18n.svelte";
  import { Group, Row, Switch } from "$lib/components";
  import type { SettingsProps } from "../types";
  import type { PeripheralsOpts } from "./index";

  let { opts }: SettingsProps<PeripheralsOpts> = $props();
</script>

<Group title={t("peripherals.panel")}>
  <Row label={t("peripherals.h.devices")} hint={t("peripherals.h.devices.hint")}><Switch bind:checked={opts.hover.devices} /></Row>
  <Row label={t("peripherals.h.link")}><Switch bind:checked={opts.hover.link} /></Row>
</Group>
