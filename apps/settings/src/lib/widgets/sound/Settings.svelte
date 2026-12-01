<script lang="ts">
  // The widget's options only (the panel's are in PopSettings). Dependent rows show right under
  // their switch, only while it's on.
  import { t } from "$lib/i18n.svelte";
  import { Group, Row, Segmented, Select, Slider, Switch } from "$lib/components";
  import type { SettingsProps } from "../types";
  import type { SoundOpts } from "./index";

  let { opts }: SettingsProps<SoundOpts> = $props();
</script>

<Group title={t("sound.card")}>
  <Row label={t("sound.icon")}>
    <Segmented
      bind:value={opts.icon}
      options={[
        { value: "waves", label: t("sound.iconWaves") },
        { value: "plain", label: t("sound.iconPlain") },
        { value: "filled", label: t("sound.iconFilled") },
      ]}
    />
  </Row>
  <!-- In the card's order: speaker, slider, percentage, device name, then the mic button. -->
  <Row label={t("sound.showSlider")}><Switch bind:checked={opts.showSlider} /></Row>
  {#if opts.showSlider}
    <Row label={t("sound.sliderWidth")}>
      <Slider bind:value={opts.sliderWidth} min={40} max={200} step={10} format={(v) => `${v} px`} />
    </Row>
  {/if}
  <Row label={t("sound.showValue")}><Switch bind:checked={opts.showValue} /></Row>
  <Row label={t("sound.showDevice")}><Switch bind:checked={opts.showDevice} /></Row>
  <Row label={t("sound.showMic")} hint={t("sound.showMicHint")}><Switch bind:checked={opts.showMic} /></Row>
</Group>

<Group title={t("sound.actions")}>
  <Row label={t("sound.click")}>
    <Select
      bind:value={opts.click}
      options={[
        { value: "mute", label: t("sound.clickMute") },
        { value: "settings", label: t("sound.clickMixer") },
        { value: "none", label: t("sound.clickNone") },
      ]}
    />
  </Row>
  <Row label={t("sound.wheel")} hint={t("sound.wheelHint")}><Switch bind:checked={opts.wheel} /></Row>
  {#if opts.wheel}
    <Row label={t("sound.wheelStep")}>
      <Slider bind:value={opts.wheelStep} min={1} max={20} step={1} format={(v) => `${v}%`} />
    </Row>
  {/if}
</Group>
