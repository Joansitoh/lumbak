// Small helpers shared by the widget types.
import { listen } from "@tauri-apps/api/event";
import { register, t, lang } from "$lib/i18n.svelte";

register("widget", {
  en: {
    resetsIn: "Resets in {t}",
    loading: "Loading…",
    noData: "No data yet",
    d: "{d} d {h} h",
    h: "{h} h {m} min",
    m: "{m} min",
    // A panel's list in columns (PopRows.svelte).
    rows: "Rows per column",
    "rows.hint": "More go on in another column beside them",
  },
  es: {
    resetsIn: "Se renueva en {t}",
    loading: "Cargando…",
    noData: "Aún no hay datos",
    d: "{d} d {h} h",
    h: "{h} h {m} min",
    m: "{m} min",
    rows: "Filas por columna",
    "rows.hint": "Las demás siguen en otra columna al lado",
  },
});

/** The text size of a card's main line (a percentage, a clock's time), as widgets/mod.rs
 *  `text_px`: 0.4 of the icon size, 11 to 15 px. */
export const textPx = (icon: number) => Math.min(15, Math.max(11, icon * 0.4));

/** Options for a Segmented / Select over an enum: each value's label is t("<ns>.<key>.<value>"). */
export const enumOpts = <K extends string>(ns: string, key: string, values: readonly K[]) =>
  values.map((v) => ({ value: v, label: t(`${ns}.${key}.${v}`) }));

/** Meter color by used %: accent < 60, amber < 85, red ≥ 85. */
export const pctColor = (p: number) => (p >= 85 ? "#ff5a5f" : p >= 60 ? "#f5b301" : "var(--accent, #4f9dff)");

/** "2 h 05 min" until `at` (unix ms). */
export function untilText(at: number, now = Date.now()): string {
  const m = Math.max(0, Math.round((at - now) / 60000));
  if (m >= 1440) return t("widget.d", { d: Math.floor(m / 1440), h: Math.floor((m % 1440) / 60) });
  if (m >= 60) return t("widget.h", { h: Math.floor(m / 60), m: String(m % 60).padStart(2, "0") });
  return t("widget.m", { m });
}

/** Run `start` while the page is visible (again each time it shows); the cleanup it returns runs
 *  when it hides. Returns the cleanup (use as the return of an $effect). */
export function whileVisible(start: () => (() => void) | void): () => void {
  let stop: (() => void) | undefined;
  const sync = () => {
    stop?.();
    stop = document.hidden ? undefined : (start() as (() => void) | undefined);
  };
  sync();
  document.addEventListener("visibilitychange", sync);
  return () => {
    document.removeEventListener("visibilitychange", sync);
    stop?.();
  };
}

/** Run `fn` now and every `ms` (×5 in a widget preview); returns the cleanup (use as the return of an
 *  $effect). Paused while the page is hidden, and runs again as soon as it's visible. */
export function poll(fn: () => unknown, ms: number, preview = false): () => void {
  return whileVisible(() => {
    fn();
    const id = setInterval(fn, preview ? ms * 5 : ms);
    return () => clearInterval(id);
  });
}

/** Listen to a Rust event; returns the unlisten, safe to call before `listen` has resolved. */
export function onEvent<T>(event: string, fn: (payload: T) => void): () => void {
  let dead = false;
  const off = listen<T>(event, (e) => dead || fn(e.payload));
  return () => {
    dead = true;
    off.then((f) => f(), () => {});
  };
}

/** Subscription ids for the `*_watch` commands: unique within this page. */
let ids = 0;
export const nextId = () => ++ids;

/** Locale for Intl formatting: the system's when it matches the UI language, else the UI language. */
export const locale = () => (navigator.language.toLowerCase().startsWith(lang()) ? navigator.language : lang());
