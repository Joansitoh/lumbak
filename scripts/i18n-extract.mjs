// Lists every English text in the dock's sources with its Spanish one, for translators:
// node scripts/i18n-extract.mjs > strings.json   ({"English": "Español", ...})
// The texts are Kit.t("en", "es") in Slint, t("en", "es") and `if es { "es" } else { "en" }` in Rust;
// a new language is apps/dock/lang/<code>.json with the same keys (lang.rs).
import fs from 'node:fs';
import path from 'node:path';

const root = path.join(path.dirname(new URL(import.meta.url).pathname.replace(/^\/([A-Za-z]:)/, '$1')), '..', 'apps', 'dock');
const S = String.raw`"((?:[^"\\]|\\.)*)"`;
const pats = [
  new RegExp(String.raw`\bt\(\s*${S}\s*,\s*${S}\s*\)`, 'g'), // en, es
  new RegExp(String.raw`\bif\s+es\s*\{\s*${S}\s*\}\s*else\s*\{\s*${S}\s*\}`, 'g'), // es, en
  new RegExp(String.raw`\b((?:[a-z]+[-_])?)en:\s*${S},\s*\1es:\s*${S}`, 'g'), // en: "", es: "" (struct fields)
];
const out = {};
const walk = (d) => fs.readdirSync(d, { withFileTypes: true }).flatMap((e) => (e.isDirectory() ? walk(path.join(d, e.name)) : [path.join(d, e.name)]));
for (const f of walk(root).filter((f) => /\.(rs|slint)$/.test(f))) {
  const src = fs.readFileSync(f, 'utf8');
  pats.forEach((re, i) => {
    for (const m of src.matchAll(re)) {
      const [en, es] = i === 0 ? [m[1], m[2]] : i === 1 ? [m[2], m[1]] : [m[2], m[3]];
      if (en.includes('\\{')) continue; // a Slint interpolation: no fixed key
      out[JSON.parse(`"${en}"`)] = JSON.parse(`"${es}"`);
    }
  });
  // clicks-en: ["", ...], clicks-es: ["", ...] (lists, paired item by item)
  for (const m of src.matchAll(/\b([a-z]+-)en:\s*(\["[^\]]*\]),\s*\1es:\s*(\["[^\]]*\])/g)) {
    const [en, es] = [JSON.parse(m[2]), JSON.parse(m[3])];
    en.forEach((e, i) => (out[e] = es[i]));
  }
}
process.stdout.write(JSON.stringify(out, null, 1) + '\n');
