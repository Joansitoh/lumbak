//! What the pill and its panel go by, and how every bar is told of it.
use crate::*;

/// The id of a notification of our own on the pill: Windows counts its own up from 1.
pub const OURS: u32 = u32::MAX;

/// What lumbak itself says on the pill, under its own icon: the one its file has.
pub fn ours(title: String, text: String) -> pill::Notification {
    pill::Notification { id: OURS, title, text, sender: ourselves().into(), call: false, code: None }
}

pub fn ourselves() -> &'static str {
    static US: OnceLock<String> = OnceLock::new();
    US.get_or_init(|| std::env::current_exe().map(|exe| exe.to_string_lossy().into_owned()).unwrap_or_default())
}

/// What the pill and its panel go by.
pub struct Mind {
    pub state: pill::State,
    /// The notifications Windows holds (none known before the first read), and the picture of
    /// what is playing.
    pub held: Option<Vec<notes::Note>>,
    /// Of those, the ones that were there with their panel open, by Windows' ids: they are no news.
    pub looked: Vec<u32>,
    /// Whether they are quiet (none: Windows can't say), and the app that was just turned off, which can still be undone (`silence`).
    pub quiet: Option<bool>,
    pub rule: pill::Rule,
    pub off: Option<silence::Off>,
    pub cover: Option<Arc<Icon>>,
    /// And all the others that have something to play.
    pub sources: sources::Sources,
    /// Where that is, if it has a length.
    pub played: Option<Played>,
    /// And what only the big player says of it.
    pub more: player::Now,
    /// Its app's own button that goes with it, as the like, and in which window.
    pub own: Option<(isize, Button)>,
    /// The month the panel shows, when it isn't this one.
    pub month: Option<(i32, u8)>,
    /// A timer of the thread: it runs while the pill says something that passes, and is 0 otherwise.
    pub passing: usize,
    /// What the user wrote that there is to do, and where it is written, if anywhere.
    pub todo: Todo,
    pub todo_in: Option<PathBuf>,
    /// The big player, while it is off its bar; and the passwords.
    pub float: float::Float,
    pub pinned: pinned::Pinned,
}

/// The bar whose card of a notification is being read, or answered. The others have none meanwhile: their pills tell of it in a
/// line, and all have it again when it is left.
pub fn reader(bars: &[Bar]) -> Option<usize> {
    bars.iter().position(Bar::on_notice).or_else(|| teller(bars))
}

/// The only bar that tells of what is new, the main one's to begin with, and while the one chosen isn't there; none if they all do.
pub fn teller(bars: &[Bar]) -> Option<usize> {
    let on = &bars.first()?.chosen().notices_on;
    (on != settings::ALL).then(|| bars.iter().position(|bar| bar.screen.id == *on).unwrap_or(0))
}

/// Every bar tells of the notification as it has to.
pub fn all_told(bars: &[Bar], notified: bool) -> bool {
    let reader = reader(bars);
    bars.iter().all(|bar| bar.told(notified && reader.is_none_or(|on| bars[on].beside_bar(bar))))
}

impl Mind {
    pub fn new() -> Mind {
        Mind { state: pill::State::default(), sources: Default::default(), held: None, looked: Vec::new(), quiet: Some(false), rule: Default::default(), off: None, cover: None, played: None, more: Default::default(), own: None, month: None, passing: 0, todo: Todo::default(), todo_in: None, float: Default::default(), pinned: Default::default() }
    }

    /// The bars that are only what the user has taken off the others, for what is done to every bar.
    pub fn free_mut(&mut self) -> impl Iterator<Item = &mut Bar> {
        self.float.bar_mut().into_iter().chain(self.pinned.bar_mut())
    }

    /// What there is to do is another, and is written down.
    pub fn do_this(&mut self, does: impl FnOnce(&mut Todo)) {
        does(&mut self.todo);
        plan::with(|plan| plan.todo = self.todo.things.clone());
        if let Some(Err(e)) = self.todo_in.as_deref().map(|dir| std::fs::create_dir_all(dir).and_then(|_| self.todo.save(dir))) {
            eprintln!("lumbak: what there is to do wasn't saved: {e}");
        }
    }

    /// The pill of every bar says what is most pressing now, an open panel shows what there is,
    /// and one timer is left for when that may change by itself.
    pub fn speak(&mut self, painter: &Painter, bars: &mut [Bar], icons: &mut Icons) -> Result<()> {
        let now = Instant::now();
        // A timer that ran out says so, once.
        if let Some(over) = self.state.timer.take_if(|t| t.state(now) == Status::Over) {
            let title = if over.kind() == Kind::Focus { say("Focus is over", "Fin de la concentración") } else { say("Time is up", "Se acabó el tiempo") };
            self.state.note(ours(title.into(), String::new()), now);
            beep();
        }
        self.state.hour = unsafe { GetLocalTime() }.wHour as u8;
        if let Some(chosen) = bars.first().map(Bar::chosen) {
            (self.state.hide_notifications, self.state.hide_media) = (!chosen.pill_notifications, !chosen.pill_media);
        }
        self.state.turn(now);
        self.own = self.offers();
        let (face, behind) = (pill::face(&self.state, now), pill::behind(&self.state, now));
        let held = || self.held.iter().flatten().map(|n| n.id);
        if bars.iter().any(|bar| bar.opened() == Some(bar.news_panel())) {
            self.looked = held().collect();
        }
        let new = held().filter(|id| !self.looked.contains(id)).count();
        let from: Vec<&str> = self.held.iter().flatten().map(|n| &n.app[..]).collect();
        // (Of a monitor: its pill may be hooked to another edge than its bar.)
        let of = |one: Option<usize>| bars.iter().map(|bar| one.is_none_or(|on| bars[on].beside_bar(bar))).collect::<Vec<bool>>();
        let (reads, says) = (of(reader(bars)), of(teller(bars)));
        for ((bar, reads), says) in bars.iter_mut().zip(reads).zip(says) {
            // (Where nothing is told its pill doesn't say it either; nor does ever a menu bar, where they are cards and nothing else.)
            let face = if says && !bar.is_menu() { &face } else { &behind };
            bar.know(ourselves(), icons);
            mail::senders(bar.chosen()).for_each(|sender| bar.know(sender, icons));
            bar.noted(painter, new > 0)?;
            bar.heard(painter, icons, &from, new)?;
            // (On a card of its own a notification covers nothing the pill says. And a card that goes is told what it goes into.)
            let notice = self.notice(now).filter(|_| reads);
            if notice.is_none() {
                bar.say(face, icons, self.cover.as_ref())?;
            }
            bar.notice(painter, notice.as_ref(), icons)?;
            bar.say(if bar.noticed() { &behind } else { face }, icons, self.cover.as_ref())?;
            if bar.playing() {
                bar.hear(self.more(bar.sings()));
            }
            bar.song(painter, self.state.media.as_ref(), self.cover.as_ref(), icons)?;
            if bar.joined() {
                self.home(|home| bar.days(home))?;
            }
            match bar.opened() {
                Some(Panel::Home) => self.home(|home| bar.head(painter, home, icons))?,
                Some(Panel::Start) => self.home(|home| bar.blocks_say(painter, home, icons))?,
                Some(panel @ (Panel::Month | Panel::Widget(Widget::Notes))) => self.home(|home| bar.aside(painter, panel, home, icons))?,
                Some(Panel::Calendar) => self.home(|home| bar.calendar(painter, home))?,
                Some(Panel::Quick) => bar.plan_again(painter)?,
                Some(Panel::Notes) => bar.notes(painter, self.held.as_deref().unwrap_or_default(), icons)?,
                _ => {}
            }
        }
        float::tell(self, painter, bars.first().map(Bar::chosen), icons)?;
        icons.fetch(icons_came);
        unsafe {
            if self.passing != 0 {
                _ = KillTimer(None, self.passing);
            }
            // (A timer may ring a moment early: then the face is the same, and this asks again.)
            self.passing = pill::next_change(&self.state, now).map_or(0, |wait| SetTimer(None, 0, wait.as_millis() as u32 + 15, None));
        }
        Ok(())
    }

    /// The month shown is the one after, or before.
    pub fn turn_month(&mut self, spot: Spot) {
        let t = unsafe { GetLocalTime() };
        let (year, month) = self.month.unwrap_or((t.wYear as i32, t.wMonth as u8));
        self.month = Some(if spot == Spot::Earlier { month::previous(year, month) } else { month::next(year, month) });
    }

    /// What `own` is now.
    pub fn offers(&self) -> Option<(isize, Button)> {
        self.state.media.as_ref().and_then(|track| buttons::beside(&track.app))
    }

    /// What the big player shows besides that; with the lyrics, which are looked for then, if it `sings`.
    pub fn more(&self, sings: bool) -> player::Now {
        let track = self.state.media.as_ref();
        let song = |track: &pill::Track| lumbak_core::lyrics::Song { title: track.title.clone(), artist: track.artist.clone(), length: self.played.map(|p| p.length) };
        player::Now { sound: track.and_then(|track| mixer::of(&track.app)), lyrics: track.filter(|_| sings).map(|track| lyrics::of(song(track))), ..self.more.clone() }
    }

    /// The notification that is news, with what else is known of it.
    pub fn notice(&self, now: Instant) -> Option<bar::Notice<'_>> {
        let note = self.state.notified(now)?;
        let held = self.held.iter().flatten().find(|n| n.id == note.id);
        Some(bar::Notice { note, name: held.map_or(if mail::is(note.id) { say("Mail", "Correo") } else { "lumbak" }, |n| &n.app_name), extra: held.map(|n| &*n.extra).or_else(|| self.off_extra(note)), more: self.state.more(), until: self.state.until() })
    }

    /// What the pill's panel shows now.
    pub fn home<R>(&self, then: impl FnOnce(&Home) -> R) -> R {
        let (t, now) = (unsafe { GetLocalTime() }, Instant::now());
        let months = say(
            ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"],
            ["Enero", "Febrero", "Marzo", "Abril", "Mayo", "Junio", "Julio", "Agosto", "Septiembre", "Octubre", "Noviembre", "Diciembre"],
        );
        let shown = self.month.unwrap_or((t.wYear as i32, t.wMonth as u8));
        // A notification without a title goes by its sender's name.
        let notes: Vec<bar::Noted> =
            self.held.iter().flatten().map(|n| (n.id, &n.app[..], if n.title.is_empty() { &n.app_name[..] } else { &n.title[..] }, &n.text[..], &*n.extra, n.sender(), n.when)).collect();
        then(&Home {
            greeting: greeting_now(),
            date: &today(),
            time: &clock(false, false).0,
            today: Date { year: t.wYear as i32, month: t.wMonth as u8, day: t.wDay as u8 },
            shown,
            month: &format!("{} {}", months[(shown.1 as usize + 11) % 12], shown.0),
            days: say(["M", "T", "W", "T", "F", "S", "S"], ["L", "M", "X", "J", "V", "S", "D"]),
            track: self.state.media.as_ref(),
            cover: self.cover.as_ref(),
            among: Some(&self.sources.among),
            own: self.own.as_ref().map(|own| &own.1),
            played: self.played,
            timer: self.state.timer.filter(|t| t.state(now) != Status::Over).map(|t| {
                let paused = t.state(now) == Status::Paused;
                let kind = match (paused, t.kind()) {
                    (true, _) => say("Paused", "En pausa"),
                    (_, Kind::Focus) => say("Focus", "Concentración"),
                    _ => say("Timer", "Temporizador"),
                };
                (timer::label(t.left(now)), kind, paused)
            }),
            part: self.state.timer.map_or(0.0, |t| t.fraction(now)),
            todo: &self.todo.things,
            notes: &notes,
            quiet: self.quiet,
            off: self.off(),
            volume: match pill::behind(&self.state, now) {
                Face::Volume(v) => Some((v.level, v.muted)),
                _ => None,
            },
        })
    }
}

impl App {
    /// The pill of every bar says what is most pressing now (see [`Mind::speak`]).
    pub fn speak(&mut self) -> Result<()> {
        self.mind.speak(&self.painter, &mut self.bars, &mut self.icons)
    }
}
