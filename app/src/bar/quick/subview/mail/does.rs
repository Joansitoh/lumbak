//! What is done in it: what is typed and pasted, the keys, the menu, and what each act asks of the mail.
use super::*;

/// What was copied, for the line it was asked for.
static PASTED: Mutex<Option<(Slot, Secret)>> = Mutex::new(None);

/// It came: into its line, if that is still the one being written. (A password must not end where letters are seen.)
pub fn pasted(bars: &mut [Bar]) {
    let Some((slot, text)) = lumbak_core::held(&PASTED).take() else { return };
    let form = bars.iter_mut().filter(|bar| bar.mail_writes()).find_map(|bar| bar.quick.mail.form.as_mut()).filter(|form| form.on == slot);
    if let Some(line) = form.and_then(Form::line) {
        line.paste(text.text());
    }
}

impl Bar {
    /// Something was typed.
    pub fn mail_typed(&mut self, unit: u16) {
        if let Some(line) = self.quick.mail.form.as_mut().and_then(Form::line) {
            line.typed(unit);
        }
    }

    /// Ctrl+V: what was copied is on its way (`WM_MAIL`; see `pasted`). `made_up`: what the user has copied isn't read.
    pub fn mail_paste(&self, made_up: bool) {
        let Some(slot) = self.quick.mail.form.as_ref().map(|form| form.on) else { return };
        lumbak_core::aside::spawn(move || {
            let text = if made_up { Some(if slot == Slot::Address { "vera@gmail.com" } else { "abcd efgh ijkl mnop" }.to_string()) } else { lumbak_platform::clipboard::text(LONG) };
            *lumbak_core::held(&PASTED) = text.map(|text| (slot, Secret::new(text)));
            crate::post(crate::WM_MAIL);
        });
    }

    /// A key that isn't text. (`words`: with Ctrl; `keeps`: with Shift.) What it asks for, if it is something.
    pub fn mail_key(&mut self, key: usize, words: bool, keeps: bool) -> Option<Act> {
        let form = self.quick.mail.form.as_mut()?;
        let way = match key {
            0x0D /* Enter */ => return Some(Act::Go),
            0x09 /* Tab */ => {
                let slots = form.slots();
                let now = slots.iter().position(|slot| *slot == form.on).unwrap_or(0);
                form.on = slots[(now + if keeps { slots.len() - 1 } else { 1 }) % slots.len()];
                return None;
            }
            0x2E /* Delete */ => {
                form.line().map(|line| line.delete(words));
                return None;
            }
            0x23 => Way::End,
            0x24 => Way::Home,
            0x25 => Way::Left,
            0x27 => Way::Right,
            _ => return None,
        };
        // (Where the words of a password are is nobody's business.)
        let words = words && form.on != Slot::Password;
        form.line().map(|line| line.go(way, words, keeps));
        None
    }

    /// The menu of the message there: of the row under it, or of the open one, anywhere on its page. False: there is none.
    pub fn mail_menu(&mut self, engine: &Engine, painter: &Painter, beneath: Option<Hit>, point: (f32, f32)) -> Result<bool> {
        let desk = &mut self.quick.mail;
        if self.quick.view != Some(Tile::Mail) || self.open != Some(Panel::Quick) { return Ok(false) }
        let m = match (beneath, &desk.open) {
            (Some(Hit::Quick(Spot::Mail(Act::Message(n)), _)), _) => desk.told.as_ref().and_then(|told| told.messages.get(n)),
            (Some(Hit::Quick(..) | Hit::System), Some(open)) if desk.page == Page::Message => Some(&open.m),
            _ => None,
        };
        let Some(m) = m.cloned() else { return Ok(false) };
        let say = crate::say::<&'static str>;
        let one = |pick, sign, name: &str| Offer { act: menu::Act::Mail(Act::Menu(pick)), sign, name: name.into() };
        let mut first = vec![if m.unread { one(Pick::Change(Change::Seen(true)), OPENED, say("Mark as read", "Marcar como leído")) } else { one(Pick::Change(Change::Seen(false)), ENVELOPE, say("Mark as unread", "Marcar como no leído")) }];
        if desk.page == Page::List { first.insert(0, one(Pick::Open, "\u{E8E5}", say("Open", "Abrir"))); }
        let mut offers = vec![first, vec![one(Pick::Change(Change::Archive), BOX, say("Archive", "Archivar")), one(Pick::Change(Change::Bin), BIN, say("Delete", "Eliminar"))]];
        if let Some(to) = m.web.map(|of| of.name) { offers.push(vec![one(Pick::Web, AWAY, &crate::say(format!("Go to {to}"), format!("Ir a {to}")))]); }
        let about = About { on: beneath.unwrap_or(Hit::System), name: &m.from, of: Of::Offers(&offers) };
        // (It is told by itself, and not by its place: others may come meanwhile.)
        desk.menued = Some(m.clone());
        self.menu(engine, painter, point, Some(&about)).map(|()| true)
    }

    /// A click there, or Enter.
    pub fn mail_does(&mut self, act: Act, mails: &mut Mail, chosen: &mut lumbak_core::settings::Settings) -> Asked {
        let desk = &mut self.quick.mail;
        let armed = std::mem::take(&mut desk.armed);
        desk.left = false;
        match act {
            Act::Which(which) => desk.which = Some(which),
            Act::Only(n) => desk.only = desk.address(n).filter(|one| desk.only.as_ref() != Some(one)),
            Act::Message(n) => desk.opened(n, 0.0),
            Act::Step(next) => {
                if let Some(n) = desk.beside(next) {
                    desk.opened(n, if next { 1.0 } else { -1.0 });
                }
            }
            Act::Retry => {
                if let Some(open) = &mut desk.open {
                    open.came = None;
                    mails.reads_again();
                }
            }
            Act::Change(what) => {
                let Some(open) = &desk.open else { return Asked::Nothing };
                mails.change(&open.m.to, open.m.id, what);
                // (Gone from here, there is nothing more to see of it.)
                if !matches!(what, Change::Seen(_)) {
                    desk.back();
                }
            }
            Act::Menu(pick) => {
                let Some(m) = desk.menued.take() else { return Asked::Nothing };
                match pick {
                    Pick::Open => (desk.open, desk.page) = (Some(Open { m, came: None, from: 0.0 }), Page::Message),
                    Pick::Web => return m.web.map_or(Asked::Nothing, |of| Asked::Web(of.web)),
                    Pick::Change(what) => {
                        mails.change(&m.to, m.id, what);
                        if !matches!(what, Change::Seen(_)) && desk.open.is_some() { desk.back(); }
                    }
                }
            }
            Act::Web => return desk.open.as_ref().and_then(|open| open.m.web).map_or(Asked::Nothing, |of| Asked::Web(of.web)),
            Act::Again => {
                mails.again();
                if !mails.boxes().iter().any(|kept| kept.busy) {
                    // (All were read a moment ago: one turn says that it was heard.)
                    let button = self.quick.parts.iter().find(|p| p.key == Key::Mail(Bit::Again));
                    _ = button.map(|part| part.piece.surface.round());
                }
            }
            Act::Boxes => (desk.page, desk.form) = (if desk.page == Page::List { Page::Boxes } else { Page::List }, None),
            Act::New => (desk.page, desk.form) = (Page::Add, Some(Form::new(""))),
            Act::Box(n) => {
                if let Some(one) = desk.told.as_ref().and_then(|told| told.boxes.get(n)) {
                    let mut form = Form { microsoft: one.microsoft, ..Form::new(&one.address) };
                    form.last();
                    (desk.page, desk.form) = (Page::Add, Some(form));
                }
            }
            Act::Bin(n) => {
                let Some(address) = desk.address(n) else { return Asked::Nothing };
                if armed.as_ref() == Some(&address) {
                    desk.left = !mails.remove(&address, chosen);
                    return Asked::Others;
                }
                desk.armed = Some(address);
            }
            Act::Slot(slot) => {
                if let Some(form) = &mut desk.form {
                    form.on = slot;
                }
            }
            Act::Page => {
                if let Some(form) = &mut desk.form
                    && let Stage::Known(provider) | Stage::Microsoft(Some(provider)) = form.stage()
                {
                    form.went = true;
                    form.last();
                    return Asked::Page(provider.page);
                }
            }
            Act::Sign => {
                if let Some(form) = &mut desk.form {
                    form.signs(mails);
                }
            }
            // (`look` tells whoever waits.)
            Act::Stop => {
                if let Some(form) = &mut desk.form {
                    (form.sent, form.went) = (false, false);
                }
            }
            Act::Go => {
                if let Some(form) = &mut desk.form {
                    form.goes(mails);
                }
            }
            Act::Lock(turn) => mails.turns(turn, Click::now(self.screen.input().0 as isize)),
        }
        Asked::Nothing
    }
}
