<script lang="ts">
  // The hover panel's parts (`opts.hover`), in the panel's order. Also the tray battery icon's
  // panel (Tray page), which keeps its own copy of these options. widgets/battery.rs reads them.
  import { t } from "$lib/i18n.svelte";
  import { Group, Row, Slider, Switch } from "$lib/components";
  import type { SettingsProps } from "../types";
  import type { BatteryHover, BatteryOpts } from "./index";

  let { opts }: SettingsProps<BatteryOpts> = $props();

  const PARTS = ["status", "bar", "time", "power", "saver", "uptime", "mode", "top", "link"] as const satisfies readonly (keyof BatteryHover)[];
  const HINTS: readonly string[] = ["status", "power", "saver", "uptime", "mode", "top"];
  const empty = $derived(PARTS.every((k) => !opts.hover[k]));
</script>

<Group title={t("battery.panel")}>
  <p class="note">{t("battery.panelHint")}</p>
  {#each PARTS as k (k)}
    <Row label={t(`battery.h.${k}`)} hint={HINTS.includes(k) ? t(`battery.h.${k}.hint`) : undefined}>
      <Switch bind:checked={opts.hover[k]} />
    </Row>
    {#if k === "top" && opts.hover.top}
      <Row label={t("battery.h.topMax")}>
        <Slider bind:value={opts.hover.topMax} min={1} max={8} step={1} />
      </Row>
    {/if}
  {/each}
  {#if empty}
    <p class="note foot">{t("battery.panelEmpty")}</p>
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
