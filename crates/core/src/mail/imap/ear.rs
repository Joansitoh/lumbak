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
mod tests;
