//! The window switcher: what comes up while Alt is held after Alt+Tab, on a glass of its own in the middle of the
//! monitor the pointer is on or, docked (`alt_tab_docked`), out of the bar there as one more of its islands. What the
//! keys ask is decided in `lumbak_core::switch`, on the hook's thread, and which windows there are to choose in
//! `lumbak_core::choose`; here it is done and shown.
//!
//! It never takes the keyboard: the window in front keeps it until another is brought. Each window is a piece of
//! its own ([`Seat`]), painted when it comes and again only if its place has another size. When the search leaves some
//! out they fade, and the rest go to their new places on springs, as the mark on the one chosen does ([`Plate`]).
//! The name under the icons and the picture beside the list are made anew, for they say something else.
//!
//! One of its looks is of another make, windows stacked in depth with no panel around them: `carousel`.
//!
//! Put away, nothing of it is left but the order the windows were used in.
//!
//! The task view (Win+Tab) and the charms (Win+C) are other things, but made of the same ones: `view`, `charms`.
mod carousel;
pub mod charms;
pub mod view;

use crate::accent;
use crate::bar::{Bar, COMES, GOES, Icons, WHITE};
use crate::{Event, trial::switch as fake_switch};
use carousel::Carousel;
use lumbak_compose::{Coat, Context, DOWN, Engine, Glass, Painter, Piece, Plate, Result, Shape, Stand, Surface, Swing, Text, Thumb, Tint, fill, leave, picture};
use lumbak_core::choose::{self, Card, List};
use lumbak_core::mac;
use lumbak_core::settings::{AltTab, AltTabBehind, Look, Settings};
use lumbak_core::switch::{self, Ask, Cell, Hint, How, Lay, Takes, Used, Ways};
use lumbak_platform::icons::Icon;
use lumbak_platform::keys as hook;
use lumbak_platform::wins::{self, Button, Win};
use std::time::{Duration, Instant};
use windows::UI::Color;
use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::UI::WindowsAndMessaging::{GetCursorPos, GetForegroundWindow, GetShellWindow, KillTimer, SetForegroundWindow, SetTimer};

/// Alt held this long shows it. A quick Alt+Tab is over before and draws nothing: half a fade that turns around is
/// a flash. (v1 waited 90 ms.)
const SHOW: u32 = 30;
/// How often it looks, while it shows, whether Alt is still down: the lock screen, a UAC prompt or a
/// hook that was late may keep its release from us, and none of them tells.
const LOOK: u32 = 150;
/// So long after the window chosen was brought, the keyboard goes back to who had it if that one didn't take it.
const BACK: u32 = 300;
/// The most of the monitor it takes, across and down.
const MOST: (f32, f32) = (0.82, 0.8);
/// Darker than a pill's glass: there is a lot to read on it.
const PANE: Color = Color { A: 176, R: 18, G: 20, B: 28 };
/// How much of the accent there is under the one chosen.
const MARK: u8 = 96;
/// Under the chosen icon in macOS' look, whose switcher has nothing of the accent.
const PLAIN: Color = Color { A: 52, ..WHITE };
/// Over the screen behind it, if it is to be darker: as when a window is looked at from the previews.
const DIM: Color = Color { A: 120, R: 0, G: 0, B: 0 };
/// Under what is typed, and under a key's name.
const RAISED: Color = Color { A: 24, ..WHITE };
/// In Windows Vista's band: under the one chosen, and what is written there.
const CHOSEN: Coat = Coat { ramp: &[(0.0, Color { A: 150, R: 0xD8, G: 0xF4, B: 0xFF }), (0.3, Color { A: 110, R: 0x6C, G: 0xC8, B: 0xF0 }), (1.0, Color { A: 215, R: 0x28, G: 0xB4, B: 0xF0 })], to: DOWN, line: Color { A: 220, R: 0x10, G: 0x4A, B: 0x6C }, inner: Color { A: 235, R: 0xE4, G: 0xFA, B: 0xFF }, page: None };
const INK: Color = Color { A: 255, R: 12, G: 16, B: 20 };
const TITLE: f32 = 16.0;
/// A cell's corners; the glass's run along with them.
const ROUND: f32 = 16.0;
/// The corners of Windows Vista's band.
const BAND: f32 = 5.0;
/// A picture's corners.
const PICTURE: f32 = 9.0;
/// An icon where there should be a picture.
const BIG: f32 = 64.0;
/// What is typed: how wide and how high, and where the letters start.
const FIELD: (f32, f32) = (300.0, 32.0);
const LETTERS: f32 = 36.0;
/// The line of keys: how high, what is around a key's name and after it, and from one to the next.
const KEY: f32 = 22.0;
const PAD: f32 = 7.0;
const APART: f32 = 18.0;
/// How the mark steps from one window to the next: quick, for it is used all day long.
const STEP: (f32, f32) = (0.92, 0.028);
/// The rest closing in, as `Surface::slide` goes.
const CLOSES: (f32, f32) = (0.92, 0.038);
/// One thing takes another's place in this long, ms.
const CROSS: u32 = 200;
/// How many of the names or pictures that gave way are kept while they fade. (Tab held down brings thirty a second:
/// the fifth before has hardly come in when it is let go.)
const FADING: usize = 4;
/// For so long after it is let go of the monitor is drawn anew at each frame, ms: past the end of its fading, by a good few.
const CLEARS: i64 = 340;

/// What it is made with and on.
pub struct Room<'a> {
    pub engine: &'a Engine,
    pub painter: &'a Painter,
    pub bars: &'a mut [Bar],
    pub icons: &'a mut Icons,
}

impl Room<'_> {
    /// The same on one bar's monitor: the one with that window.
    fn on(&mut self, on: HWND) -> Option<Kit<'_>> {
        let bar = self.bars.iter_mut().find(|b| b.screen.input() == on)?;
        Some(Kit { engine: self.engine, painter: self.painter, bar, icons: self.icons, pictures: Duration::ZERO })
    }
}

/// The keyboard is for ours from now on: the first is our window, the second who had it.
fn take_keyboard((ours, before): &mut (HWND, HWND)) {
    // (Turned round after another window was brought, it is that one's.)
    let front = hook::front();
    if front != *ours && !front.is_invalid() && !wins::start_in_front() {
        *before = front;
    }
    hook::insist(*ours);
}

/// It goes back to who had it, if it is still ours. (Closed meanwhile, to the desktop.)
fn give_keyboard((ours, before): (HWND, HWND)) {
    unsafe {
        if GetForegroundWindow() == ours {
            _ = SetForegroundWindow(before).as_bool() || SetForegroundWindow(GetShellWindow()).as_bool();
        }
    }
}

struct Kit<'a> {
    engine: &'a Engine,
    painter: &'a Painter,
    bar: &'a mut Bar,
    icons: &'a mut Icons,
    /// How long the pictures have taken.
    pictures: Duration,
}

impl Kit<'_> {
    fn px(&self, v: f32) -> f32 {
        (v * self.bar.screen.scale).round()
    }

    /// The window's live picture in that box, or its icon in the middle of it.
    fn face(&mut self, card: &Card, at: Shape) -> Result<Face> {
        let started = Instant::now();
        let live = Thumb::new(self.engine, &self.bar.screen, card.window, at);
        self.pictures += started.elapsed();
        if let Ok(live) = live {
            return Ok(Face::Live(Box::new(live)));
        }
        let big = self.px(BIG);
        let side = big.min(at.w).min(at.h);
        let surface = Surface::new(self.painter, side as u32, side as u32)?;
        let icon = self.icons.get(&card.app, big as u32);
        surface.paint(|dc| emblem(dc, icon, &card.app, (0.0, 0.0), side, &self.bar.big))?;
        surface.place(at.x + (at.w - side) / 2.0, at.y + (at.h - side) / 2.0)?;
        Ok(Face::Painted(surface))
    }
}

struct Open {
    list: List,
    how: How,
    takes: Takes,
    /// One entry for each app: they go by their names.
    apps: bool,
    dim: bool,
    /// It is to come out of the bar; once it shows, whether it did.
    docked: bool,
    /// The window in front when it opened (a dialog's own), and what was in front whatever it was.
    here: Option<isize>,
    front: HWND,
    /// None until Alt has been held for `SHOW`.
    view: Option<View>,
}

/// What shows. (In the order it goes.)
struct View {
    /// The bar whose monitor it is on, by its window; and where on it.
    on: HWND,
    at: Shape,
    lay: Lay,
    /// Where the pointer was when it came: it chooses nothing until it moves. Then none.
    still: Option<(f32, f32)>,
    /// The button is down, on that window or on none.
    pressed: Option<Option<usize>>,
    held: Held,
    /// The windows, in that look: `held` has only what is typed and the keys then, and the glass isn't seen.
    carousel: Option<Carousel>,
    glass: Glass,
    /// The screen behind it, darker.
    dim: Option<Plate>,
}

/// What the glass holds, from the bottom: the mark, the windows, and what there is of the one chosen alone
/// (`lay.told`), the last of them, over those that are leaving. All that stands on the page, which goes with the glass's
/// top; the line of keys stands on its foot.
struct Held {
    mark: Plate,
    seats: Vec<Seat>,
    told: Vec<Face>,
    /// What the last of them tells: whose, where and with what name.
    of: Option<(isize, Cell, String)>,
    field: Option<Field>,
    /// That nothing was found.
    none: Option<Surface>,
    keys: Option<(Vec<Hint>, Piece)>,
    page: Piece,
    stand: Stand,
    /// How wide the page is: the glass as it came. However wide it gets, they have the same middle.
    wide: f32,
}

/// A window in its cell: its icon and title and, with the pictures, its live one.
struct Seat {
    window: isize,
    /// On the page.
    cell: Cell,
    title: String,
    words: Surface,
    /// Its X, which closes it at a click (`point`): seen on the one chosen, which is the one under the pointer.
    close: Surface,
    face: Option<Face>,
    /// It shows nothing: it is the corner the others count from, and what goes from one cell to another.
    corner: Surface,
}

/// What is typed, with the caret after it.
struct Field {
    said: String,
    /// How wide and how high it is; and what it says with nothing typed: such a one is there before anything is, on something of its own.
    size: (f32, f32),
    hint: &'static str,
    caret: Plate,
    line: Surface,
}

impl Field {
    /// With its corner at `x`, `top` of what will hold it, and nothing written yet.
    fn new((x, top): (f32, f32), (w, h): (f32, f32), hint: &'static str, caret: Tint, kit: &Kit) -> Result<Field> {
        let line = Surface::new(kit.painter, w as u32, h as u32)?;
        let caret = Plate::new(kit.painter, Shape { x: 0.0, y: ((h - kit.px(16.0)) / 2.0).round(), w: kit.px(2.0), h: kit.px(16.0), r: kit.px(1.0) }, caret)?;
        line.visual().Children()?.InsertAtTop(caret.visual())?;
        line.place(x, top)?;
        let field = Field { said: String::new(), size: (w, h), hint, caret, line };
        if !hint.is_empty() {
            field.caret.visual().SetOpacity(0.0)?;
            field.paint("", 0.0, kit)?;
        }
        Ok(field)
    }

    fn paint(&self, typed: &str, r: f32, kit: &Kit) -> Result<()> {
        let ((w, h), left, letters) = (self.size, kit.px(LETTERS), if typed.is_empty() { kit.bar.dim.clone() } else { kit.bar.dim.tinted(WHITE) });
        let (what, glyph) = (if typed.is_empty() { self.hint } else { typed }, kit.bar.glyph.tinted(Color { A: 150, ..WHITE }));
        let ((_, high), (gw, gh)) = (letters.measure(what)?, glyph.measure("\u{E721}")?);
        self.line.paint(|dc| {
            if self.hint.is_empty() {
                // (Dark on light glass: what is typed is white.)
                fill(dc, Shape { x: 0.0, y: 0.0, w, h, r }, if kit.bar.titled() { Color { A: 200, ..INK } } else { RAISED })?;
            }
            glyph.draw(dc, "\u{E721}", ((left - gw) / 2.0).round(), ((h - gh) / 2.0).round(), f32::MAX)?;
            letters.draw(dc, what, left, ((h - high) / 2.0).round(), w - left - kit.px(14.0))
        })
    }

    /// It says `typed`; its corners are `r` px round.
    fn write(&mut self, typed: &str, r: f32, kit: &Kit) -> Result<()> {
        if self.said == typed {
            return Ok(());
        }
        self.paint(typed, r, kit)?;
        let (left, wide) = (kit.px(LETTERS), kit.bar.dim.measure(typed)?.0);
        self.caret.put(Shape { x: left + wide.min(self.size.0 - left - kit.px(14.0)) + kit.px(1.0), ..self.caret.to() })?;
        if typed.is_empty() {
            self.caret.fade(0.0)?;
        } else {
            self.caret.blink()?;
        }
        self.said = typed.to_string();
        Ok(())
    }
}

/// Something said in the middle of `wide` px, its top at `top`.
fn told(what: &str, wide: f32, top: f32, kit: &Kit) -> Result<Surface> {
    let label = &kit.bar.dim;
    let (w, h) = label.measure(what)?;
    let line = Surface::new(kit.painter, w as u32, h as u32)?;
    line.paint(|dc| label.draw(dc, what, 0.0, 0.0, f32::MAX))?;
    line.place((wide - w) / 2.0, top - h / 2.0)?;
    Ok(line)
}

/// A window's live picture or, where Windows has none, its icon; or a name.
enum Face {
    Live(Box<Thumb>),
    Painted(Surface),
}

impl Face {
    /// Into `page`, over what is there.
    fn into(self, page: &Surface) -> Result<Self> {
        let inside = page.visual().Children()?;
        match &self {
            Face::Live(t) => inside.InsertAtTop(t.visual())?,
            Face::Painted(s) => inside.InsertAtTop(s.visual())?,
        }
        Ok(self)
    }

    fn appear(&self) -> Result<()> {
        match self {
            Face::Live(t) => t.fade(Some(0.0), 1.0),
            Face::Painted(s) => s.enter(0.0, 0.0),
        }
    }

    fn leave(&self) -> Result<()> {
        match self {
            Face::Live(t) => t.fade(None, 0.0),
            Face::Painted(s) => s.leave(),
        }
    }

    /// To that box, on springs.
    fn go(&self, at: Shape) -> Result<()> {
        match self {
            // (Its window may have closed this very moment: it leaves in the next.)
            Face::Live(t) => _ = t.go(at),
            Face::Painted(s) => s.slide(at.x + (at.w - s.size().0 as f32) / 2.0, at.y + (at.h - s.size().1 as f32) / 2.0)?,
        }
        Ok(())
    }
}

fn shape(c: Cell, r: f32) -> Shape {
    Shape { x: c.x, y: c.y, w: c.w, h: c.h, r }
}

/// Dark words in a light of their own, as on glass with anything behind it.
fn lit(dc: &Context, label: &Text, what: &str, (x, y): (f32, f32), room: f32, px: f32) -> Result<()> {
    let light = label.tinted(Color { A: 44, ..WHITE });
    for (dx, dy) in (-2..=2).flat_map(|x| (-2..=2).map(move |y| (x as f32, y as f32))) {
        light.draw(dc, what, x + dx * px, y + dy * px, room)?;
    }
    label.draw(dc, what, x, y, room)
}

/// What it comes from and goes back to: a little smaller, on the same foot. What it holds stands there and is
/// uncovered, not moved.
fn small(at: Shape) -> Shape {
    let (w, h) = ((at.w * 0.94).round(), (at.h * 0.94).round());
    Shape { x: at.x + ((at.w - w) / 2.0).round(), y: at.y + at.h - h, w, h, r: at.r }
}

/// An app's icon in a square of `side` px, never bigger than it is; without one, its initial on a plate.
pub fn emblem(dc: &Context, icon: Option<&Icon>, app: &str, (x, y): (f32, f32), side: f32, letter: &Text) -> Result<()> {
    if let Some(p) = icon {
        let k = (side / p.w.max(p.h) as f32).min(1.0);
        let (w, h) = ((p.w as f32 * k).round(), (p.h as f32 * k).round());
        return picture(dc, &p.bgra, (p.w, p.h), (x + ((side - w) / 2.0).round(), y + ((side - h) / 2.0).round()), (w, h));
    }
    fill(dc, Shape { x, y, w: side, h: side, r: (side * 0.28).round() }, Color { A: 60, ..WHITE })?;
    let name = app.rsplit(['\\', '/', '!']).next().unwrap_or(app);
    let initial = name.chars().find(|c| c.is_alphanumeric()).unwrap_or('?').to_uppercase().to_string();
    let (w, h) = letter.measure(&initial)?;
    letter.draw(dc, &initial, x + (side - w) / 2.0, y + (side - h) / 2.0, f32::MAX)
}

impl Open {
    /// So many logical px of a corner: docked, as the bar's other panels have them (none, on a flat bar).
    fn round(&self, v: f32, kit: &Kit) -> f32 {
        if self.docked || !kit.bar.flat() { kit.bar.round(v) } else { kit.px(v) }
    }

    /// As much of the accent as that.
    fn accent(&self, kit: &Kit, part: u8) -> Tint {
        if self.docked { Tint::Live(kit.bar.shade(false), part) } else { accent::faint(part) }
    }

    /// The same, before the options have their say. (Round an icon more than round a picture.)
    fn big_round(&self) -> f32 {
        if self.how.mac && self.how.style == AltTab::Icons { 26.0 } else { ROUND }
    }

    /// The corners of what is under the one chosen.
    fn corner(&self, kit: &Kit) -> f32 {
        if self.how.band { kit.px(3.0) } else { self.round(self.big_round(), kit) }
    }

    // ---- One window

    /// How much of its cell its icon and title take: all of it, or what is over its picture.
    fn head(&self, cell: Cell, kit: &Kit) -> (u32, u32) {
        (cell.w as u32, if self.how.style == AltTab::Pictures && !self.how.mac { kit.px(switch::NAME) } else { cell.h } as u32)
    }

    /// A window's icon, and its title where the style has it.
    fn paint(&self, words: &Surface, card: &Card, title: &str, c: Cell, kit: &mut Kit) -> Result<()> {
        if self.how.band {
            return words.paint(|_| Ok(()));
        }
        let (style, asked) = (self.how.style, kit.px(switch::icon(self.how.style, self.how.size, self.how.mac)));
        if self.badged() {
            let (at, label) = (self.frame(c, kit), kit.bar.dim.tinted(WHITE));
            let top = at.y + at.h - (asked / 2.0).round();
            let icon = kit.icons.get(&card.app, asked as u32);
            return words.paint(|dc| {
                emblem(dc, icon, &card.app, (((c.w - asked) / 2.0).round(), top), asked, &kit.bar.letter)?;
                let ((w, h), foot) = (label.measure(title)?, top + asked);
                label.draw(dc, title, ((c.w - w) / 2.0).max(at.x).round(), foot + ((c.h - foot - h) / 2.0).round(), at.w)
            });
        }
        let (side, x, y) = match style {
            AltTab::Icons => (c.w - 2.0 * kit.px(switch::AIR), kit.px(switch::AIR), kit.px(switch::AIR)),
            AltTab::List => (asked, kit.px(switch::EDGE), ((c.h - asked) / 2.0).round()),
            _ => (asked, kit.px(switch::INSET), ((kit.px(switch::NAME) - asked) / 2.0).round()),
        };
        let (gap, edge, label) = (kit.px(10.0), kit.px(switch::EDGE), kit.bar.dim.tinted(WHITE));
        // (The name ends where the X would be, chosen or not.)
        let (bx, ..) = close_box(style, c, kit.px(1.0));
        let letter = if style == AltTab::Icons { &kit.bar.big } else { &kit.bar.letter };
        let icon = kit.icons.get(&card.app, asked as u32);
        words.paint(|dc| {
            emblem(dc, icon, &card.app, (x, y), side, letter)?;
            if style == AltTab::Icons {
                return Ok(());
            }
            let (left, high) = (x + side + gap, label.measure(title)?.1);
            label.draw(dc, title, left, y + ((side - high) / 2.0).round(), (bx - edge / 2.0 - left).max(0.0))
        })
    }

    /// Each picture has its app's icon over its foot.
    fn badged(&self) -> bool {
        self.how.mac && self.how.style == AltTab::Pictures
    }

    /// Where a window's picture is in its cell.
    fn frame(&self, c: Cell, kit: &Kit) -> Shape {
        let inset = kit.px(switch::INSET);
        let name = if self.how.band || self.badged() { inset } else { kit.px(switch::NAME) };
        let foot = if self.badged() { kit.px(switch::FOOT) } else { inset };
        Shape { x: inset, y: name, w: c.w - 2.0 * inset, h: c.h - name - foot, r: if self.how.band { 0.0 } else { self.round(PICTURE, kit) } }
    }

    fn seat(&self, card: &Card, cell: Cell, kit: &mut Kit) -> Result<Seat> {
        let (corner, (w, h), title) = (Surface::new(kit.painter, 1, 1)?, self.head(cell, kit), self.list.title(card));
        let words = Surface::new(kit.painter, w, h)?;
        self.paint(&words, card, &title, cell, kit)?;
        corner.visual().Children()?.InsertAtTop(words.visual())?;
        let ((x, y, side), glyph) = (close_box(self.how.style, cell, kit.px(1.0)), &kit.bar.glyph);
        let close = Surface::new(kit.painter, side as u32, side as u32)?;
        let (gw, gh) = glyph.measure("\u{E711}")?;
        close.paint(|dc| glyph.draw(dc, "\u{E711}", ((side - gw) / 2.0).round(), ((side - gh) / 2.0).round(), side.max(gw)))?;
        close.place(x, y)?;
        close.visual().SetOpacity(0.0)?;
        let face = match self.how.style {
            AltTab::Pictures => Some(kit.face(card, self.frame(cell, kit))?.into(&corner)?),
            _ => None,
        };
        if self.badged() {
            corner.visual().Children()?.Remove(words.visual())?;
            corner.visual().Children()?.InsertAtTop(words.visual())?;
        }
        corner.visual().Children()?.InsertAtTop(close.visual())?;
        corner.place(cell.x, cell.y)?;
        Ok(Seat { window: card.window, cell, title, words, close, face, corner })
    }

    /// It goes to another cell; one of another size it is painted for, and comes through what it was.
    fn send(&self, seat: &mut Seat, card: &Card, to: Cell, kit: &mut Kit) -> Result<()> {
        let (was, title) = (std::mem::replace(&mut seat.cell, to), self.list.title(card));
        if (was.x, was.y) != (to.x, to.y) {
            seat.corner.slide(to.x, to.y)?;
        }
        let resized = (was.w, was.h) != (to.w, to.h);
        if resized || title != seat.title {
            let (w, h) = self.head(to, kit);
            let words = Surface::new(kit.painter, w, h)?;
            self.paint(&words, card, &title, to, kit)?;
            seat.corner.visual().Children()?.InsertBelow(words.visual(), seat.close.visual())?;
            words.cross(&seat.words, CROSS)?;
            let (x, y, _) = close_box(self.how.style, to, kit.px(1.0));
            seat.close.place(x, y)?;
            kit.bar.bin(std::mem::replace(&mut seat.words, words));
            seat.title = title;
        }
        if let Some(face) = seat.face.as_ref().filter(|_| resized) {
            face.go(self.frame(to, kit))?;
        }
        Ok(())
    }

    // ---- What the glass holds. `lay` is how it is now, and `seen` whether it shows already: then nothing comes in a cut.

    /// Everything, for a panel laid out so.
    fn held(&self, lay: &Lay, kit: &mut Kit) -> Result<Held> {
        let stand = Stand::new(kit.painter, lay.w)?;
        stand.tall(lay.h, None)?;
        let page = stand.piece(1, 1)?;
        page.put(0.0, lay.h)?;
        let at = lay.cells.get(self.list.at()).copied().unwrap_or_default();
        let mark = Plate::new(kit.painter, shape(at, self.corner(kit)), if self.how.mac { Tint::Is(PLAIN) } else { self.accent(kit, MARK) })?;
        let mark = if self.how.band { mark.coated(&CHOSEN)? } else { mark };
        page.surface.visual().Children()?.InsertAtTop(mark.visual())?;
        let mut held = Held { mark, seats: Vec::new(), told: Vec::new(), of: None, field: None, none: None, keys: None, page, stand, wide: lay.w };
        self.fill(&mut held, lay, false, kit)?;
        Ok(held)
    }

    fn fill(&self, held: &mut Held, lay: &Lay, seen: bool, kit: &mut Kit) -> Result<()> {
        let mut were = std::mem::take(&mut held.seats);
        for (card, cell) in self.list.cards().zip(&lay.cells) {
            let to = held.on_page(*cell, lay);
            let seat = match were.iter().position(|s| s.window == card.window) {
                Some(n) => {
                    let mut seat = were.swap_remove(n);
                    self.send(&mut seat, card, to, kit)?;
                    seat
                }
                None => {
                    let seat = self.seat(card, to, kit)?;
                    held.page.surface.visual().Children()?.InsertAtTop(seat.corner.visual())?;
                    if seen {
                        seat.corner.enter(0.0, 0.0)?;
                    }
                    seat
                }
            };
            held.seats.push(seat);
        }
        for gone in were {
            gone.corner.leave()?;
            kit.bar.bin(gone);
        }
        self.mark(held, lay, seen, CLOSES, kit)?;
        self.find(held, seen, kit)?;
        self.tell(held, lay, kit)
    }

    /// The one chosen is marked, and there is what it has alone: its name under the icons, or its picture beside the
    /// list.
    fn mark(&self, held: &mut Held, lay: &Lay, seen: bool, swing: (f32, f32), kit: &mut Kit) -> Result<()> {
        for (n, seat) in held.seats.iter().enumerate() {
            // (Windows Vista's pictures have no X, nor what macOS has: Delete closes them.)
            seat.close.fade(if n == self.list.at() && self.how.crosses() { 1.0 } else { 0.0 })?;
        }
        match lay.cells.get(self.list.at()) {
            Some(cell) => {
                held.mark.go_as(shape(held.on_page(*cell, lay), self.corner(kit)), Swing::like(swing))?;
                held.mark.show(1.0, 120)?;
            }
            None => held.mark.show(0.0, 120)?,
        }
        let of = lay.told.zip(self.list.chosen()).map(|(at, card)| (card.window, held.on_page(self.under(at, lay, card, kit), lay), self.list.title(card)));
        if of == held.of {
            return Ok(());
        }
        held.told.last().map_or(Ok(()), Face::leave)?;
        if let (Some((_, at, title)), Some(card)) = (&of, self.list.chosen()) {
            let new = if self.how.style == AltTab::List {
                kit.face(card, shape(*at, self.round(PICTURE, kit)))?
            } else {
                let label = if self.how.band { Text::named(kit.painter, "Segoe UI", kit.px(TITLE), 400, INK)? } else { kit.bar.dim.tinted(WHITE) };
                let name = Surface::new(kit.painter, at.w as u32, at.h as u32)?;
                let (w, h) = label.measure(title)?;
                let (x, y) = (((at.w - w) / 2.0).max(0.0), (at.h - h) / 2.0);
                name.paint(|dc| if self.how.band { lit(dc, &label, title, (x, y), at.w, kit.px(1.0)) } else { label.draw(dc, title, x, y, at.w) })?;
                name.place(at.x, at.y)?;
                Face::Painted(name)
            };
            let new = new.into(&held.page.surface)?;
            if seen {
                new.appear()?;
            }
            held.told.push(new);
            held.told.drain(..held.told.len().saturating_sub(1 + FADING));
        }
        held.of = of;
        Ok(())
    }

    /// Where the name of the one chosen goes, that has `at`: in macOS' look, right under its icon.
    fn under(&self, at: Cell, lay: &Lay, card: &Card, kit: &Kit) -> Cell {
        let Some(cell) = lay.cells.get(self.list.at()).filter(|_| self.how.mac) else { return at };
        let wide = kit.bar.dim.measure(&self.list.title(card)).map_or(0.0, |size| size.0.ceil() + 2.0).min(at.w);
        Cell { x: (cell.x + (cell.w - wide) / 2.0).clamp(at.x, (at.x + at.w - wide).max(at.x)).round(), w: wide, ..at }
    }

    /// What is typed, over the windows; and that none is called so.
    fn find(&self, held: &mut Held, seen: bool, kit: &mut Kit) -> Result<()> {
        let typed = self.list.typed();
        let top = kit.px(switch::EDGE);
        if typed.is_empty() {
            if let Some(gone) = held.field.take() {
                gone.line.exit(0.0, -kit.px(8.0))?;
                kit.bar.bin(gone);
            }
        } else if held.field.is_none() {
            let field = Field::new(((held.wide - kit.px(FIELD.0)) / 2.0, top), (kit.px(FIELD.0), kit.px(FIELD.1)), "", self.accent(kit, 255), kit)?;
            held.page.surface.visual().Children()?.InsertAtTop(field.line.visual())?;
            if seen {
                field.line.enter(0.0, -kit.px(8.0))?;
            }
            held.field = Some(field);
        }
        if let Some(field) = held.field.as_mut().filter(|_| !typed.is_empty()) {
            field.write(typed, self.round(FIELD.1 / 2.0, kit), kit)?;
        }
        // (The carousel says it where the name goes.)
        let nobody = self.list.cards().len() == 0 && self.how.style != AltTab::Carousel;
        if nobody && held.none.is_none() {
            let none = told(crate::say("No window has that name", "Ninguna ventana se llama así"), held.wide, top + kit.px(switch::FIND) + kit.px(switch::NONE) / 2.0, kit)?;
            held.page.surface.visual().Children()?.InsertAtTop(none.visual())?;
            none.enter(0.0, 0.0)?;
            held.none = Some(none);
        } else if let Some(gone) = held.none.take_if(|_| !nobody) {
            gone.leave()?;
            kit.bar.bin(gone);
        }
        Ok(())
    }

    /// What each key does, along the foot: painted again only when it is something else (fewer fit, or the arrows
    /// lead elsewhere).
    fn tell(&self, held: &mut Held, lay: &Lay, kit: &mut Kit) -> Result<()> {
        if !self.how.keys {
            return Ok(());
        }
        // (On light glass, dark words.)
        let (dim, name) = if self.how.band { (&kit.bar.dim.tinted(INK), kit.bar.dim.tinted(INK)) } else { (&kit.bar.dim, kit.bar.dim.tinted(WHITE)) };
        let raised = if self.how.band { Color { A: 90, ..WHITE } } else { RAISED };
        let said = |hint: Hint| -> (String, &'static str) {
            match hint {
                Hint::Move(ways) => (match ways { Ways::Across => "← →", Ways::Along => "↑ ↓", Ways::All => "← ↑ ↓ →" }.into(), crate::say("Move", "Moverse")),
                Hint::Go => (crate::say("Enter", "Intro").into(), crate::say("Go to it", "Ir a ella")),
                Hint::Find => (crate::say("Letters", "Letras").into(), crate::say("Find", "Buscar")),
                Hint::Cancel => ("Esc".into(), crate::say("Cancel", "Cancelar")),
                Hint::Close => (crate::say("Del", "Supr").into(), crate::say("Close", "Cerrar")),
            }
        };
        let (pad, apart, h) = (kit.px(PAD), kit.px(APART), kit.px(KEY));
        let cap = |key: &str| -> Result<f32> { Ok((name.measure(key)?.0 + 2.0 * pad).max(h)) };
        let wide = |hint: Hint| -> Result<f32> {
            let (key, does) = said(hint);
            Ok(cap(&key)? + pad + dim.measure(does)?.0)
        };
        let hints = switch::hints(&lay.cells, self.takes, lay.w - 2.0 * kit.px(switch::EDGE), apart, |hint| wide(hint).unwrap_or_default());
        if held.keys.as_ref().is_some_and(|k| k.0 == hints) {
            return Ok(());
        }
        let w = hints.iter().map(|hint| wide(*hint)).sum::<Result<f32>>()? + apart * (hints.len() - 1) as f32;
        let line = held.stand.piece(w as u32, h as u32)?;
        let r = self.round(6.0, kit);
        line.surface.paint(|dc| {
            let mut x = 0.0;
            for hint in &hints {
                let ((key, does), (kw, kh)) = (said(*hint), name.measure(&said(*hint).0)?);
                let (box_w, (dw, dh)) = (cap(&key)?, dim.measure(does)?);
                fill(dc, Shape { x, y: 0.0, w: box_w, h, r }, raised)?;
                name.draw(dc, &key, x + ((box_w - kw) / 2.0).round(), ((h - kh) / 2.0).round(), f32::MAX)?;
                dim.draw(dc, does, x + box_w + pad, ((h - dh) / 2.0).round(), f32::MAX)?;
                x += box_w + pad + dw + apart;
            }
            Ok(())
        })?;
        line.put(((held.wide - w) / 2.0).round(), kit.px(switch::EDGE) + h)?;
        // (One through the other: the old one is under the same foot.)
        if let Some((_, old)) = held.keys.take() {
            line.surface.cross(&old.surface, CROSS)?;
            kit.bar.bin(old);
        }
        held.keys = Some((hints, line));
        Ok(())
    }

    // ---- The panel

    /// The panel for the windows that show, on that bar's monitor. Those past what fits are left out: the ones used
    /// longest ago.
    // ponytail: some 70 pictures on a 1920 x 1080 monitor, 60 lines or 200 icons. Scroll them if anyone
    // gets there. (The search finds the others.)
    fn lay(&mut self, bar: &Bar) -> Lay {
        let r = bar.screen.rect;
        let (wide, high) = ((r.right - r.left) as f32 * MOST.0, (r.bottom - r.top) as f32 * MOST.1);
        let most = if self.docked { bar.dock_most((wide, high)) } else { (wide, high) };
        let proportion = |c: &Card| wins::place(c.window).map_or(1.6, |p| (p.right - p.left).max(1) as f32 / (p.bottom - p.top).max(1) as f32);
        self.how.typed = !self.list.typed().is_empty();
        let lay = switch::lay(self.how, &self.list.cards().map(proportion).collect::<Vec<_>>(), most, bar.screen.scale);
        self.list.cut(lay.cells.len());
        lay
    }

    /// Where a panel laid out so goes on that bar's monitor.
    fn place(&self, lay: &Lay, bar: &Bar) -> Shape {
        let r = if self.how.band { BAND } else { self.big_round() + switch::EDGE };
        if self.docked { bar.dock((lay.w, lay.h), r) } else { Shape { r: if bar.flat() { (r * bar.screen.scale).round() } else { bar.round(r) }, ..middle(lay, bar) } }
    }

    /// What people call each app: for one entry an app, and for the search.
    fn name(&mut self) {
        self.list.name(|card| wins::name(&card.app, Some(card.window)));
    }

    /// Another window is the one chosen.
    fn moved(&mut self, room: &mut Room) -> Result<()> {
        let Some(mut view) = self.view.take() else { return Ok(()) };
        if let Some(mut kit) = room.on(view.on) {
            match &mut view.carousel {
                Some(carousel) => carousel.turn(self, &mut kit)?,
                None => self.mark(&mut view.held, &view.lay, true, STEP, &mut kit)?,
            }
        }
        self.view = Some(view);
        Ok(())
    }

    /// The timer rang while it shows: it is the carousel's.
    fn heard(&mut self, room: &mut Room) -> Result<()> {
        let Some(mut view) = self.view.take() else { return Ok(()) };
        if let (Some(mut kit), Some(carousel)) = (room.on(view.on), &mut view.carousel) {
            carousel.heard(self, &mut kit)?;
        }
        self.view = Some(view);
        Ok(())
    }

    /// Others are the windows that show: those that no longer do leave, and the rest close in around the same middle or,
    /// docked, towards the bar.
    fn changed(&mut self, room: &mut Room) -> Result<()> {
        let Some(mut view) = self.view.take() else { return Ok(()) };
        if let Some(mut kit) = room.on(view.on) {
            if let Some(carousel) = &mut view.carousel {
                self.find(&mut view.held, true, &mut kit)?;
                carousel.changed(self, &view.held, &view.glass, &mut kit)?;
                (view.still, view.pressed) = (None, None);
                self.view = Some(view);
                return Ok(());
            }
            view.lay = self.lay(kit.bar);
            view.at = self.place(&view.lay, kit.bar);
            view.glass.go_as(view.at, Swing::like(CLOSES))?;
            view.held.stand.tall(view.lay.h, Some(view.glass.swing()))?; // (it only counts under a bar at the top)
            view.held.page.go(0.0, view.lay.h, view.glass.swing())?;
            self.fill(&mut view.held, &view.lay, true, &mut kit)?;
            // (What came under the pointer now was not chosen with it.)
            (view.still, view.pressed) = (None, None);
        }
        self.view = Some(view);
        Ok(())
    }
}

/// Where a window's X is in its cell: over its picture's name, at the end of its line, or on its icon's corner.
fn close_box(style: AltTab, c: Cell, scale: f32) -> (f32, f32, f32) {
    let band = match style {
        AltTab::Pictures => switch::NAME * scale,
        AltTab::Icons => switch::CLOSE * scale,
        _ => c.h,
    };
    switch::close_box(c.w, band.min(c.h), scale)
}

impl Held {
    /// Where a cell of `lay` is on the page: the glass may be wider or narrower than it came.
    fn on_page(&self, cell: Cell, lay: &Lay) -> Cell {
        Cell { x: cell.x + (self.wide - lay.w) / 2.0, ..cell }
    }
}

/// The bar on whose monitor it comes up, of these (each one's monitor, and whether it is out of the way), and whether it
/// comes out of it: only if that is wanted (`docked`) and the bar is there to be seen, where the pointer is. A monitor
/// with no bar has it in the middle of the first one's.
fn comes_up(docked: bool, p: POINT, bars: impl Iterator<Item = (RECT, bool)>) -> Option<(usize, bool)> {
    let mut first = None;
    for (n, (r, out)) in bars.enumerate() {
        if p.x >= r.left && p.x < r.right && p.y >= r.top && p.y < r.bottom {
            return Some((n, docked && !out));
        }
        first = Some((0, false));
    }
    first
}

/// The middle of that bar's monitor, for a panel of that size.
fn middle(lay: &Lay, bar: &Bar) -> Shape {
    let r = bar.screen.rect;
    let (w, h) = ((r.right - r.left) as f32, (r.bottom - r.top) as f32);
    Shape { x: ((w - lay.w) / 2.0).round(), y: ((h - lay.h) / 2.0).round(), w: lay.w, h: lay.h, r: 0.0 }
}

/// A timer set for `ms` from now, in place of what it had; 0, none.
fn ring(timer: &mut usize, ms: u32) {
    unsafe {
        if *timer != 0 {
            _ = KillTimer(None, *timer);
        }
        *timer = if ms == 0 { 0 } else { SetTimer(None, 0, ms, None) };
    }
}

pub struct Switcher {
    used: Used,
    open: Option<Open>,
    /// The timer that waits to show it and then looks at Alt; 0 with nothing open.
    pub timer: usize,
    /// Nothing is brought to the front: it is said on stderr.
    trial: bool,
    /// Say on stderr how long it takes to be ready.
    timing: bool,
}

/// What the options change before it opens: the keys that are its own (`real`: this copy may take them), and the icons
/// it needs at hand.
pub fn wants(real: bool, chosen: &Settings) -> (Takes, AltTab, u32) {
    let chosen = &*mac::keyed(chosen);
    (if real { Takes::new(chosen) } else { Takes::default() }, chosen.alt_tab, switch::icon(chosen.alt_tab, chosen.alt_tab_size, chosen.look == Look::Macos) as u32)
}

impl Switcher {
    pub fn new(trial: bool, timing: bool) -> Self {
        Switcher { used: Used::default(), open: None, timer: 0, trial, timing }
    }

    /// The open windows changed, or the one in front. One that closed while it shows leaves it, and the rest close up.
    pub fn heard(&mut self, apps: &[Button], room: &mut Room) -> Result<()> {
        let there = |w: isize| apps.iter().any(|b| b.windows.iter().any(|x| x.hwnd == w));
        self.used.front(wins::front(there), there);
        // (Made-up windows are in no list of Windows'.)
        let Some(open) = self.open.as_mut().filter(|_| !(self.trial && fake_switch::on())) else { return Ok(()) };
        if !open.list.keep(there) {
            return Ok(());
        }
        if open.list.is_over() {
            return self.close(room);
        }
        open.changed(room)?;
        self.turns();
        Ok(())
    }

    /// Another is chosen, or others show.
    fn moved(&mut self, room: &mut Room) -> Result<()> {
        if let Some(open) = &mut self.open {
            open.moved(room)?;
        }
        self.turns();
        Ok(())
    }

    /// The carousel wants to be told when it is halfway, and as it opens.
    fn turns(&mut self) {
        if let Some(ms) = self.carousel().and_then(|c| c.wants()) {
            self.wait(ms);
        }
    }

    fn carousel(&mut self) -> Option<&mut Carousel> {
        self.open.as_mut()?.view.as_mut()?.carousel.as_mut()
    }

    /// Have at hand the icons that the switcher shows of these apps, so that none comes late. (Read once each, off
    /// the loop: `Icons::fetch`.)
    pub fn prepare(&self, chosen: &Settings, apps: &[Button], bars: &[Bar], icons: &mut Icons) {
        let chosen = &*mac::keyed(chosen);
        let icon = switch::icon(chosen.alt_tab, chosen.alt_tab_size, chosen.look == Look::Macos);
        let sizes: &[f32] = match chosen.alt_tab {
            AltTab::Windows => return,
            AltTab::Icons => &[icon],
            _ => &[icon, BIG],
        };
        for app in apps.iter().filter(|b| !b.windows.is_empty()) {
            for bar in bars {
                for size in sizes {
                    _ = icons.get(&app.app, (size * bar.screen.scale).round() as u32);
                }
            }
        }
    }

    /// An icon came that wasn't there when it was painted.
    pub fn refresh(&self, room: &mut Room) -> Result<()> {
        let Some((open, view)) = self.open.as_ref().and_then(|o| Some((o, o.view.as_ref()?))) else { return Ok(()) };
        let Some(mut kit) = room.on(view.on) else { return Ok(()) };
        if let Some(carousel) = &view.carousel {
            carousel.refresh(open, &mut kit)?;
        }
        for seat in &view.held.seats {
            if let Some(card) = open.list.cards().find(|c| c.window == seat.window) {
                open.paint(&seat.words, card, &seat.title, seat.cell, &mut kit)?;
            }
        }
        Ok(())
    }

    /// What the keys ask. `windows` is called if it opens: those there are now.
    pub fn ask(&mut self, ask: Ask, chosen: &Settings, windows: impl FnOnce() -> Vec<Win>, room: &mut Room) -> Result<()> {
        if self.open.is_some() {
            self.answer(ask, room)?;
        } else if matches!(ask, Ask::Next | Ask::Back) {
            match fake_switch::now().filter(|_| self.trial) {
                Some((chosen, windows)) => {
                    let front = windows.first().map(|w| w.hwnd);
                    self.start(ask, &chosen, windows, front);
                }
                None => {
                    let windows = windows();
                    let front = wins::front(|h| windows.iter().any(|w| w.hwnd == h));
                    self.start(ask, chosen, windows, front);
                }
            }
        } // (anything else: it closed meanwhile)
        if self.trial {
            fake_switch::report(self.open.as_ref().map(|o| &o.list));
        }
        Ok(())
    }

    /// The same, with it open.
    fn answer(&mut self, ask: Ask, room: &mut Room) -> Result<()> {
        let Some(open) = &mut self.open else { return Ok(()) };
        let way = match ask {
            Ask::Next | Ask::Back => {
                open.list.step(if ask == Ask::Next { 1 } else { -1 });
                return self.moved(room);
            }
            Ask::Type(_) | Ask::Erase => {
                open.name();
                open.list.write(if let Ask::Type(c) = ask { Some(c) } else { None });
                open.changed(room)?;
                self.turns();
                return Ok(());
            }
            Ask::Pick => return self.pick(room),
            Ask::Cancel => return self.away(room),
            // The window chosen is asked to close, as its own X would. It leaves when Windows says that it went; one that
            // asks first whether to save stays, with its question.
            Ask::Close => {
                match open.list.chosen().map(|card| card.window) {
                    Some(window) if self.trial => eprintln!("would close: window {window:#x}"),
                    Some(window) => wins::close_window(window),
                    None => {}
                }
                return Ok(());
            }
            // Alt is up and nobody heard it. With the same window in front it was a choice that the hook missed;
            // otherwise somebody else came (a prompt, the lock screen) and took it.
            Ask::Lost if unsafe { GetForegroundWindow() } == open.front => return self.pick(room),
            Ask::Lost => return self.away(room),
            Ask::Left => (-1, 0),
            Ask::Right => (1, 0),
            Ask::Up => (0, -1),
            Ask::Down => (0, 1),
        };
        // Past the end of its row it goes on with the next.
        match open.view.as_ref().and_then(|v| switch::toward(&v.lay.cells, open.list.at(), way)) {
            Some(to) => open.list.choose(to),
            None => open.list.step(way.0 + way.1),
        }
        self.moved(room)
    }

    /// Alt+Tab: the windows as they are now, those the options have in it, the one before this chosen. Nothing shows
    /// yet. `front` is the one of them in front.
    fn start(&mut self, ask: Ask, chosen: &Settings, mut windows: Vec<Win>, front: Option<isize>) {
        let chosen = &*mac::keyed(chosen);
        self.used.sort(&mut windows, front, |w| w.hwnd);
        let app = windows.iter().find(|w| Some(w.hwnd) == front).map(|w| w.app.clone());
        let pointed = if chosen.alt_tab_here { wins::monitor_pointed() } else { 0 };
        let monitor = |w: &Win| if chosen.alt_tab_here { wins::monitor(w.hwnd) } else { 0 };
        let left = windows.into_iter().filter(|w| choose::takes(chosen, w.minimized, monitor(w), pointed));
        let cards = left.map(|w| Card { window: w.hwnd, app: w.app, title: w.title, name: String::new() }).collect();
        let list = List::open(ask, cards, front.zip(app.as_deref()), chosen.alt_tab_apps);
        if list.is_over() {
            hook::switcher_closed();
            return hook::give_back();
        }
        let how = How { style: chosen.alt_tab, size: chosen.alt_tab_size, keys: chosen.alt_tab_keys, typed: false, band: chosen.look == Look::WindowsVista && chosen.alt_tab == AltTab::Pictures, mac: chosen.look == Look::Macos && matches!(chosen.alt_tab, AltTab::Icons | AltTab::Pictures) };
        let dim = chosen.alt_tab_behind == AltTabBehind::Dim;
        self.open = Some(Open { list, how, takes: Takes::new(chosen), apps: chosen.alt_tab_apps, dim, docked: chosen.alt_tab_docked, here: front, front: unsafe { GetForegroundWindow() }, view: None });
        self.wait(SHOW);
    }

    fn wait(&mut self, ms: u32) {
        ring(&mut self.timer, ms);
    }

    /// Its timer rang: it shows, or it looks whether Alt is still down.
    pub fn tick(&mut self, room: &mut Room) -> Result<()> {
        let Some(open) = &mut self.open else {
            self.wait(0);
            hook::give_back();
            return Ok(());
        };
        if !self.trial && !hook::alt_down() {
            hook::switcher_closed();
            return self.answer(Ask::Lost, room);
        }
        if open.view.is_none() {
            let started = Instant::now();
            open.show(room, self.timing.then_some(started))?;
        } else {
            open.heard(room)?;
        }
        self.wait(LOOK);
        self.turns();
        Ok(())
    }

    /// Put it away without the keys having asked: they are told.
    pub fn close(&mut self, room: &mut Room) -> Result<()> {
        if self.open.is_some() {
            hook::switcher_closed();
        }
        self.away(room)
    }

    /// It goes, and nothing else changes: whoever had the keyboard has it. (What the keys asked they know:
    /// told again, late, they would forget the Alt+Tab that came right after it.)
    fn away(&mut self, room: &mut Room) -> Result<()> {
        hook::give_back();
        self.fold(None, room)
    }

    /// The panel goes, shrinking and fading; docked, back into the bar. The carousel goes a little into the window that is
    /// gone to, `to`.
    fn fold(&mut self, to: Option<isize>, room: &mut Room) -> Result<()> {
        self.wait(0);
        let Some(Open { view: Some(view), docked, .. }) = self.open.take() else { return Ok(()) };
        if let Some(bar) = room.bars.iter_mut().find(|b| b.screen.input() == view.on) {
            if docked {
                leave(view.held.stand.visual())?;
            }
            if let Some(carousel) = &view.carousel {
                let r = bar.screen.rect;
                let middle = to.and_then(wins::place).map(|p| ((p.left + p.right) as f32 / 2.0 - r.left as f32, (p.top + p.bottom) as f32 / 2.0 - r.top as f32));
                carousel.leave(docked, middle, bar)?;
            } else {
                if docked && bar.flat() { view.glass.go(bar.dock_from(view.at))? } else { view.glass.go_as(if docked { bar.dock_from(view.at) } else { small(view.at) }, Swing::like(GOES))? }
            }
            view.glass.fade(0.0)?;
            view.dim.as_ref().map_or(Ok(()), |dim| dim.fade(0.0))?;
            // As the last of it goes, Windows gives the screen back to the app under it, and some graphics cards show one of the
            // frames before that for an instant: the switcher, blinking. So a few more are drawn with nothing of it, by a plate over
            // all that nobody can see.
            // (No recording of the screen has it: that is of what is drawn, not of what the card shows.)
            let r = bar.screen.rect;
            let clears = Plate::new(room.painter, Shape { x: 0.0, y: 0.0, w: (r.right - r.left) as f32, h: (r.bottom - r.top) as f32, r: 0.0 }, Color { A: 1, R: 0, G: 0, B: 0 })?;
            bar.screen.over(clears.visual())?;
            clears.show(0.0, CLEARS)?;
            bar.lend(false, false)?;
            bar.bin((view, clears));
        }
        Ok(())
    }

    /// The window chosen comes to the front, and it goes. (It first: while Windows switches, what is asked of
    /// the compositor waits.)
    fn pick(&mut self, room: &mut Room) -> Result<()> {
        // The one that is in front already stays as it is, with whatever dialog of its has the keyboard. (And nothing
        // was found: nothing changes.)
        let to = self.open.as_ref().and_then(|o| Some((o.list.chosen()?.window, o.list.at(), o.here))).filter(|t| Some(t.0) != t.2);
        let into = self.open.as_ref().and_then(|o| Some(o.list.chosen()?.window));
        self.fold(into, room)?;
        match to {
            Some((window, place, _)) if self.trial => eprintln!("would bring: window {window:#x}, number {place} in the list"),
            Some((window, ..)) => {
                // (The right to bring it is ours while the keyboard is: it isn't given back first.)
                wins::activate(window);
                if hook::catching() {
                    self.wait(BACK);
                }
            }
            None => hook::give_back(),
        }
        Ok(())
    }

    /// While it shows, the pointer on its monitor is for it: over a window it chooses it, a click goes there, and
    /// one anywhere else puts it away. False: not its business.
    pub fn point(&mut self, e: &Event, room: &mut Room) -> Result<bool> {
        let Some(open) = &mut self.open else { return Ok(false) };
        let Some(view) = &mut open.view else { return Ok(false) };
        let on = view.on;
        let (style, crosses, scale) = (open.how.style, open.how.crosses(), room.on(on).map_or(1.0, |kit| kit.px(1.0)));
        let at = open.list.at();
        let card = |v: &View, x: f32, y: f32| if let Some(carousel) = &v.carousel { carousel.hit(at, x, y) } else { v.lay.cells.iter().position(|c| x >= v.at.x + c.x && x < v.at.x + c.x + c.w && y >= v.at.y + c.y && y < v.at.y + c.y + c.h) };
        let on_cross = |v: &View, n: usize, x: f32, y: f32| match &v.carousel {
            Some(carousel) => n == at && carousel.on_cross(n, x, y, scale),
            None => n == at && crosses && v.lay.cells.get(n).is_some_and(|c| {
                let ((bx, by, side), cx, cy) = (close_box(style, *c, scale), x - v.at.x - c.x, y - v.at.y - c.y);
                cx >= bx && cx < bx + side && cy >= by && cy < by + side
            }),
        };
        match *e {
            Event::Move(h, x, y) if h == on => {
                // (Windows tells of the pointer when a window comes under it, moved or not.)
                if *view.still.get_or_insert((x, y)) == (x, y) {
                    return Ok(true);
                }
                view.still = Some((f32::MIN, f32::MIN));
                // (Not in the carousel: the one chosen would leave, another come under the pointer, and so on to the end.)
                if let Some(n) = card(view, x, y).filter(|_| view.carousel.is_none()) {
                    open.list.choose(n);
                    open.moved(room)?;
                }
            }
            Event::Press(h, x, y) if h == on => view.pressed = Some(card(view, x, y)),
            Event::Click(h, x, y) if h == on => {
                let up = card(view, x, y);
                match view.pressed.take() {
                    // On its X the window is asked to close, as Delete does, and the switcher stays.
                    Some(Some(n)) if up == Some(n) && on_cross(view, n, x, y) => match open.list.cards().nth(n).map(|card| card.window) {
                        Some(window) if self.trial => eprintln!("would close: window {window:#x}"),
                        Some(window) => wins::close_window(window),
                        None => {}
                    },
                    Some(Some(n)) if up == Some(n) => {
                        open.list.choose(n);
                        open.moved(room)?;
                        hook::switcher_closed();
                        self.pick(room)?;
                    }
                    Some(None) if up.is_none() => self.close(room)?,
                    _ => {}
                }
            }
            Event::Wheel(h, _, _, notches) if h == on => {
                open.list.step(if notches > 0.0 { -1 } else { 1 });
                self.moved(room)?;
            }
            Event::Out(h) | Event::Menu(h, ..) if h == on => {}
            _ => return Ok(false),
        }
        Ok(true)
    }
}

impl Open {
    /// It comes up, on the pointer's monitor (or the first bar's, if there is no bar on that one). (Of the two of macOS' look, by the Dock.)
    fn show(&mut self, room: &mut Room, timing: Option<Instant>) -> Result<()> {
        let mut p = POINT::default();
        _ = unsafe { GetCursorPos(&mut p) };
        let Some((n, docked)) = comes_up(self.docked, p, room.bars.iter().map(|b| (if b.is_menu() { RECT::default() } else { b.screen.rect }, b.out()))) else { return Ok(()) };
        let on = room.bars[n].screen.input();
        self.docked = docked;
        let Some(mut kit) = room.on(on) else { return Ok(()) };
        if self.apps {
            self.name();
        }
        if docked {
            // (Before anything is placed: its row closes in.)
            kit.bar.make_way(kit.engine, kit.painter)?;
        }
        let windows = self.list.cards().len();
        let plan = (self.how.style == AltTab::Carousel).then(|| carousel::plan(self, kit.bar));
        let lay = plan.as_ref().map_or_else(|| self.lay(kit.bar), |plan| plan.lay.clone());
        let held = self.held(&lay, &mut kit)?;
        let at = self.place(&lay, kit.bar);
        let (glass, carousel) = if let Some(plan) = &plan {
            // (What is over the pictures and under them stands on a stage that isn't seen, with their panes behind it.)
            let at = Shape { x: at.x.round(), y: at.y.round(), ..at };
            let carousel = Carousel::new(self, plan, at, &held, &mut kit)?;
            let mut stage = Glass::bare(kit.engine, &kit.bar.screen, at)?;
            stage.edge = lumbak_core::edge::Edge::Bottom;
            (stage, Some(carousel))
        } else if self.how.band {
            let mut glass = kit.bar.band_glass(kit.engine, if docked { kit.bar.dock_from(at) } else { small(at) })?;
            if !docked {
                glass.edge = lumbak_core::edge::Edge::Bottom;
            }
            (glass, None)
        } else if docked {
            (kit.bar.dock_glass(kit.engine, at, PANE)?, None)
        } else {
            let mut glass = Glass::new(kit.engine, &kit.bar.screen, small(at), PANE)?;
            glass.edge = lumbak_core::edge::Edge::Bottom; // (it is in the middle of the monitor, whatever the edge the bar is at)
            glass.look(&kit.bar.screen, kit.bar.look)?;
            (glass, None)
        };
        let glass_at = if carousel.is_some() { glass.to() } else { at };
        held.stand.on(&glass)?;
        held.stand.visual().SetOpacity(1.0)?; // it fades in with the glass
        // (After the glass has its look: that may put a shadow at the bottom, and the dark goes under it.)
        let dim = if self.dim {
            let r = kit.bar.screen.rect;
            let all = Shape { x: 0.0, y: 0.0, w: (r.right - r.left) as f32, h: (r.bottom - r.top) as f32, r: 0.0 };
            let dim = Plate::new(kit.painter, all, DIM)?;
            dim.visual().SetOpacity(0.0)?;
            kit.bar.screen.under(dim.visual())?;
            dim.fade(1.0)?;
            Some(dim)
        } else {
            None
        };
        glass.appear()?;
        if carousel.is_some() || docked && kit.bar.flat() { glass.go(glass_at)? } else { glass.go_as(glass_at, Swing::like(COMES))? }
        kit.bar.lend(true, docked)?;
        if let Some(started) = timing {
            eprintln!("switcher {:.1} ms ({:.1} of them the pictures): {} of {windows} windows, {:?}{}, {} x {} px", started.elapsed().as_secs_f64() * 1e3, kit.pictures.as_secs_f64() * 1e3, carousel.as_ref().map_or(lay.cells.len(), Carousel::made), self.how.style, if docked { ", docked" } else { "" }, lay.w, lay.h);
        }
        self.view = Some(View { on, at: glass_at, lay, still: None, pressed: None, held, carousel, glass, dim });
        room.icons.fetch(crate::icons_came);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEFT: RECT = RECT { left: 0, top: 0, right: 1920, bottom: 1080 };
    const RIGHT: RECT = RECT { left: 1920, top: 0, right: 3840, bottom: 1080 };

    fn at(docked: bool, x: i32, bars: &[(RECT, bool)]) -> Option<(usize, bool)> {
        comes_up(docked, POINT { x, y: 500 }, bars.iter().copied())
    }

    #[test]
    fn docked_it_comes_out_of_the_pointers_bar() {
        assert_eq!(at(true, 2000, &[(LEFT, false), (RIGHT, false)]), Some((1, true)));
    }

    #[test]
    fn a_bar_out_of_the_way_leaves_it_in_the_middle() {
        assert_eq!(at(true, 2000, &[(LEFT, false), (RIGHT, true)]), Some((1, false)));
    }

    #[test]
    fn a_monitor_with_no_bar_has_it_in_the_middle_of_the_first() {
        assert_eq!(at(true, 2000, &[(LEFT, false)]), Some((0, false)));
    }

    #[test]
    fn not_wanted_it_is_never_docked() {
        assert_eq!(at(false, 100, &[(LEFT, false)]), Some((0, false)));
    }

    #[test]
    fn with_no_bar_at_all_there_is_nowhere() {
        assert_eq!(at(true, 100, &[]), None);
    }

    /// macOS': the icons, with a plain mark, over its Dock and out of it; and the pictures.
    #[test]
    fn what_macos_has_can_be_looked_at() -> Result<()> {
        use crate::bar::seen::Seen;
        for (docked, alt_tab) in [(false, AltTab::Icons), (true, AltTab::Icons), (false, AltTab::Pictures)] {
            let chosen = Settings { look: Look::Macos, alt_tab, alt_tab_docked: docked, ..Settings::default() };
            let Seen { bar, painter, mut icons, engine, .. } = Seen::with(lumbak_core::mac::dress(&chosen, lumbak_core::mac::Strip::Dock), 1.0)?;
            let mut bars = [bar];
            let cards = (1..=6).map(|n| Card { window: n, app: Seen::app(n as usize % 5), title: format!("Made-up app {n}"), name: String::new() }).collect();
            let how = How { style: chosen.alt_tab, size: chosen.alt_tab_size, mac: true, ..How::default() };
            let mut open = Open { list: List::open(Ask::Next, cards, Some((1, "")), false), how, takes: Takes::new(&chosen), apps: true, dim: false, docked, here: None, front: HWND::default(), view: None };
            open.show(&mut Room { engine: &engine, painter: &painter, bars: &mut bars, icons: &mut icons }, None)?;
            assert!(open.view.is_some(), "it shows");
            lumbak_compose::shot(&bars[0].screen, 900)?.keep(if docked { "mac-switch-docked" } else if alt_tab == AltTab::Icons { "mac-switch" } else { "mac-switch-pictures" }).expect("written");
        }
        Ok(())
    }

    /// Windows Vista's: glass with the title of the one chosen over all the pictures.
    #[test]
    fn a_band_of_pictures_can_be_looked_at() -> Result<()> {
        use crate::bar::seen::Seen;
        let windows = |many: isize| (1..=many).map(|n| Win { hwnd: n, title: format!("Window {n} of a made-up app"), app: Seen::app(n as usize % 5), minimized: false }).collect::<Vec<_>>();
        for (docked, many) in [(false, 5), (true, 3), (false, 12)] {
            let chosen = Settings { look: Look::WindowsVista, alt_tab: AltTab::Pictures, alt_tab_docked: docked, ..Settings::default() };
            let trial = Seen::with(chosen.clone(), 1.0)?;
            let Seen { bar, painter, mut icons, engine, .. } = trial;
            let mut bars = [bar];
            let how = How { style: chosen.alt_tab, size: chosen.alt_tab_size, keys: true, typed: false, band: true, mac: false };
            let list = List::open(Ask::Next, windows(many).into_iter().map(|w| Card { window: w.hwnd, app: w.app, title: w.title, name: String::new() }).collect(), Some((1, "")), false);
            let mut open = Open { list, how, takes: Takes::new(&chosen), apps: false, dim: false, docked, here: None, front: HWND::default(), view: None };
            open.show(&mut Room { engine: &engine, painter: &painter, bars: &mut bars, icons: &mut icons }, None)?;
            let view = open.view.as_ref().expect("it shows");
            assert!(view.lay.told.is_some_and(|t| view.lay.cells.iter().all(|c| c.y >= t.y + t.h)));
            lumbak_compose::shot(&bars[0].screen, 900)?.keep(&format!("vista-band-{many}")).expect("written");
        }
        Ok(())
    }
}
