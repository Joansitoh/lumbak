// A widget's options, declared once in `options.json` and shared with the dock (Rust normalizes
// with the same rules). Key order = UI order. Normalization: bad type -> default; numbers clamp;
// unknown keys are kept here (e.g. `opts.pop`), Rust drops them.
type Base = { hidden?: boolean };
export type Field = Base &
  (
    | { type: "bool"; default: boolean }
    | { type: "string"; default: string; max?: number }
    | { type: "number"; default: number; min: number; max: number; step?: number; int?: boolean; unit?: string }
    | { type: "enum"; default: string; values: string[] }
    | { type: "list"; default: unknown[]; of?: string }
    | { type: "object"; fields: Schema }
    | { type: "any"; default: unknown }
  );
export type Schema = Record<string, Field>;

/** An imported options.json as a Schema (JSON imports type `"type"` as a plain string; the dock's
 *  test `widget_schemas_parse` checks the file itself). */
export const asSchema = (json: object): Schema => json as Schema;

const isObj = (v: unknown): v is Record<string, unknown> => typeof v === "object" && v !== null && !Array.isArray(v);
const copy = <T>(v: T): T => (v === undefined ? v : JSON.parse(JSON.stringify(v)));

function norm(f: Field, v: unknown): unknown {
  switch (f.type) {
    case "bool":
      return typeof v === "boolean" ? v : f.default;
    case "string":
      return typeof v === "string" ? (f.max != null ? Array.from(v).slice(0, f.max).join("") : v) : f.default;
    case "number": {
      if (typeof v !== "number" || !Number.isFinite(v)) return f.default;
      const n = Math.min(f.max, Math.max(f.min, v));
      return f.int ? Math.round(n) : n;
    }
    case "enum":
      return typeof v === "string" && f.values.includes(v) ? v : f.values.includes(f.default) ? f.default : f.values[0];
    case "list":
      return Array.isArray(v) ? (f.of === "string" ? v.filter((x) => typeof x === "string") : copy(v)) : copy(f.default);
    case "object":
      return schemaMigrate(f.fields, v);
    case "any":
      return v == null ? copy(f.default) : v;
  }
}

/** Fresh defaults (no shared arrays/objects between calls). */
export function schemaDefaults<O>(s: Schema): O {
  return schemaMigrate<O>(s, {});
}

/** Normalizes `o` against the schema; keys outside it are kept. */
export function schemaMigrate<O>(s: Schema, o: unknown): O {
  const src = isObj(o) ? o : {};
  const out: Record<string, unknown> = { ...src };
  for (const k in s) out[k] = norm(s[k], src[k]);
  return out as O;
}

/** defaults + migrate for a WidgetDef. */
export function fromSchema<O>(s: Schema): { defaults: () => O; migrate: (o: unknown) => O } {
  return { defaults: () => schemaDefaults<O>(s), migrate: (o) => schemaMigrate<O>(s, o) };
}
