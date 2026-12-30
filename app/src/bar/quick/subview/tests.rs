use super::super::tests::told;
use super::*;
use crate::bar::seen::{Seen, looked_at};
use lumbak_core::devices::{Device, Kind as DeviceKind};
use lumbak_core::settings::{Look, Settings};
use lumbak_core::sounds;
use lumbak_platform::sessions::App;

const OURS: [Look; 2] = [Look::Islands, Look::Base];

pub(super) fn has(bar: &Bar, spot: Spot) -> bool {
    bar.quick.spots.iter().any(|(_, s)| *s == spot)
}

/// Where the middle of that is on the screen's window.
pub(super) fn at(bar: &Bar, spot: Spot) -> Option<(f32, f32)> {
    let panel = bar.panel_at(Panel::Quick);
    bar.quick.spots.iter().find(|(_, s)| *s == spot).map(|(at, _)| (panel.x + at.x + at.w / 2.0, panel.y + at.y + at.h / 2.0))
}

#[test]
fn one_takes_the_place_of_the_rest_and_back_it_is_as_it_was() -> Result<()> {
    told(&Settings::default(), |bar, tell| {
        let before = (bar.quick.size.1, bar.quick.spots.len());
        for tile in Tile::WIDE {
            bar.quick_view(tile);
            tell(bar)?;
            bar.quick_is_sound("in a subview");
            assert!(bar.viewing() && bar.quick.parts.iter().all(|p| p.new && p.key.tile().is_none()), "{tile:?}");
            // Its switch is what the tile does; and the sound's and the power's have nothing to switch.
            assert_eq!(has(bar, Spot::Tile(tile)), matches!(tile, Tile::Network | Tile::Bluetooth), "{tile:?}");
            // Told again nothing is new.
            tell(bar)?;
            assert!(bar.quick.parts.iter().all(|p| !p.new), "{tile:?}");
            bar.quick_back();
            tell(bar)?;
            assert!((bar.quick.size.1, bar.quick.spots.len()) == before && bar.quick.body.is_none(), "{tile:?}");
        }
        Ok(())
    })
}

#[test]
fn the_sounds_has_where_it_goes_and_each_app() -> Result<()> {
    told(&Settings::default(), |bar, tell| {
        // (Known from when the panel opens, for it to come whole.)
        assert!(bar.mixing());
        bar.quick_view(Tile::Sound);
        tell(bar)?;
        assert!(bar.mixing());
        for spot in [4, 1, 2].into_iter().flat_map(|id| [Spot::App(id), Spot::Hush(id)]).chain([Spot::Output(0), Spot::Output(1), Spot::Go(MIXER)]) {
            assert!(has(bar, spot), "{spot:?}");
        }
        // It ends with the panel, which opens at the first view.
        bar.open(None)?;
        assert!(!bar.mixing() && !bar.viewing());
        tell(bar)?;
        assert!(has(bar, Spot::Volume) && !has(bar, Spot::Back));
        Ok(())
    })
}

#[test]
fn in_the_edit_mode_there_is_none_and_what_the_pc_lacks_has_none() -> Result<()> {
    told(&Settings::default(), |bar, tell| {
        bar.quick_view(Tile::Sound);
        bar.quick_edit(true);
        tell(bar)?;
        assert!(!bar.viewing() && bar.editing());
        bar.quick_edit(false);
        // (No battery in it: its page is Windows'.)
        bar.quick_view(Tile::Saver);
        tell(bar)?;
        assert!(!bar.viewing());
        Ok(())
    })
}

/// What a made-up laptop has, with so many apps with a sound.
pub fn tell(t: &mut Seen, apps: usize) -> Result<()> {
    let names = ["A player", "A game", "A browser with a very long made-up name indeed", "Calls", "Radio", "Videos", "Alarm", "Recorder"];
    let apps: Vec<Playing> = (0..apps).map(|n| Playing { id: n as isize, app: Arc::new(App { app: Seen::app(n % 5), name: names[n % 8].into(), icon: None }), sound: sounds::Sound { level: 0.2 + 0.1 * n as f32, muted: n == 1 } }).collect();
    let network = Network { kind: NetworkKind::Wifi { bars: 4 }, internet: true, name: "Home".into() };
    let state = State { wifi: Some(true), bluetooth: Some(true), quiet: Some(false), dark: Some(true), awake: false, mode: Some(Mode::Balanced), sound: true, battery: true };
    let outputs = [("a", "Speakers (Made up)", true), ("b", "Headphones (Made up)", false), ("c", "A television with a very long made-up name indeed", false)];
    let devices = ["Made-up mouse".to_string(), "Made-up headphones".into()];
    t.bar.quick(&t.painter, &Quick { sound: Some(('\u{E767}', 30)), outputs: &outputs, apps: Some(&apps), screens: &[("0", "Screen", 70)], state, network: &network, devices: &devices, battery: Some(Battery { percent: 80, charging: false, plugged: false }), known: true, leaving: false })
}

/// With the three widgets' tiles, and none of them on the bar.
pub fn chosen(look: Look, position: Edge) -> Settings {
    Settings { look, position, quick_small: vec![Tile::Quiet, Tile::Load, Tile::Ai, Tile::Devices], widgets: Vec::new(), ..Settings::default() }
}

pub fn open(chosen: Settings, scale: f32, size: (i32, i32)) -> Result<Seen> {
    let mut t = Seen::on(chosen, scale, size)?;
    t.bar.say(&Face::Idle(pill::Greeting::Morning), &mut t.icons, None)?;
    tell(&mut t, 3)?;
    t.bar.open(Some(Panel::Quick))?;
    tell(&mut t, 3)?;
    Ok(t)
}

/// Each widget with something to say, as its reader's loop tells it.
fn told_widgets(t: &mut Seen) -> Result<()> {
    let loads = crate::feeds::load::Loads::made_up(|_| {});
    t.bar.busy(&t.painter, &loads.history, &[])?;
    let device = |name: &str, kind, battery, charging| Device { name: name.into(), kind, battery: Some(battery), charging, approx: false };
    t.bar.devices(&t.painter, &[device("Made-up mouse", DeviceKind::Mouse, 12, false), device("Made-up keyboard", DeviceKind::Keyboard, 64, false), device("Made-up headphones", DeviceKind::Audio, 90, true)])
}

/// In a panel lower than all it has, it rolls to its end and no further, and only what shows can be clicked.
#[test]
fn a_long_one_rolls() -> Result<()> {
    for look in OURS {
        for position in [Edge::Bottom, Edge::Top, Edge::Left] {
            let mut t = open(chosen(look, position), 1.0, (1000, 520))?;
            t.bar.quick_view(Tile::Sound);
            tell(&mut t, 8)?;
            t.bar.quick_is_sound("a long one");
            assert!(has(&t.bar, Spot::Output(0)) && !has(&t.bar, Spot::App(7)) && !has(&t.bar, Spot::Go(MIXER)));
            looked_at(&t, &format!("sub-long-{look:?}-{position:?}"))?;
            let panel = t.bar.panel_at(Panel::Quick);
            let middle = (panel.x + panel.w / 2.0, panel.y + panel.h / 2.0);
            for _ in 0..12 {
                assert!(t.bar.quick_rolls(&t.painter, middle, -1.0)?);
            }
            t.bar.quick_is_sound("rolled");
            assert!(!has(&t.bar, Spot::Output(0)) && has(&t.bar, Spot::App(7)) && has(&t.bar, Spot::Go(MIXER)) && has(&t.bar, Spot::Back));
            looked_at(&t, &format!("sub-rolled-{look:?}-{position:?}"))?;
            // Outside it nothing rolls; and with fewer there is nothing to roll, and it is back at its top.
            assert!(!t.bar.quick_rolls(&t.painter, (2.0, 2.0), 1.0)?);
            tell(&mut t, 0)?;
            assert!(!t.bar.quick_rolls(&t.painter, middle, -1.0)? && has(&t.bar, Spot::Output(0)));
        }
    }
    Ok(())
}

/// On every edge and size the panel stays on the screen, with its side against the bar where it was.
#[test]
fn it_is_on_the_screen_whatever_its_height() -> Result<()> {
    for look in OURS {
        for (position, scale) in [(Edge::Bottom, 1.0), (Edge::Top, 1.25), (Edge::Left, 1.5), (Edge::Right, 1.0), (Edge::Bottom, 1.5)] {
            let mut t = open(chosen(look, position), scale, (1300, 900))?;
            let side = |at: Shape| match position {
                Edge::Bottom => at.y + at.h,
                Edge::Top => at.y,
                Edge::Left => at.x,
                Edge::Right => at.x + at.w,
            };
            let was = t.bar.panel_at(Panel::Quick);
            for tile in Tile::WIDE.into_iter().chain([Tile::Load, Tile::Devices]) {
                t.bar.quick_view(tile);
                tell(&mut t, 3)?;
                told_widgets(&mut t)?;
                let now = t.bar.panel_at(Panel::Quick);
                assert!(now.w == was.w && side(now) == side(was) && now.y >= 0.0 && now.y + now.h <= 900.0, "{look:?} {position:?} {tile:?}: {now:?}");
                t.bar.quick_is_sound("on an edge");
                // (Each picture takes a second: every one at the bottom, and the longest on the rest.)
                if (position, scale) == (Edge::Bottom, 1.0) || tile == Tile::Sound {
                    looked_at(&t, &format!("sub-{look:?}-{position:?}-{}-{tile:?}", scale * 100.0))?;
                }
            }
            t.bar.quick_back();
            tell(&mut t, 3)?;
            assert_eq!(t.bar.panel_at(Panel::Quick).h, was.h);
            looked_at(&t, &format!("sub-{look:?}-{position:?}-{}-back", scale * 100.0))?;
        }
    }
    Ok(())
}

/// A widget that isn't on the bar has its own panel's lines there, and is read only while they show.
#[test]
fn a_widgets_panel_is_told_there_and_only_while_it_shows() -> Result<()> {
    let mut t = open(chosen(Look::Islands, Edge::Bottom), 1.0, (1000, 1000))?;
    // (The load and the peripherals are read from when the panel opens, for them to be known; who has a plan is asked only then.)
    let ahead = [true, false, true, false];
    assert!(t.bar.widgets_seen() == ahead && t.bar.subview_due().is_none());
    for (n, tile) in [Tile::Load, Tile::Ai, Tile::Devices].into_iter().enumerate() {
        let widget = tile.widget().unwrap();
        t.bar.quick_view(tile);
        tell(&mut t, 3)?;
        assert_eq!(t.bar.widgets_seen(), [0, 1, 2, 3].map(|i| i == n || ahead[i]));
        assert_eq!((t.bar.subview_due(), t.bar.subview_due()), (Some(widget), None));
        let low = t.bar.quick.size.1;
        told_widgets(&mut t)?;
        let usage = crate::feeds::ai::made_up_plans();
        t.bar.plans(&t.painter, &usage, &[], None, 0)?;
        assert!(t.bar.quick.size.1 > low, "{tile:?}");
        looked_at(&t, &format!("sub-widget-{tile:?}"))?;
        // Its button is that of the widget's panel, and it isn't on the bar for this.
        let (x, y) = at(&t.bar, Spot::Head(widget)).unwrap();
        assert!(t.bar.hit(x, y).map(|hit| t.bar.meant(hit)) == Some(button_of(widget).0) && t.bar.widget_size(widget).0 == 0.0);
        t.bar.quick_back();
        assert_eq!(t.bar.widgets_seen(), ahead);
        tell(&mut t, 3)?;
    }
    // Nor once the panel is shut.
    t.bar.quick_view(Tile::Load);
    tell(&mut t, 3)?;
    t.bar.open(None)?;
    assert_eq!(t.bar.widgets_seen(), [false; 4]);
    Ok(())
}

/// With nothing read yet it says so, and with nothing chosen why.
#[test]
fn with_nothing_to_tell_it_says_why() -> Result<()> {
    crate::lang::choose(lumbak_core::settings::Language::En);
    // With no AI, or none signed in, there is a button too, to the settings' page.
    let _alone = crate::feeds::ai::alone();
    for (language, ..) in crate::lang::measured() {
        crate::lang::choose(language);
        let mut t = open(Settings { ai_providers: Vec::new(), ..chosen(Look::Islands, Edge::Bottom) }, 1.0, (1000, 700))?;
        t.bar.quick_view(Tile::Ai);
        tell(&mut t, 3)?;
        t.bar.plans(&t.painter, &[], &[], None, 0)?;
        let (x, y) = at(&t.bar, Spot::Connect).unwrap();
        assert!(matches!(t.bar.hit(x, y), Some(Hit::Quick(Spot::Connect, _))) && crate::acts::quick::closes(Spot::Connect));
        looked_at(&t, &format!("sub-no-ai-{language:?}"))?;
        // One that tells of itself takes its place.
        t.bar.plans(&t.painter, &crate::feeds::ai::made_up_plans(), &[], None, 0)?;
        assert!(!has(&t.bar, Spot::Connect));
    }
    crate::lang::choose(lumbak_core::settings::Language::En);
    for (name, chosen, says) in [("reading", chosen(Look::Islands, Edge::Bottom), "Reading…"), ("none", Settings { load_values: Vec::new(), ..chosen(Look::Islands, Edge::Bottom) }, "Nothing to show: turn on one of its values.")] {
        let mut t = open(chosen, 1.0, (1000, 700))?;
        t.bar.quick_view(Tile::Load);
        tell(&mut t, 3)?;
        t.bar.busy(&t.painter, &lumbak_core::load::History::default(), &[])?;
        let Some(Body { content: Content::Lines(_, _, Some((note, _))), .. }) = &t.bar.quick.body else { panic!("{name}") };
        assert_eq!(*note, says);
        looked_at(&t, &format!("sub-{name}"))?;
    }
    Ok(())
}

/// With the clock in the pill the month leaves with the first view, and comes back with it; and a subview ends as near its foot as
/// at its sides.
#[test]
fn the_month_leaves_with_the_first_view() -> Result<()> {
    for look in OURS {
        for position in [Edge::Bottom, Edge::Top, Edge::Right] {
            let mut t = Seen::on(Settings { clock_in_status: true, calendar_on_clock: true, ..chosen(look, position) }, 1.0, (1000, 1000))?;
            t.bar.say(&Face::Idle(pill::Greeting::Morning), &mut t.icons, None)?;
            t.bar.days(&crate::bar::row::joined::tests::day(12))?;
            tell(&mut t, 3)?;
            t.bar.open(Some(Panel::Quick))?;
            tell(&mut t, 3)?;
            let (was, had) = (t.bar.panel_at(Panel::Quick), has(&t.bar, Spot::Fold));
            assert!(had);
            looked_at(&t, &format!("sub-joined-{look:?}-{position:?}-first"))?;
            t.bar.quick_view(Tile::Sound);
            tell(&mut t, 3)?;
            assert!(!has(&t.bar, Spot::Fold) && !has(&t.bar, Spot::Later));
            let panel = t.bar.panel_at(Panel::Quick);
            let end = t.bar.quick.spots.iter().map(|(at, _)| at.y + at.h).fold(0.0, f32::max);
            assert!(end <= panel.h - EDGE && end > panel.h - 2.0 * EDGE, "{look:?} {position:?}");
            looked_at(&t, &format!("sub-joined-{look:?}-{position:?}"))?;
            t.bar.quick_back();
            tell(&mut t, 3)?;
            assert!(has(&t.bar, Spot::Fold) && t.bar.panel_at(Panel::Quick) == was);
        }
    }
    Ok(())
}

/// Every name in a head, beside its switch or its button, and every row has the room it takes, in each language.
#[test]
fn no_word_is_cut() -> Result<()> {
    for language in crate::lang::measured().into_iter().map(|l| l.0) {
        crate::lang::choose(language);
        told(&Settings::default(), |bar, _| {
            let q = Quick { apps: Some(&[]), sound: Some((' ', 0)), outputs: &[], screens: &[], state: State { wifi: Some(true), bluetooth: Some(true), mode: Some(Mode::Balanced), sound: true, ..State::default() }, network: &Network::default(), devices: &[], battery: None, known: true, leaving: false };
            let inner = WIDE - 2.0 * EDGE;
            for tile in Tile::ALL.map(|(tile, _)| tile).into_iter().filter(|tile| q.state.views(*tile)) {
                let head = head(tile, &q);
                let ends = match head.aside {
                    Aside::Nothing => 0.0,
                    Aside::Switch(_) => SWITCH.0,
                    Aside::Button(..) => 34.0,
                };
                let (sign, name) = (bar.glyph.measure(&head.sign)?.0, bar.title.measure(&head.name)?.0);
                assert!(crate::lang::fits(&head.name, SIGN + sign + 3.0 + 2.0 * NEAR + name + ends, inner), "{}", head.name);
                for item in items(tile, &q) {
                    match item {
                        Item::Over(what) => assert!(crate::lang::fits(what, bar.dim.measure(what)?.0, inner), "{what}"),
                        Item::Row(row) => assert!(bar.face.measure(&row.name)?.0 <= inner - 12.0 - 40.0, "{}", row.name),
                        Item::App(_) => {}
                    }
                }
            }
            Ok(())
        })?;
    }
    crate::lang::choose(lumbak_core::settings::Language::En);
    Ok(())
}
