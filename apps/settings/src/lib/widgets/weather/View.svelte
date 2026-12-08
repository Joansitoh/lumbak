<script lang="ts">
  // Current weather (Open-Meteo, every 10 min); hover for details and the next hours.
  import { invoke } from "@tauri-apps/api/core";
  import { fade } from "svelte/transition";
  import { t } from "$lib/i18n.svelte";
  import type { GeoPlace, ViewProps, Weather } from "../types";
  import type { WeatherOpts } from "./index";
  import Pop from "../shared/Pop.svelte";
  import Num from "../shared/Num.svelte";
  import { locale, poll } from "../shared/util";
  import { icon, kind } from "./icons";

  let { opts, iconSize, hoverPreview = false, demo = false }: ViewProps<WeatherOpts> = $props();

  let w = $state<Weather | null>(null);
  let failed = $state<string | null>(null);
  let stamp = $state(Date.now());

  $effect(() => {
    const p = opts.place;
    w = null;
    failed = null;
    // Catalog preview: the sample city and forecast, nothing fetched.
    if (demo) {
      w = sample;
      return;
    }
    if (!p) return;
    const { lat, lon } = p;
    let alive = true;
    const stop = poll(async () => {
      try {
        const r = await invoke<Weather>("weather", { lat, lon });
        if (alive) [w, failed, stamp] = [r, null, Date.now()];
      } catch (e) {
        if (alive) failed = String(e);
      }
    }, 10 * 60_000, true);
    return () => {
      alive = false;
      stop();
    };
  });

  const fmt = (v: number, f: boolean, dec: number) => {
    const x = f ? (v * 9) / 5 + 32 : v;
    const r = Math.round(x * 10 ** dec) / 10 ** dec;
    return `${(Object.is(r, -0) ? 0 : r).toFixed(dec)}°`;
  };
  // Settings' hover preview with no city / no data: a sample forecast so the layout is visible.
  const now0 = Date.now();
  const sample: Weather = {
    temp: 21.4,
    feels: 20.1,
    code: 2,
    isDay: true,
    high: 24.3,
    low: 14.8,
    hourly: Array.from({ length: 12 }, (_, i) => [now0 + (i + 1) * 3600_000, 21 - i * 0.6 + (i % 3), [1, 2, 3, 61, 0, 2, 1, 3, 61, 0, 2, 1][i]] as [number, number, number]),
  };
  const SAMPLE_PLACE: GeoPlace = { name: "Madrid", admin: "Madrid", country: "ES", lat: 0, lon: 0 };
  const place = $derived(demo ? SAMPLE_PLACE : opts.place);
  const sampled = $derived(hoverPreview && (!place || (!w && !!failed)));
  const pw = $derived(w ?? (sampled ? sample : null));
  const pplace = $derived(place ?? (sampled ? SAMPLE_PLACE : null));
  const deg = (v: number) => fmt(v, opts.units === "f", opts.decimals);
  const hv = $derived(opts.hover);
  const pdeg = (v: number, dec = hv.decimals) => fmt(v, hv.units === "f", dec);
  const hour = (ms: number) => new Intl.DateTimeFormat(locale(), { hour: "numeric" }).format(ms);
  // ponytail: hourly day/night guessed from the local hour; Open-Meteo's hourly is_day if it matters.
  const dayAt = (ms: number) => ((h) => h >= 7 && h < 20)(new Date(ms).getHours());
  const size = $derived(Math.round(iconSize * 0.72));
  const mono = $derived(opts.iconStyle === "mono");
  const pmono = $derived(hv.iconStyle === "mono");
  const lines = $derived.by(() => {
    const l: { s: string; dim?: boolean }[] = [];
    if (opts.city && place) l.push({ s: place.name });
    if (w) {
      if (opts.text) l.push({ s: t(`weather.k.${kind(w.code)}`) });
      if (opts.feels) l.push({ s: t("weather.feels", { t: deg(w.feels) }) });
      if (opts.hiLo) l.push({ s: deg(w.high) }, { s: deg(w.low), dim: true });
    }
    return l;
  });
  const hf = $derived(lines.length > 2 ? Math.max(7, Math.min(iconSize * 0.3, (iconSize * 1.3) / (1.2 * lines.length))) : null);
  const updated = $derived(
    new Intl.DateTimeFormat(locale(), { hour: "numeric", minute: "2-digit" }).format(stamp),
  );
</script>

<!-- The panel's content width: weather.rs `build_pop` (280 px of box minus border and padding). -->
<Pop {iconSize} width={254} only={hoverPreview}>
  {#if opts.icon || opts.temp || lines.length}
    <div class="wx" class:idle={!w}>
      {#if opts.icon}
        <span class="ic" style:width="{size}px" style:height="{size}px">
          {#key w ? `${w.code}${w.isDay}${mono}` : ""}
            <span transition:fade={{ duration: 400 }}>{@html icon(w?.code ?? 3, w?.isDay ?? true, mono)}</span>
          {/key}
        </span>
      {/if}
      {#if opts.temp}<span class="temp">{#if w}<Num value={w.temp} format={deg} />{:else}—{/if}</span>{/if}
      {#if lines.length}
        <span class="hl" style:font-size={hf ? `${hf}px` : undefined}>
          {#each lines as l}<span class:lo={l.dim}>{l.s}</span>{/each}
        </span>
      {/if}
    </div>
  {/if}

  {#snippet pop()}
    {#if !pplace}
      <div class="dim">{t("weather.noCity")}</div>
    {:else}
      {#if hv.city}<div class="place">{pplace.name}{pplace.admin ? `, ${pplace.admin}` : ""}</div>{/if}
      {#if pw}
        {#if hv.current}
          <div class="now">
            {#if hv.icon}<span class="big-ic">{@html icon(pw.code, pw.isDay, pmono)}</span>{/if}
            <span class="big">{pdeg(pw.temp)}</span>
            <span class="info">
              {#if hv.cond}<b>{t(`weather.k.${kind(pw.code)}`)}</b>{/if}
              {#if hv.feels}<span class="dim">{t("weather.feels", { t: pdeg(pw.feels) })}</span>{/if}
              {#if hv.hiLo}<span class="dim">{t("weather.hiLo", { h: pdeg(pw.high), l: pdeg(pw.low) })}</span>{/if}
            </span>
          </div>
        {/if}
        {#if hv.hourly}
          <div class="hours" class:first={!hv.current} style:grid-template-columns="repeat({Math.max(1, Math.min(hv.hours, pw.hourly.length, 6))}, 1fr)">
            {#each pw.hourly.slice(0, hv.hours) as [ms, c, code] (ms)}
              <span class="h">
                <span class="dim">{hour(ms)}</span>
                {#if hv.hourIcons}<span class="small-ic">{@html icon(code, dayAt(ms), pmono)}</span>{/if}
                <span>{pdeg(c, 0)}</span>
              </span>
            {/each}
          </div>
        {/if}
        {#if hv.updated}<div class="dim upd">{t("weather.updated", { t: updated })}</div>{/if}
      {:else if failed && !sampled}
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
    display: grid;
    gap: 6px 0;
    /* Under a rule as wide as the panel (weather.slint's FlRule, 9 px above the hours). */
    margin: 10px calc(-1 * var(--fl-px)) 0;
    padding: 8px 12px 0;
    border-top: 1px solid var(--fl-line);
  }
  .h {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 2px;
    font-size: 11px;
    font-variant-numeric: tabular-nums;
  }
  .hours.first {
    margin-top: 0;
    padding-top: 0;
    border-top: 0;
  }
  .upd {
    margin-top: 6px;
    font-size: 10.5px;
  }
  .small-ic {
    width: 20px;
    height: 20px;
  }
  /* Windows 11's secondary / tertiary text (shared/fluent.css). */
  .dim {
    color: var(--fl-text2);
  }
  .dim.upd {
    color: var(--fl-text3);
  }
  .error {
    font-size: 11px;
    color: #ff99a4; /* Windows' critical text (dark theme) */
    overflow-wrap: anywhere;
  }
</style>
