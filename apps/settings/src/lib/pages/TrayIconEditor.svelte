<script lang="ts" module>
  import { t } from "$lib/i18n.svelte";
  import { TRAY_ICONS, type SysIcon } from "$lib/settings";

  /** An icon the Tray page lists: its `traySystem` key, glyph, clicks (in menu order), and the
   *  widget type whose popover is its hover panel and which takes it out onto the bar (none:
   *  tooltip only, it stays in the tray). `nopanel`: its type takes it out onto the bar but has no
   *  panel (the bell: tooltip only). `fixed`: one of lumbak's status icons, whose click always does
   *  this (an `app.tray.click.*` key): nothing to choose. `when`: it shows only under a condition
   *  (`app.tray.while.<k>`: the keyboard layout, with several installed). */
  export type TrayIconDef = { k: string; d: string; clicks: string[]; host?: string; nopanel?: boolean; fixed?: string; when?: boolean };

  /** It has a panel (apps/dock/src/widgets/mod.rs `has_panel`): on hover, or on its click. */
  export const hasPanel = (ic: TrayIconDef) => !!ic.host && !ic.nopanel;

  /** Its click opens its panel (`click`: "panel"; widgets/mod.rs `on_click`): hovering doesn't. */
  export const panelOnClick = (ic: TrayIconDef, s: SysIcon) => hasPanel(ic) && s.click === "panel";

  /** What resting the pointer on it shows: "panel" on an icon without one, or whose click opens it,
   *  is its tooltip (the dock does the same: tray.rs `panel_of`). */
  export const hoverOf = (ic: TrayIconDef, s: SysIcon) => {
    const h = s.hover ?? "panel";
    return h === "panel" && (!hasPanel(ic) || panelOnClick(ic, s)) ? "tip" : h;
  };

  /** Clicks whose label names the icon's own thing: "settings" its page in Windows' Settings, and
   *  "flyout" for Bluetooth (Quick settings on its page), the bell (the notification center) and
   *  the keyboard layout (the next layout). */
  const OWN = (k: string, c: string) => c === "settings" || (c === "flyout" && (k === "bluetooth" || k === "notifications" || k === "keyboard"));

  /** A click's label. */
  export const clickLabel = (k: string, c: string) => t(OWN(k, c) ? `app.tray.click.${c}.${k}` : `app.tray.click.${c}`);

  // Windows' own icons, the clicks each one can take (the default, Windows' panel, first, then
  // lumbak's panel; nothing and a command last; apps/dock/src/tray.rs `run_click` does them) and the widget type that
  // draws its panel and takes it out onto the bar ($lib/settings `TRAY_ICONS`; without one, its
  // tooltip). Then lumbak's status icons, shown only while their state is on, whose click always
  // turns it off.
  export const TRAY_ICON_DEFS: TrayIconDef[] = [
    { k: "volume", d: "M4 9.5h3l4.5-4v13l-4.5-4H4z M15.5 9a4 4 0 0 1 0 6 M18 6.5a8 8 0 0 1 0 11", clicks: ["flyout", "panel", "outputs", "mute", "micmute", "mixer", "settings", "none", "custom"], host: TRAY_ICONS.volume },
    { k: "network", d: "M2.5 9a14 14 0 0 1 19 0 M5.5 12.5a9.5 9.5 0 0 1 13 0 M8.7 16a5 5 0 0 1 6.6 0 M12 19.2h.01", clicks: ["flyout", "panel", "networks", "wifi", "settings", "wifisettings", "none", "custom"], host: TRAY_ICONS.network },
    { k: "power", d: "M3 8.5A2.5 2.5 0 0 1 5.5 6h11A2.5 2.5 0 0 1 19 8.5v7a2.5 2.5 0 0 1-2.5 2.5h-11A2.5 2.5 0 0 1 3 15.5z M21 10.5v3 M6.5 10v4", clicks: ["flyout", "panel", "mode", "awake", "settings", "battery", "none", "custom"], host: TRAY_ICONS.power },
    { k: "bluetooth", d: "M7 7.5l10 9-5 4.5V3l5 4.5-10 9", clicks: ["flyout", "panel", "add", "settings", "bluetooth", "none", "custom"], host: TRAY_ICONS.bluetooth },
    { k: "notifications", d: "M6 16.5V11a6 6 0 0 1 12 0v5.5l1.5 1.5h-15z M10 20.5a2 2 0 0 0 4 0", clicks: ["flyout", "settings", "none", "custom"], host: TRAY_ICONS.notifications, nopanel: true },
    { k: "mic", d: "M12 3.5a2.5 2.5 0 0 1 2.5 2.5v5a2.5 2.5 0 0 1-5 0V6A2.5 2.5 0 0 1 12 3.5z M6.5 11a5.5 5.5 0 0 0 11 0 M12 16.5V20 M9 20h6", clicks: [], fixed: "micmute" },
    { k: "awake", d: "M5 9.5h11v4.5a5 5 0 0 1-5 5h-1a5 5 0 0 1-5-5z M16 11h1.5a2.5 2.5 0 0 1 0 5H16 M9 3.5c0 1.5 1.5 1.5 1.5 3.5 M12.5 3.5c0 1.5 1.5 1.5 1.5 3.5", clicks: [], fixed: "awakeoff" },
    { k: "keyboard", d: "M3 7.5h18v9H3z M6.5 10.5h.01 M9.5 10.5h.01 M12.5 10.5h.01 M15.5 10.5h.01 M17.5 13.5h.01 M7 13.5h8", clicks: ["flyout", "panel", "settings", "none", "custom"], host: TRAY_ICONS.keyboard, when: true },
    { k: "hardware", d: "M9 3v5 M15 3v5 M7 8h10v4a5 5 0 0 1-10 0z M12 17v4", clicks: [] },
  ];
</script>

<script lang="ts">
  // One of Windows' tray icons (volume, network, battery, Bluetooth, the notifications bell) or
  // lumbak's status icons, as a view of its own like a widget's editor, and the ONE place for all of
  // its options: "Icon & click" (shown or not; for those with a widget type whether it's in the
  // tray or taken out onto the bar, a preview and its look, the same in both places; what a left
  // click does) and "On hover" (its panel, its tooltip or nothing; the bell has no panel). The look and the panel are its widget type's
  // (`Settings` / `PopSettings` and its preview, apps/dock/src/widgets/mod.rs `HOSTED`), kept in
  // `traySystem.<icon>.opts`. Opened from the Tray page, and from the Widgets page for one taken
  // out. lumbak's status icons (`fixed`) only choose whether they show and their hover: their
  // click is always the same.
  import { fade, fly } from "svelte/transition";
  import { cubicOut } from "svelte/easing";
  import { Button, Group, Note, Row, Segmented, Select, Switch, TextField } from "$lib/components";
  import { widgetDef } from "$lib/widgets";
  import { putBack, takeOut, takenOut, type TrayIconName } from "$lib/settings";
  import Icon from "./Icon.svelte";
  import WidgetSafe from "./WidgetSafe.svelte";
  import { cfg, ms, trayIcon } from "./state.svelte";

  let { ic, onback }: { ic: TrayIconDef; onback: () => void } = $props();

  // A real entry to bind to (the page's rows replace the whole map; here it's edited in place).
  // svelte-ignore state_referenced_locally
  if (!cfg.traySystem[ic.k]) cfg.traySystem = { ...cfg.traySystem, [ic.k]: { show: true, click: "flyout", command: "", hover: "panel" } };
  const sys = $derived(cfg.traySystem[ic.k] as SysIcon);
  const def = $derived(ic.host ? widgetDef(ic.host) : undefined);
  // Its options, brought up to date (the dock fills in missing ones the same way).
  // svelte-ignore state_referenced_locally
  if (def && sys) sys.opts = def.migrate ? def.migrate(sys.opts ?? {}) : { ...def.defaults(), ...(sys.opts ?? {}) };
  // In the tray, or taken out onto the bar (a widget instance holds where).
  const where = $derived(takenOut(cfg, ic.k) ? "bar" : "tray");
  const place = (v: string) => (v === "bar" ? takeOut(cfg, ic.k as TrayIconName) : putBack(cfg, ic.k as TrayIconName));

  let tab = $state<"icon" | "hover">("icon");
  const PREVIEW_ICON = 34;
  // Without a panel, "panel" is its tooltip (the dock does the same); with its click opening the
  // panel, hovering shows the tooltip, and the panel's preview and options stay in this tab.
  const panel = $derived(!!def && hasPanel(ic));
  const onClick = $derived(!!sys && panel && panelOnClick(ic, sys));
  const hover = $derived(sys ? hoverOf(ic, sys) : "panel");
  const hovers = $derived((panel && !onClick ? ["panel", "tip", "none"] : ["tip", "none"]).map((v) => ({ value: v, label: t(`app.tray.hov.${v}`) })));
  // The panel shows (on hover or on its click): its preview and options.
  const shows = $derived(hover === "panel" || onClick);
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && !document.querySelector("[role=listbox]") && onback()} />

{#if sys}
  <div class="view" in:fly|global={{ x: 24, duration: ms(220), easing: cubicOut }}>
    <div class="bar">
      <Button variant="ghost" onclick={onback}>
        <span class="back"><Icon name="chevron" size={14} stroke={2.2} /></span>{t("app.widgets.back")}
      </Button>
    </div>

    <header>
      <span class="icon"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d={ic.d} /></svg></span>
      <div>
        <h2>{t(`app.tray.sys.${ic.k}`)}</h2>
        <p>{t(`app.tray.sys.${ic.k}.desc`)}</p>
      </div>
    </header>

    <div class="tabs" role="tablist">
      {#each [["icon", "app.tray.tab.icon"], ["hover", "app.tray.tab.hover"]] as const as [k, label] (k)}
        <button role="tab" aria-selected={tab === k} class:on={tab === k} onclick={() => (tab = k)}>{t(label)}</button>
      {/each}
    </div>

    {#key tab}
      <div class="pane" in:fade={{ duration: ms(140) }}>
        {#if tab === "icon"}
          {#if sys.show && def}
            <!-- The icon as the dock draws it, in the tray and on the bar alike (sample data). -->
            <div class="sticky">
              <div class="stage icon-stage" inert>
                <WidgetSafe compact name={def.type} icon={def.icon}>
                  <def.View opts={sys.opts} iconSize={PREVIEW_ICON} barHeight={PREVIEW_ICON + 14} trayIcon={trayIcon()} demo />
                </WidgetSafe>
              </div>
            </div>
          {/if}
          <Group>
            <Row label={t("app.tray.show")} hint={t("app.tray.show.hint")}>
              <Switch bind:checked={sys.show} />
            </Row>
            {#if sys.show && def}
              <Row label={t("app.tray.where")} hint={t("app.tray.where.hint")}>
                <Segmented bind:value={() => where, place} options={(["tray", "bar"] as const).map((v) => ({ value: v, label: t(`app.tray.where.${v}`) }))} />
              </Row>
            {/if}
          </Group>
          {#if sys.show && def}
            <WidgetSafe name={def.type}>
              <def.Settings opts={sys.opts} />
            </WidgetSafe>
          {/if}
          {#if sys.show && ic.fixed}
            <Group title={t("app.tray.onClick")}>
              <Row label={t("app.tray.sys.click")} hint={t("app.tray.sys.click.hint")}>
                <span class="fixed">{t(`app.tray.click.${ic.fixed}`)}</span>
              </Row>
            </Group>
          {:else if sys.show}
            <Group title={t("app.tray.onClick")}>
              <Row label={t("app.tray.sys.click")} hint={t("app.tray.sys.click.hint")}>
                <Select bind:value={sys.click} options={ic.clicks.map((c) => ({ value: c, label: clickLabel(ic.k, c) }))} />
              </Row>
              {#if sys.click === "custom"}
                <Row label={t("app.tray.sys.command")}>
                  <TextField bind:value={sys.command} placeholder={t("app.tray.sys.command.ph")} />
                </Row>
              {/if}
            </Group>
          {/if}
        {:else}
          {#if sys.show && shows && def?.popEmpty?.(sys.opts)}
            <!-- In the preview's place, as in the widget editor. -->
            <div class="sticky"><Note at="free" warn>{t("app.widgets.pop.empty")}</Note></div>
          {:else if sys.show && shows && def}
            <!-- The panel as the dock shows it over the icon, open; sticky like a widget's. -->
            <div class="sticky">
              <div class="stage" inert>
                <WidgetSafe compact name={def.type} icon={def.icon}>
                  <def.View opts={sys.opts} iconSize={PREVIEW_ICON} barHeight={PREVIEW_ICON + 14} trayIcon={trayIcon()} hoverPreview demo />
                </WidgetSafe>
              </div>
            </div>
          {/if}
          <Group>
            <Row label={t("app.tray.hov")} hint={t(onClick ? "app.tray.hov.hint.click" : def ? `app.tray.hov.hint.${ic.k}` : ic.fixed ? "app.tray.hov.hint.status" : "app.tray.hov.hint.tip")}>
              <Segmented bind:value={() => hover, (v) => (sys.hover = v as SysIcon["hover"])} options={hovers} />
            </Row>
          </Group>
          {#if !sys.show}
            <p class="none">{t("app.tray.hiddenHint")}</p>
          {:else if shows && def?.PopSettings}
            <WidgetSafe name={def.type}>
              <def.PopSettings opts={sys.opts} />
            </WidgetSafe>
          {/if}
        {/if}
      </div>
    {/key}
  </div>
{/if}

<style>
  .bar {
    margin-bottom: 14px;
  }
  .back {
    display: grid;
    rotate: 90deg;
  }
  header {
    display: flex;
    align-items: center;
    gap: 12px;
    margin-bottom: 14px;
  }
  header h2 {
    margin: 0;
    font: 600 17px/1.25 var(--display);
  }
  header p {
    margin: 2px 0 0;
    font-size: 12.5px;
    color: var(--text-2);
  }
  .icon {
    display: grid;
    place-items: center;
    width: 40px;
    height: 40px;
    flex: none;
    border-radius: 12px;
    background: color-mix(in srgb, var(--accent) 16%, transparent);
    color: var(--accent);
  }
  .icon svg {
    width: 22px;
    height: 22px;
  }
  .tabs {
    display: flex;
    gap: 4px;
    margin-bottom: 18px;
    border-bottom: 1px solid var(--line);
  }
  .tabs button {
    position: relative;
    padding: 8px 12px 10px;
    border: 0;
    background: none;
    color: var(--text-2);
    font: inherit;
    font-weight: 500;
    cursor: pointer;
    transition: color 0.15s ease-out;
  }
  .tabs button:hover,
  .tabs button.on {
    color: var(--text);
  }
  .tabs button::after {
    content: "";
    position: absolute;
    left: 10px;
    right: 10px;
    bottom: -1px;
    height: 2px;
    border-radius: 2px;
    background: var(--accent);
    scale: 0 1;
    transition: scale 0.2s ease-out;
  }
  .tabs button.on::after {
    scale: 1 1;
  }
  .tabs button:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: -2px;
    border-radius: 8px;
  }
  .pane > :global(.wrap) + :global(.wrap),
  .sticky + :global(.wrap) {
    margin-top: 4px;
  }
  .sticky {
    position: sticky;
    top: 0;
    z-index: 3;
    margin: 0 -6px;
    padding: 8px 6px 18px;
    background: linear-gradient(var(--bg) 85%, transparent);
  }
  .stage {
    display: grid;
    place-items: center;
    min-height: 112px;
    padding: 16px 32px;
    overflow: hidden;
    border-radius: 14px;
    background:
      radial-gradient(circle at 20% 10%, color-mix(in srgb, var(--accent) 45%, transparent), transparent 60%),
      radial-gradient(circle at 85% 100%, rgb(138 92 255 / 0.35), transparent 60%),
      #17181d;
  }
  /* The icon alone: a strip of bar, as tall as the dock's. */
  .icon-stage {
    min-height: 64px;
    padding: 8px 32px;
  }
  .fixed {
    color: var(--text-2);
    font-size: 13px;
  }
  .none {
    margin: 18px 4px 0;
    font-size: 12.5px;
    color: var(--text-3);
  }
</style>
