// Widget contract. A widget TYPE (clock, AI usage, media…) is a folder in src/lib/widgets/<type>/
// exporting a WidgetDef; the user adds INSTANCES of a type, each with its own options.
// The dock draws widgets natively; `View` is Settings' live preview of one (no clicks that act on the
// system) and `Settings` edits that instance's options.
import type { Component } from "svelte";

/** Inside the bar, in its own bubble, or embedded next to the tray (where the clock goes). */
export type Place = "dock" | "bubble" | "tray";

export type WidgetInstance<O = any> = {
  id: string;
  type: string;
  place: Place;
  /** Bubble widgets with the same group share one card; empty = a card of its own. */
  group?: string;
  opts: O;
};

export type ViewProps<O = any> = {
  opts: O;
  /** Icon size of the dock in px (tiles are a bit larger). Scale the widget with it. */
  iconSize: number;
  /** Height of the bar in px: the View must fit in it (it gets the full height). */
  barHeight: number;
  /** The tray's icon size in px (its own, or the style's auto), for widgets that match it. From
   *  the page: a widget mustn't import `$lib/pages/state.svelte` (state → settings → this
   *  registry → the widget: a cycle, and Settings fails to load). */
  trayIcon?: number;
  /** Settings' "Panel" tab: render only the hover popover, open and static (pass it to
   *  `Pop` as `only`), so its options can be seen while they're changed. */
  hoverPreview?: boolean;
  /** Catalog preview ("Add widget"): never read live data (no commands, no events), show sample
   *  data instead, even where real data would be there. With `hoverPreview`, its popover's. */
  demo?: boolean;
};

export type SettingsProps<O = any> = {
  /** Deeply reactive ($state proxy): mutate it in place, it's saved automatically. */
  opts: O;
};

export type WidgetDef<O = any> = {
  type: string;
  /** i18n keys (see $lib/i18n.svelte.ts) for the catalog. */
  nameKey: string;
  descKey: string;
  /** Catalog filter. "time" | "media" | "system" | "ai" already have labels (pages/i18n.ts
   *  `widgets.cat.<category>`); a new category needs those two strings (en, es) there. */
  category: string;
  /** Inline SVG markup (24×24 viewBox, uses currentColor) for the catalog and lists. */
  icon: string;
  /** Options of a newly added instance. */
  defaults: () => O;
  /** Bring options saved by an older version up to date (missing keys etc.). */
  migrate?: (opts: any) => O;
  View: Component<ViewProps<O>>;
  Settings: Component<SettingsProps<O>>;
  /** Options of its hover popover (Settings' "Panel" tab), if it has any. Every widget also
   *  gets `opts.pop` (false: no popover), handled by the dock for all types. */
  PopSettings?: Component<SettingsProps<O>>;
  /** True when these options leave the panel with nothing to show, so the dock shows none (mirror
   *  the Rust widget's `pop` returning None). The Panel tab then says so instead of a preview. */
  popEmpty?: (opts: O) => boolean;
  /** Not a widget of its own but one of Windows' tray icons ($lib/settings `TRAY_ICONS`): its
   *  instance is that icon taken out of the tray onto the bar (only where it is: place, card,
   *  order), its options are the icon's (`traySystem.<icon>.opts`), edited on the Tray page. The
   *  gallery doesn't offer it. `Settings` is the icon's look (wherever it is), `View` draws the icon
   *  as the tray does (shared/TrayGlyph) and its panel. */
  sysIcon?: "volume" | "network" | "power" | "bluetooth" | "notifications" | "keyboard";
};

/** Where an AI provider's numbers come from. */
export type AiSource =
  | "claude_cli" // official plan meter, with the sign-in Claude Code (CLI) keeps on disk
  | "claude_local" // tokens counted from Claude Code's local session logs (no %: limits aren't public)
  | "codex_local" // rate limits the Codex CLI writes into its session logs
  | "anthropic_admin" // Anthropic API spend this month (Admin API key, secret "anthropic_admin")
  | "openai_admin" // OpenAI API spend this month (Admin API key, secret "openai_admin")
  | "cursor" // Cursor plan usage, with the sign-in the Cursor app keeps
  | "antigravity"; // Antigravity quota, with the Google sign-in Antigravity keeps

export type AiMeter = {
  /** "five_hour" | "seven_day" | "seven_day_opus" | "seven_day_sonnet" | "primary" | "secondary"
   *  | "tokens_5h" | "tokens_7d" | "cost_month" — the UI translates it (fallback: label). */
  id: string;
  label: string;
  /** 0–100 when the provider reports a limit. */
  percent: number | null;
  /** A plain amount when there's no limit (tokens, USD). */
  value: number | null;
  unit: "tokens" | "usd" | null;
  /** Unix ms when the window resets. */
  resets: number | null;
};

export type AiProvider = {
  source: AiSource;
  name: string; // "Claude", "Codex", "Anthropic API", "OpenAI API"
  meters: AiMeter[];
  /** Why there's no data (expired sign-in, no key, network…). English; the UI may show it as is. */
  error: string | null;
};

export type MediaNow = {
  title: string;
  artist: string;
  album: string;
  app: string; // e.g. "Spotify"
  source?: string; // the session's AppUserModelId (its icon stands in for a missing cover)
  playing: boolean;
  /** data: URL of the cover, or null. */
  cover: string | null;
  position: number | null; // seconds
  duration: number | null; // seconds
};

export type SystemStats = {
  cpu: number; // 0–100
  ramUsed: number; // bytes
  ramTotal: number; // bytes
  /** Battery 0–100 and charging, or null on desktops. */
  battery: number | null;
  charging: boolean;
  uptime: number; // s
  // Groups below are only read when asked for (`want`); null also when this PC can't tell.
  gpu: number | null; // 0–100, busiest engine of the main GPU (like Task Manager)
  gpuName: string | null;
  gpuMemUsed: number | null; // bytes
  gpuMemTotal: number | null;
  gpuTemp: number | null; // °C
  gpuFan: number | null; // rpm
  cpuTemp: number | null; // °C, ACPI thermal zone (often missing without a driver)
  netDown: number | null; // bytes/s
  netUp: number | null;
  disk: number | null; // % active
  diskRead: number | null; // bytes/s
  diskWrite: number | null;
  diskUsed: number | null; // bytes, the Windows drive (C:)
  diskTotal: number | null;
  /** Every fixed drive, by letter ("disk"). */
  drives: { root: string; used: number; total: number }[];
  /** Each logical processor's usage, 0–100 ("cores"; empty until Windows has two samples). */
  cores: number[];
};

export type GeoPlace = { name: string; admin: string | null; country: string; lat: number; lon: number };

export type Weather = {
  temp: number; // °C
  feels: number; // °C
  code: number; // WMO weather code
  isDay: boolean;
  high: number;
  low: number;
  /** Next hours: [unix ms, °C, WMO code]. */
  hourly: [number, number, number][];
};
