use super::*;
use crate::bar::seen::{Seen, looked_at};
use lumbak_core::pill::Track;
use lumbak_core::edge::Edge;
use lumbak_core::settings::{Look, News, Settings};
use lumbak_core::toast::Extra;
use std::time::SystemTime;

fn after(days: i64) -> Date {
    month::date(month::days(plan::now().0) + days)
}

struct Trial {
    t: Seen,
    panel: Panel,
    shown: (i32, u8),
    /// Whether there is a song and a notification.
    busy: bool,
}

impl Trial {
    fn new(chosen: Settings, (size, scale): ((i32, i32), f32), panel: Panel, busy: bool) -> Result<Trial> {
        crate::lang::choose(lumbak_core::settings::Language::En);
        crate::feeds::desk::begin(None);
        plan::begin(None);
        for line in ["Dentist tomorrow 9:30", "Pick up the parcel tomorrow", "Dinner with Maya at the new place by the harbour, if they still have a table tomorrow 20:00", "Water the plants tomorrow", "Call the bank tomorrow 12:15"] {
            plan::with(|plan| {
                plan.field.paste(line);
                plan.does(Does::Add);
            });
        }
        let today = plan::now().0;
        let mut trial = Trial { t: Seen::on(chosen, scale, size)?, panel, shown: (today.year, today.month), busy };
        trial.tell()?;
        trial.t.bar.open(Some(panel))?;
        trial.tell()?;
        Ok(trial)
    }

    /// As the loop does.
    fn tell(&mut self) -> Result<()> {
        if let Some(shown) = self.t.bar.day_turns() {
            self.shown = shown;
        }
        let (extra, track) = (Extra::default(), Track { app: "a".into(), title: "A song".into(), artist: "Somebody".into(), playing: true });
        let notes: [home::Noted; 1] = [(1, "b", "Ana", "See you at six", &extra, "b", SystemTime::now())];
        let title = plan::named(Date { year: self.shown.0, month: self.shown.1, day: 1 }, w!("MMMM yyyy"));
        let home = home::Home { among: None, greeting: "Good evening", date: "Wednesday, December 30", time: "20:15", today: plan::now().0, shown: self.shown, month: &title, days: ["M", "T", "W", "T", "F", "S", "S"], track: self.busy.then_some(&track), cover: None, own: None, played: None, timer: None, part: 0.0, todo: &[], notes: if self.busy { &notes } else { &[] }, quiet: Some(false), off: None, volume: None };
        let t = &mut self.t;
        if self.panel == Panel::Home { t.bar.head(&t.painter, &home, &mut t.icons) } else { t.bar.aside(&t.painter, self.panel, &home, &mut t.icons) }
    }

    fn at(&self, spot: Spot) -> Option<Shape> {
        self.t.bar.home_spot(spot)
    }

    /// A click there: it lands on that, and the panel is told.
    fn click(&mut self, spot: Spot) -> Result<()> {
        let at = self.at(spot).unwrap_or_else(|| panic!("no {spot:?}"));
        assert!(self.t.bar.beneath(at.x + at.w / 2.0, at.y + at.h / 2.0) == Some(Hit::Home(spot)), "{spot:?}");
        match spot {
            Spot::Daily => self.t.bar.turn_day(),
            Spot::Plan(does) => assert!(!self.t.bar.plan_does(does), "it is the panel's"),
            _ => panic!(),
        }
        self.look()
    }

    fn look(&mut self) -> Result<()> {
        assert_eq!(self.t.bar.untold(), Some(self.panel));
        self.tell()?;
        // All of it on the screen, and nothing past the panel.
        let (panel, (w, h)) = (self.t.bar.panel_at(self.panel), self.t.bar.screen.size());
        assert!(panel.x >= 0.0 && panel.y >= 0.0 && panel.x + panel.w <= w && panel.y + panel.h <= h, "{panel:?}");
        for (at, spot) in &self.t.bar.spots {
            assert!(at.x >= 0.0 && at.y >= 0.0 && at.x + at.w <= panel.w + 0.5 && at.y + at.h <= panel.h + 0.5, "{spot:?} {at:?} {panel:?}");
        }
        Ok(())
    }

    fn typed(&mut self, text: &str) -> Result<()> {
        text.encode_utf16().try_for_each(|unit| {
            self.t.bar.notes_typed(&self.t.painter, unit)?;
            self.look()
        })
    }
}

fn chosen(look: Look, position: Edge, panel: Panel) -> Settings {
    Settings { look, position, calendar_on_clock: panel == Panel::Month, notifications: if panel == Panel::Month { News::Clock } else { News::Pill }, ..Settings::default() }
}

/// At any edge what opens it, and the days, stay where they are on the screen as it comes and goes; and all is as it was after.
#[test]
fn the_month_stays_where_it_is_as_the_day_comes_and_goes() -> Result<()> {
    for (look, position) in [Look::Islands, Look::Base].into_iter().flat_map(|look| Edge::ALL.map(|edge| (look, edge))) {
        for (panel, busy) in [(Panel::Home, false), (Panel::Home, true), (Panel::Month, false), (Panel::Month, true)] {
            let name = format!("daily-{look:?}-{position:?}-{panel:?}-{busy}");
            let mut trial = Trial::new(chosen(look, position, panel), ((1600, 1000), 1.0), panel, busy)?;
            let day = Spot::Plan(Does::Day(after(0)));
            let there = |trial: &Trial| [Spot::Daily, Spot::Later, day].map(|spot| trial.at(spot));
            let (was, spots) = (there(&trial), trial.t.bar.spots.clone());
            assert!(was[0].is_some(), "{name}");
            looked_at(&trial.t, &format!("{name}-0"))?;
            trial.click(day)?;
            assert!(trial.t.bar.daily() && trial.at(Spot::Plan(Does::Write)).is_some(), "{name}");
            assert_eq!(there(&trial), was, "{name}");
            looked_at(&trial.t, &format!("{name}-1"))?;
            // Another day only says something else; that one again, and it goes.
            let next = Spot::Plan(Does::Day(after(1)));
            trial.click(next)?;
            assert_eq!(there(&trial), was, "{name}");
            looked_at(&trial.t, &format!("{name}-2"))?;
            trial.click(next)?;
            assert!(!trial.t.bar.daily());
            assert_eq!((there(&trial), &trial.t.bar.spots), (was, &spots), "{name}");
            // And so does the button.
            trial.click(Spot::Daily)?;
            assert!(trial.t.bar.daily() && plan::with(|plan| plan.day) == after(0));
            assert_eq!(there(&trial), was, "{name}");
            trial.click(Spot::Daily)?;
            assert_eq!((trial.t.bar.daily(), &trial.t.bar.spots), (false, &spots), "{name}");
            looked_at(&trial.t, &format!("{name}-3"))?;
        }
    }
    Ok(())
}

#[test]
fn a_thing_is_written_there_and_its_day_shows() -> Result<()> {
    let mut trial = Trial::new(chosen(Look::Islands, Edge::Bottom, Panel::Home), ((1600, 1000), 1.0), Panel::Home, false)?;
    trial.click(Spot::Daily)?;
    assert!(trial.t.bar.noting());
    trial.typed("Haircut tomorrow 10:00")?;
    looked_at(&trial.t, "daily-written")?;
    assert!(trial.at(Spot::Plan(Does::Bell)).is_some());
    plan::with(|plan| plan.field.clear());
    let far = after(40);
    trial.typed(&format!("Haircut {}/{}/{} 10:00\r", far.day, far.month, far.year))?;
    // (Its month is the one that shows now.)
    assert_eq!((plan::with(|plan| plan.day), trial.shown), (far, (far.year, far.month)));
    assert!(trial.at(Spot::Plan(Does::Day(far))).is_some());
    let id = plan::with(|plan| plan.of(far)[0].id);
    looked_at(&trial.t, "daily-added")?;
    trial.click(Spot::Plan(Does::Done(id)))?;
    assert!(plan::with(|plan| plan.of(far)[0].done));
    trial.click(Spot::Plan(Does::Drop(id)))?;
    assert!(plan::with(|plan| plan.of(far).is_empty()));
    // The arrows go from day to day, Esc puts it away and leaves the panel, and what is typed then is no more for it.
    trial.t.bar.notes_key(&trial.t.painter, 0x25)?;
    trial.look()?;
    assert_eq!(plan::with(|plan| plan.day), after(39));
    assert!(trial.t.bar.notes_back(&trial.t.painter)?);
    trial.look()?;
    assert!(!trial.t.bar.noting() && !trial.t.bar.notes_back(&trial.t.painter)?);
    // With the panel it goes, and isn't there the next time.
    trial.click(Spot::Daily)?;
    trial.t.bar.open(None)?;
    assert!(!trial.t.bar.noting());
    trial.tell()?;
    trial.t.bar.open(Some(Panel::Home))?;
    assert!(!trial.t.bar.daily());
    Ok(())
}

/// Its things roll under the wheel, and the pointer's light is on what is under it then.
#[test]
fn what_there_is_rolls() -> Result<()> {
    let mut trial = Trial::new(chosen(Look::Islands, Edge::Bottom, Panel::Home), ((1600, 1000), 1.0), Panel::Home, false)?;
    trial.click(Spot::Plan(Does::Day(after(1))))?;
    let first = plan::with(|plan| plan.of(after(1))[0].id);
    let at = trial.at(Spot::Plan(Does::Done(first))).unwrap();
    let on = (at.x + 60.0, at.y + at.h / 2.0);
    trial.t.bar.point(Some(on))?;
    assert!(trial.t.bar.notes_rolls(&trial.t.painter, on, -2.0)?);
    assert!(trial.at(Spot::Plan(Does::Done(first))).is_none());
    assert!(matches!(trial.t.bar.home.lights(), Some(Spot::Plan(Does::Done(id))) if id != first));
    looked_at(&trial.t, "daily-rolled")?;
    let later = trial.at(Spot::Later).unwrap();
    assert!(!trial.t.bar.notes_rolls(&trial.t.painter, (later.x + 4.0, later.y + 4.0), -1.0)?);
    Ok(())
}

/// On a low screen it is there if it fits; where it doesn't, a day opens the calendar of the quick settings as before.
#[test]
fn on_a_low_screen_it_fits_or_is_not_there() -> Result<()> {
    for (size, scale) in [((1366, 768), 1.0), ((1366, 768), 1.25), ((1920, 1080), 1.5), ((1280, 600), 1.0), ((1280, 460), 1.0)] {
        for (position, panel) in Edge::ALL.into_iter().flat_map(|edge| [(edge, Panel::Home), (edge, Panel::Month)]) {
            let mut trial = Trial::new(chosen(Look::Islands, position, panel), (size, scale), panel, true)?;
            if trial.at(Spot::Daily).is_some() {
                trial.click(Spot::Daily)?;
                looked_at(&trial.t, &format!("daily-low-{}-{scale}-{position:?}-{panel:?}", size.1))?;
            } else {
                assert!(size.1 < 768 || scale > 1.0, "{size:?} {scale} {position:?} {panel:?}");
                assert!(trial.t.bar.plan_does(Does::Day(after(0))), "the quick settings' is to open");
            }
        }
    }
    Ok(())
}
