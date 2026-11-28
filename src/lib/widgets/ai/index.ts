import "./i18n";
import type { AiSource, WidgetDef } from "../types";
import View from "./View.svelte";
import Settings from "./Settings.svelte";
import PopSettings from "./PopSettings.svelte";

export type AiOpts = {
  /** One entry per provider shown, in order (duplicates allowed but pointless). */
  sources: AiSource[];
  format: "rings" | "bars" | "compact" | "minimal";
  emphasis: "used" | "remaining";
  showNames: boolean;
  showReset: boolean;
  /** Popover: bars under each meter, the reset line, all meters or the first two per provider. */
  popBars: boolean;
  popReset: boolean;
  popMeters: "all" | "main";
};

const defaults = (): AiOpts => ({
  sources: ["claude_cli", "codex_local"],
  format: "rings",
  emphasis: "used",
  showNames: true,
  showReset: true,
  popBars: true,
  popReset: true,
  popMeters: "all",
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
    return { ...defaults(), ...o };
  },
  View,
  Settings,
  PopSettings,
};
