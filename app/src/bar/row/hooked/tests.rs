use crate::bar::row::arrange::Dropped;
use crate::bar::seen::{SIZE, Seen};
use super::*;
use crate::acts::hooks;
use lumbak_core::settings::{Glass as Kind, News};
use lumbak_platform::status;

/// The bar and what is hooked of it, as the program has them, on a monitor that isn't there.
struct Trial {
    t: Seen,
    tabs: Vec<Bar>,
    sound: Sound,
    name: String,
    shots: usize,
    part: Part,
}

impl Trial {
    fn new(chosen: Settings, part: Part, name: &str) -> Result<Trial> {
        let mut t = Seen::with(Settings { widgets: vec![Widget::Load], ..chosen }, 1.0)?;
        // (The windows of the tabs are to be where nobody sees them either.)
        t.bar.screen.rect = RECT { left: -30_000, top: -30_000, right: SIZE.0 - 30_000, bottom: SIZE.1 - 30_000 };
        t.bar.look(if t.bar.chosen.islands_glass == Kind::Liquid { Look::Liquid } else { Look::Glass })?;
        t.wall.paint(|dc| {
            let all = Shape { x: 0.0, y: 0.0, w: SIZE.0 as f32, h: SIZE.1 as f32, r: 0.0 };
            let c = |v: u32| Color { A: 255, R: (v >> 16) as u8, G: (v >> 8) as u8, B: v as u8 };
            lumbak_compose::shaded(dc, all, &[(0.0, c(0x0E1024)), (0.45, c(0x3A2358)), (0.72, c(0x8A3F66)), (1.0, c(0x1B1530))])?;
            fill(dc, Shape { x: 180.0, y: 90.0, w: 560.0, h: 380.0, r: 10.0 }, c(0x17171C))?;
            fill(dc, Shape { x: 180.0, y: 90.0, w: 560.0, h: 34.0, r: 10.0 }, c(0x222229))
        })?;
        crate::accent::tell(&t.painter, &t.bar.chosen, true)?;
        let sound = Sound::new(&t.painter)?;
        let mut trial = Trial { t, tabs: Vec::new(), sound, name: name.into(), shots: 0, part };
        Self::tell(&mut [&mut trial.t.bar], &trial.t.painter, &mut trial.t.icons)?;
        trial.settle()?;
        Ok(trial)
    }

    /// What the loop tells the bars there are, when one is new.
    fn tell(bars: &mut [&mut Bar], painter: &Painter, icons: &mut Icons) -> Result<()> {
        let track = lumbak_core::pill::Track { title: "A made-up song".into(), artist: "Nobody".into(), app: String::new(), playing: true };
        let history = crate::feeds::load::Loads::made_up(|_| {}).history;
        for bar in bars {
            bar.tell("12:34")?;
            bar.busy(painter, &history, &[])?;
            bar.sign(painter, Default::default(), "\u{E701}\u{E995}\u{E83F}")?;
            bar.say(&Face::Media(track.clone()), icons, None)?;
            bar.heard(painter, icons, &[&Seen::app(1)], 1)?;
        }
        Ok(())
    }

    /// The panel of that part, open on the tab, as a click there has it.
    fn open(&mut self) -> Result<()> {
        let (tab, painter) = (&mut self.tabs[0], &self.t.painter);
        let home = crate::bar::row::joined::tests::day(12);
        let panel = match self.part {
            Part::Pill => {
                tab.head(painter, &home, &mut self.t.icons)?;
                Panel::Home
            }
            Part::Status => {
                let network = status::Network { kind: status::NetworkKind::Wifi { bars: 4 }, internet: true, name: "Home".into() };
                tab.days(&home)?;
                tab.quick(painter, &Quick { sound: Some(('\u{E767}', 30)), outputs: &[], apps: None, screens: &[], state: Default::default(), network: &network, devices: &[], battery: None, known: true, leaving: false })?;
                Panel::Quick
            }
            Part::Clock => {
                tab.aside(painter, Panel::Month, &home, &mut self.t.icons)?;
                Panel::Month
            }
            _ => Panel::Widget(widget_of(self.part).unwrap()),
        };
        tab.open(Some(panel))?;
        if self.part == Part::Load { tab.busy(painter, &crate::feeds::load::Loads::made_up(|_| {}).history, &[]) } else { Ok(()) }
    }

    /// What the loop does at the end of a turn.
    fn settle(&mut self) -> Result<()> {
        let chosen = self.t.bar.chosen.clone();
        // (One list, as there: the bar is lent to it.)
        let spare = Screen::unseen(&self.t.engine, 10, 10, 1.0)?;
        let spare = Bar::new(&self.t.engine, &self.t.painter, &self.sound, spare, 0.0, &chosen)?;
        let mut bars = vec![std::mem::replace(&mut self.t.bar, spare)];
        bars.append(&mut self.tabs);
        let new = hooks::settle(&mut bars, (&self.t.engine, &self.t.painter, &self.sound))?;
        if new {
            Self::tell(&mut bars.iter_mut().collect::<Vec<_>>(), &self.t.painter, &mut self.t.icons)?;
            hooks::come(&mut bars)?;
        }
        self.tabs = bars.split_off(1);
        for tab in &self.tabs {
            assert!(unsafe { windows::Win32::UI::WindowsAndMessaging::IsWindowVisible(tab.screen.input()) }.as_bool(), "it takes the pointer");
        }
        self.t.bar = bars.remove(0);
        Ok(())
    }

    /// Pictures of it all, for somebody to look at.
    fn film(&mut self, what: &str, times: &[u64]) -> Result<()> {
        if std::env::var_os("LUMBAK_SHOTS").is_none() {
            return Ok(());
        }
        // (Under what dims the screen, as a desktop is.)
        let wall = self.t.wall.visual();
        wall.Parent()?.Children()?.Remove(wall)?;
        self.t.bar.screen.under(wall)?;
        let screens: Vec<&Screen> = std::iter::once(&self.t.bar.screen).chain(self.tabs.iter().map(|tab| &tab.screen)).collect();
        for (shot, ms) in lumbak_compose::shots(&self.t.painter, &screens, times)?.iter().zip(times) {
            shot.keep(&format!("hook-{}-{:02}-{what}-{ms:03}", self.name, self.shots)).map_err(windows::core::Error::from)?;
        }
        self.shots += 1;
        Ok(())
    }

    fn take(&mut self) -> Result<()> {
        let at = self.t.bar.shapes()[self.part as usize];
        let (x, y) = (at.x + at.w / 2.0, at.y + at.h / 2.0);
        self.t.bar.grasp(x, y);
        let (dx, dy) = self.t.bar.screen.edge.towards(-20.0);
        self.t.bar.haul_to(&self.t.painter, (x + dx, y + dy))?;
        self.film("taken", &[40])?;
        Ok(())
    }

    fn haul(&mut self, at: (f32, f32)) -> Result<()> {
        self.t.bar.haul_to(&self.t.painter, at)?;
        self.settle()
    }
}

/// Each time one is taken the edges it can go to are lit; and only the first times, until it has been hooked, is that said in words too.
#[test]
fn the_edges_are_lit_each_time_one_is_taken() -> Result<()> {
    for learnt in [0, hint::ENOUGH] {
        hint::LEARNT.set(learnt);
        let mut trial = Trial::new(Settings::default(), Part::Pill, &format!("edges-{learnt}"))?;
        trial.take()?;
        assert_eq!(trial.t.bar.hooks.hint.as_ref().map(hint::Hint::is), Some((learnt == 0, 3)));
        trial.film("lit", &[400])?;
        _ = trial.t.bar.let_go()?;
        assert!(trial.t.bar.hooks.hint.is_none());
    }
    hint::LEARNT.set(0);
    Ok(())
}

/// With the time in the tray's pill, it is seen there while that is dragged along the row, and where it is let go.
#[test]
fn the_time_stays_over_the_pill_it_is_in() -> Result<()> {
    for learnt in [0, hint::ENOUGH] {
        hint::LEARNT.set(learnt);
        let mut trial = Trial::new(Settings { clock_in_status: true, notifications: News::Clock, ..Settings::default() }, Part::Status, &format!("time-{learnt}"))?;
        let written = |trial: &Trial| -> Result<usize> {
            let (shot, at) = (lumbak_compose::shot(&trial.t.bar.screen, 600)?, trial.t.bar.clock.to());
            let across = |y| (at.x as i32..(at.x + at.w) as i32).map(move |x| (x, y));
            Ok((at.y as i32..(at.y + at.h) as i32).flat_map(across).filter(|(x, y)| shot.at(*x, *y)[..3].iter().all(|c| *c > 200)).count())
        };
        assert!(trial.t.bar.joined());
        let was = written(&trial)?;
        assert!(was > 40, "{was}");
        trial.take()?;
        _ = trial.t.bar.let_go()?;
        trial.settle()?;
        let now = written(&trial)?;
        assert!(now * 10 > was * 9, "{learnt}: {now} of {was}");
    }
    hint::LEARNT.set(0);
    Ok(())
}

/// The point near the middle of that edge.
fn near(edge: Edge) -> (f32, f32) {
    let (w, h) = (SIZE.0 as f32, SIZE.1 as f32);
    match edge {
        Edge::Bottom => (w / 2.0, h - 30.0),
        Edge::Top => (w / 2.0, 30.0),
        Edge::Left => (30.0, h / 2.0),
        Edge::Right => (w - 30.0, h / 2.0),
    }
}

/// Off the bar, onto each edge, from one to the next and back: it is against the edge, level with the grid, the bar has it no more,
/// and what it leaves behind is nothing.
fn there_and_back(part: Part, look: Style, glass: Kind, position: Edge) -> Result<()> {
    let mut trial = Trial::new(Settings { accent: lumbak_core::accent::Accent::parse("#A060F0"), corners: if look == Style::Base { 5 } else { 20 }, load_look: if look == Style::Base { lumbak_core::settings::ValueLook::Rings } else { Default::default() }, look, islands_glass: glass, position, clock_in_status: part == Part::Status && look == Style::Base, notifications: News::Clock, ..Settings::default() }, part, &format!("{part:?}-{look:?}-{glass:?}-{position:?}"))?;
    let own = trial.t.bar.shapes()[part as usize];
    trial.film("bar", &[500])?;
    trial.take()?;
    let mut first = true;
    for edge in Edge::ALL.into_iter().filter(|edge| *edge != position) {
        if !std::mem::take(&mut first) {
            // (Pulled off the edge it is at.)
            let tab = &trial.tabs[0];
            let from = tab.tab_at(part);
            assert!(tab.tab_holds(part));
            let at = (from.x + from.w / 2.0, from.y + from.h / 2.0);
            assert!(trial.t.bar.takes(&trial.t.painter, part, from, at)?);
            trial.tabs[0].is_given()?;
            trial.settle()?;
            assert_eq!((trial.tabs.len(), trial.tabs[0].tab_at(part)), (1, from), "by its edge it is still there");
        }
        trial.haul((SIZE.0 as f32 / 2.0, SIZE.1 as f32 / 2.0))?;
        assert!(trial.tabs.is_empty(), "in the middle it is in the hand");
        trial.film(&format!("to-{edge:?}"), &[30, 90, 350])?;
        let (x, y) = near(edge);
        let (dx, dy) = edge.towards(-140.0);
        trial.haul((x + dx, y + dy))?;
        trial.film(&format!("nears-{edge:?}"), &[400])?;
        let (along, _) = edge.pair((-250.0, -150.0));
        let first = if edge.stands() { (x, y - 150.0) } else { (x + along, y) };
        trial.haul(first)?;
        trial.film(&format!("sticks-{edge:?}"), &[20, 60, 110, 180, 400])?;
        let there = trial.tabs[0].tab_at(part);
        trial.haul((x, y))?;
        assert!(trial.tabs.len() == 1 && trial.tabs[0].tab_at(part) != there, "along its edge it is the same that goes");
        trial.film(&format!("along-{edge:?}"), &[60, 120, 400])?;
        let Some(Dropped::Hook(hook, _)) = trial.t.bar.let_go()? else { panic!("it hooks to {edge:?}") };
        assert_eq!((hook.edge, hook.place), (edge, hook::WHOLE / 2));
        trial.settle()?;
        assert_eq!(trial.tabs.len(), 1);
        let at = trial.tabs[0].tab_at(part);
        let on = trial.tabs[0].screen.lay(at);
        assert_eq!(on.y + on.h, trial.tabs[0].screen.deep(), "{look:?} {edge:?}: it is against its edge");
        assert!(trial.t.bar.is_off(part as usize) && on.w > 0.0);
        trial.open()?;
        trial.film(&format!("open-{edge:?}"), &[60, 700])?;
        let on = trial.tabs[0].screen.lay(trial.tabs[0].tab_at(part));
        assert_eq!(on.y + on.h, trial.tabs[0].screen.deep(), "{look:?} {edge:?}: its panel too");
        assert!(on.h > 100.0);
        let middle = (at.x + at.w / 2.0, at.y + at.h / 2.0);
        assert!(trial.tabs[0].on_row(middle), "{look:?} {edge:?}: a click where it was shuts it");
        trial.tabs[0].open(None)?;
        trial.film(&format!("shut-{edge:?}"), &[600])?;
        assert_eq!(trial.tabs[0].tab_at(part), at);
    }
    let tab = &trial.tabs[0];
    let from = tab.tab_at(part);
    assert!(trial.t.bar.takes(&trial.t.painter, part, from, (from.x, from.y))?);
    trial.tabs[0].is_given()?;
    trial.haul((own.x + own.w / 2.0, own.y + own.h / 2.0))?;
    trial.film("back-in-hand", &[250])?;
    assert!(matches!(trial.t.bar.let_go()?, Some(Dropped::Part(..))));
    trial.settle()?;
    trial.film("back", &[700])?;
    assert!(trial.tabs.is_empty() && trial.t.bar.chosen.hooks.is_empty() && !trial.t.bar.is_off(part as usize));
    assert_eq!(trial.t.bar.shapes()[part as usize], own);
    Ok(())
}

#[test]
fn a_widget_goes_from_edge_to_edge_and_back() -> Result<()> {
    there_and_back(Part::Load, Style::Islands, Kind::Blur, Edge::Bottom)
}

#[test]
fn so_does_the_main_pill() -> Result<()> {
    there_and_back(Part::Pill, Style::Islands, Kind::Blur, Edge::Bottom)?;
    there_and_back(Part::Pill, Style::Base, Kind::Blur, Edge::Left)
}

#[test]
fn so_does_the_tray_with_the_time_or_without() -> Result<()> {
    there_and_back(Part::Status, Style::Islands, Kind::Blur, Edge::Bottom)?;
    there_and_back(Part::Status, Style::Base, Kind::Blur, Edge::Bottom)
}

#[test]
fn and_the_clock() -> Result<()> {
    there_and_back(Part::Clock, Style::Islands, Kind::Blur, Edge::Bottom)?;
    there_and_back(Part::Clock, Style::Islands, Kind::Blur, Edge::Right)
}

/// Of a bar as Windows has it they leave it too, and are as round as that is.
#[test]
fn and_of_a_bar_as_windows_has_it() -> Result<()> {
    there_and_back(Part::Load, Style::Windows10, Kind::Blur, Edge::Bottom)?;
    there_and_back(Part::Load, Style::Windows7, Kind::Blur, Edge::Bottom)?;
    there_and_back(Part::Clock, Style::Windows81, Kind::Blur, Edge::Top)?;
    there_and_back(Part::Status, Style::Windows10, Kind::Blur, Edge::Bottom)
}

#[test]
fn and_from_one_bar() -> Result<()> {
    there_and_back(Part::Load, Style::Base, Kind::Blur, Edge::Bottom)
}

#[test]
fn and_from_a_side() -> Result<()> {
    there_and_back(Part::Load, Style::Islands, Kind::Liquid, Edge::Left)
}

fn hook(part: Part, edge: Edge, section: u8) -> Hook {
    Hook { part, edge, place: hook::middle(section, 5) }
}

/// Along its edge, where each is: no one is over another, nor past the ends.
fn apart(tab: &Bar) -> Vec<(Part, f32, f32)> {
    let spots = tab.spots_of();
    assert!(spots.windows(2).all(|two| two[0].end() <= two[1].from), "{spots:?}");
    assert!(spots.first().is_none_or(|one| one.from >= 0.0) && spots.last().is_none_or(|one| one.end() <= tab.screen.long()), "{spots:?}");
    spots.iter().map(|spot| (spot.hook.part, spot.from, spot.end())).collect()
}

/// Hooked beside each other they never are over one another, at any edge and with any of them; those of one section are one piece.
#[test]
fn none_is_over_another_and_a_section_is_one_piece() -> Result<()> {
    for edge in [Edge::Top, Edge::Left, Edge::Right] {
        let hooks = vec![hook(Part::Status, edge, 2), hook(Part::Pill, edge, 3), hook(Part::Clock, edge, 2), hook(Part::Load, edge, 2)];
        let mut trial = Trial::new(Settings { hooks, ..Settings::default() }, Part::Load, &format!("together-{edge:?}"))?;
        assert_eq!(trial.tabs.len(), 1, "one for each edge");
        let there = apart(&trial.tabs[0]);
        assert_eq!(there.iter().map(|one| one.0).collect::<Vec<_>>(), [Part::Status, Part::Clock, Part::Load, Part::Pill]);
        let near = trial.t.bar.px(TOGETHER);
        assert!(there[1].1 - there[0].2 <= near + 1.0 && there[2].1 - there[1].2 <= near + 1.0 && there[3].1 - there[2].2 >= trial.t.bar.px(APART) - 1.0, "{there:?}");
        let tab = |trial: &Trial| (trial.tabs[0].tab().unwrap().grounds.len(), trial.tabs[0].tab().unwrap().shed);
        let (grounds, shed) = tab(&trial);
        assert!(grounds == 1 && shed[Part::Load as usize] && shed[Part::Clock as usize] && !shed[Part::Pill as usize]);
        trial.film("there", &[600])?;
        // What says what a thing is comes out of it, and isn't over it.
        let tab = &trial.tabs[0];
        for on in [Hit::System, Hit::Clock, Hit::Pill, Hit::Widget(Widget::Load)] {
            let tip = tab.screen.lay(tab.peek_at(on, (90.0, 28.0, 8.0)));
            assert!(tip.y + tip.h <= tab.screen.deep() - tab.px(tab.high()) && tip.y > 0.0, "{edge:?}: {tip:?}");
        }
        // Its panel is all of the piece; and what is one with it is back after.
        let shut = trial.tabs[0].shapes();
        trial.open()?;
        trial.film("open", &[60, 700])?;
        let ground = trial.tabs[0].tab().unwrap().grounds[0].1.to();
        assert_eq!(ground, trial.tabs[0].tab_at(Part::Load));
        assert!(trial.tabs[0].run(trial.tabs[0].tab_at(Part::Clock)).1 == 0.0);
        trial.tabs[0].open(None)?;
        assert_eq!(trial.tabs[0].shapes(), shut);
        trial.film("shut", &[80, 600])?;
    }
    Ok(())
}

/// One taken onto another is one with it, before it or after as the pointer is; and it comes out of it again.
#[test]
fn one_let_go_on_another_is_joined_to_it() -> Result<()> {
    let mut trial = Trial::new(Settings { hooks: vec![hook(Part::Status, Edge::Right, 2)], ..Settings::default() }, Part::Load, "joins")?;
    let (w, h) = (SIZE.0 as f32, SIZE.1 as f32);
    trial.take()?;
    trial.haul((w / 2.0, h / 2.0))?;
    let on = trial.tabs[0].tab_at(Part::Status);
    for (y, order) in [(on.y + 8.0, [Part::Load, Part::Status]), (on.y + on.h + 30.0, [Part::Status, Part::Load])] {
        trial.haul((w - 30.0, y))?;
        trial.film("on-it", &[60, 140, 500])?;
        for _ in 0..4 {
            trial.haul((w - 30.0, y))?;
            assert_eq!(apart(&trial.tabs[0]).iter().map(|one| one.0).collect::<Vec<_>>(), order, "it stays, with the pointer still");
        }
    }
    let Some(Dropped::Hook(to, before)) = trial.t.bar.let_go()? else { panic!("it is hooked") };
    assert_eq!((to, before), (hook(Part::Load, Edge::Right, 2), None));
    trial.settle()?;
    assert_eq!(trial.t.bar.chosen.hooks.iter().map(|hook| hook.part).collect::<Vec<_>>(), [Part::Status, Part::Load]);
    assert_eq!(trial.tabs[0].tab().unwrap().grounds.len(), 1);
    let from = trial.tabs[0].tab_at(Part::Load);
    assert!(trial.t.bar.takes(&trial.t.painter, Part::Load, from, (from.x + 5.0, from.y + 5.0))?);
    trial.tabs[0].is_given()?;
    trial.settle()?;
    assert_eq!(trial.tabs[0].tab_at(Part::Load), from);
    trial.haul((w / 2.0, h / 2.0))?;
    trial.film("out-of-it", &[60, 400])?;
    assert!(trial.tabs[0].tab().unwrap().grounds.is_empty() && !trial.tabs[0].tab_holds(Part::Load) && trial.tabs[0].tab_at(Part::Status) == on);
    Ok(())
}

/// At the edge that faces the bar's they may be on a bar too: from end to end, with its strip; and no longer.
#[test]
fn what_faces_the_bar_may_be_on_a_bar_too() -> Result<()> {
    for (look, corners) in [(Style::Base, 5), (Style::Islands, 20), (Style::Windows10, 20)] {
        for position in [Edge::Bottom, Edge::Top] {
            let to = position.across();
            let hooks = vec![hook(Part::Load, to, 0), hook(Part::Pill, to, 2), hook(Part::Status, to, 4), hook(Part::Clock, to, 4)];
            let mut trial = Trial::new(Settings { look, corners, position, hooks, ..Settings::default() }, Part::Load, &format!("far-{look:?}-{position:?}"))?;
            trial.film("before", &[500])?;
            // The button, while the pointer is on them; and it stays on the way to it.
            let on = trial.tabs[0].tab_at(Part::Load);
            trial.tabs[0].point(Some((on.x + on.w / 2.0, on.y + on.h / 2.0)))?;
            trial.film("offer", &[60, 500])?;
            let reach = trial.tabs[0].offer_reach().expect("it is offered");
            let way = (on.x + on.w + 2.0, on.y + on.h / 2.0);
            assert!(reach.has(way.0, way.1) && trial.tabs[0].hit(way.0, way.1) != Some(Hit::Far));
            trial.tabs[0].point(Some(way))?;
            let button = (reach.x + reach.w - 20.0, reach.y + reach.h / 2.0);
            trial.tabs[0].point(Some(button))?;
            assert!(trial.tabs[0].hit(button.0, button.1) == Some(Hit::Far));
            trial.tabs[0].point(None)?;
            assert!(trial.tabs[0].offer_reach().is_none());

            let far = Settings { far_bar: true, ..trial.t.bar.chosen.clone() };
            trial.t.bar.set(&far)?;
            trial.settle()?;
            trial.film("made", &[40, 120, 600])?;
            assert_eq!((trial.tabs.len(), trial.tabs[0].tab_edge()), (1, Some((to, true))));
            let (tab, long) = (&trial.tabs[0], trial.t.bar.screen.long());
            let there = apart(tab);
            let air = if look == Style::Islands { tab.px(GAP) } else { 0.0 };
            assert!(there[0].1 == air && there.last().unwrap().2 == long - air && tab.thickness() == trial.t.bar.thickness().max(tab.px(tab.high()) as i32), "{look:?}: {there:?}");
            assert!(tab.base.is_some() == (look != Style::Islands) && tab.offer_reach().is_none());
            trial.open()?;
            trial.film("open", &[700])?;
            trial.tabs[0].open(None)?;
            let near = Settings { far_bar: false, ..trial.t.bar.chosen.clone() };
            trial.t.bar.set(&near)?;
            trial.settle()?;
            trial.film("unmade", &[60, 600])?;
            assert_eq!((trial.tabs.len(), trial.tabs[0].tab_edge()), (1, Some((to, false))));
        }
    }
    Ok(())
}

/// Esc with it in the hand leaves everything as it was, and with the bar locked it can't be taken.
#[test]
fn it_goes_back_with_esc_and_stays_when_locked() -> Result<()> {
    let mut trial = Trial::new(Settings::default(), Part::Load, "esc")?;
    let own = trial.t.bar.shapes()[Part::Load as usize];
    trial.take()?;
    trial.haul(near(Edge::Right))?;
    assert!(trial.t.bar.is_gone(Part::Load));
    trial.t.bar.hand_back()?;
    assert_eq!((trial.t.bar.shapes()[Part::Load as usize], trial.t.bar.chosen.hooks.len()), (own, 0));
    trial.t.bar.let_go()?;
    let hook = Hook { part: Part::Load, edge: Edge::Right, place: 3000 };
    let locked = Settings { lock_bar: true, hooks: vec![hook], ..trial.t.bar.chosen.clone() };
    trial.t.bar.set(&locked)?;
    trial.settle()?;
    assert_eq!(trial.tabs[0].spots_of()[0].hook, trial.t.bar.chosen.hooked(Part::Load).unwrap());
    let from = trial.tabs[0].tab_at(Part::Load);
    assert!(!trial.t.bar.takes(&trial.t.painter, Part::Load, from, (from.x, from.y))?);
    Ok(())
}
