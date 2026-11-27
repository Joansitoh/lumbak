// Registry of widget types. Each type lives in its own folder and is listed here once.
import type { WidgetDef, WidgetInstance } from "./types";
import { ai } from "./ai";
import { clock } from "./clock";
import { media } from "./media";
import { weather } from "./weather";
import { system } from "./system";

export const WIDGET_TYPES: WidgetDef[] = [ai, clock, media, weather, system];

export const widgetDef = (type: string) => WIDGET_TYPES.find((d) => d.type === type);

export function newWidget(type: string): WidgetInstance {
  const def = widgetDef(type)!;
  return { id: `${type}-${Date.now().toString(36)}`, type, place: "bubble", opts: def.defaults() };
}
