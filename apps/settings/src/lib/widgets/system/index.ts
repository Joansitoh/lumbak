import "./i18n";
import type { WidgetDef } from "../types";
import View from "./View.svelte";
import Settings from "./Settings.svelte";
import PopSettings from "./PopSettings.svelte";

/** Everything the widget can show, in the default display order. */
export const METRICS = ["cpu", "cpuTemp", "ram", "gpu", "gpuTemp", "gpuMem", "disk", "diskSpace", "net", "battery"] as const;
export type MetricKey = (typeof METRICS)[number];

/** Extra lines under the hover tiles (pairs share a line: first left, second right). */
export const FOOTER = ["gpuName", "uptime", "ram", "disk", "net"] as const;
export type FootKey = (typeof FOOTER)[number];

export type Format = "rings" | "bars" | "text" | "graph";

/** Warning thresholds and colors. Each part (card, hover) has its own copy. */
export type Look = {
  /** auto: colors change with the thresholds; accent: always the accent color. */
  colors: "auto" | "accent";
  /** Usage % (CPU, RAM, GPU, VRAM, disk) that turns amber / red. */
  warnUse: number;
  critUse: number;
  /** Temperature in °C. */
  warnTemp: number;
  critTemp: number;
  /** Battery %, amber / red at or below. */
  warnBat: number;
  critBat: number;
  /** "" = automatic (accent for usage, green for temperature and battery). */
  okColor: string;
  warnColor: string;
  critColor: string;
};

export type HoverOpts = Look & {
  /** Tiles, in order. */
  metrics: MetricKey[];
  footer: FootKey[];
  /** What each tile draws under its number. */
  style: "graph" | "bar" | "number";
  /** 0 = automatic. */
  columns: 0 | 1 | 2 | 3;
  labels: boolean;
  units: boolean;
  tempUnit: "c" | "f";
  netUnit: "bytes" | "bits";
  /** Decimals of the percentages and temperatures. */
  precision: 0 | 1;
  /** Samples (2 s each) the graph shows. */
  history: number;
  /** Small notes on the tiles. */
  detTemp: boolean;
  detUsed: boolean;
  detDisk: "pct" | "free" | "off";
  detNetUp: boolean;
  detCharging: boolean;
};

export type SystemOpts = Look & {
  /** Shown in the dock, in this order. Unavailable ones (no battery, no sensor…) are skipped. */
  show: MetricKey[];
  format: Format;
  /** A different format for some metrics. */
  styles: Partial<Record<MetricKey, Format>>;
  labels: boolean;
  /** Show % and ° after the numbers. */
  units: boolean;
  tempUnit: "c" | "f";
  netUnit: "bytes" | "bits";
  netDir: "down" | "up" | "total";
  spacing: "compact" | "normal" | "wide";
  /** Samples (2 s each) the graph format shows. */
  history: number;
  /** Everything that only the hover popover uses. */
  hover: HoverOpts;
};

const look = (): Look => ({ colors: "auto", warnUse: 60, critUse: 85, warnTemp: 70, critTemp: 85, warnBat: 30, critBat: 15, okColor: "", warnColor: "#f5b301", critColor: "#ff5a5f" });

const defaults = (): SystemOpts => ({
  ...look(),
  show: ["cpu", "ram", "gpu", "battery"],
  format: "rings",
  styles: {},
  labels: true,
  units: true,
  tempUnit: "c",
  netUnit: "bytes",
  netDir: "down",
  spacing: "normal",
  history: 60,
  hover: {
    ...look(),
    metrics: ["cpu", "gpu", "ram", "gpuMem", "disk", "net", "battery"],
    footer: ["gpuName", "uptime"],
    style: "graph",
    columns: 0,
    labels: true,
    units: true,
    tempUnit: "c",
    netUnit: "bytes",
    precision: 0,
    history: 60,
    detTemp: true,
    detUsed: true,
    detDisk: "pct",
    detNetUp: true,
    detCharging: true,
  },
});

const isObj = (v: any) => v && typeof v === "object" && !Array.isArray(v);
/** Keep the keys of `d` whose saved value has the same type (and is allowed); everything else is the default. */
function over<T extends object>(d: T, o: any, allowed: Partial<Record<keyof T, readonly any[]>> = {}): T {
  const out: any = { ...d };
  if (!isObj(o)) return out;
  for (const k of Object.keys(d) as (keyof T)[]) {
    const v = o[k];
    if (typeof v !== typeof d[k] || Array.isArray(v) !== Array.isArray(d[k]) || v === null) continue;
    if (typeof v === "number" && !Number.isFinite(v)) continue;
    if (allowed[k] && !allowed[k]!.includes(v)) continue;
    out[k] = v;
  }
  return out;
}
const pick = <K extends string>(v: any, all: readonly K[]): K[] | null =>
  Array.isArray(v) ? [...new Set(v.filter((x): x is K => all.includes(x)))] : null;

const ENUMS = {
  colors: ["auto", "accent"],
  format: ["rings", "bars", "text", "graph"],
  tempUnit: ["c", "f"],
  netUnit: ["bytes", "bits"],
  netDir: ["down", "up", "total"],
  spacing: ["compact", "normal", "wide"],
  style: ["graph", "bar", "number"],
  columns: [0, 1, 2, 3],
  precision: [0, 1],
  detDisk: ["pct", "free", "off"],
} as const;

export const system: WidgetDef<SystemOpts> = {
  type: "system",
  nameKey: "system.name",
  descKey: "system.desc",
  category: "system",
  icon: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect x="6" y="6" width="12" height="12" rx="2.5"/><rect x="9.5" y="9.5" width="5" height="5" rx="1"/><path d="M9.5 2.5V6M14.5 2.5V6M9.5 18v3.5M14.5 18v3.5M2.5 9.5H6M2.5 14.5H6M18 9.5h3.5M18 14.5h3.5"/></svg>`,
  defaults,
  migrate: (o) => {
    o = isObj(o) ? o : {};
    const d = defaults();
    const out = { ...o, ...over(d, o, ENUMS) } as SystemOpts & Record<string, any>;
    for (const k of ["cards", "cardStyle", "cpu", "ram", "battery"]) delete out[k];
    const fresh = !isObj(o.hover); // saved before the card / hover split
    // Card.
    let show = pick(o.show, METRICS);
    // The first version had one switch per metric.
    if (!show) show = o.show === undefined && ["cpu", "ram", "battery"].some((k) => k in o) ? (["cpu", "ram", "battery"] as const).filter((k) => o[k] ?? true) : d.show;
    // Used to be shown in METRICS order whatever the list said.
    out.show = fresh ? METRICS.filter((k) => show!.includes(k)) : show;
    out.styles = {};
    if (isObj(o.styles)) for (const k of METRICS) if (ENUMS.format.includes(o.styles[k])) out.styles[k] = o.styles[k];
    // Hover: its own keys, or what the old top-level keys meant.
    const h = over(d.hover, o.hover, ENUMS) as HoverOpts;
    if (fresh) {
      const cards = pick(o.cards, ["cpu", "gpu", "ram", "gpuMem", "disk", "net", "battery", "gpuName", "uptime"] as const);
      if (cards) {
        h.metrics = cards.filter((k) => k !== "gpuName" && k !== "uptime") as MetricKey[];
        h.footer = cards.filter((k) => k === "gpuName" || k === "uptime") as FootKey[];
        // An empty list used to mean "no popover".
        if (!cards.length && o.pop === undefined) out.pop = false;
      }
      if (o.cardStyle === "bar") h.style = "bar";
    } else {
      h.metrics = pick(o.hover.metrics, METRICS) ?? h.metrics;
      h.footer = pick(o.hover.footer, FOOTER) ?? h.footer;
    }
    out.hover = h;
    return out;
  },
  View,
  Settings,
  PopSettings,
};
