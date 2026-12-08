<script lang="ts">
  // The charms bar (the dock's popups/charms.rs): Windows 8.1's side bar of Search, Start, Devices
  // and Settings. Off by default; Win+C opens it. Which charms it shows, in Windows' order.
  import { t } from "$lib/i18n.svelte";
  import { Group, Note, Row, Switch } from "$lib/components";
  import { slide } from "svelte/transition";
  import { cfg, ms } from "./state.svelte";

  // The dock's `CHARMS` ids. Search and Devices say where they go; Start and Settings say it all.
  const ITEMS = ["search", "start", "devices", "settings"] as const;
  const HINTED: readonly string[] = ["search", "devices"];
  const on = (k: string) => cfg.charmsItems.includes(k);
  const set = (k: string, v: boolean) => (cfg.charmsItems = ITEMS.filter((i) => (i === k ? v : on(i))));
</script>

<Group title={t("app.charms.title")}>
  <Row label={t("app.charms.show")} hint={t("app.charms.show.hint")}>
    <Switch bind:checked={cfg.charms} />
  </Row>
  {#if cfg.charms}
    <div class="items" transition:slide={{ duration: ms(200) }}>
      {#each ITEMS as k}
        <Row label={t(`app.charms.${k}`)} hint={HINTED.includes(k) ? t(`app.charms.${k}.hint`) : undefined}>
          <Switch bind:checked={() => on(k), (v) => set(k, v)} />
        </Row>
      {/each}
      {#if cfg.charmsItems.length === 0}
        <Note at="bottom">{t("app.charms.none")}</Note>
      {/if}
    </div>
  {/if}
</Group>

<style>
  .items {
    border-top: 1px solid var(--line);
  }
</style>
