import { register } from "$lib/i18n.svelte";

// AutoSettings labels: `<kind>.<option>` (label), `<kind>.<option>.hint` (optional hint),
// `<kind>.<option>.<value>` (enum choices; the raw value when missing). `name` titles the form.
register("__kind__", {
  en: { name: "__en__", desc: "Shows a text", text: "Text" },
  es: { name: "__es__", desc: "Muestra un texto", text: "Texto" },
});
