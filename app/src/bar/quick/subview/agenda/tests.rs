use super::super::tests::{chosen, open, tell};
use super::*;
use crate::bar::seen::{Seen, looked_at};
use lumbak_core::month::Date;
use lumbak_core::settings::{Look, Settings};
use lumbak_core::todo::Todo;

fn after(days: i64) -> Date {
    month::date(month::days(plan::now().0) + days)
}

/// Some made-up things: a day with many, tomorrow; and one of them a note's.
fn made_up() {
    crate::lang::choose(lumbak_core::settings::Language::En);
    desk::begin(None);
    plan::begin(None);
    desk::with(|desk| {
        let id = desk.notes.add(lumbak_core::notes::FIRST, 1).unwrap();
        desk.notes.write(id, "Trip to the coast\nPack", 1);
        desk.notes.remind(id, Some(desk::now() + 24 * 3600));
    });
    plan::with(|plan| {
        let lines = ["Dentist tomorrow 9:30", "Pick up the parcel tomorrow", "Dinner with Maya at the new place by the harbour, if they still have a table tomorrow 20:00", "Call the bank tomorrow 12:15", "Water the plants tomorrow"];
        for line in lines {
            plan.field.paste(line);
            plan.does(Does::Add);
        }
        for days in [-9, -2, 0, 4, 4, 11, 19] {
            plan.does(Does::Day(after(days)));
            plan.field.paste("Gym");
            plan.does(Does::Add);
        }
        let first = plan.of(after(1))[0].id;
        plan.does(Does::Done(first));
        plan.does(Does::Today);
        let mut todo = Todo::default();
        ["Renew the passport", "Buy a lamp", "Read the contract", "Fix the bike", "Order coffee"].iter().for_each(|text| _ = todo.add(text));
        todo.turn(todo.things[1].id);
        plan.todo = todo.things;
    });
}

fn opened(look: Look, position: Edge, scale: f32, size: (i32, i32)) -> Result<Seen> {
    let mut t = open(chosen(look, position), scale, size)?;
    t.painter.recolour(crate::accent::follow(lumbak_core::accent::Accent::Own, true))?;
    made_up();
    t.bar.quick_view(Tile::Agenda);
    tell(&mut t, 0)?;
    t.bar.quick_is_sound("the calendar");
    assert!(t.bar.noting() && t.bar.planning());
    Ok(t)
}

fn does(t: &mut Seen, does: Does) -> Result<()> {
    assert!(t.bar.quick.spots.iter().any(|(_, spot)| *spot == Spot::Plan(does)), "no {does:?}");
    assert!(!t.bar.plan_does(does));
    t.bar.plan_again(&t.painter)?;
    t.bar.quick_is_sound(&format!("{does:?}"));
    Ok(())
}

fn typed(t: &mut Seen, text: &str) -> Result<()> {
    text.encode_utf16().try_for_each(|unit| t.bar.notes_typed(&t.painter, unit))
}

fn says(day: Date) -> Vec<String> {
    plan::with(|plan| plan.of(day).into_iter().map(|t| t.text).collect())
}

#[test]
fn two_halves_where_there_is_room_and_one_over_the_other_where_there_is_not() -> Result<()> {
    for look in [Look::Islands, Look::Base] {
        for (position, scale) in [(Edge::Bottom, 1.0), (Edge::Top, 1.5), (Edge::Left, 1.0)] {
            let mut t = opened(look, position, scale, (1600, 1000))?;
            let name = format!("agenda-{look:?}-{position:?}-{}", scale * 100.0);
            let halves = position != Edge::Left;
            assert_eq!(t.bar.quick.size.0, t.bar.px(if halves { OPEN } else { WIDE }));
            looked_at(&t, &format!("{name}-today"))?;
            let high = t.bar.quick.size.1;
            // Tomorrow, which is busy; one with nothing; and while something is written.
            t.bar.plan_pressed(&t.painter, 0x27, false, false)?;
            looked_at(&t, &format!("{name}-busy"))?;
            typed(&mut t, "Dentist friday 20:00")?;
            looked_at(&t, &format!("{name}-written"))?;
            plan::with(|plan| plan.field.clear());
            t.bar.plan_pressed(&t.painter, 0x27, false, false)?;
            looked_at(&t, &format!("{name}-empty"))?;
            assert_eq!(t.bar.quick.size.1, high, "the panel stays as high whatever the day");
        }
    }
    Ok(())
}

#[test]
fn in_a_low_screen_in_a_flat_look_and_with_the_clock() -> Result<()> {
    for (name, look, size) in [("low", Look::Islands, (1366, 440)), ("flat", Look::Windows10, (1366, 768)), ("joined", Look::Islands, (1366, 768))] {
        made_up();
        let mut t = open(Settings { clock_in_status: name == "joined", calendar_on_clock: true, ..chosen(look, Edge::Bottom) }, 1.0, size)?;
        t.bar.quick_view(Tile::Agenda);
        plan::with(|plan| plan.step(1));
        tell(&mut t, 0)?;
        t.bar.quick_is_sound(name);
        looked_at(&t, &format!("agenda-{name}"))?;
    }
    Ok(())
}

#[test]
fn a_thing_is_written_done_and_removed() -> Result<()> {
    let mut t = opened(Look::Islands, Edge::Bottom, 1.0, (1600, 1000))?;
    typed(&mut t, "Haircut tomorrow 10:00")?;
    assert!(plan::with(|plan| plan.read().1) == Some(true));
    does(&mut t, Does::Bell)?;
    looked_at(&t, "agenda-quiet")?;
    // While there is something in the box, the arrows are its caret's.
    t.bar.plan_pressed(&t.painter, 0x24, false, false)?;
    assert!(plan::with(|plan| plan.field.caret() == 0 && plan.day == after(0)));
    typed(&mut t, "\r")?;
    assert!(plan::with(|plan| plan.day == after(1) && plan.field.text().is_empty()));
    let id = plan::with(|plan| plan.of(after(1)).iter().find(|t| t.text == "Haircut").map(|t| (t.id, t.remind))).unwrap();
    assert!(!id.1);
    does(&mut t, Does::Done(id.0))?;
    // Its cross is where its time was, only under the pointer.
    t.bar.quick.point(Some(Spot::Plan(Does::Done(id.0))))?;
    looked_at(&t, "agenda-cross")?;
    does(&mut t, Does::Drop(id.0))?;
    assert!(!says(after(1)).contains(&"Haircut".to_string()));
    // With nothing in the box the arrows go from day to day, and to today.
    t.bar.plan_pressed(&t.painter, 0x28, false, false)?;
    assert!(plan::with(|plan| plan.day == after(8)));
    t.bar.plan_pressed(&t.painter, 0x24, false, false)?;
    assert!(plan::with(|plan| plan.day == after(0)));
    // Another month, whose days are others; Esc leaves the subview.
    does(&mut t, Does::Later)?;
    looked_at(&t, "agenda-later")?;
    assert!(!t.bar.notes_back(&t.painter)?);
    Ok(())
}

/// One that was done stays where it was clicked, and the panel as it is.
#[test]
fn what_there_is_to_do_stays_in_its_place() -> Result<()> {
    let mut t = opened(Look::Islands, Edge::Bottom, 1.0, (1600, 1000))?;
    let place = |t: &Seen| t.bar.quick.spots.iter().filter_map(|(at, spot)| if let Spot::Did(id) = spot { Some((*id, at.y)) } else { None }).collect::<Vec<_>>();
    let was = place(&t);
    assert_eq!(was.len(), FEW);
    plan::with(|plan| plan.todo.iter_mut().filter(|t| t.id == was[0].0).for_each(|t| t.done = true));
    t.bar.plan_again(&t.painter)?;
    assert_eq!(place(&t), was);
    assert!(matches!(t.bar.meant(Hit::Quick(Spot::Did(was[0].0), 0.0)), Hit::Home(Spot::Did(_))));
    Ok(())
}

/// From a day of any month, with its tile nowhere; and from a note's reminder, the note.
#[test]
fn a_day_of_any_month_opens_it() -> Result<()> {
    let mut t = open(chosen(Look::Islands, Edge::Bottom), 1.0, (1600, 1000))?;
    made_up();
    assert!(!t.bar.chosen.quick_small.contains(&Tile::Agenda) && t.bar.plan_does(Does::Day(after(1))));
    tell(&mut t, 0)?;
    assert!(t.bar.planning() && plan::with(|plan| plan.day == after(1)));
    let note = plan::with(|plan| plan.of(after(1)).iter().find(|t| t.note).map(|t| t.id)).unwrap();
    assert!(t.bar.plan_does(Does::Note(note)));
    tell(&mut t, 0)?;
    assert!(!t.bar.planning() && desk::with(|desk| desk.open == note));
    // The next time it opens on today.
    t.bar.quick_view(Tile::Agenda);
    assert!(plan::with(|plan| plan.day == after(0)));
    Ok(())
}
