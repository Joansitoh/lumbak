//! The Performance page: what lumbak itself uses (`crate::own`). Its words are laid out as any page's; what changes
//! while one looks is here. The numbers are figures already painted (`Digits`), asked for by a timer that runs only
//! while the page can be seen; the lines are one picture, painted when there is a new minute, that comes through
//! the one before.
use super::*;
use lumbak_compose::line;
use lumbak_core::own::{self as told, History, Point, Read};
use lumbak_platform::{awake, own as reads};
use windows::Win32::UI::WindowsAndMessaging::{KillTimer, SetTimer};

/// From one look to the next, ms; and to the first with a processor's share to tell, which is of the time between two.
const EVERY: u32 = 2000;
const SOON: u32 = 500;

/// Inside a card, from its edge.
const PAD: f32 = 18.0;
/// The numbers' card, and a number.
const NUMBERS: f32 = 88.0;
const BIG: f32 = 26.0;
/// The lines' card: its head, a chart, what is between the two, and where the lines start.
const TOP: f32 = 48.0;
const CHART: f32 = 60.0;
const BREAK: f32 = 22.0;
const LEFT: f32 = 156.0;
/// From the scale's words to the line; how thick this one is, and the room around it for that.
const SCALE: f32 = 10.0;
const LINE: f32 = 1.75;
const AIR: f32 = 2.0;
/// None of it, and all: as in the load's panel.
const FAINT: Color = Color { A: 28, ..WHITE };

/// Where what changes goes, in the page.
pub(super) struct Places {
    /// The big numbers' corners.
    big: [(f32, f32); 3],
    /// The lines' picture, all of it.
    lines: Shape,
    /// Where the rows' values end, and the middle of each.
    right: f32,
    rows: [f32; 4],
}

impl Plan<'_> {
    /// What the page holds, from `y` down. Where it ends.
    pub(super) fn usage(&mut self, x: f32, y: f32, w: f32) -> Result<f32> {
        let say = crate::say::<&'static str>;
        let (pad, air, round) = (self.px(PAD), self.px(14.0), self.px(16.0));

        let third = (w / 3.0).floor();
        self.fill(Shape { x, y, w, h: self.px(NUMBERS), r: round }, RAISED);
        let mut big = [(0.0, y + self.px(12.0)); 3];
        for (n, name) in [say("Memory", "Memoria"), say("Processor", "Procesador"), say("Average since it started", "Media desde que arrancó")].into_iter().enumerate() {
            big[n].0 = x + third * n as f32 + pad;
            self.word(Pen::Dim, name, big[n].0, y + self.px(NUMBERS - 23.0), third - pad)?;
        }

        let top = y + self.px(NUMBERS) + air;
        let (chart, between, left) = (self.px(CHART), self.px(BREAK), self.px(LEFT));
        let high = self.px(TOP) + 2.0 * chart + between + pad;
        self.fill(Shape { x, y: top, w, h: high, r: round }, RAISED);
        let often = say("One point a minute", "Un punto por minuto");
        self.word(Pen::Face, say("Last 3 hours", "Últimas 3 horas"), x + pad, top + self.px(24.0), f32::MAX)?;
        self.word(Pen::Dim, often, x + w - pad - self.wide(Pen::Dim, often)?, top + self.px(24.0), f32::MAX)?;
        for (n, name) in [say("Memory", "Memoria"), say("Processor", "Procesador")].into_iter().enumerate() {
            let y = top + self.px(TOP) + (chart + between) * n as f32;
            self.word(Pen::Face, name, x + pad, y + self.px(8.0), f32::MAX)?;
            self.word(Pen::Dim, "0", x + pad + left - self.px(SCALE) - self.wide(Pen::Dim, "0")?, y + chart - self.px(8.0), f32::MAX)?;
            for y in [y, y + chart - 1.0] {
                self.fill(Shape { x: x + pad + left, y, w: w - 2.0 * pad - left, h: 1.0, r: 0.0 }, FAINT);
            }
        }
        let around = self.px(AIR);
        let lines = Shape { x: x + pad, y: top + self.px(TOP) - around, w: w - 2.0 * pad + around, h: 2.0 * (chart + around) + between, r: 0.0 };

        // (Their values' place: they change by themselves.)
        let from = top + high + air;
        let value = || Control::Said("");
        let end = self.rows(x, from, w, &[
            (say("Running for", "En marcha desde hace"), say("Without the time the PC slept.", "Sin contar el tiempo que el PC ha dormido."), value(), true),
            (say("Processor time used", "Tiempo de procesador usado"), say("Since lumbak started.", "Desde que arrancó lumbak."), value(), true),
            (say("Most memory", "Memoria máxima"), say("The most it has used at any moment.", "Lo máximo que ha usado en algún momento."), value(), true),
            (say("Threads", "Hilos"), say("lumbak's own and those Windows adds.", "Los de lumbak y los que añade Windows."), value(), true),
        ])?;
        let row = self.row;
        self.usage = Some(Places { big, lines, right: x + w - pad, rows: std::array::from_fn(|n| from + row * n as f32 + row / 2.0) });
        self.note(say("With this window open it uses a little more: the window is lumbak's too.", "Con esta ventana abierta consume algo más: la ventana también es de lumbak."), x, end, w)
    }
}

/// What changes in the page, while it shows.
pub(super) struct Usage {
    places: Places,
    big: [Digits; 3],
    /// Each with what it says.
    rows: [(Digits, String); 4],
    lines: Surface,
    /// The minute of the last point in the lines.
    drawn: u64,
    /// The last look, and whether there have been two of them: then there is a share of the processor to tell.
    before: Read,
    told: bool,
    /// Its timer; 0 while the page can't be seen. It ends with the page.
    timer: usize,
}

impl Usage {
    pub(super) fn new(painter: &Painter, places: Places, texts: &[Text; 7], scale: f32, under: &Surface) -> Result<Usage> {
        let big = Text::new(painter, (BIG * scale).round(), 600, WHITE)?;
        let inside = under.visual().Children()?;
        let numbers = |text: &Text| -> Result<Digits> {
            let digits = Digits::new(painter, text, FIGURES, PLACES)?;
            inside.InsertAtTop(digits.visual())?;
            Ok(digits)
        };
        let dim = &texts[Pen::Dim as usize];
        let (big, rows) = ([numbers(&big)?, numbers(&big)?, numbers(&big)?], [numbers(dim)?, numbers(dim)?, numbers(dim)?, numbers(dim)?].map(|digits| (digits, String::new())));
        for (digits, (x, y)) in big.iter().zip(places.big) {
            digits.place(x, y)?;
        }
        let (lines, drawn) = draw(painter, places.lines, texts, scale, under)?;
        let before = crate::program::own::look();
        let mut usage = Usage { places, big, rows, lines, drawn, before, told: false, timer: 0 };
        usage.show(&before)?;
        usage.wake();
        Ok(usage)
    }

    pub(super) fn ticks(&self, timer: usize) -> bool {
        self.timer == timer && timer != 0
    }

    /// Whether the page can be seen, asked at every turn of the loop: out of sight nothing is looked at.
    pub(super) fn seen(&mut self, window: HWND) {
        let seen = awake::now() && !unsafe { IsIconic(window) }.as_bool();
        if seen && self.timer == 0 {
            // (Count from now: what happened meanwhile is not what it uses now.)
            self.before = crate::program::own::look();
            self.wake();
        } else if !seen {
            self.rest();
        }
    }

    fn wake(&mut self) {
        self.timer = unsafe { SetTimer(None, 0, SOON, None) };
    }

    fn rest(&mut self) {
        if self.timer != 0 {
            unsafe { _ = KillTimer(None, std::mem::take(&mut self.timer)) };
        }
    }

    /// The timer fired: the numbers are these now, and the lines have a minute more if there is one. The lines it had
    /// until now, on their way out.
    pub(super) fn tick(&mut self, painter: &Painter, texts: &[Text; 7], scale: f32, under: &Surface) -> Result<Option<Surface>> {
        self.timer = unsafe { SetTimer(None, self.timer, EVERY, None) };
        let now = crate::program::own::look();
        self.big[1].show(&told::percent(crate::program::own::share(&now, &self.before)))?;
        if !std::mem::replace(&mut self.told, true) {
            arrive(self.big[1].visual())?;
        }
        self.show(&now)?;
        self.before = now;
        if crate::program::own::history(History::minute) == self.drawn {
            return Ok(None);
        }
        let (lines, drawn) = draw(painter, self.places.lines, texts, scale, under)?;
        lines.cross(&self.lines, 220)?;
        self.drawn = drawn;
        Ok(Some(std::mem::replace(&mut self.lines, lines)))
    }

    /// All that one look is enough for.
    fn show(&mut self, now: &Read) -> Result<()> {
        let (running, average) = crate::program::own::since_start(now);
        self.big[0].show(&told::memory(now.megabytes()))?;
        self.big[2].show(&told::percent(average))?;
        let values = [told::running(running), told::spent(now.used), told::memory(told::megabytes(now.peak)), reads::threads().to_string()];
        for (((digits, was), value), y) in self.rows.iter_mut().zip(values).zip(self.places.rows) {
            if *was != value {
                digits.show(&value)?;
                digits.place(self.places.right - digits.wide(&value), y - digits.high() / 2.0)?;
                *was = value;
            }
        }
        Ok(())
    }
}

impl Drop for Usage {
    fn drop(&mut self) {
        self.rest();
    }
}

/// All a number here is written with, and how long the longest is ("23 h 59 min").
const FIGURES: &str = "0123456789. %MBdhmins";
const PLACES: usize = 12;

/// The two lines with their highest and their scale, as the points are now, in their place; and the last one's minute.
fn draw(painter: &Painter, at: Shape, texts: &[Text; 7], scale: f32, under: &Surface) -> Result<(Surface, u64)> {
    let lines = Surface::new(painter, at.w as u32, at.h as u32)?;
    lines.place(at.x, at.y)?;
    let minute = crate::program::own::history(|history| lines.paint(|dc| paint(dc, history, at.w, &texts[Pen::Dim as usize], scale)).map(|_| history.minute()))?;
    under.visual().Children()?.InsertAtTop(lines.visual())?;
    Ok((lines, minute))
}

fn paint(dc: &Context, history: &History, wide: f32, dim: &Text, scale: f32) -> Result<()> {
    let px = |v: f32| (v * scale).round();
    let (left, air, high) = (px(LEFT), px(AIR), px(CHART));
    let most = (history.highest(|p| p.memory), history.highest(|p| p.share));
    let whole = (told::memory_scale(most.0.unwrap_or(0.0)), told::share_scale(most.1.unwrap_or(0.0)));
    type Line = (fn(&Point) -> f32, f32, String, Option<String>);
    let both: [Line; 2] = [
        (|p| p.memory, whole.0, format!("{:.0} MB", whole.0), most.0.map(told::memory)),
        (|p| p.share, whole.1, told::percent(whole.1), most.1.map(told::percent)),
    ];
    let words_h = dim.measure("0")?.1;
    for (n, (value, whole, top, highest)) in both.into_iter().enumerate() {
        let y = air + (high + px(BREAK)) * n as f32;
        dim.draw(dc, &top, left - px(SCALE) - dim.measure(&top)?.0, y + px(8.0) - words_h / 2.0, f32::MAX)?;
        if let Some(highest) = highest {
            dim.draw(dc, &format!("{} {highest}", crate::say("High", "Máx.")), 0.0, y + px(30.0) - words_h / 2.0, f32::MAX)?;
        }
        let parts = history.points().iter().map(|point| point.as_ref().map(|p| value(p) / whole));
        line(dc, parts, Shape { x: left, y, w: wide - left - air, h: high, r: 0.0 }, LINE * scale, accent::now())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use lumbak_core::settings::Language;
    use std::time::Duration;

    fn texts(painter: &Painter) -> [Text; 7] {
        [(19.0, 600), (13.0, 600), (13.0, 400), (GLYPH, 400), (12.0, 600), (13.0, 600), (13.0, 400)].map(|(size, weight)| Text::new(painter, size, weight, WHITE).unwrap())
    }

    /// The lines come again with each new minute, and not between two: nothing is painted for a number.
    #[test]
    fn the_lines_are_another_picture_only_with_a_new_minute() -> Result<()> {
        crate::program::own::begin(true);
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        let (texts, under) = (texts(&painter), Surface::new(&painter, 660, 700)?);
        let mut plan = Plan::new(&texts, 1.0);
        plan.usage(28.0, 4.0, 604.0)?;
        let mut usage = Usage::new(&painter, plan.usage.unwrap(), &texts, 1.0, &under)?;
        assert!(usage.ticks(usage.timer) && !usage.ticks(0));
        let painted: Vec<bool> = (0..6).map(|_| usage.tick(&painter, &texts, 1.0, &under).map(|old| old.is_some())).collect::<Result<_>>()?;
        assert_eq!(painted, [false, true, false, false, true, false]);
        usage.rest();
        assert!(!usage.ticks(usage.timer), "out of sight it has no timer");
        Ok(())
    }

    /// Whatever it says, a number ends before the next one, and before what its row is about; and a letter of it is
    /// always there to be shown.
    #[test]
    fn every_number_has_its_room() -> Result<()> {
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        let texts = texts(&painter);
        let big = Digits::new(&painter, &Text::new(&painter, BIG, 600, WHITE)?, FIGURES, PLACES)?;
        assert!([told::memory(1023.9), told::percent(100.0)].iter().all(|said| big.wide(said) <= (604.0f32 / 3.0).floor() - PAD));
        let row = Digits::new(&painter, &texts[Pen::Dim as usize], FIGURES, PLACES)?;
        let times = [0, 59, 3599, 86_399, 99 * 86_400 + 82_800].map(Duration::from_secs);
        let said: Vec<String> = times.iter().map(|t| told::running(*t)).chain(times.iter().map(|t| told::spent(*t))).chain([told::memory(1023.9)]).collect();
        for what in &said {
            assert!(what.len() <= PLACES && what.chars().all(|c| row.wide(&c.to_string()) > 0.0), "{what}");
        }
        let widest = said.iter().map(|what| row.wide(what)).fold(0.0, f32::max);
        for (language, ..) in crate::lang::measured() {
            crate::lang::choose(language);
            let mut plan = Plan::new(&texts, 1.0);
            plan.usage(28.0, 4.0, 604.0)?;
            let (right, rows) = plan.usage.as_ref().map(|p| (p.right, p.rows)).unwrap();
            for (pen, what, x, _, _) in plan.words.iter().filter(|w| !w.1.is_empty() && w.3 > rows[0] - ROW / 2.0 && w.3 < rows[3] + ROW / 2.0) {
                assert!(crate::lang::fits(what, plan.wide(*pen, what)?, right - widest - 14.0 - x), "{what}");
            }
        }
        crate::lang::choose(Language::Auto);
        Ok(())
    }
}
