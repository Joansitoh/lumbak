import "./i18n";
import type { WidgetDef } from "../types";
import View from "./View.svelte";
import Settings from "./Settings.svelte";
import PopSettings from "./PopSettings.svelte";
import { asSchema, fromSchema } from "../shared/schema";
import options from "./options.json";

/** The panel's parts (also the tray battery icon's panel: `traySystem.power.pop.hover`). */
export type BatteryHover = {
  status: boolean;
  bar: boolean;
  time: boolean;
  power: boolean;
  saver: boolean;
  uptime: boolean;
  mode: boolean;
  apps: boolean;
  appsMax: number;
  link: boolean;
};

/** The instance's options (`opts`): keep it in step with options.json. Rust reads them in apps/dock/src/widgets/battery.rs. */
export type BatteryOpts = {
  /** Beside the glyph: the percentage, the time left (to full while charging), or nothing. */
  text: "pct" | "time" | "none";
  /** A click on the card: Windows' quick settings, its battery page, the next power mode, nothing. */
  click: "flyout" | "settings" | "mode" | "none";
  /** "status": green while charging, amber / red when low; "mono": the dock's text colour. */
  colors: "status" | "mono";
  /** Low and critical levels, %. */
  warn: number;
  crit: number;
  hover: BatteryHover;
};

const { defaults, migrate } = fromSchema<BatteryOpts>(asSchema(options));

export const battery: WidgetDef<BatteryOpts> = {
  type: "battery",
  nameKey: "battery.name",
  descKey: "battery.desc",
  category: "system",
  icon: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M3 8.5A2.5 2.5 0 0 1 5.5 6h11A2.5 2.5 0 0 1 19 8.5v7a2.5 2.5 0 0 1-2.5 2.5h-11A2.5 2.5 0 0 1 3 15.5z"/><path d="M21 10.5v3"/><path d="M11.5 8.5 9 12.5h3l-1 3.5 3-4.5h-3z"/></svg>`,
  defaults,
  migrate, // fills in what an older version left out
  View,
  Settings,
  PopSettings,
};
