import "./i18n";
import type { GeoPlace, WidgetDef } from "../types";
import View from "./View.svelte";
import Settings from "./Settings.svelte";

export type WeatherOpts = {
  place: GeoPlace | null;
  units: "c" | "f";
  format: "icon" | "hl" | "temp";
};

const defaults = (): WeatherOpts => ({ place: null, units: "c", format: "icon" });

export const weather: WidgetDef<WeatherOpts> = {
  type: "weather",
  nameKey: "weather.name",
  descKey: "weather.desc",
  category: "time",
  icon: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><circle cx="15.5" cy="8.5" r="3"/><path d="M15.5 3v1M21 8.5h-1M19.4 4.6l-.7.7"/><path d="M7 20h8.5a3.5 3.5 0 0 0 .5-6.97A4.8 4.8 0 0 0 7 13.6a3.2 3.2 0 0 0 0 6.4z"/></svg>`,
  defaults,
  migrate: (o) => ({ ...defaults(), ...o }),
  View,
  Settings,
};
