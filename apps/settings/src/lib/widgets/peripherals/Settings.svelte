<script lang="ts">
  // The card's options only (the panel's are in PopSettings).
  import { t } from "$lib/i18n.svelte";
  import { Group, Row, Switch } from "$lib/components";
  import type { SettingsProps } from "../types";
  import type { PeripheralsOpts } from "./index";

  let { opts }: SettingsProps<PeripheralsOpts> = $props();
</script>

<Group title={t("peripherals.card")}>
  <Row label={t("peripherals.showValue")}><Switch bind:checked={opts.showValue} /></Row>
  <Row label={t("peripherals.onlyLow")} hint={t("peripherals.onlyLow.hint")}><Switch bind:checked={opts.onlyLow} /></Row>
  <!-- With nothing to read the widget isn't on the bar at all: say why before it looks broken. -->
  <p class="lead">{t("peripherals.which")}</p>
</Group>

<style>
  .lead {
    margin: 0;
    padding: 4px 16px 12px;
    font-size: 12px;
    line-height: 1.35;
    color: var(--text-2);
  }
</style>
