<script lang="ts">
  // The panel's options only: which switches it shows as tiles (`opts.panel`, always in the
  // standard order; widgets/toggles.rs reads it).
  import { t } from "$lib/i18n.svelte";
  import { Group, Row, Switch } from "$lib/components";
  import type { SettingsProps } from "../types";
  import type { TogglesOpts } from "./index";
  import { TOGGLES, type ToggleId } from "./icons";

  let { opts }: SettingsProps<TogglesOpts> = $props();

  function setOn(id: ToggleId, on: boolean) {
    opts.panel = TOGGLES.filter((x) => (x === id ? on : opts.panel.includes(x)));
  }
</script>

<Group title={t("toggles.panel")}>
  <p class="note">{t("toggles.panelHint")}</p>
  {#each TOGGLES as id (id)}
    <Row label={t(`toggles.t.${id}`)} hint={t(`toggles.t.${id}.hint`)}>
      <Switch bind:checked={() => opts.panel.includes(id), (v) => setOn(id, v)} />
    </Row>
  {/each}
  {#if !opts.panel.length}
    <p class="note foot">{t("toggles.panelEmpty")}</p>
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
