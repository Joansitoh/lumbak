import "./i18n";
import type { WidgetDef } from "../types";
import View from "./View.svelte";
import Settings from "./Settings.svelte";

export type ClockOpts = {
  show: "time" | "both" | "date";
  /** "auto" follows the locale. */
  hours: "auto" | "12" | "24";
  seconds: boolean;
  dateStyle: "short" | "long" | "numeric";
  /** IANA zone of a second clock, "" for none. */
  tz2: string;
  /** Its label; "" uses the city part of the zone. */
  tz2Label: string;
};

const defaults = (): ClockOpts => ({
  show: "both",
  hours: "auto",
  seconds: false,
  dateStyle: "short",
  tz2: "",
  tz2Label: "",
});

export const clock: WidgetDef<ClockOpts> = {
  type: "clock",
  nameKey: "clock.name",
  descKey: "clock.desc",
  category: "time",
  icon: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="8.5"/><path d="M12 7.5V12l3 2"/></svg>`,
  defaults,
  migrate: (o) => ({ ...defaults(), ...o }),
  View,
  Settings,
};
