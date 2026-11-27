<script lang="ts">
  // Current weather (Open-Meteo, every 10 min); hover for details and the next hours.
  import { invoke } from "@tauri-apps/api/core";
  import { fade } from "svelte/transition";
  import { t } from "$lib/i18n.svelte";
  import type { ViewProps, Weather } from "../types";
  import type { WeatherOpts } from "./index";
  import Pop from "../shared/Pop.svelte";
  import Num from "../shared/Num.svelte";
  import { locale, poll } from "../shared/util";
  import { icon, kind } from "./icons";

  let { opts, iconSize, top, preview = false }: ViewProps<WeatherOpts> = $props();

  let w = $state<Weather | null>(null);
  let failed = $state<string | null>(null);

  $effect(() => {
    const p = opts.place;
    w = null;
    failed = null;
    if (!p) return;
    const { lat, lon } = p;
    let alive = true;
    const stop = poll(async () => {
      try {
        const r = await invoke<Weather>("weather", { lat, lon });
        if (alive) [w, failed] = [r, null];
      } catch (e) {
        if (alive) failed = String(e);
      }
    }, 10 * 60_000, preview);
    return () => {
      alive = false;
      stop();
    };
  });

  const conv = (c: number) => (opts.units === "f" ? (c * 9) / 5 + 32 : c);
  const deg = (v: number) => `${Math.round(v)}°`;
  const hour = (ms: number) => new Intl.DateTimeFormat(locale(), { hour: "numeric" }).format(ms);
  // ponytail: hourly day/night guessed from the local hour; Open-Meteo's hourly is_day if it matters.
  const dayAt = (ms: number) => ((h) => h >= 7 && h < 20)(new Date(ms).getHours());
  const size = $derived(Math.round(iconSize * 0.72));
</script>

<Pop {top} {preview} {iconSize} width={280}>
  <div class="wx" class:idle={!w}>
    {#if opts.format !== "temp"}
      <span class="ic" style:width="{size}px" style:height="{size}px">
        {#key w ? `${w.code}${w.isDay}` : ""}
          <span transition:fade={{ duration: 400 }}>{@html icon(w?.code ?? 3, w?.isDay ?? true)}</span>
        {/key}
      </span>
    {/if}
    <span class="temp">{#if w}<Num value={conv(w.temp)} format={deg} />{:else}—{/if}</span>
    {#if opts.format === "hl" && w}
      <span class="hl"><span>{deg(conv(w.high))}</span><span class="lo">{deg(conv(w.low))}</span></span>
    {/if}
  </div>

  {#snippet pop()}
    {#if !opts.place}
      <div class="dim">{t("weather.noCity")}</div>
    {:else}
      <div class="place">{opts.place.name}{opts.place.admin ? `, ${opts.place.admin}` : ""}</div>
      {#if w}
        <div class="now">
          <span class="big-ic">{@html icon(w.code, w.isDay)}</span>
          <span class="big">{deg(conv(w.temp))}</span>
          <span class="info">
            <b>{t(`weather.k.${kind(w.code)}`)}</b>
            <span class="dim">{t("weather.feels", { t: deg(conv(w.feels)) })}</span>
            <span class="dim">{t("weather.hiLo", { h: deg(conv(w.high)), l: deg(conv(w.low)) })}</span>
          </span>
        </div>
        <div class="hours">
          {#each w.hourly.slice(0, 6) as [ms, c, code] (ms)}
            <span class="h">
              <span class="dim">{hour(ms)}</span>
              <span class="small-ic">{@html icon(code, dayAt(ms))}</span>
              <span>{deg(conv(c))}</span>
            </span>
          {/each}
        </div>
      {:else if failed}
        <div class="error">{failed}</div>
      {:else}
        <div class="dim">{t("widget.loading")}</div>
      {/if}
    {/if}
  {/snippet}
</Pop>

<style>
  .wx {
    display: flex;
    align-items: center;
    gap: 6px;
    height: 100%;
    padding: 0 6px;
    font-variant-numeric: tabular-nums;
  }
  .idle {
    opacity: 0.55;
  }
  .ic {
    display: grid;
    flex: none;
  }
  .ic > span {
    grid-area: 1 / 1;
    display: grid;
  }
  .ic :global(svg),
  .big-ic :global(svg),
  .small-ic :global(svg) {
    width: 100%;
    height: 100%;
  }
  .temp {
    font-size: clamp(12px, calc(var(--i) * 0.45), 18px);
    font-weight: 500;
  }
  .hl {
    display: flex;
    flex-direction: column;
    font-size: clamp(9px, calc(var(--i) * 0.3), 12px);
    line-height: 1.2;
  }
  .lo {
    opacity: 0.6;
  }

  .place {
    font-weight: 600;
    margin-bottom: 6px;
  }
  .now {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .big-ic {
    width: 44px;
    height: 44px;
  }
  .big {
    font-size: 30px;
    font-weight: 300;
    font-variant-numeric: tabular-nums;
  }
  .info {
    display: flex;
    flex-direction: column;
    font-size: 11.5px;
  }
  .hours {
    display: flex;
    justify-content: space-between;
    margin-top: 10px;
    padding-top: 8px;
    border-top: 1px solid rgb(255 255 255 / 0.08);
  }
  .h {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 2px;
    font-size: 11px;
    font-variant-numeric: tabular-nums;
  }
  .small-ic {
    width: 20px;
    height: 20px;
  }
  .dim {
    opacity: 0.6;
  }
  .error {
    font-size: 11px;
    color: #ffb4b4;
    overflow-wrap: anywhere;
  }
</style>
