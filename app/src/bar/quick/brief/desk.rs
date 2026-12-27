//! The tiles of what lumbak has of its own: the mail, the notes and the calculator; and Windows' settings.
use super::*;
use lumbak_core::calc::{Calc, Way};

pub(super) fn says(bar: &Bar, tile: Tile) -> Vec<String> {
    match tile {
        Tile::Mail => mail(!bar.chosen.mail_boxes.is_empty(), bar.quick.mail.count(), bar.quick.mail.newest()),
        Tile::Notes => notes(crate::desk::about()),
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

fn notes(about: crate::desk::About) -> Vec<String> {
    match (about.next, about.many) {
        (Some((at, title)), _) => with_name(&title, subview::notes::moment(at), ""),
        (None, 0) => vec![crate::say("New note", "Nota nueva").into()],
        (None, 1) => with_name("", crate::say("1 note", "1 nota").into(), &about.last),
        (None, many) => with_name("", crate::say(format!("{many} notes"), format!("{many} notas")), &about.last),
    }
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
        for language in [Language::En, Language::Es, Language::PtBr] {
            crate::lang::choose(language);
            let about = |many, next| crate::desk::About { many, last: "Shopping".into(), next };
            for says in [
                mail(false, None, None),
                mail(true, None, Some("")),
                mail(true, Some("99+".into()), Some("Jane Doe at ACME")),
                notes(about(0, None)),
                notes(about(1, None)),
                notes(about(2000, None)),
                notes(about(2, Some((crate::desk::now() + 90_000 * 40, "Call ACME".into())))),
                calc(&sum, &way),
            ] {
                assert!(says.last().is_some_and(|short| short.chars().count() <= 15), "{says:?}");
                assert!(says.windows(2).all(|two| two[0].chars().count() > two[1].chars().count()), "{says:?}");
            }
        }
        assert!(mail(true, None, None).is_empty() && calc(&Calc::default(), &way).is_empty());
        crate::lang::choose(Language::Auto);
    }
}
