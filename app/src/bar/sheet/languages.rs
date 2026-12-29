//! The language chosen: its row on the System page has its flag and its name on a button, and a press on it brings out a
//! card with all there are, over the page. Each has its flag, its name as its own speakers write it (for whoever reads
//! only that one) and, dimmer, what it is called in the one lumbak speaks. A press on one chooses it at once and the
//! card goes; a press anywhere else, or Esc, only puts it away. The arrows, Home and End go along it, a letter goes to
//! the next name that starts with it, and Enter chooses.
//!
//! It is painted once, as it comes out: the light goes from one to another and the list rolls by the compositor.
// ponytail: no box to filter by, a letter is enough for some thirty names. `Field`, as in the free colour's, past that.
use super::colour::{ground, place, within};
use super::*;
use crate::lang::tongue;
use lumbak_compose::FLAG;
use std::sync::Mutex;

const WIDE: f32 = 380.0;
const HIGH: f32 = 38.0;
/// Around the rows, and within one to what it says.
const PAD: f32 = 6.0;
const IN: f32 = 12.0;
/// From the flag to the name, and what the mark of the one chosen takes at the end.
const APART: f32 = 12.0;
const MARK: f32 = 30.0;
/// How many are seen at once. (Past them the next one is cut in half: it says that there are more.)
const SEEN: usize = 9;
/// How much of the colour is under the one chosen: its words have to be read on it.
const CHOSEN: f32 = 0.35;

/// A language as the list has it.
pub(super) struct Choice {
    language: Language,
    own: &'static str,
    name: &'static str,
}

/// All there are: Windows' own first, and the rest by their names.
fn all() -> Vec<Choice> {
    let choice = |language| {
        let tongue = tongue(language);
        Choice { language, own: tongue.own, name: tongue.name }
    };
    let mut all = Language::ALL.map(|l| choice(l.0));
    lumbak_core::order::few(&mut all, |c| c.own.to_lowercase());
    std::iter::once(choice(Language::Auto)).chain(all).collect()
}

impl Plan<'_> {
    /// The flag of the language chosen and its name, on a button that ends at `right`, its middle at `y`. Where it starts.
    pub(super) fn language(&mut self, language: Language, right: f32, y: f32) -> Result<f32> {
        let (own, arrow, high) = (tongue(language).own, "\u{E70D}", self.px(30.0));
        let (pad, apart, mark, (fw, fh)) = (self.px(12.0), self.px(10.0), self.wide(Pen::Glyph, arrow)?, self.flag_size());
        let name = self.wide(Pen::Face, own)?;
        let at = Shape { x: right - pad - mark - apart - name - apart - fw - pad, y: y - high / 2.0, w: 2.0 * pad + mark + 2.0 * apart + name + fw, h: high, r: high / 2.0 };
        self.fill(at, RAISED);
        self.flags.push((Shape { x: at.x + pad, y: (y - fh / 2.0).round(), w: fw, h: fh, r: self.px(3.0) }, language.code()));
        self.word(Pen::Face, own, at.x + pad + fw + apart, y, f32::MAX)?;
        self.word(Pen::Glyph, arrow, right - pad - mark, y, f32::MAX)?;
        self.spots.push((at, Act::Languages));
        Ok(at.x)
    }

    fn flag_size(&self) -> (f32, f32) {
        (self.px(FLAG.0), self.px(FLAG.1))
    }

    /// The list's rows, from its own corner, `w` across.
    fn languages(&mut self, all: &[Choice], chosen: Language, w: f32) -> Result<()> {
        let ((fw, fh), within, apart, mark) = (self.flag_size(), self.px(IN), self.px(APART), self.px(MARK));
        for (n, choice) in all.iter().enumerate() {
            let at = row(n, w, self.scale);
            let mid = at.y + at.h / 2.0;
            self.flags.push((Shape { x: within, y: (mid - fh / 2.0).round(), w: fw, h: fh, r: self.px(3.0) }, choice.language.code()));
            let (left, end) = (within + fw + apart, w - mark);
            // (The language spoken is called the same twice.)
            let name = if choice.name == choice.own { "" } else { choice.name };
            let wide = self.wide(Pen::Dim, name)?;
            self.word(Pen::Face, choice.own, left, mid, end - wide - apart - left)?;
            if wide > 0.0 {
                self.word(Pen::Dim, name, end - wide, mid, wide)?;
            }
            if choice.language == chosen {
                let sign = "\u{E73E}";
                self.word(Pen::Glyph, sign, w - ((mark + self.wide(Pen::Glyph, sign)?) / 2.0).round(), mid, f32::MAX)?;
                self.moving.push(Moving { at, opacity: CHOSEN, knob: false });
            }
        }
        Ok(())
    }
}

/// Where row `n` is in the list.
fn row(n: usize, w: f32, scale: f32) -> Shape {
    let high = (HIGH * scale).round();
    Shape { x: 0.0, y: high * n as f32, w, h: high, r: (10.0 * scale).round() }
}

pub(super) struct List {
    all: Vec<Choice>,
    at: Shape,
    scale: f32,
    /// The row the light is on, and the one the button went down on.
    on: usize,
    down: Option<usize>,
    /// How far it can roll.
    most: f32,
    leaf: Leaf,
    roll: Roll,
    thumb: Plate,
    view: View,
    card: Surface,
}

impl List {
    /// Out by the button at `by` in a window of `size`, with the light on the one chosen.
    fn new(painter: &Painter, window: &Window, texts: &[Text; 7], (size, scale): ((f32, f32), f32), all: Vec<Choice>, chosen: Language, by: Shape) -> Result<List> {
        let px = |v: f32| (v * scale).round();
        let seen = if all.len() > SEEN { SEEN as f32 + 0.5 } else { all.len() as f32 };
        let at = place(by, (WIDE, seen * HIGH + 2.0 * PAD), size, scale);
        let (pad, w, h) = (px(PAD), at.w - 2.0 * px(PAD), at.h - 2.0 * px(PAD));
        let card = Surface::new(painter, at.w as u32, at.h as u32)?;
        card.place(at.x, at.y)?;
        card.paint(|dc| ground(dc, at, scale.round()))?;
        let view = View::new(painter, w, h)?;
        view.place(pad, pad)?;
        card.visual().Children()?.InsertAtTop(view.visual())?;
        let mut plan = Plan::new(texts, scale);
        plan.languages(&all, chosen, w)?;
        let whole = px(HIGH) * all.len() as f32;
        let leaf = Leaf::new(painter, plan, w, whole)?;
        let roll = view.roll()?;
        roll.hold(leaf.back.visual())?;
        let thumb = Plate::new(painter, Shape { x: 0.0, y: 0.0, w: 0.0, h: 0.0, r: 0.0 }, Color { A: 90, ..WHITE })?;
        card.visual().Children()?.InsertAtTop(thumb.visual())?;
        window.hold(card.visual())?;
        let on = all.iter().position(|c| c.language == chosen).unwrap_or(0);
        let mut list = List { all, at, scale, on, down: None, most: (whole - h).max(0.0), leaf, roll, thumb, view, card };
        // (The one chosen in the middle, if there are more than fit.)
        let middle = row(on, w, scale).y - ((h - px(HIGH)) / 2.0).round();
        list.roll.put(middle.clamp(0.0, list.most))?;
        list.view.fades(&list.roll, whole, h, px(18.0))?;
        list.thumb.put(list.bar())?;
        list.light()?;
        // (From the side the button is on.)
        list.card.enter(0.0, if at.y > by.y { -1.0 } else { 1.0 } * px(10.0))?;
        Ok(list)
    }

    /// It goes. (Keep it until it has gone.)
    pub(super) fn leave(&self) -> Result<()> {
        self.card.exit(0.0, 0.0)
    }

    /// The row at that point of the window.
    fn row_at(&self, x: f32, y: f32) -> Option<usize> {
        let (pad, size) = ((PAD * self.scale).round(), self.view.visual().Size().ok()?);
        let (x, y) = (x - self.at.x - pad, y - self.at.y - pad);
        let seen = Shape { x: 0.0, y: 0.0, w: size.X, h: size.Y, r: 0.0 };
        let n = ((y + self.roll.to()) / (HIGH * self.scale).round()) as usize;
        (within(seen, x, y) && n < self.all.len()).then_some(n)
    }

    fn place_of(&self, n: usize) -> Shape {
        row(n, self.at.w - 2.0 * (PAD * self.scale).round(), self.scale)
    }

    fn light(&mut self) -> Result<()> {
        self.leaf.light.go(Some((self.place_of(self.on), self.down == Some(self.on))), self.scale, false)
    }

    /// The pointer is there: the light goes to what is under it, or stays where it was.
    fn point(&mut self, (x, y): (f32, f32)) -> Result<()> {
        self.on = self.row_at(x, y).unwrap_or(self.on);
        self.light()
    }

    /// Where it says how far it has rolled, at the card's right edge: nothing if all of it is seen.
    fn bar(&self) -> Shape {
        let (px, h) = (|v: f32| (v * self.scale).round(), self.at.h - 4.0 * (PAD * self.scale).round());
        let high = if self.most > 0.0 { (h * h / (h + self.most)).round() } else { 0.0 };
        let y = 2.0 * px(PAD) + if self.most > 0.0 { ((h - high) * self.roll.to() / self.most).round() } else { 0.0 };
        Shape { x: self.at.w - px(5.0), y, w: px(3.0), h: high, r: px(1.5) }
    }

    fn roll(&mut self, to: f32) -> Result<()> {
        self.roll.go(to.clamp(0.0, self.most).round())?;
        self.thumb.go(self.bar())
    }

    /// The light goes to that row, and it is in sight.
    fn go(&mut self, n: usize) -> Result<()> {
        self.on = n;
        let (at, high) = (self.place_of(n), self.at.h - 2.0 * (PAD * self.scale).round());
        self.roll(self.roll.to().clamp((at.y + at.h - high).min(at.y), at.y))?;
        self.light()
    }

    /// Where a key takes the light; nothing for one that means nothing here.
    fn step(&self, key: usize) -> Option<usize> {
        let last = self.all.len().checked_sub(1)?;
        Some(match key {
            0x26 => self.on.checked_sub(1).unwrap_or(last), // up
            0x28 => if self.on == last { 0 } else { self.on + 1 }, // down
            0x21 => self.on.saturating_sub(SEEN - 1), // a page up
            0x22 => (self.on + SEEN - 1).min(last),
            0x24 => 0, // home
            0x23 => last,
            _ => return None,
        })
    }

    /// The next one whose name, its own or ours for it, starts with what was typed.
    fn typed(&self, unit: u16) -> Option<usize> {
        let typed = char::from_u32(unit.into()).filter(|c| c.is_alphanumeric())?.to_lowercase().to_string();
        let starts = |n: &usize| [self.all[*n].own, self.all[*n].name].iter().any(|name| name.to_lowercase().starts_with(&typed));
        (1..=self.all.len()).map(|n| (self.on + n) % self.all.len()).find(starts)
    }
}

impl Sheet {
    /// The list comes out by its button, which is on the page at `at`.
    pub(super) fn ask_language(&mut self, painter: &Painter, chosen: &Settings, at: Shape) -> Result<()> {
        let body = &self.body;
        let by = Shape { x: at.x + body.px(SIDE), y: at.y + body.px(HEAD) - body.page.roll.to(), ..at };
        self.list = Some(List::new(painter, &self.window, &body.texts, (body.size, body.scale), all(), chosen.language, by)?);
        Ok(())
    }

    /// The card goes, if it is out.
    pub(super) fn put_list_away(&mut self) -> Result<()> {
        if let Some(list) = self.list.take() {
            list.leave()?;
            self.bin(list);
        }
        Ok(())
    }

    /// That row is chosen: the card goes, and the settings have it from now on.
    fn choose_language(&mut self, n: usize, chosen: &Settings) -> Result<Said> {
        let language = self.list.as_ref().and_then(|list| list.all.get(n)).map(|c| c.language);
        self.put_list_away()?;
        Ok(match language {
            Some(language) if language != chosen.language => Said::Chosen(Settings { language, ..chosen.clone() }, true),
            _ => Said::Nothing,
        })
    }

    /// With the list out, the pointer and the keys are its own. What the loop has to do; nothing, if what happened is not
    /// for it.
    pub(super) fn on_list(&mut self, e: &Event, chosen: &Settings) -> Result<Option<Said>> {
        let Some(list) = &mut self.list else { return Ok(None) };
        match *e {
            Event::Move(_, x, y) => {
                self.pointer = Some((x, y));
                list.point((x, y))?;
            }
            Event::Press(_, x, y) => {
                self.pointer = Some((x, y));
                list.down = list.row_at(x, y);
                if within(list.at, x, y) {
                    list.point((x, y))?;
                } else {
                    self.put_list_away()?;
                    self.point(self.pointer)?;
                }
            }
            Event::Click(_, x, y) => {
                let down = list.down.take();
                if let Some(n) = list.row_at(x, y).filter(|n| down == Some(*n)) {
                    let said = self.choose_language(n, chosen)?;
                    // (The light of the page goes from the button to what is under the pointer.)
                    self.point(Some((x, y)))?;
                    return Ok(Some(said));
                }
                list.light()?;
            }
            Event::Wheel(.., notches) => {
                list.roll(list.roll.to() - notches * (3.0 * HIGH * list.scale).round())?;
                if let Some(at) = self.pointer {
                    list.point(at)?;
                }
            }
            Event::Key(_, CLOSE) => return Ok(None),
            Event::Key(_, 0x0D | 0x20) => {
                let on = list.on;
                return self.choose_language(on, chosen).map(Some);
            }
            Event::Key(_, ESC | 0x09) => {
                self.put_list_away()?;
                self.light()?;
            }
            Event::Key(_, key) => {
                if let Some(n) = list.step(key) {
                    list.go(n)?;
                }
            }
            Event::Char(_, unit) => {
                if let Some(n) = list.typed(unit) {
                    list.go(n)?;
                }
            }
            _ => return Ok(None),
        }
        Ok(Some(Said::Nothing))
    }

    /// The next thing a trial's hand does with it, by messages to the window itself, as a real one's come.
    pub fn play_languages(&mut self) {
        for hand in std::mem::take(&mut *HANDS.lock().unwrap_or_else(|held| held.into_inner())) {
            let send = |message, what: usize, (x, y): (f32, f32)| {
                let at = LPARAM((y as i32 as isize) << 16 | (x as i32 as isize & 0xFFFF));
                unsafe { _ = PostMessageW(Some(self.window.hwnd()), message, WPARAM(what), at) };
            };
            let body = &self.body;
            let button = || body.page.leaf.spots.iter().find(|spot| spot.1 == Act::Languages).map(|(at, _)| (at.x + at.w / 2.0 + body.px(SIDE), at.y + at.h / 2.0 + body.px(HEAD) - body.page.roll.to()));
            let of = |language| {
                let list = self.list.as_ref()?;
                let at = list.place_of(list.all.iter().position(|c| c.language == language)?);
                Some((list.at.x + at.w / 2.0, list.at.y + (PAD * list.scale).round() + at.y + at.h / 2.0 - list.roll.to()))
            };
            let point = match hand {
                Hand::Key(key) => {
                    send(WM_KEYDOWN, key, (0.0, 0.0));
                    continue;
                }
                Hand::Type(unit) => {
                    send(WM_CHAR, unit as usize, (0.0, 0.0));
                    continue;
                }
                Hand::Point(language) | Hand::Click(Some(language)) => of(language),
                Hand::Click(None) => button(),
            };
            let Some(point) = point else {
                eprintln!("  there is nothing there to press");
                continue;
            };
            send(WM_MOUSEMOVE, 0, point);
            if matches!(hand, Hand::Click(_)) {
                send(WM_LBUTTONDOWN, 1, point);
                send(WM_LBUTTONUP, 0, point);
            }
        }
    }
}

/// What a trial does with a made-up pointer and made-up keys: the pointer to a language of the list; a click on one, or
/// on the row's button (none); a key; and a letter.
#[derive(Clone, Copy)]
enum Hand {
    Point(Language),
    Click(Option<Language>),
    Key(usize),
    Type(u16),
}

static HANDS: Mutex<Vec<Hand>> = Mutex::new(Vec::new());

impl Sheet {
    /// A made-up run of it over the settings window (each step is said on stderr with its time): the list out, the keys along
    /// it, and Esc; out again and Portuguese pressed; English, by its letter and Enter; and as Windows again, by the keys.
    pub fn pretend_languages() {
        let started = std::time::Instant::now();
        std::thread::spawn(move || {
            let steps: [(&str, &[Hand], u64); 14] = [
                ("the list comes out", &[Hand::Click(None)], 1500),
                ("down", &[Hand::Key(0x28)], 350),
                ("down", &[Hand::Key(0x28)], 350),
                ("up", &[Hand::Key(0x26)], 350),
                ("Esc: it goes, and nothing is chosen", &[Hand::Key(ESC)], 1000),
                ("out again", &[Hand::Click(None)], 900),
                ("the pointer over Português", &[Hand::Point(Language::PtBr)], 900),
                ("Português, by a click", &[Hand::Click(Some(Language::PtBr))], 3000),
                ("out again, in it", &[Hand::Click(None)], 1500),
                ("the letter e", &[Hand::Type('e' as u16)], 700),
                ("Enter: the first with that letter", &[Hand::Key(0x0D)], 2500),
                ("out again", &[Hand::Click(None)], 900),
                ("Home, and Enter: as Windows", &[Hand::Key(0x24), Hand::Key(0x0D)], 2500),
                ("the end", &[], 0),
            ];
            std::thread::sleep(std::time::Duration::from_millis(2500));
            for (what, hands, wait) in steps {
                eprintln!("step {:.1} s: {what}", started.elapsed().as_secs_f32());
                HANDS.lock().unwrap_or_else(|held| held.into_inner()).extend(hands);
                crate::post(crate::WM_PLAY_LANGUAGES);
                std::thread::sleep(std::time::Duration::from_millis(wait));
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn letters(painter: &Painter) -> [Text; 7] {
        [(19.0, 600), (13.0, 600), (13.0, 400), (GLYPH, 400), (12.0, 600), (13.0, 600), (13.0, 400)].map(|(size, weight)| Text::new(painter, size, weight, WHITE).unwrap())
    }

    /// So many languages as there may be one day, each with a name of its own.
    fn many(n: usize) -> Vec<Choice> {
        let names = ["Català", "Deutsch", "English", "Español", "Français", "Italiano", "Nederlands", "Polski", "Türkçe", "Українська"];
        (0..n).map(|n| Choice { language: if n == 0 { Language::Auto } else { Language::En }, own: names[n % names.len()], name: "Its name in ours" }).collect()
    }

    fn with(all: Vec<Choice>, chosen: Language, check: impl FnOnce(&mut List) -> Result<()>) -> Result<()> {
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        let window = Window::new(&engine, Some(heard), "", RECT { left: 0, top: 0, right: 1000, bottom: 800 }, PANE)?;
        let by = Shape { x: 700.0, y: 170.0, w: 130.0, h: 32.0, r: 16.0 };
        check(&mut List::new(&painter, &window, &letters(&painter), (SIZE, 1.0), all, chosen, by)?)
    }

    #[test]
    fn windows_own_is_first_and_the_rest_go_by_their_names() {
        crate::lang::choose(Language::En);
        let names: Vec<_> = all().iter().map(|c| c.own).collect();
        assert_eq!(names[..5], ["Automatic", "Català", "Deutsch", "English", "Español"]);
        assert_eq!(names.len(), Language::ALL.len() + 1);
    }

    /// In each language. (The page's own rows, with the button, are in `no_text_is_cut`.)
    #[test]
    fn every_name_has_its_room() -> Result<()> {
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        let texts = letters(&painter);
        for (spoken, ..) in crate::lang::measured() {
            crate::lang::choose(spoken);
            let mut plan = Plan::new(&texts, 1.0);
            plan.languages(&all(), spoken, WIDE - 2.0 * PAD)?;
            assert_eq!((plan.flags.len(), plan.moving.len()), (Language::ALL.len() + 1, 1));
            for (pen, what, _, _, room) in &plan.words {
                assert!(crate::lang::fits(what, plan.wide(*pen, what)?, *room), "{what}");
            }
        }
        Ok(())
    }

    #[test]
    fn a_short_list_is_whole_and_starts_on_the_one_chosen() -> Result<()> {
        let few = all().into_iter().filter(|c| [Language::Auto, Language::En, Language::Es].contains(&c.language)).collect();
        with(few, Language::Es, |list| {
            assert_eq!((list.most, list.bar().h, list.all[list.on].language), (0.0, 0.0, Language::Es));
            assert!(list.at.y >= 202.0 && list.at.y + list.at.h <= SIZE.1 && list.at.x + list.at.w <= SIZE.0);
            // (Up from the first is the last, and down from there the first.)
            list.go(0)?;
            assert_eq!(list.step(0x26), Some(list.all.len() - 1));
            list.go(list.all.len() - 1)?;
            assert_eq!(list.step(0x28), Some(0));
            Ok(())
        })
    }

    #[test]
    fn a_long_list_rolls_to_where_the_light_goes() -> Result<()> {
        with(many(30), Language::Auto, |list| {
            assert!(list.most > 0.0 && list.at.y + list.at.h <= SIZE.1);
            let (x, y) = (list.at.x + 100.0, list.at.y + PAD);
            assert_eq!([y + 5.0, y + 3.0 * HIGH + 5.0, y - 3.0, list.at.y + list.at.h - 2.0].map(|y| list.row_at(x, y)), [Some(0), Some(3), None, None]);
            for key in [0x23, 0x24, 0x22, 0x22, 0x28, 0x21, 0x26] {
                let to = list.step(key).unwrap();
                list.go(to)?;
                let (at, down) = (list.place_of(to), list.roll.to());
                assert!(list.on == to && at.y >= down && at.y + at.h <= down + list.at.h - 2.0 * PAD, "{key:x}");
                let bar = list.bar();
                assert!(bar.y >= PAD && bar.y + bar.h <= list.at.h - PAD);
            }
            // Rolled past its end it stays there, and what is under the pointer is another.
            list.roll(1e6)?;
            assert_eq!((list.roll.to(), list.row_at(x, list.at.y + list.at.h - PAD - 5.0)), (list.most, Some(29)));
            Ok(())
        })
    }

    #[test]
    fn a_letter_goes_to_the_next_name_with_it() -> Result<()> {
        with(many(20), Language::Auto, |list| {
            let mut typed = |c: char| -> Result<Option<usize>> {
                let n = list.typed(c as u16);
                n.map_or(Ok(()), |n| list.go(n))?;
                Ok(n)
            };
            assert_eq!([typed('e')?, typed('E')?, typed('e')?, typed('у')?, typed('d')?, typed('x')?, typed(' ')?, typed('\r')?], [Some(2), Some(3), Some(12), Some(19), Some(1), None, None, None]);
            Ok(())
        })
    }
}
