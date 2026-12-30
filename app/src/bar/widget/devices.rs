//! The devices connected to this PC and the battery each has left, as their widget tells them: on the pill the ones with
//! least battery, each by what it is and its number, in red from where the user says; and in the panel all of them, by
//! their names. Which they are is `crate::devices`'; which go on the pill, `lumbak_core::devices`'.
use crate::bar::*;
use crate::bar::widget::{BREAK, Board, Charge, FAINT, HEAD, Has, LOW, Mark, Of, Row, Says, Value};
use lumbak_core::devices::{Device, Kind, on_pill, told};
use lumbak_core::settings::{ValueLook, Widget};

/// While it charges, a small bolt by its sign, and how far from it.
const BOLT: &str = "\u{E945}";
const BY: f32 = 1.0;
/// In a line of the panel: where its name starts, after its sign; where its bar does, under the name; how high that is, and
/// from it to its words; and how high the line is: with words under its bar,
/// with none, and with words alone.
const NAME: f32 = 28.0;
const UNDER: f32 = 25.0;
const BAR: f32 = 6.0;
const WORDS: f32 = 7.0;
const TALL: (f32, f32, f32) = (56.0, 33.0, 42.0);

/// The sign of what it is. (In both of Windows' fonts of them.)
pub(in crate::bar) fn sign(kind: Kind) -> &'static str {
    match kind {
        Kind::Mouse => "\u{E962}",
        Kind::Keyboard => "\u{E765}",
        Kind::Audio => "\u{E7F6}",
        Kind::Gamepad => "\u{E7FC}",
        Kind::Phone => "\u{E8EA}",
        Kind::Computer => "\u{E977}",
        Kind::Other => "\u{E772}",
    }
}

fn charge(device: &Device, low: u8) -> Charge {
    match device {
        _ if device.charging => Charge::Charging,
        _ if device.is_low(low) => Charge::Low,
        _ => Charge::Fine,
    }
}

fn value<'a>(device: &Device, numbers: bool, low: u8) -> Value<'a> {
    let says = match device.battery.filter(|_| numbers) {
        Some(battery) if device.approx => Says::One(format!("~{battery}%"), Of::About),
        Some(battery) => Says::One(format!("{battery}%"), Of::Hundred),
        None => Says::Nothing,
    };
    Value { mark: Mark::Device(device.kind, charge(device, low)), says, level: None, chart: Vec::new(), old: false }
}

/// What is under its bar, or in its place.
fn words(device: &Device, low: u8) -> String {
    let say = crate::say::<&'static str>;
    if device.battery.is_none() {
        return say("It doesn't say its battery", "No dice su batería").to_string();
    }
    let how = match charge(device, low) {
        Charge::Charging => Some(say("Charging", "Cargando")),
        Charge::Low => Some(say("Low battery", "Batería baja")),
        Charge::Fine => None,
    };
    how.into_iter().chain(device.approx.then(|| say("Approximate", "Aproximado"))).collect::<Vec<_>>().join(" · ")
}

impl Bar {
    /// These are the devices as last read, the one with least battery first.
    pub fn devices(&mut self, painter: &Painter, found: &[Device]) -> Result<()> {
        let c = &self.chosen;
        let pill = if c.has(Widget::Devices) { on_pill(&told(found, &c.devices_kinds), c.devices_many, c.devices_low, c.devices_only_low) } else { Vec::new() };
        let values = pill.into_iter().map(|device| value(device, c.devices_numbers, c.devices_low)).collect();
        self.tell_pill(Widget::Devices, painter, ValueLook::Numbers, values)?;
        if !(found.is_empty() && !crate::feeds::devices::none()) {
            self.brief_told(lumbak_core::quick::Tile::Devices, quick::brief::widgets::devices(&told(found, &self.chosen.devices_kinds)));
        }
        let low = self.chosen.devices_low;
        let rings = told(found, &self.chosen.devices_kinds).into_iter().filter(|d| d.battery.is_some()).map(|d| center::Gauge { on: center::On::Sign(sign(d.kind)), part: d.battery.map(|b| f32::from(b) / 100.0), low: d.is_low(low) });
        self.gauges.tell(lumbak_core::mac::Card::Devices, rings.collect());
        self.device_rings(painter, found)?;
        self.in_subview(Widget::Devices, |bar| bar.batteries(painter, found))?;
        if self.grown(Widget::Devices) { self.batteries(painter, found) } else { Ok(()) }
    }

    /// The panel shows this: each device with its battery. Before it opens, and while it is open.
    // ponytail: past some twelve devices it runs off a low screen, as the load's does (`widget::CLOSE`).
    pub fn batteries(&mut self, painter: &Painter, found: &[Device]) -> Result<()> {
        const OF: Widget = Widget::Devices;
        let (mut board, low) = (self.begin_lines(OF), self.chosen.devices_low);
        let head = board.take("").map_or_else(|| self.words(OF, "", (self.px(HEAD), self.px(HEAD), 0.0), |dc| {
            self.face.draw(dc, crate::say("Peripherals", "Periféricos"), 0.0, 0.0, f32::MAX)
        }), Ok)?;
        if !self.headed() {
            board.push(head);
        }
        for (n, device) in told(found, &self.chosen.devices_kinds).into_iter().enumerate() {
            let over = if n > 0 { self.px(BREAK) } else { 0.0 };
            let mut row = self.device_line(painter, &mut board, device, over)?;
            let words = words(device, low);
            self.fill_device(&mut row, device, &words)?;
            row.over(over);
            row.takes(self.px(match device.battery {
                None => TALL.2,
                Some(_) if words.is_empty() => TALL.1,
                Some(_) => TALL.0,
            }));
            board.push(row);
        }
        let high = self.end_lines(OF, board)?;
        self.set_button(painter, OF, high)
    }

    /// The line it had, or a new one: its sign and its name painted, a number at the end, and the room for its bar.
    fn device_line(&self, painter: &Painter, board: &mut Board, device: &Device, over: f32) -> Result<Row> {
        // (Two of the same model take the two lines there are of that name.)
        let key = format!("{:?} {}", device.kind, device.name);
        if let Some(row) = board.take(&key) {
            return Ok(row);
        }
        let (inner, tall, name_x, air) = (self.inner(), self.px(TALL.0), self.px(NAME), self.px(2.0));
        let (now, room) = widget::count(painter, &self.face, false)?;
        let mut row = self.words(Widget::Devices, &key, (tall, tall, over), |dc| {
            let ((_, high), (_, sign_h)) = (self.face.measure("0")?, self.glyph.measure(sign(device.kind))?);
            self.glyph.draw(dc, sign(device.kind), 0.0, ((high - sign_h) / 2.0).round(), f32::MAX)?;
            self.face.draw(dc, &device.name, name_x, 0.0, inner - name_x - room - self.px(BREAK))
        })?;
        let bar = Surface::new(painter, (inner - name_x + 2.0 * air) as u32, (tall - self.px(UNDER) + 2.0 * air) as u32)?;
        bar.place(name_x - air, self.px(UNDER) - air)?;
        let inside = row.piece.surface.visual().Children()?;
        inside.InsertAtTop(now.visual())?;
        inside.InsertAtTop(bar.visual())?;
        row.has = Has::Full(now, bar, None);
        Ok(row)
    }

    /// Its number, its bar as full as that and the words under it; or the words alone. Painted only if they are others.
    fn fill_device(&self, row: &mut Row, device: &Device, words: &str) -> Result<()> {
        let Has::Full(now, bar, painted) = &mut row.has else { return Ok(()) };
        let text = device.battery.map_or(String::new(), |battery| format!("{battery}%"));
        now.show(&text)?;
        now.place(self.inner() - now.wide(&text), 0.0)?;
        let tint = if device.is_low(self.chosen.devices_low) { LOW } else { self.accent(true) };
        let is = (words.to_string(), device.battery.map_or(0, u32::from), None, tint);
        if painted.as_ref() == Some(&is) {
            return Ok(());
        }
        let (air, high, w) = (self.px(2.0), self.px(BAR), self.inner() - self.px(NAME));
        bar.paint(|dc| {
            let Some(battery) = device.battery else { return self.dim.draw(dc, words, air, 0.0, w) };
            let all = Shape { x: air, y: air, w, h: high, r: high / 2.0 };
            fill(dc, all, FAINT)?;
            if battery > 0 {
                fill(dc, Shape { w: (w * f32::from(battery) / 100.0).max(high), ..all }, tint)?;
            }
            self.dim.draw(dc, words, air, air + high + self.px(WORDS), w)
        })?;
        *painted = Some(is);
        Ok(())
    }

    /// How wide its sign is on the pill, with the bolt by it if it has one.
    pub(in crate::bar) fn device_wide(&self, painter: &Painter, kind: Kind, charge: Charge) -> Result<f32> {
        let sign = self.glyph.measure(sign(kind))?.0;
        Ok(if charge == Charge::Charging { sign + self.px(BY) + self.glyph_small(painter)?.measure(BOLT)?.0 } else { sign })
    }

    /// It is drawn from there, `mid` its middle.
    pub(in crate::bar) fn draw_device(&self, painter: &Painter, dc: &Context, (kind, charge): (Kind, Charge), (x, mid): (f32, f32), tint: Color) -> Result<()> {
        let draw = |pen: &Text, sign: &str, x: f32| {
            let (w, h) = pen.measure(sign)?;
            pen.draw(dc, sign, x, (mid - h / 2.0).round(), f32::MAX).map(|()| x + w)
        };
        let end = draw(&self.glyph.tinted(tint), sign(kind), x)?;
        if charge == Charge::Charging {
            draw(&self.glyph_small(painter)?, BOLT, end + self.px(BY))?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::bar::row::fit::tests::Trial;
    use super::*;
    use lumbak_core::settings::{Look, Settings};

    fn device(name: &str, kind: Kind, battery: Option<u8>) -> Device {
        Device { name: name.into(), kind, battery, ..Default::default() }
    }

    /// On every edge and in every look: the pill has room for what it tells, another number moves nothing, and what it tells
    /// comes and goes with what is found and with the options.
    #[test]
    fn the_pill_is_as_wide_as_what_it_tells() -> Result<()> {
        for (look, position) in [(Look::Islands, Edge::Bottom), (Look::Base, Edge::Left), (Look::Windows10, Edge::Bottom), (Look::Windows81, Edge::Bottom), (Look::Windows7, Edge::Top), (Look::WindowsVista, Edge::Bottom)] {
            let mut t = Trial::with(Settings { look, position, devices_many: 3, ..Settings::default() })?;
            let mut wide = |found: &[Device], change: fn(&mut Settings)| -> Result<f32> {
                let mut chosen = t.bar.chosen().clone();
                change(&mut chosen);
                t.bar.set(&chosen)?;
                t.bar.devices(&t.painter, found)?;
                Ok(t.bar.widget_wide(Widget::Devices))
            };
            let mouse = |battery| device("a mouse", Kind::Mouse, battery);
            let one = wide(&[mouse(Some(80))], |_| {})?;
            assert!(one > 0.0 && wide(&[mouse(Some(43))], |_| {})? == one, "{look:?}");
            // Low, it is another colour and no wider.
            assert_eq!(wide(&[mouse(Some(9))], |_| {})?, one, "{look:?}");
            assert!(wide(&[mouse(Some(9)), device("a headset", Kind::Audio, Some(60))], |_| {})? > one);
            assert!(wide(&[mouse(None)], |_| {})? < one, "with no number there is no room for one");
            assert!(wide(&[mouse(Some(80))], |s| s.devices_numbers = false)? < one);
            assert_eq!(wide(&[mouse(Some(80))], |s| s.devices_only_low = true)?, 0.0);
            assert!(wide(&[mouse(Some(12))], |_| {})? > 0.0);
            assert_eq!(wide(&[mouse(Some(12))], |s| s.devices_kinds = vec![Kind::Audio])?, 0.0);
            assert_eq!(wide(&[], |s| *s = Settings { look: s.look, position: s.position, widgets: s.widgets.clone(), ..Settings::default() })?, 0.0);
        }
        Ok(())
    }

    /// Its panel has a line for each, whatever they are called, and its button answers.
    #[test]
    fn the_panel_has_them_all() -> Result<()> {
        let mut t = Trial::with(Settings::default())?;
        let long = "A made-up device with a name that no line of any panel is long enough for, from end to end";
        let mut found = vec![device(long, Kind::Audio, Some(0)), device("twin", Kind::Mouse, Some(100)), device("twin", Kind::Mouse, Some(100)), device("", Kind::Keyboard, None)];
        t.bar.devices(&t.painter, &found)?;
        t.bar.batteries(&t.painter, &found)?;
        t.bar.open(Some(Panel::Widget(Widget::Devices)))?;
        let tall = t.bar.panel_at(Panel::Widget(Widget::Devices)).h;
        let (_, at) = t.bar.head_button().unwrap();
        assert!(t.bar.hit(at.x + at.w / 2.0, at.y + at.h / 2.0) == Some(Hit::Bluetooth));
        // One charges, which takes a line of words more; and one is gone.
        found[2].charging = true;
        t.bar.devices(&t.painter, &found)?;
        let more = t.bar.panel_at(Panel::Widget(Widget::Devices)).h;
        found.pop();
        t.bar.devices(&t.painter, &found)?;
        assert!(more > tall && t.bar.panel_at(Panel::Widget(Widget::Devices)).h < more);
        // The last one unplugged: the pill goes, and the panel with it.
        t.bar.devices(&t.painter, &[])?;
        assert!(t.bar.opened().is_none());
        Ok(())
    }

    /// As the compositor shows it in each look: what is low is red, on the pill and in the panel. (`LUMBAK_SHOTS` keeps them.)
    #[test]
    fn what_is_low_is_seen_in_red() -> Result<()> {
        let mut found = crate::feeds::devices::made_up();
        found.iter_mut().filter(|d| d.kind == Kind::Mouse && d.battery.is_some()).for_each(|d| d.battery = Some(12));
        found.iter_mut().filter(|d| d.kind == Kind::Audio).for_each(|d| d.charging = true);
        let found = lumbak_core::devices::ordered(found);
        for (n, (look, position)) in [(Look::Islands, Edge::Bottom), (Look::Base, Edge::Left), (Look::Windows10, Edge::Bottom), (Look::Windows81, Edge::Bottom), (Look::Windows7, Edge::Bottom), (Look::WindowsVista, Edge::Bottom)].into_iter().enumerate() {
            let chosen = Settings { look, position, widgets: vec![Widget::Devices], devices_many: 3, ..Settings::default() };
            let mut t = crate::bar::seen::Seen::with(chosen, 1.0)?;
            t.bar.devices(&t.painter, &found)?;
            let red = |shot: &lumbak_compose::Shot| shot.px.iter().filter(|[b, g, r, _]| r.abs_diff(LOW.R) < 6 && g.abs_diff(LOW.G) < 10 && b.abs_diff(LOW.B) < 10).count();
            // (On a busy PC what comes in may not be there yet at the first look.)
            let look_for = |t: &crate::bar::seen::Seen, name: &str, least: usize| -> Result<usize> {
                let mut found = 0;
                for _ in 0..4 {
                    found = red(&t.seen(name)?);
                    if found > least {
                        break;
                    }
                }
                Ok(found)
            };
            let shut = look_for(&t, &format!("devices-{n}-pill"), 5)?;
            t.bar.batteries(&t.painter, &found)?;
            t.bar.open(Some(Panel::Widget(Widget::Devices)))?;
            let open = look_for(&t, &format!("devices-{n}-panel"), 100)?;
            assert!(shut > 5 && open > 100, "{look:?}: {shut}, {open}");
        }
        Ok(())
    }
}
