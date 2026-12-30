//! What each step of the tour says, offers and shows; and the row of buttons under it.
use super::*;

/// A step's name, and the line under it.
pub(super) fn told(step: Step) -> (&'static str, &'static str) {
    let say = crate::say::<&'static str>;
    match step {
        Step::Hello => (say("Hi, I'm lumbak", "Hola, soy lumbak"), say("Your new taskbar. A few quick choices and it is yours.", "Tu nueva barra de tareas. Eliges un par de cosas y es tuya.")),
        Step::Look => (say("Your bar", "Tu barra"), say("Pick a style. The bar changes as you do.", "Elige un estilo. La barra cambia al momento.")),
        Step::Colour => (say("Your color", "Tu color"), say("Any other color is in Settings, under Appearance.", "Cualquier otro color está en Ajustes, en Apariencia.")),
        Step::Know => (say("Good to know", "Conviene saberlo"), say("Three things, and you know your way around.", "Tres cosas y ya te manejas.")),
        Step::Ready => (say("All set", "Todo listo"), say("Everything here can be changed later, in Settings.", "Todo esto se puede cambiar luego en Ajustes.")),
    }
}

/// The three things to know, each with what it is about. Windows' looks have no main pill and aren't put in order.
pub(super) fn lessons(flat: bool) -> [(&'static str, &'static str); 3] {
    let say = crate::say::<&'static str>;
    [
        if flat {
            (say("Everything opens from the bar", "Todo se abre desde la barra"), say("Click the sound, the clock or the notifications for their panels.", "Haz clic en el sonido, el reloj o los avisos y sale su panel."))
        } else {
            (say("The main pill", "La píldora principal"), say("It tells what is going on: a song, a notification. Click it for more.", "Cuenta lo que pasa: una canción, un aviso. Haz clic para ver más."))
        },
        (say("Right click for the options", "Clic derecho para las opciones"), say("On the bar, its settings. On an app, what you can do with it.", "En la barra, sus ajustes. En una app, lo que puedes hacer con ella.")),
        if flat {
            (say("Your apps, in your order", "Tus apps, en tu orden"), say("Drag them along the bar. A right click pins one there.", "Arrástralas por la barra. Con clic derecho se anclan."))
        } else {
            (say("Put it in your order", "Ponla en tu orden"), say("Drag the apps, and any other part of the bar too.", "Arrastra las apps, y también cualquier otra parte de la barra."))
        },
    ]
}

impl Plan<'_> {
    /// What that step holds, `w` px across.
    pub(super) fn step(&mut self, step: Step, chosen: &Settings, w: f32) -> Result<()> {
        let say = crate::say::<&'static str>;
        let (name, line) = told(step);
        let (x, top) = (self.px(EDGE), self.px(FIRST));
        let inner = w - 2.0 * x;
        // At its ends the character is over what it says; between them, what there is to choose is under it.
        if let Some((_, y)) = stands(step) {
            for (pen, what, y) in [(Pen::Title, name, y), (Pen::Dim, line, y + 34.0)] {
                let wide = self.wide(pen, what)?;
                self.word(pen, what, ((w - wide) / 2.0).round(), self.px(y), inner)?;
            }
        } else {
            self.word(Pen::Title, name, x, self.px(180.0), inner)?;
            self.word(Pen::Dim, line, x, self.px(212.0), inner)?;
        }
        match step {
            Step::Hello => {}
            // (It has no more height than for two lines.)
            Step::Look => _ = self.looks(x, top, inner, 4, chosen)?,
            Step::Colour => {
                // (All but the last, picked by hand: that takes the settings' own card.)
                let mut offered = icons::accents(chosen, false);
                offered.pop();
                let end = self.rows(x, top, inner, &[(
                    say("Accent color", "Color de acento"),
                    say("On whatever is on or chosen.", "En todo lo que está encendido o elegido."),
                    Control::Swatches(&offered),
                    true,
                )])?;
                if chosen.look.flat() {
                    self.note(say("This style has a glass of its own: that is all there is to choose.", "Este estilo tiene su propio cristal: no hay más que elegir."), x, end, inner)?;
                } else {
                    let glass = |glass, name| (glass, name, Settings { islands_glass: glass, ..chosen.clone() }, chosen.islands_glass == glass);
                    let end = self.cards((x, end + self.px(14.0), inner), &[glass(Glass::Blur, say("Blurred", "Borroso")), glass(Glass::Liquid, say("Liquid", "Líquido"))], Plan::glass, true)?;
                    self.note(say("What the bar is made of.", "De qué está hecha la barra."), x, end, inner)?;
                }
            }
            Step::Know => {
                let (pad, pic, gap) = (self.px(8.0), (self.px(PICTURE), self.px(CARD.0)), self.px(9.0));
                let high = pic.1 + 2.0 * pad;
                for (n, (name, about)) in lessons(chosen.look.flat()).into_iter().enumerate() {
                    let at = Shape { x, y: top + n as f32 * (high + gap), w: inner, h: high, r: self.px(14.0) };
                    self.fill(at, RAISED);
                    self.desk(1.0, Shape { x: at.x + pad, y: at.y + pad, w: pic.0, h: pic.1, r: 0.0 }, |plan, at| plan.lesson(n, chosen.look, at));
                    let (from, mid) = (at.x + pad + pic.0 + self.px(18.0), at.y + high / 2.0);
                    let room = at.x + at.w - pad - from;
                    self.word(Pen::Face, name, from, mid - self.px(10.0), room)?;
                    self.word(Pen::Dim, about, from, mid + self.px(11.0), room)?;
                }
            }
            Step::Ready => {
                let wide = self.px(460.0).min(inner);
                self.rows(((w - wide) / 2.0).round(), self.px(372.0), wide, &[
                    switch(chosen, |s| &mut s.start_with_windows, say("Start with Windows", "Iniciar con Windows"), say("The bar is there when you sign in.", "La barra está ahí al iniciar sesión."), true),
                ])?;
            }
        }
        Ok(())
    }

    /// The strip under it: back (or away, from the first), which step it is, and on.
    pub(super) fn foot(&mut self, step: Step, w: f32) -> Result<()> {
        let say = crate::say::<&'static str>;
        let (edge, high, mid) = (self.px(EDGE), self.px(34.0), self.px(FOOT / 2.0 - 4.0));
        let place = |x: f32, w: f32| Shape { x, y: mid - high / 2.0, w, h: high, r: high / 2.0 };
        let (quiet, to) = step.beside(true).map_or((say("Skip", "Saltar"), Ask::Leave), |to| (say("Back", "Atrás"), Ask::To(to)));
        let (wide, pad) = (self.wide(Pen::Dim, quiet)?, self.px(16.0));
        self.word(Pen::Dim, quiet, edge, mid, f32::MAX)?;
        self.spots.push((place(edge - pad, wide + 2.0 * pad), Act::Tour(to)));

        let on = match step {
            Step::Hello => say("Start", "Empezar"),
            Step::Ready => say("Done", "Listo"),
            _ => say("Next", "Siguiente"),
        };
        let word = self.wide(Pen::Face, on)?;
        let wide = (word + self.px(44.0)).max(self.px(104.0));
        let lit = place(w - edge - wide, wide);
        self.moving.push(Moving { at: lit, opacity: 1.0, knob: false });
        self.word(Pen::Face, on, lit.x + ((wide - word) / 2.0).round(), mid, f32::MAX)?;
        self.spots.push((lit, Act::Tour(step.main())));
        if step == Step::Ready {
            let what = say("Open settings", "Abrir ajustes");
            let wide = self.wide(Pen::Face, what)? + self.px(36.0);
            let at = place(lit.x - self.px(10.0) - wide, wide);
            self.fill(at, RAISED);
            self.word(Pen::Face, what, at.x + self.px(18.0), mid, f32::MAX)?;
            self.spots.push((at, Act::Tour(Ask::Settings)));
        }

        // The dots, and the longer one that goes from one to the next.
        let (dot, apart) = (self.px(6.0), self.px(18.0));
        let from = ((w - apart * (Step::ALL.len() - 1) as f32) / 2.0).round();
        for n in 0..Step::ALL.len() {
            self.fill(Shape { x: from + apart * n as f32 - dot / 2.0, y: mid - dot / 2.0, w: dot, h: dot, r: dot / 2.0 }, Color { A: 60, ..WHITE });
        }
        self.moving.push(Moving { at: Shape { x: from + apart * step as usize as f32 - dot * 1.5, y: mid - dot / 2.0, w: 3.0 * dot, h: dot, r: dot / 2.0 }, opacity: 1.0, knob: false });
        Ok(())
    }

    /// Lines of a window with a pill over them: blurred, nothing of them is told; liquid, they bend under its edge.
    pub(super) fn glass(&mut self, glass: Glass, at: Shape) {
        let s = self.scale;
        let px = |v: f32| (v * s).round();
        let mut block = |x: f32, y: f32, w: f32, h: f32, r: f32, tint: Color| self.fills.push((Shape { x: at.x + x, y: at.y + y, w, h, r }, tint));
        let (mid, w, h) = ((at.w / 2.0).round(), px(136.0), px(30.0));
        let (x, y) = (mid - w / 2.0, ((at.h - h) / 2.0).round());
        let stripes = [(-84.0, 14.0), (-52.0, 8.0), (-26.0, 18.0), (12.0, 10.0), (40.0, 16.0), (76.0, 8.0)];
        let stripe = |n: usize| if n.is_multiple_of(2) { Color { A: 150, ..WHITE } } else { accent::now() };
        for (n, (from, wide)) in stripes.into_iter().enumerate() {
            block(mid + px(from), px(12.0), px(wide), at.h - px(24.0), px(2.0), stripe(n));
        }
        if glass == Glass::Blur {
            block(x, y, w, h, h / 2.0, Color { A: 236, R: 62, G: 72, B: 100 });
            return;
        }
        // Its rim is light, and inside it what is behind is there, closer together.
        let rim = px(1.5).max(1.0);
        block(x, y, w, h, h / 2.0, Color { A: 230, ..WHITE });
        block(x + rim, y + rim, w - 2.0 * rim, h - 2.0 * rim, h / 2.0 - rim, Color { A: 255, R: 34, G: 42, B: 68 });
        for (n, (from, wide)) in stripes.into_iter().enumerate() {
            block(mid + px(from * 0.62), y + px(5.0), px(wide * 0.62), h - px(10.0), px(2.0), stripe(n));
        }
    }

    /// The bar as `look` has it, and on it thing `n` to know: a panel over what it comes out of, a right click with its
    /// menu, or a part that is being dragged.
    pub(super) fn lesson(&mut self, n: usize, look: Look, at: Shape) {
        self.picture(look, at);
        let s = self.scale;
        let px = |v: f32| (v * s).round();
        let mut block = |x: f32, y: f32, w: f32, h: f32, r: f32, tint: Color| self.fills.push((Shape { x: at.x + x, y: at.y + y, w, h, r }, tint));
        let (flat, islands, mac) = (look.flat(), look == Look::Islands, look == Look::Macos);
        let (lit, light, line) = (accent::now(), Color { A: 215, ..WHITE }, Color { A: 110, ..WHITE });
        // (`picture` has its pills in the middle and its other bars from side to side.)
        let (pills, over, r) = (((at.w - px(134.0)) / 2.0).round(), at.h - px(if islands { 20.0 } else { 18.0 }), px(if flat { 1.0 } else { 6.0 }));
        match n {
            0 => {
                let (w, h) = (px(58.0), px(42.0));
                // (Under the menu bar.)
                let over = if mac { px(10.0) + h } else { over };
                let x = if flat { at.w - w - px(4.0) } else if islands { pills } else { px(5.0) };
                block(x, over - h, w, h, r, DARK);
                block(x + px(7.0), over - h + px(8.0), px(12.0), px(12.0), px(3.0), lit);
                block(x + px(24.0), over - h + px(9.0), px(26.0), px(3.0), px(1.5), light);
                block(x + px(24.0), over - h + px(15.0), px(18.0), px(3.0), px(1.5), line);
                block(x + px(7.0), over - h + px(27.0), w - px(14.0), px(3.0), px(1.5), line);
                block(x + px(7.0), over - h + px(33.0), px(30.0), px(3.0), px(1.5), line);
                // What it comes out of.
                if islands {
                    block(x, at.h - px(16.0), px(26.0), px(11.0), px(5.5), lit);
                    block(x + px(6.0), at.h - px(12.0), px(14.0), px(3.0), px(1.5), light);
                } else if mac {
                    block(px(5.0), px(2.0), px(20.0), px(3.0), px(1.5), lit);
                } else {
                    block(if flat { at.w - px(22.0) } else { px(8.0) }, at.h - px(8.0), px(16.0), px(3.0), px(1.5), lit);
                }
            }
            1 => {
                let (w, h) = (px(48.0), px(40.0));
                let x = if flat { px(20.0) } else { (at.w / 2.0).round() - px(26.0) };
                block(x, over - h, w, h, r, DARK);
                block(x + px(4.0), over - h + px(4.0), w - px(8.0), px(10.0), r.min(px(3.0)), Color { A: 150, ..lit });
                for n in 0..3 {
                    block(x + px(8.0), over - h + px(7.5 + 11.0 * n as f32), px([26.0, 30.0, 20.0][n]), px(3.0), px(1.5), if n == 0 { light } else { line });
                }
                // The mouse, its right button down.
                let (x, y) = (x + w + px(9.0), over - px(32.0));
                block(x, y, px(18.0), px(26.0), px(9.0), light);
                block(x + px(9.0), y, px(9.0), px(12.0), px(4.0), lit);
                block(x + px(8.0), y, px(1.0).max(1.0), px(12.0), 0.0, Color { A: 255, R: 44, G: 54, B: 84 });
            }
            _ if flat => {
                // An app, up from its row.
                block(px(46.0), over - px(14.0), px(11.0), px(11.0), px(1.0), lit);
                block(px(50.0), over - px(1.0), px(3.0), px(3.0), px(1.5), line);
            }
            _ if mac => {
                // A widget, down from the menu bar.
                block(at.w - px(40.0), px(12.0), px(26.0), px(14.0), px(7.0), lit);
                block(at.w - px(34.0), px(17.5), px(14.0), px(3.0), px(1.5), light);
            }
            _ => {
                // A pill, up from its place.
                let (x, y) = if islands { (pills + px(86.0), at.h - px(16.0)) } else { (at.w - px(26.0), at.h - px(12.0)) };
                if islands {
                    block(x, y, px(20.0), px(11.0), px(5.5), Color { A: 255, R: 44, G: 54, B: 84 });
                }
                block(x, y, px(20.0), px(11.0), px(5.5), Color { A: 46, ..WHITE });
                block(x - px(13.0), y - px(24.0), px(26.0), px(14.0), px(7.0), lit);
                block(x - px(7.0), y - px(18.5), px(14.0), px(3.0), px(1.5), light);
            }
        }
    }
}
