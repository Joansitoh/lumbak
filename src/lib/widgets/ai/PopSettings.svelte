<script lang="ts">
  // The hover popover's options (widgets/ai.rs `pop_view` reads them).
  import { t } from "$lib/i18n.svelte";
  import { Group, Row, Segmented, Switch } from "$lib/ui";
  import type { SettingsProps } from "../types";
  import type { AiOpts } from "./index";

  let { opts }: SettingsProps<AiOpts> = $props();
</script>

<Group title={t("ai.pop.title")}>
  <Row label={t("ai.pop.meters")} hint={t("ai.pop.metersHint")}>
    <Segmented
      bind:value={opts.popMeters}
      options={[
        { value: "all", label: t("ai.pop.all") },
        { value: "main", label: t("ai.pop.main") },
      ]}
    />
  </Row>
  <Row label={t("ai.pop.bars")}><Switch bind:checked={opts.popBars} /></Row>
  <Row label={t("ai.pop.reset")}><Switch bind:checked={opts.popReset} /></Row>
</Group>
