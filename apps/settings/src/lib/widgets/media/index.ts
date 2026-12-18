import "./i18n";
import type { WidgetDef } from "../types";
import View from "./View.svelte";
import Settings from "./Settings.svelte";
import PopSettings from "./PopSettings.svelte";
import { asSchema, fromSchema } from "../shared/schema";
import options from "./options.json";

// Keep these types in step with options.json (Rust reads it in apps/dock/src/widgets/media/opts.rs).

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
  gain: number; // 0.5–2.5
  smooth: number; // 0–1
  fps: number; // 10–60 (the levels backend pushes 60 at most), how often it fetches levels and redraws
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
  /** A button beside the transport that shows the song's lyrics (LRCLIB) instead of the waves. */
  lyrics: boolean;
  lyricsHeight: number; // px
  /** The lyrics' text size (px); each letter's glow (%) and jump (px) as it's sung. */
  lyricsSize: number;
  lyricsGlow: number; // %
  lyricsJump: number; // px
  /** A button at the top right that takes the panel off the bar, to float on the desktop. */
  detach: boolean;
  viz: HoverViz;
};

const schema = fromSchema<MediaOpts>(asSchema(options));
const { defaults } = schema;

const isObj = (v: unknown): v is Record<string, any> => typeof v === "object" && v !== null && !Array.isArray(v);

/** Old shapes, as the dock reads them: rewritten to today's keys first, then normalized by the schema. */
function migrate(o: unknown): MediaOpts {
  const src: Record<string, any> = isObj(o) ? o : {};
  let pre = src;
  // Old saves: the card's buttons were only the "controls" format's ("controls" is compact now).
  if (src.format === "controls" && !(isObj(src.buttons) && typeof src.buttons.on === "boolean")) {
    pre = { ...pre, buttons: { ...(isObj(src.buttons) ? src.buttons : {}), on: true } };
  }
  // The first visualizer was a "waves" format with only a style switch.
  if (src.format === "waves") {
    pre = { ...pre, viz: { ...(isObj(src.viz) ? src.viz : {}), place: "replace", style: src.waveStyle } };
  }
  const out = schema.migrate(pre);
  // The hover used to share the card's waves (and `viz.popover`): its own copy starts from them.
  if (!(isObj(src.hover) && "viz" in src.hover)) {
    const v = out.viz;
    const popover = isObj(src.viz) && typeof src.viz.popover === "boolean" ? src.viz.popover : true;
    out.hover.viz = { ...out.hover.viz, on: v.on && popover, style: v.style, color: v.color, custom: v.custom, bands: v.bands, gain: v.gain, smooth: v.smooth, fps: v.fps };
  }
  // "Hidden" was a place too: the switch does it.
  if ((out.viz.place as string) === "none") out.viz = { ...out.viz, on: false, place: "beside" };
  delete (out as any).waveStyle;
  delete (out.viz as any).popover;
  return out;
}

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
  migrate,
  View,
  Settings,
  PopSettings,
};
