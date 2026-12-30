use super::super::super::header::tests::latin;
use super::super::tests::Script;
use super::*;

const NOW: i64 = 1_797_868_506; // 21 Dec 2026 15:55:06 GMT
const KNOWN: Mark = Mark { valid: 7, last: 30 };

fn wants(told: &[u32]) -> Wants<'_> { Wants { now: NOW, decode: &latin, codes: true, told } }

fn header(id: u32, flags: &str, at: &str, subject: &str) -> String {
    let header = format!("From: Ana <ana@example.com>\r\nSubject: {subject}\r\nDate: Mon, 21 Dec 2026 09:55:00 -0600\r\n\r\n");
    format!("* 9 FETCH (UID {id} FLAGS ({flags}) INTERNALDATE \"{at}\" BODY[HEADER.FIELDS (FROM SUBJECT DATE)] {{{}}}\r\n{header})\r\n", header.len())
}

/// What a server says as it is signed in to and its inbox opened.
fn start(able: &str) -> Vec<String> {
    ["* OK hello\r\n".into(), "a1 OK in\r\n".into(), format!("* CAPABILITY IMAP4rev1 {able}\r\na2 OK\r\n"), "* 3 EXISTS\r\n* OK [UIDVALIDITY 7] ok\r\na3 OK\r\n".into()].to_vec()
}

fn script(says: &[String]) -> Script { Script::new(&says.iter().map(|s| &**s).collect::<Vec<_>>(), 40) }

fn begun(says: &[String], known: Option<Mark>, wants: &Wants) -> (Result<(Ear, News), Fail>, Script) {
    let mut wire = script(says);
    (begin(&mut wire, &["ana"], "p", known, wants), wire)
}

/// What a server answers to a search and to IDLE with nothing new, from that command on.
fn quiet(from: u32) -> [String; 2] { [format!("* SEARCH 30\r\na{from} OK\r\n"), "+ idling\r\n".into()] }

#[test]
fn what_was_there_the_first_time_is_not_told() {
    let mut says = start("IDLE");
    says.extend(["* SEARCH 30\r\na4 OK\r\n".into()]);
    says.extend(quiet(5));
    let (got, wire) = begun(&says, None, &wants(&[]));
    let (ear, news) = got.unwrap();
    assert_eq!((ear.mark, ear.idles, news), (KNOWN, true, News::default()));
    assert_eq!(wire.sent[1..], ["a2 CAPABILITY\r\n", "a3 EXAMINE INBOX\r\n", "a4 UID SEARCH *\r\n", "a5 UID SEARCH UID 31:*\r\n", "a6 IDLE\r\n"]);
}

#[test]
fn what_came_while_nobody_listened_is_told_if_it_is_still_unread() {
    let mut says = start("IDLE");
    says.push("* SEARCH 31 32 33\r\na4 OK\r\n".into());
    says.push([header(31, "", "20-Dec-2026 10:00:00 +0000", "one"), header(32, "\\Seen", "21-Dec-2026 10:00:00 +0000", "two"), header(33, "", " 1-Dec-2026 10:00:00 +0000", "Your code is 482913"), "a5 OK\r\n".into()].concat());
    says.push("+ idling\r\n".into());
    let (got, wire) = begun(&says, Some(KNOWN), &wants(&[]));
    let (ear, news) = got.unwrap();
    // (And nobody signs in with a code of another day.)
    assert_eq!(news.new.iter().map(|n| (n.message.id, &*n.message.subject, n.code.as_deref())).collect::<Vec<_>>(), [(31, "one", None), (33, "Your code is 482913", None)]);
    assert_eq!((ear.mark, news.new[0].message.at), (Mark { last: 33, ..KNOWN }, Some(1_797_760_800)));
    assert!(!wire.sent.iter().any(|s| s.contains("TEXT")));
}

#[test]
fn with_another_numbering_it_begins_anew() {
    let mut says = start("IDLE");
    says.push("* SEARCH 4\r\na4 OK\r\n".into());
    says.extend(["* SEARCH 4\r\na5 OK\r\n".into(), "+ idling\r\n".into()]);
    let (ear, news) = begun(&says, Some(Mark { valid: 6, last: 900 }), &wants(&[880])).0.unwrap();
    assert_eq!((ear.mark, news), (Mark { valid: 7, last: 4 }, News { new: Vec::new(), gone: vec![880] }));
}

#[test]
fn one_that_does_not_listen_is_left_at_once() {
    let mut says = start("UIDPLUS");
    says.push("* SEARCH 30\r\na4 OK\r\n".into());
    let (got, wire) = begun(&says, Some(KNOWN), &wants(&[]));
    assert!(!got.unwrap().0.idles && wire.sent.last().unwrap() == "z LOGOUT\r\n");
}

/// Listening, and then what the server says by itself and what it answers after.
fn listening(says: &[&str], told: &[u32], renew: bool) -> (Result<Option<News>, Fail>, Ear, Vec<String>) {
    let mut all = start("IDLE");
    all.extend(quiet(4));
    let (mut ear, _) = begun(&all, Some(KNOWN), &wants(&[])).0.unwrap();
    // (A line may have come only in part.)
    let mut wire = Script::new(says, if renew { 100 } else { 11 });
    let mut got = ear.turn(&mut wire, &wants(told), renew);
    for _ in 0..20 {
        if !matches!(got, Ok(None)) || wire.ready.is_empty() {
            break;
        }
        got = ear.turn(&mut wire, &wants(told), false);
    }
    (got, ear, wire.sent)
}

#[test]
fn one_that_comes_is_told_with_its_code() {
    let text = "Content-Type: text/plain; charset=utf-8\r\nContent-Transfer-Encoding: quoted-printable\r\n\r\n";
    let body = "Hi, Vera.\r\n\r\nYour verification code is: 48=\r\n2913\r\n";
    let says = [
        "* 4 EXISTS\r\n",
        "a5 OK done\r\n",
        "* SEARCH 31\r\na6 OK\r\n",
        &(header(31, "", "21-Dec-2026 15:54:00 +0000", "Sign in to Acme") + "a7 OK\r\n"),
        &format!("* 4 FETCH (UID 31 BODY[HEADER.FIELDS (CONTENT-TYPE CONTENT-TRANSFER-ENCODING)] {{{}}}\r\n{text} BODY[TEXT]<0> {{{}}}\r\n{body})\r\na8 OK\r\n", text.len(), body.len()),
        "+ idling\r\n",
    ];
    let (news, ear, sent) = listening(&says, &[], false);
    let news = news.unwrap().unwrap();
    assert_eq!((news.new[0].code.as_deref(), news.new.len(), ear.mark.last), (Some("482913"), 1, 31));
    // Nothing that could change a mailbox is ever sent.
    assert_eq!(sent, [
        "DONE\r\n",
        "a6 UID SEARCH UID 31:*\r\n",
        "a7 UID FETCH 31 (FLAGS INTERNALDATE BODY.PEEK[HEADER.FIELDS (FROM SUBJECT DATE)])\r\n",
        "a8 UID FETCH 31 (BODY.PEEK[HEADER.FIELDS (CONTENT-TYPE CONTENT-TRANSFER-ENCODING)] BODY.PEEK[TEXT]<0.32768>)\r\n",
        "a9 IDLE\r\n",
    ]);
}

#[test]
fn its_text_is_read_only_if_the_user_wants_the_codes() {
    let says = ["* 4 EXISTS\r\n", "a5 OK\r\n", "* SEARCH 31\r\na6 OK\r\n", &(header(31, "", "21-Dec-2026 15:54:00 +0000", "Your code is 482913") + "a7 OK\r\n"), "+ idling\r\n"];
    let mut all = start("IDLE");
    all.extend(quiet(4));
    let mut ear = begun(&all, Some(KNOWN), &wants(&[])).0.unwrap().0;
    let mut wire = Script::new(&says, 100);
    let news = ear.turn(&mut wire, &Wants { codes: false, ..wants(&[]) }, false).unwrap().unwrap();
    assert!(news.new[0].code.is_none() && !wire.sent.iter().any(|s| s.contains("TEXT")));
}

#[test]
fn a_word_to_say_that_it_is_there_is_nothing() {
    let (news, ear, sent) = listening(&["* OK Still here\r\n"], &[], false);
    assert!(news == Ok(None) && sent.is_empty() && ear.mark == KNOWN);
}

#[test]
fn one_read_elsewhere_or_gone_is_told_too() {
    let says = ["* 3 FETCH (FLAGS (\\Seen))\r\n", "a5 OK\r\n", "* SEARCH 30\r\na6 OK\r\n", "* 1 FETCH (UID 28 FLAGS (\\Seen))\r\n* 2 FETCH (UID 29 FLAGS ())\r\na7 OK\r\n", "+ idling\r\n"];
    let (news, _, sent) = listening(&says, &[28, 29, 30], false);
    assert_eq!(news.unwrap().unwrap(), News { new: Vec::new(), gone: vec![28, 30] });
    assert_eq!(sent[2], "a7 UID FETCH 28,29,30 (FLAGS)\r\n");
}

#[test]
fn renewed_it_listens_on_and_what_comes_meanwhile_is_not_missed() {
    // (The one that comes as it is asked to go on, and the one that comes as it says that it listens.)
    let says = ["", "a5 OK\r\n", "* SEARCH 30\r\n* 4 EXISTS\r\na6 OK\r\n", "+ idling\r\n", "a7 OK\r\n", "* SEARCH 31\r\na8 OK\r\n", &(header(31, "", "1-Dec-2026 15:54:00 +0000", "a") + "a9 OK\r\n"), "+ idling\r\n* 5 EXISTS\r\n", "a10 OK\r\n", "* SEARCH 32\r\na11 OK\r\n", &(header(32, "", "1-Dec-2026 15:54:00 +0000", "b") + "a12 OK\r\n"), "+ idling\r\n"];
    let (news, ear, sent) = listening(&says, &[], true);
    assert_eq!(news.unwrap().unwrap().new.iter().map(|n| n.message.id).collect::<Vec<_>>(), [31, 32]);
    assert!(ear.mark.last == 32 && sent.last().unwrap() == "a13 IDLE\r\n");
}

#[test]
fn a_line_that_ends_is_told_apart() {
    assert_eq!(listening(&["* BYE bye\r\n"], &[], false).0, Err(Fail::Busy));
    assert_eq!(listening(&[""], &[], false).0, Err(Fail::Offline));
    assert_eq!(listening(&["a5 OK\r\n"], &[], false).0, Err(Fail::Unexpected));
    assert_eq!(listening(&["", "a5 NO\r\n"], &[], true).0, Err(Fail::Unexpected));
}

#[test]
fn a_server_that_never_stops_is_left() {
    let mut all = start("IDLE");
    all.extend(quiet(4));
    let mut ear = begun(&all, Some(KNOWN), &wants(&[])).0.unwrap().0;
    let mut wire = Script::new(&[&"* OK x\r\n".repeat(TURNS as usize + 9)], 8);
    let heard = (0..).find_map(|n| ear.turn(&mut wire, &wants(&[]), false).err().map(|fail| (n, fail)));
    assert_eq!(heard, Some((TURNS, Fail::Unexpected)));
}

/// Everything it says cut at every byte, and with each byte changed: it may fail, and no more.
#[test]
fn nothing_it_says_is_too_wrong() {
    let good = ["* 4 EXISTS\r\n", "a5 OK\r\n", "* SEARCH 31\r\na6 OK\r\n", &(header(31, "", "21-Dec-2026 15:54:00 +0000", "a") + "a7 OK\r\n"), "* 4 FETCH (UID 31 BODY[HEADER.FIELDS (A)] {2}\r\n\r\n BODY[TEXT]<0> {4}\r\ncode)\r\na8 OK\r\n", "* 1 FETCH (UID 28 FLAGS ())\r\na9 OK\r\n", "+ idling\r\n"];
    let mut seed = 1u32;
    for turn in 0..good.len() {
        for at in 0..good[turn].len() {
            let mut says = good;
            says[turn] = &good[turn][..at];
            _ = listening(&says, &[28], false);
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let mut other = good[turn].to_string();
            other.replace_range(at..=at, char::from((seed >> 25) as u8).encode_utf8(&mut [0; 4]));
            let mut says = good;
            says[turn] = &other;
            _ = listening(&says, &[28], false);
        }
    }
}
