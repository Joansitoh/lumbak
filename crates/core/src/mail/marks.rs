//! The mark of each provider, for whoever shows a mailbox or a message of it: a few fills one over another, each a path of SVG in a drawing
//! of 24 by 24 (`crate::svg`), filled by the even-odd rule. They only say whose mailbox it is. The outlines are Simple Icons' or drawn here
//! (`THIRD-PARTY.md`).
//!
//! A notification has one by the key of its sender, as it would an app's icon. That key says the provider and nothing of the mailbox.
use super::{Provider, oauth};

/// A fill: its colour, how much smaller than the drawing it is on each side, and its outline.
pub type Layer = (u32, f32, &'static str);

/// How those keys begin. No path, nor the id of an app, does.
const KEY: &str = "mail:";
/// The key of new mail of no provider in particular: an envelope.
pub const ANY: &str = "mail:";

const WHITE: u32 = 0xFFFFFF;
const TILE: &str = "M5.5 0H18.5A5.5 5.5 0 0 1 24 5.5V18.5A5.5 5.5 0 0 1 18.5 24H5.5A5.5 5.5 0 0 1 0 18.5V5.5A5.5 5.5 0 0 1 5.5 0Z";

/// (The names are those of [`super::PROVIDERS`].)
const MARKS: [(&str, &[Layer]); 11] = [
    (ANY, &[
        (0x7C90A8, 0.0, "M3 3.5H21A3 3 0 0 1 24 6.5V17.5A3 3 0 0 1 21 20.5H3A3 3 0 0 1 0 17.5V6.5A3 3 0 0 1 3 3.5Z"),
        (WHITE, 0.0, "M4 6.5L12 12.4L20 6.5L21.2 8.1L12 14.9L2.8 8.1Z"),
    ]),
    // (Simple Icons' outline in the parts that have a colour each. The red one goes a little under its neighbours, for no line to show between them.)
    ("mail:Gmail", &[
        (0xEA4335, 0.0, "M5.3 11.7V4.5L12 9.548L18.7 4.5V11.7L12 16.64Z"),
        (0xC5221F, 0.0, "M0 5.457V7.75L5.455 11.84V4.64L3.927 3.493C2.309 2.28 0 3.434 0 5.457Z"),
        (0xFBBC04, 0.0, "M24 5.457V7.75L18.545 11.84V4.64L20.073 3.493C21.69 2.28 24 3.434 24 5.457Z"),
        (0x4285F4, 0.0, "M0 7.64V19.366C0 20.27 .732 21.002 1.636 21.002H5.455V11.73Z"),
        (0x34A853, 0.0, "M24 7.64V19.366C24 20.27 23.268 21.002 22.364 21.002H18.545V11.73Z"),
    ]),
    ("mail:Outlook", &[
        (0x0078D4, 0.0, "M8.4 2H21.1A.9 .9 0 0 1 22 2.9V15H7.5V2.9A.9 .9 0 0 1 8.4 2Z"),
        (0x28A8EA, 0.0, "M14.75 2H21.1A.9 .9 0 0 1 22 2.9V7.5H14.75Z"),
        (0x0364B8, 0.0, "M14.75 7.5H22V15H14.75Z"),
        (0x1490DF, 0.0, "M6 11.5L15 17L24 11.5V21A1 1 0 0 1 23 22H7A1 1 0 0 1 6 21Z"),
        (0x50D9FF, 0.0, "M24 11.5V21A1 1 0 0 1 23 22H7.2Z"),
        (0x0F5AA8, 0.0, "M1.2 6H11.8A1.2 1.2 0 0 1 13 7.2V17.8A1.2 1.2 0 0 1 11.8 19H1.2A1.2 1.2 0 0 1 0 17.8V7.2A1.2 1.2 0 0 1 1.2 6Z"),
        (WHITE, 0.0, "M6.5 8.3A3.8 4.2 0 0 1 6.5 16.7A3.8 4.2 0 0 1 6.5 8.3ZM6.5 10.1A1.9 2.4 0 0 0 6.5 14.9A1.9 2.4 0 0 0 6.5 10.1Z"),
    ]),
    ("mail:iCloud", &[(
        0x3693F3, 0.0,
        "M13.762 4.29a6.51 6.51 0 0 0-5.669 3.332 3.571 3.571 0 0 0-1.558-.36 3.571 3.571 0 0 0-3.516 3A4.918 4.918 0 0 0 0 14.796a4.918 4.918 0 0 0 4.92 4.914 4.93 4.93 0 0 0 .617-.045h14.42c2.305-.272 4.041-2.258 4.043-4.589v-.009a4.594 4.594 0 0 0-3.727-4.508 6.51 6.51 0 0 0-6.511-6.27z",
    )]),
    ("mail:Yahoo", &[
        (0x6001D2, 0.0, TILE),
        (WHITE, 4.0, "M18.86 1.56L14.27 11.87H19.4L24 1.56H18.86M0 6.71L5.15 18.27L3.3 22.44H7.83L14.69 6.71H10.19L7.39 13.44L4.62 6.71H0M15.62 12.87C13.95 12.87 12.71 14.12 12.71 15.58C12.71 17 13.91 18.19 15.5 18.19C17.18 18.19 18.43 16.96 18.43 15.5C18.43 14.03 17.23 12.87 15.62 12.87Z"),
    ]),
    ("mail:AOL", &[
        (0x3399FF, 0.0, TILE),
        (WHITE, 1.5, "M13.07 9.334c2.526 0 3.74 1.997 3.74 3.706 0 1.709-1.214 3.706-3.74 3.706-2.527 0-3.74-1.997-3.74-3.706 0-1.709 1.213-3.706 3.74-3.706m0 5.465c.9 0 1.663-.741 1.663-1.759 0-1.018-.763-1.759-1.663-1.759s-1.664.741-1.664 1.759c0 1.018.764 1.76 1.664 1.76m4.913-7.546h2.104v9.298h-2.104zm4.618 6.567a1.398 1.398 0 1 0 .002 2.796 1.398 1.398 0 0 0-.002-2.796M5.536 7.254H3.662L0 16.55h2.482l.49-1.343h3.23l.452 1.343H9.16zm-1.91 6.068L4.6 10.08l.974 3.242H3.626z"),
    ]),
    // (No clean outline of these two: their colour and their initial.)
    ("mail:Fastmail", &[(0x0067B9, 0.0, TILE), (WHITE, 0.0, "M7.8 5H17.2V8H11.2V10.7H16.2V13.6H11.2V19H7.8Z")]),
    ("mail:Zoho", &[(0xE42527, 0.0, TILE), (WHITE, 0.0, "M6.8 5H17.4V7.6L10.9 16H17.4V19H6.6V16.4L13.1 8H6.8Z")]),
    ("mail:GMX", &[
        (0x1C449B, 0.0, TILE),
        (WHITE, 2.0, "M3.904 11.571v1.501H5.46c-.075.845-.712 1.274-1.539 1.274-1.255 0-1.934-1.157-1.934-2.3 0-1.118.65-2.317 1.906-2.317.77 0 1.321.468 1.586 1.166l1.812-.76C6.66 8.765 5.489 8.086 3.979 8.086 1.614 8.087 0 9.654 0 12.037c0 2.309 1.604 3.876 3.913 3.876 1.227 0 2.308-.439 3.025-1.44.651-.916.731-1.831.75-2.904zM13.65 8.3l-1.586 3.95-1.5-3.95H8.67l-1.255 7.392h1.91l.619-4.257h.019l1.695 4.257h.765l1.775-4.257h.024l.538 4.257h1.92L15.562 8.3zm7.708 3.473 2.086-3.475h-2.128l-1.11 1.767L19.012 8.3H16.68l2.459 3.47-2.46 3.922h2.333l1.33-2.223 1.576 2.223H24l-2.642-3.92"),
    ]),
    // (Its own is a page of small print: its yellow and its initial.)
    ("mail:WEB.DE", &[(0xFFD800, 0.0, TILE), (0x333333, 0.0, "M3.2 6H6.4L8.3 13.6L10.6 6H13.4L15.7 13.6L17.6 6H20.8L17.4 18H14.2L12 10.9L9.8 18H6.6Z")]),
    ("mail:mail.com", &[
        (WHITE, 0.0, "M2 2.6H22V16.6H2Z"),
        (0x004788, 0.0, "M18.017-.0085H0V15.66c0 1.4057.96 2.5714 2.2457 2.9143L24 24.0085V5.9915c.0172-3.3086-2.6743-6-5.9828-6zm3 15.6685H18V8.7857c0-.6685-.223-2.2285-2.2115-2.2285-1.32 0-2.28.9085-2.28 2.2285V15.66h-3.0171V8.7857c0-.6685-.2057-2.2285-2.1943-2.2285-1.3543 0-2.28.9085-2.28 2.2285V15.66H3V3.6086h5.297c1.5943 0 2.8971.6343 3.7371 1.6629.8915-1.0286 2.2115-1.6629 3.7372-1.6629 3.2914 0 5.2285 2.1771 5.2285 5.2457l.0172 6.8057z"),
    ]),
];

/// The key of whoever sends what comes to a mailbox of that provider. (All of Microsoft's is read in Outlook.) One that isn't known, or
/// has no mark, has the envelope's.
pub fn key(of: Option<&Provider>) -> &'static str {
    let Some(of) = of else { return ANY };
    let name = if of.server == oauth::SERVER { "Outlook" } else { of.name };
    MARKS.iter().map(|mark| mark.0).find(|key| key.strip_prefix(KEY) == Some(name)).unwrap_or(ANY)
}

/// What stands for all of those: the one they all are; or, of mail of several providers, the envelope.
pub fn one_for<'a>(mut keys: impl Iterator<Item = &'a str>) -> &'a str {
    let Some(first) = keys.next() else { return ANY };
    if is(first) && keys.any(|key| key != first) { ANY } else { first }
}

pub fn is(key: &str) -> bool { key.starts_with(KEY) }

/// What is drawn for that key. None: it isn't one of these.
pub fn of(key: &str) -> Option<&'static [Layer]> { MARKS.iter().find(|mark| mark.0 == key).map(|mark| mark.1) }

#[cfg(test)]
mod tests {
    use super::super::PROVIDERS;
    use super::*;
    use crate::svg;

    #[test]
    fn every_provider_has_a_mark_that_can_be_drawn() {
        for provider in &PROVIDERS {
            assert!(key(Some(provider)) != ANY && of(key(Some(provider))).is_some(), "{}", provider.name);
        }
        assert!(MARKS.iter().all(|(key, layers)| is(key) && !layers.is_empty() && layers.iter().all(|layer| svg::path(layer.2).is_some())));
        assert!(key(None) == ANY && of(ANY).is_some() && of(r"C:\Made up\mail.exe").is_none());
    }

    #[test]
    fn several_have_the_mark_they_all_have() {
        assert_eq!(one_for(["mail:Gmail", "mail:Gmail"].into_iter()), "mail:Gmail");
        assert_eq!(one_for(["mail:Gmail", "mail:Yahoo"].into_iter()), ANY);
        assert_eq!(one_for(["a.exe", "b.exe"].into_iter()), "a.exe");
    }
}
