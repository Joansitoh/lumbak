<script lang="ts">
  // The widget's options only (the panel's are in PopSettings). The wheel's options show right
  // under its switch, only while it's on.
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
  {#if !(opts as { popClick?: boolean }).popClick}<!-- else its click opens its panel (Panel tab) -->
  <Row label={t("display.click")}>
    <Segmented
      bind:value={opts.click}
      options={[
        { value: "settings", label: t("display.clickSettings") },
        { value: "none", label: t("display.clickNone") },
      ]}
    />
  </Row>
  {/if}
  <Row label={t("display.wheel")} hint={t("display.wheelHint")}><Switch bind:checked={opts.wheel} /></Row>
  {#if opts.wheel}
    <Row label={t("display.wheelAll")} hint={t("display.wheelAllHint")}>
      <Switch bind:checked={opts.wheelAll} />
    </Row>
    <Row label={t("display.wheelStep")}>
      <Slider bind:value={opts.wheelStep} min={1} max={20} step={1} format={(v) => `${v}%`} />
    </Row>
  {/if}
</Group>
