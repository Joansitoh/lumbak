<script lang="ts">
  // The panel's options only (`opts.hover`; widgets/sound.rs reads them). Each part of the panel
  // can be hidden; the "click to …" switches only decide whether that part reacts.
  import { t } from "$lib/i18n.svelte";
  import { Group, Row, Slider, Switch } from "$lib/components";
  import type { SettingsProps } from "../types";
  import type { SoundOpts } from "./index";

  let { opts }: SettingsProps<SoundOpts> = $props();
  const h = $derived(opts.hover);
</script>

<Group title={t("sound.pop.master")}>
  <Row label={t("sound.pop.slider")}><Switch bind:checked={opts.hover.slider} /></Row>
  <Row label={t("sound.pop.value")}><Switch bind:checked={opts.hover.value} /></Row>
  <Row label={t("sound.pop.mute")} hint={t("sound.pop.masterHint")}><Switch bind:checked={opts.hover.mute} /></Row>
  <Row label={t("sound.pop.wheel")} hint={t("sound.pop.wheelHint")}><Switch bind:checked={opts.hover.wheel} /></Row>
  {#snippet more()}
    <Row label={t("sound.wheelStep")} disabled={!h.wheel}>
      <Slider bind:value={opts.hover.wheelStep} min={1} max={20} step={1} format={(v) => `${v}%`} disabled={!h.wheel} />
    </Row>
  {/snippet}
</Group>

<Group title={t("sound.pop.devices")}>
  <Row label={t("sound.pop.head")} hint={t("sound.pop.headHint")}><Switch bind:checked={opts.hover.head} /></Row>
  <Row label={t("sound.pop.output")} hint={t("sound.pop.outputHint")}><Switch bind:checked={opts.hover.devices} /></Row>
  <Row label={t("sound.pop.mic")} hint={t("sound.pop.micHint")}><Switch bind:checked={opts.hover.mic} /></Row>
</Group>

<Group title={t("sound.apps")}>
  <Row label={t("sound.pop.apps")}><Switch bind:checked={opts.hover.apps} /></Row>
  <Row label={t("sound.pop.appValue")} disabled={!h.apps}><Switch bind:checked={opts.hover.appValue} disabled={!h.apps} /></Row>
  <Row label={t("sound.pop.appMute")} disabled={!h.apps}><Switch bind:checked={opts.hover.appMute} disabled={!h.apps} /></Row>
  {#snippet more()}
    <Row label={t("sound.pop.appsMax")} hint={t("sound.pop.appsMaxHint")} disabled={!h.apps}>
      <Slider bind:value={opts.hover.appsMax} min={0} max={12} step={1} format={(v) => (v ? String(v) : t("sound.pop.all"))} disabled={!h.apps} />
    </Row>
  {/snippet}
</Group>
