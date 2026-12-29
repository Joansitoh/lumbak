//! Hearing of the messages that come, as they come: IDLE (RFC 2177), where the server has it, on a line that stays open. It is asked
//! nothing while it is quiet: the server says when there is something, and then it is asked what ([`Ear::turn`]).
//!
//! As the rest of [`super`] it only looks: EXAMINE and BODY.PEEK, nothing that changes anything. How far a mailbox was told of is a
//! [`Mark`], two numbers, and all that is ever kept: what was there before the first time is never told, nor anything twice.
//!
//! Of a message that has only just come, and only if the user wants the codes of those shown (`Wants::codes`), the beginning of the
//! text is looked at for one ([`crate::code`]). The code goes with the message; the text is dropped right there.
use super::*;
use crate::code;

/// How many of the messages that came together are told at most: of more, the last ones.
const MOST: usize = 30;
/// What is read of the text of one that may bring a code, in bytes; of how many of them; and how old one can be, in seconds.
const TEXT: usize = 32 << 10;
const READ: usize = 5;
const JUST: i64 = 5 * 60;
/// How many times something is said from one renewal to the next, at most: a server that never stops is left.
const TURNS: u32 = 600;

/// Up to where a mailbox was told of: which numbering its messages have, and the last number.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Mark {
    pub valid: u32,
    pub last: u32,
}

/// A message that has come, and the code it brings to sign in with, if it does.
#[cfg_attr(test, derive(Debug, PartialEq))]
pub struct New {
    pub message: Message,
    pub code: Option<String>,
}

/// What there is to say of a mailbox.
#[derive(Default)]
#[cfg_attr(test, derive(Debug, PartialEq))]
pub struct News {
    /// In the order they came.
    pub new: Vec<New>,
    /// Of those told before (`Wants::told`), the ones that have been read since, or are gone.
    pub gone: Vec<u32>,
}

/// What whoever listens wants to know.
pub struct Wants<'a> {
    pub now: i64,
    pub decode: Decode<'a>,
    /// Whether a message that has just come may be looked at for a code.
    pub codes: bool,
    /// The numbers of those that were told and are still to be seen.
    pub told: &'a [u32],
}

/// A line on which the server says when something comes.
pub struct Ear {
    pub mark: Mark,
    /// It does, by itself. If not, the line is done with, and somebody has to begin again now and then.
    pub idles: bool,
    came: Vec<u8>,
    asked: u32,
    turns: u32,
}

/// Sign in, say what came after `known` (none, the first time: what there is is old), and listen from there on.
pub fn begin<'k>(wire: &mut dyn Wire, users: &[&str], key: impl Into<Key<'k>>, known: Option<Mark>, wants: &Wants) -> Result<(Ear, News), Fail> {
    let mut talk = Talk::new(wire);
    talk.greeted()?;
    talk.sign_in(users, key.into())?;
    let mut idles = false;
    talk.done("CAPABILITY", &mut |line| idles |= line.split(|b| *b == b' ').any(|word| word.eq_ignore_ascii_case(b"IDLE")))?;
    let (many, valid) = talk.enter("EXAMINE")?;
    // (Without a numbering there is no telling one message from another.)
    let valid = valid.ok_or(Fail::Unexpected)?;
    let mut news = News::default();
    let mut mark = match known.filter(|mark| mark.valid == valid) {
        Some(mark) => mark,
        None => {
            news.gone = wants.told.to_vec();
            Mark { valid, last: if many > 0 { talk.search("*", 1)?.last().copied().unwrap_or(0) } else { 0 } }
        }
    };
    let told = if news.gone.is_empty() { wants.told } else { &[] };
    let wants = &Wants { told, ..*wants };
    if idles {
        settle(&mut talk, &mut mark, wants, &mut news)?;
    } else {
        look(&mut talk, &mut mark, wants, &mut news)?;
        talk.leave();
    }
    let (came, asked) = (std::mem::take(&mut talk.came), talk.asked);
    Ok((Ear { mark, idles, came, asked, turns: 0 }, news))
}

impl Ear {
    /// The server has said something; or it hasn't for long, and it is asked to go on (`renew`), for some hang up on one that is
    /// quiet, and to know that it is there. None: it was nothing.
    pub fn turn(&mut self, wire: &mut dyn Wire, wants: &Wants, renew: bool) -> Result<Option<News>, Fail> {
        self.turns = if renew { 0 } else { self.turns + 1 };
        if self.turns > TURNS {
            return Err(Fail::Unexpected);
        }
        let mut talk = Talk { came: std::mem::take(&mut self.came), asked: self.asked, ..Talk::new(wire) };
        if !renew {
            talk.wire.receive(&mut talk.came)?;
            if !talk.overheard()? {
                self.came = talk.came;
                return Ok(None);
            }
        }
        talk.stop()?;
        let mut news = News::default();
        settle(&mut talk, &mut self.mark, wants, &mut news)?;
        (self.came, self.asked) = (talk.came, talk.asked);
        Ok(Some(news))
    }
}

/// See what is new and go on listening; again, if more was said meanwhile.
fn settle(talk: &mut Talk, mark: &mut Mark, wants: &Wants, news: &mut News) -> Result<(), Fail> {
    for again in [true, true, false] {
        talk.grew = false;
        look(talk, mark, wants, news)?;
        talk.idle()?;
        // (What is said in the last one waits for the next thing said, or for the next renewal.)
        if !(talk.overheard()? || talk.grew) || !again {
            break;
        }
        talk.stop()?;
    }
    Ok(())
}

/// What came after the mark, which goes on to the last one; and which of those told aren't to be seen any more.
fn look(talk: &mut Talk, mark: &mut Mark, wants: &Wants, news: &mut News) -> Result<(), Fail> {
    // (With nothing after it, `*` is still the last one there is.)
    let mut ids = talk.search(&format!("UID {}:*", mark.last.saturating_add(1)), MOST)?;
    ids.retain(|id| *id > mark.last);
    let mut new = BTreeMap::new();
    if let Some(last) = ids.last() {
        talk.done(&format!("UID FETCH {} (FLAGS INTERNALDATE BODY.PEEK[HEADER.FIELDS (FROM SUBJECT DATE)])", list(&ids)), &mut |line| {
            if let Some(Said { id: Some(id), unread: Some(true), at, raw: Some(raw), .. }) = said(line) && ids.contains(&id) {
                let h = header::read(&raw, wants.decode);
                let just = at.is_some_and(|at| (at - wants.now).abs() <= JUST);
                new.insert(id, (Message { id, from: h.from, address: h.address, subject: h.subject, at: Some(at.or(h.at).unwrap_or(wants.now).min(wants.now)), unread: true, older: false }, just));
            }
        })?;
        mark.last = *last;
    }
    let codes: Vec<u32> = new.iter().rev().filter(|(_, (_, just))| wants.codes && *just).map(|(id, _)| *id).take(READ).collect();
    for (id, (message, _)) in new {
        let code = if codes.contains(&id) { code_of(talk, &message, wants.decode)? } else { None };
        news.new.push(New { message, code });
    }
    if !wants.told.is_empty() {
        let mut still = Vec::new();
        talk.done(&format!("UID FETCH {} (FLAGS)", list(wants.told)), &mut |line| {
            if let Some(Said { id: Some(id), unread: Some(true), .. }) = said(line) {
                still.push(id);
            }
        })?;
        news.gone.extend(wants.told.iter().filter(|id| !still.contains(id)));
    }
    Ok(())
}

/// The code in the subject of that message or, with none there, in the beginning of its text, which is asked for and dropped here.
fn code_of(talk: &mut Talk, message: &Message, decode: Decode) -> Result<Option<String>, Fail> {
    if let Some(code) = code::of("", &message.subject) {
        return Ok(Some(code));
    }
    let mut found = None;
    // (Of the header, what the text is read by; the rest of one can be as long as the text.)
    talk.done(&format!("UID FETCH {} (BODY.PEEK[HEADER.FIELDS (CONTENT-TYPE CONTENT-TRANSFER-ENCODING)] BODY.PEEK[TEXT]<0.{TEXT}>)", message.id), &mut |line| {
        if let Some(Said { id: Some(id), raw: Some(head), text: Some(text), .. }) = said(line) && id == message.id {
            found = code::in_mail(&message.subject, &body::read(&[head, text].concat(), decode).text);
        }
    })?;
    Ok(found)
}

fn list(ids: &[u32]) -> String { ids.iter().map(u32::to_string).collect::<Vec<_>>().join(",") }

impl Talk<'_> {
    /// From here on the server says what happens, until [`Talk::stop`].
    fn idle(&mut self) -> Result<(), Fail> {
        self.asked += 1;
        self.wire.send(format!("a{} IDLE\r\n", self.asked).as_bytes())?;
        loop {
            let line = self.next()?;
            match word(&line) {
                (b"+", _) => return Ok(()),
                (b"*", rest) => self.hears(rest)?,
                _ => return Err(Fail::Unexpected),
            }
        }
    }

    fn stop(&mut self) -> Result<(), Fail> {
        self.wire.send(b"DONE\r\n")?;
        match self.say(&format!("a{}", self.asked), &mut [], &mut |_| {})? {
            End::Done => Ok(()),
            End::NotNow => Err(Fail::Busy),
            End::Shut => Err(Fail::Shut),
            End::No | End::Bad => Err(Fail::Unexpected),
        }
    }

    /// Whether anything in what has come already, while it listens, is worth asking about.
    fn overheard(&mut self) -> Result<bool, Fail> {
        let mut any = false;
        while let Some(long) = whole(&self.came, self.piece)? {
            let line: Vec<u8> = self.came.drain(..long).collect();
            let (start, rest) = word(&line);
            if start != b"*" {
                return Err(Fail::Unexpected);
            }
            self.hears(rest)?;
            // (`* OK Still here`: some say so every minute or two.)
            any |= !word(rest).0.eq_ignore_ascii_case(b"OK");
        }
        Ok(any)
    }

    fn hears(&mut self, rest: &[u8]) -> Result<(), Fail> {
        self.grew |= exist(rest).is_some();
        if word(rest).0.eq_ignore_ascii_case(b"BYE") { Err(Fail::Busy) } else { Ok(()) }
    }
}

/// (A made-up server; nothing here opens a connection.)
#[cfg(test)]
mod tests {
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
}
