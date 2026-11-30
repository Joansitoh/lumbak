import "./i18n";
import type { AiSource, WidgetDef } from "../types";
import View from "./View.svelte";
import Settings from "./Settings.svelte";
import PopSettings from "./PopSettings.svelte";

export type AiMeters = "all" | "main" | "first" | "second";
export type AiColor = "threshold" | "accent" | "provider";

/** What the card and the popover each decide on their own (nothing is shared between them). */
type Look = {
  /** Providers (of `sources`) not shown here. */
  hide: AiSource[];
  emphasis: "used" | "remaining";
  showLogo: boolean;
  showNames: boolean;
  /** The percentage text (rings / bars keep their graphic). */
  showPct: boolean;
  showReset: boolean;
  resetStyle: "relative" | "absolute";
  /** all: every meter (the card draws up to 3), main: the first two, first / second: only that one. */
  meters: AiMeters;
  color: AiColor;
  /** Used % where the colour turns amber / red (color "threshold"). */
  warnAt: number;
  critAt: number;
};

export type AiHover = Look & {
  bars: boolean;
  /** "2 min ago" (the last answer) in the header, beside the refresh button. */
  updated: boolean;
  errors: boolean;
  compact: boolean;
  width: number;
  /** The pace line: when the meter runs out at the current rate. */
  pace: boolean;
  /** The mark on the bar: expected usage at this point of the period. */
  mark: boolean;
  /** The footer that explains the mark. */
  legend: boolean;
};

export type AiOpts = Look & {
  /** One entry per provider configured, in order (duplicates allowed but pointless). */
  sources: AiSource[];
  format: "rings" | "bars" | "compact" | "minimal";
  /** The hover popover's options (opts.pop: on / off, handled by the dock). */
  hover: AiHover;
};

const look = (meters: AiMeters): Look => ({
  hide: [],
  emphasis: "used",
  showLogo: true,
  showNames: true,
  showPct: true,
  showReset: true,
  resetStyle: "relative",
  meters,
  color: "threshold",
  warnAt: 60,
  critAt: 85,
});

const defaults = (): AiOpts => ({
  ...look("all"),
  sources: ["claude_cli", "codex_local"],
  format: "rings",
  hover: { ...look("all"), bars: true, updated: true, errors: true, compact: false, width: 300, pace: true, mark: true, legend: true },
});

export const ai: WidgetDef<AiOpts> = {
  type: "ai",
  nameKey: "ai.name",
  descKey: "ai.desc",
  category: "ai",
  icon: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3.5a8.5 8.5 0 1 1-8.5 8.5"/><path d="M12 7.5a4.5 4.5 0 1 1-4.5 4.5" opacity=".6"/><path d="M4.5 4.5l2 2M3 9h2.2M9 3v2.2"/></svg>`,
  defaults,
  migrate(o: any): AiOpts {
    o ??= {};
    if (!Array.isArray(o.sources)) {
      // v1: { claude: boolean, codex: boolean, text: boolean }
      const sources: AiSource[] = [];
      if (o.claude) sources.push("claude_cli");
      if (o.codex) sources.push("codex_local");
      if ("claude" in o || "codex" in o) o = { sources, showNames: o.text ?? true };
    }
    // Before the split the popover had popBars / popReset / popMeters and followed the card's emphasis.
    const { popBars, popReset, popMeters, hover, ...card } = o;
    const d = defaults();
    d.hover = {
      ...d.hover,
      emphasis: card.emphasis ?? d.hover.emphasis,
      bars: popBars ?? d.hover.bars,
      showReset: popReset ?? d.hover.showReset,
      meters: popMeters ?? d.hover.meters,
    };
    // The card's old "main" (first two) is "all" now: the card draws up to 3 (e.g. Fable's weekly).
    if (card.meters === "main") card.meters = "all";
    return { ...d, ...card, hover: { ...d.hover, ...(hover && typeof hover === "object" ? hover : {}) } };
  },
  View,
  Settings,
  PopSettings,
};
