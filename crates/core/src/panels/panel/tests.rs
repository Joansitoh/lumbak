use super::*;
use crate::theme::all;

const SECTIONS: [Section; 4] = [Section::Wide, Section::Sliders, Section::Small, Section::Foot];
const ASKED: Asked = Asked { sections: &SECTIONS, offer: false, wide: 4, sliders: &[false, false], small: 8, page: 0, edits: false, more: 0, shelf: 0, most: 1000.0 };
const WIDE: f32 = 360.0;

fn at(laid: &Laid, what: What) -> Option<Place> {
    laid.places.iter().find(|(w, _)| *w == what).map(|(_, at)| *at)
}

/// Everything within the margins, and nothing over anything else.
fn sound(theme: &Theme, laid: &Laid, scale: f32, when: &str) {
    let edge = (EDGE * scale).round();
    for (n, (what, a)) in laid.places.iter().enumerate() {
        assert!(a.w > 0.0 && a.x >= edge && a.x + a.w <= WIDE * scale - edge && a.y >= edge && a.y + a.h <= laid.high - edge, "{}, {when}: {what:?} {a:?} in {}", theme.id, laid.high);
        for (other, b) in &laid.places[n + 1..] {
            let apart = a.x + a.w <= b.x || b.x + b.w <= a.x || a.y + a.h <= b.y || b.y + b.h <= a.y;
            assert!(apart, "{}, {when}: {what:?} {a:?} over {other:?} {b:?}", theme.id);
        }
    }
}

/// The panel grows by it at its top, and the rest is as far from the foot as it was; on a low screen it takes its room as any other.
#[test]
fn what_says_a_new_version_waits_moves_nothing_else() {
    for theme in all() {
        let (without, with) = (lay(theme, WIDE, 1.0, &ASKED), lay(theme, WIDE, 1.0, &Asked { offer: true, ..ASKED }));
        sound(theme, &with, 1.0, "with an offer");
        assert_eq!(with.places[0].0, What::Offer);
        let up = |laid: &Laid, from: usize| laid.places[from..].iter().map(|(what, at)| (*what, at.x, laid.high - at.y)).collect::<Vec<_>>();
        assert_eq!(up(&without, 0), up(&with, 1), "{}", theme.id);
        let low = Asked { offer: true, small: 25, most: with.high, ..ASKED };
        assert!(lay(theme, WIDE, 1.0, &low).high <= with.high, "{}", theme.id);
    }
    assert!(at(&lay(own(), WIDE, 1.0, &Asked { sections: &[], offer: true, wide: 0, sliders: &[], small: 0, ..ASKED }), What::Foot).is_some());
}

#[test]
fn in_every_theme_all_there_is_has_its_place() {
    for theme in all() {
        for (wide, small, sliders) in [(4, 8, &[false, false][..]), (1, 1, &[false]), (0, 5, &[]), (3, 0, &[false, true, true]), (2, 25, &[false, true, true, true, true]), (0, 0, &[])] {
            for (edits, more) in [(false, 0), (true, 0), (true, 13)] {
                for scale in [1.0, 1.25, 1.5] {
                    let sections = theme.ordered(&SECTIONS);
                    let asked = Asked { sections: &sections, wide, small, sliders, edits, more, most: f32::MAX, ..ASKED };
                    let laid = lay(theme, WIDE * scale, scale, &asked);
                    sound(theme, &laid, scale, &format!("{wide} {small} {sliders:?} {edits} {more}"));
                    let many = |of: fn(&What) -> bool| laid.places.iter().filter(|(what, _)| of(what)).count();
                    assert_eq!([many(|w| matches!(w, What::Wide(_))), many(|w| matches!(w, What::Small(_))), many(|w| matches!(w, What::Slider(_))), many(|w| matches!(w, What::More(_)))], [wide, small, sliders.len(), more.min(shelf(theme).columns)], "{}", theme.id);
                }
            }
        }
    }
}

#[test]
fn in_every_theme_what_does_not_fit_goes_in_pages() {
    for theme in all() {
        let sections = theme.ordered(&SECTIONS);
        let whole = lay(theme, WIDE, 1.0, &Asked { sections: &sections, small: 25, most: f32::MAX, ..ASKED });
        let asked = Asked { sections: &sections, small: 25, most: whole.high - 1.0, ..ASKED };
        let first = lay(theme, WIDE, 1.0, &asked);
        assert!(whole.pages == 1 && first.high < whole.high && first.pages > 1, "{}: {}", theme.id, first.high);
        let mut seen = 0;
        for page in 0..first.pages {
            let laid = lay(theme, WIDE, 1.0, &Asked { page, ..asked });
            sound(theme, &laid, 1.0, "in pages");
            assert_eq!(laid.high, first.high, "{}: every page is as high", theme.id);
            seen += laid.places.iter().filter(|(what, _)| matches!(what, What::Small(_))).count();
        }
        assert_eq!(seen, 25, "{}", theme.id);
    }
}

#[test]
fn those_to_add_are_one_row_in_pages_and_each_is_seen_once() {
    let asked = Asked { edits: true, more: 10, ..ASKED };
    let pages: Vec<Laid> = (0..3).map(|shelf| lay(own(), WIDE, 1.0, &Asked { shelf, ..asked })).collect();
    let seen = |laid: &Laid| laid.places.iter().filter_map(|(what, _)| if let What::More(n) = what { Some(*n) } else { None }).collect::<Vec<_>>();
    assert_eq!(pages.iter().flat_map(seen).collect::<Vec<_>>(), (0..10).collect::<Vec<_>>());
    assert!(pages.iter().all(|laid| (laid.shelves, laid.pages, laid.high) == (3, 1, pages[0].high)));
    assert_eq!(at(&lay(own(), WIDE, 1.0, &Asked { most: 0.0, page: 9, shelf: 9, ..asked }), What::Small(4)).map(|at| at.x), Some(18.0));
}

#[test]
fn with_nothing_chosen_there_is_the_foot() {
    for theme in all() {
        let laid = lay(theme, WIDE, 1.0, &Asked { sections: &[], ..ASKED });
        assert!(at(&laid, What::Foot).is_some());
    }
}

// Lumbak's own, which the rest start from.

#[test]
fn the_sections_go_in_the_users_order_and_the_foot_last() {
    let laid = lay(own(), WIDE, 1.0, &Asked { sections: &[Section::Foot, Section::Small, Section::Sliders, Section::Wide], ..ASKED });
    sound(own(), &laid, 1.0, "own");
    let tops = [What::Small(0), What::Slider(0), What::Wide(0), What::Foot].map(|w| at(&laid, w).map(|p| p.y));
    assert!(tops.is_sorted() && tops[0] == Some(18.0), "{tops:?}");
}

#[test]
fn a_section_with_nothing_leaves_no_hole() {
    let without = lay(own(), WIDE, 1.0, &Asked { sections: &[Section::Wide, Section::Small, Section::Foot], ..ASKED });
    assert_eq!(lay(own(), WIDE, 1.0, &Asked { sliders: &[], ..ASKED }), without);
}

#[test]
fn an_empty_panel_still_has_its_foot() {
    let laid = lay(own(), WIDE, 1.0, &Asked { sections: &[], ..ASKED });
    assert_eq!((laid.places.len(), at(&laid, What::Foot).map(|p| p.y)), (1, Some(18.0)));
}

#[test]
fn a_wide_one_alone_has_the_row_for_itself() {
    let laid = lay(own(), WIDE, 1.0, &Asked { wide: 3, ..ASKED });
    assert_eq!([0, 2].map(|n| at(&laid, What::Wide(n)).map(|p| p.w)), [Some(158.0), Some(324.0)]);
}

#[test]
fn with_no_room_the_small_ones_go_in_pages() {
    let asked = Asked { small: 15, ..ASKED };
    let all = lay(own(), WIDE, 1.0, &asked);
    assert_eq!((all.pages, all.high <= asked.most), (1, true));
    let paged = lay(own(), WIDE, 1.0, &Asked { most: all.high - 1.0, ..asked });
    sound(own(), &paged, 1.0, "own");
    assert_eq!(paged.pages, 2);
    let low = lay(own(), WIDE, 1.0, &Asked { most: 420.0, page: 9, ..asked });
    sound(own(), &low, 1.0, "own");
    assert!(low.high <= 420.0 && low.pages == 4, "{low:?}");
    // A page past the last is the last, with what is left over.
    assert_eq!((low.page, at(&low, What::Small(14)).is_some(), at(&low, What::Small(11))), (3, true, None));
    assert_eq!(low.high, lay(own(), WIDE, 1.0, &Asked { most: 420.0, ..asked }).high);
}

#[test]
fn the_tiles_to_add_go_over_the_foot() {
    let asked = Asked { sections: &[Section::Wide, Section::Small, Section::Foot], more: 7, ..ASKED };
    let laid = lay(own(), WIDE, 1.0, &asked);
    sound(own(), &laid, 1.0, "own");
    let tops = [What::Small(7), What::Add, What::More(0), What::More(3), What::Foot].map(|w| at(&laid, w).map(|p| p.y));
    assert!(tops.is_sorted() && tops.iter().all(Option::is_some), "{tops:?}");
}

#[test]
fn with_no_room_the_users_go_in_pages_too() {
    let asked = Asked { sections: &[Section::Wide, Section::Small, Section::Foot], more: 7, ..ASKED };
    let paged = lay(own(), WIDE, 1.0, &Asked { shelf: 5, ..asked });
    sound(own(), &paged, 1.0, "own");
    assert_eq!((paged.shelves, paged.shelf, paged.pages, at(&paged, What::More(6)).is_some()), (2, 1, 1, true));
    let low = lay(own(), WIDE, 1.0, &Asked { most: 450.0, ..asked });
    sound(own(), &low, 1.0, "own");
    assert!(low.high <= 450.0 && (low.shelves, low.pages) == (2, 2), "{low:?}");
}

#[test]
fn a_tile_in_the_hand_goes_to_the_nearest_place() {
    let laid = lay(own(), WIDE, 1.0, &Asked { wide: 3, ..ASKED });
    let wide = || laid.places.iter().filter_map(|(what, at)| if let What::Wide(n) = what { Some((*n, *at)) } else { None });
    let to = [(0.0, 0.0), (300.0, 40.0), (100.0, 100.0), (900.0, 150.0), (100.0, 900.0)].map(|at| crate::quick::nearest(wide(), at, 20.0));
    assert_eq!(to, [Some(0), Some(1), Some(2), Some(2), None]);
}

#[test]
fn edited_an_empty_section_has_a_place_for_one() {
    for (wide, small) in [(0, 8), (4, 0), (0, 0)] {
        let laid = lay(own(), WIDE, 1.0, &Asked { wide, small, more: 5, edits: true, ..ASKED });
        sound(own(), &laid, 1.0, "own");
        assert_eq!([Section::Wide, Section::Small].map(|of| at(&laid, What::Empty(of)).is_some()), [wide == 0, small == 0]);
        assert!(!lay(own(), WIDE, 1.0, &Asked { wide, small, ..ASKED }).places.iter().any(|(what, _)| matches!(what, What::Empty(_))));
    }
}

/// Nothing over anything else, all of it in the panel, and as high as there is room for.
#[test]
fn loose_each_thing_has_cells_of_its_own() {
    let theme = crate::theme::control();
    for (wide, small, sliders) in [(4, 8, &[false, false][..]), (1, 1, &[false]), (0, 5, &[]), (3, 0, &[false, true, true]), (2, 25, &[false]), (0, 0, &[]), (5, 3, &[false])] {
        for (offer, most) in [(false, f32::MAX), (true, f32::MAX), (false, 640.0)] {
            let asked = Asked { wide, small, sliders, offer, most, ..ASKED };
            let laid = lay(theme, WIDE, 1.0, &asked);
            for (n, (what, a)) in laid.places.iter().enumerate() {
                assert!(a.x >= AIR && a.x + a.w <= WIDE - AIR && a.y >= AIR && a.y + a.h <= laid.high - AIR, "{what:?} {a:?}");
                assert!(laid.places[n + 1..].iter().all(|(_, b)| a.x + a.w <= b.x || b.x + b.w <= a.x || a.y + a.h <= b.y || b.y + b.h <= a.y), "{what:?} {a:?} of {wide} {small}");
            }
            let mut seen: Vec<What> = (0..laid.pages).flat_map(|page| lay(theme, WIDE, 1.0, &Asked { page, ..asked }).places).map(|(what, _)| what).filter(|what| matches!(what, What::Small(_))).collect();
            seen.dedup();
            assert!((0..small).all(|n| seen.contains(&What::Small(n))), "{seen:?}");
        }
    }
    // As macOS has them: a capsule and two circles beside what is playing, and a capsule with two circles under it.
    let laid = lay(theme, WIDE, 1.0, &ASKED);
    let of = |what| at(&laid, what).map(|at| (at.x, at.y)).unwrap();
    assert_eq!([What::Wide(0), What::Small(0), What::Small(1), What::Playing].map(of), [(10.0, 10.0), (10.0, 98.0), (98.0, 98.0), (186.0, 10.0)]);
    assert_eq!([What::Wide(1), What::Small(2), What::Small(3)].map(of), [(10.0, 186.0), (186.0, 186.0), (274.0, 186.0)]);
}
