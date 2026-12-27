//! What an app says of itself on its button of the taskbar: how many things wait to be read, how far something has got.
//! What its windows ask for (`platform::calls` hears it) becomes what the bar draws, whatever the look.
use std::sync::Arc;

/// A small picture an app sets on its button, premultiplied.
#[derive(Clone, PartialEq, Eq)]
pub struct Picture {
    pub w: u32,
    pub h: u32,
    pub bgra: Vec<u8>,
}

/// What says that something waits. A look draws the number, or the picture; and with neither, a dot.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Badge {
    /// As it is written: "4", "99+".
    pub number: String,
    pub picture: Option<Arc<Picture>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Normal,
    /// It goes on, and nobody knows for how long.
    Unsure,
    Paused,
    Failed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Progress {
    pub kind: Kind,
    /// In hundredths. (Finer would be news a thousand times, for what can't be seen.)
    pub done: u8,
}

#[derive(Clone, Default, PartialEq, Eq)]
pub struct Calls {
    pub badge: Option<Badge>,
    pub progress: Option<Progress>,
}

/// What reached the button of one window.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Told {
    pub progress: Option<Progress>,
    /// It has a badge; and its picture, if that could be read.
    pub overlay: Option<Option<Arc<Picture>>>,
}

pub enum Change {
    /// `SetProgressValue`: 0 to [`WHOLE`].
    Value(isize),
    /// `SetProgressState`: a `TBPFLAG`.
    State(isize),
    Overlay(Option<Option<Arc<Picture>>>),
}

/// What a finished value arrives as.
pub const WHOLE: isize = 0xFFFE;

impl Told {
    /// It comes from another program: any number can come.
    pub fn hear(&mut self, change: Change) {
        match change {
            // Windows' own rule: a value makes one that had no state, or didn't know, a normal one. Paused and failed stay.
            Change::Value(v) => {
                let kind = self.progress.map(|p| p.kind).filter(|k| *k != Kind::Unsure).unwrap_or(Kind::Normal);
                self.progress = Some(Progress { kind, done: (v.clamp(0, WHOLE) * 100 / WHOLE) as u8 });
            }
            Change::State(flags) => {
                let of = |(flag, kind): (isize, Kind)| (flags & flag != 0).then_some(kind);
                let kind = [(4, Kind::Failed), (8, Kind::Paused), (2, Kind::Normal), (1, Kind::Unsure)].into_iter().find_map(of);
                let done = self.progress.map_or(0, |p| p.done);
                self.progress = kind.map(|kind| Progress { kind, done });
            }
            Change::Overlay(overlay) => self.overlay = overlay,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.progress.is_none() && self.overlay.is_none()
    }
}

/// The badge of a window: what reached us, and what Windows' own taskbar says of its button in words (the number in them, or
/// none). One that only `asks` for the user is said in words there too, and those are not a badge.
pub fn badge(overlay: Option<&Option<Arc<Picture>>>, said: Option<&str>, asks: bool) -> Option<Badge> {
    let said = said.filter(|number| overlay.is_some() || !number.is_empty() || !asks);
    (overlay.is_some() || said.is_some()).then(|| Badge { number: said.unwrap_or_default().to_string(), picture: overlay.cloned().flatten() })
}

/// An app's, from those of its windows in their order: the first badge, and the first progress.
pub fn app(windows: impl IntoIterator<Item = Calls>) -> Calls {
    windows.into_iter().fold(Calls::default(), |all, one| Calls { badge: all.badge.or(one.badge), progress: all.progress.or(one.progress) })
}

/// A folder's, from those of its apps: all their numbers together, or a dot when none has one.
pub fn folder(apps: impl IntoIterator<Item = Calls>) -> Calls {
    let (mut badges, mut progress) = (Vec::new(), None);
    for one in apps {
        badges.extend(one.badge.map(|b| b.number));
        progress = progress.or(one.progress);
    }
    let sum = badges.iter().filter_map(|n| n.trim_end_matches('+').parse::<u32>().ok()).fold(0, u32::saturating_add);
    let number = if sum == 0 { String::new() } else { written(sum, badges.iter().any(|n| n.ends_with('+'))) };
    Calls { badge: (!badges.is_empty()).then_some(Badge { number, picture: None }), progress }
}

/// As Windows writes it: past 99, "99+".
fn written(n: u32, more: bool) -> String {
    if n > 99 { "99+".into() } else { format!("{n}{}", if more { "+" } else { "" }) }
}

/// The number in what is said of a badge, in whatever language ("4 notifications", "99+ unread"). "": there is none.
pub fn number(said: &str) -> String {
    let all: Vec<char> = said.chars().collect();
    let Some(mut at) = all.iter().position(|c| digit(*c).is_some()) else { return String::new() };
    let mut n = 0u32;
    while let Some(d) = all.get(at).copied().and_then(digit) {
        n = n.saturating_mul(10).saturating_add(d);
        at += 1;
        // (A thousand written with something between: "1,234".)
        let group = all.get(at + 1..).map_or(0, |rest| rest.iter().take_while(|c| digit(**c).is_some()).count());
        if group == 3 && matches!(all.get(at), Some('.' | ',' | '\'' | '\u{2019}' | '\u{a0}' | '\u{202f}' | '\u{66c}')) {
            at += 1;
        }
    }
    if n == 0 { String::new() } else { written(n, all.get(at) == Some(&'+')) }
}

/// The figures of the scripts Windows writes numbers in: European, Arabic, Persian, Hindi, full width.
fn digit(c: char) -> Option<u32> {
    ['0', '\u{660}', '\u{6f0}', '\u{966}', '\u{ff10}'].into_iter().find_map(|zero| (c as u32).checked_sub(zero as u32).filter(|d| *d < 10))
}

/// Whether that is Windows' word for a button's progress, and not for a badge: a number with six decimals, in any language
/// ("Operation 80.997650 percent complete").
pub fn is_progress(said: &str) -> bool {
    said.split([' ', '\u{a0}', '%']).any(|word| {
        word.rsplit_once(['.', ',']).is_some_and(|(whole, part)| whole.ends_with(|c| digit(c).is_some()) && part.chars().count() == 6 && part.chars().all(|c| digit(c).is_some()))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dot(number: &str) -> Calls {
        Calls { badge: Some(Badge { number: number.into(), picture: None }), progress: None }
    }

    #[test]
    fn a_window_tells_how_far_it_is() {
        let mut told = Told::default();
        let mut hear = |change| {
            told.hear(change);
            told.progress.map(|p| (p.kind, p.done))
        };
        assert_eq!(hear(Change::Value(WHOLE / 2)), Some((Kind::Normal, 50)), "a value alone is a normal one");
        assert_eq!(hear(Change::State(8)), Some((Kind::Paused, 50)));
        assert_eq!(hear(Change::Value(WHOLE)), Some((Kind::Paused, 100)), "paused stays paused");
        assert_eq!(hear(Change::State(4)), Some((Kind::Failed, 100)));
        assert_eq!(hear(Change::State(1)), Some((Kind::Unsure, 100)));
        assert_eq!(hear(Change::Value(isize::MAX)), Some((Kind::Normal, 100)), "whatever comes");
        assert_eq!(hear(Change::Value(-5)), Some((Kind::Normal, 0)));
        assert_eq!(hear(Change::State(0x40)), None, "a state nobody knows is none");
        assert_eq!(hear(Change::State(2)), Some((Kind::Normal, 0)), "and it begins again from nothing");
        told.hear(Change::State(0));
        told.hear(Change::Overlay(Some(None)));
        assert!(!told.is_empty(), "a badge whose picture couldn't be read is a badge");
        told.hear(Change::Overlay(None));
        assert!(told.is_empty());
    }

    #[test]
    fn a_badge_is_what_reached_us_and_what_windows_says() {
        let picture = Some(Arc::new(Picture { w: 1, h: 1, bgra: vec![0; 4] }));
        assert!(badge(None, None, false).is_none());
        let both = badge(Some(&picture), Some("4"), false).unwrap();
        assert!(both.number == "4" && both.picture == picture);
        assert!(badge(None, Some("4"), true).is_some_and(|b| b.number == "4"));
        assert!(badge(None, Some(""), false) == Some(Badge::default()), "words without a number: a dot");
        assert!(badge(None, Some(""), true).is_none(), "but those of one that asks are only that it asks");
        assert!(badge(Some(&None), Some(""), true) == Some(Badge::default()));
    }

    #[test]
    fn an_app_has_the_first_of_its_windows() {
        let going = |done| Calls { badge: None, progress: Some(Progress { kind: Kind::Normal, done }) };
        let all = app([Calls::default(), going(10), dot("2"), going(20), dot("7")]);
        assert!(all.progress.unwrap().done == 10 && all.badge.unwrap().number == "2");
    }

    #[test]
    fn a_folder_has_the_numbers_together() {
        let sum = |all: &[&str]| folder(all.iter().map(|n| dot(n))).badge.map(|b| b.number);
        assert_eq!(sum(&[]), None);
        assert_eq!(sum(&["", ""]).as_deref(), Some(""), "none has a number: a dot");
        assert_eq!(sum(&["3", "", "4"]).as_deref(), Some("7"));
        assert_eq!(sum(&["9+", "4"]).as_deref(), Some("13+"));
        assert_eq!(sum(&["60", "50"]).as_deref(), Some("99+"));
        assert_eq!(sum(&["99+", "1"]).as_deref(), Some("99+"));
    }

    #[test]
    fn the_number_is_found_in_any_language() {
        for (said, is) in [
            ("4 notifications", "4"),
            ("Tienes 12 mensajes", "12"),
            ("99+ unread", "99+"),
            ("9+ new", "9+"),
            ("1,234 unread", "99+"),
            ("1.234.567 mensajes", "99+"),
            ("未読 7 件", "7"),
            ("٣ إشعارات", "3"),
            ("５件の通知", "5"),
            ("0 notifications", ""),
            ("99999999999999999999 new", "99+"),
            ("Attention requested", ""),
            ("", ""),
        ] {
            assert_eq!(number(said), is, "{said}");
        }
    }

    #[test]
    fn progress_in_words_is_no_badge() {
        assert!(is_progress("Operación 80.997650 por ciento completada") && is_progress("0,000000 %"));
        assert!(!is_progress("4 notifications") && !is_progress("1,234 unread") && !is_progress("99+"));
    }
}
