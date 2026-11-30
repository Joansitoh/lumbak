<script lang="ts">
  // The widget's options only (the panel's are in PopSettings).
  import { t } from "$lib/i18n.svelte";
  import { Group, Row, Segmented, Slider, Switch } from "$lib/components";
  import type { SettingsProps } from "../types";
  import type { DisplayOpts } from "./index";

  let { opts }: SettingsProps<DisplayOpts> = $props();
</script>

<Group title={t("display.card")}>
  <Row label={t("display.showValue")}><Switch bind:checked={opts.showValue} /></Row>
  <Row label={t("display.highlight")}><Switch bind:checked={opts.highlight} /></Row>
</Group>

<Group title={t("display.actions")}>
  <Row label={t("display.click")}>
    <Segmented
      bind:value={opts.click}
      options={[
        { value: "settings", label: t("display.clickSettings") },
        { value: "none", label: t("display.clickNone") },
      ]}
    />
  </Row>
  <Row label={t("display.wheel")} hint={t("display.wheelHint")}><Switch bind:checked={opts.wheel} /></Row>
  {#snippet more()}
    <Row label={t("display.wheelAll")} hint={t("display.wheelAllHint")} disabled={!opts.wheel}>
      <Switch bind:checked={opts.wheelAll} disabled={!opts.wheel} />
    </Row>
    <Row label={t("display.wheelStep")} disabled={!opts.wheel}>
      <Slider bind:value={opts.wheelStep} min={1} max={20} step={1} format={(v) => `${v}%`} disabled={!opts.wheel} />
    </Row>
  {/snippet}
</Group>
