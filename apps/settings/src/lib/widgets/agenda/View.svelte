<script lang="ts">
  // Settings preview only (the dock draws the real one: apps/dock/src/widgets/agenda.rs), with a
  // sample meeting: Settings doesn't read the calendars for it (its form has a "Check").
  import { t } from "$lib/i18n.svelte";
  import type { ViewProps } from "../types";
  import type { AgendaOpts } from "./index";
  import Pop from "../shared/Pop.svelte";

  let { opts, iconSize, hoverPreview = false }: ViewProps<AgendaOpts> = $props();
  // agenda.rs: icon = round(tile × 0.5), title = text_px(tile) − 1, the line under it 0.32 × tile.
  const tile = $derived(iconSize + 10);
  const tf = $derived(Math.max(11, Math.min(15, tile * 0.4) - 1));
  const df = $derived(Math.max(10, Math.min(12, tile * 0.32)));
  const none = $derived(!opts.sources.length);
  const title = $derived(none ? t("agenda.name") : opts.titles ? t("agenda.sample.title").slice(0, opts.maxTitle) : t("agenda.sample.meeting"));
  const sub = $derived(none ? t("agenda.pick") : t("agenda.sample.in"));
  const sample = [
    { a: "09:30", b: "09:45", title: "Daily standup", where: "Microsoft Teams", join: true, past: true },
    { a: "11:00", b: "12:00", title: "Sprint review", where: "Sala Madrid", join: false, past: false },
    { a: "16:00", b: "16:30", title: "1:1", where: "", join: true, past: false },
  ];
</script>

<Pop {iconSize} width={300} only={hoverPreview}>
  <span class="card" class:alert={!none && opts.alert && opts.soon >= 12}>
    <svg viewBox="0 0 24 24" style:width="{Math.round(tile * 0.5)}px"><path d="M4.5 6.5h15v13h-15z M4.5 10.5h15 M8.5 4v4 M15.5 4v4" /></svg>
    <span class="txt">
      <b style:font-size="{tf}px">{title}</b>
      <small style:font-size="{df}px">{sub}</small>
    </span>
  </span>
  {#snippet pop()}
    <div class="head">{t("agenda.today")}</div>
    {#each sample.filter((m) => opts.hover.past || !m.past) as m (m.title)}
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
  .txt small {
    opacity: 0.75;
  }
  .head {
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
