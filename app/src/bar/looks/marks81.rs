//! What Windows 8.1 has under an app (docs/WINDOWS81.md): a plate with a dark line around and a light one within, brighter
//! in front; with several windows the end of another sheet shows past it. Plates of the compositor's, like all that is lit
//! on a flat bar: they fade and stretch, and nothing is painted. And what is its own of the previews and of the menus.
use crate::bar::*;
use lumbak_core::flat as places;

/// The outer line, as dark as it is in front, and how much of that otherwise.
const DARK: Color = Color { A: 84, R: 0, G: 0, B: 0 };
const BACK: f32 = 0.6;
/// The inner line and what is within; and what there is over that in front.
pub(in crate::bar) const OPEN: [Color; 2] = [Color { A: 110, ..WHITE }, Color { A: 46, ..WHITE }];
const FRONT: [Color; 2] = [Color { A: 200, ..WHITE }, Color { A: 84, ..WHITE }];
/// The sheet behind.
const BEHIND: Color = Color { A: 46, ..WHITE };
/// ms, as every light of the bar.
const FAST: i64 = 83;

/// The cross of a window's card: as a window's own, and with the pointer on it.
pub(in crate::bar) const CROSS: [Color; 2] = [Color { A: 255, R: 0xC7, G: 0x50, B: 0x50 }, Color { A: 255, R: 0xE0, G: 0x43, B: 0x43 }];
/// An item of a menu: closer than Windows 10's.
pub(in crate::bar) const ITEM: f32 = 24.0;

impl Bar {
    /// The light on a window's card is a plate as those under the apps.
    pub(in crate::bar) fn card_plate(&self, light: Plate) -> Result<Plate> {
        light.tint(OPEN[1])?;
        light.edge(self.px(1.0).max(1.0), OPEN[0])?;
        Ok(light)
    }

    /// The four of app `i`, out of sight: the sheet behind, the outer line, the plate, and it in front.
    pub(in crate::bar) fn sheets(&self, painter: &Painter, f: &flat::Flat, i: usize) -> Result<Vec<Plate>> {
        let ((left, top), h, line) = (self.tile_to(i), self.px(self.high()), self.px(1.0).max(1.0));
        let [first, behind] = places::sheets(1, self.button(), self.screen.scale);
        let made = |x: f32, w: f32, within: f32, tint: Color, edge: Color| -> Result<Plate> {
            let at = Shape { x: left + x + within, y: top + within, w: w - 2.0 * within, h: h - 2.0 * within, r: 0.0 };
            let plate = Plate::new(painter, at, tint)?.hidden()?;
            plate.edge(line, edge)?;
            f.rows.hold_mark(&plate)?;
            Ok(plate)
        };
        Ok(vec![
            made(behind.x, behind.w, 0.0, BEHIND, DARK)?,
            made(first.x, first.w, 0.0, Color::default(), DARK)?,
            made(first.x, first.w, line, OPEN[1], OPEN[0])?,
            made(first.x, first.w, line, FRONT[1], FRONT[0])?,
        ])
    }

    /// They go to be as an app with these windows has them.
    pub(in crate::bar) fn stack(&self, i: usize, marks: Marks) -> Result<()> {
        let Some([behind, outer, plate, front]) = self.marks.get(i).map(Vec::as_slice) else { return Ok(()) };
        let (left, line) = (self.tile_at(i), self.px(1.0).max(1.0));
        let [first, end] = places::sheets(marks.count, self.button(), self.screen.scale);
        for (what, at, within) in [(behind, end, 0.0), (outer, first, 0.0), (plate, first, line), (front, first, line)] {
            what.go(Shape { x: left + at.x + within, w: at.w - 2.0 * within, ..what.to() })?;
        }
        let (open, ahead) = (marks.count > 0, marks.front.is_some());
        behind.show(if marks.count > 1 { BACK } else { 0.0 }, FAST)?;
        outer.show(if ahead { 1.0 } else if open { BACK } else { 0.0 }, FAST)?;
        plate.show(if open { 1.0 } else { 0.0 }, FAST)?;
        front.show(if ahead { 1.0 } else { 0.0 }, FAST)
    }
}

#[cfg(test)]
mod tests {
    use super::seen::{SIZE, Seen};
    use super::*;
    use lumbak_core::month::Date;
    use lumbak_core::settings::Look;
    use lumbak_platform::status::Network;

    /// How bright a px is, of 765.
    fn bright(seen: &lumbak_compose::Shot, x: f32, y: f32) -> i32 {
        seen.at(x as i32, y as i32).iter().take(3).map(|v| i32::from(*v)).sum()
    }

    #[test]
    fn the_plate_in_front_is_the_brightest_and_a_pin_has_none() -> Result<()> {
        let mut trial = Seen::new(Look::Windows81, false, 1.0)?;
        trial.point(Hit::Clock, 0.0)?;
        let seen = trial.seen("81-bar")?;
        let of = |n: usize| trial.bar.span(Hit::App(n)).map_or(0, |s| bright(&seen, s.x + 6.0, SIZE.1 as f32 - 6.0));
        assert!(of(2) > of(1) + 30 && of(1) > of(0) + 30, "{} {} {}", of(0), of(1), of(2));
        Ok(())
    }

    #[test]
    fn at_the_top_and_at_another_scale_all_is_under_the_pointer_where_it_is_seen() -> Result<()> {
        let mut trial = Seen::new(Look::Windows81, true, 1.5)?;
        for on in [Hit::Start, Hit::App(0), Hit::App(3), Hit::Arrow, Hit::Tray(0), Hit::Notes, Hit::Sign(1), Hit::Clock, Hit::Desktop] {
            let at = (trial.bar.middle(on), 30.0);
            assert!(trial.bar.hit(at.0, at.1) == Some(on), "{}", at.0);
            trial.bar.point(Some(at))?;
        }
        trial.seen("81-bar-top")?;
        Ok(())
    }

    /// The volume and the clock's box are white, and stand off the bar.
    #[test]
    fn its_boxes_are_white_and_stand_off_the_bar() -> Result<()> {
        let mut trial = Seen::new(Look::Windows81, false, 1.0)?;
        trial.bar.open(Some(Panel::Volume))?;
        let quick = Quick { sound: Some(('\u{E995}', 62)), outputs: &[], apps: None, screens: &[], state: Default::default(), network: &Network::default(), devices: &[], battery: None, known: true, leaving: false };
        trial.bar.volume(&trial.painter, &quick)?;
        let volume = trial.seen("81-volume")?;
        let at = trial.bar.flyout_at();
        trial.bar.open(Some(Panel::Calendar))?;
        let today = Date { year: 2026, month: 12, day: 26 };
        let home = Home { among: None, greeting: "", date: "", time: "", today, shown: (2026, 12), month: "", days: [""; 7], track: None, cover: None, own: None, played: None, timer: None, part: 0.0, todo: &[], notes: &[], quiet: None, off: None, volume: None };
        trial.bar.calendar(&trial.painter, &home)?;
        let clock = trial.seen("81-clock")?;
        for (seen, at) in [(volume, at), (clock, trial.bar.flyout_at())] {
            let Some(at) = at else { panic!("nothing came out") };
            assert_eq!((bright(&seen, at.x + 4.0, at.y + 4.0), at.y + at.h), (765, trial.bar.ground().y - 8.0));
        }
        Ok(())
    }

    /// The pane from the right edge: the notifications over six tiles, and over one of those what it has.
    #[test]
    fn the_pane_has_six_tiles_and_one_box_at_a_time_over_them() -> Result<()> {
        use lumbak_core::charm::One;
        use lumbak_core::quick::{State, Tile};
        use lumbak_platform::notes::Note;
        for (scale, hangs, name) in [(1.0, false, "81-pane"), (1.5, true, "81-pane-top")] {
            let mut trial = Seen::new(Look::Windows81, hangs, scale)?;
            let note = |id: u32| Note { id, app: String::new(), app_name: ["Made-up mail", "Chat"][id as usize % 2].into(), title: format!("Made-up notification {id}"), text: "Nothing of the user's".into(), when: std::time::SystemTime::now(), extra: Default::default() };
            trial.bar.open(Some(Panel::Notes))?;
            trial.bar.notes(&trial.painter, &[note(3), note(2)], &mut Icons::new())?;
            let network = Network { name: "A network with a long name".into(), internet: true, ..Network::default() };
            let quick = |screens: &'static [(&'static str, &'static str, u8)], quiet| Quick { sound: Some(('\u{E995}', 62)), outputs: &[], apps: None, screens, state: State { sound: true, quiet: Some(quiet), ..State::default() }, network: &network, devices: &[], battery: None, known: true, leaving: false };
            trial.bar.actions(&trial.painter, &quick(&[], false))?;
            trial.seen(name)?;
            let Some(at) = trial.bar.flyout_at() else { panic!("nothing came out") };
            // What answers in the middle of the tile of that place; the last rows of the pane are the link's.
            let tile = |trial: &Seen, n: usize| {
                let (x, y) = (at.x + at.w * (n % 3 * 2 + 1) as f32 / 6.0, at.y + at.h - (48.0 + if n < 3 { 134.0 } else { 44.0 }) * scale);
                trial.bar.hit(x, y)
            };
            let over = |one| Some(Hit::Quick(Spot::Over(one), 0.0));
            assert!(tile(&trial, 2) == Some(Hit::Flyout), "a brightness that nothing takes is asleep");
            assert!((tile(&trial, 1), tile(&trial, 4), tile(&trial, 3)) == (over(One::Volume), over(One::Power), Some(Hit::Quick(Spot::Tile(Tile::Quiet), 0.0))));
            let one = &[("0", "Screen", 70)];
            for (of, spot, n) in [(One::Volume, Spot::Volume, 1), (One::Bright, Spot::Bright(0), 2), (One::Power, Spot::Leave(2), 4)] {
                trial.bar.stand_over(of);
                trial.bar.actions(&trial.painter, &quick(one, true))?;
                trial.seen(&format!("{name}-{n}"))?;
                // Its own spots are there, and a click on the list only puts it away.
                assert!((0..at.h as i32).any(|y| trial.bar.hit(at.x + at.w * (n % 3 * 2 + 1) as f32 / 6.0, at.y + y as f32) == Some(Hit::Quick(spot, 0.0))), "{spot:?}");
                assert!(trial.bar.hit(at.x + 4.0, at.y + 100.0 * scale) == over(of));
                if of != One::Power {
                    let Some(line) = trial.bar.slider_at() else { panic!("no slider") };
                    let took = trial.bar.grab(line.x + 2.0, line.y + line.w / 2.0)?;
                    assert!(took == Some((spot, 1.0)), "its top is all of it: {took:?}");
                    trial.bar.drop_slider()?;
                }
            }
            trial.bar.stand_over(One::Power);
            trial.bar.actions(&trial.painter, &quick(one, true))?;
            assert!(trial.bar.slider_at().is_none() && trial.bar.hit(at.x + 4.0, at.y + 100.0 * scale) != over(One::Power));
        }
        Ok(())
    }

    /// The network's sign and the flag open the same one.
    #[test]
    fn its_signs_open_the_pane() -> Result<()> {
        let trial = Seen::new(Look::Windows81, false, 1.0)?;
        assert!([Hit::Notes, Hit::Sign(0)].map(|on| trial.bar.flyout_of(on)) == [Some(Panel::Notes); 2]);
        Ok(())
    }

    #[test]
    fn a_name_a_menu_and_the_hidden_icons_are_seen() -> Result<()> {
        let mut trial = Seen::new(Look::Windows81, false, 1.0)?;
        trial.bar.peek(&trial.engine, &trial.painter, Some((Hit::App(1), "Made up")), &[])?;
        trial.seen("81-name")?;
        trial.bar.peek(&trial.engine, &trial.painter, Some((Hit::App(3), "Made up")), &[(4, "A made-up window"), (5, "Another one")])?;
        let Some((at, card)) = trial.bar.peek.as_ref().map(|p| (p.at, trial.bar.cards())) else { panic!("no previews") };
        let cross = (at.x + card.1 + 2.0 * card.0.0 - 18.0, at.y + card.1 + 15.0);
        trial.bar.point(Some((cross.0 - 60.0, cross.1 + 60.0)))?;
        trial.seen("81-pictures")?;
        trial.bar.point(Some(cross))?;
        assert!(trial.bar.control_at(cross.0, cross.1) == Some((5, Control::Close)));
        trial.seen("81-cross")?;
        trial.bar.peek(&trial.engine, &trial.painter, None, &[])?;
        trial.bar.menu(&trial.engine, &trial.painter, (300.0, SIZE.1 as f32 - 20.0), None)?;
        trial.bar.menu_key(0x28)?;
        trial.seen("81-menu")?;
        let rows = trial.bar.acts();
        assert_eq!(rows[1].1.y - rows[0].1.y, ITEM);
        trial.bar.menu_away()?;
        trial.bar.drawer(&trial.engine, &trial.painter)?;
        trial.seen("81-hidden")?;
        assert!(trial.bar.tray_box(1).bottom < SIZE.1 - 40, "it is over the bar");
        Ok(())
    }
}
