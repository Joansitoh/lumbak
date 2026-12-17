// Registry of widget types. Each type lives in its own folder and is listed here once.
//
// A broken widget must never take Settings down with it, so each type is loaded on its own
// (`loadWidgets`, before the page mounts): one that throws while loading (a bug at import time,
// an import cycle) ends up in `loadErrors` and the others load. Nothing here imports a widget
// statically, so no widget is evaluated as part of `$lib/settings` / `$lib/pages/state.svelte`.
// What a loaded widget throws while rendering is fenced by `WidgetSafe` (pages/), and options that
// fail to migrate by `parseSettings`.
import type { WidgetDef, WidgetInstance } from "./types";

/** Every type, in the gallery's order. */
const LOADERS: Record<string, () => Promise<Record<string, unknown>>> = {
  ai: () => import("./ai"),
  clock: () => import("./clock"),
  media: () => import("./media"),
  weather: () => import("./weather"),
  system: () => import("./system"),
  sound: () => import("./sound"),
  display: () => import("./display"),
  agenda: () => import("./agenda"),
  battery: () => import("./battery"),
  network: () => import("./network"),
  bluetooth: () => import("./bluetooth"),
  notifications: () => import("./notifications"),
  peripherals: () => import("./peripherals"),
  keyboard: () => import("./keyboard"),
  desktop: () => import("./desktop"),
};

/** The types that loaded (filled by `loadWidgets`). */
export const WIDGET_TYPES: WidgetDef[] = [];

/** Types that failed to load, with why. Filled before the page mounts. */
export const loadErrors: Record<string, string> = {};
/** Widgets (by id) whose options threw while migrating; they're kept as they were. */
export const optionErrors: Record<string, string> = {};

/** A widget's error for the UI: its type's, its own, or "unknown type" (from a newer lumbak). */
export const widgetError = (w: WidgetInstance): string | undefined =>
  loadErrors[w.type] ?? optionErrors[w.id] ?? (widgetDef(w.type) ? undefined : `unknown widget type "${w.type}"`);

export const errorText = (e: unknown) => (e instanceof Error ? `${e.name}: ${e.message}` : String(e));

let loading: Promise<void> | undefined;

/** Load every type, each on its own. Never rejects; call it before reading settings. */
export function loadWidgets(): Promise<void> {
  const types = Object.keys(LOADERS);
  loading ??= Promise.allSettled(
    types.map(async (type) => {
      const m = await LOADERS[type]();
      const def = Object.values(m).find((v) => !!v && typeof v === "object" && (v as WidgetDef).type === type);
      if (!def) throw new Error(`./${type} exports no widget "${type}"`);
      return def as WidgetDef;
    }),
  ).then((rs) =>
    rs.forEach((r, i) => {
      if (r.status === "fulfilled") WIDGET_TYPES.push(r.value);
      else {
        loadErrors[types[i]] = errorText(r.reason);
        console.error(`widget ${types[i]} failed to load`, r.reason);
      }
    }),
  );
  return loading;
}

export const widgetDef = (type: string) => WIDGET_TYPES.find((d) => d.type === type);

/** Without its type loaded (yet: the defaults Settings starts from) its options start empty;
 *  `parseSettings` fills them in once it is. */
export function newWidget(type: string): WidgetInstance {
  return { id: `${type}-${Date.now().toString(36)}`, type, place: "bubble", opts: widgetDef(type)?.defaults() ?? {} };
}

/* ---- Cards: bubble widgets with the same `group` share one glass card, in list order. ---- */
type Cards = { widgets: WidgetInstance[]; bubbleOrder: string[] };

export const cardKey = (w: WidgetInstance) => (w.group ? `g:${w.group}` : `w:${w.id}`);

/** The widgets sharing `w`'s card, `w` included. */
export const cardOf = (cfg: Cards, w: WidgetInstance) =>
  w.place === "bubble" ? cfg.widgets.filter((x) => x.place === "bubble" && cardKey(x) === cardKey(w)) : [w];

/** Move `w` to the end of `target`'s card (making it one if needed). The card keeps its spot. */
export function joinCard(cfg: Cards, w: WidgetInstance, target: WidgetInstance) {
  const old = cardKey(target);
  const group = (target.place === "bubble" && target.group) || `g${Date.now().toString(36)}`;
  for (const x of [target, w]) Object.assign(x, { place: "bubble", group });
  cfg.bubbleOrder = cfg.bubbleOrder.map((k) => (k === old ? cardKey(target) : k));
  cfg.widgets.splice(cfg.widgets.indexOf(w), 1);
  cfg.widgets.splice(cfg.widgets.findLastIndex((x) => x.group === group) + 1, 0, w);
}

/** Give `w` a card of its own, right after the one it leaves. */
export function leaveCard(cfg: Cards, w: WidgetInstance) {
  const old = cardKey(w);
  delete w.group;
  const order = cfg.bubbleOrder.filter((k) => k !== cardKey(w));
  const at = order.indexOf(old);
  if (at >= 0) order.splice(at + 1, 0, cardKey(w));
  cfg.bubbleOrder = order;
}

/** Every bubble on the dock ("start", "main", "tray", card keys) in the order the dock draws
 *  them: apps/dock/src/bar/dock.rs `bubble_order` (saved order; new Start first, new cards right after
 *  the main bar, the rest at the end). */
export function bubbleKeys(cfg: Cards & { splitStart: boolean; splitTray: boolean }) {
  const present = [
    "main",
    ...(cfg.splitStart ? ["start"] : []),
    ...(cfg.splitTray ? ["tray"] : []),
    ...new Set(cfg.widgets.filter((w) => w.place === "bubble").map(cardKey)),
  ];
  const out = [...new Set(cfg.bubbleOrder.filter((k) => present.includes(k)))];
  for (const k of present) {
    if (out.includes(k)) continue;
    if (k === "start") out.unshift(k);
    else if (k.startsWith("w:") || k.startsWith("g:")) out.splice(out.includes("main") ? out.indexOf("main") + 1 : out.length, 0, k);
    else out.push(k);
  }
  return out;
}

/** Swap bubble `key` with its neighbour on the dock (-1 left, 1 right); saves the whole order. */
export function moveBubble(cfg: Cards & { splitStart: boolean; splitTray: boolean }, key: string, by: -1 | 1) {
  const keys = bubbleKeys(cfg);
  const [i, j] = [keys.indexOf(key), keys.indexOf(key) + by];
  if (i < 0 || j < 0 || j >= keys.length) return;
  [keys[i], keys[j]] = [keys[j], keys[i]];
  cfg.bubbleOrder = keys;
}
