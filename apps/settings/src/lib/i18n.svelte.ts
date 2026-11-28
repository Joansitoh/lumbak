// Tiny i18n: English and Spanish. Strings live in namespaced dictionaries; anything can add its
// own (`register("weather", { en: {...}, es: {...} })`) and read them with `t("weather.title")`.
// `t` reads reactive state, so markup using it re-renders when the language changes.

export type Lang = "en" | "es";
export type Dict = Record<string, string>;

const dicts: Record<Lang, Dict> = { en: {}, es: {} };
const current = $state<{ lang: Lang }>({ lang: detect() });

function detect(): Lang {
  return navigator.language.toLowerCase().startsWith("es") ? "es" : "en";
}

/** "auto" follows the system language. */
export function setLang(lang: Lang | "auto") {
  current.lang = lang === "auto" ? detect() : lang;
}
export const lang = () => current.lang;

/** Add strings under a namespace: register("clock", { en: { title: "Clock" }, es: { title: "Reloj" } }). */
export function register(ns: string, strings: Record<Lang, Dict>) {
  for (const l of ["en", "es"] as const) {
    for (const [k, v] of Object.entries(strings[l])) dicts[l][`${ns}.${k}`] = v;
  }
}

/** Look up "ns.key"; `{name}` placeholders are filled from `vars`. Falls back to English, then the key. */
export function t(key: string, vars?: Record<string, string | number>): string {
  const s = dicts[current.lang][key] ?? dicts.en[key] ?? key;
  return vars ? s.replace(/\{(\w+)\}/g, (_, k) => String(vars[k] ?? `{${k}}`)) : s;
}
