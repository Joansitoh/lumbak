<script lang="ts">
  // Settings preview only (the dock draws the real one). The icon as the tray draws it, in the
  // tray or taken out (shared/TrayGlyph, sample data); the panel with sample numbers (87 %,
  // charging), laid out as battery.slint does (apps/dock/src/widgets/battery.rs): the programs
  // `topRows` to a column, the sections in two columns when stacked they'd be too tall.
  import { lang, t } from "$lib/i18n.svelte";
  import type { ViewProps } from "../types";
  import type { BatteryOpts } from "./index";
  import Pop from "../shared/Pop.svelte";
  import PopCols from "../shared/PopCols.svelte";
  import TrayGlyph from "../shared/TrayGlyph.svelte";
  import { flow, grid, gridStyle, gridWidth, sec } from "../shared/cols";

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
      ] as const
    )
      .slice(0, h.topMax)
      .map(([n, c, f, hue]) => [t(`battery.pv.app${n}`), c, f, hue] as [string, number, number, number]),
  );
  // battery.rs `pop`: 252 px columns, sections 10 px apart.
  const POP_W = 252;
  const topGrid = $derived(grid(apps.length, h.topRows));
  const secs = $derived([
    sec(h.status, POP_W, 46, 10),
    sec(h.bar, POP_W, 6, 10),
    sec(rows.length > 0, POP_W, rows.length * 22, 10),
    sec(h.mode, POP_W, 52, 10),
    sec(h.top, gridWidth(topGrid, POP_W), 20 + topGrid.rows * 22, 10),
    sec(h.link, POP_W, 24, 10),
  ]);
  const lay = $derived(flow(secs));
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
    <div class="btns"><span>{t("battery.pv.eff")}</span><span class="on">{t("battery.pv.bal")}</span><span>{t("battery.pv.perf")}</span></div>
  </div>
{/snippet}
{#snippet topPart()}
  <div class="apps">
    <span class="dim">{t("battery.pv.top")}</span>
    <div style={gridStyle(topGrid, POP_W)}>
      {#each apps as [n, c, f, hue] (n)}
        <div class="app">
          <u style:background={hue ? `hsl(${hue} 70% 58%)` : "rgb(255 255 255 / 0.12)"}></u>
          <span>{n}</span><em><i style:width="{f * 100}%"></i></em><b>{c} %</b>
        </div>
      {/each}
    </div>
  </div>
{/snippet}
{#snippet linkPart()}
  <div class="link">{t("battery.pv.link")} ›</div>
{/snippet}

<!-- The panel's content width: what its columns add up to (battery.rs `pop`). -->
<Pop {iconSize} width={lay.w} only={hoverPreview}>
  <TrayGlyph kind="power" size={trayIcon} {opts} />
  {#snippet pop()}
    <PopCols {lay} {secs} parts={[statusPart, barPart, rowsPart, modePart, topPart, linkPart]} />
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
    display: grid;
    place-items: center;
    height: 30px;
    border-radius: 8px;
    padding: 0 4px;
    overflow: hidden;
    background: rgb(255 255 255 / 0.08);
    font-size: 11px;
    white-space: nowrap;
  }
  .btns .on {
    background: var(--accent, #4f9dff);
    font-weight: 600;
  }
  .apps {
    display: grid;
  }
  .apps .dim {
    height: 20px;
    line-height: 20px;
  }
  /* The program's icon (a protected one, without: the dim square the dock draws). */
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
    height: 24px;
    line-height: 24px;
    color: var(--accent, #4f9dff);
  }

</style>
