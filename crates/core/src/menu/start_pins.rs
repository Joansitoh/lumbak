//! The list of what is pinned to Windows 11's own Start, as Windows writes it out: the `pinnedList` of "Customize the Start
//! layout" in Microsoft's documentation.
use crate::json::Json;

/// No Start has so many, nor is any name of an app so long: what is past that was not written by Windows.
const MOST: usize = 500;
const LONG: usize = 1024;

/// Something pinned there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Pin {
    /// An app by its id (its AppUserModelID).
    App(String),
    /// A shortcut's file, which may begin with a variable: `%APPDATA%\...`.
    Link(String),
}

/// The pins of that list, in its order. None: it isn't one.
// ponytail: a site pinned from Edge (`secondaryTile`) is left out: it is started with arguments, which a pin of lumbak's
// doesn't have.
pub fn listed(text: &str) -> Option<Vec<Pin>> {
    let list = Json::of(text)?.get("pinnedList")?;
    let pins = list.items().take(MOST).filter_map(|pin| pin.entries().find_map(|(kind, what)| {
        let what = what.text().filter(|w| !w.is_empty() && w.len() <= LONG && !w.contains(char::is_control))?;
        // (Its documentation writes them in two ways.)
        match &*kind.to_ascii_lowercase() {
            "packagedappid" | "desktopappid" => Some(Pin::App(what)),
            "desktopapplink" => Some(Pin::Link(what)),
            _ => None,
        }
    }));
    Some(pins.collect())
}

/// The item lists in what Windows keeps of its taskbar's pins (`Taskband\Favorites`, whose form nobody documents): before each, a zero and
/// how long it is, and an 0xFF after the last. None: it isn't that, so it isn't known what else it may be.
///
/// Each one given is whole: its items are inside it, one after the other, up to the empty one that ends it.
pub fn on_taskbar(kept: &[u8]) -> Option<Vec<&[u8]>> {
    let (mut rest, mut lists) = (kept, Vec::new());
    loop {
        match rest {
            [0xFF, ..] => return Some(lists),
            [0, a, b, c, d, more @ ..] if lists.len() < MOST => {
                let (list, after) = more.split_at_checked(u32::from_le_bytes([*a, *b, *c, *d]) as usize)?;
                lists.push(whole(list).then_some(list)?);
                rest = after;
            }
            _ => return None,
        }
    }
}

/// Whether that is a list of items, and only that.
fn whole(mut list: &[u8]) -> bool {
    loop {
        match list {
            [0, 0] => return true,
            [a, b, ..] => {
                let long = usize::from(u16::from_le_bytes([*a, *b]));
                match list.get(long..) {
                    Some(rest) if long > 2 => list = rest,
                    _ => return false,
                }
            }
            _ => return false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_taskbars_are_told_apart() {
        let kept = |lists: &[&[u8]]| lists.iter().flat_map(|l| [&[0][..], &(l.len() as u32).to_le_bytes(), l].concat()).chain([0xFF]).collect::<Vec<u8>>();
        let (one, two): (&[u8], &[u8]) = (&[4, 0, 7, 7, 3, 0, 9, 0, 0], &[5, 0, 1, 2, 3, 0, 0]);
        assert_eq!(on_taskbar(&kept(&[one, two])), Some(vec![one, two]));
        assert_eq!(on_taskbar(&[0xFF]), Some(vec![]));
        // Cut short anywhere, or with an item that says it is longer than what there is, or that never ends.
        let all = kept(&[one, two]);
        assert!((0..all.len()).all(|n| on_taskbar(&all[..n]).is_none()));
        for bad in [&[9, 0, 7, 0, 0][..], &[0, 0, 0, 0], &[2, 0, 0, 0], &[1, 0, 0, 0], &[4, 0, 7, 7], &[0], &[]] {
            assert_eq!(on_taskbar(&kept(&[bad])), None, "{bad:?}");
        }
        assert_eq!(on_taskbar(&[0, 0xFF, 0xFF, 0xFF, 0xFF, 1]), None);
        assert_eq!(on_taskbar(&kept(&vec![two; MOST + 1])), None);
    }

    #[test]
    fn each_kind_of_pin_is_read_and_the_rest_left_out() {
        let text = r#"{"applyOnce":true,"pinnedList":[{"packagedAppId":"Acme.Notes_abc123xyz!App"},{"desktopAppLink":"%APPDATA%\\Start\\Acme.lnk"},
            {"secondaryTile":{"tileId":"t","packagedAppId":"Acme.Web_abc123xyz!App"}},{"desktopAppID":"Acme.Desk"},{"packagedAppId":7},{"packagedAppId":""},{},"x"]}"#;
        let app = |id: &str| Pin::App(id.into());
        assert_eq!(listed(text), Some(vec![app("Acme.Notes_abc123xyz!App"), Pin::Link(r"%APPDATA%\Start\Acme.lnk".into()), app("Acme.Desk")]));
    }

    #[test]
    fn what_is_no_such_list_gives_none() {
        for text in ["", "{", "[]", "{}", "<LayoutModificationTemplate/>", r#"{"pinnedList":[{"packagedAppId":"a"}"#] {
            assert_eq!(listed(text), None, "{text}");
        }
    }

    #[test]
    fn a_list_past_all_measure_is_cut() {
        let long = "a".repeat(LONG + 1);
        let many = vec![r#"{"packagedAppId":"a"}"#; MOST + 1].join(",");
        assert_eq!(listed(&format!(r#"{{"pinnedList":[{many}]}}"#)).map(|pins| pins.len()), Some(MOST));
        assert_eq!(listed(&format!(r#"{{"pinnedList":[{{"packagedAppId":"{long}"}},{{"packagedAppId":"a\u0000b"}}]}}"#)), Some(Vec::new()));
    }
}