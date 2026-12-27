//! What two of the blocks list: the user's own folders, and the last files they opened. Windows knows them
//! (`lumbak_platform::recent`): they are read off the loop each time a menu with that block opens, and what was read the time
//! before shows until then. Their names are the user's: they are painted, and go nowhere else. A trial, and a test, has made-up ones.
use super::*;
use lumbak_platform::recent;
use std::path::Path;
use std::time::{Duration, SystemTime};
use windows::core::w;

/// How many files at most.
const MOST: usize = 20;
/// The folders are tiles where so many go in a line, and rows in a narrower block; and a row says when a file was opened if it is
/// so wide.
const TILES: usize = 3;
const SAYS: f32 = 280.0;

/// A folder or a file.
#[derive(PartialEq)]
pub struct Near {
    pub name: String,
    pub path: String,
    /// What its icon is asked by.
    pub icon: String,
    when: Option<SystemTime>,
}

impl Near {
    /// How long ago it was opened, if it is a file and there is room for it.
    pub fn says(&self, wide: f32, scale: f32) -> String {
        self.when.filter(|_| wide >= SAYS * scale).map(ago).unwrap_or_default()
    }
}

/// What was read, and what is being read.
#[derive(Default)]
pub struct Known {
    lists: Vec<(Kind, Vec<Near>)>,
    waits: Vec<Kind>,
}

/// What the workers have read and nobody has taken in yet.
static READ: Mutex<Vec<(Kind, Vec<Near>)>> = Mutex::new(Vec::new());

impl Known {
    pub fn of(&self, kind: Kind) -> &[Near] {
        self.lists.iter().find(|l| l.0 == kind).map_or(&[], |l| &l.1)
    }

    /// That is what there is now; what there was, if it is other or there was nothing.
    fn put(&mut self, kind: Kind, new: Vec<Near>) -> Option<(Kind, Vec<Near>)> {
        let Some(list) = self.lists.iter_mut().find(|l| l.0 == kind) else {
            self.lists.push((kind, new));
            return Some((kind, Vec::new()));
        };
        (list.1 != new).then(|| (kind, std::mem::replace(&mut list.1, new)))
    }

    /// Take in what was read, of `only` one or of all: what there was of each that is other now.
    fn came(&mut self, only: Option<Kind>) -> Vec<(Kind, Vec<Near>)> {
        let read: Vec<_> = READ.lock().unwrap().extract_if(.., |r| only.is_none_or(|kind| r.0 == kind)).collect();
        read.into_iter().filter_map(|(kind, new)| {
            self.waits.retain(|k| *k != kind);
            self.put(kind, new)
        }).collect()
    }

    /// A block with those is on a menu that opens: they are read, off this thread, which says so with `tell`.
    pub(super) fn recall(&mut self, kind: Kind, tell: fn()) {
        if crate::only_said() {
            self.put(kind, made_up(kind));
            return;
        }
        self.came(Some(kind)); // (another block may be showing the others by now: `near_read` has its rows follow them)
        // (One that takes its time is not asked again meanwhile.)
        if self.waits.contains(&kind) {
            return;
        }
        self.waits.push(kind);
        std::thread::spawn(move || {
            let new = read(kind);
            READ.lock().unwrap().push((kind, new));
            tell();
        });
    }
}

fn read(kind: Kind) -> Vec<Near> {
    match kind {
        Kind::Places => {
            // (That of one on another PC is any folder's: its own would have to be asked there.)
            let folder = |(name, path): (&str, String)| Near { name: name.into(), icon: if recent::far(&path) { "*Folder".into() } else { path.clone() }, path, when: None };
            names().into_iter().zip(recent::folders()).filter_map(|(name, path)| Some((name, path?))).chain([this_pc()]).map(folder).collect()
        }
        _ => recent::files(MOST).into_iter().map(|file| of_file(file.path, file.when)).collect(),
    }
}

/// Those of `recent::folders`, as Windows calls them.
fn names() -> [&'static str; 6] {
    let say = crate::say::<&'static str>;
    [say("Desktop", "Escritorio"), say("Documents", "Documentos"), say("Downloads", "Descargas"), say("Pictures", "Imágenes"), say("Music", "Música"), say("Videos", "Vídeos")]
}

fn this_pc() -> (&'static str, String) {
    (crate::say("This PC", "Este equipo"), recent::THIS_PC.into())
}

/// Its icon is that of its kind: the file isn't touched for it, wherever it is.
fn of_file(path: String, when: SystemTime) -> Near {
    let file = Path::new(&path);
    let part = |of: Option<&std::ffi::OsStr>| of.unwrap_or_default().to_string_lossy().into_owned();
    Near { name: part(file.file_name()), icon: format!("*.{}", part(file.extension()).to_lowercase()), when: Some(when), path }
}

fn made_up(kind: Kind) -> Vec<Near> {
    if kind == Kind::Places {
        return names().into_iter().map(|name| (name, format!(r"C:\Made up\{name}"))).chain([this_pc()]).map(|(name, path)| Near { name: name.into(), path, icon: "*Folder".into(), when: None }).collect();
    }
    let files = [("Notes.txt", 0), ("Budget.xlsx", 5), ("Holidays.png", 42), ("A letter with quite a long name, for it to be cut.docx", 130), ("Manual.pdf", 1300), ("Song.mp3", 4000), ("Plan.md", 9000), ("Backup.zip", 20_000)];
    files.map(|(name, minutes)| of_file(format!(r"C:\Made up\{name}"), SystemTime::now() - Duration::from_secs(60 * minutes))).into()
}

/// How long ago that was; its day, from a whole one on.
fn ago(when: SystemTime) -> String {
    let past = when.elapsed().unwrap_or_default().as_secs();
    let (minutes, hours) = (past / 60, past / 3600);
    match past {
        ..60 => crate::say("just now", "ahora mismo").into(),
        60..3600 => crate::say(format!("{minutes} min ago"), format!("hace {minutes} min")),
        3600..86_400 => crate::say(format!("{hours} h ago"), format!("hace {hours} h")),
        _ => crate::lang::date(&crate::lang::local(when.duration_since(SystemTime::UNIX_EPOCH).map_or(0, |t| t.as_secs() as i64)), w!("d MMM")),
    }
}

/// Where they go in their block, under its name; and how long that is.
pub(super) fn listed(kind: Kind, room: &Room, known: &Known) -> (Vec<Place>, f32) {
    let (mut places, some, y) = (vec![room.line(Key::Block(kind), 0.0, room.label)], known.of(kind).len(), room.label);
    if kind == Kind::Places && room.columns >= TILES {
        let long = room.grid(&mut places, 0..some, y);
        for place in &mut places {
            if let Key::Pin(i) = place.key {
                place.key = Key::Near(kind, i);
            }
        }
        return (places, long);
    }
    if some == 0 && known.lists.iter().any(|l| l.0 == kind) {
        places.push(room.line(Key::NoFiles, y, room.row));
        return (places, y + room.row);
    }
    places.extend((0..some).map(|i| room.line(Key::Near(kind, i), y + room.row * i as f32, room.row)));
    (places, y + room.row * some as f32)
}

impl Bar {
    /// Those lists were read, maybe: what is no longer in them leaves, what is new comes in, and the rest goes to its place.
    pub(in crate::bar::start) fn near_read(&mut self, painter: &Painter, start: &mut Start, open: &mut Open) -> Result<()> {
        let had = start.near.came(None);
        self.near_other(painter, start, open, &had)
    }

    fn near_other(&mut self, painter: &Painter, start: &mut Start, open: &mut Open, had: &[(Kind, Vec<Near>)]) -> Result<()> {
        let Some(mut grid) = open.grid.take_if(|_| !had.is_empty()) else { return Ok(()) };
        for (kind, old) in had {
            let now = start.near.of(*kind);
            for thing in grid.pages().filter(|p| p.0 == *kind).flat_map(|p| &mut p.1.things) {
                if let Key::Near(_, i) = &mut thing.key {
                    *i = old.get(*i).and_then(|was| now.iter().position(|n| n == was)).unwrap_or(usize::MAX);
                }
            }
        }
        // (What is chosen in another block still is.)
        let chosen = grid.chosen.filter(|c| had.iter().all(|h| h.0 != c.0));
        let filled = self.fill_grid(painter, start, &mut grid, false).and_then(|_| grid.pick(chosen));
        open.grid = Some(grid);
        filled
    }

    /// For tests: those are the ones that were read.
    #[cfg(test)]
    pub(super) fn near_told(&mut self, painter: &Painter, start: &mut Start, kind: Kind, names: &[&str]) -> Result<()> {
        let new = names.iter().map(|name| of_file(format!(r"C:\Made up\{name}"), SystemTime::UNIX_EPOCH)).collect();
        let had: Vec<_> = start.near.put(kind, new).into_iter().collect();
        let Some(mut open) = self.start.take() else { return Ok(()) };
        let told = self.near_other(painter, start, &mut open, &had);
        self.start = Some(open);
        told
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROOM: Room = Room { wide: 404.0, columns: 4, cell: (101.0, 88.0), row: 44.0, label: 32.0, round: 14.0, high: 200.0 };

    fn known() -> Known {
        let mut known = Known::default();
        [Kind::Places, Kind::Files].into_iter().for_each(|kind| known.recall(kind, || {}));
        known
    }

    #[test]
    fn the_folders_are_tiles_and_in_a_narrow_block_rows() {
        let (places, long) = listed(Kind::Places, &ROOM, &known());
        assert_eq!((places.len(), places[7].key, long), (8, Key::Near(Kind::Places, 6), 32.0 + 2.0 * 88.0));
        let (places, long) = listed(Kind::Places, &Room { columns: 2, ..ROOM }, &known());
        assert_eq!((places.len(), places[7].at.y, long), (8, 32.0 + 6.0 * 44.0, 32.0 + 7.0 * 44.0));
    }

    #[test]
    fn with_no_files_a_line_says_so_once_it_is_known() {
        let mut known = Known::default();
        assert_eq!(listed(Kind::Files, &ROOM, &known).0.len(), 1);
        known.put(Kind::Files, Vec::new());
        assert_eq!(listed(Kind::Files, &ROOM, &known).0[1].key, Key::NoFiles);
    }

    #[test]
    fn when_it_was_opened_is_said_shortly() {
        let said = |secs| ago(SystemTime::now() - Duration::from_secs(secs));
        assert!(said(310).contains('5') && said(7300).contains("2 h") && !said(200_000).contains(" h"));
        // (A clock that was put back.)
        assert_eq!(ago(SystemTime::now() + Duration::from_secs(900)), said(0));
    }
}
