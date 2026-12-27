//! What a toast carries besides its text: what a click on it does, its buttons and its quick reply box. Decided here
//! from the elements of its XML, which `lumbak_platform::toast` reads.
//!
//! All of it was written by another program: nothing here is believed to be short, or to be there.

/// Windows takes five buttons and five inputs, and no more.
const MOST: usize = 5;
/// The longest label that is kept, in characters: more than any button shows.
const LABEL: usize = 80;

/// An element of the XML: its name, and its attributes as they come.
#[derive(Clone, Debug, Default)]
pub struct Element {
    pub tag: String,
    pub attributes: Vec<(String, String)>,
}

impl Element {
    fn get(&self, name: &str) -> &str {
        self.attributes.iter().find(|a| a.0 == name).map_or("", |a| &a.1)
    }
}

/// What pressing a part of a toast does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Go {
    /// Opens a link.
    Link(String),
    /// Hands these words to the app that sent it.
    App(String),
    /// Only puts the notification away.
    Dismiss,
}

/// How the toast says a button is to be seen. Never told from its words, which are in any language.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tone {
    #[default]
    Plain,
    /// It takes the call, or whatever is well.
    Good,
    /// It turns the call down, or can't be undone.
    Bad,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Button {
    /// Empty: whoever shows it says it, in the user's language. (Only for [`Go::Dismiss`].)
    pub label: String,
    pub go: Go,
    pub tone: Tone,
}

/// A box to answer in, and the button beside it, which sends what is typed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reply {
    /// Which of the inputs it is.
    pub input: String,
    /// What it says while it is empty.
    pub hint: String,
    pub go: Go,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Extra {
    /// None: a click on it opens the app.
    pub launch: Option<Go>,
    pub buttons: Vec<Button>,
    pub reply: Option<Reply>,
    /// What each of its inputs has before the user touches it: Windows hands them all to the app, whichever button is
    /// pressed.
    pub inputs: Vec<(String, String)>,
    /// Somebody is calling.
    pub call: bool,
}

/// The extras of the toast with these elements (`toast`, `input` and `action`; the rest are passed over). `takes`: its
/// app can be handed what is pressed; if not, what only the app can do isn't there.
// ponytail: a list to choose from (an `input` of "selection") isn't shown: the app gets the choice it came with. Nor is
// Windows' own "snooze", which only Windows can do.
pub fn read(elements: &[Element], takes: bool) -> Extra {
    let named = |tag: &'static str| elements.iter().filter(move |e| e.tag == tag);
    let go = |kind: &str, what: &str| match kind {
        "protocol" => (!what.is_empty()).then(|| Go::Link(what.into())),
        "" | "foreground" | "background" => takes.then(|| Go::App(what.into())),
        "system" => (what == "dismiss").then_some(Go::Dismiss),
        _ => None,
    };
    let toast = named("toast").next();
    let styled = toast.is_some_and(|t| t.get("useButtonStyle").eq_ignore_ascii_case("true"));
    let mut extra = Extra {
        launch: toast.and_then(|t| go(t.get("activationType"), t.get("launch"))),
        call: toast.is_some_and(|t| t.get("scenario").eq_ignore_ascii_case("incomingCall")),
        inputs: named("input").take(MOST).map(|i| (i.get("id").into(), i.get("defaultInput").into())).collect(),
        ..Extra::default()
    };
    let text = named("input").take(MOST).find(|i| i.get("type") == "text" && !i.get("id").is_empty());
    // (Those of its menu, which a right click brings in Windows, are no buttons.)
    for action in named("action").filter(|a| a.get("placement") != "contextMenu") {
        let Some(go) = go(action.get("activationType"), action.get("arguments")) else { continue };
        let label = short([action.get("content"), action.get("hint-toolTip")].into_iter().find(|l| !l.trim().is_empty()).unwrap_or_default());
        match text.filter(|t| extra.reply.is_none() && matches!(go, Go::App(_)) && action.get("hint-inputId") == t.get("id")) {
            Some(text) => {
                let hint = short(text.get("placeHolderContent"));
                extra.reply = Some(Reply { input: text.get("id").into(), hint: if hint.is_empty() { label } else { hint }, go });
            }
            // (One with only a picture can't be told from another.)
            None if label.is_empty() && go != Go::Dismiss => {}
            None if extra.buttons.len() < MOST => {
                let tone = match action.get("hint-buttonStyle") {
                    "Success" if styled => Tone::Good,
                    "Critical" if styled => Tone::Bad,
                    // (To put a call away is to turn it down.)
                    _ if extra.call && go == Go::Dismiss => Tone::Bad,
                    _ => Tone::Plain,
                };
                extra.buttons.push(Button { label, go, tone });
            }
            None => {}
        }
    }
    extra
}

/// One line of it, no longer than a label is.
fn short(label: &str) -> String {
    let mut words = String::new();
    for word in label.split(|c: char| c.is_whitespace() || c.is_control()).filter(|w| !w.is_empty()) {
        if !words.is_empty() {
            words.push(' ');
        }
        words.extend(word.chars().take(LABEL));
        if words.chars().count() >= LABEL {
            break;
        }
    }
    words.chars().take(LABEL).collect()
}

impl Extra {
    /// What the app is handed besides the words of what was pressed: each input, with `typed` in the box to answer in.
    pub fn values<'a>(&'a self, typed: Option<&'a str>) -> Vec<(&'a str, &'a str)> {
        let answer = self.reply.as_ref().zip(typed);
        let value = |(id, before): &'a (String, String)| match answer {
            Some((reply, typed)) if reply.input == *id => (&id[..], typed),
            _ => (&id[..], &before[..]),
        };
        self.inputs.iter().map(value).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An element from its name and `name=value` pairs.
    fn element(tag: &str, attributes: &[(&str, &str)]) -> Element {
        Element { tag: tag.into(), attributes: attributes.iter().map(|(n, v)| (n.to_string(), v.to_string())).collect() }
    }

    fn button(label: &str, go: Go) -> Button {
        Button { label: label.into(), go, tone: Tone::Plain }
    }

    /// A message, as a chat app sends it: a click, a box with its button, another button and one of its menu.
    fn chat() -> Vec<Element> {
        vec![
            element("toast", &[("launch", "open=1")]),
            element("input", &[("id", "box"), ("type", "text"), ("placeHolderContent", "Type a reply")]),
            element("action", &[("content", "Send"), ("arguments", "reply=1"), ("activationType", "background"), ("hint-inputId", "box")]),
            element("action", &[("content", "Like"), ("arguments", "like=1"), ("activationType", "background")]),
            element("action", &[("content", "Mute"), ("arguments", "mute=1"), ("placement", "contextMenu")]),
        ]
    }

    #[test]
    fn the_button_of_a_box_is_not_among_the_others() {
        let extra = read(&chat(), true);
        assert_eq!(extra.reply, Some(Reply { input: "box".into(), hint: "Type a reply".into(), go: Go::App("reply=1".into()) }));
        assert_eq!(extra.buttons, [button("Like", Go::App("like=1".into()))]);
        assert_eq!(extra.launch, Some(Go::App("open=1".into())));
    }

    #[test]
    fn of_an_app_that_cannot_be_told_only_the_links_stay() {
        let mut all = chat();
        all.push(element("action", &[("content", "Edit"), ("arguments", "made-up:edit"), ("activationType", "protocol")]));
        let extra = read(&all, false);
        assert_eq!((extra.launch, extra.reply), (None, None));
        assert_eq!(extra.buttons, [button("Edit", Go::Link("made-up:edit".into()))]);
    }

    #[test]
    fn a_box_that_no_button_names_is_not_shown() {
        let extra = read(&[element("input", &[("id", "box"), ("type", "text")]), element("action", &[("content", "Send"), ("arguments", "a")])], true);
        assert_eq!((extra.reply, extra.buttons.len()), (None, 1));
    }

    #[test]
    fn of_windows_own_only_dismiss_is_ours_to_do() {
        let own = |what| element("action", &[("content", ""), ("arguments", what), ("activationType", "system")]);
        assert_eq!(read(&[own("snooze"), own("dismiss")], true).buttons, [button("", Go::Dismiss)]);
    }

    #[test]
    fn a_call_says_which_button_is_which_by_its_style_and_not_its_words() {
        let action = |label, how: &[(&str, &str)]| element("action", &[&[("content", label), ("arguments", "a")], how].concat());
        let tones = |toast: &[(&str, &str)]| {
            let all = [element("toast", toast), action("Contestar", &[("hint-buttonStyle", "Success")]), action("Decline", &[("hint-buttonStyle", "Critical")]), action("Decline", &[]), element("action", &[("arguments", "dismiss"), ("activationType", "system")])];
            let extra = read(&all, true);
            (extra.call, extra.buttons.iter().map(|b| b.tone).collect::<Vec<_>>())
        };
        use Tone::{Bad, Good, Plain};
        assert_eq!(tones(&[("scenario", "incomingCall"), ("useButtonStyle", "true")]), (true, vec![Good, Bad, Plain, Bad]));
        assert_eq!(tones(&[("scenario", "incomingCall")]), (true, vec![Plain, Plain, Plain, Bad]));
        assert_eq!(tones(&[("scenario", "reminder")]), (false, vec![Plain; 4]));
    }

    #[test]
    fn a_button_that_says_nothing_is_not_there() {
        assert!(read(&[element("action", &[("content", " \n"), ("arguments", "a")])], true).buttons.is_empty());
    }

    #[test]
    fn a_link_to_nowhere_is_nothing() {
        assert_eq!(read(&[element("toast", &[("activationType", "protocol")])], true).launch, None);
    }

    #[test]
    fn there_are_never_more_than_five() {
        let many = vec![element("action", &[("content", "One"), ("arguments", "a")]); 40];
        assert_eq!(read(&many, true).buttons.len(), 5);
    }

    #[test]
    fn a_label_is_one_short_line() {
        assert_eq!(short(" Mark\r\n as\tread "), "Mark as read");
        assert_eq!(short(&"ñ".repeat(5000)).chars().count(), LABEL);
        assert_eq!(short(&"a ".repeat(5000)).chars().count(), LABEL);
    }

    #[test]
    fn the_app_gets_every_input_and_what_was_typed_in_its_box() {
        let mut all = chat();
        all.push(element("input", &[("id", "when"), ("type", "selection"), ("defaultInput", "15")]));
        let extra = read(&all, true);
        assert_eq!(extra.values(Some("hello")), [("box", "hello"), ("when", "15")]);
        assert_eq!(extra.values(None), [("box", ""), ("when", "15")]);
    }

    #[test]
    fn nothing_at_all_is_a_toast_with_nothing() {
        assert_eq!(read(&[], true), Extra::default());
    }
}
