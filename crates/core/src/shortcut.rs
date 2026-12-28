//! The user's own keys for the quick settings' tiles: which combinations can be one, how one is written in the settings
//! (`ctrl+alt+m`), and whose each is. Windows is asked for them by the app; here is all that can be decided without it.
use crate::quick::Tile;

pub const CTRL: u8 = 1;
pub const ALT: u8 = 2;
pub const SHIFT: u8 = 4;
pub const WIN: u8 = 8;

/// In the order they are written and shown.
const MODIFIERS: [(u8, &str); 4] = [(CTRL, "ctrl"), (ALT, "alt"), (SHIFT, "shift"), (WIN, "win")];

const TAB: u16 = 0x09;
const ESC: u16 = 0x1B;
const SPACE: u16 = 0x20;
const DELETE: u16 = 0x2E;
const F4: u16 = 0x73;

/// The keys whose name is no letter, digit or F and a number, by their virtual key codes. Those of the signs are called by their place
/// (`oem_1`), for what they type is another in each layout.
const NAMED: [(u16, &str); 34] = [
    (0x08, "backspace"),
    (TAB, "tab"),
    (0x0D, "enter"),
    (0x13, "pause"),
    (ESC, "esc"),
    (SPACE, "space"),
    (0x21, "page_up"),
    (0x22, "page_down"),
    (0x23, "end"),
    (0x24, "home"),
    (0x25, "left"),
    (0x26, "up"),
    (0x27, "right"),
    (0x28, "down"),
    (0x2D, "insert"),
    (DELETE, "delete"),
    (0x6A, "num_multiply"),
    (0x6B, "num_add"),
    (0x6D, "num_subtract"),
    (0x6E, "num_decimal"),
    (0x6F, "num_divide"),
    (0xBA, "oem_1"),
    (0xBB, "oem_plus"),
    (0xBC, "oem_comma"),
    (0xBD, "oem_minus"),
    (0xBE, "oem_period"),
    (0xBF, "oem_2"),
    (0xC0, "oem_3"),
    (0xDB, "oem_4"),
    (0xDC, "oem_5"),
    (0xDD, "oem_6"),
    (0xDE, "oem_7"),
    (0xDF, "oem_8"),
    (0xE2, "oem_102"),
];

/// A key, by its virtual key code, with those that are held down for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shortcut {
    pub held: u8,
    pub key: u16,
}

/// Why a combination can't be one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum No {
    /// It has neither Ctrl, Alt nor Win: it is what one types.
    Bare,
    /// With Ctrl alone it does something in every program (copying, a word to the left).
    Common,
    /// It is Windows' own, or the bar's.
    Windows,
}

/// Which of those held down that key is, if it is one: either one of each.
pub fn holds(key: u16) -> Option<u8> {
    match key {
        0x10 | 0xA0 | 0xA1 => Some(SHIFT),
        0x11 | 0xA2 | 0xA3 => Some(CTRL),
        0x12 | 0xA4 | 0xA5 => Some(ALT),
        0x5B | 0x5C => Some(WIN),
        _ => None,
    }
}

fn is_f(key: u16) -> bool {
    (0x70..=0x87).contains(&key)
}

fn is_digit(key: u16) -> bool {
    (0x30..=0x39).contains(&key)
}

fn is_letter(key: u16) -> bool {
    (0x41..=0x5A).contains(&key)
}

/// What goes about a text, or changes it.
fn edits(key: u16) -> bool {
    matches!(key, 0x08 | TAB | 0x0D | SPACE..=0x28 | 0x2D | DELETE)
}

/// How a key is written; none for one that can't be in a combination (the locks, the mouse's, the media's).
fn name(key: u16) -> Option<String> {
    match key {
        _ if is_letter(key) || is_digit(key) => Some(char::from(key as u8).to_ascii_lowercase().to_string()),
        _ if is_f(key) => Some(format!("f{}", key - 0x6F)),
        0x60..=0x69 => Some(format!("num_{}", key - 0x60)),
        _ => NAMED.iter().find(|(k, _)| *k == key).map(|(_, name)| name.to_string()),
    }
}

/// The key of that name.
fn key(what: &str) -> Option<u16> {
    (0x08..=0xE2).find(|key| name(*key).as_deref() == Some(what))
}

impl Shortcut {
    /// None, if that key can't be in one.
    pub fn new(held: u8, key: u16) -> Option<Self> {
        name(key).map(|_| Shortcut { held: held & (CTRL | ALT | SHIFT | WIN), key })
    }

    /// What the settings say, if it makes sense and [can be one](Shortcut::allowed).
    pub fn read(text: &str) -> Option<Self> {
        let text = text.trim().to_ascii_lowercase();
        let (mut held, mut parts) = (0, text.split('+').map(str::trim));
        let last = parts.next_back()?;
        for part in parts {
            held |= MODIFIERS.iter().find(|(_, name)| *name == part)?.0;
        }
        Shortcut::new(held, key(last)?).filter(|one| one.allowed().is_ok())
    }

    /// As it is written in the settings.
    pub fn line(self) -> String {
        let held = MODIFIERS.iter().filter(|(one, _)| self.held & one != 0).map(|(_, name)| *name);
        held.map(str::to_string).chain(name(self.key)).collect::<Vec<_>>().join("+")
    }

    pub fn allowed(self) -> Result<(), No> {
        let (key, held) = (self.key, self.held);
        let has = |one: u8| held & one != 0;
        let windows = match key {
            // (The switcher's, the task manager's and Start's, whatever else is held.)
            TAB => has(ALT) || has(WIN),
            ESC => true,
            SPACE => held == ALT || has(WIN),
            F4 => held == ALT,
            DELETE => has(CTRL) && has(ALT),
            // (The bar's buttons, the notifications and the quick settings; and locking the PC.)
            _ if is_digit(key) => has(WIN),
            0x41 | 0x4C | 0x4E => held == WIN,
            _ => false,
        };
        if windows {
            return Err(No::Windows);
        }
        if is_f(key) {
            return Ok(());
        }
        match held & !SHIFT {
            0 => Err(No::Bare),
            // (With Shift too a letter is free, and a word is chosen.)
            CTRL if edits(key) || is_letter(key) && !has(SHIFT) => Err(No::Common),
            _ => Ok(()),
        }
    }
}

/// The tiles' own, as the settings' lines say (`mail ctrl+alt+m`): each tile once, and each combination.
pub fn read(lines: &[String]) -> Vec<(Tile, Shortcut)> {
    let mut all: Vec<(Tile, Shortcut)> = Vec::new();
    for line in lines {
        let Some((what, keys)) = line.trim().split_once(char::is_whitespace) else { continue };
        let tile = Tile::ALL.iter().find(|(_, name)| *name == what).map(|(tile, _)| *tile);
        if let Some(one) = tile.zip(Shortcut::read(keys))
            && !all.iter().any(|(tile, keys)| *tile == one.0 || *keys == one.1)
        {
            all.push(one);
        }
    }
    all
}

pub fn lines(all: &[(Tile, Shortcut)]) -> Vec<String> {
    all.iter().filter_map(|(tile, keys)| Tile::ALL.iter().find(|(one, _)| one == tile).map(|(_, name)| format!("{name} {}", keys.line()))).collect()
}

/// That tile's own, if it has one.
pub fn of(all: &[(Tile, Shortcut)], tile: Tile) -> Option<Shortcut> {
    all.iter().find(|(one, _)| *one == tile).map(|(_, keys)| *keys)
}

/// That is the tile's own from now on, or it has none. Whose it was, if it was another's: that one is left without.
pub fn give(all: &mut Vec<(Tile, Shortcut)>, tile: Tile, keys: Option<Shortcut>) -> Option<Tile> {
    let was = all.iter().find(|(one, own)| *one != tile && Some(*own) == keys).map(|(one, _)| *one);
    all.retain(|(one, _)| *one != tile && Some(*one) != was);
    all.extend(keys.map(|keys| (tile, keys)));
    was
}

#[cfg(test)]
mod tests {
    use super::*;

    const M: u16 = 0x4D;

    #[test]
    fn what_is_written_is_read_again() {
        for held in 0..16 {
            for key in 0..=0x1FF {
                let Some(one) = Shortcut::new(held, key) else { continue };
                assert_eq!(Shortcut::read(&one.line()), one.allowed().is_ok().then_some(one), "{}", one.line());
            }
        }
        assert_eq!(Shortcut { held: CTRL | ALT, key: M }.line(), "ctrl+alt+m");
        assert_eq!(Shortcut::read(" Alt + CTRL+M "), Some(Shortcut { held: CTRL | ALT, key: M }));
    }

    #[test]
    fn each_key_has_a_name_of_its_own() {
        let names: Vec<String> = (0..=0x1FF).filter_map(name).collect();
        assert!(names.iter().enumerate().all(|(n, one)| !names[..n].contains(one) && !one.contains(['+', ' '])));
    }

    #[test]
    fn garbage_is_no_shortcut() {
        for text in ["", "+", "++", "m", "ctrl", "ctrl+", "ctrl+alt", "ctrl+alt+", "+m", "ctrl++m", "ctrl+alt+ñ", "ctrl+alt+f25", "ctrl+alt+f0", "hyper+m", "ctrl+m+alt", "ctrl alt m", "\u{0}", "f", "num_", "num_10"] {
            assert_eq!(Shortcut::read(text), None, "{text:?}");
        }
    }

    #[test]
    fn it_needs_something_held_unless_it_is_an_f() {
        let of = |held, key| Shortcut { held, key }.allowed();
        assert_eq!([of(0, M), of(SHIFT, M)], [Err(No::Bare); 2]);
        assert_eq!([of(CTRL | ALT, M), of(ALT, M), of(WIN | ALT, M), of(CTRL | SHIFT, M), of(0, 0x77), of(SHIFT, 0x77), of(0, 0x87)], [Ok(()); 7]);
    }

    #[test]
    fn what_every_program_has_with_ctrl_stays_theirs() {
        let of = |held, key| Shortcut { held, key }.allowed();
        assert!((0x41..=0x5A).all(|letter| of(CTRL, letter) == Err(No::Common)));
        assert_eq!([of(CTRL, 0x25), of(CTRL | SHIFT, 0x25), of(CTRL, TAB), of(CTRL, SPACE), of(CTRL, DELETE)], [Err(No::Common); 5]);
        assert_eq!([of(CTRL | ALT, 0x25), of(CTRL, 0x77)], [Ok(()); 2]);
    }

    #[test]
    fn windows_own_and_the_bars_are_refused() {
        let texts = [(WIN, 0x31), (WIN | SHIFT, 0x30), (WIN, 0x4E), (WIN, 0x41), (WIN, 0x4C), (ALT, TAB), (ALT | SHIFT, TAB), (WIN, TAB), (ALT, F4), (CTRL | ALT, DELETE), (ALT, ESC), (CTRL, ESC), (CTRL | SHIFT, ESC), (ALT, SPACE)];
        for (held, key) in texts {
            assert_eq!(Shortcut { held, key }.allowed(), Err(No::Windows), "{held} {key:#x}");
        }
        assert!(Shortcut { held: CTRL | WIN, key: 0x4E }.allowed().is_ok());
    }

    #[test]
    fn those_held_are_no_key_of_their_own() {
        assert!((0x10..=0x12).chain(0xA0..=0xA5).chain(0x5B..=0x5C).all(|key| holds(key).is_some() && Shortcut::new(CTRL, key).is_none()));
        assert!(holds(M).is_none() && Shortcut::new(CTRL, 0x14).is_none() && Shortcut::new(CTRL, 0xB3).is_none());
    }

    #[test]
    fn a_tile_has_one_and_one_is_a_single_tiles() {
        let of = |text: &[&str]| lines(&read(&text.iter().map(|line| line.to_string()).collect::<Vec<_>>()));
        assert_eq!(of(&["mail ctrl+alt+m", "dark f9", "mail f10", "notes CTRL+ALT+M", "theme f8", "nothing f7", "notes", "", "notes win+1"]), ["mail ctrl+alt+m", "dark f9"]);
    }

    #[test]
    fn one_that_is_taken_leaves_the_other_without() {
        let (m, f9) = (Shortcut { held: CTRL | ALT, key: M }, Shortcut { held: 0, key: 0x78 });
        let mut all = vec![(Tile::Mail, m), (Tile::Dark, f9)];
        assert_eq!(give(&mut all, Tile::Dark, Some(m)), Some(Tile::Mail));
        assert_eq!(all, [(Tile::Dark, m)]);
        assert_eq!(give(&mut all, Tile::Dark, Some(m)), None);
        assert_eq!((of(&all, Tile::Dark), of(&all, Tile::Mail)), (Some(m), None));
        assert_eq!((give(&mut all, Tile::Dark, None), all.len()), (None, 0));
    }
}
