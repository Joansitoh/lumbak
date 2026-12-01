<script lang="ts">
  // Settings preview only (the dock draws the real one: apps/dock/src/widgets/agenda.rs), with a
  // sample meeting: Settings doesn't read the calendars for it (its form has a "Check").
  import { t } from "$lib/i18n.svelte";
  import type { ViewProps } from "../types";
  import type { AgendaOpts } from "./index";
  import Pop from "../shared/Pop.svelte";
  import PopCols from "../shared/PopCols.svelte";
  import { flow, sec } from "../shared/cols";
  import { textPx } from "../shared/util";

  let { opts, iconSize, trayIcon = 18, hoverPreview = false, demo = false }: ViewProps<AgendaOpts> = $props();
  // agenda.rs: the icon its own size or the tray's; the title text_px − 1 (or its own size), the
  // line under it 0.32 of the widget scale (0.82 of an own size). The preview's iconSize is that
  // scale (widgets/mod.rs `scale`).
  const isz = $derived(Math.min(28, Math.max(12, opts.iconSize >= 12 ? opts.iconSize : trayIcon)));
  const tf = $derived(opts.textSize >= 9 ? opts.textSize : Math.max(11, textPx(iconSize) - 1));
  const df = $derived(opts.textSize >= 9 ? Math.max(10, Math.round(opts.textSize * 0.82)) : Math.max(10, Math.min(12, iconSize * 0.32)));
  // No calendar picked: "pick one" (the catalog preview always shows the sample meeting).
  const none = $derived(!demo && !opts.sources.length);
  // A sample title with a tag, as calendars often have them (agenda.rs `strip_tags`).
  const raw = $derived(`(ACME) ${t("agenda.sample.title")}`);
  const title = $derived(
    none ? t("agenda.name") : opts.titles ? (opts.cleanTitles ? t("agenda.sample.title") : raw).slice(0, opts.maxTitle) : t("agenda.sample.meeting"),
  );
  const sub = $derived(none ? t("agenda.pick") : t("agenda.sample.in"));
  // Invented meetings for the panel.
  const sample = $derived([
    { a: "09:30", b: "09:45", title: t("agenda.sample.title"), where: t("agenda.sample.online"), join: true, past: true },
    { a: "11:00", b: "12:00", title: t("agenda.sample.review"), where: t("agenda.sample.room"), join: false, past: false },
    { a: "16:00", b: "16:30", title: t("agenda.sample.oneOnOne"), where: "", join: true, past: false },
  ]);
  const later = $derived([{ a: "10:00", b: "11:00", title: t("agenda.sample.planning"), where: t("agenda.sample.room"), join: false, past: false }]);
  type Meet = (typeof sample)[number];
  // agenda.rs `build_pop`: each day a 26 px header and 46 px rows, 300 px wide; tomorrow beside
  // today when one column would be too tall.
  const today = $derived(sample.filter((m) => opts.hover.past || !m.past));
  const secs = $derived([sec(true, 300, 26 + today.length * 46, 0), sec(opts.hover.tomorrow, 300, 26 + later.length * 46, 0)]);
  const lay = $derived(flow(secs));
</script>

{#snippet day(head: string, list: Meet[])}
  <div class="head">{head}</div>
  {#each list as m (m.title)}
    <div class="row" class:past={m.past}>
      <span class="times"><b>{m.a}</b><small>{m.b}</small></span>
      <span class="what">
        <b>{opts.titles ? m.title : t("agenda.sample.meeting")}</b>
        {#if opts.hover.location && m.where}<small>{m.where}</small>{/if}
      </span>
      {#if m.join}<span class="join">{t("agenda.join")}</span>{/if}
    </div>
  {/each}
{/snippet}
{#snippet todayPart()}{@render day(t("agenda.today"), today)}{/snippet}
{#snippet laterPart()}{@render day(t("agenda.tomorrowDay"), later)}{/snippet}

<Pop {iconSize} width={lay.w} only={hoverPreview}>
  <span class="card" class:alert={!none && opts.soon >= 12}>
    {#if opts.showIcon}<svg viewBox="0 0 24 24" style:width="{isz}px"><path d="M4.5 6.5h15v13h-15z M4.5 10.5h15 M8.5 4v4 M15.5 4v4" /></svg>{/if}
    {#if opts.layout === "time" && !none}
      <span class="txt"><b style:font-size="{tf}px">{sub}</b></span>
    {:else if opts.layout === "inline"}
      <span class="txt line" style:font-size="{tf}px"><b>{title}</b><small>{` · ${sub}`}</small></span>
    {:else}
      <span class="txt">
        <b style:font-size="{tf}px">{title}</b>
        <small style:font-size="{df}px">{sub}</small>
      </span>
    {/if}
  </span>
  {#snippet pop()}
    <PopCols {lay} {secs} parts={[todayPart, laterPart]} />
  {/snippet}
</Pop>

<style>
  .card {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    padding: 4px 8px;
    border-radius: 10px;
  }
  .card.alert {
    background: color-mix(in srgb, var(--accent, #4f9dff) 30%, transparent);
  }
  svg {
    aspect-ratio: 1;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.8;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .txt {
    display: flex;
    flex-direction: column;
    line-height: 1.25;
    white-space: nowrap;
  }
  .txt b {
    font-weight: 600;
  }
  .txt.line {
    flex-direction: row;
  }
  .txt.line small {
    font-size: inherit;
    white-space: pre;
  }
  .txt small {
    opacity: 0.75;
  }
  .head {
    box-sizing: border-box;
    height: 26px;
    padding: 4px 2px 6px;
    font-size: 11px;
    font-weight: 700;
    color: rgb(255 255 255 / 0.55);
  }
  .row {
    display: flex;
    align-items: center;
    gap: 10px;
    height: 46px;
    padding-left: 10px;
    border-left: 3px solid rgb(255 255 255 / 0.35);
    border-radius: 2px;
  }
  .row.past {
    opacity: 0.5;
  }
  .times,
  .what {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .times {
    width: 48px;
  }
  .what {
    flex: 1;
  }
  .what b {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  small {
    color: rgb(255 255 255 / 0.5);
    font-size: 11px;
  }
  .join {
    padding: 4px 12px;
    border-radius: 13px;
    background: var(--accent, #4f9dff);
    font-weight: 600;
  }
</style>
