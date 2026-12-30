# How to add a language

Every text is written where it is used, in English and in Spanish: `say("Language", "Idioma")`. Any other language is a file
of pairs in `lang/`, by the English line. There are seventeen: English, Spanish, and the fifteen of `lang/`. To add Danish:

1. `lang/da.txt`: copy `lang/fr.txt` and write each second line in Danish. What is missing is said in English. The build packs every
   file there is.
2. `crates/core/src/program/settings/language.rs`: `Da` in `Language`, and in `Language::ALL` (and its count) `(Language::Da, "da", 0x0406)`,
   with its number in Windows (a `LANGID`).
3. `app/src/lang.rs`, `tongue`: its name in Danish and in the other two, and Windows' name for its dates (`da-DK`).
4. `crates/compose/src/paint/flag.rs`: its flag, if it isn't there. Without one it has a globe.
5. `cargo test -p lumbak translated -- --nocapture` says how much is translated and what is missing, and fails for a line
   that nobody says any more. `cargo test -p lumbak` with `LUMBAK_LANGUAGES=da` measures that it fits (without it, only a few languages are gone through).

The file: an English line and under it ours; empty lines and those that start with `#` are for whoever reads it. What goes
in a hole keeps its name and may go anywhere: `{free} free of {total}`. Where one English line is two things, `All ← Todas`
is the one that is "Todas" in Spanish, and `All` by itself is the others; there may be more than one such line. The names of the AI's
limits are pairs in `crates/core/src/ai/readers.rs`, and are lines of the file too. Amounts of money are as in English ($1,234.50).
Say at its top whether a native speaker reviewed it.

- Leave the examples of what to type or say to Lumbi in English: it understands English and Spanish.
- A language written from right to left (Arabic, Hebrew) needs more than a file: everything is laid out from the left.
- A line that changes in English changes in all the files. That is why a new text should be short, and say something.
