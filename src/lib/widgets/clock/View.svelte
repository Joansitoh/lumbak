<script lang="ts">
  // Time and/or date (two lines like Windows), optional second zone; click opens the Windows
  // calendar, hover shows this month.
  import { invoke } from "@tauri-apps/api/core";
  import { t } from "$lib/i18n.svelte";
  import type { ViewProps } from "../types";
  import type { ClockOpts } from "./index";
  import Pop from "../shared/Pop.svelte";
  import { locale, poll } from "../shared/util";

  let { opts, iconSize, top, preview = false }: ViewProps<ClockOpts> = $props();

  let now = $state(new Date());
  $effect(() => poll(() => (now = new Date()), 1000, preview));

  const DATE: Record<ClockOpts["dateStyle"], Intl.DateTimeFormatOptions> = {
    short: { weekday: "short", day: "numeric", month: "short" },
    long: { weekday: "long", day: "numeric", month: "long" },
    numeric: { dateStyle: "short" },
  };
  const timeFmt = (timeZone?: string) =>
    new Intl.DateTimeFormat(locale(), {
      hour: "numeric",
      minute: "2-digit",
      second: opts.seconds ? "2-digit" : undefined,
      hour12: opts.hours === "auto" ? undefined : opts.hours === "12",
      timeZone,
    });
  const time = $derived(timeFmt().format(now));
  const date = $derived(new Intl.DateTimeFormat(locale(), DATE[opts.dateStyle]).format(now));
  const tz2 = $derived.by(() => {
    if (!opts.tz2) return null;
    try {
      return { label: opts.tz2Label || opts.tz2.split("/").pop()!.replace(/_/g, " "), time: timeFmt(opts.tz2).format(now) };
    } catch {
      return null; // unknown zone
    }
  });

  // Month grid for the popover.
  const day = $derived(now.getDate());
  const cal = $derived.by(() => {
    const y = now.getFullYear();
    const m = now.getMonth();
    const loc = new Intl.Locale(locale()) as any;
    const first = (loc.getWeekInfo?.() ?? loc.weekInfo)?.firstDay ?? 1; // 1 = Monday … 7 = Sunday
    const lead = (new Date(y, m, 1).getDay() - (first % 7) + 7) % 7;
    const days = new Date(y, m + 1, 0).getDate();
    const wd = new Intl.DateTimeFormat(locale(), { weekday: "narrow" });
    return {
      title: new Intl.DateTimeFormat(locale(), { month: "long", year: "numeric" }).format(now),
      heads: Array.from({ length: 7 }, (_, i) => wd.format(new Date(2024, 0, 7 + ((first + i) % 7)))), // 7 Jan 2024 = Sunday
      cells: [...Array(lead).fill(0), ...Array.from({ length: days }, (_, i) => i + 1)] as number[],
    };
  });
</script>

<Pop {top} {preview} {iconSize} width={224}>
  <button
    class="clock"
    aria-label={t("clock.open")}
    onclick={() => !preview && invoke("calendar").catch(() => {})}
  >
    <span class="main">
      {#if opts.show !== "date"}<span class="time">{time}</span>{/if}
      {#if opts.show !== "time"}<span class:date={opts.show === "both"} class:time={opts.show === "date"}>{date}</span>{/if}
    </span>
    {#if tz2}
      <span class="main second">
        <span class="date">{tz2.label}</span>
        <span class="time">{tz2.time}</span>
      </span>
    {/if}
  </button>

  {#snippet pop()}
    <div class="cal">
      <div class="title">{cal.title}</div>
      <div class="grid">
        {#each cal.heads as h, i (i)}<span class="head">{h}</span>{/each}
        {#each cal.cells as d, i (i)}<span class:today={d === day}>{d || ""}</span>{/each}
      </div>
    </div>
  {/snippet}
</Pop>

<style>
  /* A pill inset from the bar's edges, so the hover doesn't touch them. */
  .clock {
    display: flex;
    align-items: center;
    gap: 12px;
    height: calc(100% - 12px);
    padding: 0 10px;
    border: 0;
    border-radius: 10px;
    background: none;
    transition: background 0.15s;
    color: inherit;
    font: inherit;
    cursor: default;
  }
  .clock:hover {
    background: color-mix(in srgb, currentColor 12%, transparent);
  }
  .main {
    display: flex;
    flex-direction: column;
    align-items: flex-end;
    line-height: 1.25;
    font-variant-numeric: tabular-nums;
  }
  .time {
    font-size: clamp(11px, calc(var(--i) * 0.4), 15px);
    font-weight: 500;
  }
  .date {
    font-size: clamp(10px, calc(var(--i) * 0.34), 13px);
    opacity: 0.75;
    text-transform: capitalize;
  }
  .second {
    padding-left: 12px;
    border-left: 1px solid color-mix(in srgb, currentColor 20%, transparent);
    align-items: flex-start;
  }
  .title {
    margin-bottom: 6px;
    font-weight: 600;
    text-transform: capitalize;
  }
  .grid {
    display: grid;
    grid-template-columns: repeat(7, 1fr);
    gap: 1px;
    text-align: center;
    font-size: 11px;
    font-variant-numeric: tabular-nums;
  }
  .grid span {
    height: 20px;
    line-height: 20px;
    border-radius: 6px;
  }
  .head {
    opacity: 0.45;
    text-transform: uppercase;
  }
  .today {
    background: var(--accent, #4f9dff);
    font-weight: 600;
  }
</style>
