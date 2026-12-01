<script lang="ts">
  // The tray network icon's look, in the tray and taken out onto the bar alike (the Tray page's
  // editor shows it; its click and hover are the editor's own): what goes beside it. The hover
  // panel's parts are in PopSettings. tray.rs reads it (widgets/network.rs `look`).
  import { t } from "$lib/i18n.svelte";
  import { Group, Row, Segmented } from "$lib/components";
  import type { SettingsProps } from "../types";
  import type { NetworkOpts } from "./index";
  import { enumOpts } from "../shared/util";

  let { opts }: SettingsProps<NetworkOpts> = $props();
</script>

<Group title={t("network.look")}>
  <Row label={t("network.text")} hint={t("network.text.hint")}>
    <Segmented bind:value={opts.text} options={enumOpts("network", "text", ["none", "name"] as const)} />
  </Row>
</Group>
