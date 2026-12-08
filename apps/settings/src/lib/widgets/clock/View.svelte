<script lang="ts">
  // Live preview of the card (the dock draws it natively, widgets/clock.rs): time and/or date, an
  // optional second zone; with `hoverPreview`, the popover (opts.hover).
  import { t } from "$lib/i18n.svelte";
  import type { ViewProps } from "../types";
  import type { ClockOpts } from "./index";
  import { locale, poll, textPx } from "../shared/util";
  import Pop from "../shared/Pop.svelte";

  let { opts, iconSize, hoverPreview = false }: ViewProps<ClockOpts> = $props();

  let now = $state(new Date());
  $effect(() => poll(() => (now = new Date()), 1000, !hoverPreview));

  // ---- Hover popover (opts.hover), a replica of the native one ----
  const hv = $derived(opts.hover);
  const k = $derived(hv.scale);
  const es = $derived(locale().toLowerCase().startsWith("es"));
  const cap = (s: string) => s.replace(/(^|\s)(\S)/gu, (_, a, b) => a + b.toUpperCase());
  /** Dates: only the first letter ("Sábado, 28 de noviembre"), like native `first_upper`. */
  const upFirst = (s: string) => s.charAt(0).toUpperCase() + s.slice(1);
  const hTime = (d: Date, timeZone?: string) =>
    new Intl.DateTimeFormat(locale(), {
      hour: "numeric",
      minute: "2-digit",
      second: hv.seconds ? "2-digit" : undefined,
      hour12: hv.hours === "auto" ? undefined : hv.hours === "12",
      timeZone,
    }).format(d);
  const dateLine = $derived.by(() => {
    if (hv.dateLine === "none") return "";
    const o: Intl.DateTimeFormatOptions =
      hv.dateLine === "numeric"
        ? { dateStyle: "short" }
        : { weekday: hv.dateLine === "long" ? "long" : "short", day: "numeric", month: hv.dateLine === "long" ? "long" : "short", year: "numeric" };
    return upFirst(new Intl.DateTimeFormat(locale(), o).format(now));
  });
  // Monday = 0 … Sunday = 6.
  const first = $derived.by(() => {
    if (hv.firstDay !== "auto") return { mon: 0, sat: 5, sun: 6 }[hv.firstDay];
    try {
      const l: any = new Intl.Locale(locale());
      const fd = (l.getWeekInfo?.() ?? l.weekInfo)?.firstDay;
      if (fd) return (fd + 6) % 7;
    } catch {}
    return es ? 0 : 6;
  });
  const monthIso = (y: number, m: number, d: number) => {
    // ISO week of a date.
    const t = new Date(Date.UTC(y, m, d));
    const wd = (t.getUTCDay() + 6) % 7;
    t.setUTCDate(t.getUTCDate() - wd + 3);
    const jan4 = new Date(Date.UTC(t.getUTCFullYear(), 0, 4));
    return 1 + Math.round(((t.getTime() - jan4.getTime()) / 86400000 - 3 + ((jan4.getUTCDay() + 6) % 7)) / 7);
  };
  const cal = $derived.by(() => {
    const y = now.getFullYear(),
      m = now.getMonth();
    const lead = (((new Date(y, m, 1).getDay() + 6) % 7) + 7 - first) % 7;
    const days = new Date(y, m + 1, 0).getDate();
    const rows = Math.ceil((lead + days) / 7);
    const heads = Array.from({ length: 7 }, (_, i) => {
      // 2024-01-01 is a Monday.
      const n = new Intl.DateTimeFormat(locale(), { weekday: "short" }).format(new Date(2024, 0, 1 + ((first + i) % 7)));
      return [...n][0]?.toUpperCase() ?? "";
    });
    const weeks = Array.from({ length: Math.min(rows, 6) }, (_, r) => {
      const d = Math.min(days, Math.max(1, r * 7 + 4 - lead));
      return monthIso(y, m, d);
    });
    return {
      title: upFirst(new Intl.DateTimeFormat(locale(), { month: "long", year: "numeric" }).format(now)),
      lead,
      days,
      heads,
      weeks,
      we: [(5 + 7 - first) % 7, (6 + 7 - first) % 7],
    };
  });
  const zones = $derived(
    hv.zones.slice(0, 5).flatMap((z) => {
      try {
        return [{ label: cap(z.label || z.tz.split("/").pop()!.replace(/_/g, " ")), time: hTime(now, z.tz) }];
      } catch {
        return []; // unknown zone
      }
    }),
  );
  const info = $derived.by(() => {
    const y = now.getFullYear();
    const l: string[] = [];
    if (hv.weekNumber) l.push(`${es ? "Semana" : "Week"} ${monthIso(y, now.getMonth(), now.getDate())}`);
    if (hv.dayOfYear) {
      const doy = Math.round((Date.UTC(y, now.getMonth(), now.getDate()) - Date.UTC(y, 0, 0)) / 86400000);
      const len = new Date(y, 1, 29).getMonth() === 1 ? 366 : 365;
      l.push(`${es ? "Día" : "Day"} ${doy}/${len}`);
    }
    return l.join(" · ");
  });
  const frac = $derived((now.getHours() * 3600 + now.getMinutes() * 60 + now.getSeconds()) / 86400);
  // Content width, like the native one (PopView.w): the widest section, at least 150.
  const popW = $derived.by(() => {
    const e = (s: string, px: number, f: number) => s.length * px * f;
    let w = 150;
    if (dateLine) w = Math.max(w, e(dateLine, 13, 0.58));
    if (hv.time) w = Math.max(w, e(hTime(now), 22, 0.58));
    if (hv.calendar) w = Math.max(w, 224 + (hv.weekNumbers ? 22 : 0));
    for (const z of zones) w = Math.max(w, e(z.label, 12, 0.55) + 16 + e(z.time, 13, 0.58));
    if (info) w = Math.max(w, e(info, 11, 0.55));
    if (hv.progress) w = Math.max(w, 120);
    return Math.round(w * k);
  });

  const dateFmt = $derived.by((): Intl.DateTimeFormatOptions => {
    const wd = opts.weekday ? (opts.dateStyle === "long" ? "long" : "short") : undefined;
    switch (opts.dateStyle) {
      case "long":
        return { weekday: wd, day: "numeric", month: "long" };
      case "numeric":
        return { dateStyle: "short" };
      case "dayMonth":
        return { weekday: wd, day: "numeric", month: "short" };
      case "dayMonthNum":
        return { weekday: wd, day: "numeric", month: "numeric" };
      case "day":
        return { weekday: wd, day: "numeric" };
      default:
        return { weekday: wd, day: "numeric", month: "short" };
    }
  });
  const timeFmt = (timeZone?: string) =>
    new Intl.DateTimeFormat(locale(), {
      hour: "numeric",
      minute: "2-digit",
      second: opts.seconds ? "2-digit" : undefined,
      hour12: opts.hours === "auto" ? undefined : opts.hours === "12",
      timeZone,
    });
  const parts = $derived(timeFmt().formatToParts(now));
  const date = $derived(new Intl.DateTimeFormat(locale(), dateFmt).format(now));
  const tz2 = $derived.by(() => {
    if (!opts.tz2) return null;
    try {
      return { label: opts.tz2Label || opts.tz2.split("/").pop()!.replace(/_/g, " "), time: timeFmt(opts.tz2).format(now) };
    } catch {
      return null; // unknown zone
    }
  });
  const wt = $derived({ normal: 400, medium: 500, bold: 700 }[opts.weight]);
</script>

{#snippet time()}
  {#each parts as p, i (i)}<span class:blink={opts.blink && p.type === "literal" && p.value.includes(":")}>{p.value}</span>{/each}
{/snippet}

<Pop {iconSize} width={popW} only={hoverPreview}>
<button
  class="clock {opts.layout} {opts.align}"
  class:nohl={!opts.highlight}
  style:--k={opts.scale}
  style:--tp="{textPx(iconSize)}px"
  style:--w={wt}
  aria-label={t("clock.open")}
>
  <span class="main">
    {#if opts.show !== "date"}<span class="time">{@render time()}</span>{/if}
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
  <div class="pp" style:--pk={k}>
    {#if dateLine}<div class="dl">{dateLine}</div>{/if}
    {#if hv.time}<div class="tl">{hTime(now)}</div>{/if}
    {#if hv.calendar}
      <div class="cal" class:wk={hv.weekNumbers} class:ruled={!!dateLine || hv.time}>
        {#if hv.title}<div class="ct">{cal.title}</div>{/if}
        <div class="grid">
          {#if hv.weekNumbers}<span></span>{/if}
          {#each cal.heads as h, i}<span class="hd" class:we={hv.dimWeekends && cal.we.includes(i)}>{h}</span>{/each}
          {#each Array.from({ length: cal.weeks.length * 7 }, (_, i) => i) as c (c)}
            {#if hv.weekNumbers && c % 7 === 0}<span class="wn">{cal.weeks[c / 7]}</span>{/if}
            {@const d = c - cal.lead + 1}
            {#if d >= 1 && d <= cal.days}
              {@const tod = hv.highlightToday && d === now.getDate()}
              <span class="day" class:tod class:acc={tod && !hv.todayColor} class:we={hv.dimWeekends && !tod && cal.we.includes(c % 7)} style:background={tod ? hv.todayColor || "var(--accent, #4f9dff)" : undefined}>{d}</span>
            {:else}<span></span>{/if}
          {/each}
        </div>
      </div>
    {/if}
    {#if zones.length}
      <div class="zones" class:ruled={!!dateLine || hv.time || hv.calendar}>
        {#each zones as z}<div class="z"><span class="zl">{z.label}</span><span class="zt">{z.time}</span></div>{/each}
      </div>
    {/if}
    {#if info}<div class="info">{info}</div>{/if}
    {#if hv.progress}
      <div class="prog">
        <span class="bar"><span style:width="{frac * 100}%"></span></span>
        <span class="pct">{Math.floor(frac * 100)} %</span>
      </div>
    {/if}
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
  .clock:not(.nohl):hover {
    background: color-mix(in srgb, currentColor 12%, transparent);
  }
  .main {
    display: flex;
    flex-direction: column;
    align-items: flex-end;
    line-height: 1.25;
    font-variant-numeric: tabular-nums;
  }
  .left .main {
    align-items: flex-start;
  }
  .center .main {
    align-items: center;
  }
  .stackUp .main:not(.second) {
    flex-direction: column-reverse;
  }
  .inline .main:not(.second) {
    flex-direction: row;
    align-items: center;
    gap: 6px;
  }
  .time {
    font-size: calc(var(--tp) * var(--k));
    font-weight: var(--w);
  }
  .date {
    font-size: calc(clamp(10px, calc(var(--i) * 0.34), 13px) * var(--k));
    opacity: 0.75;
  }
  .second {
    padding-left: 12px;
    border-left: 1px solid color-mix(in srgb, currentColor 20%, transparent);
    align-items: flex-start;
  }
  /* Popover (Windows 11's calendar flyout, shared/fluent.css): sections stacked 10 px apart,
     everything scaled by --pk; the calendar and the zones under a rule when something is above
     them (clock.slint's FlRule, 5 px above the section). */
  .pp {
    display: flex;
    flex-direction: column;
    gap: calc(10px * var(--pk));
    font-variant-numeric: tabular-nums;
  }
  .ruled {
    position: relative;
  }
  .ruled::before {
    content: "";
    position: absolute;
    top: calc(-5px * var(--pk));
    right: calc(-1 * var(--fl-px));
    left: calc(-1 * var(--fl-px));
    height: 1px;
    background: var(--fl-line);
  }
  .dl {
    font-size: calc(13px * var(--pk));
    font-weight: 600;
    line-height: calc(18px * var(--pk));
  }
  .tl {
    font-size: calc(22px * var(--pk));
    font-weight: 600;
    line-height: calc(28px * var(--pk));
  }
  .ct {
    font-size: calc(12px * var(--pk));
    font-weight: 600;
    line-height: calc(22px * var(--pk));
  }
  .grid {
    display: grid;
    grid-template-columns: repeat(7, 1fr);
    gap: 1px;
  }
  .wk .grid {
    grid-template-columns: calc(22px * var(--pk)) repeat(7, 1fr);
  }
  .grid > span {
    display: grid;
    place-items: center;
    height: calc(20px * var(--pk));
    font-size: calc(11px * var(--pk));
    border-radius: calc(6px * var(--pk));
  }
  .hd {
    color: var(--fl-text2);
  }
  .wn {
    justify-self: end;
    padding-right: calc(4px * var(--pk));
    font-size: calc(10px * var(--pk)) !important;
    color: var(--fl-text3);
  }
  .we {
    opacity: 0.55;
  }
  /* Today: a circle as tall as the row, centred in its cell. */
  .tod {
    justify-self: center;
    width: calc(20px * var(--pk));
    border-radius: 50% !important;
    font-weight: 600;
  }
  .tod.acc {
    color: var(--fl-on-accent);
  }
  .z {
    display: flex;
    justify-content: space-between;
    align-items: center;
    height: calc(20px * var(--pk));
    margin-bottom: 1px;
  }
  .zl {
    font-size: calc(12px * var(--pk));
    color: var(--fl-text2);
  }
  .zt {
    font-size: calc(13px * var(--pk));
    font-weight: 600;
  }
  .info {
    font-size: calc(11px * var(--pk));
    color: var(--fl-text2);
  }
  .prog {
    display: flex;
    align-items: center;
    gap: calc(8px * var(--pk));
    font-size: calc(11px * var(--pk));
    color: var(--fl-text2);
  }
  /* Windows' progress bar: a 1 px track, the accent part 3 px. */
  .bar {
    position: relative;
    flex: 1;
    height: calc(3px * var(--pk));
    background: linear-gradient(var(--fl-track), var(--fl-track)) center / 100% 1px no-repeat;
  }
  .bar > span {
    display: block;
    height: 100%;
    border-radius: calc(1.5px * var(--pk));
    background: var(--accent, #4f9dff);
  }
  .blink {
    animation: blink 1s steps(1) infinite;
  }
  @keyframes blink {
    50% {
      opacity: 0;
    }
  }
</style>
