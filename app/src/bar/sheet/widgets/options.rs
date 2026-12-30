//! What is on each widget's card.
use super::*;

/// The load's values as the card has them, in the order of the pill: each with its glyph and what the pill calls it. Both
/// ways of the network are one, as they are there.
pub(super) fn values() -> [(&'static [Load], &'static str, &'static str); 6] {
    let say = crate::say::<&'static str>;
    [
        (&[Load::Cpu], "\u{EEA1}", "CPU"),
        (&[Load::Ram], "\u{EEA0}", "RAM"),
        (&[Load::Gpu], "\u{E7F4}", "GPU"),
        (&[Load::Vram], "\u{E964}", "VRAM"),
        (&[Load::Disk], "\u{EDA2}", say("Disk", "Disco")),
        (&[Load::Down, Load::Up], "\u{E968}", say("Network", "Red")),
    ]
}

/// The kinds of device as the card has them, each with its name.
pub(super) fn kinds() -> [(Kind, &'static str); 5] {
    let say = crate::say::<&'static str>;
    Kind::ALL.map(|(kind, _)| {
        let name = match kind {
            Kind::Mouse => say("Mouse", "Ratón"),
            Kind::Keyboard => say("Keyboard", "Teclado"),
            Kind::Audio => say("Headphones", "Auriculares"),
            Kind::Gamepad => say("Controller", "Mando"),
            _ => say("Others", "Otros"),
        };
        (kind, name)
    })
}

impl<'a> Plan<'a> {
    /// Another part under those there are, as high as `draw` says.
    pub(in crate::bar::sheet) fn under(&self, parts: &mut Vec<Part<'a>>, key: impl Into<String>, draw: impl FnOnce(&mut Plan<'a>) -> Result<f32>) -> Result<()> {
        let mut plan = Plan { row: self.row, ..Plan::new(self.texts, self.scale) };
        let h = draw(&mut plan)?;
        parts.push(Part { key: key.into(), y: parts.last().map_or(0.0, |part| part.y + part.h), h, plan });
        Ok(())
    }

    /// What is under a head, `w` across.
    pub(super) fn options(&self, of: Of, w: f32, chosen: &Settings) -> Result<Vec<Part<'a>>> {
        let mut parts = Vec::new();
        match of {
            Of::Widget(Widget::Load) => self.load_parts(&mut parts, w, chosen)?,
            Of::Widget(Widget::Ai) => self.ai_parts(&mut parts, w, chosen)?,
            Of::Widget(Widget::Devices) => self.devices_parts(&mut parts, w, chosen)?,
            Of::Widget(Widget::Talk) => self.talk_parts(&mut parts, w, chosen)?,
            Of::Widget(Widget::Lumbi) => {
                let kept = crate::say("Your chats are kept on this PC. You can delete them from Lumbi's panel.", "Tus chats se guardan en este PC. Puedes eliminarlos desde el panel de Lumbi.");
                self.hint(&mut parts, "kept", w, kept, true)?;
            }
            Of::Widget(Widget::Notes) => {} // (its option is with the clock's, and it has no card)
            Of::Voice => self.voice_parts(&mut parts, w, chosen)?,
            Of::Mind => self.mind_parts(&mut parts, w, chosen)?,
            Of::Quick => self.quick_parts(&mut parts, w, chosen)?,
            Of::Connected => self.connected_parts(&mut parts, w, chosen)?,
            Of::Connect => self.connect_parts(&mut parts, w, chosen)?,
            Of::Seen => self.seen_parts(&mut parts, w, chosen)?,
        }
        Ok(parts)
    }

    /// The load's values, side by side; which drives, while the disk is one of them; how they are shown, and what a click does.
    pub(super) fn load_parts(&self, parts: &mut Vec<Part<'a>>, w: f32, chosen: &Settings) -> Result<()> {
        let (say, on) = (crate::say::<&'static str>, chosen.has(Widget::Load));
        self.under(parts, "values", |plan| {
            plan.rule(w);
            plan.word(Pen::Small, say("Values", "Valores"), plan.px(18.0), plan.px(20.0), f32::MAX)?;
            // (What the button at a value's end is: off, only the history has it.)
            if chosen.load_history && !chosen.load_values.is_empty() {
                let (what, side) = (say("Also on the bar", "También en la barra"), plan.px(14.0));
                let x = w - plan.px(18.0) - plan.wide(Pen::Small, what)?;
                plan.word(Pen::Small, what, x, plan.px(20.0), f32::MAX)?;
                plan.logos.push((Emblem::Glyph(BAR), (x - side - plan.px(6.0), plan.px(20.0) - (side / 2.0).round()), side, 0.6));
            }
            Ok(plan.px(36.0))
        })?;
        let (has, pill) = (|load: Load| chosen.load_values.contains(&load), chosen.load_pill());
        for (n, row) in values().chunks(ACROSS).enumerate() {
            let tiles = row.iter().map(|&(of, sign, name)| {
                let lit = of.iter().any(|load| has(*load));
                // (Kept in their order, whichever was chosen first.)
                let act = Act::Become(with(chosen, |s| s.load_values = Load::ALL.iter().map(|l| l.0).filter(|l| if of.contains(l) { !lit } else { has(*l) }).collect()));
                let turned = with(chosen, |s| s.load_turn(of));
                let bar = (lit && chosen.load_history).then(|| (of.iter().any(|load| pill.contains(load)), (turned != *chosen).then_some(Act::Become(turned))));
                Tile { emblem: Emblem::Glyph(sign), name: name.into(), lit, quiet: !lit, act, bar }
            });
            self.under(parts, format!("values {n}"), |plan| plan.tiles(tiles, w, on))?;
        }
        // (Air under the last tiles.)
        self.under(parts, "air", |plan| Ok(plan.px(6.0)))?;
        if has(Load::Disk) {
            let which = words(chosen, |s| &mut s.load_disks, &[(say("Windows'", "La de Windows"), LoadDisks::Windows), (say("All", "Todas"), LoadDisks::All)]);
            let row = (say("Drives", "Unidades"), "", Control::Words(&which), on);
            self.under(parts, "drives", |plan| plan.lines(0.0, 0.0, w, &[row], true))?;
        }
        let looks = looks([ValueLook::Numbers, ValueLook::Rings, ValueLook::Charts], chosen.load_look, |to| with(chosen, |s| s.load_look = to));
        let shown = shown_as(&looks, say("The number alone, with a ring, or with a chart.", "El número solo, con un anillo o con una gráfica."), on);
        let opens = switch(chosen, |s| &mut s.load_history, say("A click opens the history", "Un clic abre el historial"), say("If off, it opens Task Manager.", "Si lo desactivas, abre el Administrador de tareas."), on);
        self.under(parts, "shown", |plan| plan.lines(0.0, 0.0, w, &[shown, opens], true))
    }

    /// The kinds of device, side by side; how many go on the pill and how; and from where a battery is low.
    pub(super) fn devices_parts(&self, parts: &mut Vec<Part<'a>>, w: f32, chosen: &Settings) -> Result<()> {
        let (say, on) = (crate::say::<&'static str>, chosen.has(Widget::Devices));
        self.under(parts, "kinds", |plan| {
            plan.rule(w);
            plan.word(Pen::Small, say("Devices", "Dispositivos"), plan.px(18.0), plan.px(20.0), f32::MAX)?;
            Ok(plan.px(36.0))
        })?;
        let has = |kind: Kind| chosen.devices_kinds.contains(&kind);
        for (n, row) in kinds().chunks(ACROSS).enumerate() {
            let tiles = row.iter().map(|&(kind, name)| {
                let lit = has(kind);
                let act = Act::Become(with(chosen, |s| s.devices_kinds = Kind::ALL.iter().map(|k| k.0).filter(|k| if *k == kind { !lit } else { has(*k) }).collect()));
                Tile { emblem: Emblem::Glyph(sign(kind)), name: name.into(), lit, quiet: !lit, act, bar: None }
            });
            self.under(parts, format!("kinds {n}"), |plan| plan.tiles(tiles, w, on))?;
        }
        self.under(parts, "air", |plan| Ok(plan.px(6.0)))?;
        let many: [Choice; devices::PILL as usize] = [(1, "1"), (2, "2"), (3, "3"), (4, "4")].map(|(n, name)| (name, with(chosen, |s| s.devices_many = n), chosen.devices_many == n));
        let low = [(10, "10%"), (20, "20%"), (30, "30%")].map(|(n, name)| (name, with(chosen, |s| s.devices_low = n), chosen.devices_low == n));
        let rows = [
            (say("On the pill", "En la píldora"), say("The ones with the least battery come first.", "Primero salen los que tienen menos batería."), Control::Words(&many), on),
            switch(chosen, |s| &mut s.devices_numbers, say("Battery percentage", "Porcentaje de batería"), say("If off, only each device's icon shows.", "Si lo desactivas, solo sale el icono de cada uno."), on),
            (say("Low battery", "Batería baja"), say("Below this it shows in red.", "Por debajo de esto sale en rojo."), Control::Words(&low), on),
            switch(chosen, |s| &mut s.devices_only_low, say("Only when one is low", "Solo si alguna está baja"), say("Hides the pill while all of them have enough.", "Oculta la píldora mientras todos tengan suficiente."), on),
        ];
        self.under(parts, "shown", |plan| plan.lines(0.0, 0.0, w, &rows, true))
    }

    /// Whether the time is always there; and what one may wonder at.
    pub(super) fn talk_parts(&self, parts: &mut Vec<Part<'a>>, w: f32, chosen: &Settings) -> Result<()> {
        let time = switch(chosen, |s| &mut s.talk_time, crate::say("Always show the time", "Mostrar siempre el tiempo"),
            crate::say("If off, it shows with the pointer on the pill.", "Si lo desactivas, sale al poner el puntero en la píldora."), chosen.has(Widget::Talk));
        self.under(parts, "shown", |plan| plan.lines(0.0, 0.0, w, &[time], true))?;
        self.under(parts, "hint", |plan| {
            plan.rule(w);
            let pen = if chosen.has(Widget::Talk) { Pen::Dim } else { Pen::FaintDim };
            plan.word(pen, crate::say("Discord shows that it is muted. Windows mutes the others, and their icon doesn't change.", "Discord muestra que está silenciado. A las demás las silencia Windows, y su icono no cambia."), plan.px(18.0), plan.row / 2.0, w - plan.px(36.0))?;
            Ok(plan.row)
        })
    }

    /// How Lumbi can be called, besides typing; and what one may wonder at.
    pub(super) fn voice_parts(&self, parts: &mut Vec<Part<'a>>, w: f32, chosen: &Settings) -> Result<()> {
        let (say, on) = (crate::say::<&'static str>, chosen.has(Widget::Lumbi));
        let rows = [
            switch(chosen, |s| &mut s.lumbi_mic, say("Microphone key", "Tecla de micrófono"),
                say("Click it and talk: the conversation stays open until you end it.", "Haz clic y habla: la conversación sigue abierta hasta que la termines."), on),
            switch(chosen, |s| &mut s.lumbi_wake, crate::lumbi::wakes(),
                say("Keeps the microphone open: nothing leaves the PC until you call. Uses some 10 MB.", "Deja el micrófono abierto: hasta que lo llamas no sale nada del PC. Gasta unos 10 MB."), on),
        ];
        self.under(parts, "called", |plan| plan.lines(0.0, 0.0, w, &rows, true))?;
        if chosen.lumbi_mic || chosen.lumbi_wake { self.hears_parts(parts, w, chosen)?; }
        if (chosen.lumbi_mic || chosen.lumbi_wake) && let Some(all) = crate::thinks::microphones() {
            let gone = !chosen.lumbi_microphone.is_empty() && !all.iter().any(|m| m.0 == chosen.lumbi_microphone);
            let about = if gone { say("The one you chose isn't connected: Lumbi hears Windows' default one.", "El que elegiste no está conectado: Lumbi oye por el predeterminado de Windows.") }
                else { say("The one Lumbi hears you by.", "Por el que te oye Lumbi.") };
            self.under(parts, "microphone", |plan| {
                plan.rule(w);
                let pens = if on { (Pen::Face, Pen::Dim) } else { (Pen::Faint, Pen::FaintDim) };
                for (pen, words, y) in [(pens.0, say("Microphone", "Micrófono"), 22.0), (pens.1, about, 41.0)] { plan.word(pen, words, plan.px(18.0), plan.px(y), w - plan.px(36.0))?; }
                Ok(plan.row)
            })?;
            let first = (String::new(), say("Windows' default", "Predeterminado").to_string());
            let all: Vec<(String, String)> = std::iter::once(first).chain(all).collect();
            for (n, row) in all.chunks(ACROSS).enumerate() {
                let tiles = row.iter().map(|(id, name)| Tile {
                    emblem: Emblem::Glyph("\u{E720}"), name: name.clone().into(), lit: *id == chosen.lumbi_microphone || gone && id.is_empty(), quiet: false,
                    act: Act::Become(Settings { lumbi_microphone: id.clone(), ..chosen.clone() }), bar: None,
                });
                self.under(parts, format!("microphone {n}"), |plan| plan.tiles(tiles, w, on))?;
            }
        }
        // (The tests aren't of what this PC has.)
        let deaf = on && (chosen.lumbi_mic || chosen.lumbi_wake) && !cfg!(test) && !lumbak_platform::ear::knows(crate::lang::spanish());
        let hint = if deaf { crate::lumbi::no_speech() } else { say("Say “stop” to end what it is doing, and “goodbye” to end the conversation.", "Di «para» para cortar lo que esté haciendo, y «adiós» para terminar la conversación.") };
        self.hint(parts, if deaf { "deaf" } else { "hint" }, w, hint, on)
    }

    /// A line of a card that only says something.
    pub(super) fn hint(&self, parts: &mut Vec<Part<'a>>, key: &str, w: f32, says: &'static str, on: bool) -> Result<()> {
        self.under(parts, key, |plan| {
            plan.rule(w);
            plan.word(if on { Pen::Dim } else { Pen::FaintDim }, says, plan.px(18.0), plan.row / 2.0, w - plan.px(36.0))?;
            Ok(plan.row)
        })
    }

    /// Which accounts there are, with the way to their page; which of them are on the pill; and how it shows them.
    pub(super) fn ai_parts(&self, parts: &mut Vec<Part<'a>>, w: f32, chosen: &Settings) -> Result<()> {
        let (say, on, all) = (crate::say::<&'static str>, chosen.has(Widget::Ai), &chosen.ai_providers);
        self.under(parts, "accounts", |plan| {
            let what = if all.is_empty() { connect() } else { say("Manage", "Gestionar") };
            let names = plan.names(chosen, w - plan.wide(Pen::Face, what)? - plan.px(2.0 * 18.0 + 2.0 * 14.0 + 14.0))?;
            // (Awake with the widget off too: they aren't only its own.)
            let end = plan.lines(0.0, 0.0, w, &[(say("Accounts", "Cuentas"), &names, Control::Button(what, Some(Act::Ai(Ask::Accounts))), true)], true)?;
            // (Who searches for them is taken to their page, not to the way there.)
            plan.named.pop();
            Ok(end)
        })?;
        // (One alone is always on it.)
        if all.len() > 1 {
            self.under(parts, "pill", |plan| {
                let (pen, pad, mid) = (if on { Pen::Small } else { Pen::FaintDim }, plan.px(18.0), plan.px(20.0));
                plan.rule(w);
                plan.word(pen, say("On the pill, up to 4", "En la píldora, hasta 4"), pad, mid, f32::MAX)?;
                let rest = say("The others, only in the panel", "Las demás, solo en el panel");
                let x = w - pad - plan.wide(pen, rest)?;
                plan.word(pen, rest, x, mid, f32::MAX)?;
                Ok(plan.px(36.0))
            })?;
            let pill = chosen.ai_pill();
            for (n, row) in all.chunks(ACROSS).enumerate() {
                let tiles = row.iter().map(|ai| {
                    let (lit, mut to) = (pill.contains(ai), chosen.clone());
                    // (With the pill full, only one that leaves it makes room: until then a click changes nothing.)
                    to.ai_turn(*ai);
                    Tile { emblem: Emblem::Brand(*ai), name: chosen.ai_told(*ai).into(), lit, quiet: !lit, act: Act::Become(to), bar: None }
                });
                self.under(parts, format!("pill {n}"), |plan| plan.tiles(tiles, w, on))?;
            }
            self.under(parts, "air", |plan| Ok(plan.px(6.0)))?;
        }
        self.under(parts, "shown", |plan| plan.ai_rows(w, chosen))
    }
}

pub(super) type Choice = (&'static str, Settings, bool);

/// How a widget's pill tells its values, and the row to choose it.
pub(super) fn looks<const N: usize>(all: [ValueLook; N], is: ValueLook, to: impl Fn(ValueLook) -> Settings) -> [Choice; N] {
    let say = crate::say::<&'static str>;
    all.map(|look| {
        let name = match look {
            ValueLook::Numbers => say("Numbers", "Números"),
            ValueLook::Rings => say("Rings", "Anillos"),
            ValueLook::Charts => say("Charts", "Gráficas"),
        };
        (name, to(look), is == look)
    })
}

pub(super) fn shown_as<'c>(looks: &'c [Choice], about: &'c str, on: bool) -> super::Row<'c> {
    (crate::say("Shown as", "Se muestran como"), about, Control::Words(looks), on)
}
