<script lang="ts" module>
  import { t } from "$lib/i18n.svelte";

  /** An icon the Tray page lists: its `traySystem` key, glyph, clicks (in menu order), and the
   *  widget type whose popover is its hover panel (none: tooltip only). `fixed`: one of lumbak's
   *  status icons, whose click always does this (an `app.tray.click.*` key): nothing to choose. */
  export type TrayIconDef = { k: string; d: string; clicks: string[]; host?: string; fixed?: string };

  /** A click's label; "settings" names the icon's own page in Windows' Settings. */
  export const clickLabel = (k: string, c: string) => t(c === "settings" ? `app.tray.click.settings.${k}` : `app.tray.click.${c}`);
</script>

<script lang="ts">
  // One of Windows' tray icons (volume, network, battery), as a view of its own like a widget's
  // editor: "Icon & click" (shown or not, the battery's look, what a left click does) and "On
  // hover" (its panel, its tooltip or nothing). The panels are the sound, network and battery
  // widgets' popovers (apps/dock/src/widgets/mod.rs `HOSTED`): their preview and their own Panel
  // options, kept in `traySystem.<icon>.pop`. lumbak's status icons (`fixed`) only choose whether
  // they show and their hover: their click is always the same.
  import { fade, fly } from "svelte/transition";
  import { cubicOut } from "svelte/easing";
  import { Button, Group, Note, Row, Segmented, Select, Switch, TextField } from "$lib/components";
  import { widgetDef } from "$lib/widgets";
  import type { SysIcon } from "$lib/settings";
  import Icon from "./Icon.svelte";
  import WidgetSafe from "./WidgetSafe.svelte";
  import { cfg, ms, trayIcon } from "./state.svelte";

  let { ic, onback }: { ic: TrayIconDef; onback: () => void } = $props();

  // A real entry to bind to (the page's rows replace the whole map; here it's edited in place).
  // svelte-ignore state_referenced_locally
  if (!cfg.traySystem[ic.k]) cfg.traySystem = { ...cfg.traySystem, [ic.k]: { show: true, click: "flyout", command: "", hover: "panel" } };
  const sys = $derived(cfg.traySystem[ic.k] as SysIcon);
  const def = $derived(ic.host ? widgetDef(ic.host) : undefined);
  // Its panel's options, brought up to date (the dock fills in missing ones the same way).
  // svelte-ignore state_referenced_locally
  if (def && sys) sys.pop = def.migrate ? def.migrate(sys.pop ?? {}) : { ...def.defaults(), ...(sys.pop ?? {}) };

  let tab = $state<"icon" | "hover">("icon");
  const PREVIEW_ICON = 34;
  // Without a panel, "panel" is its tooltip (the dock does the same).
  const hover = $derived(!def && (sys?.hover ?? "panel") === "panel" ? "tip" : (sys?.hover ?? "panel"));
  const hovers = $derived((def ? ["panel", "tip", "none"] : ["tip", "none"]).map((v) => ({ value: v, label: t(`app.tray.hov.${v}`) })));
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
          <Group>
            <Row label={t("app.tray.show")} hint={t("app.tray.show.hint")}>
              <Switch bind:checked={sys.show} />
            </Row>
          </Group>
          {#if sys.show && ic.k === "power"}
            <Group title={t("app.tray.look")}>
              <Row label={t("app.tray.battery")} hint={t("app.tray.battery.hint")}>
                <Segmented
                  bind:value={cfg.trayBattery}
                  options={(["none", "inside", "beside"] as const).map((v) => ({ value: v, label: t(`app.tray.battery.${v}`) }))}
                />
              </Row>
              <Row label={t("app.tray.batteryColor")} hint={t("app.tray.batteryColor.hint")}>
                <Segmented
                  bind:value={cfg.trayBatteryColor}
                  options={(["auto", "level", "mono"] as const).map((v) => ({ value: v, label: t(`app.tray.batteryColor.${v}`) }))}
                />
              </Row>
            </Group>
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
          {#if sys.show && hover === "panel" && def?.popEmpty?.(sys.pop)}
            <!-- In the preview's place, as in the widget editor. -->
            <div class="sticky"><Note at="free" warn>{t("app.widgets.pop.empty")}</Note></div>
          {:else if sys.show && hover === "panel" && def}
            <!-- The panel as the dock shows it over the icon, open; sticky like a widget's. -->
            <div class="sticky">
              <div class="stage" inert>
                <WidgetSafe compact name={def.type} icon={def.icon}>
                  <def.View opts={sys.pop} iconSize={PREVIEW_ICON} barHeight={PREVIEW_ICON + 14} trayIcon={trayIcon()} hoverPreview />
                </WidgetSafe>
              </div>
            </div>
          {/if}
          <Group>
            <Row label={t("app.tray.hov")} hint={t(def ? `app.tray.hov.hint.${ic.k}` : ic.fixed ? "app.tray.hov.hint.status" : "app.tray.hov.hint.tip")}>
              <Segmented bind:value={() => hover, (v) => (sys.hover = v as SysIcon["hover"])} options={hovers} />
            </Row>
          </Group>
          {#if !sys.show}
            <p class="none">{t("app.tray.hiddenHint")}</p>
          {:else if hover === "panel" && def?.PopSettings}
            <WidgetSafe name={def.type}>
              <def.PopSettings opts={sys.pop} />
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
