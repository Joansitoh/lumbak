//! Letters: a typeface at a size, measured and drawn, and digits that change one by one.

use crate::Holds;
use super::*;

/// A way of writing: typeface, size, weight and colour. Make it once and keep it.
#[derive(Clone)]
pub struct Text {
    fonts: IDWriteFactory,
    look: IDWriteRenderingParams,
    format: IDWriteTextFormat,
    /// Every figure as wide as the others: a number that counts doesn't change the width of what it is in.
    figures: IDWriteTypography,
    colour: Color,
}

impl Text {
    /// The typeface chosen: ours, or Windows' own. `size` in physical px, `weight` from 100 to 900 (400 is regular).
    pub fn new(painter: &Painter, size: f32, weight: u16, colour: Color) -> Result<Self> {
        if let (true, Some(inter)) = (painter.ours.get(), &painter.inter) {
            let text = Self::made(painter, h!("Inter"), Some(inter), size * ALIKE, weight, DWRITE_FONT_STYLE_NORMAL, colour)?;
            unsafe {
                // Its lines are as high as Segoe UI's, and stand where they do: what is laid out for one is for the other.
                text.format.SetLineSpacing(DWRITE_LINE_SPACING_METHOD_UNIFORM, size * 1.33, size * 1.079)?;
                // Its titles have a cut of their own, by the size. (Windows 10 before 2004 has no way to ask for it.)
                if let Ok(format) = text.format.cast::<IDWriteTextFormat3>() {
                    format.SetAutomaticFontAxes(DWRITE_AUTOMATIC_FONT_AXES_OPTICAL_SIZE)?;
                }
            }
            return Ok(text);
        }
        // The typeface has a cut for reading and one for titles.
        // ponytail: chosen by physical px, so between 100 and 200 % titles of 20 to 28 px keep the
        // reading cut. Pass the screen's scale if that ever shows.
        let cut = if size > 28.0 { w!("Segoe UI Variable Display") } else { w!("Segoe UI Variable Text") };
        Self::of(painter, unsafe { cut.to_hstring() }, "Segoe UI", size, weight, colour)
    }

    /// Windows' icon font: what it draws are glyphs such as `"\u{E700}"`.
    pub fn glyphs(painter: &Painter, size: f32, colour: Color) -> Result<Self> {
        Self::of(painter, "Segoe Fluent Icons".into(), "Segoe MDL2 Assets", size, 400, colour)
    }

    /// Windows 10's own typeface, by its name.
    pub fn plain(painter: &Painter, size: f32, weight: u16, colour: Color) -> Result<Self> {
        Self::of(painter, "Segoe UI".into(), "Segoe UI", size, weight, colour)
    }

    /// The same, leaning.
    pub fn leaning(painter: &Painter, size: f32, colour: Color) -> Result<Self> {
        Self::cut(painter, "Segoe UI".into(), "Segoe UI", size, 400, DWRITE_FONT_STYLE_ITALIC, colour)
    }

    /// And its icon font.
    pub fn plain_glyphs(painter: &Painter, size: f32, colour: Color) -> Result<Self> {
        Self::of(painter, "Segoe MDL2 Assets".into(), "Segoe Fluent Icons", size, 400, colour)
    }

    /// The typeface of that name, which every Windows has (or Segoe UI where it doesn't).
    pub fn named(painter: &Painter, family: &str, size: f32, weight: u16, colour: Color) -> Result<Self> {
        Self::of(painter, family.into(), "Segoe UI", size, weight, colour)
    }

    fn of(painter: &Painter, family: HSTRING, or: &str, size: f32, weight: u16, colour: Color) -> Result<Self> {
        Self::cut(painter, family, or, size, weight, DWRITE_FONT_STYLE_NORMAL, colour)
    }

    fn cut(painter: &Painter, family: HSTRING, or: &str, size: f32, weight: u16, style: DWRITE_FONT_STYLE, colour: Color) -> Result<Self> {
        let family = if painter.has(&family) { family } else { or.into() };
        Self::made(painter, &family, None, size, weight, style, colour)
    }

    fn made(painter: &Painter, family: &HSTRING, of: Option<&IDWriteFontCollection>, size: f32, weight: u16, style: DWRITE_FONT_STYLE, colour: Color) -> Result<Self> {
        unsafe {
            let format = painter.fonts.CreateTextFormat(family, of, DWRITE_FONT_WEIGHT(weight as i32), style, DWRITE_FONT_STRETCH_NORMAL, size, w!(""))?;
            format.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
            let dots = painter.fonts.CreateEllipsisTrimmingSign(&format)?;
            format.SetTrimming(&DWRITE_TRIMMING { granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER, ..Default::default() }, &dots)?;
            let figures = painter.fonts.CreateTypography()?;
            figures.AddFontFeature(DWRITE_FONT_FEATURE { nameTag: DWRITE_FONT_FEATURE_TAG_TABULAR_FIGURES, parameter: 1 })?;
            Ok(Text { fonts: painter.fonts.clone(), look: painter.look.clone(), format, figures, colour })
        }
    }

    pub(super) fn layout(&self, text: &str, room: f32) -> Result<(IDWriteTextLayout, DWRITE_TEXT_METRICS)> {
        let text: Vec<u16> = text.encode_utf16().collect();
        let mut m = DWRITE_TEXT_METRICS::default();
        unsafe {
            let l = self.fonts.CreateTextLayout(&text, &self.format, room.clamp(0.0, 1e5), 1e5)?;
            // Only the figures: Inter makes a hyphen as wide as one too, and "Wi-Fi" would come apart.
            let figure = |c: &u16| (48..58).contains(c);
            let mut at = 0;
            for run in text.chunk_by(|a, b| figure(a) == figure(b)) {
                if figure(&run[0]) {
                    l.SetTypography(&self.figures, DWRITE_TEXT_RANGE { startPosition: at, length: run.len() as u32 })?;
                }
                at += run.len() as u32;
            }
            l.GetMetrics(&mut m)?;
            Ok((l, m))
        }
    }

    /// The same way of writing in another colour. (It looks for no fonts: cheap, no need to keep it.)
    pub fn tinted(&self, colour: Color) -> Self {
        Text { fonts: self.fonts.clone(), look: self.look.clone(), format: self.format.clone(), figures: self.figures.clone(), colour }
    }

    pub fn colour(&self) -> Color {
        self.colour
    }

    /// The whole px one line of `text` takes: width and height.
    pub fn measure(&self, text: &str) -> Result<(f32, f32)> {
        let (_, m) = self.layout(text, f32::MAX)?;
        Ok((m.widthIncludingTrailingWhitespace.ceil(), m.height.ceil()))
    }

    /// One line with its top left corner at `x`, `y`, ending in an ellipsis if it is wider than `room`
    /// (`f32::MAX`: all of it).
    pub fn draw(&self, dc: &Context, text: &str, x: f32, y: f32, room: f32) -> Result<()> {
        self.ink(dc, &self.layout(text, room)?.0, x, y)
    }

    /// One line, a sign or a word, in the middle of `at`.
    pub fn centred(&self, dc: &Context, text: &str, at: Shape) -> Result<()> {
        let (layout, m) = self.layout(text, f32::MAX)?;
        let (x, y) = at.middle(m.widthIncludingTrailingWhitespace.ceil(), m.height.ceil());
        self.ink(dc, &layout, x, y)
    }

    /// `text` in as many lines of `room` px as it takes, `lines` at most: past them it ends in an ellipsis.
    fn block(&self, text: &str, room: f32, lines: usize) -> Result<(IDWriteTextLayout, f32)> {
        let (most, (layout, mut m)) = (self.measure("0")?.1 * lines as f32, self.layout(text, room)?);
        unsafe {
            layout.SetWordWrapping(DWRITE_WORD_WRAPPING_WRAP)?;
            layout.SetMaxHeight(most)?;
            layout.GetMetrics(&mut m)?;
        }
        Ok((layout, m.height.ceil().min(most)))
    }

    /// How high that is, px.
    pub fn high(&self, text: &str, room: f32, lines: usize) -> Result<f32> {
        Ok(self.block(text, room, lines)?.1)
    }

    /// Where on that its words are, each from where it begins in `text` (`from`, in order) to the next: one that goes over to
    /// another line has a place on each.
    pub fn places(&self, text: &str, room: f32, lines: usize, from: &[usize]) -> Result<Vec<(usize, Shape)>> {
        let (layout, high) = self.block(text, room, lines)?;
        // (DirectWrite counts as Windows does. A place that is in the middle of a letter is none.)
        let count = |to: usize| text.get(..to).map(|t| t.encode_utf16().count() as u32);
        let mut places = Vec::new();
        for (n, start) in from.iter().enumerate() {
            let (Some(start), Some(end)) = (count(*start), count(from.get(n + 1).copied().unwrap_or(text.len()))) else { continue };
            let (mut found, mut many) = ([DWRITE_HIT_TEST_METRICS::default(); 8], 0);
            if unsafe { layout.HitTestTextRange(start, end.saturating_sub(start), 0.0, 0.0, Some(&mut found), &mut many) }.is_err() {
                continue; // (in more parts than any word is)
            }
            let seen = found.iter().take(many as usize).filter(|m| m.width > 0.0 && m.top < high);
            places.extend(seen.map(|m| (n, Shape { x: m.left, y: m.top, w: m.width, h: m.height, r: 0.0 })));
        }
        Ok(places)
    }

    /// And drawn, with its top left corner at `x`, `y`.
    pub fn write(&self, dc: &Context, text: &str, (x, y): (f32, f32), room: f32, lines: usize) -> Result<()> {
        self.ink(dc, &self.block(text, room, lines)?.0, x, y)
    }

    fn ink(&self, dc: &Context, layout: &IDWriteTextLayout, x: f32, y: f32) -> Result<()> {
        unsafe {
            // ClearType needs to know the colour behind, and behind us there is glass.
            dc.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
            dc.SetTextRenderingParams(&self.look);
            let brush = dc.CreateSolidColorBrush(&colour(self.colour), None)?;
            dc.DrawTextLayout(Vector2 { X: x.round(), Y: y.round() }, layout, &brush, D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT);
        }
        Ok(())
    }
}

/// A few characters that change often (a number that counts), shown without painting: every
/// character they can show is painted once, side by side, and each place on the screen is a window
/// onto that strip, moved to the character it shows. A change is a few numbers given to Windows.
pub struct Digits {
    holder: SpriteVisual,
    places: Vec<(SpriteVisual, CompositionSurfaceBrush)>,
    /// Each character of the strip: where it starts in it, and how wide it is.
    cells: Vec<(char, f32, f32)>,
    high: f32,
    /// What each place shows, and where it stands.
    shown: RefCell<Vec<(Option<char>, f32)>>,
    _strip: Surface,
}

impl Digits {
    /// `places` characters at most, out of those in `of`, written as `text` writes.
    pub fn new(painter: &Painter, text: &Text, of: &str, places: usize) -> Result<Self> {
        let (mut cells, mut wide, mut high) = (Vec::new(), 0.0, 0.0f32);
        for c in of.chars() {
            let (w, h) = text.measure(c.encode_utf8(&mut [0; 4]))?;
            cells.push((c, wide, w));
            (wide, high) = (wide + w, high.max(h));
        }
        let strip = Surface::new(painter, wide as u32, high as u32)?;
        strip.paint(|dc| cells.iter().try_for_each(|(c, x, _)| text.draw(dc, c.encode_utf8(&mut [0; 4]), *x, 0.0, f32::MAX)))?;
        let holder = painter.comp.CreateSpriteVisual()?;
        let mut all = Vec::new();
        for _ in 0..places {
            let brush = painter.comp.CreateSurfaceBrushWithSurface(&strip.surface)?;
            brush.SetStretch(CompositionStretch::None)?;
            brush.SetHorizontalAlignmentRatio(0.0)?;
            brush.SetVerticalAlignmentRatio(0.0)?;
            let place = painter.comp.CreateSpriteVisual()?;
            place.SetBrush(&brush)?;
            holder.hold(&place)?;
            all.push((place, brush));
        }
        Ok(Digits { holder, shown: RefCell::new(vec![(None, 0.0); places]), places: all, cells, high, _strip: strip })
    }

    /// Put it in something (its children) and give it its place there.
    pub fn visual(&self) -> &SpriteVisual {
        &self.holder
    }

    /// Its top left corner within what holds it, in whole px.
    pub fn place(&self, x: f32, y: f32) -> Result<()> {
        self.holder.SetOffset(Vector3 { X: x.round(), Y: y.round(), Z: 0.0 })
    }

    /// Fade to `opacity` (0 to 1), a short one.
    pub fn fade(&self, opacity: f32) -> Result<()> {
        let fade = self.holder.Compositor()?.CreateScalarKeyFrameAnimation()?;
        fade.InsertKeyFrame(1.0, opacity)?;
        fade.SetDuration(TimeSpan { Duration: 1_600_000 })?;
        self.holder.StartAnimation(h!("Opacity"), &fade)
    }

    /// How high a character is, px.
    pub fn high(&self) -> f32 {
        self.high
    }

    /// How wide `text` is as shown here, px: for what has to end at a place.
    pub fn wide(&self, text: &str) -> f32 {
        text.chars().filter_map(|c| self.cells.iter().find(|cell| cell.0 == c)).map(|cell| cell.2).sum()
    }

    /// Show `text`, from the left. A character that isn't in the strip, and a place past the text's
    /// end, show nothing. Only the places that change are touched.
    pub fn show(&self, text: &str) -> Result<()> {
        let (mut shown, mut chars, mut x) = (self.shown.borrow_mut(), text.chars(), 0.0);
        for ((place, brush), was) in self.places.iter().zip(shown.iter_mut()) {
            let c = chars.next();
            let (left, w) = c.and_then(|c| self.cells.iter().find(|cell| cell.0 == c)).map_or((0.0, 0.0), |cell| (cell.1, cell.2));
            if *was != (c, x) {
                brush.SetOffset(Vector2 { X: -left, Y: 0.0 })?;
                place.SetSize(Vector2 { X: w, Y: self.high })?;
                place.SetOffset(Vector3 { X: x, Y: 0.0, Z: 0.0 })?;
                *was = (c, x);
            }
            x += w;
        }
        Ok(())
    }
}
