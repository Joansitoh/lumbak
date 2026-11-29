<script lang="ts">
  // The panel's options, `opts.hover` (widgets/clock.rs `pop`). None of them touches the widget.
  import { untrack } from "svelte";
  import { t } from "$lib/i18n.svelte";
  import { Group, Row, Segmented, Select, Slider, Switch, TextField, ColorPicker, Button } from "$lib/components";
  import type { SettingsProps } from "../types";
  import type { ClockOpts } from "./index";
  import { ZONES, city } from "./zones";

  let { opts }: SettingsProps<ClockOpts> = $props();
  const h = $derived(opts.hover);

  const zoneOpts = ZONES.map((z) => ({ value: z, label: city(z) }));
  const hasTime = $derived(h.time || h.zones.length > 0);
  const addZone = () => h.zones.push({ tz: "America/New_York", label: "" });
  // The picker's colour; it is only written to the options while "custom" is on.
  let tc = $state(untrack(() => opts.hover.todayColor) || "#4f9dff");
  $effect(() => {
    if (opts.hover.todayColor && opts.hover.todayColor !== tc) opts.hover.todayColor = tc;
  });
</script>

<Group title={t("clock.pop.dateTime")}>
  <Row label={t("clock.pop.dateLine")}>
    <Select
      bind:value={h.dateLine}
      options={[
        { value: "none", label: t("clock.none") },
        { value: "short", label: t("clock.short") },
        { value: "long", label: t("clock.long") },
        { value: "numeric", label: t("clock.numeric") },
      ]}
    />
  </Row>
  <Row label={t("clock.pop.time")}><Switch bind:checked={h.time} /></Row>
  {#snippet more()}
    <Row label={t("clock.hours")} disabled={!hasTime}>
      <Segmented
        bind:value={h.hours}
        options={[
          { value: "auto", label: t("clock.auto") },
          { value: "12", label: t("clock.h12") },
          { value: "24", label: t("clock.h24") },
        ]}
      />
    </Row>
    <Row label={t("clock.seconds")} hint={t("clock.pop.secondsHint")} disabled={!hasTime}>
      <Switch bind:checked={h.seconds} />
    </Row>
  {/snippet}
</Group>

<Group title={t("clock.pop.calendar")}>
  <Row label={t("clock.pop.showCalendar")}><Switch bind:checked={h.calendar} /></Row>
  <Row label={t("clock.pop.title")} disabled={!h.calendar}><Switch bind:checked={h.title} /></Row>
  {#snippet more()}
    <Row label={t("clock.pop.weekNumbers")} disabled={!h.calendar}><Switch bind:checked={h.weekNumbers} /></Row>
    <Row label={t("clock.pop.firstDay")} disabled={!h.calendar}>
      <Select
        bind:value={h.firstDay}
        options={[
          { value: "auto", label: t("clock.auto") },
          { value: "mon", label: t("clock.pop.mon") },
          { value: "sun", label: t("clock.pop.sun") },
          { value: "sat", label: t("clock.pop.sat") },
        ]}
      />
    </Row>
    <Row label={t("clock.pop.today")} disabled={!h.calendar}><Switch bind:checked={h.highlightToday} /></Row>
    <Row label={t("clock.pop.todayColor")} disabled={!h.calendar || !h.highlightToday}>
      <Segmented
        bind:value={() => (h.todayColor ? "custom" : "accent"), (v) => (h.todayColor = v === "custom" ? tc : "")}
        options={[
          { value: "accent", label: t("clock.pop.accent") },
          { value: "custom", label: t("clock.pop.custom") },
        ]}
      />
      {#if h.todayColor}<ColorPicker bind:value={tc} />{/if}
    </Row>
    <Row label={t("clock.pop.weekends")} disabled={!h.calendar}><Switch bind:checked={h.dimWeekends} /></Row>
  {/snippet}
</Group>

<Group title={t("clock.pop.zones")}>
  {#each h.zones as z, i (i)}
    <Row label={t("clock.pop.zone", { n: i + 1 })}>
      <Select bind:value={z.tz} options={zoneOpts} />
      <TextField bind:value={z.label} placeholder={city(z.tz)} />
      <Button variant="ghost" onclick={() => h.zones.splice(i, 1)}>{t("clock.pop.remove")}</Button>
    </Row>
  {/each}
  <Row label={t("clock.pop.addZone")} hint={t("clock.pop.zonesHint")}>
    <Button disabled={h.zones.length >= 5} onclick={addZone}>{t("clock.pop.add")}</Button>
  </Row>
</Group>

<Group title={t("clock.pop.extras")}>
  <Row label={t("clock.pop.weekNumber")}><Switch bind:checked={h.weekNumber} /></Row>
  <Row label={t("clock.pop.dayOfYear")}><Switch bind:checked={h.dayOfYear} /></Row>
  <Row label={t("clock.pop.progress")} hint={t("clock.pop.progressHint")}><Switch bind:checked={h.progress} /></Row>
</Group>

<Group title={t("clock.pop.look")}>
  <Row label={t("clock.size")}>
    <Slider bind:value={h.scale} min={0.8} max={1.4} step={0.05} format={(v) => Math.round(v * 100) + "%"} />
  </Row>
</Group>
