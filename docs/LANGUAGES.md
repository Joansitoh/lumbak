# How to add a language

Every text is written where it is used, in English and in Spanish: `say("Language", "Idioma")`. Any other language is a file
of pairs in `lang/`, by the English line. To add French:

1. `lang/fr.txt`: copy `lang/pt-br.txt` and write each second line in French. What is missing is said in English.
2. `crates/core/src/settings.rs`: `Fr` in `Language`, and in `Language::ALL` (and its count) `(Language::Fr, "fr", 0x040C)`,
   with its number in Windows (a `LANGID`).
3. `app/src/lang.rs`, `tongue`: its name in French and in the other two, Windows' name for its dates (`fr-FR`) and its file.
4. `crates/compose/src/flag.rs`: its flag, if it isn't there. Without one it has a globe.
5. `cargo test -p lumbak translated -- --nocapture` says how much is translated and what is missing, and fails for a line
   that nobody says any more. `cargo test -p lumbak` measures that all of it fits in the settings window.

The file: an English line and under it ours; empty lines and those that start with `#` are for whoever reads it. What goes
in a hole keeps its name and may go anywhere: `{free} free of {total}`. Where one English line is two things, `All ← Todas`
is the one that is "Todas" in Spanish, and `All` by itself is the others. The names of the AI's limits are pairs in
`crates/core/src/ai/readers.rs`, and are lines of the file too. Amounts of money are as in English ($1,234.50). Say at its top whether a native speaker reviewed it.
