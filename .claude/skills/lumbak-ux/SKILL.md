---
name: lumbak-ux
description: UX rules for lumbak's Settings, widgets, tray icons and their texts. Load BEFORE designing or changing any setting, option, panel, widget, tray behaviour or UI text (es/en) in lumbak, and before reviewing such a change. Covers where an option belongs, how to name it, defaults, ordering, previews and Windows conventions.
---

# lumbak UX rules

lumbak replaces Windows' taskbar. Its users know Windows 11; anything that behaves or is named
differently from Windows must have a reason. Settings must read as one product designed by one
person: the user has complained that new work "loses the thread" and adds disorganised or odd
options. Before adding anything, read how the neighbouring pages and widgets already do it and
match that.

## 1. Decide if it should exist

- Prefer a good default over an option. Add an option only if real users would want both values.
- Prefer reusing Windows over copying it: if Windows already has the panel or switch (Quick
  settings, Wi-Fi list, volume mixer), open Windows' one instead of rebuilding it.
- One feature, one home. Never put the same switch in two places with two behaviours.
- Removing a feature: migrate what the user had (settings migrate on load) so nothing is lost.

## 2. Where it goes

- Widget editor (`ui/quick/sheet.slint`, shared by the bar's quick editor and Settings), **Widget**
  tab: only the bar card (what's on the bar, its click). **Panel** tab: only the hover panel.
  Never mix them.
- Tray page: everything about an icon in the notification area (shown, click, hover).
- The notification area is for **status**, not a launcher (Windows' guidelines): an icon earns
  its place by telling the user something (muted, charging, no Internet). Commands go in a
  panel, a click option or a context menu, not as extra icons.
- Put a control where the user looks for its domain: power things with the battery, sound
  things with volume, connection things with network.

## 3. Naming and texts (es first, en kept parallel)

- Name the effect the user sees, never the mechanism: "Clic en el altavoz para silenciar", not
  "Botón de silencio" when no button appears or disappears.
- Use Windows 11's own words: Configuración rápida, Ahorro de energía, Modo de energía,
  Iconos ocultos, Mezclador de volumen, Configuración de red e Internet.
- Sentence case, plain verbs, no filler, no "..." except on items that open a further step (…).
- Switches are positive states ("Mostrar X"), never double negatives.
- A hint adds information the label can't hold (a condition, a consequence) in one short
  sentence; it never repeats the label. No hint is better than a redundant one.
- Group titles are nouns; a group must not have a single row whose label repeats the title.
- Every settings row has an `icon` (ui/kit/glyphs.slint `KitGlyph`, Windows' icon font; only codes
  Segoe MDL2 Assets has too), picked by meaning: the same option, the same icon everywhere.
- Same thing, same word everywhere (bar = "barra", never "dock" in one place and "barra" in
  another; panel = "panel").
- Keys are stored data: rename texts freely, never rename setting keys without a migration.

## 4. Order and structure

- Options follow the visual order of what they control, top to bottom, left to right.
- Most used first; "Nada" and "Abrir un programa o enlace…" last in click lists; the default
  first.
- Dependent options appear only when their parent makes them meaningful (hide, don't disable,
  unless seeing it disabled teaches something).
- Every item a panel can show can also be hidden; if all are hidden, say what happens
  ("El panel no se mostrará").

## 5. Previews

- Settings previews must look exactly like the dock (same structure, sizes, spacing). If the
  dock changes, the preview changes in the same commit.
- Previews never show the user's real data in the catalog (`demo`): invented samples only
  ("Home-WiFi", "ACME", "Jane Doe"). Never copy anything from the user's screenshots.
- Live data must not make layout jump: reserve space, keep the last values until new ones
  arrive, use placeholders of the final size.

## 6. Defaults

- Out of the box it should look like a tidy Windows taskbar: minimal, quiet, nothing that
  measures or polls unless the user asked (e.g. CPU lists off by default).
- Expensive work (counters, network speed) runs only while its panel is open.

## Review checklist (run it on every change before handing back)

1. Does every new option pass section 1? Could a default replace it?
2. Is each option in the right tab/page (section 2)? Any duplicate home?
3. Read every new or changed string aloud in Spanish: does it say what happens? Windows' word?
   Same as elsewhere? Hint not redundant? English parallel?
4. Is the order the visual order, defaults first, dependent options conditional?
5. Can everything shown be hidden? What does "all hidden" do?
6. Does the preview match the dock? Demo data only?
7. Migration for anything removed or renamed?
