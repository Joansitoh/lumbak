//! What is asked of a mail server, and what its answers mean: IMAP (RFC 3501), the little of it that reading the last
//! messages takes. The server's end is a [`Wire`], so that all of this is tried without a network.
//!
//! To read it the mailbox is opened with EXAMINE, in which nothing can be changed, and the headers are read with BODY.PEEK, which marks
//! nothing as read. Only [`change`] opens it to write, for what the user does to one message. Of a list only `From`, `Subject`, `Date` and the flags are asked for ([`read`]); and of the one message that the
//! user opens, its beginning ([`open`]). Hearing of the ones that come as they come is [`ear`]'s.
use crate::line_up::LineUp;
use super::body::{self, Body, CAP};
use super::header::{self, Decode};
use super::{Change, Fail, Inbox, Message, wipe};
use crate::lumbi::wire::base64;
use std::borrow::Cow;
use std::collections::BTreeMap;

pub mod ear;

/// The server's end of the line.
pub trait Wire {
    fn send(&mut self, bytes: &[u8]) -> Result<(), Fail>;
    /// Wait for more, and put it after what there is: at least a byte, or it failed.
    fn receive(&mut self, into: &mut Vec<u8>) -> Result<(), Fail>;
}

/// What a mailbox is signed in to with.
#[derive(Clone, Copy)]
pub enum Key<'a> {
    Password(&'a str),
    /// What Microsoft's page gave, for a while (XOAUTH2).
    Token(&'a str),
}

impl<'a> From<&'a str> for Key<'a> {
    fn from(password: &'a str) -> Self { Key::Password(password) }
}

/// How many of the last messages are read, and how many of the last unread ones.
const LAST: u32 = 30;
const UNREAD: usize = 30;
/// Unread ones are looked for among all, unless they are more than these: then among as many of the last messages.
const LOOKED: u32 = 5000;

/// The ceilings of what a server says: a line (one has the numbers of [`LOOKED`] messages), a piece that says its own length
/// (a message's three lines; of the one that is opened, [`CAP`]), one answer, and all of them together.
const LINE: usize = 64 << 10;
const PIECE: usize = 64 << 10;
const ANSWER: usize = CAP + PIECE;
const ALL: usize = 2 << 20;
/// Of an address or a password, in bytes; and room for a command that has both, with each of them escaped.
const LONG: usize = 512;
const ROOM: usize = 2048 + 64;

/// The server is there and it is one of mail: all that is asked of one whose name is a guess, before any password.
pub fn greets(wire: &mut dyn Wire) -> Result<(), Fail> { Talk::new(wire).greeted() }

/// The last messages of the inbox and its last unread ones, signed in as the first of `users` that is taken. `now`, in
/// seconds since 1970, is what no message can be from after.
pub fn read<'k>(wire: &mut dyn Wire, users: &[&str], key: impl Into<Key<'k>>, now: i64, decode: Decode) -> Result<Inbox, Fail> {
    let mut talk = Talk::new(wire);
    talk.greeted()?;
    talk.sign_in(users, key.into())?;
    let mut unread = None;
    talk.done("STATUS INBOX (UNSEEN)", &mut |line| unread = unseen(line).or(unread))?;
    let unread = unread.ok_or(Fail::Unexpected)?;
    let (many, valid) = talk.enter("EXAMINE")?;
    // Those to be read, by the server's number, and whether each is there only because it is unread.
    let mut wanted = BTreeMap::new();
    let from = |last: u32| many.saturating_sub(last - 1).max(1);
    if many > 0 && unread > 0 {
        let from = if unread > LOOKED { from(LOOKED) } else { 1 };
        wanted.extend(talk.search(&format!("{from}:* UNSEEN"), UNREAD)?.into_iter().map(|id| (id, true)));
    }
    if many > 0 {
        wanted.extend(talk.search(&format!("{}:*", from(LAST)), LAST as usize)?.into_iter().map(|id| (id, false)));
    }
    let mut messages = BTreeMap::new();
    if !wanted.is_empty() {
        let ids: Vec<String> = wanted.keys().map(u32::to_string).collect();
        let ask = format!("UID FETCH {} (FLAGS BODY.PEEK[HEADER.FIELDS (FROM SUBJECT DATE)])", ids.join(","));
        talk.done(&ask, &mut |line| {
            // (Only what was asked for: how many come isn't the server's to say.)
            if let Some((id, unread, raw)) = fetched(line) && let Some(older) = wanted.get(&id) {
                let h = header::read(&raw, decode);
                messages.insert(id, Message { id, from: h.from, address: h.address, subject: h.subject, at: h.at, unread, older: *older });
            }
        })?;
    }
    talk.leave();
    let mut messages: Vec<Message> = messages.into_values().collect();
    settle(&mut messages, now);
    let seen = messages.iter().filter(|m| m.unread).count() as u32;
    Ok(Inbox { messages, unread: unread.max(seen), valid })
}

/// What that message says, by its number in the numbering `valid`: only its beginning is asked for, and it stays unread if it was.
pub fn open<'k>(wire: &mut dyn Wire, users: &[&str], key: impl Into<Key<'k>>, (valid, id): (Option<u32>, u32), decode: Decode) -> Result<Body, Fail> {
    let mut talk = Talk::new(wire);
    talk.greeted()?;
    talk.sign_in(users, key.into())?;
    if talk.enter("EXAMINE")?.1 != valid {
        return Err(Fail::Gone);
    }
    let mut came = None;
    talk.piece = CAP;
    talk.done(&format!("UID FETCH {id} (FLAGS BODY.PEEK[]<0.{CAP}>)"), &mut |line| {
        if let Some((_, _, raw)) = fetched(line).filter(|f| f.0 == id) {
            came = Some(body::read(&raw, decode));
        }
    })?;
    talk.leave();
    came.ok_or(Fail::Gone)
}

/// The user does that to the message with that number in the numbering `valid`. It is marked, or goes to another folder: nothing here deletes.
// ponytail: a server that can't MOVE (RFC 6851, all the big ones do) refuses, and it is said. By COPY and a mark, if anybody has one.
pub fn change<'k>(wire: &mut dyn Wire, users: &[&str], key: impl Into<Key<'k>>, (valid, id): (Option<u32>, u32), what: Change) -> Result<(), Fail> {
    let mut talk = Talk::new(wire);
    talk.greeted()?;
    talk.sign_in(users, key.into())?;
    let does = match what {
        Change::Seen(seen) => format!("UID STORE {id} {}FLAGS.SILENT (\\Seen)", if seen { '+' } else { '-' }),
        Change::Bin => format!("UID MOVE {id} {}", talk.folder(&["\\Trash"], &["trash", "deleted messages", "deleted items", "deleted", "bin", "papelera", "elementos eliminados"])?),
        // (Where one mailbox has them all, that is where one is when it is nowhere else.)
        Change::Archive => format!("UID MOVE {id} {}", talk.folder(&["\\Archive", "\\All"], &["archive", "archives", "archivo", "archivar", "arquivo morto"])?),
    };
    // (With no numbering, or another, that number may be another message's.)
    if valid.is_none() || talk.enter("SELECT")?.1 != valid {
        return Err(Fail::Gone);
    }
    talk.done(&does, &mut |_| {})?;
    talk.leave();
    Ok(())
}

/// The date is the sender's to write, and one from the future would stay above all others. One that can't be goes by the
/// messages that came before it, or after if it is the first.
fn settle(messages: &mut [Message], now: i64) {
    const DAY: i64 = 86400;
    let good = |at: Option<i64>| at.filter(|at| *at <= now + DAY).map(|at| at.min(now));
    let mut last = messages.iter().find_map(|m| good(m.at));
    for m in messages {
        last = good(m.at).or(last);
        m.at = last;
    }
}

/// How a command ended.
#[derive(PartialEq)]
enum End {
    Done,
    No,
    /// No, but not for good.
    NotNow,
    Bad,
    /// It knows who it is, and there is no mailbox for them.
    Shut,
}

struct Talk<'a> {
    wire: &'a mut dyn Wire,
    came: Vec<u8>,
    /// All that has come so far, in bytes.
    all: usize,
    asked: u32,
    /// How long a piece can be.
    piece: usize,
    /// It was said by the way that there are more messages.
    grew: bool,
}

impl<'a> Talk<'a> {
    fn new(wire: &'a mut dyn Wire) -> Self { Talk { wire, came: Vec::new(), all: 0, asked: 0, piece: PIECE, grew: false } }

    /// The next thing the server says, whole.
    fn next(&mut self) -> Result<Vec<u8>, Fail> {
        loop {
            if let Some(long) = whole(&self.came, self.piece)? {
                return Ok(self.came.drain(..long).collect());
            }
            let had = self.came.len();
            self.wire.receive(&mut self.came)?;
            let new = self.came.len().saturating_sub(had);
            self.all += new;
            if new == 0 || self.all > ALL {
                return Err(if new == 0 { Fail::Offline } else { Fail::Unexpected });
            }
        }
    }

    fn greeted(&mut self) -> Result<(), Fail> {
        let line = self.next()?;
        let (start, rest) = word(&line);
        match &*word(rest).0.to_ascii_uppercase() {
            b"OK" if start == b"*" => Ok(()),
            b"BYE" if start == b"*" => Err(Fail::Busy),
            _ => Err(Fail::Unexpected),
        }
    }

    /// Ask for something, in one part or in several (the server is to say that it waits for each but the first), and hear all it
    /// says until it is done.
    fn ask(&mut self, mut parts: Vec<Vec<u8>>, each: &mut dyn FnMut(&[u8])) -> Result<End, Fail> {
        self.asked += 1;
        let tag = format!("a{}", self.asked);
        let done = self.say(&tag, &mut parts, each);
        // (There may be a password among them.)
        parts.iter_mut().for_each(|p| wipe(p));
        done
    }

    fn say(&mut self, tag: &str, parts: &mut [Vec<u8>], each: &mut dyn FnMut(&[u8])) -> Result<End, Fail> {
        let mut parts = parts.iter_mut();
        if let Some(first) = parts.next() {
            first.splice(0..0, format!("{tag} ").into_bytes());
            self.wire.send(first)?;
        }
        loop {
            let line = self.next()?;
            let (start, rest) = word(&line);
            if start == b"+" {
                self.wire.send(parts.next().ok_or(Fail::Unexpected)?)?;
            } else if start == b"*" {
                if word(rest).0.eq_ignore_ascii_case(b"BYE") {
                    return Err(Fail::Busy);
                }
                self.grew |= exist(rest).is_some();
                each(rest);
            } else if start == tag.as_bytes() {
                let (end, why) = word(rest);
                return match &*end.to_ascii_uppercase() {
                    b"OK" => Ok(End::Done),
                    b"NO" | b"BAD" if shut(why) => Ok(End::Shut),
                    b"NO" if later(why) => Ok(End::NotNow),
                    b"NO" => Ok(End::No),
                    b"BAD" => Ok(End::Bad),
                    _ => Err(Fail::Unexpected),
                };
            } else {
                return Err(Fail::Unexpected);
            }
        }
    }

    /// The same of what must go well.
    fn done(&mut self, command: &str, each: &mut dyn FnMut(&[u8])) -> Result<(), Fail> {
        match self.ask(vec![format!("{command}\r\n").into_bytes()], each)? {
            End::Done => Ok(()),
            End::NotNow => Err(Fail::Busy),
            End::Shut => Err(Fail::Shut),
            End::No | End::Bad => Err(Fail::Unexpected),
        }
    }

    fn sign_in(&mut self, users: &[&str], key: Key) -> Result<(), Fail> {
        for user in users {
            let asks = match key {
                Key::Password(password) => login(user, password),
                Key::Token(token) => bearer(user, token),
            };
            match self.ask(asks.ok_or(Fail::Rejected)?, &mut |_| {})? {
                End::Done => return Ok(()),
                End::No => {}
                End::NotNow => return Err(Fail::Busy),
                End::Shut => return Err(Fail::Shut),
                End::Bad => return Err(Fail::Unexpected),
            }
        }
        Err(Fail::Rejected)
    }

    /// The inbox, opened only to be read (`EXAMINE`) or not (`SELECT`): how many messages it has, and which their numbering is.
    fn enter(&mut self, by: &str) -> Result<(u32, Option<u32>), Fail> {
        let (mut many, mut valid) = (0, None);
        self.done(&format!("{by} INBOX"), &mut |line| {
            many = exist(line).unwrap_or(many);
            valid = numbering(line).or(valid);
        })?;
        Ok((many, valid))
    }

    /// The folder that the server says is for that, the first there is; or the one that is called so. As it goes in a command.
    fn folder(&mut self, marks: &[&str], names: &[&str]) -> Result<String, Fail> {
        // (The lower, the better.)
        let mut best: Option<(usize, String)> = None;
        self.done("LIST \"\" \"*\"", &mut |line| {
            let Some((has, name)) = listed(line) else { return };
            let last = name.rsplit(['/', '.', '\\']).next().unwrap_or_default().to_ascii_lowercase();
            let marked = marks.iter().position(|mark| has.iter().any(|h| h.eq_ignore_ascii_case(mark)));
            let rank = marked.or_else(|| Some(marks.len() + names.iter().position(|one| *one == last)?));
            if let Some(rank) = rank && best.as_ref().is_none_or(|(had, _)| rank < *had) {
                best = Some((rank, name));
            }
        })?;
        let (_, name) = best.ok_or(Fail::Unexpected)?;
        Ok(format!("\"{}\"", name.replace('\\', "\\\\").replace('"', "\\\"")))
    }

    /// (It would close by itself; nobody waits for its goodbye.)
    fn leave(&mut self) { _ = self.wire.send(b"z LOGOUT\r\n"); }

    /// The numbers of the last messages that are so, `most` of them.
    fn search(&mut self, what: &str, most: usize) -> Result<Vec<u32>, Fail> {
        let mut ids = Vec::new();
        self.done(&format!("UID SEARCH {what}"), &mut |line| {
            let (kind, rest) = word(line);
            if kind.eq_ignore_ascii_case(b"SEARCH") {
                ids.extend(rest.split(|b| b.is_ascii_whitespace()).filter_map(number));
            }
        })?;
        ids.line_up();
        ids.dedup();
        Ok(ids.split_off(ids.len().saturating_sub(most)))
    }
}

/// The command to sign in, in as many parts as it is sent in. None: what is in it can't be a name or a password, and could end
/// the command and begin another.
fn login(user: &str, password: &str) -> Option<Vec<Vec<u8>>> {
    // (Room for all of it from the start: growing would leave a copy of the password behind.)
    let part = |start: &[u8]| {
        let mut part = Vec::with_capacity(ROOM);
        part.extend_from_slice(start);
        part
    };
    let mut parts = vec![part(b"LOGIN")];
    for text in [user, password] {
        if text.is_empty() || text.len() > LONG || text.bytes().any(|b| matches!(b, 0 | b'\r' | b'\n')) {
            return None;
        }
        let last = parts.last_mut()?;
        if text.bytes().all(|b| matches!(b, b' '..=b'~')) {
            last.extend_from_slice(b" \"");
            for b in text.bytes() {
                if matches!(b, b'"' | b'\\') {
                    last.push(b'\\');
                }
                last.push(b);
            }
            last.push(b'"');
        } else {
            // What isn't plain goes by its length.
            last.extend_from_slice(format!(" {{{}}}\r\n", text.len()).as_bytes());
            parts.push(part(text.as_bytes()));
        }
    }
    parts.last_mut()?.extend_from_slice(b"\r\n");
    Some(parts)
}

/// The same with a token (XOAUTH2), all of it in the command, as Microsoft's server takes it (SASL-IR). One that isn't taken may be told why, and
/// waits for an empty line before it says no: that is the second part. None: as in [`login`].
/// <https://learn.microsoft.com/exchange/client-developer/legacy-protocols/how-to-authenticate-an-imap-pop-smtp-application-by-using-oauth#sasl-xoauth2>
fn bearer(user: &str, token: &str) -> Option<Vec<Vec<u8>>> {
    const START: &[u8] = b"AUTHENTICATE XOAUTH2 ";
    let plain = |text: &str, most: usize| (1..=most).contains(&text.len()) && text.bytes().all(|b| b.is_ascii_graphic());
    if !plain(user, LONG) || !plain(token, crate::back::LONG) {
        return None;
    }
    let mut both = ["user=", user, "\x01auth=Bearer ", token, "\x01\x01"].concat().into_bytes();
    let mut text = base64(&both).into_bytes();
    wipe(&mut both);
    // (With room for the command's number too: growing would leave a copy behind.)
    let mut command = Vec::with_capacity(START.len() + text.len() + 16);
    for part in [START, &text[..], &b"\r\n"[..]] {
        command.extend_from_slice(part);
    }
    wipe(&mut text);
    Some(vec![command, b"\r\n".to_vec()])
}

/// How long the first thing said there is: a line, with the pieces in it that say their own length, each `most` at most. None: it
/// hasn't all come.
fn whole(bytes: &[u8], most: usize) -> Result<Option<usize>, Fail> {
    let mut at = 0;
    loop {
        let rest = bytes.get(at..).unwrap_or_default();
        let end = rest.windows(2).take(LINE).position(|w| w == b"\r\n");
        let Some(end) = end else { return if rest.len() > LINE { Err(Fail::Unexpected) } else { Ok(None) } };
        let piece = piece(&rest[..end]);
        at += end + 2;
        match piece {
            None => return Ok(Some(at)),
            Some(long) if long > most || at + long > ANSWER => return Err(Fail::Unexpected),
            Some(long) => at += long,
        }
    }
}

/// How long the piece is that comes after a line that ends in `{123}`.
fn piece(line: &[u8]) -> Option<usize> {
    let line = line.strip_suffix(b"}")?;
    let digits = &line[line.iter().rposition(|b| *b == b'{')? + 1..];
    (!digits.is_empty() && digits.iter().all(u8::is_ascii_digit)).then(|| std::str::from_utf8(digits).ok()?.parse().ok()).map(|n| n.unwrap_or(usize::MAX))
}

/// The first word, and what comes after it.
fn word(line: &[u8]) -> (&[u8], &[u8]) {
    let line = line.trim_ascii();
    let end = line.iter().position(|b| *b == b' ').unwrap_or(line.len());
    (&line[..end], line[end..].trim_ascii_start())
}

fn number(text: &[u8]) -> Option<u32> {
    text.iter().all(u8::is_ascii_digit).then(|| std::str::from_utf8(text).ok()?.parse().ok()).flatten()
}

/// The reason of a no is one that passes (RFC 5530).
fn later(why: &[u8]) -> bool {
    let code = why.strip_prefix(b"[").and_then(|w| w.split(|b| matches!(b, b']' | b' ')).next()).unwrap_or_default();
    [&b"UNAVAILABLE"[..], b"INUSE", b"LIMIT", b"SERVERBUG"].iter().any(|c| code.eq_ignore_ascii_case(c))
}

/// `BAD User is authenticated but not connected.`: what Microsoft's says where IMAP is off, once signed in.
fn shut(why: &[u8]) -> bool {
    const SAID: &[u8] = b"authenticated but not connected";
    why.windows(SAID.len()).any(|w| w.eq_ignore_ascii_case(SAID))
}

/// `172 EXISTS`.
fn exist(line: &[u8]) -> Option<u32> {
    let (many, what) = word(line);
    number(many).filter(|_| word(what).0.eq_ignore_ascii_case(b"EXISTS"))
}

/// `OK [UIDVALIDITY 3857529045] ok`.
fn numbering(line: &[u8]) -> Option<u32> {
    let (name, number_of) = word(word(line).1.strip_prefix(b"[")?);
    let end = number_of.iter().position(|b| *b == b']')?;
    number(&number_of[..end]).filter(|_| name.eq_ignore_ascii_case(b"UIDVALIDITY"))
}

#[derive(Debug, PartialEq)]
enum Token<'a> {
    Open,
    Close,
    Word(&'a [u8]),
    Text(Cow<'a, [u8]>),
}

/// An answer in its parts, one after another: nothing is built of what is inside what, so no depth is too much.
struct Tokens<'a>(&'a [u8]);

impl<'a> Iterator for Tokens<'a> {
    type Item = Token<'a>;

    fn next(&mut self) -> Option<Token<'a>> {
        let line = self.0.trim_ascii_start();
        let (token, rest) = match line.first()? {
            b'(' => (Token::Open, &line[1..]),
            b')' => (Token::Close, &line[1..]),
            b'"' => {
                let (mut text, mut at) = (Vec::new(), 1);
                loop {
                    match line.get(at)? {
                        b'"' => break,
                        b'\\' => {
                            text.push(*line.get(at + 1)?);
                            at += 2;
                        }
                        b => {
                            text.push(*b);
                            at += 1;
                        }
                    }
                }
                (Token::Text(text.into()), &line[at + 1..])
            }
            b'{' => {
                let end = line.windows(2).position(|w| w == b"\r\n")?;
                let from = end + 2;
                let to = from.checked_add(piece(&line[..end])?)?;
                (Token::Text(line.get(from..to)?.into()), &line[to..])
            }
            _ => {
                // (What is in brackets is of the word: `BODY[HEADER.FIELDS (FROM)]`.)
                let mut inside = false;
                let end = line.iter().position(|b| {
                    match b {
                        b'[' => inside = true,
                        b']' => inside = false,
                        _ => {}
                    }
                    !inside && (b.is_ascii_whitespace() || matches!(b, b'(' | b')' | b'"'))
                });
                line.split_at_checked(end.unwrap_or(line.len())).map(|(word, rest)| (Token::Word(word), rest))?
            }
        };
        self.0 = rest;
        Some(token)
    }
}

/// `LIST (\HasNoChildren \Trash) "/" "[Gmail]/Trash"`: what is said of a folder, and its name. None: it is something else, it can't be gone into, or
/// its name can't be said back in a line.
fn listed(line: &[u8]) -> Option<(Vec<String>, String)> {
    let mut tokens = Tokens(line);
    tokens.next().filter(|t| is(t, b"LIST"))?;
    tokens.next().filter(|t| *t == Token::Open)?;
    let mut has = Vec::new();
    while let Token::Word(mark) = tokens.next()? {
        has.push(String::from_utf8_lossy(mark).into_owned());
    }
    let name = match tokens.nth(1)? {
        Token::Text(name) => name.into_owned(),
        Token::Word(name) => name.to_vec(),
        _ => return None,
    };
    let goes = !name.is_empty() && name.len() <= LONG && name.iter().all(|b| matches!(b, b' '..=b'~')) && !has.iter().any(|h| h.eq_ignore_ascii_case("\\Noselect") || h.eq_ignore_ascii_case("\\NonExistent"));
    Some((has, String::from_utf8(name).ok()?)).filter(|_| goes)
}

/// `STATUS INBOX (UNSEEN 4)`.
fn unseen(line: &[u8]) -> Option<u32> {
    let mut tokens = Tokens(line);
    tokens.next().filter(|t| is(t, b"STATUS"))?;
    tokens.find(|t| is(t, b"UNSEEN"))?;
    if let Token::Word(many) = tokens.next()? { number(many) } else { None }
}

fn is(token: &Token, word: &[u8]) -> bool { matches!(token, Token::Word(w) if w.eq_ignore_ascii_case(word)) }

/// `12 FETCH (UID 5 FLAGS (\Seen) BODY[…] {60}…)`: the message's number, whether it is unread, and its header. None: it is
/// something else, or it says less (a server may tell of flags that nobody asked about).
fn fetched(line: &[u8]) -> Option<(u32, bool, Cow<'_, [u8]>)> {
    let said = said(line)?;
    Some((said.id?, said.unread?, said.raw?))
}

/// What a FETCH says of a message, of all that may be asked for.
#[derive(Default)]
struct Said<'a> {
    id: Option<u32>,
    unread: Option<bool>,
    /// When its server had it, in seconds since 1970.
    at: Option<i64>,
    /// Its header or some of it, or all of it; and its text alone.
    raw: Option<Cow<'a, [u8]>>,
    text: Option<Cow<'a, [u8]>>,
}

fn said(line: &[u8]) -> Option<Said<'_>> {
    let mut tokens = Tokens(line);
    tokens.nth(1).filter(|t| is(t, b"FETCH"))?;
    tokens.next().filter(|t| *t == Token::Open)?;
    let mut all = Said::default();
    let starts = |key: &[u8], with: &[u8]| key.get(..with.len()).is_some_and(|k| k.eq_ignore_ascii_case(with));
    while let Token::Word(key) = tokens.next()? {
        match tokens.next()? {
            Token::Open => {
                let (mut depth, mut seen) = (1, false);
                while depth > 0 {
                    match tokens.next()? {
                        Token::Open => depth += 1,
                        Token::Close => depth -= 1,
                        t => seen |= is(&t, b"\\Seen"),
                    }
                }
                if key.eq_ignore_ascii_case(b"FLAGS") {
                    all.unread = Some(!seen);
                }
            }
            Token::Word(n) if key.eq_ignore_ascii_case(b"UID") => all.id = number(n),
            // (`17-Jul-2026 02:44:25 -0700`: as in a header, but for its lines.)
            Token::Text(at) if key.eq_ignore_ascii_case(b"INTERNALDATE") => all.at = header::date(&String::from_utf8_lossy(&at).replacen('-', " ", 2)),
            Token::Text(text) if starts(key, b"BODY[TEXT]") => all.text = Some(text),
            Token::Text(text) if starts(key, b"BODY[") => all.raw = Some(text),
            _ => {}
        }
    }
    Some(all)
}

#[cfg(test)]
mod tests {
    use super::super::header::tests::latin;
    use super::*;

    const NOW: i64 = 1_797_868_506;

    /// A server that says what it has after each thing it is sent (the first, before any), some bytes at a time; and what it
    /// was sent.
    pub(super) struct Script {
        says: Vec<Vec<u8>>,
        pub(super) ready: Vec<u8>,
        by: usize,
        pub(super) sent: Vec<String>,
    }

    impl Script {
        pub(super) fn new(says: &[&str], by: usize) -> Script {
            let mut says: Vec<Vec<u8>> = says.iter().map(|s| s.as_bytes().to_vec()).collect();
            Script { ready: says.remove(0), says, by, sent: Vec::new() }
        }
    }

    impl Wire for Script {
        fn send(&mut self, bytes: &[u8]) -> Result<(), Fail> {
            self.sent.push(String::from_utf8_lossy(bytes).into_owned());
            if !self.says.is_empty() {
                self.ready.extend(self.says.remove(0));
            }
            Ok(())
        }
        fn receive(&mut self, into: &mut Vec<u8>) -> Result<(), Fail> {
            if self.ready.is_empty() {
                return Err(Fail::Offline);
            }
            into.extend(self.ready.drain(..self.by.min(self.ready.len())));
            Ok(())
        }
    }

    fn message(n: u32, id: u32, flags: &str, header: &str) -> String {
        format!("* {n} FETCH (UID {id} FLAGS ({flags}) BODY[HEADER.FIELDS (FROM SUBJECT DATE)] {{{}}}\r\n{header})\r\n", header.len())
    }

    /// A whole conversation, of a mailbox of three with two unread.
    fn talk() -> Vec<String> {
        let fetch = [
            message(3, 30, "", "From: Ana <ana@example.com>\r\nSubject: =?utf-8?Q?=C2=A1Hola!?=\r\nDate: Mon, 21 Dec 2026 09:55:00 -0600\r\n\r\n"),
            message(1, 10, "", "From: b@example.com\r\nSubject: (a \"b\") {3}\r\nDate: 1 Dec 2026 00:00 GMT\r\n\r\n"),
            message(2, 20, "\\Answered \\Seen", "Subject: c\r\n\r\n"),
            message(9, 99, "", "Subject: nobody asked for it\r\n\r\n"),
            "* 2 FETCH (FLAGS (\\Seen))\r\na6 OK done\r\n".to_string(),
        ]
        .concat();
        ["* OK ready\r\n", "* CAPABILITY IMAP4rev1\r\na1 OK in\r\n", "* STATUS \"INBOX\" (UNSEEN 2)\r\na2 OK\r\n", "* FLAGS (\\Seen)\r\n* 3 EXISTS\r\n* OK [UIDVALIDITY 1] ok\r\na3 OK [READ-ONLY] ok\r\n", "* SEARCH 30 10\r\na4 OK\r\n", "* SEARCH 10 20\r\n* SEARCH 30\r\na5 OK\r\n", &fetch]
            .map(str::to_string)
            .to_vec()
    }

    fn run(says: &[String], by: usize) -> (Result<Inbox, Fail>, Vec<String>) {
        let mut script = Script::new(&says.iter().map(|s| &**s).collect::<Vec<_>>(), by);
        (read(&mut script, &["ana@example.com"], "a \"b\\", NOW, &latin), script.sent)
    }

    #[test]
    fn a_mailbox_is_read() {
        for by in [1, 7, 100_000] {
            let inbox = run(&talk(), by).0.unwrap();
            let told: Vec<_> = inbox.messages.iter().map(|m| (m.id, &*m.from, &*m.subject, m.unread, m.at.unwrap())).collect();
            // (The one with no date goes by the one before.)
            assert_eq!(told, [(10, "b@example.com", "(a \"b\") {3}", true, 1_796_083_200), (20, "", "c", false, 1_796_083_200), (30, "Ana", "¡Hola!", true, 1_797_868_500)]);
            assert_eq!((inbox.unread, inbox.valid), (2, Some(1)));
        }
    }

    #[test]
    fn nothing_that_could_change_a_mailbox_is_asked_for() {
        let sent = run(&talk(), 100).1;
        assert_eq!(sent, [
            "a1 LOGIN \"ana@example.com\" \"a \\\"b\\\\\"\r\n",
            "a2 STATUS INBOX (UNSEEN)\r\n",
            "a3 EXAMINE INBOX\r\n",
            "a4 UID SEARCH 1:* UNSEEN\r\n",
            "a5 UID SEARCH 1:*\r\n",
            "a6 UID FETCH 10,20,30 (FLAGS BODY.PEEK[HEADER.FIELDS (FROM SUBJECT DATE)])\r\n",
            "z LOGOUT\r\n",
        ]);
    }

    #[test]
    fn an_empty_mailbox_is_asked_no_more() {
        let says = ["* OK\r\n", "a1 OK\r\n", "* STATUS INBOX (UNSEEN 0)\r\na2 OK\r\n", "* 0 EXISTS\r\na3 OK\r\n"].map(str::to_string);
        let (inbox, sent) = run(&says, 100);
        assert_eq!((inbox, sent.len()), (Ok(Inbox::default()), 4));
    }

    #[test]
    fn a_full_one_is_only_looked_at_from_its_end() {
        let says = ["* OK\r\n", "a1 OK\r\n", "* STATUS INBOX (UNSEEN 90000)\r\na2 OK\r\n", "* 100000 EXISTS\r\na3 OK\r\n", "a4 OK\r\n", "a5 OK\r\n"].map(str::to_string);
        let (inbox, sent) = run(&says, 100);
        assert_eq!(inbox.unwrap().unread, 90000);
        assert_eq!(sent[3..5], ["a4 UID SEARCH 95001:* UNSEEN\r\n", "a5 UID SEARCH 99971:*\r\n"]);
    }

    #[test]
    fn unread_ones_from_before_the_last_are_told_apart() {
        let mut says = talk();
        says[5] = "* SEARCH 20 30\r\na5 OK\r\n".into();
        assert_eq!(run(&says, 100).0.unwrap().messages.iter().map(|m| m.older).collect::<Vec<_>>(), [true, false, false]);
    }

    #[test]
    fn each_no_has_its_kind() {
        let no = |says: &[&str]| run(&says.iter().map(|s| s.to_string()).collect::<Vec<_>>(), 100).0.unwrap_err();
        assert_eq!(no(&["* BYE full\r\n"]), Fail::Busy);
        assert_eq!(no(&["HTTP/1.1 400 Bad\r\n"]), Fail::Unexpected);
        assert_eq!(no(&["* PREAUTH hello\r\n"]), Fail::Unexpected);
        assert_eq!(no(&["* OK\r\n", "a1 NO [AUTHENTICATIONFAILED] no\r\n"]), Fail::Rejected);
        assert_eq!(no(&["* OK\r\n", "a1 NO [UNAVAILABLE] later\r\n"]), Fail::Busy);
        assert_eq!(no(&["* OK\r\n", "* BYE\r\n"]), Fail::Busy);
        assert_eq!(no(&["* OK\r\n", "a1 BAD\r\n"]), Fail::Unexpected);
        assert_eq!(no(&["* OK\r\n", "+ more?\r\n"]), Fail::Unexpected);
        assert_eq!(no(&["* OK\r\n", "a2 OK\r\n"]), Fail::Unexpected);
        assert_eq!(no(&["* OK\r\n"]), Fail::Offline);
    }

    #[test]
    fn the_second_name_is_tried_when_the_first_is_not_taken() {
        let mut script = Script::new(&["* OK\r\n", "a1 NO\r\n", "a2 OK\r\n", "* STATUS INBOX (UNSEEN 0)\r\na3 OK\r\n", "* 0 EXISTS\r\na4 OK\r\n"], 100);
        assert!(read(&mut script, &["ana", "ana@me.com"], "p", NOW, &latin).is_ok());
        assert!(script.sent[0].starts_with("a1 LOGIN \"ana\" ") && script.sent[1].starts_with("a2 LOGIN \"ana@me.com\" "));
    }

    #[test]
    fn a_password_can_not_bring_a_command() {
        for bad in ["a\r\nb DELETE INBOX", "a\nb", "a\rb", "a\0b", ""] {
            assert!(login("ana", bad).is_none() && login(bad, "p").is_none(), "{bad:?}");
        }
        assert!(login("ana", &"a".repeat(LONG + 1)).is_none());
    }

    /// (The one of Microsoft's own page.)
    const ANA: &str = "test@contoso.onmicrosoft.com";
    const TOKEN: &str = "EwBAAl3BAAUFFpUAo7J3Ve0bjLBWZWCclRC3EoAA";

    #[test]
    fn with_a_token_it_is_signed_in_by_it() {
        let by = |says: &[&str]| {
            let mut script = Script::new(says, 100);
            let went = Talk::new(&mut script).sign_in(&[ANA], Key::Token(TOKEN));
            (went, script.sent)
        };
        let command = "a1 AUTHENTICATE XOAUTH2 dXNlcj10ZXN0QGNvbnRvc28ub25taWNyb3NvZnQuY29tAWF1dGg9QmVhcmVyIEV3QkFBbDNCQUFVRkZwVUFvN0ozVmUwYmpMQldaV0NjbFJDM0VvQUEBAQ==\r\n";
        assert_eq!(by(&["", "a1 OK AUTHENTICATE completed.\r\n"]), (Ok(()), vec![command.into()]));
        // Refused, at once or after saying why, which is answered with an empty line.
        assert_eq!(by(&["", "a1 NO AUTHENTICATE failed.\r\n"]).0, Err(Fail::Rejected));
        assert_eq!(by(&["", "+ eyJzdGF0dXMiOiI0MDEifQ==\r\n", "a1 NO no\r\n"]), (Err(Fail::Rejected), vec![command.into(), "\r\n".into()]));
        assert_eq!(by(&["", "+ a\r\n", "+ b\r\n"]).0, Err(Fail::Unexpected));
    }

    #[test]
    fn a_token_can_not_bring_a_command_nor_leave_a_copy() {
        for bad in ["", "a\r\nb DELETE INBOX", "a\nb", "a\0b", "a b", "a\x01b", "ñ"] {
            assert!(bearer(ANA, bad).is_none() && bearer(bad, TOKEN).is_none(), "{bad:?}");
        }
        assert!(bearer(ANA, &"a".repeat(crate::back::LONG + 1)).is_none());
        let mut parts = bearer(ANA, &"a".repeat(crate::back::LONG)).unwrap();
        let room = parts[0].capacity();
        parts[0].splice(0..0, *b"a4294967295 ");
        assert_eq!(parts[0].capacity(), room);
    }

    #[test]
    fn a_mailbox_with_imap_off_is_told_apart() {
        let mut script = Script::new(&["* OK\r\n", "a1 OK in\r\n", "a2 BAD User is authenticated but not connected.\r\n"], 100);
        assert_eq!(read(&mut script, &[ANA], Key::Token(TOKEN), NOW, &latin), Err(Fail::Shut));
    }

    #[test]
    fn what_is_not_plain_goes_by_its_length() {
        let parts = login("ana", "contraseña").unwrap();
        assert_eq!(parts, [b"LOGIN \"ana\" {11}\r\n".to_vec(), "contraseña\r\n".as_bytes().to_vec()]);
        let mut script = Script::new(&["", "+ go on\r\n", "a1 OK\r\n"], 100);
        assert!(Talk::new(&mut script).sign_in(&["ana"], Key::Password("contraseña")).is_ok());
        assert_eq!(script.sent[1], "contraseña\r\n");
    }

    #[test]
    fn a_command_with_a_password_never_grows() {
        let mut parts = login(&"\"".repeat(LONG), &"\\".repeat(LONG)).unwrap();
        parts[0].splice(0..0, *b"a4294967295 ");
        assert_eq!(parts[0].capacity(), ROOM);
    }

    #[test]
    fn what_is_said_has_a_ceiling() {
        assert!(whole(&vec![b'a'; LINE + 1], PIECE).is_err());
        assert_eq!(whole(&vec![b'a'; LINE - 1], PIECE), Ok(None));
        for long in ["65537", "99999999999999999999999999", "18446744073709551615"] {
            assert!(whole(format!("* 1 FETCH (BODY[] {{{long}}}\r\n").as_bytes(), PIECE).is_err(), "{long}");
        }
        let many = format!("{{65536}}\r\n{}", " ".repeat(65536)).repeat(5);
        assert!(whole(many.as_bytes(), PIECE).is_err());
    }

    #[test]
    fn a_server_that_never_ends_is_left() {
        struct Endless(usize);
        impl Wire for Endless {
            fn send(&mut self, _: &[u8]) -> Result<(), Fail> { Ok(()) }
            fn receive(&mut self, into: &mut Vec<u8>) -> Result<(), Fail> {
                self.0 += 1;
                into.extend(b"* OK still here\r\n".repeat(1000));
                Ok(())
            }
        }
        let mut wire = Endless(0);
        assert_eq!(read(&mut wire, &["a"], "p", NOW, &latin), Err(Fail::Unexpected));
        assert!(wire.0 <= ALL / 17_000 + 1);
    }

    #[test]
    fn a_date_from_the_future_does_not_stay_on_top() {
        let one = |at| Message { id: 0, from: String::new(), address: String::new(), subject: String::new(), at, unread: false, older: false };
        let settled = |ats: &[Option<i64>]| {
            let mut all: Vec<_> = ats.iter().map(|at| one(*at)).collect();
            settle(&mut all, 1_000_000);
            all.iter().map(|m| m.at).collect::<Vec<_>>()
        };
        assert_eq!(settled(&[None, Some(5), Some(9_000_000), Some(1_000_100), Some(7)]), [Some(5), Some(5), Some(5), Some(1_000_000), Some(7)]);
        assert_eq!(settled(&[None, Some(i64::MAX)]), [None, None]);
    }

    const BODY: &str = "Subject: a\r\n\r\nHello, (Vera) \"{3}\r\n";

    /// The conversation in which one is opened, with the numbering the server says.
    fn opening(numbering: &str) -> Vec<String> {
        let fetch = format!("* 7 FETCH (UID 99 FLAGS () BODY[]<0> {{1}}\r\nx)\r\n* 3 FETCH (UID 30 FLAGS () BODY[]<0> {{{}}}\r\n{BODY})\r\na3 OK\r\n", BODY.len());
        ["* OK\r\n".into(), "a1 OK\r\n".into(), format!("* 3 EXISTS\r\n* OK [{numbering}] ok\r\na2 OK\r\n"), fetch].to_vec()
    }

    fn opened(says: &[String], valid: Option<u32>) -> (Result<Body, Fail>, Vec<String>) {
        let mut script = Script::new(&says.iter().map(|s| &**s).collect::<Vec<_>>(), 50);
        (open(&mut script, &["ana"], "p", (valid, 30), &latin), script.sent)
    }

    #[test]
    fn the_one_that_is_opened_is_only_looked_at() {
        let (body, sent) = opened(&opening("UIDVALIDITY 7"), Some(7));
        assert_eq!(body.unwrap().text, "Hello, (Vera) \"{3}");
        assert_eq!(sent, ["a1 LOGIN \"ana\" \"p\"\r\n", "a2 EXAMINE INBOX\r\n", "a3 UID FETCH 30 (FLAGS BODY.PEEK[]<0.262144>)\r\n", "z LOGOUT\r\n"]);
    }

    fn changed(says: &[&str], valid: Option<u32>, what: Change) -> (Result<(), Fail>, Vec<String>) {
        let mut script = Script::new(says, 9);
        (change(&mut script, &["ana"], "p", (valid, 30), what), script.sent)
    }

    #[test]
    fn a_message_is_marked_and_nothing_else_is_touched() {
        let says = ["* OK\r\n", "a1 OK\r\n", "* OK [UIDVALIDITY 7] ok\r\na2 OK\r\n", "a3 OK\r\n"];
        for (seen, sign) in [(true, '+'), (false, '-')] {
            let (went, sent) = changed(&says, Some(7), Change::Seen(seen));
            assert_eq!((went, &sent[1..]), (Ok(()), &["a2 SELECT INBOX\r\n".into(), format!("a3 UID STORE 30 {sign}FLAGS.SILENT (\\Seen)\r\n"), "z LOGOUT\r\n".into()][..]));
        }
    }

    #[test]
    fn a_message_goes_to_the_folder_the_server_says_or_to_the_one_called_so() {
        let goes = |folders: &str, what| {
            let list = format!("{folders}a2 OK\r\n");
            let says = ["* OK\r\n", "a1 OK\r\n", &list, "* OK [UIDVALIDITY 7] ok\r\na3 OK\r\n", "* 3 EXPUNGE\r\na4 OK\r\n"];
            let (went, sent) = changed(&says, Some(7), what);
            went.map(|()| sent[3].trim_end().to_string())
        };
        let gmail = "* LIST (\\HasNoChildren) \"/\" \"Trash\"\r\n* LIST (\\Noselect) \"/\" \"[Gmail]\"\r\n* LIST (\\All) \"/\" \"[Gmail]/All Mail\"\r\n* LIST (\\Trash) \"/\" [Gmail]/Bin\r\n";
        assert_eq!(goes(gmail, Change::Bin).unwrap(), "a4 UID MOVE 30 \"[Gmail]/Bin\"");
        assert_eq!(goes(gmail, Change::Archive).unwrap(), "a4 UID MOVE 30 \"[Gmail]/All Mail\"");
        assert_eq!(goes("* LIST () \".\" INBOX.Papelera\r\n* LIST () NIL {8}\r\nArchives\r\n", Change::Bin).unwrap(), "a4 UID MOVE 30 \"INBOX.Papelera\"");
        assert_eq!(goes("* LIST (\\Trash) \"/\" \"a \\\"b\\\\\"\r\n", Change::Bin).unwrap(), "a4 UID MOVE 30 \"a \\\"b\\\\\"");
        // With none, or one whose name would be another command, it goes nowhere.
        for folders in ["", "* LIST () \"/\" Sent\r\n", "* LIST (\\Trash) \"/\" {10}\r\nx\r\na9 EVIL\r\n", "* LIST (\\Trash \\Noselect) \"/\" Trash\r\n"] {
            assert_eq!(goes(folders, Change::Bin), Err(Fail::Unexpected), "{folders}");
        }
    }

    #[test]
    fn with_another_numbering_no_message_is_changed() {
        let says = ["* OK\r\n", "a1 OK\r\n", "* OK [UIDVALIDITY 8] ok\r\na2 OK\r\n", "a3 OK\r\n"];
        for valid in [Some(7), None] {
            let (went, sent) = changed(&says, valid, Change::Seen(true));
            assert!(went == Err(Fail::Gone) && !sent.iter().any(|s| s.contains("STORE")));
        }
    }

    #[test]
    fn with_another_numbering_or_without_it_the_message_is_gone() {
        let (body, sent) = opened(&opening("UIDVALIDITY 8"), Some(7));
        assert!(body == Err(Fail::Gone) && sent.len() == 2);
        assert_eq!(opened(&opening("READ-ONLY"), Some(7)).0, Err(Fail::Gone));
        let mut says = opening("UIDVALIDITY 7");
        says[3] = "a3 OK\r\n".into();
        assert_eq!(opened(&says, Some(7)).0, Err(Fail::Gone));
    }

    #[test]
    fn as_much_as_was_asked_for_fits_and_no_more() {
        let said = |long: usize| format!("* 1 FETCH (UID 30 FLAGS () BODY[]<0> {{{long}}}\r\n{})\r\na3 OK\r\n", "a".repeat(long));
        let mut says = opening("UIDVALIDITY 7");
        says[3] = said(CAP);
        assert!(opened(&says, Some(7)).0.unwrap().cut);
        says[3] = said(CAP + 1);
        assert_eq!(opened(&says, Some(7)).0, Err(Fail::Unexpected));
    }

    #[test]
    fn nothing_said_of_the_one_opened_is_too_wrong() {
        let (good, mut seed) = (opening("UIDVALIDITY 7"), 1u32);
        for turn in 0..good.len() {
            for at in 0..good[turn].len() {
                let mut cut = good.clone();
                cut[turn].truncate(at);
                _ = opened(&cut, Some(7));
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                let mut other = good.clone();
                other[turn].replace_range(at..=at, char::from((seed >> 25) as u8).encode_utf8(&mut [0; 4]));
                _ = opened(&other, Some(7));
            }
        }
    }

    /// Every answer cut at every byte, and with each byte changed: it may fail, and no more.
    #[test]
    fn no_answer_is_too_wrong() {
        let (good, mut seed) = (talk(), 1u32);
        for turn in 0..good.len() {
            for at in 0..good[turn].len() {
                let mut cut = good.clone();
                cut[turn] = String::from_utf8_lossy(&good[turn].as_bytes()[..at]).into_owned();
                _ = run(&cut, 64);
                let mut other = good[turn].clone().into_bytes();
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                other[at] = (seed >> 24) as u8;
                let mut script = Script::new(&good.iter().map(|s| &**s).collect::<Vec<_>>(), 64);
                if turn == 0 { script.ready = other } else { script.says[turn - 1] = other }
                _ = read(&mut script, &["ana"], "p", NOW, &latin);
            }
        }
    }

    /// The parsers by themselves, with noise made of what they look for.
    #[test]
    fn noise_is_not_too_much_for_them() {
        const PIECES: [&[u8]; 24] = [b"(", b")", b"\"", b"\\", b"{", b"}", b"{3}\r\n", b"{0}\r\n", b"{99999999999}", b"\r\n", b" ", b"[", b"]", b"* ", b"1 FETCH (", b"UID ", b"FLAGS (", b"BODY[", b"=?utf-8?Q?", b"?=", b"=?big5?b?", b"<", b"From: ", b"\xFF\0\xC3"];
        let mut seed = 7u32;
        for _ in 0..20_000 {
            let mut noise = Vec::new();
            for _ in 0..12 {
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                noise.extend_from_slice(PIECES[(seed >> 16) as usize % PIECES.len()]);
            }
            _ = (whole(&noise, PIECE), numbering(&noise), said(&noise).is_some(), unseen(&noise), exist(&noise), later(&noise));
            _ = fetched(&[b"1 FETCH (", &noise[..]].concat());
            _ = [&b"From: "[..], b"Subject: ", b"Date: "].map(|name| header::read(&[name, &noise].concat(), &latin));
        }
        // And brackets inside brackets, as many as fit.
        assert!(fetched(&[b"1 FETCH (FLAGS ", &b"(".repeat(200_000)[..]].concat()).is_none());
    }
}
