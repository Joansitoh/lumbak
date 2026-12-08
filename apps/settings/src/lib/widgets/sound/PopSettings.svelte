<script lang="ts">
  // The tray volume icon's panel (`traySystem.volume.opts.hover`, wherever the icon is;
  // widgets/sound.rs reads them), in the panel's order:
  // the output dropdown (or the device in use), the volume (speaker, number, slider), the mic, the
  // mixer, the footer's link.
  // Each part can be hidden (with all of them off there's no panel: `popEmpty`); the "click to …"
  // switches only decide whether that part reacts. Dependent rows show only while their switch is on.
  import { t } from "$lib/i18n.svelte";
  import { Group, Row, Slider, Switch } from "$lib/components";
  import type { SettingsProps } from "../types";
  import type { SoundOpts } from "./index";

  let { opts }: SettingsProps<SoundOpts> = $props();
  const h = $derived(opts.hover);
</script>

<Group title={t("sound.pop.main")}>
  <Row label={t("sound.pop.output")} hint={t("sound.pop.outputHint")}><Switch bind:checked={opts.hover.devices} /></Row>
  <Row label={t("sound.pop.head")} hint={t("sound.pop.headHint")}><Switch bind:checked={opts.hover.head} /></Row>
  <Row label={t("sound.pop.mute")}><Switch bind:checked={opts.hover.mute} /></Row>
  <Row label={t("sound.pop.value")}><Switch bind:checked={opts.hover.value} /></Row>
  <Row label={t("sound.pop.slider")} hint={t("sound.pop.masterHint")}><Switch bind:checked={opts.hover.slider} /></Row>
  <Row label={t("sound.pop.mic")} hint={t("sound.pop.micHint")}><Switch bind:checked={opts.hover.mic} /></Row>
  <Row label={t("sound.pop.wheel")} hint={t("sound.pop.wheelHint")}><Switch bind:checked={opts.hover.wheel} /></Row>
  {#if h.wheel}
    <Row label={t("sound.wheelStep")}>
      <Slider bind:value={opts.hover.wheelStep} min={1} max={20} step={1} format={(v) => `${v}%`} />
    </Row>
  {/if}
</Group>

<Group title={t("sound.apps")}>
  <Row label={t("sound.pop.apps")}><Switch bind:checked={opts.hover.apps} /></Row>
  {#if h.apps}
    <Row label={t("sound.pop.appMute")}><Switch bind:checked={opts.hover.appMute} /></Row>
    <Row label={t("sound.pop.appValue")}><Switch bind:checked={opts.hover.appValue} /></Row>
    <Row label={t("sound.pop.appsMax")} hint={t("sound.pop.appsMaxHint")}>
      <Slider bind:value={opts.hover.appsMax} min={0} max={12} step={1} format={(v) => (v ? String(v) : t("sound.pop.all"))} />
    </Row>
    <Row label={t("sound.pop.rows")} hint={t("sound.pop.rowsHint")}>
      <Slider bind:value={opts.hover.appsRows} min={2} max={12} step={1} />
    </Row>
  {/if}
  <Row label={t("sound.pop.link")}><Switch bind:checked={opts.hover.link} /></Row>
</Group>
