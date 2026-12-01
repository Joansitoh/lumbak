<script lang="ts">
  // The hover panel's parts (`opts.hover`). Also the tray network icon's panel (Tray page), which
  // keeps its own copy of these options. widgets/network.rs reads them.
  import { t } from "$lib/i18n.svelte";
  import { Group, Row, Switch } from "$lib/components";
  import type { SettingsProps } from "../types";
  import type { NetworkHover, NetworkOpts } from "./index";

  let { opts }: SettingsProps<NetworkOpts> = $props();

  const PARTS = ["status", "ip", "speed", "wifi", "networks", "link"] as const satisfies readonly (keyof NetworkHover)[];
  const HINTS: readonly string[] = ["status", "speed", "wifi", "networks"];
  const empty = $derived(PARTS.every((k) => !opts.hover[k]));
</script>

<Group title={t("network.panel")}>
  <p class="note">{t("network.panelHint")}</p>
  {#each PARTS as k (k)}
    <Row label={t(`network.h.${k}`)} hint={HINTS.includes(k) ? t(`network.h.${k}.hint`) : undefined}>
      <Switch bind:checked={opts.hover[k]} />
    </Row>
  {/each}
  {#if empty}
    <p class="note foot">{t("network.panelEmpty")}</p>
  {/if}
</Group>

<style>
  .note {
    margin: 0;
    padding: 12px 16px;
    font-size: 12px;
    color: var(--text-2);
    border-bottom: 1px solid var(--line);
  }
  .note.foot {
    border-bottom: 0;
    border-top: 1px solid var(--line);
    color: #f0b44c;
  }
</style>
