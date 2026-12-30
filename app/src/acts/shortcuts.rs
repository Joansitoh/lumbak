//! The user's own keys for the tiles of the quick settings (`lumbak_core::shortcut`): Windows is asked for them, and a press on them
//! does what a press on the tile does, from any program. They are `RegisterHotKey`'s, on the main loop's thread: nothing runs, nor is
//! any key looked at, until one of them is pressed. Only the bar that is the taskbar asks for them.
use crate::bar::{Bar, Panel, Sheet, keys};
use crate::{Mind, Source, Tuned, WM_KEYBOARD, clear, dismiss, is_flat, open_quick, post, quick, start_away, tune};
use lumbak_compose::Painter;
use lumbak_core::quick::{Does, Tile};
use lumbak_core::settings::Settings;
use lumbak_core::shortcut::{self, ALT, CTRL, SHIFT, Shortcut, WIN};
use lumbak_platform::{status, typing};
use std::cell::Cell;
use std::path::Path;
use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, HOT_KEY_MODIFIERS, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, MOD_SHIFT, MOD_WIN, RegisterHotKey, UnregisterHotKey};
use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;
use windows::core::Result;

/// The first of their numbers, one for each tile: under it are those of the previews and of what is dragged.
const FIRST: usize = 16;
/// The one that is only tried.
const TRIED: i32 = 15;

thread_local! {
    /// The keys of a tile are being chosen, in the window that has the keyboard: it has every key, those of Windows' menus too.
    static CHOOSING: Cell<bool> = const { Cell::new(false) };
}

/// Whether a bar's window is to have all that is pressed in it.
pub fn choosing() -> bool {
    CHOOSING.get()
}

/// Told at each turn whether they are being chosen, also that it is over. True: it begins now.
fn choose(on: bool) -> bool {
    !CHOOSING.replace(on) && on
}

fn number(tile: Tile) -> i32 {
    (FIRST + Tile::ALL.iter().position(|(one, _)| *one == tile).unwrap_or(0)) as i32
}

/// The tile that number of a `WM_HOTKEY` is of.
pub fn tile(number: usize) -> Option<Tile> {
    number.checked_sub(FIRST).and_then(|n| Tile::ALL.get(n)).map(|(tile, _)| *tile)
}

fn ask(number: i32, keys: Shortcut) -> bool {
    let held = [(CTRL, MOD_CONTROL), (ALT, MOD_ALT), (SHIFT, MOD_SHIFT), (WIN, MOD_WIN)].into_iter().filter(|(one, _)| keys.held & one != 0).fold(MOD_NOREPEAT, |all: HOT_KEY_MODIFIERS, (_, one)| all | one);
    unsafe { RegisterHotKey(None, number, held, keys.key.into()) }.is_ok()
}

/// Those held down now, as the message being seen to has them.
fn held() -> u8 {
    let down = |key: i32| unsafe { GetKeyState(key) } < 0;
    [(CTRL, down(0x11)), (ALT, down(0x12)), (SHIFT, down(0x10)), (WIN, down(0x5B) || down(0x5C))].into_iter().filter(|(_, down)| *down).fold(0, |all, (one, _)| all | one)
}

/// What a press does depends on how that is now, and nobody follows it while the panel is shut: it is asked first.
fn waits(tile: Tile) -> bool {
    matches!(tile, Tile::Network | Tile::Bluetooth | Tile::Sound | Tile::Power | Tile::Quiet | Tile::Dark | Tile::Awake)
}

pub struct Shortcuts {
    /// This is the taskbar, and not a trial.
    real: bool,
    /// Those Windows has been asked for, and whether it gave each.
    asked: Vec<(Tile, Shortcut, bool)>,
    /// The tile whose keys were pressed; and whether what it is about is known.
    pressed: Option<(Tile, bool)>,
}

/// What a press needs of the loop.
pub struct Room<'a> {
    pub bars: &'a mut [Bar],
    pub painter: &'a Painter,
    pub mind: &'a mut Mind,
    pub opened: &'a mut Option<(HWND, HWND)>,
    pub heard: Option<status::Sound>,
    pub tuned: &'a mut Tuned,
    pub tuning: &'a mut Source,
    pub leaving: &'a mut bool,
    pub chosen: &'a Settings,
}

impl Shortcuts {
    pub fn new(real: bool) -> Self {
        Shortcuts { real, asked: Vec::new(), pressed: None }
    }

    /// Windows has them as the settings say. While others are being chosen it has none, for the user to be able to press those there are;
    /// and then all are asked for again, as those another program had may be free by now. True if a panel has something else to say.
    pub fn look(&mut self, bars: &mut [Bar], chosen: &Settings) -> bool {
        let of = bars.iter().find_map(Bar::keys_of);
        let began = choose(of.is_some());
        let wanted = if of.is_some() { Vec::new() } else { chosen.keys_live() };
        if !self.asked.iter().map(|(tile, keys, _)| (*tile, *keys)).eq(wanted.iter().copied()) {
            for (tile, ..) in self.asked.drain(..).filter(|(.., given)| *given) {
                unsafe { _ = UnregisterHotKey(None, number(tile)) };
            }
            self.asked = wanted.into_iter().map(|(tile, keys)| (tile, keys, self.real && ask(number(tile), keys))).collect();
        }
        let taken = began && of.and_then(|of| shortcut::of(&chosen.quick_keys, of)).is_some_and(|own| !self.free(own));
        if taken {
            bars.iter_mut().filter(|bar| bar.keys_of().is_some()).for_each(Bar::keys_used);
        }
        taken
    }

    /// Whether Windows would give them now.
    fn free(&self, keys: Shortcut) -> bool {
        let given = !self.real || ask(TRIED, keys);
        if given && self.real {
            unsafe { _ = UnregisterHotKey(None, TRIED) };
        }
        given
    }

    /// A key went down in that bar's window, or came up, while the keys of a tile are chosen in it.
    pub fn key(&self, (key, i): (usize, usize), chosen: &mut Settings, bars: &mut [Bar], sheet: Option<&mut Sheet>, painter: &Painter, keep: Option<&Path>) -> Result<()> {
        // (Only Ctrl and Alt together are AltGr.)
        let types = |keys: Shortcut| if keys.held & !SHIFT == CTRL | ALT { typing::with_alt_gr(keys.key, keys.held & SHIFT != 0) } else { None };
        match bars[i].keys_press(key, held(), &keys::Windows { free: &|keys| self.free(keys), types: &types }) {
            Some(keys::Asked::Back) => bars[i].quick_back(),
            Some(keys::Asked::Give(keys)) => quick::give(i, keys, chosen, bars, sheet, painter, keep)?,
            None => {}
        }
        Ok(())
    }

    /// The keys of that tile were pressed, somewhere.
    pub fn press(&mut self, tile: Tile, tuning: &mut Source) {
        self.pressed = Some((tile, !waits(tile)));
        if waits(tile) {
            tuning.changed();
        }
    }

    /// How things are has been read, with nothing newer on its way.
    pub fn read(&mut self) {
        self.pressed.iter_mut().for_each(|(_, known)| *known = true);
    }

    /// What the last press asked for, once it can be done: the same as a press on the tile.
    pub fn act(&mut self, room: Room) -> Result<()> {
        let Some((tile, _)) = self.pressed.take_if(|(_, known)| *known) else { return Ok(()) };
        let Room { bars, painter, mind, opened, heard, tuned, tuning, leaving, chosen } = room;
        if bars.is_empty() {
            return Ok(());
        }
        dismiss(bars, opened)?;
        // (It shows: it goes.)
        if let Some(i) = bars.iter().position(|bar| bar.shows_view(tile)) {
            return start_away(bars, i, opened, true);
        }
        let state = quick::state(tuned, heard.is_some());
        // (A small tile has no room for a switch besides what opens its subview: a press on it opens that.)
        let opens = state.views(tile) && !(chosen.quick_wide.contains(&tile) || is_flat(chosen)) && !Bar::small_tells(chosen);
        match state.does(tile) {
            Does::Switch(on) if !opens => {
                quick::turn(tile, on, tuned);
                if tile == Tile::Quiet {
                    mind.quieted(tuned.quiet);
                }
                tune(bars, painter, heard, tuned, *leaving)?;
                quick::tell(keys::name(tile).into(), if on { crate::say("On", "Activado") } else { crate::say("Off", "Desactivado") });
            }
            // (The passwords, free on the screen: they show where.)
            Does::View if crate::bar::vault_view::elsewhere(tile) => {}
            // (The looks of Windows have no subviews: there it is Windows' own.)
            Does::View if is_flat(chosen) => tile.page().into_iter().for_each(|page| quick::open(tile, Does::Open(page))),
            Does::Switch(_) | Does::View => {
                let mut at = POINT::default();
                unsafe { _ = GetCursorPos(&mut at) };
                let on = |bar: &Bar| (bar.screen.rect.left..bar.screen.rect.right).contains(&at.x) && (bar.screen.rect.top..bar.screen.rect.bottom).contains(&at.y);
                let i = crate::acts::hooks::of(bars, bars.iter().position(on).unwrap_or(0), lumbak_core::settings::Part::Status);
                if bars[i].opened() == Some(Panel::Quick) {
                    bars[i].quick_view(tile);
                    tune(bars, painter, heard, tuned, *leaving)?;
                } else {
                    clear(bars, i, opened)?;
                    *leaving = false;
                    bars[i].quick_view(tile);
                    open_quick(&mut bars[i], painter, mind, heard, tuned)?;
                }
                tuning.changed();
                post(WM_KEYBOARD);
            }
            does => {
                if let Some(i) = opened.and_then(|(of, _)| bars.iter().position(|bar| bar.screen.input() == of)) {
                    start_away(bars, i, opened, does == Does::Pick)?;
                }
                quick::open(tile, does);
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Else all that is typed in a bar's window would be taken for good.
    #[test]
    fn once_they_are_chosen_what_is_typed_is_text_again() {
        assert_eq!([true, true, false, false, true].map(|on| (choose(on), choosing())), [(true, true), (false, true), (false, false), (false, false), (true, true)]);
        choose(false);
    }

    #[test]
    fn each_tile_has_a_number_of_its_own_and_no_other_is_one() {
        for (one, name) in Tile::ALL {
            assert_eq!(tile(number(one) as usize), Some(one), "{name}");
        }
        // (Under them are the previews', what is dragged's and the one that is tried.)
        assert!((0..FIRST).chain([FIRST + Tile::ALL.len(), usize::MAX]).all(|number| tile(number).is_none()));
        assert!([crate::acts::cards::SPACE, TRIED].into_iter().all(|number| (number as usize) < FIRST));
    }
}