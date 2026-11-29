<script lang="ts">
  // The panel's options only (`opts.hover`; widgets/display.rs reads them).
  import { t } from "$lib/i18n.svelte";
  import { Group, Row, Switch } from "$lib/components";
  import type { SettingsProps } from "../types";
  import type { DisplayOpts } from "./index";

  let { opts }: SettingsProps<DisplayOpts> = $props();
</script>

<Group title={t("display.pop.controls")}>
  <Row label={t("display.pop.contrast")} hint={t("display.pop.hint")}><Switch bind:checked={opts.hover.contrast} /></Row>
  <Row label={t("display.pop.input")}><Switch bind:checked={opts.hover.input} /></Row>
  <Row label={t("display.pop.refresh")}><Switch bind:checked={opts.hover.refresh} /></Row>
  <Row label={t("display.pop.hdr")}><Switch bind:checked={opts.hover.hdr} /></Row>
  <Row label={t("display.pop.wheel")}><Switch bind:checked={opts.hover.wheel} /></Row>
  {#snippet more()}
    <Row label={t("display.pop.volume")}><Switch bind:checked={opts.hover.volume} /></Row>
    <Row label={t("display.pop.preset")}><Switch bind:checked={opts.hover.preset} /></Row>
    <Row label={t("display.pop.power")} hint={t("display.pop.powerHint")}><Switch bind:checked={opts.hover.power} /></Row>
  {/snippet}
</Group>
