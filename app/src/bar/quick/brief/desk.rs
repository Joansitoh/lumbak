//! The tiles of what lumbak has of its own: the mail, the notes, the calendar and the calculator; and Windows' settings.
use super::*;
use lumbak_core::calc::{Calc, Way};
use lumbak_core::month::Date;

pub(super) fn says(bar: &Bar, tile: Tile) -> Vec<String> {
    match tile {
        Tile::Mail if bar.quick.mail.is_shut() => vec![crate::say("Locked", "Bloqueado").into()],
        Tile::Mail => mail(!bar.chosen.mail_boxes.is_empty(), bar.quick.mail.count(), bar.quick.mail.newest()),
        Tile::Notes => notes(crate::feeds::desk::about()),
        Tile::Agenda => agenda(crate::feeds::plan::next().map(|(day, item)| (day, item.minute, item.text))),
        Tile::Vault => bar.quick.vault.lock.map(|lock| lock.says().into()).into_iter().collect(),
        Tile::Calc => calc(&bar.quick.calc, &crate::lang::numbers()),
        // (The PC's name, of 15 letters at most, which Windows gave lumbak as it began.)
        Tile::Settings => std::env::var("COMPUTERNAME").into_iter().collect(),
        _ => Vec::new(),
    }
}

/// `what`, with a name before or after it where there is one and room for both.
fn with_name(before: &str, what: String, after: &str) -> Vec<String> {
    let both = [before, &what, after].into_iter().filter(|one| !one.is_empty()).collect::<Vec<_>>().join(" · ");
    if both == what { vec![what] } else { vec![both, what] }
}

/// `from`: who the newest unread one is from. None: not all is read yet, and that there is nothing new isn't known.
fn mail(any: bool, unread: Option<String>, from: Option<&str>) -> Vec<String> {
    match unread {
        _ if !any => vec![crate::say("Add a mailbox", "Añadir correo").into()],
        Some(many) => with_name("", crate::say(format!("{many} unread"), format!("{many} sin leer")), from.unwrap_or_default()),
        None => from.map(|_| crate::say("Nothing new", "Nada nuevo").into()).into_iter().collect(),
    }
}

fn notes(about: crate::feeds::desk::About) -> Vec<String> {
    match (about.next, about.many) {
        (Some((at, title)), _) => with_name(&title, subview::notes::moment(at), ""),
        (None, 0) => vec![crate::say("New note", "Nota nueva").into()],
        (None, 1) => with_name("", crate::say("1 note", "1 nota").into(), &about.last),
        (None, many) => with_name("", crate::say(format!("{many} notes"), format!("{many} notas")), &about.last),
    }
}

/// The next thing of today or tomorrow. (A long time may not fit after its day: then only the day.)
fn agenda(next: Option<(Date, Option<u16>, String)>) -> Vec<String> {
    let Some((day, minute, text)) = next else { return vec![crate::say("Nothing today", "Nada para hoy").into()] };
    let today = day == crate::feeds::plan::now().0;
    let when = crate::feeds::plan::when((!today || minute.is_none()).then_some(day), minute);
    let mut says = with_name(&text, when, "");
    if !today && minute.is_some() {
        says.push(crate::feeds::plan::when(Some(day), None));
    }
    says
}

/// The last sum and what it comes to; nothing with nothing worked out.
fn calc(calc: &Calc, way: &Way) -> Vec<String> {
    let (asked, comes) = match (calc.asked(way), calc.told(way)) {
        (Some(asked), _) => (asked, calc.says(way)),
        (None, Some(Ok(comes))) => (format!("{} =", calc.says(way)), comes),
        _ => return Vec::new(),
    };
    vec![format!("{asked} {comes}"), format!("= {comes}")]
}

#[cfg(test)]
mod tests {
    use super::*;
    use lumbak_core::calc::Key;
    use lumbak_core::settings::Language;

    #[test]
    fn a_short_line_fits_half_a_row_and_the_richest_is_first() {
        let way = Way { point: ".".into(), apart: ",".into() };
        let mut sum = Calc::default();
        "12*3.5=".chars().filter_map(Key::typed).for_each(|key| _ = sum.press(key));
        for language in crate::lang::measured().into_iter().map(|l| l.0) {
            crate::lang::choose(language);
            let today = crate::feeds::plan::now().0;
            let about = |many, next| crate::feeds::desk::About { many, last: "Shopping".into(), next, all: Vec::new() };
            for says in [
                mail(false, None, None),
                mail(true, None, Some("")),
                mail(true, Some("99+".into()), Some("Jane Doe at ACME")),
                notes(about(0, None)),
                notes(about(1, None)),
                notes(about(2000, None)),
                notes(about(2, Some((crate::feeds::desk::now() + 90_000 * 40, "Call ACME".into())))),
                calc(&sum, &way),
                agenda(None),
                agenda(Some((today, Some(900), "Call ACME".into()))),
                agenda(Some((today, None, "Call ACME".into()))),
                agenda(Some((lumbak_core::month::date(lumbak_core::month::days(today) + 1), Some(1335), "Call ACME".into()))),
            ] {
                assert!(says.last().is_some_and(|short| crate::lang::fits(short, short.chars().count() as f32, 15.0)), "{says:?}");
                assert!(says.windows(2).all(|two| crate::lang::fits(&two[1], two[1].chars().count() as f32 + 1.0, two[0].chars().count() as f32)), "{says:?}");
            }
        }
        assert!(mail(true, None, None).is_empty() && calc(&Calc::default(), &way).is_empty());
        crate::lang::choose(Language::Auto);
    }
}
