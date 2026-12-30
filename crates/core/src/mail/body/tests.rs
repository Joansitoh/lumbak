use super::super::header::tests::latin;
use super::*;

fn text(raw: &str) -> String { read(raw.as_bytes(), &latin).text }

fn page(html: &str) -> String { tidy(&words(html)).0 }

/// A message as most are: a text and its page, with a picture that is the page's; and two files.
const FULL: &str = "From: a@example.com\r\nContent-Type: multipart/mixed; boundary=\"out;er\"\r\n\r\nfor old programs\r\n\
        --out;er\r\nContent-Type: multipart/alternative;\r\n boundary=inner\r\n\r\n\
        --inner\r\nContent-Type: text/plain; charset=\"utf-8\"\r\nContent-Transfer-Encoding: quoted-printable\r\n\r\n=C2=A1Hola, Vera!=20\r\nEs un tex=\r\nto.\r\n\
        --inner\r\nContent-Type: multipart/related; boundary=rel\r\n\r\n--rel\r\nContent-Type: text/html\r\n\r\n<b>not this one</b>\r\n--rel\r\nContent-Type: image/png; name=logo.png\r\nContent-ID: <1>\r\n\r\nxx\r\n--rel--\r\n--inner--\r\n\
        --out;er\r\nContent-Type: application/pdf; name=\"other.pdf\"\r\nContent-Disposition: attachment; filename=\"=?utf-8?Q?a=C3=B1o;_1.pdf?=\"\r\nContent-Transfer-Encoding: base64\r\n\r\nQUJD\r\nREU=\r\n\
        --out;er\r\nContent-Type: text/plain\r\nContent-Disposition: ATTACHMENT; filename*0*=utf-8''na%C3%AF; filename*1=\"ve.txt\"\r\n\r\nnot the text\r\n--out;er--\r\nafter all\r\n";

#[test]
fn a_whole_message_is_its_plain_text_and_the_names_of_its_files() {
    let file = |name: &str, size| File { name: name.into(), size: Some(size) };
    assert_eq!(read(FULL.as_bytes(), &latin), Body { text: "¡Hola, Vera!\nEs un texto.".into(), more: false, files: vec![file("año; 1.pdf", 5), file("naïve.txt", 12)], cut: false });
}

#[test]
fn one_with_no_parts_is_all_text() {
    assert_eq!(text("Subject: a\r\n\r\nHello\r\nthere"), "Hello\nthere");
    assert_eq!([text(""), text("Subject: a"), text("\r\n")], ["", "", ""]);
}

#[test]
fn it_is_read_in_its_page() {
    let of = |how: &str, bytes: &[u8]| read(&[format!("Content-Type: text/plain; charset={how}\r\n\r\n").as_bytes(), bytes].concat(), &latin).text;
    assert_eq!((of("iso-8859-1", b"a\xF1o"), of("utf-8", "año".as_bytes()), of("x-odd", b"a\xF1o"), of("koi8-r", b"abc")), ("año".into(), "año".into(), "año".into(), "[20866:3]".into()));
    assert_eq!(text("Content-Type: text/plain; charset=utf-8\r\nContent-Transfer-Encoding: BASE64 \r\n\r\nwqFIb2xh\r\nIQ==\r\n"), "¡Hola!");
}

#[test]
fn only_a_page_is_its_words() {
    assert_eq!(text("Content-Type: text/html\r\n\r\n<p>Hi</p>"), "Hi");
    // A plain part that says nothing doesn't count, and a foot that was added after the page does.
    let mixed = "Content-Type: multipart/mixed; boundary=m\r\n\r\n--m\r\nContent-Type: multipart/alternative; boundary=a\r\n\r\n--a\r\n\r\n \r\n--a\r\nContent-Type: text/html\r\n\r\nThe page\r\n--a--\r\n--m\r\n\r\nThe list's foot\r\n--m--";
    assert_eq!(text(mixed), "The page\n\nThe list's foot");
}

#[test]
fn a_page_is_told_in_lines() {
    let html = "<!DOCTYPE html><html><head><title>No</title><STYLE>p > b { color: red }</STYLE></head><body>\n <div>One\n  <b>two</b></div><p class=\"a>b\">Three&nbsp;&amp; &eacute;&#241;&#x20AC;</p>\
            <!-- not <p>this</p> --><ul><li>first</li><li>second</li></ul><script>if (a < b) { '</p>' }</script><table><tr><td>a</td><td>b</td></tr></table>x<br>y<br/><br>z 1 < 2 &unknown; &";
    assert_eq!(page(html), "One two\n\nThree & éñ€\n\n• first\n• second\na b\nx\ny\n\nz 1 < 2 &unknown; &");
    assert_eq!(page("<pre>a\n  b</pre>c"), "a\n  b\n\nc");
}

#[test]
fn what_never_ends_in_a_page_is_nothing_worse() {
    assert_eq!([page("a<b"), page("a<!-- b"), page("a<script>b"), page("a<p title=\"b>c"), page("<"), page("a</")], ["a", "a", "a", "a", "<", "a"]);
}

#[test]
fn the_letters_with_a_name_are_the_ones_they_are() {
    let of = |name: &str| entity(&format!("&{name};")).map(|e| e.0);
    assert_eq!([of("nbsp"), of("iquest"), of("Ntilde"), of("szlig"), of("ntilde"), of("yuml"), of("euro")], [Some('\u{a0}'), Some('¿'), Some('Ñ'), Some('ß'), Some('ñ'), Some('ÿ'), Some('€')]);
    assert_eq!([of(""), of("#"), of("#x"), of("#xD800"), of("#99999999999")], [None; 5]);
}

#[test]
fn nothing_hidden_nor_turned_around_is_left() {
    assert_eq!(tidy("in\u{202e}voice\u{200b}\u{7}exe\u{feff}").0, "invoice exe");
    assert_eq!(page("a&#8238;b&#0;c&#x200B;"), "ab c");
    // (What some fill the first line of a list with.)
    assert_eq!(tidy("Hello \u{200c}\u{a0}\u{200c}\u{a0}\n\u{200c}\u{a0}\n\n\n\nyou").0, "Hello\n\nyou");
}

#[test]
fn lines_cut_for_another_width_are_one() {
    let long = "This is a line that whoever sent it has cut because it was too long for\nthem, and it goes on here.\nThis is another.\n\n- one\n- two";
    assert_eq!(unwrapped(long, false), "This is a line that whoever sent it has cut because it was too long for them, and it goes on here.\nThis is another.\n\n- one\n- two");
    assert_eq!(unwrapped("It flows \non.\n-- \nVera", true), "It flows on.\n-- \nVera");
    // To any other width too, if enough of them say so; and a few short lines are as they were written.
    let words = "one two three four five six seven eight nine ten eleven twelve thirteen ".repeat(6);
    for width in [60, 76, 98] {
        let (mut cut, mut at) = (String::new(), 0);
        for word in words.split_whitespace() {
            if at > 0 && at + 1 + word.len() > width {
                cut += "\n";
                at = 0;
            } else if at > 0 {
                cut += " ";
                at += 1;
            }
            cut += word;
            at += word.len();
        }
        assert_eq!(unwrapped(&format!("{cut}\n\nBye"), false), format!("{}\n\nBye", words.trim()), "{width}");
    }
    let verse = "A line that somebody ended where they wanted to end it\nand another\nand one more that is about as long as the first one is";
    assert_eq!(unwrapped(verse, false), verse);
}

#[test]
fn what_is_long_has_an_end() {
    assert_eq!(tidy(&"ñ".repeat(SHOWN + 5)), ("ñ".repeat(SHOWN), true));
    assert_eq!(tidy(&"ñ".repeat(SHOWN)), ("ñ".repeat(SHOWN), false));
    let (lines, more) = tidy(&"a\n".repeat(LINES + 1));
    assert!(more && lines.lines().count() == LINES);
    // One that is as long as what is read of it is cut, and not in the middle of a letter.
    let raw = [&b"Content-Type: text/plain; charset=utf-8\r\n\r\n"[..], "ñ".repeat(CAP).as_bytes()].concat();
    let body = read(&raw[..CAP], &latin);
    assert!(body.more && body.cut);
    assert!(!told(65001, &"ñ".as_bytes()[..1], false, &latin).contains('\u{fffd}'));
    // A file that doesn't end there has no size, and the text before it is whole.
    let body = read([FULL.split("QUJD").next().unwrap(), &"QUJD".repeat(CAP / 4)].concat().get(..CAP).unwrap().as_bytes(), &latin);
    assert_eq!((body.text.lines().count(), body.more, body.files.len(), body.files[0].size, body.cut), (2, false, 1, None, true));
}

#[test]
fn parts_within_parts_and_many_of_them_have_an_end() {
    let deep: String = (0..5000).map(|n| format!("Content-Type: multipart/mixed; boundary=b{n}\r\n\r\n--b{n}\r\n")).collect();
    assert!(read(deep.as_bytes(), &latin).cut);
    // (Each inside itself.)
    assert!(read(format!("Content-Type: multipart/mixed; boundary=b\r\n\r\n{}", "--b\r\nContent-Type: multipart/mixed; boundary=b\r\n\r\n".repeat(4000)).as_bytes(), &latin).files.is_empty());
    let many = format!("Content-Type: multipart/mixed; boundary=b\r\n\r\n{}", "--b\r\nContent-Disposition: attachment\r\n\r\n".repeat(5000));
    assert_eq!(read(many.as_bytes(), &latin).files.len(), FILES);
    let raw = [b"\r\n".as_slice(), &b"<a \"".repeat(60_000)].concat();
    assert!(read(&[b"Content-Type: text/html\r\n", &raw[..]].concat(), &latin).text.is_empty());
}

/// Cut at every byte, and with each byte changed: it may say less, and no more.
#[test]
fn no_message_is_too_wrong() {
    let page = "Content-Type: text/html; charset=utf-8\r\n\r\n<style>a</style><p title='x'>¡Hola! &eacute;&#241;<br><!-- a --><li>b</li>";
    let mut seed = 1u32;
    for good in [FULL.as_bytes(), page.as_bytes()] {
        for at in 0..good.len() {
            _ = read(&good[..at], &latin);
            _ = read(&good[at..], &latin);
            let mut other = good.to_vec();
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            other[at] = (seed >> 24) as u8;
            _ = read(&other, &latin);
        }
    }
}

/// The same with noise made of what is looked for.
#[test]
fn noise_is_not_too_much() {
    const PIECES: [&str; 28] = ["\r\n", "\r\n\r\n", "--b", "--b--", "Content-Type: ", "multipart/mixed; boundary=b", "text/html", "text/plain; charset=big5", "Content-Disposition: attachment; filename*=", "utf-8''%", "%C3", "=C3", "=\r\n", "=", "\"", ";", "<", ">", "</", "<!--", "-->", "<script>", "<li", "&", "&#x", "&amp;", "ñ", "\u{202e}"];
    let mut seed = 7u32;
    for _ in 0..20_000 {
        let mut noise = String::from("Content-Type: ");
        for _ in 0..14 {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            noise += PIECES[(seed >> 16) as usize % PIECES.len()];
        }
        let body = read(noise.as_bytes(), &latin);
        assert!(!body.text.contains(header::hidden));
        _ = page(&noise);
    }
}
