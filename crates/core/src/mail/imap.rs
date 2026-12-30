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
mod tests;
