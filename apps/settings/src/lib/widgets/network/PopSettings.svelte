<script lang="ts">
  // The hover panel's parts (`opts.hover`). Also the tray network icon's panel (Tray page), which
  // keeps its own copy of these options. widgets/network.rs reads them. With all of them off
  // there's no panel (`popEmpty`, which the editor tells).
  import { t } from "$lib/i18n.svelte";
  import { Group, Row, Switch } from "$lib/components";
  import type { SettingsProps } from "../types";
  import { NETWORK_PARTS, type NetworkOpts } from "./index";

  let { opts }: SettingsProps<NetworkOpts> = $props();

  const HINTS: readonly string[] = ["status", "speed", "wifi", "networks"];
</script>

<Group title={t("network.panel")}>
  {#each NETWORK_PARTS as k (k)}
    <Row label={t(`network.h.${k}`)} hint={HINTS.includes(k) ? t(`network.h.${k}.hint`) : undefined}>
      <Switch bind:checked={opts.hover[k]} />
    </Row>
  {/each}
</Group>
