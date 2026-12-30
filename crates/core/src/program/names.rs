//! What this program is called wherever Windows keeps it: `lumbak`, as the old one (v1) was, which it takes the place of.
//! Which of their names and places are the same, and how each is told apart, is in `docs/MIGRATE.md`.
//!
//! Inside, the windows' classes, the messages and what waits its turn still say `lumbak2`: nobody sees them, and v1's own are
//! called `lumbak...`. And so does the copy that `scripts/live.ps1` keeps, in places of its own.

/// As people read it: the Start menu, Windows' list of installed apps, the dialogs.
pub const NAME: &str = "lumbak";
/// As Windows tells it apart: its entry among the installed apps, its task at log on, what lets only one run.
pub const ID: &str = "lumbak";
/// The folder under `%LOCALAPPDATA%\Programs` with the program, and the one under `%LOCALAPPDATA%` with its settings.
pub const FOLDER: &str = "lumbak";
pub const EXE: &str = "lumbak.exe";
pub const PUBLISHER: &str = "lumbak";
