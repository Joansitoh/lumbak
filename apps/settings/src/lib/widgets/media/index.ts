import "./i18n";
import type { WidgetDef } from "../types";
import View from "./View.svelte";
import Settings from "./Settings.svelte";
import PopSettings from "./PopSettings.svelte";

export type Buttons = { prev: boolean; play: boolean; next: boolean };

/** Card (the view in the dock) options are top-level; everything of the hover card is in `hover`.
 *  Nothing here affects both: the hover has its own copy of whatever it shares (cover, viz…). */
export type MediaOpts = {
  format: "cover" | "compact";
  /** Audio visualizer of the card (live spectrum of the system audio). */
  viz: Viz;
  /** px, for the title/artist text (compact). */
  maxWidth: number;
  progress: boolean;
  showApp: boolean;
  idle: "hide" | "placeholder";
  showTitle: boolean;
  showArtist: boolean;
  showCover: boolean;
  /** % of the cover's size (50 = circle); null = automatic (circle in Cover, rounded otherwise). */
  coverRadius: number | null;
  /** Long text: "…" or scrolls while the pointer is over the card. */
  textOverflow: "ellipsis" | "scroll";
  /** Transport buttons of the card: `on` is the master switch, shown in every format. */
  buttons: Buttons & { on: boolean };
  /** What a click on the card does (outside the buttons). */
  click: "none" | "playpause" | "next" | "previous";
  hover: HoverOpts;
};

export type VizStyle = "bars" | "classic" | "wave" | "line" | "dots";
export type VizColor = "accent" | "cover" | "text" | "rainbow" | "custom";

export type Viz = {
  on: boolean;
  /** In the dock: next to the song, under the title (takes the progress bar's place), instead of
   *  title and artist, or behind everything (off: `on`). "below"/"replace" need a text format. */
  place: "beside" | "below" | "replace" | "behind";
  style: VizStyle;
  color: VizColor;
  custom: string;
  bands: number;
  gain: number; // 0.5–2
  smooth: number; // 0–1
  fps: number; // 10–120, how often it fetches levels and redraws
  width: number; // px (beside / replace)
  height: number; // % of the widget height
  opacity: number; // %
};

/** The hover card's own visualizer: same knobs, its own values. */
export type HoverViz = {
  on: boolean;
  /** Under the cover and text, under the buttons, or behind the whole card. */
  place: "middle" | "bottom" | "behind";
  style: VizStyle;
  color: VizColor;
  custom: string;
  bands: number;
  gain: number;
  smooth: number;
  fps: number;
  height: number; // px
  opacity: number; // %
};

export type HoverOpts = {
  /** Cover beside the text, or big on top with the text under it. */
  layout: "row" | "stack";
  width: number; // px
  cover: boolean;
  coverSize: number; // px
  coverRadius: number; // px
  title: boolean;
  titleLines: number; // 1–3
  artist: boolean;
  album: boolean;
  app: boolean;
  progress: boolean;
  /** Elapsed / total time beside the progress bar. */
  time: boolean;
  buttons: Buttons;
  btnSize: number; // px
  /** Blurred cover colours as the card's background. */
  backdrop: boolean;
  backdropOpacity: number; // %
  viz: HoverViz;
};

const vizDefaults = (): Viz => ({
  on: true,
  place: "beside",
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

const hoverVizDefaults = (): HoverViz => ({
  on: true,
  place: "middle",
  style: "wave",
  color: "accent",
  custom: "#ff5fa2",
  bands: 24,
  gain: 1,
  smooth: 0.5,
  fps: 30,
  height: 28,
  opacity: 85,
});

const buttonsDefaults = (): Buttons => ({ prev: true, play: true, next: true });

const hoverDefaults = (): HoverOpts => ({
  layout: "row",
  width: 276,
  cover: true,
  coverSize: 72,
  coverRadius: 10,
  title: true,
  titleLines: 2,
  artist: true,
  album: true,
  app: true,
  progress: true,
  time: true,
  buttons: buttonsDefaults(),
  btnSize: 20,
  backdrop: true,
  backdropOpacity: 35,
  viz: hoverVizDefaults(),
});

const defaults = (): MediaOpts => ({
  format: "compact",
  maxWidth: 180,
  viz: vizDefaults(),
  progress: true,
  showApp: false,
  idle: "placeholder",
  showTitle: true,
  showArtist: true,
  showCover: true,
  coverRadius: null,
  textOverflow: "ellipsis",
  buttons: { on: false, ...buttonsDefaults() },
  click: "none",
  hover: hoverDefaults(),
});

/** The card shows only the cover (no text lines): the Cover layout, with its progress ring. */
export const coverLike = (o: MediaOpts) => o.format === "cover" || (!o.showTitle && !o.showArtist && !o.showApp);

/** Where the waves really go: "below"/"replace" have no text to sit by in the cover layout. */
export const vizPlace = (o: MediaOpts): Viz["place"] | null =>
  !o.viz.on
    ? null
    : coverLike(o) && (o.viz.place === "below" || o.viz.place === "replace")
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
    const d = defaults();
    const hv = o?.hover;
    const out = {
      ...d,
      ...o,
      viz: { ...d.viz, ...o?.viz },
      // Old saves: the card's buttons were only the "controls" format's.
      buttons: { ...d.buttons, on: o?.format === "controls", ...o?.buttons },
    } as MediaOpts;
    // "controls" is compact now: the buttons switch above does it in every format.
    if (o?.format === "controls") out.format = "compact";
    // The first visualizer was a "waves" format with only a style switch.
    if (o?.format === "waves") Object.assign(out, { format: "compact" }, { viz: { ...out.viz, place: "replace", style: o.waveStyle ?? "wave" } });
    // The hover used to share the card's waves (and `viz.popover`): its own copy starts from them.
    const v = out.viz;
    const legacy = hv?.viz
      ? {}
      : { on: v.on && (o?.viz?.popover ?? true), style: v.style, color: v.color, custom: v.custom, bands: v.bands, gain: v.gain, smooth: v.smooth, fps: v.fps };
    out.hover = {
      ...d.hover,
      ...hv,
      buttons: { ...d.hover.buttons, ...hv?.buttons },
      viz: { ...d.hover.viz, ...legacy, ...hv?.viz },
    };
    // "Hidden" was a place too: the switch does it.
    if ((out.viz.place as string) === "none") out.viz = { ...out.viz, on: false, place: "beside" };
    delete (out as any).waveStyle;
    delete (out.viz as any).popover;
    return out;
  },
  View,
  Settings,
  PopSettings,
};
