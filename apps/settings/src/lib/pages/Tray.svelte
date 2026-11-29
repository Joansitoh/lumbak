<script lang="ts">
  // The notification area: how its row and its hidden-icons panel look.
  import { t } from "$lib/i18n.svelte";
  import { Group } from "$lib/components";
  import Card from "./Card.svelte";
  import { cfg } from "./state.svelte";

  const STYLES = ["modern", "win7"] as const;
</script>

<Group title={t("app.tray.style")}>
  <div class="cards">
    {#each STYLES as st}
      <Card on={cfg.trayStyle === st} name={t(`app.tray.style.${st}`)} onclick={() => (cfg.trayStyle = st)}>
        <span class="tp {st}"><b>{#each Array(6) as _}<i></i>{/each}</b><em></em></span>
      </Card>
    {/each}
  </div>
  <p class="lead">{t("app.tray.style.hint")}</p>
</Group>

<style>
  /* The panel over the bar's end: dark rounded (lumbak) or white in a glass frame (Windows 7). */
  .tp {
    position: absolute;
    inset: 0;
  }
  .tp b {
    position: absolute;
    right: 10px;
    bottom: 14px;
    display: grid;
    grid-template-columns: repeat(3, 9px);
    gap: 4px;
    padding: 5px;
    border-radius: 8px;
    background: #181a22f0;
    border: 1px solid #ffffff22;
  }
  .tp i {
    width: 9px;
    height: 9px;
    border-radius: 2px;
    background: #ffffff8c;
  }
  .tp em {
    position: absolute;
    left: 0;
    right: 0;
    bottom: 0;
    height: 9px;
    background: #0008;
  }
  .win7 b {
    gap: 3px;
    padding: 4px 4px 11px;
    border-radius: 3px;
    background: linear-gradient(#fff 0 calc(100% - 7px), #d6e0ec 0 calc(100% - 6px), #f1f5fb 0);
    border: 2px solid #8fb2d6;
    outline: 1px solid #05121f;
  }
  .win7 i {
    border-radius: 1px;
    background: #4a7fc0;
  }
  .lead {
    margin: 0;
    padding: 0 16px 12px;
    font-size: 12px;
    line-height: 1.35;
    color: var(--text-2);
  }
</style>
