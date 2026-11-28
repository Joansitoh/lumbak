import "./i18n";
import type { WidgetDef } from "../types";
import View from "./View.svelte";
import Settings from "./Settings.svelte";

/** Everything the widget can show in the dock, in display order. */
export const METRICS = ["cpu", "cpuTemp", "ram", "gpu", "gpuTemp", "gpuMem", "disk", "diskSpace", "net", "battery"] as const;
export type MetricKey = (typeof METRICS)[number];

/** Cards (and the two footer lines) of the hover popover, in display order. */
export const CARDS = ["cpu", "gpu", "ram", "gpuMem", "disk", "net", "battery", "gpuName", "uptime"] as const;
export type CardKey = (typeof CARDS)[number];

export type SystemOpts = {
  /** Shown in the hover popover; none = no popover. */
  cards: CardKey[];
  /** Shown in the dock (in METRICS order). Unavailable ones (no battery, no sensor…) are skipped. */
  show: MetricKey[];
  format: "rings" | "bars" | "text" | "graph";
  /** What the hover cards draw under each number: the last minutes, or a plain bar. */
  cardStyle: "graph" | "bar";
};

const defaults = (): SystemOpts => ({ show: ["cpu", "ram", "gpu", "battery"], format: "rings", cards: [...CARDS], cardStyle: "graph" });

export const system: WidgetDef<SystemOpts> = {
  type: "system",
  nameKey: "system.name",
  descKey: "system.desc",
  category: "system",
  icon: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect x="6" y="6" width="12" height="12" rx="2.5"/><rect x="9.5" y="9.5" width="5" height="5" rx="1"/><path d="M9.5 2.5V6M14.5 2.5V6M9.5 18v3.5M14.5 18v3.5M2.5 9.5H6M2.5 14.5H6M18 9.5h3.5M18 14.5h3.5"/></svg>`,
  defaults,
  migrate: (o) => {
    const out: SystemOpts = { ...defaults(), ...o };
    // The first version had one switch per metric.
    if (!Array.isArray(o?.show)) out.show = (["cpu", "ram", "battery"] as const).filter((k) => o?.[k] ?? true);
    for (const k of ["cpu", "ram", "battery"]) delete (out as any)[k];
    return out;
  },
  View,
  Settings,
};
