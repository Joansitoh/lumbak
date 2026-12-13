import "./i18n";
import type { AiSource, WidgetDef } from "../types";
import View from "./View.svelte";
import Settings from "./Settings.svelte";
import PopSettings from "./PopSettings.svelte";
import { asSchema, fromSchema } from "../shared/schema";
import options from "./options.json";

// Keep these types in step with options.json (Rust reads it in apps/dock/src/widgets/ai.rs).

export type AiMeters = "all" | "main" | "first" | "second";
export type AiColor = "threshold" | "accent" | "provider";

/** What the card and the popover each decide on their own (nothing is shared between them). */
type Look = {
  /** Providers (of `sources`) not shown here. */
  hide: AiSource[];
  emphasis: "used" | "remaining";
  /** Providers shown the other way round from `emphasis`. */
  flip: AiSource[];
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
  /** The pace warning: the meter runs out before its reset at the current rate. */
  pace: boolean;
  /** The mark on the bar: expected usage at this point of the period. */
  mark: boolean;
};

/** This provider shows what is left (widgets/ai.rs `Look::rem`). */
export const isLeft = (l: Pick<Look, "emphasis" | "flip">, src: AiSource) => (l.emphasis === "remaining") !== l.flip.includes(src);

/** Shows `src` used or left; when every provider agrees, `emphasis` says it and `flip` empties. */
export function setLeft(l: Pick<Look, "emphasis" | "flip">, all: AiSource[], src: AiSource, left: boolean) {
  const want = new Map(all.map((s) => [s, s === src ? left : isLeft(l, s)]));
  const vals = [...want.values()];
  if (vals.every((v) => v === vals[0])) l.emphasis = vals[0] ? "remaining" : "used";
  l.flip = all.filter((s) => want.get(s) !== (l.emphasis === "remaining"));
}

export type AiOpts = Look & {
  /** One entry per provider configured, in order (duplicates allowed but pointless). */
  sources: AiSource[];
  format: "rings" | "bars" | "compact" | "minimal";
  /** The hover popover's options (opts.pop: on / off, handled by the dock). */
  hover: AiHover;
};

const { defaults, migrate: normalize } = fromSchema<AiOpts>(asSchema(options));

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
    // The card's old "main" (first two) is "all" now: the card draws up to 3 (e.g. Fable's weekly).
    if (card.meters === "main") card.meters = "all";
    const old = { emphasis: card.emphasis, bars: popBars, showReset: popReset, meters: popMeters };
    return normalize({ ...card, hover: { ...old, ...(hover && typeof hover === "object" ? hover : {}) } });
  },
  View,
  Settings,
  PopSettings,
};
