<script lang="ts">
  // The notification area: how its row and its hidden-icons panel look.
  import { t } from "$lib/i18n.svelte";
  import { Group, Row, Segmented, Select, Slider, Switch, TextField } from "$lib/components";
  import type { SysIcon } from "$lib/settings";
  import Card from "./Card.svelte";
  import { cfg } from "./state.svelte";

  const STYLES = ["modern", "win7"] as const;
  const px = (v: number) => (v === 0 ? t("app.tray.iconSize.auto") : `${v} px`);
  const cols = (v: number) => (v === 0 ? t("app.tray.cols.auto") : String(v));

  // Windows' own icons and the clicks each one can take.
  const BASIC = ["flyout", "settings", "none", "custom"];
  const ICONS = [
    { k: "volume", clicks: ["flyout", "mute", "micmute", "mixer", "outputs", "settings", "none", "custom"] },
    { k: "network", clicks: BASIC },
    { k: "power", clicks: BASIC },
    { k: "hardware", clicks: [] as string[] },
  ];
  const get = (k: string): SysIcon => cfg.traySystem[k] ?? { show: true, click: "flyout", command: "" };
  const set = (k: string, patch: Partial<SysIcon>) => (cfg.traySystem = { ...cfg.traySystem, [k]: { ...get(k), ...patch } });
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

<Group title={t("app.tray.icons")}>
  <Row label={t("app.tray.iconSize")}>
    <Slider bind:value={cfg.trayIconSize} min={0} max={28} step={2} format={px} />
  </Row>
  <Row label={t("app.tray.cols")}>
    <Slider bind:value={cfg.trayCols} min={0} max={8} format={cols} />
  </Row>
  <Row label={t("app.tray.hover")}>
    <Segmented
      bind:value={cfg.trayHover}
      options={(["soft", "square", "circle", "none"] as const).map((v) => ({ value: v, label: t(`app.tray.hover.${v}`) }))}
    />
  </Row>
  <Row label={t("app.tray.movable")} hint={t("app.tray.movable.hint")}>
    <Switch bind:checked={cfg.trayMovable} />
  </Row>
</Group>

<Group title={t("app.tray.sys")}>
  <p class="lead">{t("app.tray.sys.hint")}</p>
  {#each ICONS as ic (ic.k)}
    <Row label={t(`app.tray.sys.${ic.k}`)}>
      <Switch bind:checked={() => get(ic.k).show, (v) => set(ic.k, { show: v })} />
    </Row>
    {#if ic.clicks.length && get(ic.k).show}
      <Row label={t("app.tray.sys.click")}>
        <Select
          bind:value={() => get(ic.k).click, (v) => set(ic.k, { click: v })}
          options={ic.clicks.map((c) => ({ value: c, label: t(`app.tray.click.${c}`) }))}
        />
      </Row>
      {#if get(ic.k).click === "custom"}
        <Row label={t("app.tray.sys.command")}>
          <TextField bind:value={() => get(ic.k).command, (v) => set(ic.k, { command: v })} placeholder={t("app.tray.sys.command.ph")} />
        </Row>
      {/if}
    {/if}
  {/each}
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
