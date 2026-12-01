import "./i18n";
import type { WidgetDef } from "../types";
import View from "./View.svelte";
import Settings from "./Settings.svelte";
import PopSettings from "./PopSettings.svelte";
import { asSchema, fromSchema } from "../shared/schema";
import options from "./options.json";

/** Where meetings come from (lumbak_core::sources::agenda; several are merged). */
export type AgendaSource =
  | "outlook" // Outlook on this PC, no sign-in: classic while it runs, else the new one's offline copy
  | "ics" // calendar links (iCal): Outlook on the web "Publish", Google "Secret address"... (secret "agenda_ics")
  | "graph"; // Microsoft 365 through Graph, device-code sign-in with an app's client id (secret "agenda_graph")
export const AGENDA_SOURCES: AgendaSource[] = ["outlook", "ics", "graph"];

/** The instance's options (`opts`): keep it in step with options.json. Rust reads them in apps/dock/src/widgets/agenda.rs. */
export type AgendaOpts = {
  sources: AgendaSource[];
  /** Microsoft 365: the app registration's client id, and its tenant ("organizations", "common" or an id). */
  graphClient: string;
  graphTenant: string;
  /** Hours ahead a meeting shows as the next one. */
  ahead: number;
  /** Minutes before its start that a meeting is highlighted (and its first 5); 0: never. */
  soon: number;
  /** Nothing within `ahead`: "Free until…", the next one anyway, or hide the widget. */
  idle: "free" | "next" | "hide";
  /** Off: "Meeting" instead of the title (sharing your screen). */
  titles: boolean;
  maxTitle: number;
  /** A click joins the meeting that's on or about to start (Teams, Meet, Zoom...). */
  clickJoin: boolean;
  /** Free and declined meetings count as the next one too. */
  showFree: boolean;
  /** The card: the title over when, both on one line, or just when ("in 12 min", "Free"). */
  layout: "stacked" | "inline" | "time";
  showIcon: boolean;
  /** Calendar glyph px; 0: the tray's icon size. Text px; 0: from the bar. */
  iconSize: number;
  textSize: number;
  /** The line under a meeting on now, filling up. */
  progress: boolean;
  /** Drop leading tags in brackets: "(ACME) Review" shows "Review". */
  cleanTitles: boolean;
  hover: { tomorrow: boolean; location: boolean; past: boolean };
};

const { defaults, migrate: normalize } = fromSchema<AgendaOpts>(asSchema(options));

export const agenda: WidgetDef<AgendaOpts> = {
  type: "agenda",
  nameKey: "agenda.name",
  descKey: "agenda.desc",
  category: "time",
  icon: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M4.5 6.5h15v13h-15z M4.5 10.5h15 M8.5 4v4 M15.5 4v4"/></svg>`,
  defaults,
  migrate(o: any): AgendaOpts {
    // `alert`: an older separate "Highlight" switch; off meant never (now `soon` 0).
    const { alert, ...n } = normalize(o) as AgendaOpts & { alert?: unknown };
    return { ...n, soon: alert === false ? 0 : n.soon, sources: [...new Set(n.sources.filter((s) => AGENDA_SOURCES.includes(s)))] };
  },
  View,
  Settings,
  PopSettings,
};
