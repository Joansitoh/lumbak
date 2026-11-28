import "./i18n";
import type { WidgetDef } from "../types";
import View from "./View.svelte";
import Settings from "./Settings.svelte";

export type MediaOpts = {
  format: "cover" | "compact" | "controls";
  /** Audio visualizer (live spectrum of the system audio). */
  viz: Viz;
  /** px, for the title/artist text (compact and controls). */
  maxWidth: number;
  progress: boolean;
  showApp: boolean;
  idle: "hide" | "placeholder";
};

export type VizStyle = "bars" | "classic" | "wave" | "line" | "dots";

export type Viz = {
  on: boolean;
  /** In the dock: next to the song, under the title (takes the progress bar's place), instead of
   *  title and artist, behind everything, or not at all. "below"/"replace" need a text format. */
  place: "beside" | "below" | "replace" | "behind" | "none";
  /** Also in the hover card. */
  popover: boolean;
  style: VizStyle;
  color: "accent" | "cover" | "text" | "rainbow" | "custom";
  custom: string;
  bands: number;
  gain: number; // 0.5–2
  smooth: number; // 0–1
  fps: number; // 10–120, how often it fetches levels and redraws
  width: number; // px (beside / replace)
  height: number; // % of the widget height
  opacity: number; // %
};

const vizDefaults = (): Viz => ({
  on: true,
  place: "beside",
  popover: true,
  style: "wave",
  color: "accent",
  custom: "#ff5fa2",
  bands: 24,
  gain: 1,
  smooth: 0.5,
  fps: 30,
  width: 90,
  height: 70,
  opacity: 100,
});

const defaults = (): MediaOpts => ({
  format: "compact",
  maxWidth: 180,
  viz: vizDefaults(),
  progress: true,
  showApp: false,
  idle: "placeholder",
});

/** Where the waves really go: "below"/"replace" have no text to sit by in the cover format. */
export const vizPlace = (o: MediaOpts): Viz["place"] | null =>
  !o.viz.on || o.viz.place === "none"
    ? null
    : o.format === "cover" && (o.viz.place === "below" || o.viz.place === "replace")
      ? "beside"
      : o.viz.place;

export const media: WidgetDef<MediaOpts> = {
  type: "media",
  nameKey: "media.name",
  descKey: "media.desc",
  category: "media",
  icon: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M9 18V5.5l11-2V16"/><circle cx="6.5" cy="18" r="2.5"/><circle cx="17.5" cy="16" r="2.5"/></svg>`,
  defaults,
  migrate: (o) => {
    const out = { ...defaults(), ...o, viz: { ...vizDefaults(), ...o?.viz } };
    // The first visualizer was a "waves" format with only a style switch.
    if (o?.format === "waves") Object.assign(out, { format: "compact" }, { viz: { ...out.viz, place: "replace", style: o.waveStyle ?? "wave" } });
    delete (out as any).waveStyle;
    return out;
  },
  View,
  Settings,
};
