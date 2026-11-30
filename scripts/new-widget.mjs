#!/usr/bin/env node
// Scaffolds a widget type: `npm run new-widget -- <kind> ["English name"] ["Nombre en español"] [--dry-run]`.
// Copies scripts/widget-template/ into the dock (Rust + Slint) and Settings (Svelte) and registers
// it by patching the registries at their `new-widget:` anchors. All-or-nothing: every anchor is
// checked before anything is written. See docs/architecture.md, "Cómo añadir un widget".
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, relative } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const tpl = join(root, "scripts", "widget-template");
const args = process.argv.slice(2);
const dry = args.includes("--dry-run");
const [kind, enArg, esArg] = args.filter((a) => a !== "--dry-run");

const die = (msg) => {
  console.error(`new-widget: ${msg}`);
  process.exit(1);
};

if (!kind) die('usage: npm run new-widget -- <kind> ["English name"] ["Nombre en español"] [--dry-run]');
if (!/^[a-z][a-z0-9]*$/.test(kind)) die(`"${kind}" is not a valid kind: lowercase letters and digits, starting with a letter`);
// The kind is also a Rust module name and a TypeScript identifier.
const RESERVED = "as async await break case catch class const continue crate debugger default delete do dyn else enum export extends extern false finally fn for function if impl import in instanceof let loop match mod move mut new null pub ref return self static struct super switch this throw trait true try type typeof unsafe use var void where while with yield opts util shared mod";
if (RESERVED.split(" ").includes(kind)) die(`"${kind}" is a reserved word or an existing module name: pick another kind`);

const Kind = kind[0].toUpperCase() + kind.slice(1);
const en = enArg || Kind;
const es = esArg || Kind;
const p = (...parts) => join(root, ...parts);
const rel = (f) => relative(root, f).replaceAll("\\", "/");

for (const f of [p("apps/dock/src/widgets", `${kind}.rs`), p("apps/dock/src/widgets", kind), p("apps/settings/src/lib/widgets", kind)]) {
  if (existsSync(f)) die(`"${kind}" already exists (${rel(f)})`);
}

const fill = (s) => s.replaceAll("__kind__", kind).replaceAll("__Kind__", Kind).replaceAll("__en__", en).replaceAll("__es__", es);
const read = (f) => readFileSync(f, "utf8");

// ---- New files: [template, destination] ----
const sd = p("apps/settings/src/lib/widgets", kind);
const creates = [
  [join(tpl, "__kind__.rs"), p("apps/dock/src/widgets", `${kind}.rs`)],
  [join(tpl, "__kind__.slint"), p("apps/dock/ui/widgets", `${kind}.slint`)],
  ...["index.ts", "View.svelte", "Settings.svelte", "i18n.ts", "options.json"].map((n) => [join(tpl, "settings", n), join(sd, n)]),
].map(([from, to]) => ({ to, text: fill(read(from)) }));

// ---- Patches: each returns the new text of a file, or throws when its anchor is missing ----
const eolOf = (text) => (text.includes("\r\n") ? "\r\n" : "\n");
const rs = (s) => s.replaceAll("\\", "\\\\").replaceAll('"', '\\"');

/** Insert `line` right before the line whose trimmed content is `anchor`, copying the file's EOL. */
function before(text, anchor, line) {
  const eol = eolOf(text);
  const lines = text.split(/\r?\n/);
  const i = lines.findIndex((l) => l.trim() === anchor);
  if (i < 0) throw new Error(`anchor "${anchor}" not found`);
  lines.splice(i, 0, line);
  return lines.join(eol);
}

/** Replace the first line matching `re` using `fn(match)`. */
function onLine(text, re, fn, what) {
  const lines = text.split(/\r?\n/);
  const i = lines.findIndex((l) => re.test(l));
  if (i < 0) throw new Error(`${what} not found`);
  lines[i] = lines[i].replace(re, fn);
  return lines.join(eolOf(text));
}

const widgetSvgIcon = "M5 4h14a1 1 0 0 1 1 1v14a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1z";
const viewArgs = "width: root.width; height: root.height; d: root.d; fg: root.fg; accent: root.accent; icon: root.icon; top: root.top; hot: root.hot; button: root.button;";
const popArgs = "x: 13px; y: 11px; width: root.width - 26px; height: root.height - 22px; d: root.d; accent: root.accent; action(id, v) => { root.action(id, v); }";

const patches = [
  [
    "apps/dock/src/widgets/mod.rs",
    (t) => {
      t = before(t, "// new-widget: mods end", `mod ${kind};`);
      return before(t, "// new-widget: TYPES end", `    WidgetType { kind: "${kind}", en: "${rs(en)}", es: "${rs(es)}", icon: "${widgetSvgIcon}", new: ${kind}::new },`);
    },
  ],
  [
    "apps/dock/ui/widgets/mod.slint",
    (t) => {
      t = before(t, "// new-widget: imports end", `import { ${Kind}View, ${Kind}Pop } from "${kind}.slint";`);
      t = before(t, "// new-widget: views end", `    if d.kind == "${kind}": ${Kind}View { ${viewArgs} }`);
      return before(t, "// new-widget: pops end", `        if d.kind == "${kind}": ${Kind}Pop { ${popArgs} }`);
    },
  ],
  [
    "crates/core/src/settings.rs",
    (t) =>
      onLine(
        t,
        /^(\s*pub const WIDGET_TYPES\b[^=]*=\s*&?\[)([^\]]*?)(\s*\];.*)$/,
        (_, a, b, c) => `${a}${b}, "${kind}"${c}`.replace(/\[&str; (\d+)\]/, (m, n) => `[&str; ${+n + 1}]`),
        "the `pub const WIDGET_TYPES … = [ … ];` line",
      ),
  ],
  [
    "apps/settings/src/lib/widgets/index.ts",
    (t) => {
      const eol = eolOf(t);
      const lines = t.split(/\r?\n/);
      const last = lines.findLastIndex((l) => /^import \{[^}]*\} from "\.\/[^"]+";\s*$/.test(l));
      if (last < 0) throw new Error('no `import { … } from "./…";` line found');
      lines.splice(last + 1, 0, `import { ${kind} } from "./${kind}";`);
      const re = /^(export const WIDGET_TYPES: WidgetDef\[\] = \[)(.*?)(\];\s*)$/;
      const i = lines.findIndex((l) => re.test(l));
      if (i < 0) throw new Error("the `export const WIDGET_TYPES: WidgetDef[] = [ … ];` line not found");
      lines[i] = lines[i].replace(re, (_, a, b, c) => `${a}${b}, ${kind}${c}`);
      return lines.join(eol);
    },
  ],
];

// Dev fixture (optional): a ready-made instance for `npm run dock:widgets`.
const fixture = p("apps/dock/dev/widgets/settings.json");
let fixtureText = null;
if (existsSync(fixture)) {
  try {
    const j = JSON.parse(read(fixture));
    if (!Array.isArray(j.widgets)) throw new Error("no `widgets` array");
    j.widgets.push({ id: `${kind}-dev`, type: kind, place: "bubble", opts: {} });
    fixtureText = JSON.stringify(j, null, 2) + "\n";
  } catch (e) {
    die(`${rel(fixture)}: ${e.message} (nothing written)`);
  }
}

// ---- Check every anchor first, then write ----
const patched = [];
const problems = [];
for (const [file, fn] of patches) {
  try {
    patched.push({ to: p(file), text: fn(read(p(file))) });
  } catch (e) {
    problems.push(`${file}: ${e.message}`);
  }
}
if (problems.length) die(`cannot register the widget, nothing was written:\n  - ${problems.join("\n  - ")}`);
if (fixtureText !== null) patched.push({ to: fixture, text: fixtureText });

console.log(dry ? `new-widget (dry run): "${kind}" -> ${Kind}, "${en}" / "${es}"\n` : `new-widget: "${kind}" -> ${Kind}, "${en}" / "${es}"\n`);
if (!dry) {
  for (const f of creates) {
    mkdirSync(dirname(f.to), { recursive: true });
    writeFileSync(f.to, f.text);
  }
  for (const f of patched) writeFileSync(f.to, f.text);
}
console.log(`${dry ? "Would create" : "Created"}:`);
for (const f of creates) console.log(`  + ${rel(f.to)}`);
console.log(`${dry ? "Would patch" : "Patched"}:`);
for (const f of patched) console.log(`  ~ ${rel(f.to)}`);
if (fixtureText === null) console.log("  (apps/dock/dev/widgets/settings.json not found: dev fixture skipped)");
console.log(`
Next:
  1. apps/dock/src/widgets/${kind}.rs      what the card shows (options -> data)
  2. apps/dock/ui/widgets/${kind}.slint    how it is drawn
  3. apps/settings/src/lib/widgets/${kind}/  options.json (the options: read by Settings and the dock), Settings.svelte (form), View.svelte (preview), i18n.ts
  Run \`npm run dock:widgets\` to see it on the dock, and \`npm run check\` before committing.`);
