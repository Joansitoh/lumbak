import "./i18n";
import type { GeoPlace, WidgetDef } from "../types";
import View from "./View.svelte";
import Settings from "./Settings.svelte";
import PopSettings from "./PopSettings.svelte";
import { asSchema, fromSchema } from "../shared/schema";
import options from "./options.json";

// Keep these types in step with options.json (Rust reads it in apps/dock/src/widgets/weather.rs).

/** The hover popover's options (nothing here affects the card). */
export type WeatherHover = {
  units: "c" | "f";
  decimals: 0 | 1;
  /** City line. */
  city: boolean;
  /** "Updated 14:05" line at the bottom. */
  updated: boolean;
  /** The current block (big icon + temperature + lines). Off hides the next 5 too. */
  current: boolean;
  icon: boolean;
  iconStyle: "color" | "mono";
  cond: boolean;
  feels: boolean;
  hiLo: boolean;
  hourly: boolean;
  /** 1–12. */
  hours: number;
  hourIcons: boolean;
};

export type WeatherOpts = {
  place: GeoPlace | null;
  units: "c" | "f";
  decimals: 0 | 1;
  icon: boolean;
  iconStyle: "color" | "mono";
  temp: boolean;
  feels: boolean;
  /** Condition text ("Rain"). */
  text: boolean;
  hiLo: boolean;
  city: boolean;
  hover: WeatherHover;
};

const base = fromSchema<WeatherOpts>(asSchema(options));
const isObj = (v: unknown): v is Record<string, any> => typeof v === "object" && v !== null && !Array.isArray(v);

/** Old saves: format "icon" | "hl" | "temp" (card) and one shared `units` that seeds the hover's. */
function migrate(o: any): WeatherOpts {
  o = isObj(o) ? { ...o } : {};
  if (o.format && !("icon" in o)) o.icon = o.format !== "temp";
  if (o.format && !("hiLo" in o)) o.hiLo = o.format === "hl";
  delete o.format;
  const hover = isObj(o.hover) ? o.hover : {};
  const units = hover.units === "c" || hover.units === "f" ? hover.units : o.units === "f" ? "f" : "c";
  return base.migrate({ ...o, hover: { ...hover, units } });
}

export const weather: WidgetDef<WeatherOpts> = {
  type: "weather",
  nameKey: "weather.name",
  descKey: "weather.desc",
  category: "time",
  icon: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><circle cx="15.5" cy="8.5" r="3"/><path d="M15.5 3v1M21 8.5h-1M19.4 4.6l-.7.7"/><path d="M7 20h8.5a3.5 3.5 0 0 0 .5-6.97A4.8 4.8 0 0 0 7 13.6a3.2 3.2 0 0 0 0 6.4z"/></svg>`,
  defaults: base.defaults,
  migrate,
  View,
  Settings,
  PopSettings,
};
