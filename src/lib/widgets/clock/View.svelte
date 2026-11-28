<script lang="ts">
  // Live preview of the card (the dock draws it natively, widgets/clock.rs): time and/or date, an
  // optional second zone. The hover popover (opts.hover) isn't previewed.
  import { t } from "$lib/i18n.svelte";
  import type { ViewProps } from "../types";
  import type { ClockOpts } from "./index";
  import { locale, poll } from "../shared/util";

  let { opts, preview = false }: ViewProps<ClockOpts> = $props();

  let now = $state(new Date());
  $effect(() => poll(() => (now = new Date()), 1000, preview));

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

<button
  class="clock {opts.layout} {opts.align}"
  class:nohl={!opts.highlight}
  style:--k={opts.scale}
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
    font-size: calc(clamp(11px, calc(var(--i) * 0.4), 15px) * var(--k));
    font-weight: var(--w);
  }
  .date {
    font-size: calc(clamp(10px, calc(var(--i) * 0.34), 13px) * var(--k));
    opacity: 0.75;
    text-transform: capitalize;
  }
  .second {
    padding-left: 12px;
    border-left: 1px solid color-mix(in srgb, currentColor 20%, transparent);
    align-items: flex-start;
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
