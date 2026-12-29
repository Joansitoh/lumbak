//! The keyboard, that its box keeps while the panel is open. In the middle of what it does another window may take it: a program that
//! begins, or an app it opened. Nobody went there: the box has it back, at once if nothing on the PC was its doing, and else once that is
//! over. Who did go to another window keeps it there, and the panel shuts.
use super::*;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON, VK_LWIN, VK_MBUTTON, VK_MENU, VK_RBUTTON, VK_RWIN};

/// How many times in one order it is taken back at once: two that want it aren't to fight for ever.
const TRIES: u8 = 3;
/// How long after the end of what it did it may still be taken by that.
const AFTER: Duration = Duration::from_secs(2);

/// It is the person who goes to another window: a button, Alt or Windows' key is down, or was since this was last asked. (All of them are
/// asked, so that each is forgotten.)
fn by_person() -> bool {
    !cfg!(test) && [VK_LBUTTON, VK_RBUTTON, VK_MBUTTON, VK_MENU, VK_LWIN, VK_RWIN].iter().filter(|key| unsafe { GetAsyncKeyState(key.0.into()) } != 0).count() > 0
}

impl Lumbi {
    /// What was pressed until now was for the panel.
    pub(super) fn at_hand(&self) { by_person(); }

    /// The panel lost the keyboard. True: it stays open all the same.
    pub(super) fn away(&mut self) -> bool {
        // (While it uses the mouse and the keyboard its own look like the person's: theirs are felt apart.)
        let person = if self.mind.as_ref().is_some_and(mind::Mind::uses) { self.mind.as_ref().is_some_and(mind::Mind::touched) } else { by_person() };
        // (Who goes elsewhere has it shut, as any other panel: what it does goes on, and the bar says it.)
        if person || self.mind.is_none() && self.ended.is_none_or(|since| since.elapsed() > AFTER) { return false }
        self.left();
        self.taken = true;
        true
    }

    /// The person went elsewhere since, by their own hand.
    pub(super) fn strays(&mut self) { if self.mind.as_ref().is_some_and(mind::Mind::touched) { self.taken = false; } }

    /// The box is to have the keyboard again, now.
    pub fn takes_back(&mut self) -> bool {
        self.strays();
        let moved = self.job.as_ref().is_some_and(|job| !job.steps.is_empty());
        // (Never from the window that it is using.)
        let now = self.mind.as_ref().is_none_or(|mind| !mind.uses() && (self.question() || !moved && self.tries < TRIES));
        if !self.taken || !now || self.owner.is_none() || self.tucked { return false }
        (self.taken, self.alone, self.tries) = (false, None, self.tries + u8::from(self.mind.is_some()));
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lumbak_platform::brain::Word;

    fn asked(order: &str) -> Lumbi {
        let mut l = Lumbi::new(false, false);
        (l.enabled, l.chosen, l.owner) = (true, Maker::of("claude_cli").map(|m| (m, String::new(), String::new())), Some(HWND(1 as _)));
        l.field.paste(order);
        l.submit(&Apps::default());
        assert!(l.mind.is_some() && l.field.text().is_empty());
        l
    }

    /// Typed, sent, answered, and typed again with no click: whatever took the keyboard meanwhile, and what was typed is there.
    #[test]
    fn the_box_has_the_keyboard_through_an_answer() {
        let (mut l, apps) = (asked("cuéntame un chiste"), Apps::default());
        assert!(!l.takes_back(), "it has it");
        // (A program that begins: at once.)
        assert!(l.away() && l.takes_back() && !l.takes_back());
        l.field.paste("otro");
        l.word(Word::Text("Va uno.".into()), &apps);
        l.word(Word::Over(Ok(())), &apps);
        l.tells();
        assert!(l.field.text() == "otro" && l.alone.is_none(), "it isn't one that goes by itself");
        // (And one that takes it as it ends.)
        assert!(l.away() && l.takes_back());
        l.field.paste(" más");
        l.submit(&apps);
        assert_eq!(l.chats.all.turns().iter().map(|t| &*t.text).collect::<Vec<_>>(), ["cuéntame un chiste", "Va uno.", "otro más"]);
        // (Two that want it don't fight for ever.)
        let times = (0..20).filter(|_| l.away() && l.takes_back()).count();
        assert_eq!(times, usize::from(TRIES));
    }

    /// After a job that brought another window the box has it back once that is over; and never from a person who went there.
    #[test]
    fn it_is_not_taken_from_who_went_to_another_window() {
        let apps = Apps::default();
        let job = |l: &mut Lumbi| {
            l.word(Word::Tool("order".into(), r#"{"text":"open Paint"}"#.into(), mpsc::sync_channel(1).0), &apps);
            assert!(l.away() && !l.takes_back(), "not while it goes on");
        };
        let ends = |l: &mut Lumbi| { l.step_went(Done::Yes, &apps); l.word(Word::Over(Ok(())), &apps); };
        let mut l = asked("dibújame un gato en Paint");
        job(&mut l);
        ends(&mut l);
        assert!(l.takes_back());
        let mut l = asked("dibújame un gato en Paint");
        job(&mut l);
        l.pause();
        l.resume(&apps);
        ends(&mut l);
        assert!(!l.takes_back() && l.alone.is_some());
        // Nor is the panel kept open for who leaves it with nothing going on.
        let mut l = Lumbi::new(false, false);
        assert!(!l.away());
    }
}
