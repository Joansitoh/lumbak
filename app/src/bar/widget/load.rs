//! How busy the PC is, as its widget tells it: on the pill some values, each with its number and, if asked, a ring that
//! fills (what the network moves has an arrow, and no ring: both ways together are one value, in two small lines) or a small chart of this last
//! minute (a drive, which is as full all of it, has none); and in the panel how each has been these last minutes,
//! which is the one thing painted again and again, while it is open.
use crate::bar::*;
use crate::bar::widget::{BREAK, Been, CHART, FAINT, HEAD, Has, Mark, Of, ROW, Row, Says, Value};
use lumbak_compose::{Level, line};
use lumbak_core::blocks::Kind;
use lumbak_core::load::{self as told, Heat, History, STEPS, Thing};
use lumbak_core::settings::{Load, ValueLook, Widget};
use std::borrow::Cow;

const LINE: f32 = 1.75;
/// Where a temperature starts, after the name of what says it.
const HEAT: f32 = 34.0;
/// The least a rate's line is drawn against, bytes per second: under it an idle network stays at the foot.
const IDLE: u32 = 100_000;
/// How many steps the pill's chart draws, the last ones: a minute, some px 1 wide each.
const MINUTE: usize = 30;

/// A value's name on the pill.
fn name(what: Thing) -> Cow<'static, str> {
    let name = match what.load {
        Load::Cpu => "CPU",
        Load::Ram => "RAM",
        Load::Gpu => "GPU",
        Load::Vram => "VRAM",
        Load::Disk => return what.drive.map_or(Cow::Borrowed(""), |letter| format!("{letter}:").into()),
        Load::Down => "↓",
        Load::Up => "↑",
    };
    name.into()
}

/// And in the panel, where there is room to say what the arrow is.
fn title(what: Thing) -> Cow<'static, str> {
    match what.load {
        Load::Down => crate::say("↓ Down", "↓ Bajada").into(),
        Load::Up => crate::say("↑ Up", "↑ Subida").into(),
        _ => name(what),
    }
}

fn said(what: Load, value: u32) -> String {
    if what.is_rate() { told::rate(value) } else { format!("{value}%") }
}

fn count(painter: &Painter, text: &Text, what: Load) -> Result<(Digits, f32)> {
    widget::count(painter, text, what.is_rate())
}

/// What comes and what goes, if both are told: they are one value, in the place of the first of the two.
fn both(wanted: &[(Thing, u32)]) -> Option<(usize, [String; 2])> {
    let rate = |of: Load| wanted.iter().find(|(what, _)| what.load == of).map(|(_, value)| told::rate(*value));
    let at = wanted.iter().position(|(what, _)| what.load.is_rate())?;
    Some((at, [rate(Load::Down)?, rate(Load::Up)?]))
}

/// What the pill's chart of that draws: parts of 100, or for a rate of the most there was in it.
fn been(history: &History, of: Load) -> Been {
    let steps = || history.of(of).skip(STEPS - MINUTE);
    let whole = if of.is_rate() { steps().flatten().max().unwrap_or(0).max(IDLE) } else { 100 };
    steps().map(|step| step.map(|v| v as f32 / whole as f32)).collect()
}

impl Bar {
    /// These are the numbers, and `levels` how far the rings are filled with each. Nothing is painted but the open
    /// panel's lines and the pill's charts. One with no number (this PC has no such thing, or it isn't read yet) is not told.
    pub fn busy(&mut self, painter: &Painter, history: &History, levels: &[(Thing, Level)]) -> Result<()> {
        let look = self.chosen.load_look;
        let wanted = if self.chosen.has(Widget::Load) { history.told(&self.chosen.load_pill()) } else { Vec::new() };
        let level = |what: Thing| levels.iter().find(|l| look == ValueLook::Rings && l.0 == what && !what.load.is_rate()).map(|l| &l.1);
        let chart = |of: &[Load]| of.iter().filter(|load| look == ValueLook::Charts && **load != Load::Disk).map(|load| been(history, *load)).collect();
        let value = |(what, value): (Thing, u32)| {
            let of = if what.load.is_rate() { Of::Second } else { Of::Hundred };
            Value { mark: Mark::Word(name(what)), says: Says::One(said(what.load, value), of), level: level(what), chart: chart(&[what.load]), old: false }
        };
        let values: Vec<Value> = match both(&wanted) {
            Some((at, says)) => {
                let mut values: Vec<Value> = wanted.into_iter().filter(|(what, _)| !what.load.is_rate()).map(value).collect();
                values.insert(at, Value { mark: Mark::Word("↓↑".into()), says: Says::Pack(says), level: None, chart: chart(&[Load::Down, Load::Up]), old: false });
                values
            }
            None => wanted.into_iter().map(value).collect(),
        };
        self.tell_pill(Widget::Load, painter, look, values)?;
        // (And its tile in the quick settings, all that the panel has. A drive only by its letter would say nothing.)
        let known: Vec<_> = history.told(&self.chosen.load_values).into_iter().map(|(what, value)| (name(what), said(what.load, value))).collect();
        self.brief_told(lumbak_core::quick::Tile::Load, quick::brief::widgets::load(&known));
        // (And its card in the notification center, what is of a hundred.)
        let rings = [Load::Cpu, Load::Ram, Load::Gpu, Load::Disk].into_iter().filter_map(|load| history.told(&[load]).into_iter().next()).map(|(what, value)| center::Gauge { on: center::On::Word(name(what)), part: Some(value as f32 / 100.0), low: value >= 95 });
        self.gauges.tell(lumbak_core::mac::Card::Load, rings.collect());
        self.in_start(Kind::Load, |bar| bar.history(painter, history))?;
        self.in_subview(Widget::Load, |bar| bar.history(painter, history))?;
        self.space_rings(painter, history)?;
        if self.grown(Widget::Load) { self.history(painter, history) } else { Ok(()) }
    }

    /// The panel shows this: for each value, on the pill or not, its line, what it is now and its highest; for a drive,
    /// how full it is. Only the lines are painted, when there is something new, and a drive's bar when it is
    /// another. Before it opens, and while it is open.
    pub fn history(&mut self, painter: &Painter, history: &History) -> Result<()> {
        const OF: Widget = Widget::Load;
        crate::feeds::load::look();
        let mut board = self.begin_lines(OF);
        let head = board.take("").map_or_else(|| {
            let (minutes, right) = (crate::say("Last 5 minutes", "Últimos 5 minutos"), self.head_end());
            self.words(OF, "", (self.px(HEAD), self.px(HEAD), 0.0), |dc| {
                if self.headed() {
                    return self.dim.draw(dc, minutes, 0.0, 0.0, f32::MAX);
                }
                self.face.draw(dc, crate::say("System load", "Carga del sistema"), 0.0, 0.0, f32::MAX)?;
                self.dim.draw(dc, minutes, right - self.dim.measure(minutes)?.0, 0.0, f32::MAX)
            })
        }, Ok)?;
        board.push(head);
        // The line, and around it the room for its thickness.
        let (air, chart) = (self.px(2.0), (self.inner() - self.px(CHART), self.px(ROW)));
        let fahrenheit = crate::lang::fahrenheit();
        for (n, (what, _)) in history.told(&self.chosen.load_values).into_iter().enumerate() {
            let (key, over) = (name(what), if n > 0 { self.px(BREAK) } else { 0.0 });
            let mut row = match board.take(&key) {
                Some(row) => row,
                None if what.load == Load::Disk => self.full(OF, painter, &key, &title(what), over)?,
                None => self.lined(painter, &key, what, over)?,
            };
            row.over(over);
            let drive = history.drives.iter().flatten().find(|d| Some(d.letter) == what.drive);
            if let Some(drive) = drive {
                let (free, total) = (told::space(drive.free), told::space(drive.total));
                self.fill_up(&mut row, Some(drive.used()), None, &crate::say(format!("{free} free of {total}"), format!("{free} libres de {total}")))?;
            } else if let Has::Line(now, high, line_of) = &row.has {
                let (shown, highest) = (|v: Option<u32>| v.map_or(String::new(), |v| said(what.load, v)), history.highest(what.load));
                now.show(&shown(history.last()[what.load as usize]))?;
                high.show(&shown(highest))?;
                let whole = if what.load.is_rate() { highest.unwrap_or(0).max(IDLE) } else { 100 };
                let parts = history.of(what.load).map(|value| value.map(|v| v as f32 / whole as f32));
                line_of.paint(|dc| line(dc, parts, Shape { x: air, y: air, w: chart.0, h: chart.1, r: 0.0 }, LINE * self.screen.scale, self.accent(true)))?;
                if self.grown(OF) && !row.new {
                    line_of.follow(chart.0 / (STEPS - 1) as f32, 0.0)?;
                }
            }
            self.warm(painter, &mut row, history.heat(what), fahrenheit)?;
            board.push(row);
        }
        let high = self.end_lines(OF, board)?;
        self.set_button(painter, OF, high)
    }

    /// The line says how hot what it tells is, after its name: small, and amber from the limit on that the thing itself
    /// tells. One that says nothing leaves no room for it.
    fn warm(&mut self, painter: &Painter, row: &mut Row, heat: Option<Heat>, fahrenheit: bool) -> Result<()> {
        let was = row.heat.as_ref().map(|(.., high)| *high);
        let high = heat.map(|heat| heat.high(was == Some(true)));
        if was != high {
            // (Only when it comes, goes or turns: else its figures change.)
            if let Some(old) = row.heat.take() {
                old.0.leave()?;
                self.bin(old);
            }
            if let Some(high) = high {
                let text = if high { self.dim.tinted(widget::AMBER) } else { self.dim.clone() };
                let (holder, count) = (Surface::new(painter, 1, 1)?, Digits::new(painter, &text, "0123456789 °CF", 6)?);
                holder.place(self.px(HEAT), 0.0)?;
                holder.visual().Children()?.InsertAtTop(count.visual())?;
                row.piece.surface.visual().Children()?.InsertAtTop(holder.visual())?;
                if !row.new {
                    holder.visual().SetOpacity(0.0)?;
                    holder.fade(1.0)?;
                }
                row.heat = Some((holder, count, high));
            }
        }
        match (&row.heat, heat) {
            (Some((_, count, _)), Some(heat)) => count.show(&heat.said(fahrenheit)),
            _ => Ok(()),
        }
    }

    /// A value's line in the panel: its name painted, over that its numbers, and beside them the last minutes.
    fn lined(&self, painter: &Painter, key: &str, what: Thing, over: f32) -> Result<Row> {
        let (dim, title, most) = (&self.dim, title(what), crate::say("High", "Máx."));
        let (inner, left, tall, air) = (self.inner(), self.px(CHART), self.px(ROW), self.px(2.0));
        let ((_, name_h), (most_w, most_h)) = (dim.measure(&title)?, dim.measure(most)?);
        let (piece, foot) = (self.widgets[Widget::Load as usize].stand.piece(inner as u32, tall as u32)?, tall - most_h);
        piece.surface.paint(|dc| {
            dim.draw(dc, &title, 0.0, 0.0, f32::MAX)?;
            dim.draw(dc, most, 0.0, foot, f32::MAX)?;
            // All of it, and none.
            [0.0, tall - 1.0].into_iter().try_for_each(|y| fill(dc, Shape { x: left, y, w: inner - left, h: 1.0, r: 0.0 }, FAINT))
        })?;
        let (now, high) = (count(painter, &self.title, what.load)?.0, count(painter, dim, what.load)?.0);
        now.place(0.0, ((name_h + foot - now.high()) / 2.0).round())?;
        high.place(most_w + self.px(4.0), foot)?;
        let line = Surface::new(painter, (inner - left + 2.0 * air) as u32, (tall + 2.0 * air) as u32)?;
        line.place(left - air, -air)?;
        let inside = piece.surface.visual().Children()?;
        inside.InsertAtTop(now.visual())?;
        inside.InsertAtTop(high.visual())?;
        inside.InsertAtTop(line.visual())?;
        Ok(Row::new(key, piece, (tall, over), Has::Line(now, high, line)))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use lumbak_core::settings::{Look, Settings};

    /// On a monitor that isn't there: both ways take less than one after the other, and as much whatever they say; and
    /// they have no shorter way.
    #[test]
    fn the_network_is_one_pack_as_wide_whatever_it_says() -> Result<()> {
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        let mut bar = Bar::new(&engine, &painter, &Sound::new(&painter)?, Screen::unseen(&engine, 1920, 1080, 1.0)?, 10.0, &Settings::default())?;
        let mut wide = |load_values: &[Load], rate: u32| -> Result<f32> {
            let chosen = Settings { load_values: load_values.to_vec(), ..Settings::default() };
            bar.set(&chosen)?;
            let mut history = History::default();
            history.tell(std::time::Duration::ZERO, [None, None, None, None, None, Some(rate), Some(rate / 3)]);
            bar.busy(&painter, &history, &[])?;
            Ok(bar.widget_wide(Widget::Load))
        };
        let (down, both) = (wide(&[Load::Down], 5)?, wide(&[Load::Down, Load::Up], 5)?);
        assert!(both < 1.5 * down, "{down} {both}");
        assert_eq!(wide(&[Load::Up, Load::Down], 948_000_000)?, both);
        Ok(())
    }

    /// The chart's room is fixed, whatever it draws; a drive has none; and the short way is without it.
    #[test]
    fn a_chart_is_as_wide_whatever_it_draws() -> Result<()> {
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        let mut bar = Bar::new(&engine, &painter, &Sound::new(&painter)?, Screen::unseen(&engine, 1920, 1080, 1.0)?, 10.0, &Settings::default())?;
        let mut history = History::default();
        let mut wide = |load_values: &[Load], load_look: ValueLook, cpu: u32| -> Result<(f32, f32)> {
            bar.set(&Settings { load_values: load_values.to_vec(), load_look, ..Settings::default() })?;
            history.tell(std::time::Duration::ZERO, [Some(cpu), None, None, None, None, Some(cpu * 90_000), Some(5)]);
            history.drives = told::drives([told::Drive { letter: 'C', free: 1 << 30, total: 2 << 30 }].into_iter());
            bar.busy(&painter, &history, &[])?;
            Ok(bar.widgets[Widget::Load as usize].widths())
        };
        for values in [&[Load::Cpu][..], &[Load::Down], &[Load::Down, Load::Up]] {
            let (plain, few, many) = (wide(values, ValueLook::Numbers, 3)?, wide(values, ValueLook::Charts, 3)?, wide(values, ValueLook::Charts, 97)?);
            assert!(few == many && few.0 == plain.0 + 28.0 + 7.0 && few.1 == plain.0, "{plain:?} {few:?} {many:?}");
        }
        assert_eq!(wide(&[Load::Disk], ValueLook::Charts, 3)?.0, wide(&[Load::Disk], ValueLook::Numbers, 3)?.0);
        Ok(())
    }

    /// A percentage is drawn against 100; a rate against the most of its minute, and an idle one stays low.
    #[test]
    fn what_a_chart_draws() {
        let of = |down: u32, load: Load| {
            let mut history = History::default();
            history.tell(std::time::Duration::ZERO, [Some(40), None, None, None, None, Some(down), None]);
            let line = been(&history, load);
            (line.len(), line[0], line[MINUTE - 1])
        };
        assert_eq!(of(0, Load::Cpu), (MINUTE, None, Some(0.4)));
        assert_eq!([of(400_000, Load::Down).2, of(10_000, Load::Down).2, of(0, Load::Up).2], [Some(1.0), Some(0.1), None]);
    }

    #[test]
    fn both_ways_of_the_network_are_one_value_where_the_first_was() {
        let of = |all: &[(Load, u32)]| both(&all.iter().map(|(load, value)| (Thing { load: *load, drive: None }, *value)).collect::<Vec<_>>());
        let says = ["2 KB/s".to_string(), "1.2 MB/s".to_string()];
        assert_eq!(of(&[(Load::Cpu, 5), (Load::Up, 1_200_000), (Load::Ram, 6), (Load::Down, 2_000)]), Some((1, says)));
        assert_eq!((of(&[(Load::Cpu, 5), (Load::Down, 2_000)]), of(&[(Load::Up, 2)]), of(&[])), (None, None, None));
    }

    /// What the panel's lines say with those things that hot.
    fn told_heat(t: &mut crate::bar::seen::Seen, heats: Vec<(Thing, Heat)>) -> Result<Vec<Option<bool>>> {
        let mut history = crate::feeds::load::Loads::made_up(|_| {}).history;
        history.heats = heats;
        t.bar.busy(&t.painter, &history, &[])?;
        if !t.bar.grown(Widget::Load) {
            t.bar.history(&t.painter, &history)?;
            t.bar.open(Some(Panel::Widget(Widget::Load)))?;
        }
        Ok(t.bar.widgets[Widget::Load as usize].hot())
    }

    /// The one that says it has it, the others nothing; amber from its limit on; and gone when it says nothing more.
    #[test]
    fn a_temperature_is_by_the_value_that_says_it() -> Result<()> {
        let (card, disk) = (Thing { load: Load::Gpu, drive: None }, Thing { load: Load::Disk, drive: Some('C') });
        let of = |now, limit| Heat { now, limit };
        for (look, scale) in [(Look::Islands, 1.0), (Look::Base, 1.25)] {
            let all = Settings { look, load_values: vec![Load::Cpu, Load::Gpu, Load::Disk], ..Settings::default() };
            let mut t = crate::bar::seen::Seen::with(all, scale)?;
            let keep = |t: &_, name| crate::bar::seen::looked_at(t, &format!("heat-{look:?}-{name}"));
            assert_eq!(told_heat(&mut t, Vec::new())?[1..4], [None; 3]); // (after the head)
            keep(&t, "none")?;
            assert_eq!(told_heat(&mut t, vec![(card, of(62, None)), (disk, of(41, Some(85)))])?[1..4], [None, Some(false), Some(false)]);
            keep(&t, "two")?;
            assert_eq!(told_heat(&mut t, vec![(card, of(86, Some(83)))])?[1..4], [None, Some(true), None]);
            keep(&t, "high")?;
        }
        Ok(())
    }

    /// In either unit it ends before the chart starts, and starts after the longest name of those that say one.
    #[test]
    fn a_temperature_fits_between_the_name_and_the_chart() -> Result<()> {
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        let small = Text::plain(&painter, 12.0, 400, WHITE)?;
        for name in ["GPU", "C:", "W:"] {
            assert!(small.measure(name)?.0 + 4.0 < HEAT, "{name}");
        }
        let digits = Digits::new(&painter, &small, "0123456789 °CF", 6)?;
        for fahrenheit in [false, true] {
            let said = Heat { now: 108, limit: None }.said(fahrenheit);
            assert!(digits.wide(&said) + HEAT < CHART && said.chars().count() <= 6, "{said}: {}", digits.wide(&said));
        }
        Ok(())
    }

    /// Whatever goes through the network its number stays in the room kept for it, on the pill and in the panel.
    #[test]
    fn every_rate_fits_its_room() -> Result<()> {
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        let texts = [Text::new(&painter, 13.0, 600, WHITE)?, Text::new(&painter, 19.0, 600, WHITE)?, Text::plain(&painter, 12.0, 400, WHITE)?];
        for text in &texts {
            let (count, room) = count(&painter, text, Load::Down)?;
            for bytes in (0..32).flat_map(|n| [1u32 << n, 999_499 << (n % 12), u32::MAX >> n]) {
                let what = told::rate(bytes);
                assert!(count.wide(&what) <= room && what.len() <= 8, "{what}");
                assert!(what.chars().all(|c| count.wide(&c.to_string()) > 0.0), "{what}: a letter isn't there");
            }
        }
        // (The panel's: it ends before its line starts.)
        assert!(count(&painter, &texts[1], Load::Up)?.1 < CHART);
        Ok(())
    }
}
