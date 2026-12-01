<script lang="ts">
  // The notification area: how its row and its hidden-icons panel look, and Windows' own icons
  // (each opens its editor: TrayIconEditor).
  import { tick } from "svelte";
  import { t } from "$lib/i18n.svelte";
  import { Group, Row, Segmented, Slider, Switch } from "$lib/components";
  import type { SysIcon } from "$lib/settings";
  import Card from "./Card.svelte";
  import Icon from "./Icon.svelte";
  import TrayIconEditor, { clickLabel, type TrayIconDef } from "./TrayIconEditor.svelte";
  import { cfg, focus } from "./state.svelte";

  const STYLES = ["modern", "win7"] as const;
  const px = (v: number) => (v === 0 ? t("app.tray.iconSize.auto") : `${v} px`);
  const cols = (v: number) => (v === 0 ? t("app.tray.cols.auto") : String(v));

  // Windows' own icons, the clicks each one can take (the default, Windows' panel, first; nothing
  // and a command last; apps/dock/src/tray.rs `system_click` does them) and the widget whose
  // popover is its hover panel (apps/dock/src/widgets/mod.rs `HOSTED`; without one, its tooltip).
  // Then lumbak's status icons, shown only while their state is on, whose click always turns it off.
  const ICONS: TrayIconDef[] = [
    { k: "volume", d: "M4 9.5h3l4.5-4v13l-4.5-4H4z M15.5 9a4 4 0 0 1 0 6 M18 6.5a8 8 0 0 1 0 11", clicks: ["flyout", "outputs", "mute", "micmute", "mixer", "settings", "none", "custom"], host: "sound" },
    { k: "network", d: "M2.5 9a14 14 0 0 1 19 0 M5.5 12.5a9.5 9.5 0 0 1 13 0 M8.7 16a5 5 0 0 1 6.6 0 M12 19.2h.01", clicks: ["flyout", "networks", "wifi", "settings", "wifisettings", "none", "custom"], host: "network" },
    { k: "power", d: "M3 8.5A2.5 2.5 0 0 1 5.5 6h11A2.5 2.5 0 0 1 19 8.5v7a2.5 2.5 0 0 1-2.5 2.5h-11A2.5 2.5 0 0 1 3 15.5z M21 10.5v3 M6.5 10v4", clicks: ["flyout", "mode", "awake", "settings", "battery", "none", "custom"], host: "battery" },
    { k: "mic", d: "M12 3.5a2.5 2.5 0 0 1 2.5 2.5v5a2.5 2.5 0 0 1-5 0V6A2.5 2.5 0 0 1 12 3.5z M6.5 11a5.5 5.5 0 0 0 11 0 M12 16.5V20 M9 20h6 M4.5 4.5l15 15", clicks: [], fixed: "unmute" },
    { k: "awake", d: "M5 9.5h11v4.5a5 5 0 0 1-5 5h-1a5 5 0 0 1-5-5z M16 11h1.5a2.5 2.5 0 0 1 0 5H16 M9 3.5c0 1.5 1.5 1.5 1.5 3.5 M12.5 3.5c0 1.5 1.5 1.5 1.5 3.5", clicks: [], fixed: "awakeoff" },
    { k: "hardware", d: "M9 3v5 M15 3v5 M7 8h10v4a5 5 0 0 1-10 0z M12 17v4", clicks: [] },
  ];
  const get = (k: string): SysIcon => cfg.traySystem[k] ?? { show: true, click: "flyout", command: "", hover: "panel" };
  const set = (k: string, patch: Partial<SysIcon>) => (cfg.traySystem = { ...cfg.traySystem, [k]: { ...get(k), ...patch } });
  /** "Hover: Panel · Click: Quick settings": what the pointer resting on it and a click do. */
  function summary(ic: TrayIconDef) {
    const s = get(ic.k);
    const h = !ic.host && (s.hover ?? "panel") === "panel" ? "tip" : (s.hover ?? "panel");
    return t("app.tray.summary", { hover: t(`app.tray.hov.${h}`), click: ic.fixed ? t(`app.tray.click.${ic.fixed}`) : clickLabel(ic.k, s.click) });
  }
  /** Has an editor: a click or a hover to choose (the hardware icon has neither). */
  const editable = (ic: TrayIconDef) => ic.clicks.length > 0 || !!ic.fixed;

  /** The icon whose editor is open. */
  let edit = $state<TrayIconDef | null>(null);
  function open(ic: TrayIconDef) {
    edit = ic;
    document.querySelector("main")?.scrollTo({ top: 0 });
  }
  async function back() {
    const k = edit?.k;
    edit = null;
    await tick();
    if (k) document.querySelector(`.sys[data-k="${k}"]`)?.scrollIntoView({ block: "nearest" });
  }

  // "Customize this icon…" from the icon's menu on the dock: its editor (the hardware icon, which
  // has none: its row, marked).
  let flash = $state<string | null>(null);
  let flashTimer: ReturnType<typeof setTimeout>;
  $effect(() => {
    const k = focus.tray;
    if (!k) return;
    focus.tray = null;
    const ic = ICONS.find((x) => x.k === k);
    if (ic && editable(ic)) return open(ic);
    requestAnimationFrame(() => document.querySelector(`.sys[data-k="${k}"]`)?.scrollIntoView({ block: "center", behavior: "smooth" }));
    flash = k;
    clearTimeout(flashTimer);
    flashTimer = setTimeout(() => (flash = null), 1600);
  });
</script>

{#if edit}
  <TrayIconEditor ic={edit} onback={back} />
{:else}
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
        {#if editable(ic)}
          <button class="name" onclick={() => open(ic)}>
            <b>{t(`app.tray.sys.${ic.k}`)}</b>
            <small>{get(ic.k).show ? summary(ic) : t("app.tray.hidden")}</small>
          </button>
        {:else}
          <span class="name"><b>{t(`app.tray.sys.${ic.k}`)}</b></span>
        {/if}
        <Switch bind:checked={() => get(ic.k).show, (v) => set(ic.k, { show: v })} />
        {#if editable(ic)}
          <button class="go" aria-label={t("app.tray.edit")} title={t("app.tray.edit")} onclick={() => open(ic)}><Icon name="chevron" /></button>
        {/if}
      </div>
    {/each}
  </Group>
{/if}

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
    align-items: center;
    gap: 12px;
    min-height: 52px;
    padding: 8px 12px 8px 16px;
    box-sizing: border-box;
    transition: background-color 0.4s ease-out;
  }
  .sys + .sys {
    border-top: 1px solid var(--line);
  }
  .sys.flash {
    background: color-mix(in srgb, var(--accent) 16%, transparent);
  }
  .ico {
    display: grid;
    place-items: center;
    width: 30px;
    height: 30px;
    flex: none;
    border-radius: 8px;
    background: rgb(255 255 255 / 0.07);
  }
  .ico svg {
    width: 18px;
    height: 18px;
  }
  .name {
    display: grid;
    flex: 1;
    min-width: 0;
    padding: 0;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
  }
  button.name {
    cursor: pointer;
  }
  .name b {
    font-weight: 500;
  }
  .name small {
    overflow: hidden;
    color: var(--text-2);
    font-size: 12px;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .go {
    display: grid;
    place-items: center;
    width: 28px;
    height: 28px;
    flex: none;
    padding: 0;
    border: 0;
    border-radius: 8px;
    background: none;
    color: var(--text-2);
    cursor: pointer;
    rotate: -90deg;
  }
  .go:hover {
    background: rgb(255 255 255 / 0.07);
    color: var(--text);
  }
  .lead {
    margin: 0;
    padding: 0 16px 12px;
    font-size: 12px;
    line-height: 1.35;
    color: var(--text-2);
  }
</style>
