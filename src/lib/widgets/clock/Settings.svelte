<script lang="ts">
  import { t } from "$lib/i18n.svelte";
  import { Group, Row, Switch, Segmented, Select, TextField } from "$lib/ui";
  import type { SettingsProps } from "../types";
  import type { ClockOpts } from "./index";

  let { opts }: SettingsProps<ClockOpts> = $props();

  const ZONES = [
    "America/Los_Angeles",
    "America/Denver",
    "America/Chicago",
    "America/New_York",
    "America/Mexico_City",
    "America/Bogota",
    "America/Lima",
    "America/Santiago",
    "America/Argentina/Buenos_Aires",
    "America/Sao_Paulo",
    "Europe/London",
    "Europe/Madrid",
    "Europe/Paris",
    "Europe/Berlin",
    "Europe/Moscow",
    "Africa/Cairo",
    "Asia/Dubai",
    "Asia/Kolkata",
    "Asia/Shanghai",
    "Asia/Singapore",
    "Asia/Tokyo",
    "Australia/Sydney",
    "Pacific/Auckland",
    "UTC",
  ];
  const zoneOpts = $derived([
    { value: "", label: t("clock.none") },
    ...ZONES.map((z) => ({ value: z, label: z.split("/").pop()!.replace(/_/g, " ") })),
  ]);
</script>

<Group>
  <Row label={t("clock.show")}>
    <Segmented
      bind:value={opts.show}
      options={[
        { value: "time", label: t("clock.time") },
        { value: "both", label: t("clock.both") },
        { value: "date", label: t("clock.date") },
      ]}
    />
  </Row>
  <Row label={t("clock.hours")} disabled={opts.show === "date"}>
    <Segmented
      bind:value={opts.hours}
      options={[
        { value: "auto", label: t("clock.auto") },
        { value: "12", label: t("clock.h12") },
        { value: "24", label: t("clock.h24") },
      ]}
    />
  </Row>
  <Row label={t("clock.seconds")} disabled={opts.show === "date"}><Switch bind:checked={opts.seconds} /></Row>
  <Row label={t("clock.dateStyle")} disabled={opts.show === "time"}>
    <Segmented
      bind:value={opts.dateStyle}
      options={[
        { value: "short", label: t("clock.short") },
        { value: "long", label: t("clock.long") },
        { value: "numeric", label: t("clock.numeric") },
      ]}
    />
  </Row>
</Group>

<Group>
  <Row label={t("clock.tz2")}><Select bind:value={opts.tz2} options={zoneOpts} /></Row>
  <Row label={t("clock.tz2Label")} hint={t("clock.tz2LabelHint")} disabled={!opts.tz2}>
    <TextField bind:value={opts.tz2Label} />
  </Row>
</Group>
