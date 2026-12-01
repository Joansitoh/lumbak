import "./i18n";
import type { WidgetDef } from "../types";
import View from "./View.svelte";
import Settings from "./Settings.svelte";
import PopSettings from "./PopSettings.svelte";
import { asSchema, fromSchema } from "../shared/schema";
import options from "./options.json";

// Keep these types in step with options.json (Rust reads it in apps/dock/src/widgets/clock.rs).

export type DateStyle = "short" | "long" | "numeric" | "dayMonth" | "dayMonthNum" | "day";

/** Options of the hover popover (`opts.hover`); nothing here touches the card. */
export type ClockHover = {
  /** Month grid. */
  calendar: boolean;
  /** Month and year above the grid. */
  title: boolean;
  weekNumbers: boolean;
  firstDay: "auto" | "mon" | "sun" | "sat";
  highlightToday: boolean;
  /** "#rrggbb" for today's marker, "" = the accent. */
  todayColor: string;
  dimWeekends: boolean;
  /** A line with the full date above everything. */
  dateLine: "none" | "short" | "long" | "numeric";
  /** A big time line. */
  time: boolean;
  hours: "auto" | "12" | "24";
  /** Seconds on the time line and the zones. */
  seconds: boolean;
  /** Extra time zones (up to 5). */
  zones: { tz: string; label: string }[];
  weekNumber: boolean;
  dayOfYear: boolean;
  /** Bar with how much of today has passed. */
  progress: boolean;
  /** Size of everything in the popover, 0.8–1.4. */
  scale: number;
};

export type ClockOpts = {
  /** The hover popover (off by default; the dock reads it for every widget type). */
  pop: boolean;
  show: "time" | "both" | "date";
  /** "auto" follows the locale. */
  hours: "auto" | "12" | "24";
  seconds: boolean;
  /** The colon blinks every second. */
  blink: boolean;
  dateStyle: DateStyle;
  /** Weekday name in the date (not with "numeric"). */
  weekday: boolean;
  /** Time + date: two lines (date below / above) or one line. */
  layout: "stack" | "stackUp" | "inline";
  /** Alignment of the two lines. */
  align: "right" | "left" | "center";
  weight: "normal" | "medium" | "bold";
  /** Size of the text, 0.8–1.5. */
  scale: number;
  /** Highlight pill on hover. */
  highlight: boolean;
  /** Click opens the Windows calendar. */
  click: boolean;
  /** IANA zone of a second clock, "" for none. */
  tz2: string;
  /** Its label; "" uses the city part of the zone. */
  tz2Label: string;
  hover: ClockHover;
};

const { defaults, migrate } = fromSchema<ClockOpts>(asSchema(options));

export const clock: WidgetDef<ClockOpts> = {
  type: "clock",
  nameKey: "clock.name",
  descKey: "clock.desc",
  category: "time",
  icon: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="8.5"/><path d="M12 7.5V12l3 2"/></svg>`,
  defaults,
  migrate,
  View,
  Settings,
  PopSettings,
  // clock.rs `pop` returns None when nothing is enabled.
  popEmpty: ({ hover: h }) =>
    h.dateLine === "none" && !h.time && !h.calendar && !h.zones.length && !h.weekNumber && !h.dayOfYear && !h.progress,
};
