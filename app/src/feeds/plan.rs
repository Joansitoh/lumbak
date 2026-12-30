//! The user's calendar while lumbak runs. What there is of it is `lumbak_core::agenda`'s, and how it looks
//! `bar/quick/subview/agenda.rs`'s, and `Bar::month`'s wherever there is a month. What the notes are to remind of shows on its day too: it is
//! theirs (`desk.rs`), and never copied.
//!
//! It is in memory all the time, for the months have its dots; each change is written at once, and if that fails it is tried again each
//! minute, which is `desk::minute`'s, and at the end. As with the notes, what is written is told nowhere else, and nothing with it
//! has a `Debug`.
use crate::{desk, lang};
use lumbak_core::agenda::{self, Agenda, Moment, Read};
use lumbak_core::field::Field;
use lumbak_core::month::{self, Date};
use lumbak_core::{order, todo};
use std::cell::RefCell;
use std::path::PathBuf;
use windows::Win32::Foundation::SYSTEMTIME;
use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::core::w;

/// What a click on something of it does.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Does {
    /// That day is the one chosen; and the month before, the next, and today.
    Day(Date),
    Earlier,
    Later,
    Today,
    /// One of its things is done, or not yet after all; or it goes; and a note that is reminded of that day opens.
    Done(u32),
    Drop(u32),
    Note(u32),
    /// The box; whether what is in it will be reminded of; and it is added.
    Write,
    Bell,
    Add,
}

/// What there is on a day: a thing of its own, or a note's.
pub struct Item {
    pub id: u32,
    pub note: bool,
    pub minute: Option<u16>,
    pub text: String,
    pub done: bool,
    pub remind: bool,
}

pub struct Plan {
    /// Where it is kept. (None, in a trial: nowhere.)
    dir: Option<PathBuf>,
    agenda: Agenda,
    /// Something isn't written yet.
    changed: bool,
    /// The day chosen, and the month that shows.
    pub day: Date,
    pub shown: (i32, u8),
    pub field: Field,
    /// What the user said of the reminder of what is being written.
    bell: Option<bool>,
    /// The one just added, which is to be seen.
    pub fresh: Option<u32>,
    /// What there is to do, as `Mind` has it.
    pub todo: Vec<todo::Thing>,
}

thread_local! {
    static PLAN: RefCell<Plan> = RefCell::new(Plan::new(None));
}

pub fn with<T>(does: impl FnOnce(&mut Plan) -> T) -> T {
    PLAN.with_borrow_mut(does)
}

/// It is kept there.
pub fn begin(dir: Option<PathBuf>) {
    with(|plan| *plan = Plan::new(dir));
}

fn moment(t: &SYSTEMTIME) -> Moment {
    (Date { year: t.wYear.into(), month: t.wMonth as u8, day: t.wDay as u8 }, t.wHour * 60 + t.wMinute)
}

pub fn now() -> Moment {
    moment(&unsafe { GetLocalTime() })
}

/// A day in the pattern of Windows' (`lang::date`).
pub fn named(day: Date, how: windows::core::PCWSTR) -> String {
    lang::date(&SYSTEMTIME { wYear: day.year as u16, wMonth: day.month.into(), wDay: day.day.into(), ..Default::default() }, how)
}

pub fn time(minute: u16) -> String {
    lang::time(Some(&SYSTEMTIME { wYear: 2000, wMonth: 1, wDay: 1, wHour: minute / 60, wMinute: minute % 60, ..Default::default() }), false)
}

/// The day before today, it, or the one after, by its name.
pub fn near(day: Date) -> Option<&'static str> {
    match month::days(day) - month::days(now().0) {
        -1 => Some(crate::say("Yesterday", "Ayer")),
        0 => Some(crate::say("Today", "Hoy")),
        1 => Some(crate::say("Tomorrow", "Mañana")),
        _ => None,
    }
}

/// When that is, shortly: "15:00", "Tomorrow", "Fri 20:00", and "25 Dec" from a week on.
pub fn when(day: Option<Date>, minute: Option<u16>) -> String {
    let ahead = day.map(|day| month::days(day) - month::days(now().0));
    let day = day.map(|day| near(day).map_or_else(|| named(day, if ahead.is_some_and(|n| (0..7).contains(&n)) { w!("ddd") } else { w!("d MMM") }), Into::into));
    [day, minute.map(time)].into_iter().flatten().collect::<Vec<_>>().join(" ")
}

/// What there is on that day, for whoever rests on it: a line for each thing, and how many more there are. None: nothing.
pub fn says(day: Date) -> Option<String> {
    const LINES: usize = 6;
    const LONG: usize = 40;
    let all = with(|plan| plan.of(day));
    let few = if all.len() > LINES { LINES - 1 } else { all.len() };
    let line = |t: &Item| {
        let text = if t.text.chars().count() > LONG { format!("{}…", t.text.chars().take(LONG - 1).collect::<String>().trim_end()) } else { t.text.clone() };
        [t.done.then(|| "✓".into()), t.minute.map(time), Some(text)].into_iter().flatten().collect::<Vec<String>>().join(" ")
    };
    let mut lines: Vec<String> = all[..few].iter().map(line).collect();
    if all.len() > few {
        lines.push(crate::say("{} more", "{} más").replace("{}", &(all.len() - few).to_string()));
    }
    (!lines.is_empty()).then(|| lines.join("\n"))
}

/// How much there is on each of the 42 days from that one: nothing, something, or more.
pub fn marks(from: Date) -> [u8; 42] {
    let (mut all, from) = ([0u8; 42], month::days(from));
    let reminders = desk::about().all;
    with(|plan| {
        let days = plan.agenda.things.iter().map(|t| t.day).chain(reminders.iter().map(|(at, ..)| moment(&lang::local(*at)).0));
        for day in days {
            if let Some(n) = usize::try_from(month::days(day) - from).ok().and_then(|n| all.get_mut(n)) {
                *n = (*n + 1).min(2);
            }
        }
    });
    all
}

/// The next thing of today or tomorrow that isn't done.
pub fn next() -> Option<(Date, Item)> {
    let (today, minute) = now();
    let tomorrow = month::date(month::days(today) + 1);
    with(|plan| [today, tomorrow].into_iter().find_map(|day| {
        let left = |t: &Item| !t.done && (day != today || t.minute.is_none_or(|at| at >= minute));
        plan.of(day).into_iter().find(left).map(|item| (day, item))
    }))
}

/// The loop's minute: what there is to be reminded of now, each with when it was for. (And what couldn't be written is tried again.)
pub fn due() -> Vec<(String, String)> {
    with(|plan| {
        let now = now();
        let due: Vec<_> = plan.agenda.due(now).iter().map(|t| (t.text.clone(), when(Some(t.day).filter(|day| *day != now.0 || t.minute.is_none()), t.minute))).collect();
        if plan.changed || !due.is_empty() {
            plan.save();
        }
        due
    })
}

/// lumbak ends, or Windows does.
pub fn end() {
    // (It may come in the middle of something.)
    _ = PLAN.try_with(|plan| if let Ok(mut plan) = plan.try_borrow_mut() && plan.changed { plan.save() });
}

impl Plan {
    fn new(dir: Option<PathBuf>) -> Plan {
        let (agenda, day) = (dir.as_deref().map(Agenda::load).unwrap_or_default(), now().0);
        // (With one that couldn't be read, it is tried again.)
        Plan { dir, changed: agenda.unread, agenda, day, shown: (day.year, day.month), field: Field::long(agenda::LONG), bell: None, fresh: None, todo: Vec::new() }
    }

    fn save(&mut self) {
        let Some(dir) = &self.dir else { return };
        if self.agenda.unread {
            let read = Agenda::load(dir);
            if !read.unread {
                self.agenda.joins(read);
            }
        }
        let wrote = std::fs::create_dir_all(dir).and_then(|_| self.agenda.save(dir));
        if let (Err(e), false) = (&wrote, self.changed) {
            eprintln!("lumbak: the calendar wasn't saved: {e}");
        }
        self.changed = wrote.is_err();
    }

    /// What there is on that day: first what is for all of it, and then by its time.
    pub fn of(&self, day: Date) -> Vec<Item> {
        let mut all: Vec<Item> = self.agenda.things.iter().filter(|t| t.day == day).map(|t| Item { id: t.id, note: false, minute: t.minute, text: t.text.clone(), done: t.done, remind: t.remind }).collect();
        for (at, id, title) in desk::about().all {
            let (on, minute) = moment(&lang::local(at));
            if on == day {
                let text = if title.is_empty() { crate::say("New note", "Nota nueva").into() } else { title };
                all.push(Item { id, note: true, minute: Some(minute), text, done: false, remind: true });
            }
        }
        order::few(&mut all, |t| (t.minute, t.note, t.id));
        all
    }

    /// What is written so far, read; and whether it will be reminded of (none: it can't, with nothing in it or once that is over).
    pub fn read(&self) -> (Read, Option<bool>) {
        let read = agenda::read(self.field.text(), now().0);
        let can = !self.field.text().trim().is_empty() && agenda::rings(read.day.unwrap_or(self.day), read.minute) > now();
        let bell = can.then(|| self.bell.unwrap_or(read.minute.is_some()));
        (read, bell)
    }

    /// The day so many after the one chosen is, now.
    pub fn step(&mut self, days: i64) {
        self.does(Does::Day(month::date(month::days(self.day) + days)));
    }

    /// The box has something else in it.
    pub fn wrote(&mut self) {
        if self.field.text().is_empty() {
            self.bell = None;
        }
    }

    pub fn does(&mut self, what: Does) {
        match what {
            Does::Day(day) => (self.day, self.shown) = (day, (day.year, day.month)),
            Does::Today => self.does(Does::Day(now().0)),
            Does::Earlier => self.shown = month::previous(self.shown.0, self.shown.1),
            Does::Later => self.shown = month::next(self.shown.0, self.shown.1),
            Does::Done(id) => {
                self.agenda.turn(id);
                self.save();
            }
            Does::Drop(id) => {
                self.agenda.drop(id);
                self.save();
            }
            Does::Bell => self.bell = self.read().1.map(|on| !on),
            Does::Add => {
                let (read, bell) = self.read();
                let day = read.day.unwrap_or(self.day);
                // (What there is no room for stays in the box.)
                if let Some(id) = self.agenda.add(day, read.minute, &read.text, bell == Some(true)) {
                    self.field.clear();
                    (self.bell, self.fresh) = (None, Some(id));
                    self.does(Does::Day(day));
                    self.save();
                }
            }
            Does::Note(_) | Does::Write => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("lumbak2-plan-{}-{name}", std::process::id()));
        _ = std::fs::remove_dir_all(&dir);
        dir
    }

    fn write(line: &str) {
        with(|plan| {
            plan.field.paste(line);
            plan.does(Does::Add);
        });
    }

    fn texts(day: Date) -> Vec<String> {
        with(|plan| plan.of(day).into_iter().map(|t| t.text).collect())
    }

    #[test]
    fn what_is_added_goes_to_its_day_and_is_there_the_next_time() {
        let dir = dir("added");
        begin(Some(dir.clone()));
        let today = now().0;
        let tomorrow = month::date(month::days(today) + 1);
        write("Dentist tomorrow 15:00");
        // It is the day that is chosen now, and what says none goes there; what is for the whole day is first.
        assert!(with(|plan| plan.day == tomorrow && plan.field.text().is_empty()));
        write("Call Maya");
        assert_eq!(texts(tomorrow), ["Call Maya", "Dentist"]);
        assert!(with(|plan| plan.of(tomorrow).iter().map(|t| t.remind).eq([false, true])));
        assert_eq!((marks(today)[0], marks(today)[1]), (0, 2));
        assert!(next().is_some_and(|(day, item)| day == tomorrow && item.text == "Call Maya"));
        begin(Some(dir));
        assert_eq!(texts(tomorrow), ["Call Maya", "Dentist"]);
        begin(None);
    }

    #[test]
    fn a_reminder_is_the_time_s_unless_the_bell_says_otherwise() {
        begin(None);
        let bell = |line: &str| with(|plan| { plan.field.clear(); plan.wrote(); plan.field.paste(line); plan.read().1 });
        assert_eq!([bell(""), bell("Call tomorrow"), bell("Call tomorrow 15:00"), bell("Call 1/1/2020 15:00")], [None, Some(false), Some(true), None]);
        assert_eq!(with(|plan| { plan.field.clear(); plan.field.paste("Call tomorrow"); plan.does(Does::Bell); plan.read().1 }), Some(true));
        // With the box empty, that was of what isn't there any more.
        assert_eq!(bell("Call tomorrow"), Some(false));
        begin(None);
    }

    /// What was for a time while the PC was off is told once, with when it was.
    #[test]
    fn what_is_due_is_told_once() {
        begin(None);
        let yesterday = month::date(month::days(now().0) - 1);
        with(|plan| plan.agenda.add(yesterday, Some(600), "Call", true));
        assert_eq!(due(), [("Call".to_string(), when(Some(yesterday), Some(600)))]);
        assert!(due().is_empty());
        begin(None);
    }

    #[test]
    fn what_the_notes_remind_of_is_on_its_day_and_stays_theirs() {
        begin(None);
        desk::begin(None);
        let at = desk::now() + 3 * 24 * 3600;
        let day = moment(&lang::local(at)).0;
        desk::with(|desk| {
            let id = desk.notes.add(lumbak_core::notes::FIRST, 1).unwrap();
            desk.notes.write(id, "☐Shopping\nmilk", 1);
            desk.notes.remind(id, Some(at));
        });
        assert_eq!(texts(day), ["Shopping"]);
        assert!(marks(now().0)[3..5].contains(&1) && with(|plan| plan.agenda.things.is_empty()));
        desk::begin(None);
        assert!(texts(day).is_empty());
    }
}
