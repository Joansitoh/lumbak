//! What the user wants to hear no more of: do not disturb from the key over the notifications, and all of an app's from the menu of one of
//! them, which can be undone where they were.
//!
//! **An app is turned off** with the first switch of its page in Windows' settings (`lumbak_platform::banners::hush`), only by that click. While
//! the panel is open its stack is one card that says so, with what undoes it; from the card a notification has as it comes, the next one there says
//! it. When that goes, what the app had is cleared, as its cross would. In a trial nothing is written: it is said, without whose.
use crate::*;
use lumbak_core::stacks;
use lumbak_core::toast::Tone;

/// The app that was just turned off.
pub struct Off {
    /// Who sends them, and its key.
    who: String,
    app: String,
    /// Its id in Windows' settings, and what its switch said (none, in a trial: nothing was written).
    was: Option<(String, Option<u32>)>,
    /// It is lumbak's own of new mail, whose switch is one of its settings.
    mail: bool,
    /// The place of its stack.
    place: usize,
    /// What the card that says it offers.
    extra: Extra,
}

impl Mind {
    /// Windows has them quiet, or not.
    pub fn quieted(&mut self, quiet: Option<bool>) {
        self.quiet = quiet;
        self.state.do_not_disturb = quiet == Some(true);
    }

    /// Over a full-screen app they come as the option says, though Windows quietens them there by itself.
    pub fn over(&mut self, bars: &[Bar]) {
        let is = self.rule.is(self.quiet == Some(true) && RULED.load(Relaxed), bars.iter().any(Bar::taken), Instant::now());
        self.state.do_not_disturb = self.quiet == Some(true) && !(is && bars.first().is_some_and(|bar| bar.chosen().notices_full_screen));
    }

    /// The key over the notifications: the quick settings' tile for it, and the same state.
    pub fn turn_quiet(&mut self, tuned: &mut Tuned) {
        let on = self.quiet != Some(true);
        self.quieted(Some(on));
        RULED.store(false, Relaxed);
        quick::turn(lumbak_core::quick::Tile::Quiet, on, tuned);
    }

    /// What the menu of notification `id` is about: whose it is, and whether its app can be turned off.
    pub fn menu_of(&self, (id, clear): (u32, Spot)) -> Option<About<'_>> {
        let note = self.held.iter().flatten().find(|n| n.id == id)?;
        Some(About { on: Hit::Home(Spot::Note(id)), name: note.sender(), of: Of::Note(id, clear, mail::is(id) || lumbak_core::banners::one_key(note.id_of_app())) })
    }

    pub fn off(&self) -> Option<bar::Off<'_>> {
        self.off.as_ref().map(|off| bar::Off { who: &off.who, app: &off.app, place: off.place })
    }

    /// What our own card carries, if it is the one that says that.
    pub fn off_extra(&self, note: &pill::Notification) -> Option<&Extra> {
        self.off.as_ref().filter(|off| note.id == OURS && note.sender == off.app).map(|off| &off.extra)
    }

    /// No more from the app that sent notification `id`. `card`: it was asked for on the card one has as it comes.
    pub fn hush(&mut self, id: u32, card: bool, pretend: (bool, bool)) {
        self.end_off(pretend);
        let Some(note) = self.held.iter().flatten().find(|n| n.id == id) else { return };
        let (of, who, app) = (note.id_of_app().to_string(), note.sender().to_string(), if mail::is(id) { lumbak_core::mail::marks::ANY.into() } else { note.app.clone() });
        let was = if mail::is(id) {
            None
        } else if pretend.0 || pretend.1 {
            eprintln!("would turn off the notifications of an app");
            None
        } else {
            match banners::hush(&of) {
                Ok(was) => Some((of, was)),
                Err(e) => return eprintln!("lumbak: the notifications of an app weren't turned off: {e}"),
            }
        };
        let senders: Vec<&str> = self.held.iter().flatten().map(notes::Note::sender).collect();
        let place = stacks::of(&senders).iter().position(|stack| senders[stack[0]] == who).unwrap_or(0);
        let gone = bar::flyout::put_away(Spot::Forget(id), self.held.as_deref().unwrap_or_default());
        let now = Instant::now();
        self.state.keep(|id| !gone.contains(&id), now);
        if card {
            let title = say("Notifications are off", "Notificaciones desactivadas").into();
            self.state.note(pill::Notification { id: OURS, title, text: who.clone(), sender: app.clone(), call: false, code: None }, now);
        }
        let undo = lumbak_core::toast::Button { label: say("Undo", "Deshacer").into(), go: Go::Dismiss, tone: Tone::Plain };
        self.off = Some(Off { who, app, was, mail: mail::is(id), place, extra: Extra { buttons: vec![undo], ..Extra::default() } });
    }

    /// New mail was turned off, and that can still be undone.
    pub fn mail_off(&self) -> bool { self.off.as_ref().is_some_and(|off| off.mail) }

    /// It notifies again, and what it had is there.
    pub fn unhush(&mut self) {
        let Some(off) = self.off.take() else { return };
        self.state.away(OURS, Instant::now());
        match off.was {
            None if off.mail => {} // (that switch is the loop's)
            None => eprintln!("would turn on the notifications of an app"),
            Some((id, was)) => {
                if let Err(e) = banners::unhush(&id, was) {
                    eprintln!("lumbak: the notifications of an app weren't turned on again: {e}");
                }
            }
        }
    }

    /// The end of each turn of the loop: with nowhere left that says it, it stands.
    pub fn settle_off(&mut self, bars: &[Bar], pretend: (bool, bool)) {
        let seen = |bar: &Bar| matches!(bar.opened(), Some(Panel::Home | Panel::Month | Panel::Widget(Widget::Notes)));
        if self.off.is_some() && !self.state.tells(OURS) && !bars.iter().any(seen) {
            self.end_off(pretend);
        }
    }

    fn end_off(&mut self, pretend: (bool, bool)) {
        let Some(off) = self.off.take() else { return };
        if let Some(note) = self.held.iter().flatten().find(|n| n.sender() == off.who) {
            clear(Spot::Forget(note.id), &self.held, pretend);
        }
    }
}

/// What the cross of a notification or of a stack does. `fake`: what there is is made up; and in a trial Windows hears of nothing.
pub fn clear(spot: Spot, held: &Option<Vec<notes::Note>>, (fake, trial): (bool, bool)) {
    // (Those of new mail are ours, made up or not.)
    let mut away = bar::flyout::put_away(spot, held.as_deref().unwrap_or_default());
    mail::put_away(&away);
    away.retain(|id| !mail::is(*id));
    if away.is_empty() {
        return;
    }
    if fake || trial {
        eprintln!("would do: {spot:?}");
        if fake {
            pretend_away(spot);
        }
        return;
    }
    lumbak_core::aside::spawn(move || {
        away.into_iter().for_each(notes::dismiss);
        // (The list follows when Windows has let go of them.)
        post(WM_NOTES);
    });
}
