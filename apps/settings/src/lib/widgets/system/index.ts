import "./i18n";
import type { WidgetDef } from "../types";
import View from "./View.svelte";
import Settings from "./Settings.svelte";
import PopSettings from "./PopSettings.svelte";
import { asSchema, fromSchema } from "../shared/schema";
import options from "./options.json";

// Keep these types in step with options.json (Rust reads it in apps/dock/src/widgets/system.rs).

/** Everything the widget can show, in the default display order. */
export const METRICS = ["cpu", "cores", "cpuTemp", "ram", "gpu", "gpuTemp", "gpuMem", "disk", "diskSpace", "net", "battery"] as const;
export type MetricKey = (typeof METRICS)[number];

/** Extra lines under the hover tiles (pairs share a line: first left, second right). */
export const FOOTER = ["gpuName", "uptime", "ram", "disk", "net"] as const;
export type FootKey = (typeof FOOTER)[number];

export type Format = "rings" | "bars" | "text" | "graph";
const FORMATS: readonly Format[] = ["rings", "bars", "text", "graph"];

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
  /** A different format for some metrics ("cores" always draws its columns). */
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

const isObj = (v: any) => v && typeof v === "object" && !Array.isArray(v);
const pick = <K extends string>(v: any, all: readonly K[]): K[] | null =>
  Array.isArray(v) ? [...new Set(v.filter((x): x is K => all.includes(x)))] : null;

const { defaults, migrate: normalize } = fromSchema<SystemOpts>(asSchema(options));

/** The schema's rules, after the keys saved before the card / hover split (`cards`, `cardStyle`, one
 *  switch per metric) become today's ones and the lists and `styles` are cut to what is known. */
function migrate(o: unknown): SystemOpts {
  const src: any = isObj(o) ? o : {};
  const raw: any = { ...src };
  const fresh = !isObj(src.hover); // saved before the card / hover split
  // Card.
  let show = pick(src.show, METRICS);
  // The first version had one switch per metric.
  if (!show) show = src.show === undefined && ["cpu", "ram", "battery"].some((k) => k in src) ? (["cpu", "ram", "battery"] as const).filter((k) => src[k] ?? true) : defaults().show;
  // Used to be shown in METRICS order whatever the list said.
  raw.show = fresh ? METRICS.filter((k) => show!.includes(k)) : show;
  raw.styles = {};
  if (isObj(src.styles)) for (const k of METRICS) if (FORMATS.includes(src.styles[k])) raw.styles[k] = src.styles[k];
  // Hover: its own keys, or what the old top-level keys meant.
  const h: any = fresh ? {} : { ...src.hover, metrics: pick(src.hover.metrics, METRICS), footer: pick(src.hover.footer, FOOTER) };
  if (fresh) {
    const cards = pick(src.cards, ["cpu", "gpu", "ram", "gpuMem", "disk", "net", "battery", "gpuName", "uptime"] as const);
    if (cards) {
      h.metrics = cards.filter((k) => k !== "gpuName" && k !== "uptime");
      h.footer = cards.filter((k) => k === "gpuName" || k === "uptime");
      // An empty list used to mean "no popover".
      if (!cards.length && src.pop === undefined) raw.pop = false;
    }
    if (src.cardStyle === "bar") h.style = "bar";
  }
  raw.hover = h;
  const out: any = normalize(raw);
  for (const k of ["cards", "cardStyle", "cpu", "ram", "battery"]) delete out[k];
  return out;
}

export const system: WidgetDef<SystemOpts> = {
  type: "system",
  nameKey: "system.name",
  descKey: "system.desc",
  category: "system",
  icon: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect x="6" y="6" width="12" height="12" rx="2.5"/><rect x="9.5" y="9.5" width="5" height="5" rx="1"/><path d="M9.5 2.5V6M14.5 2.5V6M9.5 18v3.5M14.5 18v3.5M2.5 9.5H6M2.5 14.5H6M18 9.5h3.5M18 14.5h3.5"/></svg>`,
  defaults,
  migrate,
  View,
  Settings,
  PopSettings,
  // system.rs `pop`: no blocks and no lines at the bottom, no panel.
  popEmpty: ({ hover: h }) => !h.metrics.length && !h.footer.length,
};
