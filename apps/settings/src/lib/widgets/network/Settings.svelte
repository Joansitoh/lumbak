<script lang="ts">
  // The card on the bar: what goes beside the icon and a click. The hover panel's parts are in
  // PopSettings (the "Panel" tab). widgets/network.rs reads the same options.
  import { t } from "$lib/i18n.svelte";
  import { Group, Row, Segmented, Select } from "$lib/components";
  import type { SettingsProps } from "../types";
  import type { NetworkOpts } from "./index";
  import { enumOpts } from "../shared/util";

  let { opts }: SettingsProps<NetworkOpts> = $props();
</script>

<Group title={t("network.card")}>
  <Row label={t("network.text")}>
    <Segmented bind:value={opts.text} options={enumOpts("network", "text", ["name", "speed", "none"] as const)} />
  </Row>
</Group>

<Group title={t("network.actions")}>
  <Row label={t("network.click")}>
    <Select bind:value={opts.click} options={enumOpts("network", "click", ["flyout", "networks", "settings", "none"] as const)} />
  </Row>
</Group>
