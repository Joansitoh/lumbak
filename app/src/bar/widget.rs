//! What the widgets of the bar share: a pill that tells some values, each with its mark and a number in a room of
//! its own (and, if asked, a ring that fills); the panel it grows into, lines one under another, in pages when the
//! screen is too low for them; and how all of it comes and goes. The marks are painted once: a new number moves figures already painted (`Digits`), and the ring is the
//! compositor's. What each widget says, and what of its panel is only its own, is in its file (`load`, `plans`, `devices`).
pub(in crate::bar) use value::{Been, Charge, Mark, Of, Says, Value, count};
use value::{Item, digits};
pub use value::go;
pub(in crate::bar) use lines::{Board, Button, Has, Lines, Row, button_of};
use lines::seen;
use super::*;
use lumbak_compose::{Level, Piece, Pin, Ring, Stand, Swing, fill_but, line};
use lumbak_core::ai::Ai;
use lumbak_core::devices::Kind;
use lumbak_core::load::RATES;
use lumbak_core::settings::{ValueLook, Widget};
use std::borrow::Cow;

mod value;
mod lines;
pub mod devices;
pub mod load;
pub mod plans;
pub(super) mod notes;
mod standing;
pub mod talk;
pub mod lumbi;

/// The ring and how thick its line is, from it to the mark, and from the mark to the number.
const RING: f32 = 15.0;
const THICK: f32 = 2.5;
const BESIDE: f32 = 7.0;
const AFTER: f32 = 5.0;
/// A logo; and with a ring, the logo in the middle of it.
const LOGO: f32 = 15.0;
const RINGED: (f32, f32) = (23.0, 12.0);
/// What the network moves, two lines in the height of one: their letters, from one line to the other, how far the upper one
/// is to the right, and from a number to its arrow.
const SMALL: f32 = 10.5;
const LINE: f32 = 13.0;
const ASIDE: f32 = 12.0;
const BY: f32 = 3.0;
/// The small line of how a value has been, after its number: how wide, as high as the figures or as the two small lines,
/// how thick, and from the number to it.
const SPARK: (f32, f32, f32) = (28.0, 13.0, 26.0);
const FINE: f32 = 1.25;
const TO: f32 = 7.0;
/// Between two values: more with rings or charts, or one would seem the end of the value before.
const BETWEEN: [f32; 3] = [12.0, 18.0, 18.0];
/// What of a ring isn't filled.
pub(super) const REST: Color = Color { A: 46, ..WHITE };

/// The panel: its head, a value's line and the most there is between two; and in a line, where its bar starts.
pub(super) const WIDE: f32 = 340.0;
pub(super) const EDGE: f32 = 18.0;
pub(super) const HEAD: f32 = 34.0;
pub(super) const ROW: f32 = 60.0;
pub(super) const BREAK: f32 = 18.0;
pub(super) const CHART: f32 = 104.0;
/// And at least, where the screen is too low for all of them.
// ponytail: past that the load's panel runs off the screen: from the eleventh row at 1080 px and 150 %. Pages, as the AI's
// has, if it shows.
const CLOSE: f32 = 2.0;
/// A bar, from it to its words, and what of it isn't filled.
const FULL: f32 = 6.0;
const UNDER: f32 = 8.0;
/// The mark across it: how wide, how far out of the bar, and how far the bar is from it.
const MARK: (f32, f32, f32) = (2.0, 3.0, 2.0);
/// The mark, when what the bar says will end too soon.
pub(super) const AMBER: Color = Color { A: 255, R: 255, G: 190, B: 70 };
/// A battery that is running out.
pub(super) const LOW: Color = menu::ENDS;
/// The head's button, as the quick settings' (a glyph in a box): how big, and from the panel's top right corner.
const BUTTON: (f32, f32) = (34.0, 32.0);
const CORNER: f32 = 11.0;
pub(super) const FAINT: Color = Color { A: 28, ..WHITE };
/// How much is seen of a number that isn't of now.
const OLD: f32 = 0.45;

/// A widget on this bar.
pub(super) struct Shown {
    pub glass: Glass,
    items: Vec<Item>,
    /// From one to the next.
    between: f32,
    /// The pill has something to tell; else it waits out of sight.
    shows: bool,
    /// How wide what it tells is, whole and the short way, if it isn't in `items` (`talk`).
    own: Option<(f32, f32)>,
    pub stand: Stand,
    /// The panel's, while it is open.
    rows: Vec<Row>,
    pub size: (f32, f32),
}

impl Shown {
    pub fn new(painter: &Painter, scale: f32, glass: Glass) -> Result<Self> {
        Ok(Shown { glass, items: Vec::new(), between: 0.0, shows: false, own: None, stand: Stand::new(painter, (WIDE * scale).round())?, rows: Vec::new(), size: (1.0, 1.0) })
    }
}

impl Shown {
    fn wide(&self, narrow: bool) -> f32 {
        self.items.iter().map(|item| item.width(narrow) + self.between).sum::<f32>() - self.between
    }

    /// For tests: of each line of the panel, whether it says how hot it is, and that it is too much.
    #[cfg(test)]
    pub fn hot(&self) -> Vec<Option<bool>> {
        self.rows.iter().map(|row| row.heat.as_ref().map(|heat| heat.2)).collect()
    }

    /// How wide the first of what the pill says is.
    pub fn first(&self) -> Option<f32> {
        self.items.first().map(|item| item.wide)
    }

    /// How wide what the pill says is, whole and told the short way: nothing, out of sight.
    pub fn widths(&self) -> (f32, f32) {
        if self.shows { self.own.unwrap_or_else(|| (self.wide(false), self.wide(true))) } else { (0.0, 0.0) }
    }
}

impl Bar {
    pub(super) fn grown(&self, widget: Widget) -> bool {
        self.framed.is_some() || self.open == Some(Panel::Widget(widget))
    }

    /// How big the pill is, or its panel. Of no width: out of sight.
    pub(super) fn widget_size(&self, widget: Widget) -> (f32, f32) {
        let shown = &self.widgets[widget as usize];
        match (shown.shows, self.grown(widget)) {
            _ if self.is_gone(widget.part()) => (0.0, self.px(self.high())),
            (false, _) => (0.0, self.px(self.high())),
            // (At a side the panel is out of the row: `beside_row`.)
            (_, true) if !self.stands() && !self.apart() => shown.size,
            _ => (self.widget_wide(widget) + 2.0 * self.ends(), self.px(self.high())),
        }
    }

    /// How wide what the pill says is: nothing, out of sight.
    pub(super) fn widget_wide(&self, widget: Widget) -> f32 {
        let (whole, narrow) = self.widgets[widget as usize].widths();
        let out = if widget == Widget::Talk { self.time_out().map_or(0.0, |(_, long)| long) } else { 0.0 };
        out + if self.fit.narrow[widget as usize] { narrow } else { whole }
    }

    /// That part of the bar is on it now: a widget may have nothing to tell.
    pub(super) fn has(&self, part: Part) -> bool {
        Widget::ALL.iter().all(|(widget, _)| widget.part() != part || self.widgets[*widget as usize].shows) && !(part == Part::Clock && self.joined()) && !self.is_gone(part)
    }

    /// The middle of the pill, or of where it was if it is open, in the screen's window.
    pub fn widget_foot(&self, widget: Widget) -> (f32, f32) {
        let at = self.in_row()[widget.part() as usize];
        let (from, long) = self.run(at);
        self.pair((from + long / 2.0, self.row_in(at) + self.px(self.high() / 2.0)))
    }

    /// The pill goes out of sight until it is given something to tell.
    fn idle(&mut self, widget: Widget) -> Result<()> {
        if !std::mem::take(&mut self.widgets[widget as usize].shows) {
            return Ok(());
        }
        if self.grown(widget) { self.open(None) } else { self.lay() }
    }

    /// The pill tells these, in this order; none, and it goes. Nothing is painted but the charts, if there are other
    /// steps in them: figures go to the ones to show.
    /// Other values than before, or told in another way, come in and leave while the pill takes its width.
    pub(super) fn tell_pill(&mut self, widget: Widget, painter: &Painter, look: ValueLook, values: Vec<Value>) -> Result<()> {
        if values.is_empty() {
            return self.idle(widget);
        }
        let shown = &mut self.widgets[widget as usize];
        let first = !std::mem::replace(&mut shown.shows, true);
        if first || shown.items.len() != values.len() || !shown.items.iter().zip(&values).all(|(item, value)| item.is(value, look)) {
            self.line_up(widget, painter, &values, look, first)?;
        }
        // (Nobody sees a bar that is out of the way: its charts wait for the next step after it is back.)
        let (sees, scale, tint) = (!self.out(), self.screen.scale, self.accent(true));
        for (item, value) in self.widgets[widget as usize].items.iter_mut().zip(values) {
            item.tell(&value.says)?;
            if sees {
                item.draw(value.chart, scale, tint)?;
            }
            if std::mem::replace(&mut item.old, value.old) != value.old {
                item.name.fade(seen(value.old))?;
            }
        }
        Ok(())
    }

    /// `first`: it was out of sight, and nothing is seen to move in it.
    fn line_up(&mut self, widget: Widget, painter: &Painter, values: &[Value], look: ValueLook, first: bool) -> Result<()> {
        let (was, between) = (self.widget_wide(widget), self.px((if self.stands() { standing::BETWEEN } else { BETWEEN })[look as usize]));
        let mut old = std::mem::take(&mut self.widgets[widget as usize].items);
        let (mut items, mut come_in) = (Vec::new(), Vec::new());
        for value in values {
            let (item, new) = match old.iter().position(|i| i.is(value, look)) {
                Some(i) => (old.swap_remove(i), false),
                None => (self.item(widget, painter, value, look)?, true),
            };
            come_in.push(new);
            items.push(item);
        }
        let shown = &mut self.widgets[widget as usize];
        (shown.items, shown.between) = (items, between);
        // (Which may be told the short way from now on, for the row to fit.)
        self.lay()?;
        self.spread(widget, |n| first || come_in[n])?;
        let (shown, grows, way) = (&self.widgets[widget as usize], self.widget_wide(widget) > was, self.px(6.0));
        for (item, _) in shown.items.iter().zip(come_in).filter(|(_, new)| *new && !first) {
            // (Where the pill grows, once there is room.)
            come(&item.name, item.old, if grows { 110 } else { 40 }, way)?;
        }
        for item in old {
            item.name.exit(0.0, way)?;
            self.bin(item);
        }
        Ok(())
    }

    /// The values go to their places on the pill, as wide as each is told now; those that `are_there` are put.
    pub(super) fn spread(&self, widget: Widget, are_there: impl Fn(usize) -> bool) -> Result<()> {
        let (shown, narrow) = (&self.widgets[widget as usize], self.fit.narrow[widget as usize]);
        // (In the hand, off the row, it has room for the first alone: the others are past its end.)
        let alone = shown.items.first().filter(|_| self.is_free(widget.part())).map(|first| first.wide);
        let (swing, mut x) = (shown.glass.swing(), -alone.unwrap_or(shown.wide(narrow)) / 2.0);
        for (n, item) in shown.items.iter().enumerate() {
            if are_there(n) { item.pin.put(x)? } else { item.pin.go(x, swing)? }
            x += item.width(narrow) + shown.between + alone.map_or(0.0, |_| self.ends());
        }
        Ok(())
    }

    /// The pill, which is on its way to that width, tells its values the short way or whole, as `fit` says now.
    pub(super) fn narrow(&mut self, widget: Widget) -> Result<()> {
        match widget {
            Widget::Talk => return self.fold_talk(),
            Widget::Notes => return self.fold_notes(),
            _ => {}
        }
        self.widgets[widget as usize].items.iter().try_for_each(|item| item.fold(self.fit.narrow[widget as usize]))?;
        self.spread(widget, |_| false)
    }

    // ---- The panel

    /// The pills grow into their panels (told before: `end_lines`), or go back.
    pub(super) fn turn_widgets(&mut self, to: Option<Panel>) -> Result<()> {
        let apart = self.apart();
        for (widget, _) in Widget::ALL {
            let is = to == Some(Panel::Widget(widget));
            if self.grown(widget) == is {
                continue;
            }
            match widget {
                Widget::Notes if !apart => self.turn_notes(is)?,
                _ => {}
            }
            let stand = self.stand_of(widget).visual().clone();
            let shown = &mut self.widgets[widget as usize];
            let turn = |visual| if is { leave(visual) } else { arrive(visual) };
            // (On one bar the panel is another glass: the pill goes on telling.)
            if !apart {
                shown.items.iter().try_for_each(|item| turn(item.pin.visual()))?;
            }
            if is {
                arrive(&stand)?;
                continue;
            }
            leave(&stand)?;
            // Nobody sees it any more: once faded it goes.
            let rows = std::mem::take(&mut shown.rows);
            rows.iter().try_for_each(|row| row.piece.surface.leave())?;
            self.bin(rows);
            // (The panel that opens in its place has its own by now.)
            if self.button.as_ref().is_some_and(|button| button.of == widget) {
                self.button_away()?;
            }
        }
        Ok(())
    }

    /// What its panel stands on.
    pub(super) fn stand_of(&self, widget: Widget) -> &Stand {
        if widget == Widget::Notes { &self.news.pieces.stand } else { &self.widgets[widget as usize].stand }
    }

    /// What the panel's last line has.
    pub(super) fn foot_of(&mut self, widget: Widget) -> Option<&mut Has> {
        if self.widget_viewed() == Some(widget) {
            return self.lines_foot();
        }
        self.widgets[widget as usize].rows.last_mut().map(|row| &mut row.has)
    }

    /// How wide a line is.
    pub(super) fn inner(&self) -> f32 {
        self.framed.unwrap_or(self.px(WIDE) - 2.0 * self.px(EDGE))
    }

    /// Where what is said at the end of a panel's head ends: before its button.
    pub(super) fn head_end(&self) -> f32 {
        // (A block's has none.)
        if let Some(wide) = self.framed {
            return wide;
        }
        self.px(WIDE - CORNER) - self.px(BUTTON.0) - self.px(4.0) - self.px(EDGE)
    }

    /// The panel, so high, has its button in its head.
    pub(super) fn set_button(&mut self, painter: &Painter, of: Widget, high: f32) -> Result<()> {
        if self.framed.is_some() {
            return Ok(());
        }
        let made = self.button.as_ref().is_none_or(|button| button.of != of);
        if made {
            self.button_away()?;
            let (w, h) = (self.px(BUTTON.0), self.px(BUTTON.1));
            let piece = self.widgets[of as usize].stand.piece(w as u32, h as u32)?;
            let sign = Surface::new(painter, w as u32, h as u32)?;
            sign.paint(|dc| home::sign(dc, &self.glyph, self.screen.scale, 0.0, 0.0, button_of(of).1).map(drop))?;
            let light = Plate::new(painter, Shape { x: 0.0, y: 0.0, w, h, r: self.round(BUTTON.1 / 2.0) }, Color { A: 22, ..WHITE })?.hidden()?;
            let inside = piece.surface.visual().Children()?;
            inside.InsertAtTop(sign.visual())?;
            inside.InsertAtTop(light.visual())?;
            self.button = Some(Button { of, piece, sign, light, lit: false, spins: false });
        }
        let at = (self.px(WIDE - CORNER) - self.px(BUTTON.0), high - self.px(CORNER));
        match &self.button {
            // (A new one is there at once: it has no place to come from.)
            Some(button) => self.set_piece(of, &button.piece, at, made),
            None => Ok(()),
        }
    }

    /// The button of the panel that is open: whose it is, and where, in the screen's window.
    pub fn head_button(&self) -> Option<(Widget, Shape)> {
        let widget = Widget::OFFERED.into_iter().chain([Widget::Lumbi]).find(|widget| self.grown(*widget))?;
        let (at, w, h) = (self.panel_at(Panel::Widget(widget)), self.px(BUTTON.0), self.px(BUTTON.1));
        Some((widget, Shape { x: at.x + at.w - self.px(CORNER) - w, y: at.y + self.px(CORNER), w, h, r: h / 2.0 }))
    }

    /// The pointer is on it, or not: the light over it.
    pub(super) fn point_button(&mut self, on: Option<Hit>) -> Result<()> {
        let Some(button) = &mut self.button else { return Ok(()) };
        let on = on == Some(button_of(button.of).0);
        if std::mem::replace(&mut button.lit, on) == on { Ok(()) } else { button.light.fade(if on { 1.0 } else { 0.0 }) }
    }

    /// What it asks for is being done, and its sign turns; or not any more.
    pub fn spin_button(&mut self, of: Widget, on: bool) -> Result<()> {
        self.spin_head(of, on)?;
        match &mut self.button {
            Some(button) if button.of == of && button.spins != on => {
                button.spins = on;
                button.sign.spin(on)
            }
            _ => Ok(()),
        }
    }

    /// It was clicked, and there is nothing to do: one turn says that it was heard.
    pub fn nod_button(&self) -> Result<()> {
        self.nod_head()?;
        self.button.as_ref().filter(|button| !button.spins).map_or(Ok(()), |button| button.sign.round())
    }

    /// The panel goes: its button with it, and the button's name, which has nothing under it now.
    fn button_away(&mut self) -> Result<()> {
        let Some(button) = self.button.take() else { return Ok(()) };
        button.piece.surface.leave()?;
        if let Some(name) = self.peek.take_if(|p| p.on == button_of(button.of).0) {
            name.glass.fade(0.0)?;
            self.bin(name);
        }
        self.bin(button);
        Ok(())
    }

    /// A piece of the panel goes there with the glass, or is there at once.
    pub(super) fn set_piece(&self, widget: Widget, piece: &Piece, (x, up): (f32, f32), new: bool) -> Result<()> {
        match self.framed {
            _ if new || !self.grown(widget) => piece.put(x, up),
            Some(_) => piece.go(x, up, Swing::alone()),
            None => piece.go(x, up, self.glass_of(Panel::Widget(widget)).swing()),
        }
    }
}

/// It comes in `wait` ms from now, travelling the last `way` px; an old one only appears, as far as it is seen.
fn come(what: &Surface, old: bool, wait: u32, way: f32) -> Result<()> {
    if !old {
        return what.enter_after(wait, 0.0, way);
    }
    what.visual().SetOpacity(0.0)?;
    what.fade_after(wait, OLD)
}

#[cfg(test)]
mod switching {
    use super::*;

    /// From one panel to another each has its own button, in its place, from the start; and shut, none.
    #[test]
    fn each_panel_has_its_own_button() -> Result<()> {
        let widgets = vec![Widget::Load, Widget::Devices, Widget::Ai];
        for look in [lumbak_core::settings::Look::Islands, lumbak_core::settings::Look::Base] {
            let mut t = seen::Seen::with(lumbak_core::settings::Settings { look, widgets: widgets.clone(), ..Default::default() }, 1.0)?;
            let history = crate::feeds::load::Loads::made_up(|_| {}).history;
            for widget in [Widget::Load, Widget::Devices, Widget::Load, Widget::Devices, Widget::Devices] {
                if widget == Widget::Load { t.bar.history(&t.painter, &history)? } else { t.bar.batteries(&t.painter, &[])? }
                t.bar.open(Some(Panel::Widget(widget)))?;
                assert!(t.bar.button.as_ref().is_some_and(|button| button.of == widget), "{widget:?}");
                seen::looked_at(&t, &format!("switch-{look:?}-{widget:?}"))?;
            }
            t.bar.open(None)?;
            assert!(t.bar.button.is_none());
        }
        Ok(())
    }
}
