//! The time, in the bar's clock and in words, and what goes with it once a minute.
use crate::*;

/// The one for the hour it is.
pub fn greeting_now() -> &'static str {
    greeting(match unsafe { GetLocalTime() }.wHour {
        5..=11 => pill::Greeting::Morning,
        12..=19 => pill::Greeting::Afternoon,
        _ => pill::Greeting::Evening,
    })
}

pub fn greeting(of: pill::Greeting) -> &'static str {
    match of {
        pill::Greeting::Morning => say("Good morning", "Buenos días"),
        pill::Greeting::Afternoon => say("Good afternoon", "Buenas tardes"),
        pill::Greeting::Evening => say("Good evening", "Buenas noches"),
    }
}

/// The day in words: "Friday, December 25", "viernes, 25 de diciembre".
pub fn today() -> String {
    let t = unsafe { GetLocalTime() };
    let day = say(
        ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"],
        ["domingo", "lunes", "martes", "miércoles", "jueves", "viernes", "sábado"],
    )[t.wDayOfWeek as usize % 7];
    let month = say(
        ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"],
        ["enero", "febrero", "marzo", "abril", "mayo", "junio", "julio", "agosto", "septiembre", "octubre", "noviembre", "diciembre"],
    )[(t.wMonth as usize + 11) % 12];
    say("{day}, {month} {n}", "{day}, {n} de {month}").replace("{day}", day).replace("{month}", month).replace("{n}", &t.wDay.to_string())
}

/// Milliseconds since Windows made this process: what "start to bar on screen" is counted from.
pub fn since_start() -> f64 {
    let (mut made, mut unused) = Default::default();
    let now = unsafe {
        _ = GetProcessTimes(GetCurrentProcess(), &mut made, &mut unused, &mut unused, &mut unused);
        GetSystemTimeAsFileTime()
    };
    let ticks = |t: FILETIME| (t.dwHighDateTime as u64) << 32 | t.dwLowDateTime as u64;
    (ticks(now) - ticks(made)) as f64 / 1e4
}

/// The time as the clock shows it (with the seconds, and the day before it, if the options say), and
/// the ms until it shows another.
// ponytail: with the seconds the clock is painted once a second (some 20 px of text). Its digits as
// `compose::Digits` if that ever shows in the budget.
pub fn clock(seconds: bool, date: bool) -> (String, u32) {
    let t = unsafe { GetLocalTime() };
    // (In halves it has what the region says after it. Whole, always as wide: it moves nothing at ten.)
    let mut text = if lang::halves() { lang::time(Some(&t), seconds) } else { format!("{:02}:{:02}", t.wHour, t.wMinute) };
    if seconds && !lang::halves() {
        text += &format!(":{:02}", t.wSecond);
    }
    if date {
        let month = say(
            ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"],
            ["ene", "feb", "mar", "abr", "may", "jun", "jul", "ago", "sep", "oct", "nov", "dic"],
        )[(t.wMonth as usize + 11) % 12];
        text = format!("{} {month}   {text}", t.wDay);
    }
    let passed = t.wSecond as u32 * 1000 + t.wMilliseconds as u32;
    (text, if seconds { 1000 - passed % 1000 } else { 60_000 - passed } + 20)
}

/// What the bar's clock says, by those options. (A menu bar's has always the day of the week and its date.)
pub fn bar_clock(chosen: &Settings) -> (String, u32) {
    let mac = chosen.look == settings::Look::Macos;
    let (mut text, next) = clock(chosen.clock_seconds, chosen.clock_date || mac);
    if mac {
        text = format!("{} {text}", lang::date(&unsafe { GetLocalTime() }, w!("ddd")).trim_end_matches('.'));
    }
    (text, next)
}

impl App {
    /// Once a minute, on the minute (or once a second, with the seconds): the only thing that runs by itself.
    pub fn minute(&mut self) -> Result<()> {
        let (time, next) = bar_clock(&self.chosen);
        stop_timer(self.minute);
        self.minute = ring_in(next);
        own::minute();
        self.ais.tick();
        self.mails.tick();
        for bar in &mut self.bars {
            bar.tell(&time)?;
            bar.notes_again(&self.painter)?; // (what is "now" there isn't any more)
        }
        // A note has something to remind of.
        if let Some((title, text)) = desk::minute() {
            self.mind.state.note(ours(title, text), Instant::now());
            beep();
        }
        self.speak()?; // the greeting follows the hour
        // A new version takes its place when nothing would be cut short: no panel, menu nor settings open, no
        // timer of the pill's (it is only in memory), and nothing full screen on any monitor with a bar.
        let quiet = || self.opened.is_none() && self.sheet.is_none() && self.welcome.is_none() && self.scene.is_none() && self.latest.is_none() && self.mind.state.timer.is_none() && self.bars.iter().all(|b| fullscreen::monitor(b.screen.rect) == lumbak_core::hide::Monitor::Free);
        if self.updater.tick(&self.chosen, &mut self.pins, quiet) {
            if admin::in_dialog(&self.chosen) { update::offer() } else { self.mind.state.update = Some(Instant::now() + update::ASKS) }
            self.speak()?;
        }
        self.proof.tick();
        // (They take some of it back little by little.)
        if self.args.take && self.chosen.rest_windows && own_start(&self.chosen) && self.rested.is_none_or(|at| at.elapsed() > Duration::from_secs(900)) {
            self.rested = Some(Instant::now());
            lumbak_core::aside::spawn(lumbak_platform::rest::windows_start);
        }
        if self.args.take && (!HIDDEN.load(Relaxed) || !tray::on()) {
            let (dir, strips) = (self.args.data.clone(), strips(&self.bars));
            self.explorer.ask(move || take_over(&dir, strips));
        }
        Ok(())
    }
}
