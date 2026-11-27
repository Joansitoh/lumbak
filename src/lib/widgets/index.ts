// Registry of widget types. Each type lives in its own folder and is listed here once.
import type { WidgetDef, WidgetInstance } from "./types";
import { ai } from "./ai";
import { clock } from "./clock";
import { media } from "./media";
import { weather } from "./weather";
import { system } from "./system";
import { sound } from "./sound";

export const WIDGET_TYPES: WidgetDef[] = [ai, clock, media, weather, system, sound];

export const widgetDef = (type: string) => WIDGET_TYPES.find((d) => d.type === type);

export function newWidget(type: string): WidgetInstance {
  const def = widgetDef(type)!;
  return { id: `${type}-${Date.now().toString(36)}`, type, place: "bubble", opts: def.defaults() };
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

/** Swap `w` with its neighbour (-1 left, 1 right) inside its card. */
export function moveInCard(cfg: Cards, w: WidgetInstance, by: -1 | 1) {
  const card = cardOf(cfg, w);
  const other = card[card.indexOf(w) + by];
  if (!other) return;
  const [i, j] = [cfg.widgets.indexOf(w), cfg.widgets.indexOf(other)];
  [cfg.widgets[i], cfg.widgets[j]] = [other, w];
}
