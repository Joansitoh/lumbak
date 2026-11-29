<script lang="ts">
  // Warning thresholds and colors (the widget and the panel each have their own).
  import { t } from "$lib/i18n.svelte";
  import { Group, Row, Segmented, Slider, Switch, ColorPicker } from "$lib/components";
  import type { Look } from "./index";

  let { look, title }: { look: Look; title: string } = $props();
  const auto = $derived(look.colors === "auto");
  const pct = (v: number) => `${v}%`;
  const deg = (v: number) => `${v}°C`;
</script>

{#snippet more()}
  <Row label={t("system.warnUse")}><Slider bind:value={look.warnUse} min={10} max={95} step={5} format={pct} /></Row>
  <Row label={t("system.critUse")}><Slider bind:value={look.critUse} min={10} max={100} step={5} format={pct} /></Row>
  <Row label={t("system.warnTemp")}><Slider bind:value={look.warnTemp} min={30} max={100} step={5} format={deg} /></Row>
  <Row label={t("system.critTemp")}><Slider bind:value={look.critTemp} min={30} max={110} step={5} format={deg} /></Row>
  <Row label={t("system.warnBat")} hint={t("system.bat.hint")}><Slider bind:value={look.warnBat} min={5} max={60} step={5} format={pct} /></Row>
  <Row label={t("system.critBat")}><Slider bind:value={look.critBat} min={1} max={50} step={1} format={pct} /></Row>
  <Row label={t("system.warnColor")}><ColorPicker bind:value={look.warnColor} /></Row>
  <Row label={t("system.critColor")}><ColorPicker bind:value={look.critColor} /></Row>
{/snippet}

<Group {title} more={auto ? more : undefined}>
  <Row label={t("system.colors")} hint={t("system.colors.hint")}>
    <Segmented
      bind:value={look.colors}
      options={[
        { value: "auto", label: t("system.colors.auto") },
        { value: "accent", label: t("system.colors.accent") },
      ]}
    />
  </Row>
  <Row label={t("system.okColor")} hint={t("system.okColor.hint")}>
    <Switch bind:checked={() => look.okColor !== "", (v) => (look.okColor = v ? "#4cd277" : "")} />
    {#if look.okColor !== ""}<ColorPicker bind:value={look.okColor} />{/if}
  </Row>
</Group>
