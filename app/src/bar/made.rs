//! A bar made: all its parts, in their places under the edge of the screen.
use super::*;

impl Bar {
    /// A bar of the look there is in `chosen`, for as long as it lives.
    pub fn new(engine: &Engine, painter: &Painter, sound: &Sound, screen: Screen, lift: f32, chosen: &lumbak_core::settings::Settings) -> Result<Self> {
        let scale = screen.scale;
        let px = move |v: f32| (v * scale).round();
        titles::forget(screen.input());
        let (size, edge) = (chosen.buttons(), screen.edge);
        let skin = skin::Skin::of(chosen.look, size);
        let (is_flat, is_base) = (skin.is_some(), chosen.look == lumbak_core::settings::Look::Base);
        let high = chosen.strip.map_or_else(|| standing::high(skin, is_base, edge.stands()), mac::high);
        // (What it has along the bar, and across it.)
        let sized = |along: f32, across: f32| {
            let (w, h) = edge.pair((along, across));
            Surface::new(painter, w as u32, h as u32)
        };
        // (Windows 10 writes with the typeface before Windows 11's.)
        let written = |size, weight, colour| if is_flat { Text::named(painter, "Segoe UI", size, weight, colour) } else { Text::new(painter, size, weight, colour) };
        let pens = if edge.stands() { Some(standing::Pens::new(written(px(standing::LITTLE), 400, WHITE)?)) } else { None };
        let face = written(px(13.0), 600, WHITE)?;
        let dim = written(px(12.5), 400, Color { A: 168, ..WHITE })?;
        let letter = written(px(14.0), 600, WHITE)?;
        let (w, h) = face.measure("00:00")?;
        let time = Surface::new(painter, w as u32 + 2, h as u32)?;
        let light = |slot: f32| -> Result<Surface> {
            let light = sized(px(slot - 4.0), px(high - 8.0))?;
            light.paint(|dc| fill(dc, Shape::of(light.size().0 as f32, light.size().1 as f32, px(16.0)), Color { A: 30, ..WHITE }))?;
            light.visual().SetOpacity(0.0)?;
            Ok(light)
        };
        let slot = if chosen.strip.is_some() { mac::SLOT } else { flat::OURS[size as usize].0 };
        let (light, held) = (light(slot)?, light(slot)?);
        let flags = [Surface::new(painter, 1, 1)?, Surface::new(painter, 1, 1)?];

        let nowhere = Shape::of(1.0, 1.0, 0.0);
        // On one bar only the ground is glass: these are boxes on it.
        let glass = |screen: &Screen, at| if is_flat || is_base { Glass::bare(engine, screen, at) } else { Glass::new(engine, screen, at, if chosen.strip.is_some() { mac::CLEAR } else { TINT }) };
        let none = || glass(&screen, nowhere);
        let (pill, apps, status, clock) = (none()?, none()?, none()?, none()?);
        let flat = skin.map(|skin| flat::Flat::new(engine, painter, &screen, skin)).transpose()?;
        let base = if is_base { Some(base::Base::new(engine, painter, &screen, chosen.strip.is_none())?) } else { None };
        let lift = if is_flat || is_base { lift - MARGIN } else { lift };
        let shown = || widget::Shown::new(painter, scale, none()?);
        let widgets = [shown()?, shown()?, shown()?, shown()?, shown()?];
        let news = widget::notes::Notes::new(painter, scale, edge.pair((1.0, px(high))))?;
        let faces = [sized(1.0, px(high))?, sized(1.0, px(high))?];
        let (signs, glyph) = (sized(1.0, px(high))?, if is_flat { Text::named(painter, flat::ICONS, px(GLYPH), 400, WHITE)? } else { Text::glyphs(painter, px(GLYPH), WHITE)? });
        let tray = match &flat {
            // (At a side it has two of them beside each other.)
            Some(f) => drawer::Tray::new(painter, (&f.arrow, f.skin.arrow.0), (f.skin.sizes.cell, high), if edge.stands() { 2 } else { 1 }, scale, edge)?,
            None => drawer::Tray::new(painter, (&glyph.tinted(Color { A: 200, ..WHITE }), if chosen.strip.is_some() { drawer::UNFOLD } else { drawer::ARROW }), (if chosen.strip.is_some() { mac::CELL } else { CELL }, high), 1, scale, edge)?,
        };
        let slide = if is_flat { None } else { Some(Rc::new(Slide::new(painter, &screen)?)) };
        let (home, dates, quick) = (home::Pieces::new(painter, scale)?, home::Pieces::new(painter, scale)?, quick::Pieces::new(painter, scale, is_flat)?);
        let music = music::Music::new(painter, sound, scale, chosen.strip == Some(lumbak_core::mac::Strip::Menu))?;
        let loud = loud::Loud::new(painter, &face, scale, px(high), edge, accent::LIVE)?;
        let asked = resume::Asked::new(painter, scale, px(high))?;
        let (title, big) = (written(px(19.0), 600, WHITE)?, written(px(30.0), 600, WHITE)?);
        let mac = chosen.strip.map(|strip| mac::Mac::new(painter, strip, scale, edge)).transpose()?;
        let mut bar = Bar { mac, size, chosen: Default::default(), zones: None, peek: None, gaze: None, flying: None, menu: None, start: None, ten: None, eight: None, pad: None, seven: None, drops: None, screen, pill, faces, said: None, music, loud, asked, stale: false, tint: accent::now(), home, dates, choosing: false, gauges: Default::default(), quick, open: None, draft: None, drafts: Vec::new(), notice: None, pointer: None, spots: Vec::new(), title, dim, big, apps, status, clock, widgets, button: None, page: 0, pages: 1, light, held, holds: None, flags, start_own: None, seat: px(PAD), signed: None, tiles: Vec::new(), shown: Vec::new(), marks: Vec::new(), worn: Vec::new(), waits: false, folding: Default::default(), signs, tray, system: String::new(), glyph, time, face, letter, hot: None, begun: Vec::new(), look: Look::Glass, lent: false, docked: false, pressed: None, lift, player: None, afloat: None, away: away::Away::default(), pens, flat, base, boards: Default::default(), risen: Default::default(), hand: None, starts: Default::default(), grips: Vec::new(), fit: Default::default(), slide, wish: 0.0, front: None, veiled: false, framed: None, plain: false, untold: false, days: Default::default(), kept: false, steps: Vec::new(), talk: Default::default(), news, joint: joined::Joint::new(painter)?, hooks: Default::default(), gone: Vec::new(), guest: None };
        // Made where they belong but under the edge of the screen: they come up from there.
        let below = |at: Shape| bar.screen.turn(Shape { y: bar.screen.deep() + px(8.0), ..bar.screen.lay(at) });
        // (A widget with nothing to tell yet waits there already; on a flat bar, in its place.)
        let row = bar.shapes();
        let [_, pill, apps, status, clock, ..] = row.map(below);
        for (widget, _) in Widget::ALL {
            let at = row[widget.part() as usize];
            bar.widgets[widget as usize].glass = glass(&bar.screen, if is_flat { below(at) } else { at })?;
        }
        bar.pill = glass(&bar.screen, pill)?;
        for face in &bar.faces {
            face.visual().SetOpacity(0.0)?;
            bar.pill.hold(face.visual())?;
            bar.news.lean.rests(&bar.pill, face.visual())?;
        }
        bar.music.on(&bar.pill, px(high))?;
        bar.loud.on(&bar.pill, px(high))?;
        bar.asked.on(&bar.pill, px(high), px(resume::RING))?;
        bar.apps = glass(&bar.screen, apps)?;
        bar.status = glass(&bar.screen, status)?;
        bar.clock = glass(&bar.screen, clock)?;
        bar.tray.on(&bar.status, &bar.signs, px(high))?;
        bar.joint.on(&bar.tray)?;
        if let Some(slide) = &bar.slide {
            bar.glasses().into_iter().try_for_each(|glass| glass.ride(slide))?;
        }
        // (The panels that are glasses of their own are made when they open.)
        if !bar.apart() {
            Widget::ALL.into_iter().try_for_each(|(w, _)| bar.stand_of(w).on(&bar.widgets[w as usize].glass))?;
            bar.home.stand.on(&bar.pill)?;
            bar.quick.stand.on(&bar.status)?;
            bar.dates.stand.on(&bar.clock)?;
        }
        // (And a flat bar's lights are plates. What its Start has in the place of its own mark is on it, unseen.)
        if let Some(f) = &bar.flat {
            for flag in &bar.flags {
                flag.visual().SetOpacity(0.0)?;
                f.ground.hold(flag.visual())?;
            }
        }
        if !is_flat {
            let start = edge.pair((px(bar.pad()), 0.0));
            let light = edge.pair((px(bar.pad() + 2.0), px(4.0)));
            bar.light.place(light.0, light.1)?;
            bar.apps.hold(bar.light.visual())?;
            bar.apps.hold(bar.held.visual())?;
            for flag in &bar.flags {
                flag.visual().SetOpacity(0.0)?;
                flag.place(start.0, start.1)?;
                bar.apps.hold(flag.visual())?;
            }
            // (As the options the bar has until it is told the user's: `set` goes from there.)
            bar.swells()?;
            bar.paint_flag()?;
            bar.mark_menu()?;
            bar.flags[0].visual().SetOpacity(if bar.start_in_pill() { 0.0 } else { 1.0 })?;
        }
        // (It stays on the row while its pill grows into its panel. A flat bar's goes where `tell_flat` says.)
        if is_flat {
            bar.clock.hold(bar.time.visual())?;
        } else {
            bar.news.day.visual().hold(bar.time.visual())?;
            bar.news.day.on(&bar.clock, px(high))?;
        }
        Ok(bar)
    }
}
