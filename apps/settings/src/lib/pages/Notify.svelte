<script lang="ts">
  // What a click on the clock or the notifications bell opens: Windows' panel or lumbak's own
  // (the dock's popups/notify.rs). Cards like the Start menu's (Start.svelte).
  import { t } from "$lib/i18n.svelte";
  import { Group, Row, Segmented, Switch } from "$lib/components";
  import { slide } from "svelte/transition";
  import Card from "./Card.svelte";
  import { cfg, ms } from "./state.svelte";

  const PANELS = ["windows", "lumbak"] as const;
</script>

<Group title={t("app.notify.panel")}>
  <div class="cards">
    {#each PANELS as p}
      <Card on={cfg.notifyPanel === p} name={t(`app.notify.panel.${p}`)} onclick={() => (cfg.notifyPanel = p)}>
        <span class="np {p}" class:left={p === "lumbak" && cfg.notifySide === "left"}>
          <b><u></u><i></i><i></i></b>
          {#if p === "windows" || cfg.notifyCalendar}<b class="cal"><em></em></b>{/if}
        </span>
        {#snippet tags()}
          {#if p === "windows"}<span class="tag">{t("app.start.menu.system")}</span>{/if}
        {/snippet}
      </Card>
    {/each}
  </div>
  <p class="lead">{t(cfg.notifyPanel === "lumbak" ? "app.notify.panel.hintLumbak" : "app.notify.panel.hintWindows")}</p>
  {#if cfg.notifyPanel === "lumbak"}
    <div transition:slide={{ duration: ms(200) }}>
      <Row label={t("app.notify.side")}>
        <Segmented
          bind:value={cfg.notifySide}
          options={[
            { value: "right", label: t("app.notify.side.right") },
            { value: "left", label: t("app.notify.side.left") },
          ]}
        />
      </Row>
      <Row label={t("app.notify.from")}>
        <Segmented
          bind:value={cfg.notifyFrom}
          options={[
            { value: "bar", label: t("app.notify.from.bar") },
            { value: "edge", label: t("app.notify.from.edge") },
          ]}
        />
      </Row>
      <Row label={t("app.notify.calendar")}>
        <Switch bind:checked={cfg.notifyCalendar} />
      </Row>
    </div>
  {/if}
</Group>

<style>
  .lead {
    margin: 0;
    padding: 0 16px 12px;
    font-size: 12px;
    line-height: 1.35;
    color: var(--text-2);
  }
  /* Two little cards at the bottom right of the wallpaper: the notifications, the month. */
  .np {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    align-items: flex-end;
    justify-content: flex-end;
    gap: 3px;
    padding: 5px 6px;
  }
  .np.left {
    align-items: flex-start;
  }
  .np b {
    display: flex;
    flex-direction: column;
    gap: 3px;
    box-sizing: border-box;
    width: 40px;
    padding: 4px;
    border: 1px solid rgb(255 255 255 / 0.3);
    border-radius: 4px;
    background: rgb(30 31 38 / 0.85);
    transition: opacity 0.2s ease-out;
  }
  .np.windows b {
    border-color: rgb(255 255 255 / 0.12);
    background: rgb(44 44 44 / 0.92);
    border-radius: 3px;
  }
  .np u {
    display: block;
    width: 60%;
    height: 3px;
    border-radius: 2px;
    background: rgb(255 255 255 / 0.6);
  }
  .np i {
    display: block;
    height: 6px;
    border-radius: 2px;
    background: rgb(255 255 255 / 0.14);
  }
  .np.lumbak i {
    background: color-mix(in srgb, var(--accent) 35%, transparent);
  }
  .np .cal {
    height: 18px;
  }
  .np em {
    display: block;
    width: 5px;
    height: 5px;
    margin: 3px auto 0;
    border-radius: 50%;
    background: var(--accent);
  }
  .np.windows em {
    background: #4cc2ff;
  }
</style>
