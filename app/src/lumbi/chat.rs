//! The chat that goes on: what the person said and what it answered is put in it as it is said, whoever thinks and however they
//! talk, and stays there until they ask for a new one. What there is of it is `lumbak_core::lumbi::chats`'s. It is read the first time
//! its panel or its voice needs it, and written on a worker each time something is said: never told in an error, nor with a `Debug`.
use super::*;
use lumbak_core::lumbi::chats::{Chats, Told, Turn};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

/// What is to be written: only the last there is. And whoever writes does it alone.
static WAITS: Mutex<Option<(PathBuf, Told)>> = Mutex::new(None);
static WRITES: Mutex<()> = Mutex::new(());

/// What waits is written, here and now. (What can't be, a full disk, waits for the next time.)
pub fn flush() {
    let _alone = WRITES.lock().unwrap_or_else(PoisonError::into_inner);
    let Some((dir, told)) = WAITS.lock().unwrap_or_else(PoisonError::into_inner).take() else { return };
    if told.save(&dir).is_err() { WAITS.lock().unwrap_or_else(PoisonError::into_inner).get_or_insert((dir, told)); }
}

#[derive(Default)]
pub struct Kept {
    /// None: they are of a trial or a test, and kept nowhere.
    dir: Option<PathBuf>,
    read: bool,
    pub all: Chats,
}

impl Kept {
    pub(super) fn reads(&mut self) {
        if std::mem::replace(&mut self.read, true) { return }
        let Some(dir) = &self.dir else { return };
        flush();
        self.all = Chats::load(dir);
    }

    fn save(&mut self) {
        let Some(dir) = &self.dir else { return };
        if self.all.unread {
            let read = Chats::load(dir);
            if read.unread { return }
            self.all.joins(read);
        }
        *WAITS.lock().unwrap_or_else(PoisonError::into_inner) = Some((dir.clone(), self.all.told()));
        if std::thread::Builder::new().spawn(flush).is_err() { flush(); }
    }

    /// Lumbi is off: out of memory.
    pub(super) fn drops(&mut self) { (self.read, self.all) = (false, Chats::default()); }
}

impl Lumbi {
    /// They are kept there. (Nothing is read yet.)
    pub fn keeps_in(&mut self, dir: Option<&Path>) { self.chats = Kept { dir: dir.map(Into::into), ..Kept::default() }; }

    fn puts(&mut self, turn: Turn, before: Option<u32>) {
        self.chats.reads();
        self.chats.all.says(turn, before);
        self.chats.save();
        self.revision += 1;
    }

    /// The person said that, typed or aloud: as it was understood.
    pub fn says(&mut self, said: &str) {
        let now = crate::desk::now();
        self.tells();
        // (What this takes the place of is told as stopped before it.)
        let phase = self.task.phase();
        if !self.led() && !self.question() && (phase == Phase::Acting || phase == Phase::Asking && self.live.is_none()) && !matches!(parse(said), Some(Action::Stop | Action::Listen)) { self.stop(); }
        // (What it had asked them comes before.)
        if self.question() {
            let asked = std::mem::take(&mut self.answer);
            self.puts(Turn { id: 0, you: false, text: asked, when: now, steps: Vec::new(), end: None }, None);
        }
        let cut = self.live.as_mut().is_some_and(live::Live::cut);
        if cut && let Some(text) = self.telling().map(String::from) {
            self.told.clone_from(&text);
            self.puts(Turn { id: 0, you: false, text, when: now, steps: Vec::new(), end: None }, None);
        }
        // (What it says next is new, also in the same words.)
        if self.telling().is_none() { self.answer.clear(); self.told.clear(); }
        let before = self.live.as_mut().and_then(|live| live.written());
        if !said.trim().is_empty() { self.puts(Turn { id: 0, you: true, text: said.trim().into(), when: now, steps: Vec::new(), end: None }, before); }
        self.looks = false;
    }

    /// What it had said before the last things the person did, so many of them.
    pub(super) fn answers_before(&mut self, text: String, more: usize) {
        if text.is_empty() { return }
        let before = self.chats.all.turns().iter().rev().filter(|t| t.you).nth(more.saturating_sub(1)).map(|t| t.id);
        self.puts(Turn { id: 0, you: false, text, when: crate::desk::now(), steps: Vec::new(), end: None }, before);
    }

    /// What is told now is whole: not a question, nor what isn't all there yet.
    fn whole(&self) -> bool {
        let phase = self.task.phase();
        !self.answer.is_empty() && phase != Phase::Paused && (!phase.busy() || phase == Phase::Listening && self.live.as_ref().is_none_or(live::Live::still))
    }

    /// What it is saying, or asks: what isn't in the chat yet.
    pub fn telling(&self) -> Option<&str> { Some(&*self.answer).filter(|answer| !answer.is_empty() && *answer != self.told) }

    /// What it said for good, and the job that ended, are in the chat from here on.
    pub fn tells(&mut self) {
        let job = self.job.take_if(|job| job.end.is_some());
        let text = if self.whole() { self.telling().unwrap_or_default().to_string() } else { String::new() };
        if job.is_none() && text.is_empty() { return }
        let spoke = !text.is_empty();
        if spoke { self.told.clone_from(&text); }
        let (steps, end) = job.map_or((Vec::new(), None), |job| (if job.led { job.steps } else { Vec::new() }, job.end));
        self.puts(Turn { id: 0, you: false, text, when: crate::desk::now(), steps, end }, None);
        // (What it answers may be known before what it was asked aloud.)
        let last = self.chats.all.turns().last().map(|t| t.id);
        if let Some(live) = self.live.as_mut().filter(|_| spoke) { live.late(last); }
    }

    /// Its last answer, that can be copied.
    pub fn answered(&self) -> Option<&str> {
        if self.task.phase().busy() && self.task.phase() != Phase::Listening || self.task.phase() == Phase::Paused { return None }
        if self.telling().is_some() { return self.whole().then_some(&*self.answer) }
        self.chats.all.turns().last().filter(|t| !t.you && !t.text.is_empty()).map(|t| &*t.text)
    }

    /// Something goes on: no other chat takes the place of this one.
    pub fn holds(&self) -> bool { self.task.phase().busy() || self.mind.is_some() || self.live.is_some() }

    /// A key of the head, or of the list of chats.
    pub fn turns_chats(&mut self, key: Button) {
        self.revision += 1;
        let sure = self.sure.take();
        // (What it did can be looked at always.)
        if let Button::Steps(id) = key {
            match self.unfolded.iter().position(|of| *of == id) { Some(n) => _ = self.unfolded.remove(n), None => self.unfolded.push(id) }
            return
        }
        if self.holds() { return }
        self.chats.reads();
        match key {
            Button::New => { if self.chats.all.anew() { self.another(); } self.looks = false; }
            Button::Chats => self.looks = !self.looks,
            Button::Chat(id) => {
                if !self.chats.all.is_open(id) { self.chats.all.open(id); self.another(); }
                self.looks = false;
            }
            // (The first time it only asks, there.)
            Button::Delete(id) if sure != Some(id) => self.sure = Some(id),
            Button::Delete(id) => {
                let was = self.chats.all.now().map(|c| c.id);
                self.chats.all.delete(id);
                if was != self.chats.all.now().map(|c| c.id) { self.another(); } else { self.chats.save(); }
            }
            _ => {}
        }
    }

    /// Another chat is open: nothing of what was told is of it.
    fn another(&mut self) {
        self.answer.clear();
        self.told.clear();
        self.unfolded.clear();
        self.task = Task::default();
        self.chats.save();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(l: &Lumbi) -> Vec<(bool, &str)> { l.chats.all.turns().iter().map(|t| (t.you, &*t.text)).collect() }

    fn typed(l: &mut Lumbi, text: &str) {
        l.field.paste(text);
        l.submit(&Apps::default());
    }

    /// All that is said is there, in its order: what was done, what it couldn't do and what it didn't get. And it stays while its
    /// panel is shut and another order comes.
    #[test]
    fn what_is_said_and_answered_is_in_the_chat() {
        let (mut l, apps) = (Lumbi::new(false, false), Apps::default());
        l.enabled = true;
        l.owner = Some(HWND(1 as _));
        typed(&mut l, "volumen 40");
        assert!(l.field.text().is_empty() && texts(&l) == [(true, "volumen 40")]);
        l.act(&apps);
        l.tells();
        assert!(l.chats.all.turns()[1].end == Some(Phase::Done), "it was done, and is told so with no words");
        typed(&mut l, "cuéntame un chiste");
        l.tells();
        l.tells();
        assert!(texts(&l).len() == 4 && texts(&l)[3].1.contains("volum") && l.answered() == Some(texts(&l)[3].1));
        l.says("otro");
        l.answer = texts(&l)[3].1.to_string();
        l.tells();
        assert!(texts(&l).len() == 6 && texts(&l)[5] == texts(&l)[3], "the same words again are another answer");
        l.heard(Heard::Deaf, &apps);
        l.listen();
        l.heard(Heard::Unclear, &apps);
        l.tells();
        assert_eq!(texts(&l)[6], (false, say("I didn't get that. Say it again.", "No te he entendido. Dilo otra vez.")));
        l.heard(Heard::Order("silencio".into()), &apps);
        l.stop();
        assert!(texts(&l)[7] == (true, "silencio") && l.chats.all.turns()[8].end == Some(Phase::Stopped));
    }

    /// A new one, the list, another one, and deleting with a second press: and none of it while something goes on.
    #[test]
    fn another_chat_and_back() {
        let (mut l, apps) = (Lumbi::new(false, false), Apps::default());
        l.turns_chats(Button::New);
        l.order("volumen 40", &apps);
        l.turns_chats(Button::New);
        l.turns_chats(Button::Chats);
        assert!(!l.looks && texts(&l).len() == 1, "not while something goes on");
        l.finish(Done::Yes);
        l.tells();
        l.turns_chats(Button::New);
        assert!(texts(&l).is_empty() && l.answered().is_none());
        l.order("silencio", &apps);
        l.finish(Done::No);
        l.tells();
        let (new, old) = { let all: Vec<u32> = l.chats.all.list().map(|c| c.id).collect(); (all[0], all[1]) };
        l.turns_chats(Button::Chats);
        assert!(l.looks);
        l.turns_chats(Button::Chat(old));
        assert!(!l.looks && texts(&l)[0].1 == "volumen 40" && l.telling().is_none());
        l.turns_chats(Button::Delete(Some(new)));
        l.turns_chats(Button::Delete(Some(old)));
        assert_eq!(l.chats.all.list().count(), 2, "each asks for itself");
        l.turns_chats(Button::Delete(Some(old)));
        assert!(l.chats.all.list().count() == 1 && texts(&l).is_empty());
        l.turns_chats(Button::Delete(None));
        l.turns_chats(Button::Delete(None));
        assert_eq!(l.chats.all.list().count(), 0);
    }

    /// Begun again, the program goes on with the same chat; and with Lumbi off it isn't in memory.
    #[test]
    fn it_goes_on_after_a_restart() {
        let dir = std::env::temp_dir().join(format!("lumbak2-chats-{}", std::process::id()));
        _ = std::fs::remove_dir_all(&dir);
        let mut l = Lumbi::new(false, false);
        l.keeps_in(Some(&dir));
        l.order("volumen 40", &Apps::default());
        l.finish(Done::No);
        l.tells();
        flush();
        l.chats.drops();
        assert!(texts(&l).is_empty());
        let mut l = Lumbi::new(false, false);
        l.keeps_in(Some(&dir));
        assert!(texts(&l).is_empty(), "it is read only once it is needed");
        l.says("otra vez");
        assert_eq!(texts(&l).iter().map(|t| t.1).collect::<Vec<_>>(), ["volumen 40", say("I couldn't do that.", "No he podido hacerlo."), "otra vez"]);
        flush();
        _ = std::fs::remove_dir_all(&dir);
    }
}
