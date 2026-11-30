<script lang="ts">
  // The panel's options only (`opts.hover`; widgets/agenda.rs reads them).
  import { t } from "$lib/i18n.svelte";
  import { Group, Row, Switch } from "$lib/components";
  import type { SettingsProps } from "../types";
  import type { AgendaOpts } from "./index";

  let { opts }: SettingsProps<AgendaOpts> = $props();
</script>

<Group title={t("agenda.popDays")}>
  <Row label={t("agenda.tomorrow")}><Switch bind:checked={opts.hover.tomorrow} /></Row>
  <Row label={t("agenda.past")}><Switch bind:checked={opts.hover.past} /></Row>
  <Row label={t("agenda.location")}><Switch bind:checked={opts.hover.location} /></Row>
</Group>
