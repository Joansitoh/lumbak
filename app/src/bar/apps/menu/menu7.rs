//! The same menus in Windows 7's look (docs/WINDOWS7.md, section 4). What is over something of the bar is as its jump lists
//! were: a white sheet in a frame of glass, the name in blue with a line after it, and what is done with the app itself on
//! a pale band at the foot. The bar's own and that of a thing of the Start menu are plain, as the one of "Shut down": a pale
//! sheet, its signs in a gutter; and in Windows Vista's all are. A list of the windows in one button is dark glass, with white words.
//!
//! What there is in them, and where each goes on the screen, is menu.rs's. They fade where they are: another one asked for
//! comes as the first goes.
use lumbak_compose::rgb;
use super::*;
use lumbak_compose::{Coat, DOWN};

/// How narrow and how wide one is: a jump list, and a plain one.
const JUMP: (f32, f32) = (261.0, 380.0);
const PLAIN: (f32, f32) = (180.0, 380.0);
/// From the glass's edge to the sheet, and from there to the light, a sign and a name.
const INSIDE: f32 = 7.0;
const LIT: f32 = 7.0;
const SIGNS: f32 = 9.0;
const NAMES: f32 = 31.0;
/// From one item to the next, and how much of that is lit; the name on top; and the air under the items and in the band.
const STEP: f32 = 22.0;
const TALL: f32 = 20.0;
const TITLE: f32 = 28.0;
const REST: f32 = 7.0;
/// In a plain one: around the items, a sign, a name, the gutter's line, and the room between two groups.
const EDGE: f32 = 3.0;
const SIGN_AT: f32 = 8.0;
const NAME_AT: f32 = 36.0;
const GUTTER: f32 = 29.0;
const GAP: f32 = 7.0;
/// How round the light is.
const ROUND: f32 = 3.0;
/// In a list of windows: their names, and the light.
const WINDOWS_AT: f32 = 29.0;
const BLUE_LIT: Coat = Coat { ramp: &[(0.0, rgb(0x6E9CC4)), (0.48, rgb(0x3F74A6)), (0.481, rgb(0x1D5A92)), (1.0, rgb(0x3B93CE))], to: DOWN, line: rgb(0x0C1C2C), inner: Color { A: 110, ..WHITE }, page: None };

pub(in crate::bar) const BLUE: Color = rgb(0x003399);
/// The signs, as in the Start menu's icons without a picture.
const SIGNED: Color = rgb(0x3A5A80);
const FAINT: Color = rgb(0xA0A0A0);
pub(in crate::bar) const RULE: Color = rgb(0xAABBDE);
/// The band, and the line over it; and in a plain one the two of a line.
const BAND: [Color; 2] = [rgb(0xF1F5FB), rgb(0xCCD9EA)];
const LINES: [Color; 2] = [rgb(0xE2E3E3), WHITE];

/// Where all goes: each item, and how high it is.
struct Plan {
    rows: Vec<Shape>,
    /// The name's line in a jump list, and the items by it: as many as are unfolded, over it or under it.
    name: f32,
    own: Vec<Shape>,
    /// A jump list's band starts there; a plain one's lines between groups are there.
    band: Option<f32>,
    lines: Vec<f32>,
    high: f32,
}

/// A jump list `w` px wide, with so many items in each group: the last one is on the band, if there is another. And
/// with so many by the name: over it (`true`), or under it.
fn jump(px: impl Fn(f32) -> f32, w: f32, groups: &[usize], (own, up): (usize, bool)) -> Plan {
    let side = px(INSIDE + LIT);
    let more = unfolds(&px, own);
    let name = px(INSIDE) + if up { more } else { 0.0 };
    let first = px(INSIDE) + if up { px(REST) } else { px(TITLE) };
    let own = (0..own).map(|n| Shape { x: side, y: first + n as f32 * px(STEP), w: w - 2.0 * side, h: px(TALL), r: px(ROUND) }).collect();
    let mut plan = Plan { rows: Vec::new(), name, own, band: None, lines: Vec::new(), high: 0.0 };
    let mut y = px(INSIDE + TITLE) + more;
    for (n, many) in groups.iter().enumerate() {
        if n > 0 && n + 1 == groups.len() {
            y += px(REST);
            plan.band = Some(y);
            y += px(REST);
        } else if n > 0 {
            y += px(REST);
        }
        for _ in 0..*many {
            plan.rows.push(Shape { x: side, y, w: w - 2.0 * side, h: px(TALL), r: px(ROUND) });
            y += px(STEP);
        }
    }
    plan.high = y + px(REST - (STEP - TALL)) + px(INSIDE);
    plan
}

/// How much higher a jump list is with so many items by its name.
fn unfolds(px: impl Fn(f32) -> f32, own: usize) -> f32 {
    if own == 0 { 0.0 } else { own as f32 * px(STEP) + px(REST) }
}

/// A plain one.
fn plain(px: impl Fn(f32) -> f32, w: f32, groups: &[usize]) -> Plan {
    let mut plan = Plan { rows: Vec::new(), name: 0.0, own: Vec::new(), band: None, lines: Vec::new(), high: 0.0 };
    let mut y = px(EDGE);
    for (n, many) in groups.iter().enumerate() {
        if n > 0 {
            plan.lines.push(y + (px(GAP) / 2.0).floor());
            y += px(GAP);
        }
        for _ in 0..*many {
            plan.rows.push(Shape { x: px(EDGE), y, w: w - 2.0 * px(EDGE), h: px(STEP), r: px(ROUND) });
            y += px(STEP);
        }
    }
    plan.high = y + px(EDGE);
    plan
}

impl Bar {
    /// (`more` is what there is behind the name, and `open` whether it shows.)
    #[expect(clippy::too_many_arguments)]
    pub(super) fn menu7(&mut self, engine: &Engine, painter: &Painter, point: (f32, f32), about: Option<&About>, groups: &[Vec<Item>], more: Vec<Item>, open: bool) -> Result<()> {
        let scale = self.screen.scale;
        let px = move |v: f32| (v * scale).round();
        // The windows that are in one button, and the icon of them all.
        let listed = about.filter(|a| matches!(a.of, Of::Windows(_))).map(|a| match (a.on, &self.flat) {
            (Hit::App(n), Some(f)) => f.icons.get(n).and_then(Option::as_ref),
            _ => None,
        });
        let kind = if listed.is_some() { Kind::Board } else { Kind::Menu };
        let pen = Text::plain(painter, px(12.0), 400, self.ink(kind))?;
        // (Over something of the bar it says what that is; what is right-clicked in the Start menu stays lit.)
        let title = about.filter(|a| !a.name.is_empty() && !matches!(a.of, Of::Thing(_)) && !self.titled()).map(|a| a.name);
        let (from, end, limits) = if title.is_some() { (INSIDE + NAMES, INSIDE + LIT + 8.0, JUMP) } else if listed.is_some() { (WINDOWS_AT, EDGE + 14.0, PLAIN) } else { (NAME_AT, EDGE + 14.0, PLAIN) };
        let mut wide: f32 = 0.0;
        for item in groups.iter().flatten().chain(&more) {
            wide = wide.max(pen.measure(&item.name)?.0);
        }
        let w = (px(from) + wide + px(end)).clamp(px(limits.0), px(limits.1));
        let many: Vec<usize> = groups.iter().map(Vec::len).collect();
        let round = if title.is_some() { self.curve(Kind::Board) } else { self.curve(Kind::Menu) };
        let laid = |own| if title.is_some() { jump(px, w, &many, own) } else { plain(px, w, &many) };
        let plan = laid((0, false));
        let (at, out) = self.menu_at(point, about, (w, plan.high, round));
        let high = unfolds(px, more.len());
        let up = self.opens_up(at, high);
        let (plan, at) = if open { (laid((more.len(), up)), Shape { y: if up { at.y - high } else { at.y }, h: at.h + high, ..at }) } else { (plan, at) };
        let h = plan.high;

        let stand = Stand::new(painter, w)?;
        // (The light is under the words: they are on a page of their own, over that of what is behind them.)
        let ground = stand.piece(w as u32, h as u32)?;
        let page = stand.piece(w as u32, h as u32)?;
        ground.put(0.0, h)?;
        page.put(0.0, h)?;
        stand.tall(h, None)?;
        let inside = px(INSIDE);
        ground.surface.paint(|dc| {
            if let Some(y) = plan.band {
                fill(dc, Shape { x: inside, y, w: w - 2.0 * inside, h: h - inside - y, r: 0.0 }, BAND[0])?;
                fill(dc, Shape { x: inside, y, w: w - 2.0 * inside, h: 1.0, r: 0.0 }, BAND[1])?;
            }
            if title.is_none() && listed.is_none() {
                for (n, tint) in LINES.into_iter().enumerate() {
                    let n = n as f32;
                    fill(dc, Shape { x: px(GUTTER) + n, y: px(EDGE), w: 1.0, h: h - 2.0 * px(EDGE), r: 0.0 }, tint)?;
                    plan.lines.iter().try_for_each(|y| fill(dc, Shape { x: px(GUTTER) + 1.0, y: y + n, w: w - px(GUTTER) - 1.0 - px(EDGE), h: 1.0, r: 0.0 }, tint))?;
                }
            }
            Ok(())
        })?;
        page.surface.paint(|dc| {
            groups.iter().flatten().zip(&plan.rows).chain(more.iter().zip(&plan.own)).try_for_each(|(item, at)| {
                let (sign, name) = if item.able { (self.glyph.tinted(SIGNED), &pen) } else { (self.glyph.tinted(FAINT), &pen.tinted(FAINT)) };
                let ((gw, gh), (_, th)) = (sign.measure(item.sign)?, name.measure(&item.name)?);
                let x = px(if title.is_some() { INSIDE + SIGNS } else { SIGN_AT });
                if let Some(p) = listed.flatten() {
                    picture(dc, &p.bgra, (p.w, p.h), (x, at.y + ((at.h - p.h as f32) / 2.0).round()), (p.w as f32, p.h as f32))?;
                }
                sign.draw(dc, item.sign, x + ((px(SIGN) - gw) / 2.0).round(), at.y + ((at.h - gh) / 2.0).round(), f32::MAX)?;
                name.draw(dc, &item.name, px(from), at.y + ((at.h - th) / 2.0).round(), w - px(from) - px(end) + px(6.0))
            })?;
            let Some(title) = title else { return Ok(()) };
            let (blue, x, mut room) = (pen.tinted(BLUE), px(INSIDE + SIGNS), w - 2.0 * px(INSIDE + SIGNS));
            let (tw, th) = blue.measure(title)?;
            let middle = plan.name + px(TITLE / 2.0);
            if !more.is_empty() {
                let (sign, what) = (self.glyph.tinted(SIGNED), if up != open { "\u{E70E}" } else { "\u{E70D}" });
                let (gw, gh) = sign.measure(what)?;
                sign.draw(dc, what, x + room - gw, middle - (gh / 2.0).round(), f32::MAX)?;
                room -= gw + px(6.0);
            }
            blue.draw(dc, title, x, middle - (th / 2.0).round(), room)?;
            let left = room - tw - px(6.0);
            if left > px(8.0) { fill(dc, Shape { x: x + tw + px(6.0), y: middle, w: left, h: 1.0, r: 0.0 }, RULE) } else { Ok(()) }
        })?;
        let light = flyout::light(painter, scale, if listed.is_some() { &BLUE_LIT } else { &flyout::CHOSEN })?;
        light.plates.iter().try_for_each(|p| ground.surface.visual().hold(p.visual()))?;

        let named = Shape { x: px(INSIDE + LIT), y: plan.name + ((px(TITLE) - px(TALL)) / 2.0).round(), w: w - 2.0 * px(INSIDE + LIT), h: px(TALL), r: px(ROUND) };
        let named = (!more.is_empty()).then_some((named, Act::More, true));
        let (own, rest) = (plan.own.into_iter().zip(&more), plan.rows.into_iter().zip(groups.iter().flatten()));
        // (From top to bottom, for the keys.)
        let mut rows: Vec<Row> = named.into_iter().chain(own.chain(rest).map(|(at, item)| (at, item.act, item.able))).collect();
        rows.sort_by(|a, b| a.0.y.total_cmp(&b.0.y));
        let list = List { rows, more: None, unfolded: open, light: Lamp::Two(light), _page: page, ground, stand };
        let framed = title.is_some();
        self.menu_comes(point, about, (at, out), list, |bar, at| match &bar.flat {
            Some(f) if framed => f.dye().jump(&f.ground, &bar.screen, at),
            _ => bar.pane(engine, at, PANE, kind),
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::bar::seen::{SIZE, Seen};
    use super::*;
    use lumbak_core::settings::Look;
    use lumbak_platform::wins::Win;

    fn app(windows: usize) -> Button {
        let windows = (0..windows).map(|n| Win { hwnd: n as isize + 1, title: String::new(), app: r"C:\Made up\1.exe".into(), minimized: false }).collect();
        Button { app: r"C:\Made up\1.exe".into(), windows, recent: 0 }
    }

    fn open(trial: &mut Seen, name: &str, windows: usize) -> Result<()> {
        let app = app(windows);
        let about = About { on: Hit::App(1), name, of: Of::App(&app, true, offers::Can::default()) };
        trial.bar.menu(&trial.engine, &trial.painter, (150.0, SIZE.1 as f32 - 20.0), Some(&about))
    }

    /// The pointer goes to that item, which is there for it.
    fn point(trial: &mut Seen, act: Act) -> Result<Shape> {
        let at = trial.bar.acts().into_iter().find(|a| a.0 == act).map(|a| a.1).ok_or(windows::Win32::Foundation::E_FAIL)?;
        let (x, y) = (at.x + at.w / 2.0, at.y + at.h / 2.0);
        assert_eq!(trial.bar.act_at(x, y), Some(act));
        trial.bar.point_menu(Some((x, y)))?;
        Ok(at)
    }

    #[test]
    fn the_last_group_is_on_the_band_and_one_alone_is_on_the_sheet() {
        let plan = jump(|v| v, 261.0, &[3, 2], (0, false));
        assert_eq!(plan.rows.iter().map(|r| r.y).collect::<Vec<_>>(), [35.0, 57.0, 79.0, 115.0, 137.0]);
        assert_eq!((plan.band, plan.high), (Some(108.0), 159.0 + 5.0 + 7.0));
        assert_eq!(jump(|v| v, 261.0, &[3], (0, false)).band, None);
    }

    #[test]
    fn a_plain_one_has_a_line_between_its_groups() {
        let plan = plain(|v| v, 180.0, &[2, 1]);
        assert_eq!(plan.rows.iter().map(|r| r.y).collect::<Vec<_>>(), [3.0, 25.0, 54.0]);
        assert_eq!((plan.lines, plan.high), (vec![50.0], 79.0));
    }

    #[test]
    fn an_app_has_a_white_sheet_in_glass_over_its_icon() -> Result<()> {
        let mut trial = Seen::new(Look::Windows7, false, 1.0)?;
        open(&mut trial, "An app that is made up", 2)?;
        let at = trial.bar.menu.as_ref().map(|m| m.at).ok_or(windows::Win32::Foundation::E_FAIL)?;
        assert_eq!((at.w, at.y + at.h), (261.0, SIZE.1 as f32 - 40.0 - 8.0));
        let on = point(&mut trial, Act::New)?;
        let seen = trial.seen("menu7-app")?;
        // White beside the title, and blue on the item: its light is under the words, not over them.
        let [b, _, r, _] = seen.at((on.x + on.w - 6.0) as i32, (on.y + 12.0) as i32);
        assert!(b > 240 && r < 225, "{b} {r}");
        point(&mut trial, Act::Close)?;
        trial.seen("menu7-app-foot")?;
        // Another one is another menu, where that is; the first goes.
        let gone = trial.bar.gone.len();
        open(&mut trial, "A name that is so long that there can be no room for all of it in a menu, whatever is done", 0)?;
        assert_eq!(trial.bar.gone.len(), gone + 1);
        trial.seen("menu7-app-shut")?;
        Ok(())
    }

    #[test]
    fn the_bars_own_and_a_things_of_start_are_plain() -> Result<()> {
        let mut trial = Seen::new(Look::Windows7, false, 1.0)?;
        trial.bar.menu(&trial.engine, &trial.painter, (560.0, SIZE.1 as f32 - 20.0), None)?;
        point(&mut trial, Act::Settings)?;
        trial.seen("menu7-bar")?;
        // The keys go over its items, and Enter says which.
        trial.bar.menu_key(0x28)?;
        assert_eq!(trial.bar.menu_key(0x0D)?, Some(Act::Tasks));
        let thing = offers::Thing { can: offers::Can { elevate: true, place: true, uninstall: true, ..Default::default() }, on_bar: true, ..Default::default() };
        trial.bar.menu(&trial.engine, &trial.painter, (300.0, 400.0), Some(&About { on: Hit::Found(None), name: "A thing", of: Of::Thing(thing) }))?;
        point(&mut trial, Act::Thing(offers::Do::Place))?;
        trial.seen("menu7-thing")?;
        trial.bar.menu_away()?;
        assert!(!trial.bar.menu_shown());
        Ok(())
    }

    #[test]
    fn under_a_bar_at_the_top_and_bigger_a_widgets_is_a_jump_list_too() -> Result<()> {
        let mut trial = Seen::new(Look::Windows7, true, 1.5)?;
        trial.bar.menu(&trial.engine, &trial.painter, (600.0, 20.0), Some(&About::widget(Widget::Load)))?;
        point(&mut trial, Act::Hide(Widget::Load))?;
        trial.seen("menu7-top")?;
        assert!(trial.bar.menu.as_ref().is_some_and(|m| m.at.y == 60.0 + 12.0));
        Ok(())
    }
}
