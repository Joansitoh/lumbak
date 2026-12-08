<script lang="ts">
  // Settings preview only (the dock draws the real one). The icon as the tray draws it, in the
  // tray or taken out (shared/TrayGlyph, sample data); the panel with sample numbers (87 %,
  // charging), laid out as battery.slint does (apps/dock/src/widgets/battery.rs), with Windows 11's
  // flyout look (shared/fluent.css): the programs `topRows` in view (the rest scroll: the preview
  // shows the top and the scrollbar), the sections in two columns when stacked they'd be too tall,
  // the footer under them.
  import { lang, t } from "$lib/i18n.svelte";
  import type { ViewProps } from "../types";
  import type { BatteryOpts } from "./index";
  import Pop from "../shared/Pop.svelte";
  import PopCols from "../shared/PopCols.svelte";
  import TrayGlyph from "../shared/TrayGlyph.svelte";
  import { MAX_H, flow, sec } from "../shared/cols";

  let { opts, iconSize, trayIcon = 18, hoverPreview = false }: ViewProps<BatteryOpts> = $props();

  const num = (v: string) => (lang() === "es" ? v.replace(".", ",") : v);
  // Plugged in and charging: green, as the icon's status and level colours both have it.
  const green = $derived(opts.colors !== "mono");
  const h = $derived(opts.hover);
  const rows = $derived(
    [
      h.time && [t("battery.pv.time"), "1 h 5 min"],
      h.power && [t("battery.pv.power"), `${num("18.6")} W`],
      h.saver && [t("battery.pv.saver"), t("battery.pv.off")],
      h.uptime && [t("battery.pv.uptime"), "3 h 12 min"],
    ].filter((r): r is string[] => !!r),
  );
  // Invented programs (name, %, bar, icon hue): as many rows as the dock lays out, `topMax`.
  const apps = $derived(
    (
      [
        [1, 12, 1, 210],
        [2, 6, 0.5, 265],
        [3, 3, 0.25, 45],
        [4, 1, 0.08, 140],
        [5, 1, 0.06, 195],
        [6, 1, 0.05, 330],
        [7, 1, 0.04, 20],
        [8, 1, 0.04, 0],
        [9, 1, 0.03, 290],
        [10, 1, 0.03, 100],
        [11, 1, 0.02, 170],
        [12, 1, 0.02, 0],
      ] as const
    )
      .slice(0, h.topMax)
      .map(([n, c, f, hue]) => [t(`battery.pv.app${n}`), c, f, hue] as [string, number, number, number]),
  );
  // battery.rs `pop`: 252 px columns, sections 10 px apart; the programs 22 px each, `topRows` in
  // view, their scrollbar in its own 10 px lane.
  const POP_W = 252;
  const APP_H = 22;
  const LANE = 10;
  const vis = $derived(Math.min(apps.length, Math.max(1, h.topRows)));
  const scrolls = $derived(apps.length > vis);
  const secs = $derived([
    sec(h.status, POP_W, 46, 10),
    sec(h.bar, POP_W, 6, 10),
    sec(rows.length > 0, POP_W, rows.length * 22, 10),
    sec(h.mode, POP_W, 52, 10),
    sec(h.top, POP_W, 20 + vis * APP_H, 10),
  ]);
  // The link to Windows' settings is the footer (FOOT_H 30, 10 below): out of the columns, under
  // them, as wide as the panel; the sections flow into two columns sooner by its height.
  const lay = $derived(flow(secs, MAX_H - (h.link ? 40 : 0)));
</script>

{#snippet glyph(w: number, ht: number, fill: string)}
  <span class="g" style:--w="{w}px" style:--h="{ht}px">
    <span class="body"><span class="lvl" style:width="87%" style:background={fill}></span></span>
    <span class="cap"></span>
    <svg class="bolt" viewBox="0 0 8 14"><path d="M4.8 0 L0.5 8 L3.8 8 L3 14 L7.5 5.6 L4.3 5.6 L5.6 0 Z" /></svg>
  </span>
{/snippet}

{#snippet statusPart()}
  <div class="head">
    {@render glyph(40, 20, green ? "#6fe07f" : "#fff")}
    <b>87 %</b>
    <small>{t("battery.pv.charging")}</small>
  </div>
{/snippet}
{#snippet barPart()}
  <div class="bar"><i style:background={green ? "#6fe07f" : "#fff"}></i></div>
{/snippet}
{#snippet rowsPart()}
  <div class="rows">
    {#each rows as [l, v] (l)}<div class="row"><span>{l}</span><b>{v}</b></div>{/each}
  </div>
{/snippet}
{#snippet modePart()}
  <div class="mode">
    <span class="dim">{t("battery.pv.mode")}</span>
    <div class="btns"><span class="fl-btn">{t("battery.pv.eff")}</span><span class="fl-btn on">{t("battery.pv.bal")}</span><span class="fl-btn">{t("battery.pv.perf")}</span></div>
  </div>
{/snippet}
{#snippet topPart()}
  <div class="apps">
    <span class="dim">{t("battery.pv.top")}</span>
    <div class="view" style:height="{vis * APP_H}px" style:padding-right="{scrolls ? LANE : 0}px">
      {#each apps as [n, c, f, hue] (n)}
        <div class="app">
          {#if hue}
            <u style:background="hsl({hue} 70% 58%)"></u>
          {:else}
            <!-- No icon of its own (protected, or Windows itself): battery.slint's AppGlyph. -->
            <svg class="noicon" viewBox="0 0 16 16" aria-hidden="true"><rect x="2.1" y="3.1" width="11.8" height="9.8" rx="1.6" /><path d="M2 6.1h12" /></svg>
          {/if}
          <span>{n}</span><em><i style:width="{f * 100}%"></i></em><b>{c} %</b>
        </div>
      {/each}
      {#if scrolls}<i class="sb" style:height="{Math.max(20, (vis * APP_H) ** 2 / (apps.length * APP_H))}px"></i>{/if}
    </div>
  </div>
{/snippet}

<!-- The panel's content width: what its columns add up to (battery.rs `pop`). -->
<Pop {iconSize} width={lay.h > 0 ? lay.w : POP_W} only={hoverPreview}>
  <TrayGlyph kind="power" size={trayIcon} {opts} />
  {#snippet pop()}
    {#if lay.h > 0}<PopCols {lay} {secs} parts={[statusPart, barPart, rowsPart, modePart, topPart]} />{/if}
    {#if h.link}<div class="fl-foot" class:alone={lay.h <= 0}>{t("battery.pv.link")}</div>{/if}
  {/snippet}
</Pop>

<style>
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
  /* 46 px, as battery.slint's: the glyph and the percentage on a 28 px line, the state under it. */
  .head {
    display: grid;
    grid-template-columns: auto 1fr;
    grid-template-rows: 28px 18px;
    column-gap: 10px;
    align-items: center;
  }
  .head b {
    font-size: 22px;
    font-weight: 600;
  }
  .head small {
    grid-column: 1 / -1;
    color: var(--fl-text2);
    font-size: 12px;
  }
  .bar {
    height: 6px;
    border-radius: 3px;
    background: var(--fl-fill-hover);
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
    color: var(--fl-text2);
  }
  /* As battery.slint: the label elides, the value always shows whole. */
  .row span {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .row b,
  .app b {
    flex: none;
    margin-left: auto;
    font-weight: 600;
    white-space: nowrap;
  }
  .mode .btns {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 6px;
    margin-top: 4px;
  }
  .btns span {
    height: 30px;
    font-size: 11px;
  }
  .apps {
    display: grid;
  }
  .apps .dim {
    height: 20px;
    line-height: 20px;
  }
  .view {
    position: relative;
    overflow: hidden;
  }
  /* The scrollbar: a 3 px thumb in its own lane, never over the numbers. */
  .sb {
    position: absolute;
    top: 0;
    right: 2px;
    width: 3px;
    border-radius: 1.5px;
    background: var(--fl-text3);
  }
  .noicon {
    flex: none;
    width: 16px;
    height: 16px;
    fill: none;
    stroke: var(--fl-text2);
    stroke-width: 1.2;
  }
  /* The program's icon (sample: a coloured square). */
  .app u {
    flex: none;
    width: 14px;
    height: 14px;
    margin: 0 2px 0 1px;
    border-radius: 4px;
  }
  .app span {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .app em {
    width: 50px;
    height: 4px;
    border-radius: 2px;
    background: var(--fl-fill-hover);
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
  /* The footer, 10 px under the columns minus the 2 px of its band that eat into that gap. */
  .fl-foot {
    margin-top: 8px;
  }
  .fl-foot.alone {
    margin-top: -2px;
  }
</style>
