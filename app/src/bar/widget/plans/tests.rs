use super::*;
use super::widget::{CHART, WIDE};
use lumbak_core::settings::Language;

/// 2026-11-27, half past two in the world's time: a Friday wherever it is.
const NOW: i64 = 1_795_789_800;
const HOUR: i64 = 3600;

fn limit(used: f64, left: Option<i64>) -> Limit {
    Limit::new(WEEK, used, left.map(|left| NOW + left))
}

/// In every language, one after the other.
fn in_each(check: impl Fn(Language) -> Result<()>) -> Result<()> {
    crate::lang::measured().into_iter().try_for_each(|(language, ..)| {
        crate::lang::choose(language);
        check(language)
    })
}

#[test]
fn whatever_is_said_of_a_limit_fits_beside_and_under_its_bar() -> Result<()> {
    let engine = Engine::new()?;
    let dim = Text::new(&Painter::new(&engine)?, 12.5, 400, WHITE)?;
    in_each(|_| {
        for left in [HOUR, 23 * HOUR + 59 * 60, 5 * 24 * HOUR, 6 * 24 * HOUR, 30 * 24 * HOUR] {
            let tallest = words(&Limit { long: Some(60 * 24 * 31), ..limit(99.0, Some(left)) }, NOW);
            assert!(dim.measure(&tallest)?.1 + 14.0 <= LIMIT[1], "{tallest}");
            for line in words(&Limit { long: Some(60 * 24 * 31), ..limit(99.0, Some(left)) }, NOW).lines() {
                assert!(crate::lang::fits(line, dim.measure(line)?.0, WIDE - 2.0 * EDGE - CHART), "{line}");
            }
        }
        for model in [None, Some("Opus"), Some("Sonnet"), Some("Haiku"), Some("Gemini"), Some("Claude/GPT")] {
            for long in [SESSION, WEEK] {
                let title = title(&Limit { long: Some(long), model: model.map(str::to_string), ..limit(0.0, None) });
                assert!(crate::lang::fits(&title, dim.measure(&title)?.0, CHART - 8.0), "{title}");
            }
        }
        for ai in Ai::all() {
            for fail in [Fail::SignedOut, Fail::Expired, Fail::Rejected, Fail::Busy, Fail::Offline, Fail::Answer(503), Fail::Unexpected, Fail::Empty, Fail::Old] {
                assert!(crate::lang::fits(&reason(ai, fail), dim.measure(&reason(ai, fail))?.0, WIDE - 2.0 * EDGE), "{}", reason(ai, fail));
            }
        }
        Ok(())
    })
}

/// Fourteen providers on a monitor that isn't there: four are on the pill, and the rest are found turning the panel's
/// pages, by the buttons that are there and no others.
#[test]
fn the_pill_has_four_and_the_panel_all_of_them_in_pages() -> Result<()> {
    let (engine, all) = (Engine::new()?, Ai::all().take(14).collect::<Vec<_>>());
    let painter = Painter::new(&engine)?;
    let chosen = lumbak_core::settings::Settings { widgets: vec![Widget::Ai], ai_providers: all.clone(), ..Default::default() };
    let mut bar = Bar::new(&engine, &painter, &Sound::new(&painter)?, Screen::unseen(&engine, 1920, 1080, 1.0)?, 10.0, &chosen)?;
    bar.set(&chosen)?;
    let money = Limit { unit: Some(told_of::Unit::Usd), ..limit(12.5, None) };
    let of = |many: usize, fail| all[..many].iter().map(|ai| (*ai, Usage { account: Default::default(), limits: vec![limit(40.0, Some(HOUR)), money.clone()], fail })).collect::<Vec<_>>();
    bar.plans(&painter, &of(1, None), &[], Some(NOW), NOW)?;
    let one = bar.widget_wide(Widget::Ai);
    bar.plans(&painter, &of(4, None), &[], Some(NOW), NOW)?;
    let four = bar.widget_wide(Widget::Ai);
    bar.plans(&painter, &of(14, None), &[], Some(NOW), NOW)?;
    assert!(one > 0.0 && four > 3.0 * one && bar.widget_wide(Widget::Ai) == four);
    // (Four with much to say of each don't make a panel as tall as the screen.)
    let much: Vec<_> = of(4, None).into_iter().map(|(ai, u)| (ai, Usage { limits: u.limits.iter().cycle().take(6).cloned().collect(), ..u })).collect();
    bar.limits(&painter, &much, Some(NOW), NOW)?;
    assert!(bar.pages > 1 && bar.panel_at(Panel::Widget(Widget::Ai)).h <= bar.px(PAGE) + 1.0);
    // Another number moves nothing.
    bar.limits(&painter, &of(14, None), Some(NOW), NOW)?;
    bar.open(Some(Panel::Widget(Widget::Ai)))?;
    assert!(bar.pages > 1 && bar.panel_at(Panel::Widget(Widget::Ai)).h <= bar.tallest());
    let button = |bar: &Bar, next: bool| {
        let (at, b) = (bar.panel_at(Panel::Widget(Widget::Ai)), bar.turn_button(next, bar.inner()));
        bar.hit(at.x + bar.px(EDGE) + b.x + b.w / 2.0, at.y + at.h - bar.px(EDGE) - bar.px(FOOT) + b.y + b.h / 2.0)
    };
    assert!(button(&bar, false) != Some(Hit::Page(false)) && !bar.turn_page(false));
    for page in 1..bar.pages {
        assert!(button(&bar, true) == Some(Hit::Page(true)) && bar.turn_page(true));
        // (One of them fails meanwhile, which takes a line more.)
        bar.limits(&painter, &of(14, (page == 1).then_some(Fail::Offline)), Some(NOW), NOW)?;
        assert_eq!(bar.page, page);
    }
    bar.limits(&painter, &of(14, None), Some(NOW), NOW)?;
    assert!(button(&bar, true) != Some(Hit::Page(true)) && !bar.turn_page(true) && button(&bar, false) == Some(Hit::Page(false)));
    // The button in its head is where it is painted, at the same place on every page.
    let (widget, at) = bar.head_button().unwrap();
    assert!(widget == Widget::Ai && bar.hit(at.x + at.w / 2.0, at.y + at.h / 2.0) == Some(Hit::Again) && bar.tells(Hit::Again));
    // Fewer: they fit, and there is nothing to turn.
    bar.limits(&painter, &of(2, None), Some(NOW), NOW)?;
    assert!((bar.page, bar.pages) == (0, 1) && button(&bar, false) != Some(Hit::Page(false)));
    Ok(())
}

/// In the quick settings it goes by pages too, by the same buttons and none of it rolls. Back there it is at the page it was left at.
#[test]
fn in_the_quick_settings_it_has_pages_too() -> Result<()> {
    use super::quick::subview::tests as sub;
    let mut t = sub::open(sub::chosen(lumbak_core::settings::Look::Islands, Edge::Bottom), 1.0, (1000, 700))?;
    t.bar.quick_view(lumbak_core::quick::Tile::Ai);
    sub::tell(&mut t, 3)?;
    let all: Vec<_> = Ai::all().take(9).map(|ai| (ai, Usage { account: Default::default(), limits: vec![limit(40.0, Some(HOUR)), limit(70.0, Some(5 * HOUR))], fail: None })).collect();
    t.bar.plans(&t.painter, &all, &[], Some(NOW), NOW)?;
    super::seen::looked_at(&t, "sub-usage-pages")?;
    assert!(t.bar.pages > 1 && t.bar.page == 0 && !t.bar.quick_rolls_at_all());
    let button = |bar: &Bar, next: bool| {
        let ((x, y, inner), at) = (bar.foot_at().unwrap(), bar.panel_at(Panel::Quick));
        let b = bar.turn_button(next, inner);
        assert!(y + bar.px(FOOT) <= at.y + at.h && x >= at.x, "it is on the panel");
        bar.hit(x + b.x + b.w / 2.0, y + b.y + b.h / 2.0)
    };
    assert!(button(&t.bar, true) == Some(Hit::Page(true)) && button(&t.bar, false) != Some(Hit::Page(false)));
    t.bar.point_page(Some(true))?;
    for page in 1..t.bar.pages {
        assert!(t.bar.turn_page(true));
        t.bar.plans(&t.painter, &all, &[], Some(NOW), NOW)?;
        assert_eq!(t.bar.page, page);
    }
    assert!(button(&t.bar, true) != Some(Hit::Page(true)) && button(&t.bar, false) == Some(Hit::Page(false)));
    t.bar.quick_back();
    sub::tell(&mut t, 3)?;
    t.bar.quick_view(lumbak_core::quick::Tile::Ai);
    assert!(t.bar.page > 0 && t.bar.page == t.bar.pages - 1);
    Ok(())
}

/// Two accounts of one provider, called the same and as long as can be: each has its own lines, and all of it fits.
#[test]
fn two_accounts_of_a_provider_have_a_line_each() -> Result<()> {
    let engine = Engine::new()?;
    let painter = Painter::new(&engine)?;
    let two = ["openrouter", "openrouter:2"].map(|id| Ai::of(id).unwrap());
    let mut chosen = lumbak_core::settings::Settings { widgets: vec![Widget::Ai], ai_providers: two.to_vec(), ..Default::default() };
    let mut bar = Bar::new(&engine, &painter, &Sound::new(&painter)?, Screen::unseen(&engine, 1920, 1080, 1.0)?, 10.0, &chosen)?;
    let account = told_of::Account { name: "…1a2b".into(), plan: "Max".into() };
    let of = |many: usize| two[..many].iter().map(|ai| (*ai, Usage { account: account.clone(), limits: vec![limit(40.0, Some(HOUR))], fail: None })).collect::<Vec<_>>();
    let tall = |bar: &mut Bar, chosen: &lumbak_core::settings::Settings, many: usize| -> Result<f32> {
        bar.set(chosen)?;
        bar.plans(&painter, &of(many), &[], Some(NOW), NOW)?;
        bar.open(Some(Panel::Widget(Widget::Ai)))?;
        bar.limits(&painter, &of(many), Some(NOW), NOW)?;
        Ok(bar.panel_at(Panel::Widget(Widget::Ai)).h)
    };
    let (one, both) = (tall(&mut bar, &chosen, 1)?, tall(&mut bar, &chosen, 2)?);
    two.iter().for_each(|ai| chosen.ai_call(*ai, &"W".repeat(24)));
    let called = tall(&mut bar, &chosen, 2)?;
    assert!(both > one && called == both, "{one} {both} {called}");
    Ok(())
}

/// For somebody to look at (`LUMBAK_SHOTS`): the panel with two accounts of Claude's, and two of another's.
#[test]
fn how_several_accounts_look() -> Result<()> {
    if std::env::var_os("LUMBAK_SHOTS").is_none() { return Ok(()) }
    for (language, tongue, name) in [(Language::En, "en", "Work"), (Language::Es, "es", "Trabajo")] {
        crate::lang::choose(language);
        for scale in [1.0, 1.5] {
            let all = ["claude_cli", "claude_cli:2", "openrouter", "openrouter:2"].map(|id| Ai::of(id).unwrap());
            let mut chosen = lumbak_core::settings::Settings { widgets: vec![Widget::Ai], ai_providers: all.to_vec(), ..Default::default() };
            chosen.ai_call(all[1], name);
            let mut t = crate::bar::seen::Seen::with(chosen, scale)?;
            let account = |ai: Ai| if ai.is_claude() { ("somebody@example.com", "Max") } else { ("…1a2b", "") };
            let plans = all.map(|ai| (ai, Usage { account: told_of::Account { name: account(ai).0.into(), plan: account(ai).1.into() }, limits: vec![limit(40.0, Some(HOUR))], fail: None }));
            t.bar.plans(&t.painter, &plans, &[], Some(NOW), NOW)?;
            t.bar.limits(&t.painter, &plans, Some(NOW), NOW)?;
            t.bar.open(Some(Panel::Widget(Widget::Ai)))?;
            t.seen(&format!("plans-several-{tongue}-{}", scale * 100.0))?;
        }
    }
    Ok(())
}

#[test]
fn a_limit_says_when_it_starts_anew_and_whether_it_ends_before() -> Result<()> {
    in_each(|language| {
        let say = |used, left| words(&limit(used, left), NOW);
        if language != Language::En {
            let anew = say(10.0, Some(2 * HOUR + 14 * 60));
            assert!(anew.contains("14") && !anew.contains("Resets"), "{anew}");
            return Ok(());
        }
        assert_eq!([say(0.0, None), say(54.0, None)], ["Not used yet", ""]);
        assert_eq!([say(10.0, Some(2 * HOUR + 14 * 60)), say(10.0, Some(3 * HOUR))], ["Resets in 2 h 14 min", "Resets in 3 h"]);
        assert_eq!(say(100.0, Some(14 * 60)), "Resets in 14 min\nLimit reached");
        assert!(say(10.0, Some(4 * 24 * HOUR)).starts_with("Resets Tue "));
        // Half a week gone, and four fifths of it used: a day at that pace is what is left.
        assert!(say(80.0, Some(84 * HOUR)).ends_with("\nRuns out in ~21 h"));
        Ok(())
    })
}

#[test]
fn the_pill_says_the_tightest_as_it_is_now() {
    let usage = Usage { account: Default::default(), limits: vec![limit(90.0, Some(60)), limit(40.0, Some(HOUR))], fail: None };
    assert_eq!([told(&usage, AiShows::Used, NOW), told(&usage, AiShows::Left, NOW), told(&usage, AiShows::Used, NOW + 60)], [Some(90), Some(10), Some(40)]);
    // Money is part of nothing.
    assert_eq!(told(&Usage { limits: vec![Limit { unit: Some(told_of::Unit::Usd), ..limit(12.5, None) }], ..usage.clone() }, AiShows::Used, NOW), None);
    assert_eq!(told(&Usage { limits: Vec::new(), ..usage }, AiShows::Used, NOW), None);
}
