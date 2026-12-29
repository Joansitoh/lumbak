//! The calendar as Windows 10 has it, without its agenda: the time with its seconds, the day in words (a click on it
//! goes back to today), and a month of six weeks, which the arrows change. All as the user has Windows write it, and
//! the weeks start on their day.
//!
//! The seconds are [`Digits`], so they paint nothing. Their timer is there while this is open and no longer.
//!
//! Windows 8.1's and Windows 7's are the same on another [`Page`]: white, the month at the left and a clock with hands at
//! the right.
use super::frame7::{self, Foot, Hover};
use super::white::White;
use super::*;
use lumbak_compose::View;
use lumbak_core::month::{self, Date, First};
use windows::Win32::Foundation::SYSTEMTIME;
use windows::Win32::Globalization::{DATE_LONGDATE, DATE_YEARMONTH, ENUM_DATE_FORMATS_FLAGS, GetDateFormatEx, GetLocaleInfoEx, LOCALE_IFIRSTDAYOFWEEK, LOCALE_SSHORTESTDAYNAME1};
use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::Win32::UI::WindowsAndMessaging::KillTimer;
use windows::core::PCWSTR;

/// Where everything goes, px at 100 %.
struct Page {
    size: (f32, f32),
    /// Where words begin; none, and they are in the middle of what they are over.
    edge: Option<f32>,
    /// The top of the time and how big it is, and that of the day.
    time: (f32, f32, u16),
    day: f32,
    /// The line under them.
    line: Option<f32>,
    /// The tops of the month's name, the days' names and the weeks, and the left of these.
    month: f32,
    names: f32,
    weeks: (f32, f32),
    /// The rows of the month's name and of the days' names, a day, and how big what is written on one is.
    head: f32,
    row: f32,
    cell: (f32, f32),
    word: f32,
    /// The arrows: over which day of the week, and what they are.
    arrows: [(f32, &'static str); 2],
    /// The middle of the clock with hands, and how wide that is.
    dial: Option<(f32, f32, f32)>,
}

// Of a real one only its width is known (336, more or less); the rest is ours, on its lines.
const TEN: Page = Page {
    size: (336.0, 185.0 + 6.0 * 40.0 + 7.0),
    edge: Some(24.0),
    time: (10.0, 46.0, 300),
    day: 74.0,
    line: Some(112.0),
    month: 113.0,
    names: 157.0,
    weeks: (7.0, 185.0),
    head: 44.0,
    row: 28.0,
    cell: (46.0, 40.0),
    word: 15.0,
    arrows: [(5.0, "\u{E70E}"), (6.0, "\u{E70D}")],
    dial: None,
};
/// Windows 8.1's: a guess, all of it (docs/WINDOWS81.md).
const EIGHT: Page = Page {
    size: (336.0, 288.0),
    edge: None,
    time: (190.0, 13.0, 400),
    day: 12.0,
    line: None,
    month: 46.0,
    names: 74.0,
    weeks: (12.0, 96.0),
    head: 28.0,
    row: 22.0,
    cell: (30.0, 23.0),
    word: 12.0,
    arrows: [(0.0, "\u{E76B}"), (6.0, "\u{E76C}")],
    dial: Some((278.0, 132.0, 92.0)),
};
/// Windows 7's, with its frame: read off a picture of a real one (docs/WINDOWS7.md, section 2).
const SEVEN: Page = Page {
    size: (352.0, 263.0),
    edge: None,
    time: (184.0, 12.0, 400),
    day: 21.0,
    line: None,
    month: 57.0,
    names: 80.0,
    weeks: (21.0, 97.0),
    head: 18.0,
    row: 16.0,
    cell: (24.0, 15.0),
    word: 12.0,
    arrows: [(-0.1, "\u{EDD9}"), (6.1, "\u{EDDA}")],
    dial: Some((263.0, 114.0, 125.0)),
};
/// Windows Vista's, off a picture too (docs/VISTA.md): the same, smaller.
const VISTA: Page = Page {
    size: (285.0, 229.0),
    time: (149.0, 12.0, 400),
    day: 16.0,
    month: 44.0,
    names: 62.0,
    weeks: (18.0, 78.0),
    cell: (20.0, 13.0),
    arrows: [(-0.2, "\u{EDD9}"), (6.2, "\u{EDDA}")],
    dial: Some((216.0, 94.0, 102.0)),
    ..SEVEN
};
/// How far a month comes from.
const WAY: f32 = 60.0;

/// How much of the words' colour: the light under the pointer, the days' names, and those of other months.
const LIT: u8 = 26;
const FAINT: u8 = 153;
/// Behind today in Windows 7's.
const TODAY: Color = Color { A: 255, R: 0xE2, G: 0xF0, B: 0xFD };
const OUTSIDE: u8 = 102;

const WHEN: (&str, &str) = ("Change date and time settings…", "Cambiar la configuración de fecha y hora…");

/// Its colours: the words, today, and the links.
#[derive(Clone, Copy)]
pub(super) struct Inks {
    pub ink: Color,
    pub accent: Color,
    pub link: Color,
    /// Windows 7's face, thin hands and pale marks.
    pub seven: bool,
}

/// A clock with hands: the hours', the minutes' and the seconds', painted once each and turned by the compositor.
struct Dial {
    hands: [Surface; 3],
    _face: Surface,
    /// How far each has turned since it was made, degrees.
    at: [f32; 3],
}

impl Dial {
    fn new(painter: &Painter, scale: f32, inks: Inks, body: &Rise, (x, y, wide): (f32, f32, f32)) -> Result<Dial> {
        // (An even number of px: what turns has its middle between two.)
        let side = (wide * scale / 2.0).round() * 2.0;
        let (x, y, half) = ((x * scale).round() - side / 2.0, (y * scale).round() - side / 2.0, side / 2.0);
        let made = |draw: &dyn Fn(&Context) -> Result<()>| -> Result<Surface> {
            let on = Surface::new(painter, side as u32, side as u32)?;
            on.paint(draw)?;
            on.place(x, y)?;
            body.hold(on.visual())?;
            Ok(on)
        };
        let faint = Color { A: 60, ..inks.ink };
        let face = made(&|dc| {
            if inks.seven {
                return frame7::face(dc, side);
            }
            let ring = scale.max(1.0);
            fill(dc, Shape { x: 0.0, y: 0.0, w: side, h: side, r: half }, faint)?;
            fill(dc, Shape { x: ring, y: ring, w: side - 2.0 * ring, h: side - 2.0 * ring, r: half }, WHITE)?;
            // The hours: a dot each, the quarters' bigger.
            (0..12).try_for_each(|n| {
                let (sin, cos) = (n as f32 * std::f32::consts::TAU / 12.0).sin_cos();
                let (r, far) = (if n % 3 == 0 { 2.0 } else { 1.0 } * scale, half - 7.0 * scale);
                fill(dc, Shape { x: half + sin * far - r, y: half - cos * far - r, w: 2.0 * r, h: 2.0 * r, r }, inks.ink)
            })
        })?;
        // How long each is, of the radius, how thick, and its colour.
        let hand = |long: f32, thick: f32, tint: Color| {
            made(&move |dc| {
                let (long, thick) = (half * long, (thick * scale / 2.0).round().max(0.5) * 2.0);
                fill(dc, Shape { x: half - thick / 2.0, y: half - long, w: thick, h: long + half * 0.12, r: 0.0 }, tint)
            })
        };
        let hands = if inks.seven { [(0.5, 3.0, frame7::HAND), (0.78, 2.0, frame7::HAND), (0.8, 1.0, frame7::HAND)] } else { [(0.5, 3.0, inks.ink), (0.74, 2.0, inks.ink), (0.8, 1.0, inks.accent)] };
        let [hour, minute, second] = hands.map(|(long, thick, tint)| hand(long, thick, tint));
        Ok(Dial { hands: [hour?, minute?, second?], _face: face, at: [0.0; 3] })
    }

    fn tell(&mut self, now: SYSTEMTIME) -> Result<()> {
        for ((hand, was), to) in self.hands.iter().zip(&mut self.at).zip(angles(now)) {
            // (Always on, never back round.)
            let way = (to - *was).rem_euclid(360.0);
            if way > 0.0 {
                *was += way;
                hand.turn(*was)?;
            }
        }
        Ok(())
    }
}

/// Where the hands point at that time, degrees from the top.
fn angles(now: SYSTEMTIME) -> [f32; 3] {
    let (hour, minute) = (f32::from(now.wHour % 12), f32::from(now.wMinute));
    [hour * 30.0 + minute / 2.0, minute * 6.0, f32::from(now.wSecond) * 6.0]
}

pub(super) struct Calendar {
    scale: f32,
    page: &'static Page,
    dial: Option<Dial>,
    white: Option<White>,
    /// Windows 7's foot, and its light.
    seven: Option<(Foot, Hover)>,
    accent: Color,
    ink: Color,
    big: Text,
    word: Text,
    link: Text,
    /// The time, what it is out of, and what it says.
    time: Digits,
    of: String,
    now: String,
    /// The day in words, and the month's name.
    day: Said<String>,
    name: Said<String>,
    /// The month shown and today, and its days.
    weeks: Said<((i32, u8), Date)>,
    _still: (Option<Plate>, [Surface; 3]),
    light: Light,
    /// The arrows' first.
    spots: Vec<(Shape, Spot)>,
    /// Windows' number of the timer for the next second; 0 without one.
    timer: usize,
    view: View,
}

/// A date as the user has Windows write it.
pub(super) fn written(date: Date, how: ENUM_DATE_FORMATS_FLAGS) -> String {
    let mut text = [0u16; 128];
    let day = SYSTEMTIME { wYear: date.year as u16, wMonth: date.month.into(), wDay: date.day.into(), ..Default::default() };
    let n = unsafe { GetDateFormatEx(crate::lang::locale(), how, Some(&day), None, Some(&mut text), None) };
    String::from_utf16_lossy(&text[..(n as usize).saturating_sub(1)]) // (it counts the 0 at the end)
}

/// Something that locale says (none: the user's own).
fn locale(of: PCWSTR, what: u32) -> String {
    let mut text = [0u16; 32];
    let n = unsafe { GetLocaleInfoEx(of, what, Some(&mut text)) };
    String::from_utf16_lossy(&text[..(n as usize).saturating_sub(1)])
}

/// The day the user's weeks start on: their region's habit, whatever the language.
// ponytail: Monday, or Sunday as in the Americas. Where they start on a Saturday it is Sunday here.
fn first() -> First {
    if matches!(&*locale(PCWSTR::null(), LOCALE_IFIRSTDAYOFWEEK), "5" | "6") { First::Sunday } else { First::Monday }
}

/// The figures and whatever else is in that time, once each.
fn signs(time: &str) -> String {
    let mut all = String::from("0123456789");
    time.chars().for_each(|c| if !all.contains(c) { all.push(c) });
    all
}

impl Calendar {
    fn px(&self, v: f32) -> f32 {
        (v * self.scale).round()
    }

    fn new(painter: &Painter, scale: f32, page: &'static Page, inks: Inks, body: &Rise) -> Result<Self> {
        let px = |v: f32| (v * scale).round();
        let Inks { ink, accent, link, seven } = inks;
        let part = |much: u8| Color { A: much, ..ink };
        // (A white one: with its foot, and what is around it.)
        let (size, says) = ((px(page.size.0), px(page.size.1)), crate::say(WHEN.0, WHEN.1));
        let white = (ink != WHITE && !seven).then(|| White::new(painter, scale, body, size, link, says)).transpose()?;
        let seven = seven.then(|| Ok::<_, windows::core::Error>((Hover::new(painter, scale, body, false)?, Foot::new(painter, scale, body, size, frame7::BAND, &[(says, "timedate.cpl")])?))).transpose()?.map(|(hover, foot)| (foot, hover));
        let big = Text::named(painter, "Segoe UI", px(page.time.1), page.time.2, ink)?;
        let (word, small, sign) = (Text::plain(painter, px(page.word), 400, ink)?, Text::plain(painter, px(12.0), 400, part(FAINT))?, Text::plain_glyphs(painter, px(if page.dial.is_some() { 10.0 } else { 12.0 }), ink)?);
        let light = Light::new(painter, part(LIT))?;
        light.plates.iter().try_for_each(|plate| body.hold(plate.visual()))?;
        let line = page.line.map(|y| Plate::new(painter, Shape { x: 0.0, y: px(y), w: px(page.size.0), h: px(1.0).max(1.0), r: 0.0 }, part(LIT))).transpose()?;
        line.iter().try_for_each(|line| body.hold(line.visual()))?;
        let dial = page.dial.map(|at| Dial::new(painter, scale, inks, body, at)).transpose()?;
        let (cell, left) = (page.cell, page.weeks.0);
        let now = flat::clock(true)[0].clone();
        let of = signs(&now);
        let time = Digits::new(painter, &big, &of, now.chars().count() + 4)?;
        body.hold(time.visual())?;

        // The arrows, whose middles are over those of two days of a week; and the days' names.
        let mut spots = Vec::new();
        let side = px(page.head);
        let mut arrow = |(n, what): (f32, &str), spot: Spot| -> Result<Surface> {
            let at = Shape { x: px(left) + px(cell.0) * n + ((px(cell.0) - side) / 2.0).round(), y: px(page.month), w: side, h: side, r: 0.0 };
            let on = Surface::new(painter, side as u32, side as u32)?;
            let (w, h) = sign.measure(what)?;
            on.paint(|dc| sign.draw(dc, what, ((side - w) / 2.0).round(), ((side - h) / 2.0).round(), f32::MAX))?;
            on.place(at.x, at.y)?;
            body.hold(on.visual())?;
            spots.push((at, spot));
            Ok(on)
        };
        let arrows = [arrow(page.arrows[0], Spot::Earlier)?, arrow(page.arrows[1], Spot::Later)?];
        let wide = px(left) + px(cell.0) * 7.0;
        let names = Surface::new(painter, wide as u32, px(page.row) as u32)?;
        let from = if first() == First::Sunday { 6 } else { 0 };
        names.paint(|dc| {
            (0..7u32).try_for_each(|i| {
                // (Windows counts them from Monday.)
                let name = locale(crate::lang::locale(), LOCALE_SSHORTESTDAYNAME1 + (i + from) % 7);
                let (w, h) = small.measure(&name)?;
                small.draw(dc, &name, px(left) + px(cell.0) * i as f32 + ((px(cell.0) - w) / 2.0).round(), ((px(page.row) - h) / 2.0).round(), f32::MAX)
            })
        })?;
        names.place(0.0, px(page.names))?;
        body.hold(names.visual())?;
        let view = View::new(painter, wide, px(cell.1) * 6.0)?;
        view.place(0.0, px(page.weeks.1))?;
        body.hold(view.visual())?;

        let none = || Surface::new(painter, 1, 1);
        let [up, down] = arrows;
        let nothing = ((0, 0), Date { year: 0, month: 0, day: 0 });
        Ok(Calendar { scale, page, dial, white, seven, accent, ink, big, link: word.tinted(link), word, time, of, now: String::new(), day: Said { says: String::new(), on: none()? }, name: Said { says: String::new(), on: none()? }, weeks: Said { says: nothing, on: none()? }, _still: (line, [up, down, names]), light, spots, timer: 0, view })
    }

    /// The days of that month and what of its neighbours fills six weeks, today's on the accent.
    fn days(&self, painter: &Painter, (year, month): (i32, u8), today: Date) -> Result<Surface> {
        let (w, h, left) = (self.px(self.page.cell.0), self.px(self.page.cell.1), self.px(self.page.weeks.0));
        let on = Surface::new(painter, (left + 7.0 * w) as u32, h as u32 * 6)?;
        let seven = self.seven.is_some();
        let (outside, lit) = (self.word.tinted(Color { A: OUTSIDE, ..self.ink }), self.word.tinted(if seven { self.accent } else { WHITE }));
        on.paint(|dc| {
            for (row, week) in month::six(year, month, first(), today).iter().enumerate() {
                for (i, day) in week.iter().enumerate() {
                    let (x, y, gap) = (left + w * i as f32, h * row as f32, self.px(1.0));
                    if day.today {
                        // (Windows 7's is pale in a line, and all of its cell.)
                        let by = if seven { 0.0 } else { gap };
                        fill(dc, Shape { x: x + by, y: y + by, w: w - 2.0 * by, h: h - 2.0 * by, r: 0.0 }, self.accent)?;
                    }
                    if day.today && seven {
                        fill(dc, Shape { x: x + gap, y: y + gap, w: w - 2.0 * gap, h: h - 2.0 * gap, r: 0.0 }, TODAY)?;
                    }
                    let (says, pen) = (day.date.day.to_string(), if day.today { &lit } else if day.outside { &outside } else { &self.word });
                    let (tw, th) = pen.measure(&says)?;
                    pen.draw(dc, &says, x + ((w - tw) / 2.0).round(), y + ((h - th) / 2.0).round(), f32::MAX)?;
                }
            }
            Ok(())
        })?;
        self.view.visual().Children()?.InsertAtTop(on.visual())?;
        Ok(on)
    }

    /// A line of words from the edge, or in the middle of the first `wide` px; for the body to hold.
    fn line(&self, painter: &Painter, body: &Rise, pen: &Text, what: &str, (y, h): (f32, f32), wide: f32) -> Result<Surface> {
        let (w, th) = pen.measure(what)?;
        let edge = self.px(self.page.edge.unwrap_or(12.0));
        let w = w.min(wide - 2.0 * edge);
        let at = Shape { x: if self.page.edge.is_some() { edge } else { ((wide - w) / 2.0).round() }, y, w, h, r: 0.0 };
        let on = Surface::new(painter, at.w as u32, h as u32)?;
        on.paint(|dc| pen.draw(dc, what, 0.0, ((h - th) / 2.0).round(), at.w))?;
        on.place(at.x, y)?;
        body.hold(on.visual())?;
        Ok(on)
    }

    /// It shows this month and says this day. What gave its place to another is given back, to be kept until it has gone.
    fn show(&mut self, painter: &Painter, body: &Rise, home: &Home, new: bool) -> Result<Vec<Surface>> {
        let mut gone = Vec::new();
        let (year, month) = home.shown;
        let words = [written(home.today, DATE_LONGDATE), written(Date { year, month, day: 1 }, DATE_YEARMONTH)];
        let [day, name] = words;
        let (page, wide) = (self.page, self.px(self.page.size.0));
        // (With no edge of its own the month's name is in the middle of its weeks.)
        let weeks = if page.edge.is_some() { wide } else { 2.0 * self.px(page.weeks.0) + 7.0 * self.px(page.cell.0) };
        if self.day.says != day {
            let on = self.line(painter, body, &self.link, &day, (self.px(self.page.day), self.px(self.page.row)), wide)?;
            gone.push(change(&mut self.day, day, on, new)?);
        }
        if self.name.says != name {
            let on = self.line(painter, body, &self.word, &name, (self.px(page.month), self.px(page.head)), weeks)?;
            gone.push(change(&mut self.name, name, on, new)?);
        }
        if self.weeks.says != (home.shown, home.today) {
            let on = self.days(painter, home.shown, home.today)?;
            let ((was, _), says) = (self.weeks.says, (home.shown, home.today));
            if new || was == home.shown {
                gone.push(change(&mut self.weeks, says, on, new)?);
            } else {
                // As Windows 10 has them, one under another: a later one comes from below. The two are seen
                // together for a moment, which is what tells the way.
                let way = self.px(if home.shown > was { WAY } else { -WAY });
                on.enter_after(15, 0.0, way)?;
                let old = std::mem::replace(&mut self.weeks, Said { says, on }).on;
                old.exit(0.0, -way)?;
                old.fade(0.0)?;
                gone.push(old);
            }
        }
        // (The month's name, and the day's: a click on either comes back to today.)
        self.spots.truncate(2);
        for (on, y, h, wide) in [(&self.day.on, page.day, page.row, wide), (&self.name.on, page.month, page.head, weeks)] {
            let w = on.size().0 as f32;
            let x = page.edge.map_or(((wide - w) / 2.0).round(), |edge| self.px(edge)) - self.px(8.0);
            self.spots.push((Shape { x, y: self.px(y), w: w + self.px(16.0), h: self.px(h), r: 0.0 }, Spot::Today));
        }
        self.spots.extend(self.white.as_ref().map(|white| (white.at, Spot::Go("ms-settings:dateandtime"))));
        self.spots.extend(self.seven.iter().flat_map(|(foot, _)| foot.spots.iter().copied()));
        Ok(gone)
    }

    /// The time is this now, and the timer waits for the next second.
    fn tick(&mut self, painter: &Painter, body: &Rise) -> Result<()> {
        let now = flat::clock(true)[0].clone();
        if now.chars().any(|c| !self.of.contains(c)) {
            // (Noon, where the time has letters.)
            self.of = signs(&now);
            self.time = Digits::new(painter, &self.big, &self.of, now.chars().count() + 4)?;
            body.hold(self.time.visual())?;
            self.now.clear();
        }
        if self.now != now {
            self.time.show(&now)?;
            let x = match (self.page.edge, self.page.dial) {
                // (Under the hands.)
                (_, Some((middle, ..))) => self.px(middle) - (self.time.wide(&now) / 2.0).round(),
                (edge, None) => self.px(edge.unwrap_or_default() - 2.0),
            };
            self.time.place(x, self.px(self.page.time.0))?;
            self.now = now;
        }
        self.stop();
        let clock = unsafe { GetLocalTime() };
        if let Some(dial) = &mut self.dial {
            dial.tell(clock)?;
        }
        self.timer = unsafe { SetTimer(None, 0, 1010 - u32::from(clock.wMilliseconds), None) };
        Ok(())
    }

    /// No more seconds.
    pub fn stop(&mut self) {
        if self.timer != 0 {
            unsafe { _ = KillTimer(None, std::mem::take(&mut self.timer)) };
        }
    }

    pub fn spots(&self) -> &[(Shape, Spot)] {
        &self.spots
    }

    pub fn point(&mut self, on: Option<(Shape, Spot)>) -> Result<()> {
        let on = on.map(|(at, _)| at);
        // (The day in words is the third.)
        let day = on.filter(|at| self.spots.get(2).is_some_and(|(day, _)| day == at));
        let air = self.px(8.0);
        let Some((foot, hover)) = &mut self.seven else { return self.light.go(on) };
        let line = day.map(|at| frame7::underline(Shape { x: at.x + air, w: at.w - 2.0 * air, ..at }));
        hover.mark(on, line.or_else(|| on.and_then(|at| foot.under(at))))
    }
}

impl Drop for Calendar {
    fn drop(&mut self) {
        self.stop();
    }
}

impl Bar {
    /// The calendar shows this; it opens, if it wasn't.
    pub fn calendar(&mut self, painter: &Painter, home: &Home) -> Result<()> {
        let begun = Instant::now();
        let was = self.take_flyout(Panel::Calendar);
        let new = was.is_none();
        let mut fly = match was {
            Some(fly) => fly,
            None => {
                let (old, seven) = (self.windows81(), self.aero());
                let page = if self.titled() { &VISTA } else if seven { &SEVEN } else if old { &EIGHT } else { &TEN };
                let size = (self.px(page.size.0), self.px(page.size.1));
                let (at, inks) = if seven {
                    (self.over_sign(Some(Hit::Clock), size, self.above()), Inks { ink: frame7::BLACK, accent: frame7::LINK, link: frame7::LINK, seven })
                } else if old {
                    (self.over_sign(Some(Hit::Clock), size, self.px(8.0)), Inks { ink: self.ink(Kind::Box), accent: self.link(), link: self.link(), seven })
                } else {
                    (self.corner_of(size.0, size.1), Inks { ink: WHITE, accent: self.accent(false), link: self.accent(true), seven })
                };
                let body = if seven { self.rise7(painter, at, self.glazed(false))? } else { Rise::new(painter, &self.screen, at, self.plain(Kind::Box))? };
                let calendar = calendar::Calendar::new(painter, self.screen.scale, page, inks, &body)?;
                Flyout { panel: Panel::Calendar, at, whole: at, what: What::Calendar(Box::new(calendar)), body, under: None }
            }
        };
        if let What::Calendar(calendar) = &mut fly.what {
            calendar.show(painter, &fly.body, home, new)?.into_iter().for_each(|gone| self.bin(gone));
            if new {
                calendar.tick(painter, &fly.body)?;
            }
        }
        if new {
            // (Windows 7's only fades in.)
            fly.body.come(if self.skin().is_some_and(|s| s.slides) { self.px(flat::RISE) } else { 0.0 })?;
        }
        self.put_flyout(fly);
        if new {
            self.timed("calendar", begun);
            self.lay()?;
        }
        Ok(())
    }

    /// Whether that timer is its next second's.
    pub fn ticks(&self, timer: usize) -> bool {
        // (Or of what is playing, in the pill's panel.)
        (timer != 0 && (timer == self.home.timer || self.start.as_ref().is_some_and(|open| open.song_timer() == timer))) || matches!(self.flyout(), Some(Flyout { what: What::Calendar(calendar), .. }) if calendar.timer == timer)
    }

    /// The next second has come.
    pub fn tick(&mut self, painter: &Painter) -> Result<()> {
        match self.flat.as_mut().and_then(|flat| flat.flyout.as_mut()) {
            Some(Flyout { what: What::Calendar(calendar), body, .. }) => calendar.tick(painter, body),
            _ => self.second(painter),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hands_point_at_the_time() {
        let at = |hour, minute, second| angles(SYSTEMTIME { wHour: hour, wMinute: minute, wSecond: second, ..Default::default() });
        assert_eq!((at(0, 0, 0), at(15, 30, 45)), ([0.0; 3], [105.0, 180.0, 270.0]));
    }

    #[test]
    fn the_figures_are_there_and_what_else_a_time_has_once() {
        assert_eq!((signs("16:05:09"), signs("4:05:09 p. m.")), ("0123456789:".into(), "0123456789: p.m".into()));
    }

    /// Windows takes a date with no more than its day (it works out the weekday), in whatever language.
    #[test]
    fn a_day_is_written_by_windows() {
        let day = written(Date { year: 2026, month: 12, day: 26 }, DATE_LONGDATE);
        assert!(day.contains("26") && day.contains("2026"), "{day}");
        assert!(written(Date { year: 2026, month: 12, day: 1 }, DATE_YEARMONTH).contains("2026"));
    }
}
