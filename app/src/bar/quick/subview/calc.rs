//! The calculator: what is asked, big, at the right; under it what that comes to, as it is typed; and its keys. What the keys
//! make of it is `lumbak_core::calc`'s.
//!
//! What is typed is one piece, written from its left: a figure more is painted at its end, and all of it goes to the left on a spring.
//! With =, the answer grows into its place out of its own, and what was asked goes up over it. The keys are painted once.
use super::*;
use crate::pad;
use lumbak_core::accent::{DARK, contrast};
use lumbak_core::calc::{Key as Press, Way, Wrong};

/// From the top: what was asked, the foot of what is typed, what it comes to, and the keys; and how high each of these is.
const TYPED: f32 = 70.0;
const COMES: f32 = 74.0;
const KEYS: f32 = 114.0;
const KEY: f32 = 48.0;
const COLUMNS: usize = 4;
/// What is typed is written in the first of these it fits in.
const SIZES: [f32; 3] = [34.0, 25.0, 18.0];
const LITTLE: f32 = 17.0;
/// How long it says that it was copied.
const COPIED: u32 = 1500;
/// A sign of the accent has to stand out this much on the dark; else it is white.
const STANDS: f32 = 3.0;

const BOARD: [[(Press, &str); COLUMNS]; 5] = [
    [(Press::Clear, "C"), (Press::Open, "("), (Press::Close, ")"), (Press::Over, "÷")],
    [(Press::Figure(7), "7"), (Press::Figure(8), "8"), (Press::Figure(9), "9"), (Press::Times, "×")],
    [(Press::Figure(4), "4"), (Press::Figure(5), "5"), (Press::Figure(6), "6"), (Press::Take, "−")],
    [(Press::Figure(1), "1"), (Press::Figure(2), "2"), (Press::Figure(3), "3"), (Press::Add, "+")],
    [(Press::Figure(0), "0"), (Press::Point, "."), (Press::Percent, "%"), (Press::Equals, "=")],
];

/// Something written, which ends at the right.
struct Said {
    piece: Piece,
    says: String,
    size: (f32, f32),
    /// Which of the sizes it is in.
    step: usize,
}

pub(super) struct Board {
    pub stand: Stand,
    scale: f32,
    /// Where all of it ends, and how wide it is.
    right: f32,
    inner: f32,
    way: Way,
    big: [Text; SIZES.len()],
    little: Text,
    keys: Text,
    mark: Option<Piece>,
    /// The keys, with the accent they were painted with.
    board: Option<(Piece, Plate, Surface, Color)>,
    typed: Option<Said>,
    comes: Option<Said>,
    asked: Option<Said>,
}

impl Board {
    pub fn new(painter: &Painter, wide: f32, scale: f32) -> Result<Self> {
        let px = |v: f32| (v * scale).round();
        let [a, b, c] = SIZES.map(|size| Text::new(painter, px(size), 600, WHITE));
        Ok(Board {
            stand: Stand::new(painter, wide)?,
            scale,
            right: wide - px(EDGE),
            inner: wide - 2.0 * px(EDGE),
            way: crate::lang::numbers(),
            big: [a?, b?, c?],
            little: Text::new(painter, px(LITTLE), 400, PALE)?,
            keys: Text::new(painter, px(17.0), 600, WHITE)?,
            mark: None,
            board: None,
            typed: None,
            comes: None,
            asked: None,
        })
    }

    fn px(&self, v: f32) -> f32 {
        (v * self.scale).round()
    }

    /// Where a key is.
    fn key(&self, row: usize, column: usize, soft: f32) -> Shape {
        let (gap, high) = (self.px(GAP), self.px(KEY));
        // (What doesn't divide in whole px is spread among them.)
        let from = |n: usize| ((self.inner + gap) * n as f32 / COLUMNS as f32).round();
        Shape { x: from(column), y: (high + gap) * row as f32, w: from(column + 1) - from(column) - gap, h: high, r: self.px(16.0) * soft }
    }

    /// Something new in the little size, in `room` px at most.
    fn small(&self, says: String, room: f32) -> Result<Said> {
        let (w, h) = self.little.measure(&says)?;
        let w = w.min(room);
        let piece = self.stand.piece(w as u32, h as u32)?;
        piece.surface.paint(|dc| self.little.draw(dc, &says, 0.0, 0.0, w))?;
        Ok(Said { piece, says, size: (w, h), step: 0 })
    }

    /// What is typed, as it goes on its piece: the size it fits in, and what of it does. (Of one too long for all, its end.)
    fn fits(&self, says: &str) -> Result<(usize, String, (f32, f32))> {
        for (step, text) in self.big.iter().enumerate() {
            let size = text.measure(says)?;
            if size.0 <= self.inner {
                return Ok((step, says.into(), size));
            }
        }
        let (step, text) = (SIZES.len() - 1, &self.big[SIZES.len() - 1]);
        let mut from = says.char_indices().map(|(at, _)| at).skip(1);
        loop {
            let end = format!("…{}", from.next().map_or("", |at| &says[at..]));
            let size = text.measure(&end)?;
            if size.0 <= self.inner || end.len() <= "…".len() {
                return Ok((step, end, size));
            }
        }
    }

    /// Where the top left corner of something so big goes that ends at the right with its foot there; as a piece has it.
    fn corner(&self, foot: f32, size: (f32, f32)) -> (f32, f32) {
        (self.right - size.0, size.1 - self.px(foot))
    }

    /// Something said takes the place of what was: from `out` of it, on the same way, if it is what that says.
    fn takes(&self, new: &Said, to: (f32, f32), out: Option<&Said>, seen: bool) -> Result<()> {
        let Some(out) = out.filter(|_| seen) else {
            new.piece.put(to.0, to.1)?;
            return if seen { new.piece.surface.enter(0.0, 0.0) } else { Ok(()) };
        };
        let (more, swing) = (out.size.1 / new.size.1, Swing::alone());
        new.piece.put(out.piece.goes_across(), out.piece.goes_up())?;
        new.piece.size(more, 1.0, swing)?;
        new.piece.go(to.0, to.1, swing)?;
        new.piece.surface.enter(0.0, 0.0)?;
        // (What it comes out of goes along, as it fades.)
        out.piece.size(1.0, 1.0 / more, swing)?;
        out.piece.go(to.0, to.1, swing)?;
        out.piece.surface.leave()
    }

    /// What is typed is now that: the same with more or less at its end, or another. (`answers`: it is what said it, on its way up.)
    fn types(&mut self, says: String, same: bool, answers: bool, was_comes: Option<String>, shows: bool, gone: &mut Vec<Said>) -> Result<()> {
        let px = |v: f32| (v * self.scale).round();
        let (step, written, size) = self.fits(&says)?;
        let to = self.corner(TYPED, size);
        match &mut self.typed {
            Some(typed) if same => {
                let more = typed.size.1 / size.1;
                // (So long, it is made bigger only now and then.)
                let long = ((size.0 / px(160.0)).ceil() * px(160.0)) as u32;
                typed.piece.surface.resize(long, size.1 as u32)?;
                typed.piece.surface.paint(|dc| self.big[step].draw(dc, &written, 0.0, 0.0, f32::MAX))?;
                if typed.step != step {
                    typed.piece.size(more, 1.0, Swing::alone())?;
                }
                typed.piece.go(to.0, to.1, Swing::alone())?;
                (typed.says, typed.size, typed.step) = (says, size, step);
            }
            old => {
                let old = old.take();
                let piece = self.stand.piece(size.0 as u32, size.1 as u32)?;
                piece.surface.paint(|dc| self.big[step].draw(dc, &written, 0.0, 0.0, f32::MAX))?;
                let new = Said { piece, says, size, step };
                // (An answer comes out of what said it.)
                let out = self.comes.as_ref().filter(|_| answers && was_comes.as_ref() == Some(&new.says));
                self.takes(&new, to, out, shows)?;
                if let Some(old) = old {
                    if !answers {
                        old.piece.surface.leave()?;
                    }
                    gone.push(old);
                }
                if out.is_some() {
                    gone.extend(self.comes.take());
                }
                self.typed = Some(new);
            }
        }
        Ok(())
    }
}

/// Whether one is the other with something more, or less, at its end: then it is the same being typed.
fn goes_on(was: &str, now: &str, way: &Way) -> bool {
    let bare = |text: &str| if way.apart.is_empty() { text.to_string() } else { text.replace(&way.apart, "") };
    let (was, now) = (bare(was), bare(now));
    let same = was.chars().zip(now.chars()).take_while(|(a, b)| a == b).count();
    same > 0 && same + 3 >= was.chars().count().min(now.chars().count())
}

impl Bar {
    /// The keys: painted once, but for another accent.
    fn calc_keys(&self, painter: &Painter, board: &mut Board, way: &Way) -> Result<()> {
        let (px, soft, edge) = (|v: f32| self.px(v), self.soft(), self.px(EDGE));
        let accent = self.accent(false);
        let ink = accent::ink(accent, accent::WORDS);
        let equals = board.key(BOARD.len() - 1, COLUMNS - 1, soft);
        if board.board.is_none() {
            let long = (px(KEY) + px(GAP)) * BOARD.len() as f32 - px(GAP);
            let piece = board.stand.piece(board.inner as u32, long as u32)?;
            piece.put(edge, -px(KEYS))?;
            let (lit, over) = (Plate::new(painter, equals, self.lit(false))?, Surface::new(painter, board.inner as u32, long as u32)?);
            let inside = piece.surface.visual().Children()?;
            inside.InsertAtTop(lit.visual())?;
            inside.InsertAtTop(over.visual())?;
            piece.surface.paint(|dc| {
                for (row, keys) in BOARD.iter().enumerate() {
                    // (What isn't written in a calculation has no box.)
                    let boxed = keys.iter().enumerate().filter(|(_, (key, _))| !matches!(key, Press::Clear | Press::Open | Press::Close | Press::Equals));
                    boxed.into_iter().try_for_each(|(column, _)| fill(dc, board.key(row, column, soft), self.raised()))?;
                }
                Ok(())
            })?;
            board.board = Some((piece, lit, over, Color::default()));
        }
        if board.board.as_ref().is_some_and(|b| b.3 != accent) {
            let stands = contrast([accent.R, accent.G, accent.B], DARK) >= STANDS;
            let signs = board.keys.tinted(if stands { accent } else { WHITE });
            let (quiet, equal) = (board.keys.tinted(PALE), board.keys.tinted(ink));
            if let Some((_, _, over, _)) = &board.board {
                over.paint(|dc| {
                    for (row, keys) in BOARD.iter().enumerate() {
                        for (column, (key, says)) in keys.iter().enumerate() {
                            let (at, says) = (board.key(row, column, soft), if *key == Press::Point { &*way.point } else { says });
                            let pen = match key {
                                Press::Clear | Press::Open | Press::Close => &quiet,
                                Press::Equals => &equal,
                                Press::Over | Press::Times | Press::Take | Press::Add => &signs,
                                _ => &board.keys,
                            };
                            let (w, h) = pen.measure(says)?;
                            pen.draw(dc, says, at.x + ((at.w - w) / 2.0).round(), at.y + ((at.h - h) / 2.0).round(), f32::MAX)?;
                        }
                    }
                    Ok(())
                })?;
            }
            board.board.iter_mut().for_each(|b| b.3 = accent);
        }
        Ok(())
    }

    /// The calculator says how it is, if that is what is open.
    pub(super) fn tell_calc(&mut self, painter: &Painter, body: &mut Body) -> Result<()> {
        let Content::Calc(board) = &mut body.content else { return Ok(()) };
        let (soft, shows) = (self.soft(), self.open == Some(Panel::Quick));
        let px = |v: f32| self.px(v);
        let (edge, way) = (px(EDGE), board.way.clone());
        let mut gone: Vec<Said> = Vec::new();

        let equals = board.key(BOARD.len() - 1, COLUMNS - 1, soft);
        self.calc_keys(painter, board, &way)?;

        // What was asked, over its answer; the answer; and what is typed comes to.
        let calc = &self.quick.calc;
        let (says, asked) = (calc.says(&way), calc.asked(&way));
        let says = if says.is_empty() { "0".to_string() } else { says };
        let comes = calc.told(&way).map(|told| match told {
            Ok(text) => text,
            Err(Wrong::ByZero) => crate::say("Can't divide by zero", "No se puede dividir entre cero").into(),
            Err(_) => crate::say("Too big", "Demasiado grande").into(),
        });
        let answers = asked.is_some() && board.asked.is_none();
        let (was_typed, was_comes) = (board.typed.as_ref().map(|t| t.says.clone()), board.comes.as_ref().map(|c| c.says.clone()));
        if board.asked.as_ref().map(|a| &a.says) != asked.as_ref() {
            if let Some(old) = board.asked.take() {
                old.piece.surface.exit(0.0, -px(6.0))?;
                gone.push(old);
            }
            if let Some(asked) = asked {
                let new = board.small(asked, board.inner)?;
                let to = (board.right - new.size.0, 0.0);
                board.takes(&new, to, board.typed.as_ref().filter(|_| answers), shows)?;
                board.asked = Some(new);
            }
        }
        if was_typed.as_ref() != Some(&says) {
            let same = !answers && was_typed.as_ref().is_some_and(|was| goes_on(was, &says, &way));
            board.types(says, same, answers, was_comes, shows, &mut gone)?;
        }
        if board.comes.as_ref().map(|c| &c.says) != comes.as_ref() {
            if let Some(old) = board.comes.take() {
                old.piece.surface.leave()?;
                gone.push(old);
            }
            if let Some(comes) = comes {
                let new = board.small(comes, board.inner - px(34.0))?;
                let to = (board.right - new.size.0, -px(COMES) - ((px(32.0) - new.size.1) / 2.0).round());
                board.takes(&new, to, None, shows)?;
                board.comes = Some(new);
            }
        }

        let place = |at: Shape| Shape { x: at.x + edge, y: at.y + px(KEYS), ..at };
        body.long = place(equals).y + equals.h;
        let back = Shape { x: edge - px(8.0), y: px(COMES), w: px(34.0), h: px(32.0), r: px(16.0) * soft };
        if body.spots.is_empty() {
            let mark = board.stand.piece(back.w as u32, back.h as u32)?;
            mark.surface.paint(|dc| sign(dc, &self.glyph.tinted(PALE), self.screen.scale, 0.0, 0.0, "\u{E94F}").map(drop))?;
            mark.put(back.x, -back.y)?;
            board.mark = Some(mark);
        }
        body.spots = BOARD.iter().enumerate().flat_map(|(row, keys)| keys.iter().enumerate().map(move |(column, (key, _))| (row, column, *key))).map(|(row, column, key)| (place(board.key(row, column, soft)), Spot::Calc(key))).collect();
        body.spots.push((back, Spot::Calc(Press::Back)));
        gone.into_iter().for_each(|old| self.bin(old));
        Ok(())
    }

    /// Whether the calculator has what is typed.
    pub fn calculating(&self) -> bool {
        self.viewing() && self.quick.view == Some(Tile::Calc)
    }

    /// A key of it is pressed.
    pub fn calc_press(&mut self, painter: &Painter, key: Press) -> Result<()> {
        if self.quick.calc.press(key) { self.calc_again(painter) } else { Ok(()) }
    }

    fn calc_again(&mut self, painter: &Painter) -> Result<()> {
        let Some(mut body) = self.quick.body.take() else { return Ok(()) };
        let told = self.themed(|bar| bar.tell_calc(painter, &mut body));
        self.quick.body = Some(body);
        told?;
        self.subview_again()
    }

    /// What `WM_CHAR` brings: a key of it, or Ctrl+C and Ctrl+V.
    pub fn calc_typed(&mut self, painter: &Painter, unit: u16) -> Result<()> {
        let way = || crate::lang::numbers();
        match unit {
            0x03 => self.quick.calc.copied(&way()).into_iter().for_each(pad::copy),
            0x16 => pad::paste(64, "1234.5"),
            // Ctrl+Backspace: all of it.
            0x7f => self.calc_press(painter, Press::Clear)?,
            _ => {
                if let Some(key) = char::from_u32(unit.into()).and_then(Press::typed) {
                    self.calc_press(painter, key)?;
                }
            }
        }
        Ok(())
    }

    /// What the clipboard had, or that it has now what was copied.
    pub fn calc_said(&mut self, painter: &Painter, said: &pad::Said) -> Result<()> {
        match said {
            pad::Said::Pasted(text) => {
                if self.quick.calc.paste(text, &crate::lang::numbers()) {
                    self.calc_again(painter)?;
                }
            }
            pad::Said::Copied => {
                let (word, x, y) = (crate::say("Copied", "Copiado"), self.px(EDGE) + self.px(30.0), self.px(COMES));
                let (w, h) = self.dim.measure(word)?;
                let Some(Body { content: Content::Calc(board), .. }) = &self.quick.body else { return Ok(()) };
                // (The piece comes, and the word on it goes a while later.)
                let (piece, says) = (board.stand.piece(1, 1)?, Surface::new(painter, w as u32, h as u32)?);
                says.paint(|dc| self.dim.draw(dc, word, 0.0, 0.0, f32::MAX))?;
                piece.surface.visual().Children()?.InsertAtTop(says.visual())?;
                piece.put(x, -y - ((self.px(32.0) - h) / 2.0).round())?;
                piece.surface.enter(0.0, 0.0)?;
                says.fade_after(COPIED, 0.0)?;
                self.welcome((piece, says), Duration::from_millis(u64::from(COPIED) + 400));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::tests::told;
    use super::super::tests::{chosen, open, tell};
    use super::*;
    use crate::bar::seen::{Seen, looked_at};
    use lumbak_core::settings::{Look, Settings};

    fn typed(bar: &mut Bar, painter: &Painter, keys: &str) -> Result<()> {
        keys.encode_utf16().try_for_each(|unit| bar.calc_typed(painter, unit))
    }

    fn says(bar: &Bar) -> [Option<String>; 3] {
        let Some(Body { content: Content::Calc(board), .. }) = &bar.quick.body else { panic!("no calculator") };
        [&board.asked, &board.typed, &board.comes].map(|said| said.as_ref().map(|s| s.says.clone()))
    }

    #[test]
    fn it_opens_and_says_what_is_typed() -> Result<()> {
        crate::lang::choose(lumbak_core::settings::Language::En);
        for look in [Look::Islands, Look::Base] {
            for (position, scale) in [(Edge::Bottom, 1.0), (Edge::Top, 1.25), (Edge::Left, 1.5), (Edge::Right, 1.0)] {
                let mut t = open(chosen(look, position), scale, (1300, 900))?;
                t.painter.recolour(crate::accent::follow(lumbak_core::accent::Accent::Own, true))?;
                t.bar.quick_view(Tile::Calc);
                tell(&mut t, 0)?;
                t.bar.quick_is_sound("the calculator");
                assert!(t.bar.calculating() && says(&t.bar)[1].as_deref() == Some("0"));
                let name = format!("calc-{look:?}-{position:?}-{}", scale * 100.0);
                // (Each picture takes a second: all of them only once.)
                let shot = |t: &Seen, what: &str| if (position, look) == (Edge::Bottom, Look::Islands) { looked_at(t, &format!("{name}-{what}")) } else { Ok(()) };
                shot(&t, "empty")?;
                typed(&mut t.bar, &t.painter, "249*15%")?;
                assert_eq!(says(&t.bar)[1].as_deref(), Some("249 × 15%"));
                tell(&mut t, 0)?;
                looked_at(&t, &format!("{name}-typed"))?;
                typed(&mut t.bar, &t.painter, "\r")?;
                assert!(says(&t.bar)[0].as_deref() == Some("249 × 15% =") && says(&t.bar)[2].is_none());
                looked_at(&t, &format!("{name}-equals"))?;
                typed(&mut t.bar, &t.painter, "\u{7f}5/0")?;
                assert_eq!(says(&t.bar)[2].as_deref(), Some("Can't divide by zero"));
                shot(&t, "zero")?;
                t.bar.calc_said(&t.painter, &pad::Said::Copied)?;
                typed(&mut t.bar, &t.painter, "\u{7f}123456*123456*123456-98765")?;
                shot(&t, "long")?;
                typed(&mut t.bar, &t.painter, &"+7".repeat(30))?;
                t.bar.quick_is_sound("a long one");
                shot(&t, "longest")?;
            }
        }
        Ok(())
    }

    /// Back and again, what was typed is there; and every key of it can be clicked.
    #[test]
    fn what_was_typed_stays() -> Result<()> {
        told(&Settings::default(), |bar, tell| {
            bar.quick_view(Tile::Calc);
            tell(bar)?;
            for (_, spot) in bar.quick.spots.clone().into_iter().filter(|(_, spot)| matches!(spot, Spot::Calc(Press::Figure(_)))) {
                let Spot::Calc(key) = spot else { continue };
                bar.quick.calc.press(key);
            }
            tell(bar)?;
            let was = says(bar);
            assert_eq!(was[1].as_deref().map(|t| t.chars().filter(char::is_ascii_digit).collect::<String>()).as_deref(), Some("7894561230"));
            bar.quick_back();
            tell(bar)?;
            assert!(!bar.calculating());
            bar.quick_view(Tile::Calc);
            tell(bar)?;
            assert_eq!(says(bar), was);
            Ok(())
        })
    }

    /// What it may have to say has its room, in each language.
    #[test]
    fn no_word_is_cut() -> Result<()> {
        for language in crate::lang::measured().into_iter().map(|l| l.0) {
            crate::lang::choose(language);
            let t = open(chosen(Look::Islands, Edge::Bottom), 1.0, (1000, 800))?;
            let board = Board::new(&t.painter, WIDE, 1.0)?;
            for word in [crate::say("Can't divide by zero", "No se puede dividir entre cero"), crate::say("Too big", "Demasiado grande")] {
                assert!(crate::lang::fits(word, board.little.measure(word)?.0, board.inner - 34.0), "{word}");
            }
        }
        crate::lang::choose(lumbak_core::settings::Language::En);
        Ok(())
    }
}
