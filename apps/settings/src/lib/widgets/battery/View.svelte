<script lang="ts">
  // Settings preview only (the dock draws the real one: apps/dock/src/widgets/battery.rs). The
  // card at 87 %, charging; the panel with sample numbers, laid out as battery.slint does.
  import { t } from "$lib/i18n.svelte";
  import type { ViewProps } from "../types";
  import type { BatteryOpts } from "./index";
  import Pop from "../shared/Pop.svelte";

  let { opts, iconSize, hoverPreview = false }: ViewProps<BatteryOpts> = $props();

  // battery.rs: the glyph 0.62 of the widget scale (the preview's icon size), half as tall; the
  // text at text_px (0.4 of it, 11 to 15 px).
  const gw = $derived(Math.round(Math.min(34, Math.max(16, iconSize * 0.62))));
  const fs = $derived(Math.min(15, Math.max(11, iconSize * 0.4)));
  const text = $derived(opts.text === "pct" ? "87%" : opts.text === "time" ? "1 h 5 min" : "");
  const green = $derived(opts.colors === "status");
  const h = $derived(opts.hover);
  const rows = $derived(
    [
      h.time && [t("battery.pv.time"), "1 h 5 min"],
      h.power && [t("battery.pv.power"), "18,6 W"],
      h.saver && [t("battery.pv.saver"), t("battery.pv.off")],
      h.uptime && [t("battery.pv.uptime"), "3 h 12 min"],
    ].filter((r): r is string[] => !!r),
  );
  const apps = $derived(
    [
      ["Msedge", 12, 1],
      ["Ms-Teams", 6, 0.5],
      ["Code", 3, 0.25],
      ["Explorer", 1, 0.08],
      ["Spotify", 1, 0.06],
      ["Onedrive", 1, 0.05],
      ["Slack", 1, 0.04],
      ["Svchost", 1, 0.04],
    ].slice(0, h.appsMax) as [string, number, number][],
  );
</script>

{#snippet glyph(w: number, ht: number, fill: string)}
  <span class="g" style:--w="{w}px" style:--h="{ht}px">
    <span class="body"><span class="lvl" style:width="87%" style:background={fill}></span></span>
    <span class="cap"></span>
    <svg class="bolt" viewBox="0 0 8 14"><path d="M4.8 0 L0.5 8 L3.8 8 L3 14 L7.5 5.6 L4.3 5.6 L5.6 0 Z" /></svg>
  </span>
{/snippet}

<Pop {iconSize} width={252 + 24} only={hoverPreview}>
  <span class="card">
    {@render glyph(gw, Math.round(gw / 2), green ? "#6fe07f" : "currentColor")}
    {#if text}<span class="txt" style:font-size="{fs}px">{text}</span>{/if}
  </span>
  {#snippet pop()}
    <div class="pop">
      {#if h.status}
        <div class="head">
          {@render glyph(40, 20, green ? "#6fe07f" : "#fff")}
          <b>87 %</b>
          <small>{t("battery.pv.charging")}</small>
        </div>
      {/if}
      {#if h.bar}<div class="bar"><i style:background={green ? "#6fe07f" : "#fff"}></i></div>{/if}
      {#if rows.length}
        <div class="rows">
          {#each rows as [l, v] (l)}<div class="row"><span>{l}</span><b>{v}</b></div>{/each}
        </div>
      {/if}
      {#if h.mode}
        <div class="mode">
          <span class="dim">{t("battery.pv.mode")}</span>
          <div class="btns"><span>{t("battery.pv.eff")}</span><span class="on">{t("battery.pv.bal")}</span><span>{t("battery.pv.perf")}</span></div>
        </div>
      {/if}
      {#if h.apps}
        <div class="apps">
          <span class="dim">{t("battery.pv.apps")}</span>
          {#each apps as [n, c, f] (n)}
            <div class="app"><span>{n}</span><em><i style:width="{f * 100}%"></i></em><b>{c} %</b></div>
          {/each}
        </div>
      {/if}
      {#if h.link}<div class="link">{t("battery.pv.link")} ›</div>{/if}
    </div>
  {/snippet}
</Pop>

<style>
  .card {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    padding: 0 2px;
  }
  .txt {
    font-weight: 500;
    white-space: nowrap;
  }
  .g {
    position: relative;
    display: inline-block;
    width: var(--w);
    height: var(--h);
    flex: none;
  }
  .body {
    position: absolute;
    inset: 0 calc(var(--h) * 0.16 + 1px) 0 0;
    box-sizing: border-box;
    border: max(1px, calc(var(--h) * 0.1)) solid currentColor;
    border-radius: calc(var(--h) * 0.22);
    padding: 1px;
    opacity: 0.95;
  }
  .lvl {
    display: block;
    height: 100%;
    border-radius: 2px;
  }
  .cap {
    position: absolute;
    right: 0;
    top: 30%;
    width: max(2px, calc(var(--h) * 0.16));
    height: 40%;
    border-radius: 2px;
    background: currentColor;
  }
  .bolt {
    position: absolute;
    left: calc((var(--w) - var(--h) * 0.16 - 1px) / 2 - var(--h) * 0.25);
    top: 7%;
    height: 86%;
    fill: #fff;
    stroke: rgb(0 0 0 / 0.65);
    stroke-width: 1px;
  }
  .pop {
    display: grid;
    gap: 10px;
    width: 252px;
  }
  .head {
    display: grid;
    grid-template-columns: auto 1fr;
    column-gap: 10px;
    align-items: center;
  }
  .head b {
    font-size: 22px;
    font-weight: 600;
  }
  .head small {
    grid-column: 1 / -1;
    color: rgb(255 255 255 / 0.72);
    font-size: 12px;
  }
  .bar {
    height: 6px;
    border-radius: 3px;
    background: rgb(255 255 255 / 0.12);
  }
  .bar i {
    display: block;
    width: 87%;
    height: 100%;
    border-radius: 3px;
  }
  .row,
  .app {
    display: flex;
    align-items: center;
    height: 22px;
    gap: 8px;
  }
  .row span,
  .dim {
    color: rgb(255 255 255 / 0.72);
  }
  .row b,
  .app b {
    margin-left: auto;
    font-weight: 600;
  }
  .mode .btns {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 6px;
    margin-top: 4px;
  }
  .btns span {
    display: grid;
    place-items: center;
    height: 30px;
    border-radius: 8px;
    background: rgb(255 255 255 / 0.08);
    font-size: 11px;
  }
  .btns .on {
    background: var(--accent, #4f9dff);
    font-weight: 600;
  }
  .apps {
    display: grid;
  }
  .app span {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .app em {
    width: 50px;
    height: 4px;
    border-radius: 2px;
    background: rgb(255 255 255 / 0.12);
  }
  .app em i {
    display: block;
    height: 100%;
    border-radius: 2px;
    background: var(--accent, #4f9dff);
  }
  .app b {
    width: 38px;
    margin-left: 0;
    text-align: right;
  }
  .link {
    color: var(--accent, #4f9dff);
  }
</style>
