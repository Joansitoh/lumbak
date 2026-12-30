//! The notifications: what is new of them goes to the pill, and what is pressed of them to who sent them. With those of new mail among them.
use crate::*;

/// The code of notification `id` goes to the clipboard, and its card says so once it is there. In a trial the user's stays
/// as it is.
pub fn copy(id: u32, code: String, pretend: bool) {
    let told = move || unsafe { _ = PostThreadMessageW(MAIN.load(Relaxed), WM_COPIED, WPARAM(0), LPARAM(id as isize)) };
    std::thread::spawn(move || {
        if pretend {
            eprintln!("would copy a code");
            return told();
        }
        // (It says who the user is for a while: out of Windows' history, and gone as soon as it is of no use.)
        let Ok(number) = lumbak_platform::clipboard::copy_secret(&code) else { return };
        told();
        std::thread::sleep(Duration::from_secs(lumbak_core::vault::COPIED));
        lumbak_platform::clipboard::forget(number);
    });
}

/// A part of notification `id` is pressed. Of a made-up one it is said what it would have done; in a trial, only what
/// was pressed.
pub fn press(held: &Option<Vec<notes::Note>>, id: u32, part: notes::Part, fake: bool) {
    let Some(note) = held.iter().flatten().find(|n| n.id == id) else { return };
    let answers = matches!(part, notes::Part::Reply(_));
    let over = move |gone: bool| {
        if answers && !gone {
            reply::tell(reply::Word::NotTaken(id));
        }
    };
    if fake {
        let go = note.go(&part).cloned();
        eprintln!("would do: {go:?}, of {part:?} of {id}");
        std::thread::spawn(move || {
            // (An app takes a moment to take an answer.)
            std::thread::sleep(Duration::from_millis(if answers { 700 } else { 0 }));
            let gone = !matches!(go, Some(Go::App(to)) if to == bar::flyout::NOBODY);
            if gone {
                pretend_away(Spot::Dismiss(id));
            }
            over(gone);
        });
    } else if TRIAL.load(Relaxed) {
        eprintln!("would press a part of a notification");
        over(false);
    } else {
        notes::press(note, part, move |gone| {
            over(gone);
            post(WM_NOTES);
        });
    }
}

/// What is typed in the box of notification `id` is sent, if there is anything.
pub fn send_answer(bar: &mut Bar, painter: &Painter, mind: &mut Mind, id: u32, fake: bool) -> Result<bool> {
    let Some(text) = bar.answer_sent(painter, id)? else { return Ok(false) };
    if id == TODO {
        mind.do_this(|todo| _ = todo.add(&text));
        return bar.answer_anew(painter, id).map(|_| true);
    }
    press(&mind.held, id, notes::Part::Reply(text), fake);
    Ok(true)
}

/// Windows' own banners are off while the pill tells of its notifications, if the options say so, and are given
/// back when it doesn't. Called when the notifications were read and when the options change; `was`: whether
/// they were to be off the last time. Only the taskbar (`real`) touches Windows' switches: a trial says what it would do.
pub fn hush(explorer: &Asker, dir: &std::path::Path, chosen: &Settings, real: bool, was: &mut Option<bool>) {
    // (In the looks of other systems ours are those that system has, and Windows' have no place beside them.)
    let chosen = chosen.pill_notifications && (chosen.quiet_banners || is_flat(chosen) || chosen.look == settings::Look::Macos);
    let on = chosen && (HEARS.load(Relaxed) || !real);
    // Once off there is nothing to look at. On, there is each time: an app may have notified for the first time.
    if was.replace(on) == Some(on) && !on {
        return;
    }
    let dir = dir.to_path_buf();
    // (On that thread because it is there that the guard is started, before anything is taken.)
    explorer.ask(move || {
        let done = match (real, on) {
            (true, true) if TAKEN.get().is_none() => return,
            (true, true) => banners::take(&dir),
            (true, false) => banners::give_back(&dir, !chosen),
            (false, true) => return rehearse(),
            (false, false) => return,
        };
        match done {
            Ok(plan) if plan.off.is_empty() && plan.back.is_empty() => {}
            Ok(plan) => eprintln!("lumbak: Windows' banners: {} turned off, {} given back", plan.off.len(), plan.back.len()),
            Err(e) => eprintln!("lumbak: Windows' banners, not all as asked: {e}"),
        }
    });
}

/// A trial with the banners to be off: whose they would be, said when it changes.
pub fn rehearse() {
    static SAID: Mutex<Vec<String>> = Mutex::new(Vec::new());
    let start = Instant::now();
    match banners::rehearse() {
        Ok(off) if *SAID.lock().unwrap() == off => {}
        Ok(off) => {
            eprintln!("trial: would turn off the banners of {} apps (looked in {:.1?}): {off:?}", off.len(), start.elapsed());
            *SAID.lock().unwrap() = off;
        }
        Err(e) => eprintln!("trial: Windows' banners can't be read: {e}"),
    }
}

impl App {
    /// The notifications have been read (`read`), or those of new mail are others.
    pub fn notes_came(&mut self, read: bool) -> Result<()> {
        if read {
            self.noted.came();
        }
        let mut list = NOTES.lock().unwrap().clone().unwrap_or_default();
        // (Those of new mail are ours, among the others by when they came.)
        if self.mails.notes().next().is_some() {
            list.extend(self.mails.notes().cloned());
            list.line_up_by_key(|n| std::cmp::Reverse(n.when));
        }
        calls::notes(list.iter().map(|n| (n.id, &n.app[..])));
        if !self.args.plays().fake {
            self.mind.quieted(notes::quieted());
            self.mind.over(&self.bars);
        }
        // Those that weren't there before go to the pill, the oldest first. (Before the first read
        // nothing was: those are old.)
        let now = Instant::now();
        // (Of a call no number is a code.)
        let code = |new: &notes::Note| lumbak_core::code::of(&new.title, &new.text).filter(|_| self.chosen.code_notices && !new.extra.call);
        let told = |new: &notes::Note| pill::Notification { id: new.id, title: new.title.clone(), text: new.text.clone(), sender: new.app.clone(), call: new.extra.call, code: code(new) };
        // (But one of who is being answered, which takes the place of theirs, there and on the pill.)
        let mut goes_on = None;
        if let (Some(held), Some((bar, (was, typed)))) = (&self.mind.held, self.bars.iter_mut().find_map(|bar| bar.typing_to().map(|to| (bar, to))))
            && let Some(is) = reply::goes_on(&mut list, held, was, typed)
        {
            bar.answer_goes_on(is);
            goes_on = list.iter().find(|n| n.id == is).filter(|new| self.mind.state.goes_on(was, told(new), now)).map(|n| n.id);
        }
        let new: Vec<&notes::Note> = self.mind.held.iter().flat_map(|held| list.iter().rev().filter(|n| goes_on != Some(n.id) && !held.iter().any(|h| h.id == n.id))).collect();
        for new in new.iter().filter(|n| !mail::is(n.id)) {
            self.mind.state.note(told(new), now);
        }
        // (Of new mail one card at most, for all that is told there and what has just come; but each code has its own.)
        let codes = self.mails.codes();
        let mut new: Vec<u32> = new.iter().map(|n| n.id).filter(|id| mail::is(*id)).collect();
        let codes: Vec<_> = codes.into_iter().filter(|code| new.contains(&code.id)).collect();
        new.retain(|id| !codes.iter().any(|code| code.id == *id));
        if !new.is_empty() {
            new.extend(list.iter().map(|n| n.id).filter(|id| mail::is(*id) && !new.contains(id) && self.mind.state.tells(*id) && !self.mind.state.brings_code(*id)).collect::<Vec<_>>());
            if let Some(one) = self.mails.on_pill(&new) {
                let coded: Vec<u32> = list.iter().map(|n| n.id).filter(|id| self.mind.state.brings_code(*id)).collect();
                self.mind.state.keep(|id| !mail::is(id) || id == one.id || coded.contains(&id), now);
                self.mind.state.note(one, now);
            }
        }
        for code in codes {
            self.mind.state.note(code, now);
        }
        list.iter().filter(|n| n.extra.call).for_each(|n| self.mind.state.rings(n.id, now));
        // One put away elsewhere leaves the pill too.
        self.mind.state.keep(|id| id == OURS || list.iter().any(|n| n.id == id || id == mail::MANY && mail::is(n.id)), now);
        if self.talks.notes(&list) {
            post(WM_TALK);
        }
        self.mind.held = Some(list);
        self.speak()?;
        if !self.args.plays().made_up && self.tuned.read {
            self.tuned.quiet = notes::quieted();
            self.tune()?;
        }
        self.hush();
        Ok(())
    }

    /// Windows' own banners as the options and what we hear of say.
    pub fn hush(&mut self) {
        hush(&self.explorer, &self.args.data, &self.chosen, self.args.real && !self.args.plays().fake, &mut self.hushed)
    }

    /// What is typed in the box of notification `id` is sent, if there is anything.
    pub fn send_answer(&mut self, i: usize, id: u32) -> Result<bool> {
        send_answer(&mut self.bars[i], &self.painter, &mut self.mind, id, self.args.plays().fake)
    }

    pub fn press(&self, id: u32, part: notes::Part) {
        press(&self.mind.held, id, part, self.args.plays().fake)
    }

    /// The settings have other mailboxes: they are written down, and the settings window knows. (It writes them from its own copy:
    /// without the new one it would lose it.)
    pub fn keep_mails(&mut self) -> Result<()> {
        self.save_settings();
        self.tell_sheet()
    }

    /// A mailbox has been read or tried (with a trial's step, or 0).
    pub fn mail_came(&mut self, step: usize) -> Result<()> {
        let asked = self.mails.lock().1.is_some();
        if self.mails.came(step, &mut self.chosen) {
            self.keep_mails()?;
        }
        mail_view::pasted(&mut self.bars);
        if let Some(what) = mail::sees(step) {
            mail_view::plays(&mut self.bars, &mut self.mails, &mut self.chosen, what)?;
        }
        self.bars.iter_mut().for_each(|bar| bar.mail(&self.mails));
        self.tune()?;
        // (Windows Hello had the keyboard, and the panel goes when that is elsewhere.)
        if asked && self.mails.lock().1.is_none() {
            post(WM_KEYBOARD);
        }
        Ok(())
    }

    /// The message that notification is of is opened in the quick settings' mail; or the list, by the one that stands for several.
    pub fn mail_opens(&mut self, i: usize, id: u32) -> Result<()> {
        let told = self.mails.told(id).map(|(of, message)| (of.clone(), message.clone()));
        // (The looks of Windows have no such panel: there it is the mailbox on the web, of a provider that is known.)
        if self.bars.first().is_some_and(Bar::flat) {
            mail::put_away(&[id]);
            if let Some(provider) = told.as_ref().and_then(|(of, _)| of.provider()) {
                if self.args.trial { eprintln!("would open a mailbox on the web") } else { wins::launch(provider.web) }
            }
            return Ok(());
        }
        let i = hooks::of(&self.bars, i, Part::Status);
        self.clear(i)?;
        self.bars[i].quick_view(lumbak_core::quick::Tile::Mail);
        if let Some((of, message)) = &told {
            self.bars[i].mail_reads(of, message);
        }
        self.open_quick(i)?;
        self.take_keyboard();
        Ok(())
    }

    /// The mailboxes are listened to as the options say; up to where each was told is written down, and there is word of other notifications.
    /// The end of each turn of the loop.
    pub fn mails_heard(&mut self) {
        self.mails.listens(self.chosen.mail_notices, self.chosen.code_notices && self.chosen.pill_notifications, self.mind.mail_off());
        if let Some(marks) = self.mails.marks().filter(|marks| *marks != self.pins.mail_marks) {
            self.pins.mail_marks = marks;
            write_down(self.keep.as_deref(), "up to where the mail was told wasn't written down", |dir| self.pins.save(dir));
        }
        if self.mails.has_news() {
            post(WM_MAIL_NEWS);
        }
    }
}
