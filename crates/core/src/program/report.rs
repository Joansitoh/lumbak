//! What goes with a fault told of to those who make lumbak: one text that a person can read before they give it to anybody.
//! The options as they are and what the log says; who the user is, their accounts, what they pinned and what they typed are not
//! in it ([`own`]).
use crate::settings::Settings;
use crate::store::{self, Value};

/// How much of a log goes in, from its end.
const LOG: usize = 200 * 1024;
/// In place of the user's folder.
const HOME: &str = "%USERPROFILE%";

/// Whether that option's text is the user's own word, or names something of theirs. Only how much there is of it is said.
fn own(key: &str) -> bool {
    ["mail_", "vault_", "lumbi_", "search_"].iter().any(|start| key.starts_with(start)) || ["ai_names", "notices_on", "start_image", "icon_pack"].contains(&key)
}

/// The text: `about` is a line for each thing to say of the program and the PC, `logs` each log by its name, and `home` the
/// user's folder.
pub fn text(about: &[(&str, String)], chosen: &Settings, logs: &[(&str, String)], home: &str) -> String {
    let options: Vec<_> = chosen.values().into_iter().map(|(key, value)| (key, if own(key) { much(value) } else { value })).collect();
    let mut out = String::from("lumbak report\nYour accounts, what you pinned and the names you typed are not in it. Read it before you send it.\n\n");
    for (what, is) in about {
        out += &format!("{what}: {is}\n");
    }
    out += &format!("\n---- Options ----\n{}", store::write(&options));
    for (name, log) in logs {
        out += &format!("\n---- {name} ----\n{}\n", if log.trim().is_empty() { "(nothing)" } else { end(log).trim_end() });
    }
    nameless(&out, home)
}

/// How much there is of what isn't told.
fn much(value: Value) -> Value {
    match value {
        Value::Text(text) if !text.is_empty() => Value::Text("(yours)".into()),
        Value::List(list) if !list.is_empty() => Value::List(vec![format!("({} of yours)", list.len())]),
        other => other,
    }
}

/// The last of a log, by whole lines.
fn end(log: &str) -> &str {
    let from = log.ceil_char_boundary(log.len().saturating_sub(LOG));
    if from == 0 { log } else { log[from..].split_once('\n').map_or("", |(_, rest)| rest) }
}

/// Without the user's folder, however its path is written.
fn nameless(text: &str, home: &str) -> String {
    let home = home.trim_end_matches('\\');
    // (An account with no folder of its own would take every path's start away.)
    if home.len() < 4 {
        return text.into();
    }
    [home.replace('\\', r"\\"), home.replace('\\', "/"), home.into()].iter().fold(text.into(), |text, home| without(&text, home))
}

fn without(text: &str, home: &str) -> String {
    let (low, home) = (text.to_ascii_lowercase(), home.to_ascii_lowercase());
    let (mut out, mut from) = (String::with_capacity(text.len()), 0);
    // (Only ASCII changes its case: every place in one is the same in the other.)
    for (at, _) in low.match_indices(&home) {
        out += &text[from..at];
        out += HOME;
        from = at + home.len();
    }
    out + &text[from..]
}

/// The address of a new issue with `body` in it: `page` is where one is written.
pub fn issue(page: &str, body: &str) -> String {
    let mut out = format!("{page}?body=");
    for byte in body.bytes() {
        match byte {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => out.push(byte as char),
            _ => out += &format!("%{byte:02X}"),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whatever the user typed or chose by its name stays out, and what tells of the fault is there.
    #[test]
    fn it_says_nothing_of_who_it_is() {
        let mut chosen = Settings { corners: 7, notices_on: "Vera-1".into(), start_image: r"D:\Vera-2.png".into(), icon_pack: r"D:\Vera-3".into(), ..Settings::default() };
        (chosen.lumbi_model, chosen.lumbi_microphone, chosen.lumbi_lent) = ("Vera-4".into(), "Vera-5".into(), "Vera-6".into());
        chosen.search.folders = vec![r"D:\Vera-7".into()];
        chosen.search.leave_out = vec!["Vera-8".into()];
        chosen.ai_names = vec![(crate::ai::Ai::of("openrouter").unwrap(), "Vera-9".into())];
        let log = "panicked at app\\src\\bar.rs:12\nin C:\\Users\\Vera\\a and c:\\users\\vera\\b, C:/Users/Vera/c, \"C:\\\\Users\\\\Vera\\\\d\"";
        let said = text(&[("Version", "2.0.0".into())], &chosen, &[("The log", log.into()), ("The one before", String::new())], r"C:\Users\Vera");
        assert!(!said.to_lowercase().contains("vera"), "{said}");
        assert!(["Version: 2.0.0", "corners = 7", "bar.rs:12", r"%USERPROFILE%\a", r"%USERPROFILE%\b", "%USERPROFILE%/c", "(nothing)"].iter().all(|s| said.contains(s)), "{said}");
    }

    #[test]
    fn a_long_log_is_cut_at_a_line() {
        let log = "é one line\n".repeat(LOG / 8);
        assert!(end(&log).len() <= LOG && end(&log).starts_with("é one"));
        assert_eq!(end("short"), "short");
    }

    #[test]
    fn the_address_has_the_text_in_it() {
        assert_eq!(issue("https://a/new", "a b\n&é"), "https://a/new?body=a%20b%0A%26%C3%A9");
    }
}
