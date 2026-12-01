<script lang="ts">
  // The panel's options, all in `opts.hover` (widgets/ai.rs `pop_view` reads them). Nothing
  // here touches the widget. Dependent rows show right under their switch, only while it's on.
  import { t } from "$lib/i18n.svelte";
  import { Group, Row, Segmented, Slider, Switch } from "$lib/components";
  import type { AiSource, SettingsProps } from "../types";
  import type { AiOpts } from "./index";

  let { opts }: SettingsProps<AiOpts> = $props();
  const h = $derived(opts.hover);

  // The configured providers, once each; their visibility here is independent from the widget's.
  const providers = $derived([...new Set(opts.sources)] as AiSource[]);
  function setShown(src: AiSource, on: boolean) {
    const i = h.hide.indexOf(src);
    if (on && i >= 0) h.hide.splice(i, 1);
    else if (!on && i < 0) h.hide.push(src);
  }
</script>

<Group title={t("ai.providers")}>
  {#each providers as src (src)}
    <Row label={t(`ai.src.${src}`)}>
      <Switch bind:checked={() => !h.hide.includes(src), (v) => setShown(src, v)} />
    </Row>
  {:else}
    <Row label={t("ai.none")}><span></span></Row>
  {/each}
</Group>

<Group title={t("ai.pop.meters")}>
  <Row label={t("ai.meters")} hint={t("ai.pop.metersHint")}>
    <Segmented
      bind:value={h.meters}
      options={[
        { value: "all", label: t("ai.pop.all") },
        { value: "main", label: t("ai.pop.main") },
        { value: "first", label: t("ai.mFirst") },
        { value: "second", label: t("ai.mSecond") },
      ]}
    />
  </Row>
  <Row label={t("ai.emphasis")}>
    <Segmented
      bind:value={h.emphasis}
      options={[
        { value: "used", label: t("ai.used") },
        { value: "remaining", label: t("ai.remaining") },
      ]}
    />
  </Row>
  <Row label={t("ai.pop.bars")}><Switch bind:checked={h.bars} /></Row>
  {#if h.bars}
    <Row label={t("ai.pop.mark")} hint={t("ai.pop.markHint")}><Switch bind:checked={h.mark} /></Row>
    {#if h.mark}
      <Row label={t("ai.pop.legend")}><Switch bind:checked={h.legend} /></Row>
    {/if}
  {/if}
  <Row label={t("ai.pop.pace")} hint={t("ai.pop.paceHint")}><Switch bind:checked={h.pace} /></Row>
  <Row label={t("ai.showPct")}><Switch bind:checked={h.showPct} /></Row>
  {#snippet more()}
    <Row label={t("ai.pop.errors")} hint={t("ai.pop.errorsHint")}><Switch bind:checked={h.errors} /></Row>
    <Row label={t("ai.showLogo")}><Switch bind:checked={h.showLogo} /></Row>
    <Row label={t("ai.showNames")}><Switch bind:checked={h.showNames} /></Row>
    <Row label={t("ai.pop.updated")} hint={t("ai.pop.updatedHint")}><Switch bind:checked={h.updated} /></Row>
  {/snippet}
</Group>

<Group title={t("ai.reset")}>
  <Row label={t("ai.showReset")}><Switch bind:checked={h.showReset} /></Row>
  {#if h.showReset}
    <Row label={t("ai.resetStyle")}>
      <Segmented
        bind:value={h.resetStyle}
        options={[
          { value: "relative", label: t("ai.relative") },
          { value: "absolute", label: t("ai.absolute") },
        ]}
      />
    </Row>
  {/if}
</Group>

<Group title={t("ai.colors")}>
  <Row label={t("ai.color")} hint={t("ai.colorHint")}>
    <Segmented
      bind:value={h.color}
      options={[
        { value: "threshold", label: t("ai.cThreshold") },
        { value: "accent", label: t("ai.cAccent") },
        { value: "provider", label: t("ai.cProvider") },
      ]}
    />
  </Row>
  {#if h.color === "threshold"}
    <Row label={t("ai.warnAt")}>
      <Slider bind:value={h.warnAt} min={0} max={100} step={5} format={(v) => `${v}%`} />
    </Row>
    <Row label={t("ai.critAt")}>
      <Slider bind:value={h.critAt} min={0} max={100} step={5} format={(v) => `${v}%`} />
    </Row>
  {/if}
</Group>

<Group title={t("ai.pop.layout")}>
  <Row label={t("ai.pop.compact")} hint={t("ai.pop.compactHint")}><Switch bind:checked={h.compact} /></Row>
  {#snippet more()}
    <Row label={t("ai.pop.width")}>
      <Slider bind:value={h.width} min={240} max={420} step={10} format={(v) => `${v} px`} />
    </Row>
  {/snippet}
</Group>
