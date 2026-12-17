<script lang="ts">
  // The charms bar's options (the dock's popups/charms.rs): which charms Windows 8.1's side bar
  // shows, in Windows' order. Its switch (`charms`, off by default; Win+C opens it) is its card's
  // on the Features page (Features.svelte), which unfolds these.
  import { t } from "$lib/i18n.svelte";
  import { Note, Row, Switch } from "$lib/components";
  import { cfg } from "./state.svelte";

  // The dock's `CHARMS` ids. Search and Devices say where they go; Start and Settings say it all.
  const ITEMS = ["search", "start", "devices", "settings"] as const;
  const HINTED: readonly string[] = ["search", "devices"];
  const on = (k: string) => cfg.charmsItems.includes(k);
  const set = (k: string, v: boolean) => (cfg.charmsItems = ITEMS.filter((i) => (i === k ? v : on(i))));
</script>

{#each ITEMS as k}
  <Row label={t(`app.charms.${k}`)} hint={HINTED.includes(k) ? t(`app.charms.${k}.hint`) : undefined}>
    <Switch bind:checked={() => on(k), (v) => set(k, v)} />
  </Row>
{/each}
{#if cfg.charmsItems.length === 0}
  <Note at="bottom">{t("app.charms.none")}</Note>
{/if}
