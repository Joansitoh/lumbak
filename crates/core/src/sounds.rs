//! Which of the PC's sounds are a window's. Windows knows a sound by the process that makes it, and that is
//! seldom the window's own: a browser plays from a process it started for that alone, and an app made of a web page
//! from one of the browser it holds.

/// How loud something is, 0 to 1, and whether it is muted.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sound {
    pub level: f32,
    pub muted: bool,
}

/// A process that runs, as Windows lists it.
#[derive(Clone, Debug)]
pub struct Process {
    pub id: u32,
    /// Who started it. It may be long gone, and its number another's.
    pub parent: u32,
    /// Its program's file name.
    pub name: String,
}

/// The browser that apps hold to show web pages in. It runs from its own file, so by the name of the program alone
/// (v1's rule) the sound of such an app (Teams, say) was nobody's.
const HELD: &str = "msedgewebview2.exe";

/// The first process of the program `id` is of: up through those that started it while they are the same program, and
/// out of a held browser to the app that holds it. No further: the shell starts everything, and a launcher its games.
pub fn root(all: &[Process], id: u32) -> u32 {
    let find = |id: u32| all.iter().find(|p| p.id == id);
    let Some(mut at) = find(id) else { return id };
    // (Numbers are used again, so who started whom may go round. Nothing real is this deep.)
    for _ in 0..16 {
        match find(at.parent) {
            Some(up) if up.id != at.id && (up.name.eq_ignore_ascii_case(&at.name) || at.name.eq_ignore_ascii_case(HELD)) => at = up,
            _ => break,
        }
    }
    at.id
}

/// What several sounds of one app are together: as loud as the loudest, and muted if all are. None: it has none.
pub fn together(all: impl IntoIterator<Item = Sound>) -> Option<Sound> {
    all.into_iter().reduce(|a, b| Sound { level: a.level.max(b.level), muted: a.muted && b.muted })
}

/// Of the keys of the apps that sound, those nobody `knows` yet, once each. (Of one app there may be several sounds, and
/// a key is the same in any case.)
pub fn news(keys: &[String], knows: impl Fn(&str) -> bool) -> Vec<String> {
    let mut new: Vec<String> = Vec::new();
    for key in keys {
        if !knows(key) && !new.iter().any(|n| n.eq_ignore_ascii_case(key)) {
            new.push(key.clone());
        }
    }
    new
}

/// What a window's card among the previews has to sound with: its app's player, and its volume.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Offers {
    pub player: bool,
    pub volume: bool,
}

/// What the Space key does to a window's sound.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Space {
    PlayPause,
    Mute,
}

/// What Space does with the pointer on a card that has `card` (None: it is on no card), and the mouse's button down on
/// one of its controls or not (`held`). None: the key isn't ours, and goes to whatever window has the keyboard.
pub fn space(card: Option<Offers>, held: bool) -> Option<Space> {
    match card? {
        _ if held => None, // (the hand is already doing something there)
        Offers { player: true, .. } => Some(Space::PlayPause),
        Offers { volume: true, .. } => Some(Space::Mute),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn processes(all: &[(u32, u32, &str)]) -> Vec<Process> {
        all.iter().map(|(id, parent, name)| Process { id: *id, parent: *parent, name: name.to_string() }).collect()
    }

    #[test]
    fn a_browsers_sound_is_its_windows() {
        let all = processes(&[(1, 0, "explorer.exe"), (10, 1, "chrome.exe"), (11, 10, "chrome.exe"), (12, 10, "Chrome.exe")]);
        // The window is of 10, the sound of 12.
        assert_eq!((root(&all, 10), root(&all, 12)), (10, 10));
        // Also when both are children of the first.
        assert_eq!(root(&all, 11), root(&all, 12));
    }

    #[test]
    fn a_held_browsers_sound_is_its_holders() {
        let all = processes(&[(1, 0, "explorer.exe"), (20, 1, "ms-teams.exe"), (21, 20, "msedgewebview2.exe"), (22, 21, "msedgewebview2.exe")]);
        assert_eq!(root(&all, 22), 20);
    }

    #[test]
    fn what_an_app_starts_is_not_the_app() {
        let all = processes(&[(1, 0, "explorer.exe"), (30, 1, "launcher.exe"), (31, 30, "game.exe"), (32, 1, "player.exe"), (33, 1, "player.exe")]);
        assert_eq!([root(&all, 31), root(&all, 32), root(&all, 33)], [31, 32, 33]);
    }

    #[test]
    fn numbers_used_again_end() {
        let all = processes(&[(40, 41, "a.exe"), (41, 40, "a.exe"), (42, 42, "a.exe")]);
        _ = root(&all, 40);
        assert_eq!([root(&all, 42), root(&all, 99)], [42, 99]);
    }

    #[test]
    fn space_is_the_players_first() {
        let on = |player, volume| space(Some(Offers { player, volume }), false);
        assert_eq!([on(true, true), on(true, false)], [Some(Space::PlayPause); 2]);
    }

    #[test]
    fn space_mutes_what_has_only_a_volume() {
        assert_eq!(space(Some(Offers { player: false, volume: true }), false), Some(Space::Mute));
    }

    #[test]
    fn space_is_not_ours_on_a_silent_card_nor_off_the_cards() {
        assert_eq!([space(Some(Offers { player: false, volume: false }), false), space(None, false)], [None; 2]);
    }

    #[test]
    fn space_is_not_ours_with_the_button_down() {
        assert_eq!(space(Some(Offers { player: true, volume: true }), true), None);
    }

    #[test]
    fn an_app_with_several_sounds_is_new_once() {
        let keys = [r"C:\a.exe", r"c:\A.exe", "", r"C:\b.exe", ""].map(String::from);
        assert_eq!(news(&keys, |key| key.ends_with("b.exe")), [r"C:\a.exe", ""]);
    }

    #[test]
    fn several_are_as_the_loudest_and_muted_if_all_are() {
        let sound = |level, muted| Sound { level, muted };
        assert_eq!(together([]), None);
        assert_eq!(together([sound(0.3, true), sound(0.8, false)]), Some(sound(0.8, false)));
        assert_eq!(together([sound(0.3, true), sound(0.2, true)]), Some(sound(0.3, true)));
    }
}
