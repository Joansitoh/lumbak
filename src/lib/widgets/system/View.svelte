<script lang="ts">
  // CPU, GPU, temperatures, memory, disk, network, battery (every 2 s) as rings, bars or text;
  // hover for every number at once. The samples come from one shared sampler in Rust (system.rs).
  import { invoke } from "@tauri-apps/api/core";
  import { t } from "$lib/i18n.svelte";
  import type { SystemStats, ViewProps } from "../types";
  import { METRICS, type MetricKey, type SystemOpts } from "./index";
  import Pop from "../shared/Pop.svelte";
  import Ring from "../shared/Ring.svelte";
  import Bar from "../shared/Bar.svelte";
  import Spark from "../shared/Spark.svelte";
  import Num from "../shared/Num.svelte";
  import { nextId, onEvent, pctColor, whileVisible } from "../shared/util";

  let { opts, iconSize, top, preview = false }: ViewProps<SystemOpts> = $props();

  let s = $state<SystemStats | null>(null);
  // Network has no 100 %: bars/rings are relative to the recent peak.
  let netPeak = 256 * 1024;
  // The last two minutes of each metric (one per sample). Network keeps bytes/s.
  const SLOTS = 60;
  let history = $state.raw<Partial<Record<MetricKey, number[]>>>({});
  function record(s: SystemStats) {
    const next = { ...history };
    for (const k of METRICS) {
      const m = metric(k, s);
      if (m) next[k] = [...(next[k] ?? []).slice(1 - SLOTS), k === "net" ? m.num : m.value];
    }
    history = next;
  }
  const peakOf = (k: string) => (k === "net" ? Math.max(256 * 1024, ...(history.net ?? [])) : 100);
  type Sample = SystemStats & { seq: number };
  // While visible: Rust's history so far (replayed as if it had been live here), then each new sample.
  $effect(() =>
    whileVisible(() => {
      const id = nextId();
      let last = -1, early: Sample[] | null = [];
      const take = (x: Sample) => {
        if (x.seq <= last) return;
        last = x.seq;
        s = x;
        netPeak = Math.max(netPeak * 0.97, (x.netDown ?? 0) + (x.netUp ?? 0), 256 * 1024);
        record(x);
      };
      const off = onEvent<Sample>("system", (x) => (early ? early.push(x) : take(x)));
      invoke<Sample[]>("system_watch", { id }).then(
        (h) => {
          history = {};
          netPeak = 256 * 1024;
          [...h, ...early!].forEach(take);
          early = null;
        },
        () => (early = null),
      );
      return () => {
        off();
        invoke("system_unwatch", { id }).catch(() => {});
      };
    }),
  );

  const batColor = (p: number) => (p <= 15 ? "#ff5a5f" : p <= 30 ? "#f5b301" : "#4cd277");
  const tempColor = (c: number) => (c >= 85 ? "#ff5a5f" : c >= 70 ? "#f5b301" : "#4cd277");
  const gb = (b: number) => (b / 1024 ** 3).toFixed(1);
  const pct = (v: number) => `${Math.round(v)}%`;
  const deg = (v: number) => `${Math.round(v)}°`;
  /** bytes/s → "820 K", "3.2 M". */
  function rate(b: number): string {
    const u = ["B", "K", "M", "G"];
    let i = 0;
    while (b >= 1000 && i < 3) [b, i] = [b / 1024, i + 1];
    return `${b < 10 && i ? b.toFixed(1) : Math.round(b)} ${u[i]}`;
  }
  const ratio = (a?: number | null, b?: number | null) => (a != null && b ? (a / b) * 100 : null);
  function uptime(sec: number) {
    const [d, h, m] = [Math.floor(sec / 86400), Math.floor((sec % 86400) / 3600), Math.floor((sec % 3600) / 60)];
    return d ? `${d} d ${h} h` : h ? `${h} h ${m} min` : `${m} min`;
  }

  /** value: 0–100 for the ring/bar; num + fmt: the text. null when this PC doesn't have it. */
  type Metric = { value: number; num: number; fmt: (v: number) => string; color: string };
  function metric(k: MetricKey, s: SystemStats): Metric | null {
    const p = (v: number | null | undefined, color: (v: number) => string = pctColor): Metric | null =>
      v == null ? null : { value: v, num: v, fmt: pct, color: color(v) };
    const temp = (v: number | null | undefined): Metric | null =>
      v == null ? null : { value: v, num: v, fmt: deg, color: tempColor(v) };
    switch (k) {
      case "cpu": return p(s.cpu);
      case "ram": return p(ratio(s.ramUsed, s.ramTotal));
      case "gpu": return p(s.gpu);
      case "gpuMem": return p(ratio(s.gpuMemUsed, s.gpuMemTotal));
      case "gpuTemp": return temp(s.gpuTemp);
      case "cpuTemp": return temp(s.cpuTemp);
      case "disk": return p(s.disk);
      case "diskSpace": return p(ratio(s.diskUsed, s.diskTotal));
      case "battery": return p(s.battery, batColor);
      case "net": {
        if (s.netDown == null) return null;
        const total = s.netDown + (s.netUp ?? 0);
        return { value: (total / netPeak) * 100, num: s.netDown, fmt: (v) => `↓${rate(v)}`, color: "var(--accent, #4f9dff)" };
      }
    }
  }
  const shown = $derived(
    METRICS.filter((k) => opts.show.includes(k)).flatMap((k) => {
      const m = s ? metric(k, s) : null;
      // Before the first numbers arrive, show empty cells so the layout doesn't jump.
      return m ? [{ key: k, ...m }] : s ? [] : [{ key: k, value: 0, num: 0, fmt: pct, color: "transparent" }];
    }),
  );
  const ring = $derived(Math.round(iconSize * 0.78));

  // Hover card: a grid of small tiles, every number this PC has.
  type Tile = { key: string; label: string; value: string; unit: string; bar: number | null; color: string; note?: string; noteColor?: string; title?: string };
  const tiles = $derived.by<Tile[]>(() => {
    if (!s) return [];
    const out: Tile[] = [];
    const tile = (key: string, v: number | null | undefined, extra: Partial<Tile> = {}) => {
      if (v == null) return;
      out.push({ key, label: t(`system.short.${key}`), value: String(Math.round(v)), unit: "%", bar: v, color: pctColor(v), ...extra });
    };
    const tempNote = (c: number | null | undefined) => (c == null ? {} : { note: deg(c), noteColor: tempColor(c) });
    const used = (u?: number | null, tot?: number | null) => (u != null && tot ? `${gb(u)}/${gb(tot)} GB` : undefined);
    tile("cpu", s.cpu, tempNote(s.cpuTemp));
    tile("gpu", s.gpu, { ...tempNote(s.gpuTemp), title: s.gpuName ?? undefined });
    tile("ram", ratio(s.ramUsed, s.ramTotal), { note: used(s.ramUsed, s.ramTotal) });
    tile("gpuMem", ratio(s.gpuMemUsed, s.gpuMemTotal), { note: used(s.gpuMemUsed, s.gpuMemTotal) });
    const c = ratio(s.diskUsed, s.diskTotal);
    tile("disk", s.disk, {
      note: c == null ? undefined : `C: ${Math.round(c)}%`,
      title: s.diskTotal && s.diskUsed != null ? t("system.free", { free: gb(s.diskTotal - s.diskUsed) }) : undefined,
    });
    if (s.netDown != null) {
      const [n, u] = rate(s.netDown).split(" ");
      const total = s.netDown + (s.netUp ?? 0);
      out.push({ key: "net", label: t("system.short.net"), value: `↓${n}`, unit: `${u}/s`, bar: (total / netPeak) * 100, color: "var(--accent, #4f9dff)", note: `↑${rate(s.netUp ?? 0)}` });
    }
    if (s.battery != null) tile("battery", s.battery, { color: batColor(s.battery), note: s.charging ? "⚡" : undefined });
    return out.filter((x) => (opts.cards as string[]).includes(x.key));
  });
</script>

<Pop
  {top}
  preview={preview || !opts.cards.length}
  {iconSize}
  width={opts.cardStyle === "graph" ? 320 : tiles.length > 2 || !s ? 318 : 230}
>
  <div class="sys {opts.format}" class:idle={!s} style:--rows={Math.min(3, shown.length)}>
    {#each shown as m (m.key)}
      {#if opts.format === "rings"}
        <span class="cell">
          <Ring value={m.value} color={m.color} size={ring} stroke={Math.max(2.5, ring * 0.1)}>
            <span class="in" class:small={m.key === "net"}><Num value={m.num} format={m.key === "net" ? rate : (v) => String(Math.round(v))} /></span>
          </Ring>
          <span class="lbl">{t(`system.short.${m.key}`)}</span>
        </span>
      {:else if opts.format === "bars"}
        <span class="line">
          <span class="lbl">{t(`system.short.${m.key}`)}</span>
          <Bar value={m.value} color={m.color} width="calc(var(--i) * 1.2)" />
          <span class="v"><Num value={m.num} format={m.fmt} /></span>
        </span>
      {:else if opts.format === "graph"}
        <span class="chart">
          <span class="cap"><span class="lbl">{t(`system.short.${m.key}`)}</span><Num value={m.num} format={m.fmt} /></span>
          <Spark data={history[m.key] ?? []} max={peakOf(m.key)} color={m.color} width="calc(var(--i) * 1.5)" height={Math.round(iconSize * 0.5)} />
        </span>
      {:else}
        <span class="txt"><span class="lbl">{t(`system.short.${m.key}`)}</span> <Num value={m.num} format={m.fmt} /></span>
      {/if}
    {/each}
  </div>

  {#snippet pop()}
    {#if s}
      {@const graph = opts.cardStyle === "graph"}
      <div class="tiles" class:graph style:--cols={Math.min(graph ? 2 : 3, tiles.length)}>
        {#each tiles as tl (tl.key)}
          <div class="tl" title={tl.title}>
            <div class="tl-top">
              <span>{tl.label}</span>
              {#if tl.note}<span class="note" style:color={tl.noteColor}>{tl.note}</span>{/if}
            </div>
            <div class="tl-val">{tl.value}<small>{tl.unit}</small></div>
            {#if graph}
              <div class="area">
                <Spark data={history[tl.key as MetricKey] ?? []} max={peakOf(tl.key)} color={tl.color} height={34} />
              </div>
            {:else if tl.bar != null}
              <Bar value={tl.bar} color={tl.color} width="100%" height={3} />
            {/if}
          </div>
        {/each}
      </div>
      <div class="foot">
        {#if s.gpuName && opts.cards.includes("gpuName")}<span class="gpu">{s.gpuName}</span>{/if}
        {#if opts.cards.includes("uptime")}<span>{t("system.uptime", { t: uptime(s.uptime) })}</span>{/if}
      </div>
    {:else}
      <div class="foot">{t("widget.loading")}</div>
    {/if}
  {/snippet}
</Pop>

<style>
  .sys {
    display: flex;
    align-items: center;
    gap: calc(var(--i) * 0.3);
    height: 100%;
    padding: 0 4px;
    font-size: clamp(10px, calc(var(--i) * 0.32), 12px);
    font-variant-numeric: tabular-nums;
    line-height: 1.15;
    transition: opacity 0.3s;
  }
  .idle {
    opacity: 0.5;
  }
  /* Up to 3 per column, then a new column. */
  .bars,
  .text {
    display: grid;
    grid-template-rows: repeat(var(--rows), auto);
    grid-auto-flow: column;
    align-content: center;
    column-gap: 12px;
    row-gap: 2px;
  }
  .cell {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 1px;
  }
  .in {
    font-size: clamp(9px, calc(var(--i) * 0.26), 12px);
    font-weight: 600;
  }
  .in.small {
    font-size: clamp(7px, calc(var(--i) * 0.19), 10px);
    white-space: nowrap;
  }
  .rings .lbl {
    font-size: 0.75em;
    opacity: 0.6;
    letter-spacing: 0.04em;
  }
  .line {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .line .lbl {
    width: 2.9em;
    opacity: 0.7;
  }
  .line .v {
    min-width: 3.4em;
    text-align: right;
  }
  .txt {
    white-space: nowrap;
  }
  .txt .lbl {
    opacity: 0.6;
  }

  .tiles {
    display: grid;
    grid-template-columns: repeat(var(--cols), 1fr);
    gap: 6px;
  }
  .tl {
    display: grid;
    gap: 3px;
    min-width: 0;
    padding: 6px 8px 7px;
    border-radius: 9px;
    background: rgb(255 255 255 / 0.05);
    box-shadow: inset 0 0 0 1px rgb(255 255 255 / 0.06);
  }
  .tl-top {
    display: flex;
    justify-content: space-between;
    gap: 4px;
    font-size: 9.5px;
    font-weight: 600;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    white-space: nowrap;
  }
  .tl-top > span:first-child {
    opacity: 0.55;
  }
  .note {
    overflow: hidden;
    text-overflow: ellipsis;
    letter-spacing: 0;
    text-transform: none;
    font-variant-numeric: tabular-nums;
    opacity: 0.85;
  }
  .tl-val {
    font-size: 17px;
    font-weight: 650;
    line-height: 1.05;
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }
  .tl-val small {
    margin-left: 1px;
    font-size: 10.5px;
    font-weight: 500;
    opacity: 0.55;
  }
  .chart {
    display: grid;
    gap: 1px;
  }
  .cap {
    display: flex;
    justify-content: space-between;
    gap: 6px;
    font-size: 0.85em;
  }
  .cap .lbl {
    opacity: 0.6;
  }
  /* The chart runs edge to edge along the bottom of its card. */
  .graph .tl {
    overflow: hidden;
    padding-bottom: 0;
  }
  .graph .tl-val {
    font-size: 20px;
  }
  .area {
    margin: 0 -8px;
    padding-right: 3px; /* room for the dot */
  }
  .tiles:empty,
  .foot:empty {
    display: none;
  }
  .foot {
    display: flex;
    justify-content: space-between;
    gap: 10px;
    margin-top: 8px;
    font-size: 10.5px;
    opacity: 0.5;
    white-space: nowrap;
  }
  .gpu {
    overflow: hidden;
    text-overflow: ellipsis;
  }
</style>
