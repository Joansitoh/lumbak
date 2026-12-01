<script lang="ts">
  // The notification area: how its row and its hidden-icons panel look.
  import { t } from "$lib/i18n.svelte";
  import { Group, Row, Segmented, Select, Slider, Switch, TextField } from "$lib/components";
  import type { SysIcon } from "$lib/settings";
  import Card from "./Card.svelte";
  import { cfg, focus } from "./state.svelte";

  const STYLES = ["modern", "win7"] as const;
  const px = (v: number) => (v === 0 ? t("app.tray.iconSize.auto") : `${v} px`);
  const cols = (v: number) => (v === 0 ? t("app.tray.cols.auto") : String(v));

  // Windows' own icons and the clicks each one can take.
  const BASIC = ["flyout", "settings", "none", "custom"];
  const ICONS = [
    { k: "volume", d: "M4 9.5h3l4.5-4v13l-4.5-4H4z M15.5 9a4 4 0 0 1 0 6 M18 6.5a8 8 0 0 1 0 11", clicks: ["flyout", "mute", "micmute", "mixer", "outputs", "settings", "none", "custom"] },
    { k: "network", d: "M2.5 9a14 14 0 0 1 19 0 M5.5 12.5a9.5 9.5 0 0 1 13 0 M8.7 16a5 5 0 0 1 6.6 0 M12 19.2h.01", clicks: BASIC },
    { k: "power", d: "M3 8.5A2.5 2.5 0 0 1 5.5 6h11A2.5 2.5 0 0 1 19 8.5v7a2.5 2.5 0 0 1-2.5 2.5h-11A2.5 2.5 0 0 1 3 15.5z M21 10.5v3 M6.5 10v4", clicks: BASIC },
    { k: "hardware", d: "M9 3v5 M15 3v5 M7 8h10v4a5 5 0 0 1-10 0z M12 17v4", clicks: [] as string[] },
  ];
  const get = (k: string): SysIcon => cfg.traySystem[k] ?? { show: true, click: "flyout", command: "" };
  const set = (k: string, patch: Partial<SysIcon>) => (cfg.traySystem = { ...cfg.traySystem, [k]: { ...get(k), ...patch } });

  // "Customize this icon…" from the icon's menu on the dock: bring its row into view and mark it.
  let flash = $state<string | null>(null);
  let flashTimer: ReturnType<typeof setTimeout>;
  $effect(() => {
    const k = focus.tray;
    if (!k) return;
    focus.tray = null;
    requestAnimationFrame(() => document.querySelector(`.sys[data-k="${k}"]`)?.scrollIntoView({ block: "center", behavior: "smooth" }));
    flash = k;
    clearTimeout(flashTimer);
    flashTimer = setTimeout(() => (flash = null), 1600);
  });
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
  <p class="note">{t("app.tray.sys.hint")}</p>
  {#each ICONS as ic (ic.k)}
    <div class="sys" class:flash={flash === ic.k} data-k={ic.k}>
      <span class="ico"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d={ic.d} /></svg></span>
      <span class="name">{t(`app.tray.sys.${ic.k}`)}</span>
      {#if ic.clicks.length && get(ic.k).show}
        <span class="pick">
          <Select
            bind:value={() => get(ic.k).click, (v) => set(ic.k, { click: v })}
            options={ic.clicks.map((c) => ({ value: c, label: t(`app.tray.click.${c}`) }))}
          />
        </span>
      {/if}
      <Switch bind:checked={() => get(ic.k).show, (v) => set(ic.k, { show: v })} />
      {#if ic.k === "power" && get(ic.k).show}
        <div class="cmd">
          <span class="lbl">{t("app.tray.battery")}</span>
          <Segmented
            bind:value={cfg.trayBattery}
            options={(["none", "inside", "beside"] as const).map((v) => ({ value: v, label: t(`app.tray.battery.${v}`) }))}
          />
        </div>
        <div class="cmd">
          <span class="lbl">{t("app.tray.batteryColor")}</span>
          <Segmented
            bind:value={cfg.trayBatteryColor}
            options={(["auto", "level", "mono"] as const).map((v) => ({ value: v, label: t(`app.tray.batteryColor.${v}`) }))}
          />
        </div>
      {/if}
      {#if ic.clicks.length && get(ic.k).show && get(ic.k).click === "custom"}
        <div class="cmd"><TextField bind:value={() => get(ic.k).command, (v) => set(ic.k, { command: v })} placeholder={t("app.tray.sys.command.ph")} /></div>
      {/if}
    </div>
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
  .note {
    margin: 0;
    padding: 12px 16px;
    font-size: 12px;
    color: var(--text-2);
    border-bottom: 1px solid var(--line);
  }
  .sys {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px 12px;
    min-height: 48px;
    padding: 8px 16px;
    box-sizing: border-box;
  }
  .sys + .sys {
    border-top: 1px solid var(--line);
  }
  .sys {
    transition: background-color 0.4s ease-out;
  }
  .sys.flash {
    background: color-mix(in srgb, var(--accent) 16%, transparent);
  }
  .ico {
    display: grid;
    place-items: center;
    width: 30px;
    height: 30px;
    border-radius: 8px;
    background: rgb(255 255 255 / 0.07);
  }
  .ico svg {
    width: 18px;
    height: 18px;
  }
  .name {
    flex: 1;
    min-width: 0;
  }
  .cmd {
    flex-basis: 100%;
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: 12px;
  }
  .lbl {
    font-size: 12px;
    color: var(--text-2);
  }
  .lead {
    margin: 0;
    padding: 0 16px 12px;
    font-size: 12px;
    line-height: 1.35;
    color: var(--text-2);
  }
</style>
