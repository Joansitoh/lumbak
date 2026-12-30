//! The notifications as Windows 10 has them: a column at the right edge, from the top of the screen to the bar, that
//! comes in from the side. Each app's together under its name, the last one to say something first, a few until its row
//! is clicked; a click on one does what it is for, and the cross that shows under the pointer puts it away, or all of an
//! app's from its row. At a card's foot, its buttons and the box to answer in ([`reply`]). Under them all, what
//! [`actions`] has; or, in Windows 8.1's pane, [`charm`]. Windows 7's is a white sheet over its flag, and what is over the
//! list and under it is in [`notes7`]. Where they differ in sizes and inks alone is a [`Page`] for each.
//!
//! As in Start, each is painted once, when it comes near what shows, and the compositor rolls them.
use super::actions::Actions;
use super::charm::{self, Charm};
use super::frame7;
use super::notes7::{self, Flag};
use super::*;
use crate::bar::main_pill::reply::{self, Answer, Rows};
use lumbak_compose::{Roll, View};
use lumbak_core::action_center::{Item, Key, list};
use lumbak_core::charm::One;
use lumbak_core::settings::Settings;
use std::any::Any;
use std::ops::Range;
use std::time::SystemTime;
use windows::Win32::Foundation::{FILETIME, SYSTEMTIME};
use windows::Win32::Globalization::DATE_SHORTDATE;
use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::Win32::System::Time::{FileTimeToSystemTime, SystemTimeToTzSpecificLocalTime};

pub const WIDE: f32 = 396.0;
/// The band at the top, and where the links end: over the cards' edge.
const TOP: f32 = 48.0;
pub const LINKS: f32 = WIDE - SIDE;
/// Beside a card; from its sides to what it says; between two; and after an app's last.
pub const SIDE: f32 = 16.0;
const GAP: f32 = 4.0;
const AFTER: f32 = 8.0;
/// The icon in an app's row, and what the arrow and how many more there are take of it, by the cross.
const ICON: f32 = 16.0;
const MORE: f32 = 44.0;
/// Between a card's box and its buttons, and what more there is over the first.
const APART: f32 = 4.0;
const OVER: f32 = 4.0;
/// How far the wheel rolls them a notch, and how far to the side goes one put away.
const NOTCH: f32 = 108.0;
const ASIDE: f32 = 120.0;

const CARD: Color = Color { A: 20, ..WHITE };
const LIT: Color = Color { A: 26, ..WHITE };
/// The buttons and the box, on a card.
const RAISED: Color = Color { A: 31, ..WHITE };
const FAINT: Color = Color { A: 168, ..WHITE };
const THUMB: Color = Color { A: 77, ..WHITE };

/// What a look lays the list on, px at 100 %, and its inks.
pub(super) struct Page {
    pub wide: f32,
    /// The band over the list.
    pub top: f32,
    /// Of the panel, at each side: Windows 7's glass.
    inside: f32,
    /// From a card's sides to what it says; an app's row; a cross, and a box or a button to answer with.
    pub pad: f32,
    row: f32,
    cross: f32,
    part: f32,
    /// How big a title and a text are, and how heavy the name of an app and a title.
    size: f32,
    heavy: [u16; 2],
    app: Color,
    title: Color,
    text: Color,
    faint: Color,
    ink: Color,
    /// A card, the buttons on it and the line around them, and how far down the list is.
    card: Color,
    raised: Color,
    edge: Option<Color>,
    thumb: Color,
    /// The line from an app's name to the end of its row.
    rule: Option<Color>,
    /// An app's name is in the middle of its row, and the link to Windows' settings in the band.
    ten: bool,
    /// What is over the list says how many there are, or that there is none.
    counts: bool,
    /// What is under the list takes at least this, at that scale.
    under: fn(f32) -> f32,
}

const TEN: Page = Page {
    wide: WIDE,
    top: TOP,
    inside: 0.0,
    pad: 12.0,
    row: 40.0,
    cross: 32.0,
    part: 32.0,
    size: 14.0,
    heavy: [600, 600],
    app: WHITE,
    title: WHITE,
    text: FAINT,
    faint: FAINT,
    ink: WHITE,
    card: CARD,
    raised: RAISED,
    edge: None,
    thumb: THUMB,
    rule: None,
    ten: true,
    counts: false,
    under: Actions::least,
};
const EIGHT: Page = Page { wide: charm::WIDE, top: charm::TOP, ten: false, under: charm::high, ..TEN };
/// Windows 7's: as wide as its Action Center was, its cards only seen under the pointer.
pub(super) const SEVEN: Page = Page {
    wide: 306.0,
    top: notes7::HEAD + 5.0,
    inside: frame7::INSIDE,
    pad: 8.0,
    row: 28.0,
    cross: 24.0,
    part: 24.0,
    size: 12.0,
    heavy: [400, 400],
    app: notes7::TITLE,
    title: frame7::LINK,
    text: frame7::BLACK,
    faint: frame7::GREY,
    ink: frame7::BLACK,
    card: Color { A: 0, R: 0, G: 0, B: 0 },
    raised: Color { A: 140, ..WHITE },
    edge: Some(Color { A: 255, R: 0xAC, G: 0xAC, B: 0xAC }),
    thumb: Color { A: 90, R: 0, G: 0, B: 0 },
    rule: Some(frame7::LINE),
    ten: false,
    counts: true,
    under: notes7::under,
};


/// What stands under the list, at the panel's foot, and all it can do. The panel tells it what the PC is like.
pub(super) trait Below {
    /// The room it takes of the panel, now or when it has moved; and ms for what makes that room to do it in.
    fn high(&self) -> f32;
    fn takes(&self) -> i64;
    /// The panel's foot is so many px further down.
    fn down(&mut self, _by: f32) {}
    /// There are notifications to clear, or none.
    fn clears(&self, some: bool, new: bool) -> Result<()>;
    /// There are that many, for who says so. What it said before, to be kept until it has gone.
    fn counts(&mut self, _: &Painter, _many: usize, _new: bool) -> Result<Option<Surface>> {
        Ok(None)
    }
    /// `held`: the pointer has the slider, which is already where that is. What went, to be kept until it has gone.
    fn show(&mut self, painter: &Painter, q: &Quick, chosen: &Settings, held: bool) -> Result<Option<Box<dyn Any>>>;
    /// It has been laid out, and is seen from now on.
    fn seen(&mut self);
    /// What can be clicked, and where in the panel: before anything of the list.
    fn spots(&self, some: bool) -> Vec<(Shape, Spot)>;
    /// Where its slider is, if there is one; and that shows `part`, 0 to 1.
    fn bar(&self) -> Option<Shape>;
    fn slide(&self, part: f32, at_once: bool) -> Result<()>;
    fn point(&mut self, on: Option<(Shape, Spot)>) -> Result<()>;
    /// That tile is to show what it has over it, or no more: when it is next told what the PC is like.
    fn over(&mut self, _: One) {}
}

/// Something of the list that is painted, and all that is painted on it.
struct Thing {
    key: Key,
    says: String,
    y: f32,
    /// The box to answer in, over its card.
    answer: Option<Answer>,
    on: Surface,
}


/// When it came, as the user has Windows write it: the time, or the day if that was another.
pub(super) fn when(at: SystemTime) -> String {
    const TO_1970: u64 = 116_444_736_000_000_000;
    let ticks = at.duration_since(SystemTime::UNIX_EPOCH).map_or(0, |since| since.as_nanos() as u64 / 100) + TO_1970;
    let (mut world, mut here) = (SYSTEMTIME::default(), SYSTEMTIME::default());
    unsafe {
        _ = FileTimeToSystemTime(&FILETIME { dwLowDateTime: ticks as u32, dwHighDateTime: (ticks >> 32) as u32 }, &mut world);
        _ = SystemTimeToTzSpecificLocalTime(None, &world, &mut here);
        let today = GetLocalTime();
        if (here.wYear, here.wMonth, here.wDay) != (today.wYear, today.wMonth, today.wDay) {
            return calendar::written(lumbak_core::month::Date { year: here.wYear.into(), month: here.wMonth as u8, day: here.wDay as u8 }, DATE_SHORTDATE);
        }
    }
    crate::lang::time(Some(&here), false)
}


pub(super) struct Notes {
    scale: f32,
    page: &'static Page,
    app: Text,
    pens: Pens,
    arrow: Text,
    /// What the buttons say, the sign that sends an answer, and the line around a box that is open.
    words: Text,
    send: Text,
    edge: Tint,
    notes: Vec<Note>,
    /// The apps all of whose notifications show, by name; and whether one was just unfolded or folded.
    unfolded: Vec<String>,
    turned: bool,
    items: Vec<Item>,
    long: f32,
    /// What of it is painted: what shows, or is near.
    things: Vec<Thing>,
    /// Under the card or the row the pointer is on; its cross, and under that.
    light: Light,
    cross: Surface,
    crossed: Option<(u32, f32)>,
    on_cross: Light,
    /// Under the button the pointer is on.
    on_part: Light,
    /// How far down it is, when it doesn't all fit.
    thumb: Plate,
    /// Said when there is none.
    nothing: Surface,
    /// What the band says: the link to Windows' settings for them; or, of Windows 8.1's pane, what it is. (Windows 7's is
    /// of what is under the list.)
    band: Option<Surface>,
    on_link: Light,
    below: Box<dyn Below>,
    spots: Vec<(Shape, Spot)>,
    /// How high the panel is, and the list: what the quick actions leave it, of the most they can.
    tall: f32,
    high: f32,
    most: f32,
    roll: Roll,
    view: View,
}

/// What a card is written with.
struct Pens {
    title: Text,
    text: Text,
    small: Text,
}

impl Pens {
    fn new(painter: &Painter, scale: f32, page: &Page) -> Result<Pens> {
        let pen = |size: f32, weight, colour| Text::plain(painter, (size * scale).round(), weight, colour);
        Ok(Pens { title: pen(page.size, page.heavy[1], page.title)?, text: pen(page.size, 400, page.text)?, small: pen(12.0, 400, page.faint)? })
    }

    /// How high a notification's title and its text are, and all of it.
    fn sizes(&self, page: &Page, scale: f32, note: &Note) -> Result<[f32; 3]> {
        let px = |v: f32| (v * scale).round();
        let (room, pad) = (px(page.wide - 2.0 * SIDE - 2.0 * page.pad), px(page.pad));
        // (The title makes room for the cross. One without a title goes by what it says.)
        let title = if note.title.is_empty() { 0.0 } else { self.title.high(&note.title, room - px(page.cross - page.pad), 2)? };
        let text = if note.text.is_empty() { 0.0 } else { self.text.high(&note.text, room, 4)? };
        let parts = match reply::rows(&note.extra) {
            0 => 0.0,
            rows => px(OVER) + px(page.part + APART) * rows as f32,
        };
        Ok([title, text, 2.0 * pad + title + text + px(4.0) + self.small.measure("0")?.1 + parts])
    }

    /// Where each goes, and how long the list is.
    fn list(&self, page: &Page, scale: f32, notes: &[Note], unfolded: &[String]) -> Result<(Vec<Item>, f32)> {
        let sized: Vec<(u32, &str, f32)> = notes.iter().map(|n| Ok((n.id, n.sender(), self.sizes(page, scale, n)?[2]))).collect::<Result<_>>()?;
        Ok(list(&sized, unfolded, [page.row, GAP, AFTER].map(|v| (v * scale).round())))
    }
}

impl Notes {
    fn px(&self, v: f32) -> f32 {
        (v * self.scale).round()
    }

    /// In `body`, `tall` px high. `colours`: the accent and the links'. `below` makes what stands under the list.
    fn new(painter: &Painter, scale: f32, page: &'static Page, colours: (Tint, Color), body: &Rise, tall: f32, below: impl FnOnce() -> Result<Box<dyn Below>>) -> Result<Self> {
        let px = |v: f32| (v * scale).round();
        let pens = Pens::new(painter, scale, page)?;
        let on_link = Light::new(painter, LIT)?;
        on_link.plates.iter().try_for_each(|plate| body.hold(plate.visual()))?;
        let band = if page.ten {
            Some(words(painter, &pens.small.tinted(colours.1), crate::say("Manage notifications", "Administrar notificaciones"))?)
        } else if page.counts {
            None
        } else {
            Some(words(painter, &Text::plain(painter, px(26.0), 300, WHITE)?, crate::say("Notifications", "Notificaciones"))?)
        };
        if let Some(band) = &band {
            let (w, h) = band.size();
            band.place(if page.ten { px(LINKS) - w as f32 } else { px(SIDE) }, (px(page.top) - h as f32) / 2.0)?;
            body.hold(band.visual())?;
        }
        let nothing = words(painter, &pens.text, crate::say("No new notifications", "No hay notificaciones nuevas"))?;
        nothing.visual().SetOpacity(0.0)?;
        body.hold(nothing.visual())?;

        let most = tall - px(page.top) - (page.under)(scale);
        let view = View::new(painter, px(page.wide - page.inside), most)?;
        view.place(0.0, px(page.top))?;
        body.hold(view.visual())?;
        let below = below()?;
        let lights = |coat| if page.counts { frame7::light(painter, scale, coat) } else { Light::new(painter, LIT) };
        let (roll, light, on_cross, on_part) = (view.roll()?, lights(&frame7::HOT)?, lights(&frame7::CHOSEN)?, lights(&notes7::PRESS)?);
        light.plates.iter().chain(&on_cross.plates).chain(&on_part.plates).try_for_each(|plate| roll.hold(plate.visual()))?;
        let side = px(page.cross);
        let (cross, sign) = (Surface::new(painter, side as u32, side as u32)?, Text::plain_glyphs(painter, px(if page.counts { 9.0 } else { 12.0 }), page.ink)?);
        let (w, h) = sign.measure("\u{E711}")?;
        cross.paint(|dc| sign.draw(dc, "\u{E711}", ((side - w) / 2.0).round(), ((side - h) / 2.0).round(), f32::MAX))?;
        cross.visual().SetOpacity(0.0)?;
        roll.hold(cross.visual())?;
        let thumb = Plate::new(painter, Shape { x: 0.0, y: 0.0, w: 0.0, h: 0.0, r: 0.0 }, page.thumb)?;
        view.visual().Children()?.InsertAtTop(thumb.visual())?;
        let arrow = Text::plain_glyphs(painter, px(10.0), page.faint)?;
        let app = Text::plain(painter, px(page.size), page.heavy[0], page.app)?;
        let mut notes = Notes { scale, page, words: pens.text.tinted(page.ink), send: Text::plain_glyphs(painter, px(14.0), page.ink)?, edge: colours.0, app, pens, arrow, notes: Vec::new(), unfolded: Vec::new(), turned: false, items: Vec::new(), long: 0.0, things: Vec::new(), light, cross, crossed: None, on_cross, on_part, thumb, nothing, band, on_link, below, spots: Vec::new(), tall, high: 0.0, most, roll, view };
        notes.fit()?;
        Ok(notes)
    }

    /// The list has the room the quick actions leave it, and what is said when there is nothing in it its middle.
    fn fit(&mut self) -> Result<()> {
        self.fit_in(self.below.takes())
    }

    fn fit_in(&mut self, ms: i64) -> Result<()> {
        let high = self.tall - self.px(self.page.top) - self.below.high();
        if high != self.high {
            self.high = high;
            self.view.cut(self.most - high, ms)?;
            let (w, h) = self.nothing.size();
            let (x, y) = ((self.px(self.page.wide) - w as f32) / 2.0, self.px(self.page.top) + (high - h as f32) / 2.0);
            if ms == 0 { self.nothing.place(x, y)? } else { self.nothing.slide(x, y)? }
            self.roll.go(self.roll.to().min(self.end()))?;
        }
        Ok(())
    }

    /// The PC is like this, for the quick actions; the first time with nobody to see it change. What went is given back,
    /// to be kept until it has gone.
    // ponytail: nothing more of the list is painted for the room a folding gives it, at most a row and the slider: a
    // screen more than what shows always is.
    fn tune(&mut self, painter: &Painter, q: &Quick, chosen: &Settings, held: bool) -> Result<Option<Box<dyn Any>>> {
        let gone = self.below.show(painter, q, chosen, held)?;
        self.fit()?;
        self.below.seen();
        self.lay()?;
        Ok(gone)
    }

    pub fn below(&self) -> &dyn Below {
        &*self.below
    }

    /// The app whose newest notification that is shows all of its, or a few again.
    fn unfold(&mut self, id: u32) {
        let Some(item) = self.items.iter().find(|i| i.more.is_some() && self.notes[i.note].id == id) else { return };
        let name = self.notes[item.note].sender();
        match self.unfolded.iter().position(|n| n == name) {
            Some(i) => _ = self.unfolded.remove(i),
            None => self.unfolded.push(name.to_string()),
        }
        self.turned = true;
    }


    /// Its box and its buttons, on a card `h` high: at its foot.
    fn parts(&self, note: &Note, h: f32) -> Result<Vec<(Shape, Spot)>> {
        let (pad, step) = (self.px(self.page.pad), self.px(self.page.part + APART));
        let top = h - pad - step * reply::rows(&note.extra) as f32 + self.px(APART);
        let rows = Rows { high: self.px(self.page.part), step, gap: self.px(APART), round: 0.0, loose: false };
        reply::parts(note.id, &note.extra, (pad, top), self.px(self.page.wide - 2.0 * SIDE) - 2.0 * pad, &rows, &self.words)
    }

    /// These are the notifications now. What went is given back, to be kept until it has gone.
    fn show(&mut self, painter: &Painter, icons: &mut Icons, notes: &[Note], new: bool) -> Result<Vec<Thing>> {
        if std::mem::take(&mut self.turned) || self.notes != notes || new {
            let (had, has) = (!self.notes.is_empty(), !notes.is_empty());
            if had != has || new {
                self.below.clears(has, new)?;
                match has {
                    _ if self.page.counts => {}
                    true => self.nothing.fade(0.0)?,
                    false if new => self.nothing.visual().SetOpacity(1.0)?,
                    false => self.nothing.fade_after(200, 1.0)?,
                }
            }
            self.notes = notes.to_vec();
            (self.items, self.long) = self.pens.list(self.page, self.scale, &self.notes, &self.unfolded)?;
            if self.page.counts {
                // (Windows 7's is as high as what it holds.)
                let most = self.most + self.px(self.page.top) + (self.page.under)(self.scale);
                let was = std::mem::replace(&mut self.tall, notes7::tall(self.scale, self.page, self.long, most));
                self.below.down(if new { 0.0 } else { self.tall - was });
                self.fit_in(if new { 0 } else { notes7::GROWS })?;
            }
        }
        let was = self.roll.to();
        self.roll.go(was.min(self.end()))?;
        let gone = self.supply(painter, icons, was, !new)?;
        self.lay()?;
        Ok(gone)
    }

    /// The furthest down it goes.
    fn end(&self) -> f32 {
        (self.long - self.high).max(0.0)
    }

    /// Whatever shows, or will while it rolls from `was`, and a screen more of it, is on the strip and says what it is to;
    /// the rest isn't. `seen`: what comes and goes is seen to.
    fn supply(&mut self, painter: &Painter, icons: &mut Icons, was: f32, seen: bool) -> Result<Vec<Thing>> {
        let (to, mut gone, mut came) = (self.roll.to(), Vec::new(), false);
        let near: Range<f32> = was.min(to) - self.high..was.max(to) + 2.0 * self.high;
        let mut old = std::mem::take(&mut self.things);
        for item in self.items.iter().filter(|i| i.y < near.end && i.y + i.h > near.start) {
            let note = &self.notes[item.note];
            // (Those of new mail are of several providers.)
            let app = lumbak_core::mail::marks::one_for(self.notes.iter().filter(|n| n.sender() == note.sender()).map(|n| &*n.app));
            let icon = match item.key {
                Key::App(_) => icons.get(app, self.px(ICON) as u32),
                Key::Note(_) => None,
            };
            let says = match item.key {
                Key::App(_) => format!("{app} {} {:?}", icon.is_some(), item.more),
                Key::Note(_) => format!("{}\n{}\n{}\n{}", note.title, note.text, when(note.when), reply::says(&note.extra)),
            };
            if let Some(i) = old.iter().position(|t| t.key == item.key && t.says == says) {
                let thing = old.swap_remove(i);
                if thing.y != item.y {
                    thing.on.slide(self.px(SIDE), item.y)?;
                }
                self.things.push(Thing { y: item.y, ..thing });
                continue;
            }
            let on = Surface::new(painter, self.px(self.page.wide - 2.0 * SIDE) as u32, item.h as u32)?;
            let answer = match item.key {
                Key::App(_) => {
                    self.head(&on, note.sender(), icon, item.more)?;
                    None
                }
                Key::Note(_) => self.card(painter, &on, note)?,
            };
            on.place(self.px(SIDE), item.y)?;
            self.roll.hold(on.visual())?;
            if seen && was == to {
                // (Once what is where it goes has made room. An app's row that says something else is in its place already.)
                let late = old.iter().any(|t| t.key == item.key);
                on.enter_after(if late { 0 } else { 120 }, 0.0, 0.0)?;
            }
            came = true;
            self.things.push(Thing { key: item.key.clone(), says, y: item.y, answer, on });
        }
        for thing in old {
            // (Put away it goes to the side. One folded under its app, or no longer near, only fades.)
            let away = match &thing.key {
                Key::Note(id) => !self.notes.iter().any(|n| n.id == *id),
                Key::App(_) => !self.items.iter().any(|i| i.key == thing.key),
            };
            if away { thing.on.exit(self.px(ASIDE), 0.0)? } else { thing.on.leave()? }
            gone.push(thing);
        }
        if came {
            let all = self.roll.visual().Children()?;
            all.Remove(self.cross.visual())?;
            all.InsertAtTop(self.cross.visual())?;
        }
        Ok(gone)
    }

    /// An app's icon and name, together in the middle, or at the left where all is. With more than show, at the end how many, and an arrow: down, or
    /// up when they are all out.
    fn head(&self, on: &Surface, name: &str, icon: Option<&Icon>, more: Option<usize>) -> Result<()> {
        let (w, h) = (on.size().0 as f32, on.size().1 as f32);
        let ((tw, th), side, gap) = (self.app.measure(name)?, self.px(ICON), self.px(8.0));
        let ends = self.px(self.page.cross + if more.is_some() { MORE } else { 0.0 });
        let tw = tw.min(w - 2.0 * ends - side - gap);
        let x = if self.page.ten { ((w - side - gap - tw) / 2.0).round() } else { self.px(self.page.pad) };
        on.paint(|dc| {
            if let Some(icon) = icon {
                let fit = (side / icon.w.max(icon.h) as f32).min(1.0);
                let size = ((icon.w as f32 * fit).round(), (icon.h as f32 * fit).round());
                picture(dc, &icon.bgra, (icon.w, icon.h), (x + ((side - size.0) / 2.0).round(), ((h - size.1) / 2.0).round()), size)?;
            }
            // (With no icon the name keeps its place: it may be on its way.)
            self.app.draw(dc, name, x + side + gap, ((h - th) / 2.0).round(), tw)?;
            if let Some(rule) = self.page.rule {
                let from = x + side + 2.0 * gap + tw;
                fill(dc, Shape { x: from, y: (h / 2.0).round(), w: w - ends - from, h: self.px(1.0).max(1.0), r: 0.0 }, rule)?;
            }
            let Some(more) = more else { return Ok(()) };
            let sign = if more > 0 { "\u{E70D}" } else { "\u{E70E}" };
            let (aw, ah) = self.arrow.measure(sign)?;
            let at = w - self.px(self.page.cross) - self.px(4.0) - aw;
            self.arrow.draw(dc, sign, at, ((h - ah) / 2.0).round(), f32::MAX)?;
            if more > 0 {
                let count = format!("+{more}");
                let (cw, ch) = self.pens.small.measure(&count)?;
                self.pens.small.draw(dc, &count, at - self.px(6.0) - cw, ((h - ch) / 2.0).round(), f32::MAX)?;
            }
            Ok(())
        })
    }

    /// Its box to answer in, if it has one, is given back.
    fn card(&self, painter: &Painter, on: &Surface, note: &Note) -> Result<Option<Answer>> {
        let (page, pens) = (self.page, &self.pens);
        let ([title, text, h], pad) = (pens.sizes(page, self.scale, note)?, self.px(page.pad));
        let w = on.size().0 as f32;
        let (room, parts) = (w - 2.0 * pad, self.parts(note, h)?);
        on.paint(|dc| {
            fill(dc, Shape { x: 0.0, y: 0.0, w, h, r: 0.0 }, page.card)?;
            pens.title.write(dc, &note.title, (pad, pad), room - self.px(page.cross - page.pad), 2)?;
            pens.text.write(dc, &note.text, (pad, pad + title), room, 4)?;
            pens.small.draw(dc, &when(note.when), pad, pad + title + text + self.px(4.0), room)?;
            reply::paint(dc, &note.extra, &parts, &self.words, page.raised, page.edge)
        })?;
        let at = parts.iter().find(|(_, spot)| matches!(spot, Spot::Answer(_)));
        let (Some((at, _)), Some(reply)) = (at, &note.extra.reply) else { return Ok(None) };
        Answer::new(painter, on, *at, &reply.hint, (&self.words, &self.send), self.scale, Some(self.edge)).map(Some)
    }

    fn whole(&self, item: &Item) -> Shape {
        Shape { x: self.px(SIDE), y: item.y, w: self.px(self.page.wide - 2.0 * SIDE), h: item.h, r: if self.page.counts { self.px(frame7::ROUND) } else { 0.0 } }
    }

    /// Its cross: in the card's corner, or at the end of the app's row.
    fn cross_of(&self, item: &Item) -> Shape {
        let (at, side) = (self.whole(item), self.px(self.page.cross));
        let down = if let Key::App(_) = item.key { ((at.h - side) / 2.0).round() } else { 0.0 };
        Shape { x: at.x + at.w - side, y: at.y + down, w: side, h: side, ..at }
    }

    /// What can be clicked as it is now, or will be when it has rolled; and the thumb goes there.
    fn lay(&mut self) -> Result<()> {
        let (top, down) = (self.px(self.page.top), self.roll.to());
        let mut spots = self.below.spots(!self.notes.is_empty());
        if let Some(band) = self.band.as_ref().filter(|_| self.page.ten) {
            spots.push((around(band, self.px(LINKS) - band.size().0 as f32, self.px(TOP / 2.0), self.scale), Spot::Manage));
        }
        // (Only what of each shows: over and under the list there is more. The cross is over its card.)
        let shows = |at: Shape| {
            let (from, until) = ((at.y - down).max(0.0), (at.y + at.h - down).min(self.high));
            (from < until).then_some(Shape { y: top + from, h: until - from, ..at })
        };
        for item in &self.items {
            let note = &self.notes[item.note];
            let id = note.id;
            if let Key::Note(_) = item.key {
                // (Over the card too, and the arrow over its box.)
                let on = self.whole(item);
                spots.extend(self.parts(note, item.h)?.into_iter().rev().filter_map(|(at, spot)| Some((shows(Shape { x: on.x + at.x, y: on.y + at.y, ..at })?, spot))));
            }
            let [cross, all] = if let Key::App(_) = item.key { [Spot::Forget(id), Spot::Group(id)] } else { [Spot::Dismiss(id), Spot::Note(id)] };
            spots.extend(shows(self.cross_of(item)).map(|at| (at, cross)));
            spots.extend(shows(self.whole(item)).map(|at| (at, all)));
        }
        self.spots = spots;
        let (part, thin) = (self.high / self.long.max(1.0), self.px(2.0));
        let to = Shape { x: self.px(self.page.wide - self.page.inside) - 2.0 * thin, y: (down * part).round(), w: if part < 1.0 { thin } else { 0.0 }, h: (self.high * part.min(1.0)).round(), r: 0.0 };
        if self.thumb.to().w == to.w { self.thumb.go(to) } else { self.thumb.put(to) }
    }

    /// The wheel turned: it rolls. What is no longer near is given back.
    fn wheel(&mut self, painter: &Painter, icons: &mut Icons, notches: f32) -> Result<Vec<Thing>> {
        let was = self.roll.to();
        self.roll.go((was - (notches * self.px(NOTCH)).round()).min(self.end()).max(0.0))?;
        let gone = self.supply(painter, icons, was, true)?;
        self.lay()?;
        Ok(gone)
    }

    pub fn spots(&self) -> &[(Shape, Spot)] {
        &self.spots
    }

    pub fn point(&mut self, on: Option<(Shape, Spot)>) -> Result<()> {
        let spot = on.map(|(_, spot)| spot);
        let item = match spot {
            Some(Spot::Note(id) | Spot::Dismiss(id) | Spot::Act(id, _) | Spot::Answer(id) | Spot::Send(id)) => self.items.iter().find(|i| i.key == Key::Note(id)),
            Some(Spot::Group(id) | Spot::Forget(id)) => self.items.iter().find(|i| matches!(i.key, Key::App(_)) && self.notes[i.note].id == id),
            _ => None,
        };
        // (An app's row is only lit if a click does something.)
        self.light.go(item.filter(|i| i.more.is_some() || matches!(i.key, Key::Note(_))).map(|i| self.whole(i)))?;
        let cross = item.map(|i| self.cross_of(i));
        self.on_cross.go(cross.filter(|_| matches!(spot, Some(Spot::Dismiss(_) | Spot::Forget(_)))))?;
        // (A box says by itself that it is one.)
        let part = match (item, spot) {
            (Some(item), Some(spot @ (Spot::Act(..) | Spot::Send(_)))) => {
                let on = self.whole(item);
                self.parts(&self.notes[item.note], item.h)?.into_iter().find(|p| p.1 == spot).map(|(at, _)| Shape { x: on.x + at.x, y: on.y + at.y, ..at })
            }
            _ => None,
        };
        self.on_part.go(part)?;
        let crossed = item.map(|i| (self.notes[i.note].id, i.y));
        if self.crossed != crossed {
            self.crossed = crossed;
            match cross {
                Some(at) => {
                    self.cross.place(at.x, at.y)?;
                    self.cross.enter(0.0, 0.0)?;
                }
                None => self.cross.fade(0.0)?,
            }
        }
        self.below.point(on)?;
        self.on_link.go(on.filter(|(_, spot)| *spot == Spot::Manage).map(|(at, _)| at))
    }
}

impl Bar {
    /// The notifications are these; they come in, if they weren't there.
    pub fn notes(&mut self, painter: &Painter, held: &[Note], icons: &mut Icons) -> Result<()> {
        let begun = Instant::now();
        let was = self.take_flyout(Panel::Notes);
        let (new, under) = (was.is_none(), was.as_ref().and_then(|fly| fly.under));
        let mut fly = match was {
            Some(fly) => fly,
            None => {
                let scale = self.screen.scale;
                let (page, at, most, body) = if self.aero() {
                    let long = Pens::new(painter, scale, &SEVEN)?.list(&SEVEN, scale, held, &[])?.1;
                    let high = |long| notes7::tall(scale, &SEVEN, long, self.tallest() - 2.0 * self.above());
                    let at = self.over_sign(Some(Hit::Notes), (self.px(SEVEN.wide), high(long)), self.above());
                    (&SEVEN, at, high(f32::MAX), self.rise7(painter, at, self.glazed(false))?)
                } else {
                    let page = if self.windows81() { &EIGHT } else { &TEN };
                    let at = self.corner_of(self.px(page.wide), self.tallest());
                    (page, at, at.h, Rise::new(painter, &self.screen, at, self.plain(Kind::Side))?)
                };
                let colours = (if page.counts { notes7::TYPED.into() } else { self.lit(false) }, self.accent(true));
                let below = || -> Result<Box<dyn Below>> {
                    if page.counts {
                        return Ok(Box::new(Flag::new(painter, scale, &body, (at.w, at.h))?));
                    }
                    let screen = lumbak_platform::brightness::of(self.screen.input().0 as isize);
                    if self.windows81() {
                        let white = [self.plain(Kind::Menu), self.ink(Kind::Menu), self.link()];
                        return Ok(Box::new(Charm::new(painter, scale, white, &body, at.h, screen)?));
                    }
                    Ok(Box::new(Actions::new(painter, scale, colours, &body, at.h, screen)?))
                };
                let notes = Notes::new(painter, scale, page, colours, &body, most, below)?;
                Flyout { panel: Panel::Notes, at, whole: at, what: What::Notes(Box::new(notes)), body, under: None }
            }
        };
        if let What::Notes(notes) = &mut fly.what {
            if let Some(gone) = notes.below.counts(painter, held.len(), new)? {
                self.bin(gone);
            }
            notes.show(painter, icons, held, new)?.into_iter().for_each(|gone| self.bin(gone));
            if notes.tall != fly.at.h {
                // (Its foot stays on the bar.)
                fly.body.tall(notes.tall, notes7::GROWS)?;
                let y = self.over_sign(None, (fly.at.w, notes.tall), self.above()).y;
                fly.at = Shape { y, h: notes.tall, ..fly.at };
                fly.whole = fly.at;
            }
        }
        if new {
            // (Windows 7's only fades in.)
            if self.aero() { fly.body.come(0.0)? } else { fly.body.come_aside()? }
        }
        self.put_flyout(fly);
        self.keep_draft(painter, |id| held.iter().any(|n| n.id == id))?;
        // (Another may be under the pointer now, or none.)
        self.point_flyout(under)?;
        if new {
            self.timed("notifications", begun);
            self.lay()?;
        }
        Ok(())
    }

    /// The quick actions under the notifications are like this, and those that are on, lit.
    pub fn actions(&mut self, painter: &Painter, q: &Quick) -> Result<()> {
        let held = self.holds(Spot::Volume) || (0..q.screens.len()).any(|n| self.holds(Spot::Bright(n)));
        let Some(mut fly) = self.take_flyout(Panel::Notes) else { return Ok(()) };
        let under = fly.under;
        if let What::Notes(notes) = &mut fly.what
            && let Some(gone) = notes.tune(painter, q, &self.chosen, held)?
        {
            self.bin(gone);
        }
        self.put_flyout(fly);
        self.point_flyout(under)
    }

    /// The app whose newest notification that is shows all of its, or a few again: when it is next told what there is.
    pub fn unfold_app(&mut self, id: u32) {
        self.turn_pile(id);
        if let Some(What::Notes(notes)) = self.flat.as_mut().and_then(|flat| flat.flyout.as_mut()).map(|fly| &mut fly.what) {
            notes.unfold(id);
        }
    }

    /// In Windows 8.1's pane, that tile shows what it has over it, or no more: when it is next told what the PC is like.
    pub fn stand_over(&mut self, one: One) {
        if let Some(What::Notes(notes)) = self.flat.as_mut().and_then(|flat| flat.flyout.as_mut()).map(|fly| &mut fly.what) {
            notes.below.over(one);
        }
    }

    /// The wheel turned with the pointer at `at`: true if that was over one of these which has its own use for it.
    pub fn roll(&mut self, painter: &Painter, icons: &mut Icons, at: (f32, f32), notches: f32) -> Result<bool> {
        let Some(fly) = self.flat.as_mut().and_then(|flat| flat.flyout.as_mut()).filter(|fly| fly.at.has(at.0, at.1)) else { return Ok(false) };
        let gone = match &mut fly.what {
            What::Seven(_) | What::Rows(_) | What::Volume(_) | What::Tall(_) => return Ok(false),
            What::Calendar(_) => return Ok(true),
            What::Notes(notes) => notes.wheel(painter, icons, notches)?,
        };
        gone.into_iter().for_each(|gone| self.bin(gone));
        // (A box that has come back has what was typed in it.)
        self.keep_draft(painter, |_| true)?;
        self.point_flyout(Some(at))?;
        Ok(true)
    }

    /// The box to answer that notification in, if it is painted.
    pub(in crate::bar) fn flyout_answer(&mut self, id: u32) -> Option<&mut Answer> {
        let What::Notes(notes) = &mut self.flat.as_mut()?.flyout.as_mut()?.what else { return None };
        notes.things.iter_mut().find(|t| t.key == Key::Note(id))?.answer.as_mut()
    }
}

#[cfg(test)]
mod tests {
    use super::*;


    #[test]
    fn one_of_today_says_its_time_and_an_old_one_its_day() {
        assert!(when(SystemTime::now()).contains(':'));
        assert!(when(SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_700_000_000)).contains("14"));
    }
}
