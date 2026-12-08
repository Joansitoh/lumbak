<script lang="ts">
  // CPU (also per logical processor), GPU, temperatures, memory, disk (the space: one per fixed
  // drive), network, battery (every 2 s). The card (opts) and the
  // hover popover (opts.hover) have separate options: which metrics, how they look, units, colors.
  // The samples come from one shared sampler in Rust (system.rs).
  import { invoke } from "@tauri-apps/api/core";
  import { t } from "$lib/i18n.svelte";
  import type { SystemStats, ViewProps } from "../types";
  import { METRICS, type Format, type Look, type MetricKey, type SystemOpts } from "./index";
  import Pop from "../shared/Pop.svelte";
  import Ring from "../shared/Ring.svelte";
  import Bar from "../shared/Bar.svelte";
  import Spark from "../shared/Spark.svelte";
  import Num from "../shared/Num.svelte";
  import { untrack } from "svelte";
  import { nextId, onEvent, poll, whileVisible } from "../shared/util";

  let { opts, iconSize, hoverPreview = false, demo = false }: ViewProps<SystemOpts> = $props();
  const hv = $derived(opts.hover);

  let s = $state<SystemStats | null>(null);
  // Network has no 100 %: bars/rings are relative to the recent peak.
  let netPeak = 256 * 1024;
  // The last two minutes of each metric (one per sample). Network keeps bytes/s: down, up, total.
  const SLOTS = 60;
  let history = $state.raw<Record<string, number[]>>({});
  function record(s: SystemStats) {
    const next = { ...history };
    const put = (k: string, v: number) => (next[k] = [...(next[k] ?? []).slice(1 - SLOTS), v]);
    for (const k of METRICS) {
      const m = raw(k, s);
      if (m) put(k, k === "net" ? m.raw : m.value);
    }
    if (s.netDown != null) {
      put("netUp", s.netUp ?? 0);
      put("netTotal", s.netDown + (s.netUp ?? 0));
    }
    for (const d of s.drives ?? []) put(`drive:${d.root}`, drivePct(d));
    history = next;
  }
  const peakOf = (k: string) => (k.startsWith("net") ? Math.max(256 * 1024, ...(history[k] ?? [])) : 100);
  /** Last `n` samples of a history. */
  const tail = (k: string, n: number) => {
    const h = (history[k] ?? []).slice(-n);
    // Settings' hover preview: a sample wave where there's no history (no sensor, just opened).
    if (h.length || !hoverPreview) return h;
    const f = k.startsWith("net") ? 4000 : 1;
    return Array.from({ length: n }, (_, i) => (45 + 30 * Math.sin(i / 4) + 10 * Math.sin(i / 1.7)) * f);
  };
  /** Settings' hover preview only: real numbers where there are some, sample ones for what this PC lacks. */
  const DEMO_CORES = [31, 12, 54, 8, 22, 17, 40, 9];
  function sample(x: SystemStats | null): SystemStats {
    return {
      cpu: x?.cpu ?? 23, ramUsed: x?.ramUsed ?? 9.4 * 1024 ** 3, ramTotal: x?.ramTotal ?? 16 * 1024 ** 3,
      battery: x?.battery ?? 82, charging: x ? x.charging || x.battery == null : true, uptime: x?.uptime ?? 93600,
      gpu: x?.gpu ?? 41, gpuName: x?.gpuName ?? "GPU", gpuMemUsed: x?.gpuMemUsed ?? 3.2 * 1024 ** 3,
      gpuMemTotal: x?.gpuMemTotal ?? 8 * 1024 ** 3, gpuTemp: x?.gpuTemp ?? 58, gpuFan: x?.gpuFan ?? null,
      cpuTemp: x?.cpuTemp ?? 52, netDown: x?.netDown ?? 1.2 * 1024 ** 2, netUp: x?.netUp ?? 180 * 1024,
      disk: x?.disk ?? 7, diskRead: x?.diskRead ?? null, diskWrite: x?.diskWrite ?? null,
      diskUsed: x?.diskUsed ?? 310 * 1024 ** 3, diskTotal: x?.diskTotal ?? 500 * 1024 ** 3,
      drives: x?.drives?.length ? x.drives : [{ root: "C:", used: 310 * 1024 ** 3, total: 500 * 1024 ** 3 }, { root: "D:", used: 620 * 1024 ** 3, total: 1000 * 1024 ** 3 }],
      cores: x?.cores?.length ? x.cores : DEMO_CORES,
    };
  }
  const pv = $derived(hoverPreview ? sample(s) : s);
  type Sample = SystemStats & { seq: number };
  // Catalog preview: made-up numbers that drift a little every 2 s, nothing read from this PC.
  $effect(() => {
    if (!demo) return;
    let i = 0;
    const next = () =>
      untrack(() => {
        const wave = (mid: number, amp: number) => Math.max(0, mid + amp * Math.sin(i / 3) + (amp / 2) * Math.sin(i / 1.3));
        const cores = DEMO_CORES.map((c, j) => Math.max(0, Math.min(100, c + 8 * Math.sin(i / 2 + j))));
        const x: SystemStats = { ...sample(null), cpu: wave(24, 9), gpu: wave(38, 8), disk: wave(6, 4), netDown: wave(1.1, 0.6) * 1024 ** 2, netUp: wave(160, 70) * 1024, cores };
        s = x;
        netPeak = Math.max(netPeak * 0.97, (x.netDown ?? 0) + (x.netUp ?? 0), 256 * 1024);
        record(x);
        i++;
      });
    untrack(() => (history = {}));
    for (let k = 0; k < SLOTS; k++) next(); // a full graph from the start
    return poll(next, 2000);
  });
  // While visible: Rust's history so far (replayed as if it had been live here), then each new sample.
  $effect(() =>
    demo ? undefined : whileVisible(() => {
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

  const ACCENT = "var(--accent, #4f9dff)";
  const gb = (b: number) => (b / 1024 ** 3).toFixed(1);
  const ratio = (a?: number | null, b?: number | null) => (a != null && b ? (a / b) * 100 : null);
  const drivePct = (d: { used: number; total: number }) => (d.total ? (d.used / d.total) * 100 : 0);
  function uptime(sec: number) {
    const [d, h, m] = [Math.floor(sec / 86400), Math.floor((sec % 86400) / 3600), Math.floor((sec % 3600) / 60)];
    return d ? `${d} d ${h} h` : h ? `${h} h ${m} min` : `${m} min`;
  }

  type Kind = "use" | "temp" | "bat" | "net";
  /** value: 0–100 for the ring / bar / graph; raw: % / °C / bytes/s. null when this PC doesn't have it. */
  type Raw = { value: number; raw: number; kind: Kind };
  function raw(k: MetricKey, s: SystemStats): Raw | null {
    const mk = (v: number | null | undefined, kind: Kind = "use"): Raw | null => (v == null ? null : { value: v, raw: v, kind });
    switch (k) {
      case "cpu": return mk(s.cpu);
      // Shown once Windows has two samples of each processor; coloured by the whole CPU.
      case "cores": return s.cores?.length ? mk(s.cpu) : null;
      case "ram": return mk(ratio(s.ramUsed, s.ramTotal));
      case "gpu": return mk(s.gpu);
      case "gpuMem": return mk(ratio(s.gpuMemUsed, s.gpuMemTotal));
      case "gpuTemp": return mk(s.gpuTemp, "temp");
      case "cpuTemp": return mk(s.cpuTemp, "temp");
      case "disk": return mk(s.disk);
      case "diskSpace": return mk(ratio(s.diskUsed, s.diskTotal));
      case "battery": return mk(s.battery, "bat");
      case "net": return s.netDown == null ? null : { value: ((s.netDown + (s.netUp ?? 0)) / netPeak) * 100, raw: s.netDown, kind: "net" };
    }
  }

  /** Color of a value by the thresholds of `l` (the card's or the hover's). */
  function color(kind: Kind, v: number, l: Look): string {
    const ok = l.okColor || (kind === "use" || kind === "net" || l.colors === "accent" ? ACCENT : "#4cd277");
    if (l.colors === "accent" || kind === "net") return ok;
    if (kind === "bat") return v <= l.critBat ? l.critColor : v <= l.warnBat ? l.warnColor : ok;
    const [w, c] = kind === "use" ? [l.warnUse, l.critUse] : [l.warnTemp, l.critTemp];
    return v >= c ? l.critColor : v >= w ? l.warnColor : ok;
  }

  type Fmt = { units: boolean; tempUnit: "c" | "f"; netUnit: "bytes" | "bits"; precision: number };
  const dec = (v: number, p: number) => v.toFixed(p);
  /** bytes/s → ["820", "K"], ["3.2", "M"] (bits: ["8.2", "Mb"]). */
  function rateParts(b: number, bits: boolean): [string, string] {
    const u = bits ? ["b", "Kb", "Mb", "Gb"] : ["B", "K", "M", "G"];
    const base = bits ? 1000 : 1024;
    if (bits) b *= 8;
    let i = 0;
    while (b >= 1000 && i < 3) [b, i] = [b / base, i + 1];
    return [b < 10 && i ? b.toFixed(1) : String(Math.round(b)), u[i]];
  }
  const rate = (b: number, f: Fmt) => {
    const [n, u] = rateParts(b, f.netUnit === "bits");
    return f.units ? `${n} ${u}` : n;
  };
  const tconv = (c: number, f: Fmt) => (f.tempUnit === "f" ? (c * 9) / 5 + 32 : c);
  const temp = (c: number, f: Fmt) => dec(tconv(c, f), f.precision) + (f.units ? (f.tempUnit === "f" ? "°F" : "°") : "");
  const pctText = (v: number, f: Fmt) => dec(v, f.precision) + (f.units ? "%" : "");

  const cardFmt = $derived<Fmt>({ units: opts.units, tempUnit: opts.tempUnit, netUnit: opts.netUnit, precision: 0 });
  const netNum = (s: SystemStats) => (opts.netDir === "up" ? (s.netUp ?? 0) : opts.netDir === "total" ? (s.netDown ?? 0) + (s.netUp ?? 0) : (s.netDown ?? 0));
  const arrow = $derived(opts.netDir === "up" ? "↑" : opts.netDir === "total" ? "↕" : "↓");

  /** "cores" draws a column per logical processor, whatever the format. */
  type CardFmt = Format | "cores";
  type Item = { id: string; key: MetricKey; label: string; fmt: CardFmt; kind: Kind; value: number; num: number; color: string; hist: string; bars?: number[] };
  const fmtOf = (k: MetricKey): CardFmt => (k === "cores" ? "cores" : (opts.styles[k] ?? opts.format));
  const items = $derived.by<Item[]>(() =>
    opts.show.flatMap((k): Item[] => {
      const fmt = fmtOf(k);
      // The space: one item per fixed drive ("C:", "D:"...).
      if (k === "diskSpace" && s?.drives?.length)
        return s.drives.map((d) => {
          const v = drivePct(d);
          return { id: `drive:${d.root}`, key: k, label: d.root, fmt, kind: "use" as Kind, value: v, num: v, color: color("use", v, opts), hist: `drive:${d.root}` };
        });
      const label = t(`system.short.${k}`);
      // Before the first numbers arrive, show empty cells so the layout doesn't jump.
      if (!s) return [{ id: k, key: k, label, fmt, kind: "use" as Kind, value: 0, num: 0, color: "transparent", hist: k }];
      const m = raw(k, s);
      if (!m) return [];
      const net = k === "net";
      const hist = net ? (opts.netDir === "up" ? "netUp" : opts.netDir === "total" ? "netTotal" : "net") : k;
      return [{ id: k, key: k, label, fmt, kind: m.kind, value: m.value, num: net ? netNum(s) : m.raw, color: color(m.kind, m.raw, opts), hist, bars: k === "cores" ? s.cores : undefined }];
    }),
  );
  // Until the first numbers: as many empty columns as Windows reports (system.rs does the same).
  const cpuCount = typeof navigator !== "undefined" ? navigator.hardwareConcurrency || 4 : 4;
  /** The text of an item for a (tweening) number. */
  const text = (m: Item, v: number) => (m.kind === "net" ? `${arrow}${rate(v, cardFmt)}` : m.kind === "temp" ? temp(v, cardFmt) : pctText(v, cardFmt));
  const ringText = (m: Item, v: number) => (m.kind === "net" ? rate(v, cardFmt) : dec(m.kind === "temp" ? tconv(v, cardFmt) : v, 0));
  /** Consecutive bars / text items stack in columns of up to 3 rows; rings and graphs stand alone. */
  const blocks = $derived.by(() => {
    const out: { col: boolean; items: Item[]; join: boolean }[] = [];
    const stack = (f: CardFmt) => f === "bars" || f === "text";
    for (let i = 0; i < items.length; ) {
      if (stack(items[i].fmt)) {
        let j = i;
        while (j < items.length && stack(items[j].fmt)) j++;
        const rows = Math.min(3, j - i);
        for (let a = i; a < j; a += rows) out.push({ col: true, items: items.slice(a, Math.min(a + rows, j)), join: a > i });
        i = j;
      } else out.push({ col: false, items: [items[i++]], join: false });
    }
    return out;
  });
  const sp = $derived(({ compact: 0.5, normal: 1, wide: 1.6 } as const)[opts.spacing] ?? 1);
  const ring = $derived(Math.round(iconSize * 0.78));

  // Hover card: a grid of small tiles.
  type Tile = { id: string; key: string; label: string; value: string; unit: string; bar: number; hist: string; color: string; note?: string; noteColor?: string; cores?: number[] };
  const hf = $derived<Fmt>({ units: hv.units, tempUnit: hv.tempUnit, netUnit: hv.netUnit, precision: hv.precision });
  const tiles = $derived.by<Tile[]>(() => {
    const s = pv;
    if (!s) return [];
    const f = hf;
    const out: Tile[] = [];
    for (const k of hv.metrics) {
      // The space: one tile per fixed drive, its used / total underneath.
      if (k === "diskSpace" && s.drives?.length) {
        for (const d of s.drives) {
          const v = drivePct(d);
          const note = hv.detUsed ? `${gb(d.used)}/${gb(d.total)} GB` : undefined;
          out.push({ id: `drive:${d.root}`, key: k, label: hv.labels ? d.root : "", value: dec(v, hv.precision), unit: hv.units ? "%" : "", bar: v, hist: `drive:${d.root}`, color: color("use", v, hv), note });
        }
        continue;
      }
      const m = raw(k, s);
      if (!m) continue;
      const tl: Tile = { id: k, key: k, label: hv.labels ? t(`system.short.${k}`) : "", value: dec(m.raw, hv.precision), unit: hv.units ? "%" : "", bar: m.value, hist: k, color: color(m.kind, m.raw, hv) };
      const tempNote = (c: number | null | undefined) => {
        if (c != null && hv.detTemp) [tl.note, tl.noteColor] = [temp(c, f), color("temp", c, hv)];
      };
      const used = (u?: number | null, tot?: number | null) => {
        if (hv.detUsed && u != null && tot) tl.note = `${gb(u)}/${gb(tot)} GB`;
      };
      if (m.kind === "temp") {
        tl.value = dec(tconv(m.raw, f), hv.precision);
        tl.unit = hv.units ? (f.tempUnit === "f" ? "°F" : "°C") : "";
      }
      if (k === "cpu") tempNote(s.cpuTemp);
      // The whole CPU's number; the busiest processor beside it.
      else if (k === "cores") {
        const top = Math.max(...s.cores);
        [tl.cores, tl.note, tl.noteColor] = [s.cores, t("system.coresMax", { v: pctText(top, f) }), color("use", top, hv)];
      }
      else if (k === "gpu") tempNote(s.gpuTemp);
      else if (k === "ram") used(s.ramUsed, s.ramTotal);
      else if (k === "gpuMem") used(s.gpuMemUsed, s.gpuMemTotal);
      else if (k === "diskSpace") used(s.diskUsed, s.diskTotal);
      else if (k === "disk") {
        const c = ratio(s.diskUsed, s.diskTotal);
        if (hv.detDisk === "pct" && c != null) tl.note = `C: ${Math.round(c)}%`;
        else if (hv.detDisk === "free" && s.diskTotal && s.diskUsed != null) tl.note = t("system.free", { free: gb(s.diskTotal - s.diskUsed) });
      } else if (k === "net") {
        const [n, u] = rateParts(s.netDown!, f.netUnit === "bits");
        tl.value = `↓${n}`;
        tl.unit = hv.units ? `${u}/s` : "";
        if (hv.detNetUp) tl.note = `↑${rate(s.netUp ?? 0, f)}`;
      } else if (k === "battery" && s.charging && hv.detCharging) tl.note = "⚡";
      out.push(tl);
    }
    return out;
  });
  /** Bottom lines: two items per line, first left, second right. */
  const lines = $derived.by<string[][]>(() => {
    const x = pv;
    if (!x) return [];
    const txt = hv.footer.flatMap((k) => {
      if (k === "gpuName") return x.gpuName ? [x.gpuName] : [];
      if (k === "uptime") return [t("system.uptime", { t: uptime(x.uptime) })];
      if (k === "ram") return [`${t("system.short.ram")} ${gb(x.ramUsed)}/${gb(x.ramTotal)} GB`];
      // Every fixed drive's free space, each its own text.
      if (k === "disk") return (x.drives ?? []).map((d) => `${d.root} ${t("system.free", { free: gb(d.total - d.used) })}`);
      return x.netDown == null ? [] : [`↓${rate(x.netDown, hf)}  ↑${rate(x.netUp ?? 0, hf)}`];
    });
    const out: string[][] = [];
    for (let i = 0; i < txt.length; i += 2) out.push(txt.slice(i, i + 2));
    return out;
  });
  const gstyle = $derived(hv.style === "graph");
  const cols = $derived(Math.max(1, Math.min(hv.columns || (gstyle ? 2 : 3), tiles.length || 1)));
  // The content width, as system.rs (PopView.w).
  const popWidth = $derived.by(() => {
    if (!tiles.length) return gstyle ? 294 : 204;
    const tw = gstyle ? (cols === 1 ? 190 : 144) : cols === 1 ? 150 : cols === 2 ? 99 : 280 / 3;
    return Math.round(tw * cols + 6 * (cols - 1));
  });
</script>

<Pop only={hoverPreview} {iconSize} width={popWidth}>
  <div class="sys" class:idle={!s} style:--sp={sp}>
    {#each blocks as b, bi (bi)}
      <span class={b.col ? "col" : "one"} class:join={b.join}>
        {#each b.items as m (m.id)}
          {#if m.fmt === "cores"}
            <span class="cell">
              <span class="cores" class:many={(m.bars?.length || cpuCount) > 8} style:height="{ring}px">
                {#each m.bars?.length ? m.bars : Array<number | null>(cpuCount).fill(null) as c, ci (ci)}
                  <span class="core">{#if c != null}<span style:height="{Math.max(1, (ring * Math.min(100, c)) / 100)}px" style:background={m.color}></span>{/if}</span>
                {/each}
              </span>
              {#if opts.labels}<span class="lbl">{m.label}</span>{/if}
            </span>
          {:else if m.fmt === "rings"}
            <span class="cell">
              <Ring value={m.value} color={m.color} size={ring} stroke={Math.max(2.5, ring * 0.1)}>
                <span class="in" class:small={m.kind === "net"}><Num value={m.num} format={(v) => ringText(m, v)} /></span>
              </Ring>
              {#if opts.labels}<span class="lbl">{m.label}</span>{/if}
            </span>
          {:else if m.fmt === "bars"}
            <span class="line">
              {#if opts.labels}<span class="lbl">{m.label}</span>{/if}
              <Bar value={m.value} color={m.color} width="calc(var(--i) * 1.2)" />
              <span class="v"><Num value={m.num} format={(v) => text(m, v)} /></span>
            </span>
          {:else if m.fmt === "graph"}
            <span class="chart">
              <span class="cap">
                {#if opts.labels}<span class="lbl">{m.label}</span>{/if}
                <Num value={m.num} format={(v) => text(m, v)} />
              </span>
              <Spark data={tail(m.hist, opts.history)} slots={opts.history} max={peakOf(m.hist)} color={m.color} width="calc(var(--i) * 1.5)" height={Math.round(iconSize * 0.5)} />
            </span>
          {:else}
            <span class="txt">
              {#if opts.labels}<span class="lbl">{m.label}</span>{" "}{/if}<Num value={m.num} format={(v) => text(m, v)} />
            </span>
          {/if}
        {/each}
      </span>
    {/each}
  </div>

  {#snippet pop()}
    {#if pv}
      <div class="tiles" class:graph={gstyle} style:--cols={cols}>
        {#each tiles as tl (tl.id)}
          <div class="tl">
            <div class="tl-top">
              <span>{tl.label}</span>
              {#if tl.note}<span class="note" style:color={tl.noteColor}>{tl.note}</span>{/if}
            </div>
            <div class="tl-val">{tl.value}<small>{tl.unit}</small></div>
            {#if tl.cores && hv.style !== "number"}
              <div class="tl-cores" class:tall={gstyle} class:many={tl.cores.length > 24}>
                {#each tl.cores as c, ci (ci)}<span><span style:height="max(1px, {Math.min(100, c)}%)" style:background={tl.color}></span></span>{/each}
              </div>
            {:else if gstyle}
              <div class="area">
                <Spark data={tail(tl.hist, hv.history)} slots={hv.history} max={peakOf(tl.hist)} color={tl.color} height={34} />
              </div>
            {:else if hv.style === "bar"}
              <span class="meter"><i style:width="{Math.max(0, Math.min(100, tl.bar || 0))}%" style:background={tl.color}></i></span>
            {/if}
          </div>
        {/each}
      </div>
      {#each lines as l}
        <div class="foot">{#each l as x}<span class="ft">{x}</span>{/each}</div>
      {/each}
    {:else}
      <div class="foot">{t("widget.loading")}</div>
    {/if}
  {/snippet}
</Pop>

<style>
  .sys {
    display: flex;
    align-items: center;
    gap: calc(var(--i) * 0.3 * var(--sp, 1));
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
  .col {
    display: flex;
    flex-direction: column;
    justify-content: center;
    gap: calc(2px * var(--sp, 1));
  }
  .col.join {
    margin-left: calc((12px - var(--i) * 0.3) * var(--sp, 1));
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
  .cell .lbl {
    font-size: 0.75em;
    opacity: 0.6;
    letter-spacing: 0.04em;
  }
  /* Per processor: a column each, filled from the bottom (system.slint: 3 px wide 1.5 apart, 2 px
     and 1 apart past 8). */
  .cores {
    display: flex;
    align-items: stretch;
    gap: 1.5px;
  }
  .cores.many {
    gap: 1px;
  }
  .core {
    display: flex;
    align-items: flex-end;
    width: 3px;
    background: color-mix(in srgb, currentColor 22%, transparent);
  }
  .cores.many .core {
    width: 2px;
  }
  .core > span {
    width: 100%;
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
    border-radius: 4px;
    background: var(--fl-fill);
    box-shadow: inset 0 0 0 1px var(--fl-stroke);
  }
  /* The panel's meter, as Windows 11's progress bar (system.slint PopMeter): a 1 px track line,
     the value a 3 px rounded bar over it. */
  .meter {
    display: block;
    position: relative;
    height: 3px;
    background: linear-gradient(var(--fl-track), var(--fl-track)) 0 1px / 100% 1px no-repeat;
  }
  .meter i {
    display: block;
    height: 100%;
    border-radius: 1.5px;
    transition:
      width 0.7s cubic-bezier(0.2, 0.8, 0.3, 1),
      background 0.4s;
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
    color: var(--fl-text3);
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
    color: var(--fl-text3);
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
  /* The hover's processors: across the tile, where the bar (6 px) or the graph (34 px) goes. */
  .tl-cores {
    display: flex;
    gap: 2px;
    height: 6px;
  }
  .tl-cores.many {
    gap: 1px;
  }
  .tl-cores.tall {
    height: 34px;
    margin-bottom: 1px;
  }
  .tl-cores > span {
    display: flex;
    flex: 1;
    align-items: flex-end;
    background: var(--fl-fill-hover);
  }
  .tl-cores > span > span {
    width: 100%;
  }
  .tiles:empty,
  .foot:empty {
    display: none;
  }
  .foot {
    display: flex;
    justify-content: space-between;
    gap: 10px;
    margin-top: 3px;
    font-size: 10.5px;
    color: var(--fl-text3);
    white-space: nowrap;
  }
  .tiles + .foot {
    margin-top: 8px;
  }
  .ft {
    overflow: hidden;
    text-overflow: ellipsis;
  }
</style>
