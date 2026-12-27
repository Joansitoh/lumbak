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

#[cfg(test)]
mod tests {
    use super::*;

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