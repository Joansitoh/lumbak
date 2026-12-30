//! JSON, read in place: a value is the stretch of the text it is written in, and what is asked of it is looked for there.
//! Nothing of the text is copied but the strings asked for, which matters where it holds somebody's sign-in.
//!
//! What it reads here is small, or asked for one thing: looking twice costs less than keeping it all.

/// How far lists and objects may go one inside another. (No text can have us call ourselves until the stack ends.)
const DEEP: usize = 64;
const BLANK: [char; 4] = [' ', '\t', '\n', '\r'];

/// A value, from its first letter to its last. (With no `Debug`: it may be a key.)
#[derive(Clone, Copy)]
pub struct Json<'a>(&'a str);

impl<'a> Json<'a> {
    /// The whole of `text`, if all of it is JSON.
    pub fn of(text: &'a str) -> Option<Json<'a>> {
        let text = text.trim_start_matches('\u{feff}').trim_matches(BLANK);
        past(text, DEEP)?.is_empty().then_some(Json(text))
    }

    /// `text` with nothing checked first: what is asked of it goes as far as it is well written. For a file that may be broken.
    pub fn as_far_as_it_goes(text: &'a str) -> Json<'a> {
        Json(blank(text.trim_start_matches('\u{feff}')))
    }

    /// What an object has by that name.
    pub fn get(self, name: &str) -> Option<Json<'a>> {
        self.entries().find(|(n, _)| n == name).map(|(_, value)| value)
    }

    /// The same through several, one inside another.
    pub fn at(self, path: &[&str]) -> Option<Json<'a>> {
        path.iter().try_fold(self, |value, name| value.get(name))
    }

    /// All an object has: nothing, of what isn't one.
    pub fn entries(self) -> impl Iterator<Item = (String, Json<'a>)> {
        let mut rest = self.inside('{');
        std::iter::from_fn(move || {
            let (name, after) = string(rest.strip_prefix('"')?)?;
            let (value, after) = first(blank(blank(after).strip_prefix(':')?))?;
            rest = after;
            Some((name, value))
        })
    }

    /// All a list has: nothing, of what isn't one.
    pub fn items(self) -> impl Iterator<Item = Json<'a>> {
        let mut rest = self.inside('[');
        std::iter::from_fn(move || {
            let (value, after) = first(rest)?;
            rest = after;
            Some(value)
        })
    }

    /// As it is written.
    pub fn raw(self) -> &'a str {
        self.0
    }

    pub fn text(self) -> Option<String> {
        string(self.0.strip_prefix('"')?).map(|(text, _)| text)
    }

    pub fn number(self) -> Option<f64> {
        // (`parse` also takes "inf" and "nan", which JSON hasn't.)
        self.0.starts_with(|c: char| c == '-' || c.is_ascii_digit()).then(|| self.0.parse().ok())?.filter(|n: &f64| n.is_finite())
    }

    pub fn flag(self) -> Option<bool> {
        self.0.parse().ok()
    }

    pub fn is_null(self) -> bool {
        self.0 == "null"
    }

    fn inside(self, open: char) -> &'a str {
        self.0.strip_prefix(open).map_or("", blank)
    }
}

/// `text` cut where its last whole value ends, with what was open there closed: what can be saved of a file that was only
/// half written. One that is whole stays as it is, without what follows it.
pub fn mended(text: &str) -> String {
    let (mut open, mut quoted, mut escaped) = (Vec::new(), false, false);
    // (After it things are only opened, never closed, or it would be further on: what was open there still is.)
    let (mut end, mut deep) = (0, 0);
    for (at, byte) in text.bytes().enumerate() {
        if quoted {
            (quoted, escaped) = (escaped || byte != b'"', !escaped && byte == b'\\');
            continue;
        }
        match byte {
            b'"' => quoted = true,
            b'{' | b'[' => {
                open.push(if byte == b'{' { '}' } else { ']' });
                (end, deep) = (at + 1, open.len());
            }
            b'}' | b']' => {
                open.pop();
                (end, deep) = (at + 1, open.len());
                if deep == 0 {
                    break;
                }
            }
            b',' => (end, deep) = (at, open.len()),
            _ => {}
        }
    }
    text[..end].chars().chain(open[..deep].iter().rev().copied()).collect()
}

/// The value `text` starts with, and what there is after it and its comma.
fn first(text: &str) -> Option<(Json<'_>, &str)> {
    let after = past(text, DEEP)?;
    let value = Json(&text[..text.len() - after.len()]);
    let after = blank(after);
    Some((value, after.strip_prefix(',').map_or(after, blank)))
}

fn blank(text: &str) -> &str {
    text.trim_start_matches(BLANK)
}

/// What follows the value `text` starts with. None: it starts with none, or with one that isn't well written.
fn past(text: &str, deep: usize) -> Option<&str> {
    let deep = deep.checked_sub(1)?;
    let close = match text.chars().next()? {
        '"' => return string(&text[1..]).map(|(_, rest)| rest),
        '{' => '}',
        '[' => ']',
        c if c == '-' || c.is_ascii_digit() => {
            let end = text.find(|c: char| !c.is_ascii_digit() && !"+-.eE".contains(c)).unwrap_or(text.len());
            return text[..end].parse::<f64>().is_ok().then_some(&text[end..]);
        }
        _ => return ["true", "false", "null"].iter().find_map(|word| text.strip_prefix(word)),
    };
    let mut rest = blank(&text[1..]);
    if let Some(rest) = rest.strip_prefix(close) {
        return Some(rest);
    }
    loop {
        if close == '}' {
            let (_, after) = string(rest.strip_prefix('"')?)?;
            rest = blank(blank(after).strip_prefix(':')?);
        }
        rest = blank(past(rest, deep)?);
        if let Some(rest) = rest.strip_prefix(close) {
            return Some(rest);
        }
        rest = blank(rest.strip_prefix(',')?);
    }
}

/// The text up to its closing quote, from after the one that opens it; and what follows.
pub fn string(json: &str) -> Option<(String, &str)> {
    let mut out = String::new();
    let mut rest = json;
    loop {
        let at = rest.find(['"', '\\'])?;
        out.push_str(&rest[..at]);
        if rest.as_bytes()[at] == b'"' {
            return Some((out, &rest[at + 1..]));
        }
        let escape = rest[at + 1..].chars().next()?;
        rest = &rest[at + 1 + escape.len_utf8()..];
        out.push(match escape {
            'n' => '\n',
            'r' => '\r',
            't' => '\t',
            'b' => '\u{8}',
            'f' => '\u{c}',
            'u' => {
                let (high, after) = unit(rest)?;
                rest = after;
                // (What is past the first 65536 letters comes in two halves. Half of one alone is no letter.)
                let low = after.strip_prefix("\\u").and_then(unit).filter(|(low, _)| (0xD800..0xDC00).contains(&high) && (0xDC00..0xE000).contains(low));
                match low {
                    Some((low, after)) => {
                        rest = after;
                        char::from_u32(0x10000 + ((high - 0xD800) << 10) + (low - 0xDC00))
                    }
                    None => char::from_u32(high),
                }
                .unwrap_or('\u{fffd}')
            }
            c => c,
        });
    }
}

/// Four figures of sixteen.
fn unit(text: &str) -> Option<(u32, &str)> {
    let figures = text.get(..4).filter(|f| f.bytes().all(|b| b.is_ascii_hexdigit()))?;
    Some((u32::from_str_radix(figures, 16).ok()?, &text[4..]))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(json: &str) -> Option<String> {
        Json::of(json)?.text()
    }

    #[test]
    fn a_value_is_found_through_what_holds_it() {
        let json = Json::of("\u{feff} { \"a\" : { \"b\" : [ 1 , { \"c\" : -2.5e1 } , [ ] , { } ] } , \"d\":true } ").unwrap();
        let list: Vec<_> = json.at(&["a", "b"]).unwrap().items().collect();
        assert_eq!((list.len(), list[1].get("c").and_then(Json::number)), (4, Some(-25.0)));
    }

    #[test]
    fn an_object_gives_all_it_has_in_order() {
        let names: Vec<String> = Json::of(r#"{"b":null,"a":{"x":1},"c":[2]}"#).unwrap().entries().map(|e| e.0).collect();
        assert_eq!(names, ["b", "a", "c"]);
    }

    #[test]
    fn what_is_not_there_or_is_another_thing_is_nothing() {
        let json = Json::of(r#"{"a":"1","n":null,"t":false}"#).unwrap();
        assert!(json.get("b").is_none() && json.at(&["a", "b"]).is_none() && json.items().next().is_none());
        assert!(json.get("a").unwrap().number().is_none() && json.get("t").unwrap().text().is_none());
        assert!(json.get("n").unwrap().is_null() && !json.get("t").unwrap().is_null());
    }

    #[test]
    fn a_strings_escapes_are_read() {
        assert_eq!(text(r#""a\"b\\c\/d\n\t\u00f1\uD83D\uDE00""#).unwrap(), "a\"b\\c/d\n\tñ😀");
        assert_eq!(text(r#""\ud83d-\udE00\ud83d\u0041""#).unwrap(), "\u{fffd}-\u{fffd}\u{fffd}A");
    }

    #[test]
    fn what_is_not_well_written_is_refused() {
        for bad in ["", "{", "[1,", "[1 2]", "[1,]", "{\"a\"}", "{\"a\":}", "{\"a\":1,}", "{a:1}", "tru", "\"a", "\"\\u12\"", "\"\\u+123\"", "1 2", "-", "nan", "inf", "-inf", "1inf", "{\"a\":1}}", "<html>"] {
            assert!(Json::of(bad).is_none(), "{bad:?}");
        }
    }

    #[test]
    fn one_cut_short_keeps_what_was_whole() {
        let whole = r#"{"a":[1,{"b":"x\"],"}],"c":{"d":2},"e":3}"#;
        assert_eq!(mended(&format!("{whole}\0\0, }}")), whole);
        // (Wherever it is cut. Of the last thing begun there is what it had.)
        for end in (0..=whole.len()).filter(|end| *end > 0) {
            assert!(Json::of(&mended(&whole[..end])).is_some(), "{}", &whole[..end]);
        }
        assert_eq!([mended(&whole[..20]), mended(&whole[..32]), mended("\0\0")], [r#"{"a":[1,{}]}"#, r#"{"a":[1,{"b":"x\"],"}],"c":{}}"#, ""]);
    }

    #[test]
    fn one_wrong_in_the_middle_is_read_up_to_there() {
        let json = Json::as_far_as_it_goes(r#"{"a":1,"b":[2,3],@@,"c":4}"#);
        assert_eq!(json.entries().map(|e| e.0).collect::<Vec<_>>(), ["a", "b"]);
    }
    #[test]
    fn one_inside_another_has_an_end() {
        let nested = |n: usize| "[".repeat(n) + &"]".repeat(n);
        assert!(Json::of(&nested(DEEP - 1)).is_some() && Json::of(&nested(200_000)).is_none());
    }
}
