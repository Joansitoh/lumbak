//! Adding a mailbox: what is asked, a step at a time, and how it goes.
use super::*;

/// What is known of the address that is being written.
pub(super) enum Stage {
    /// Not enough of it yet.
    Writing,
    Known(&'static Provider),
    /// Of a domain of somebody's: its server has to be found, or said.
    Own,
    /// Its user signs in on Microsoft's page. (None: of somebody's domain, there.)
    Microsoft(Option<&'static Provider>),
    /// The same, before lumbak is registered there: it can't be added.
    Refused,
}

/// The mailbox that is being added.
pub(super) struct Form {
    pub(super) address: Field,
    pub(super) server: Field,
    pub(super) password: Field,
    pub(super) on: Slot,
    /// The address of a domain nobody knows, once the user said that it is all of it.
    pub(super) settled: String,
    /// Its server wasn't found, so it is asked for.
    pub(super) asks: bool,
    /// That domain is at Microsoft's, the user said.
    pub(super) microsoft: bool,
    /// The provider's page was opened: the panel stays while the user is at it.
    pub(super) went: bool,
    /// It is being tried.
    pub(super) sent: bool,
    pub(super) fail: Option<Fail>,
}

impl Form {
    pub(super) fn new(address: &str) -> Form {
        let mut form = Form { address: Field::long(LONG), server: Field::long(LONG), password: Field::secret(LONG), on: Slot::Address, settled: address.into(), asks: false, microsoft: false, went: false, sent: false, fail: None };
        if form.address.paste(address) {
            form.on = Slot::Password;
        }
        form
    }

    pub(super) fn stage(&self) -> Stage {
        let text = self.address.text();
        match Mailbox::of(text, "").map(|of| (of.provider(), of.is_microsoft())) {
            Ok((provider, true)) => Stage::Microsoft(provider),
            Ok((Some(provider), _)) => Stage::Known(provider),
            Ok((None, _)) if self.settled == text => if self.microsoft { Stage::Microsoft(None) } else { Stage::Own },
            Err(Fail::Microsoft) => Stage::Refused,
            _ => Stage::Writing,
        }
    }

    /// The lines there are now, down the page.
    pub(super) fn slots(&self) -> &'static [Slot] {
        match self.stage() {
            Stage::Writing | Stage::Microsoft(_) | Stage::Refused => &[Slot::Address],
            Stage::Own if self.asks => &[Slot::Address, Slot::Server, Slot::Password],
            Stage::Known(_) | Stage::Own => &[Slot::Address, Slot::Password],
        }
    }

    pub(super) fn field(&self, slot: Slot) -> &Field {
        match slot {
            Slot::Address => &self.address,
            Slot::Server => &self.server,
            Slot::Password => &self.password,
        }
    }

    /// The line that has the keyboard, if anything can be written now.
    pub(super) fn line(&mut self) -> Option<&mut Field> {
        if self.sent {
            return None;
        }
        self.fail = None;
        Some(match self.on {
            Slot::Address => &mut self.address,
            Slot::Server => &mut self.server,
            Slot::Password => &mut self.password,
        })
    }

    /// On with it: the address is all there, or the server is to be asked. (The password is gone from here once it is handed over.)
    pub(super) fn goes(&mut self, mails: &mut Mail) {
        if self.sent {
            return;
        }
        self.fail = None;
        match self.stage() {
            Stage::Refused => {}
            Stage::Microsoft(_) => self.signs(mails),
            Stage::Writing => match Mailbox::of(self.address.text(), "") {
                Ok(_) => (self.settled, self.on) = (self.address.text().into(), Slot::Password),
                Err(fail) => (self.fail, self.on) = (Some(fail), Slot::Address),
            },
            Stage::Own if self.asks && self.server.text().is_empty() => self.on = Slot::Server,
            // (By the server that was written, it is one of those too.)
            Stage::Own if self.asks && Mailbox::of(self.address.text(), self.server.text()).is_ok_and(|of| of.is_microsoft()) => self.signs(mails),
            Stage::Known(_) | Stage::Own if self.password.text().is_empty() => self.on = Slot::Password,
            Stage::Known(_) | Stage::Own => match mails.add(self.address.text(), self.password.text(), self.server.text()) {
                Ok(()) => {
                    self.password.clear();
                    self.sent = true;
                }
                Err(fail) => (self.fail, self.on) = (Some(fail), if self.asks { Slot::Server } else { Slot::Address }),
            },
        }
    }

    /// To Microsoft's page, which opens in the browser: the panel waits for the user.
    pub(super) fn signs(&mut self, mails: &mut Mail) {
        if self.sent {
            return;
        }
        self.password.clear();
        self.on = Slot::Address;
        match mails.sign(self.address.text()) {
            Ok(()) => (self.settled, self.microsoft, self.went, self.sent, self.fail) = (self.address.text().into(), true, true, true, None),
            Err(fail) => self.fail = Some(fail),
        }
    }

    /// The last line there is has the keyboard.
    pub(super) fn last(&mut self) {
        self.on = self.slots().last().copied().unwrap_or(Slot::Address);
    }

    /// It couldn't be added.
    pub(super) fn fails(&mut self, fail: Fail) {
        (self.sent, self.fail) = (false, Some(fail));
        self.last();
        if matches!(self.stage(), Stage::Own) && matches!(fail, Fail::NoServer | Fail::Offline | Fail::Server | Fail::Untrusted) {
            (self.asks, self.on) = (true, Slot::Server);
        }
    }
}

impl Bar {
    /// What a card is for, beside its sign, from so far down. Where the rest begins.
    pub(super) fn mail_heads(&self, painter: &Painter, laying: &mut Laying, (from, of): (f32, &str), (name, says): (&str, &str)) -> Result<f32> {
        let (px, (x, w)) = (|v: f32| self.px(v), self.form_inside());
        let (side, beside, y) = (px(BADGE), px(BADGE + 14.0), from + px(IN));
        let high = self.face.high(name, w - beside, 2)? + px(2.0) + self.dim.high(says, w - beside, 8)?;
        let badge = Shape { x, y: y + ((high - side) / 2.0).round().max(0.0), w: side, h: side, r: self.form_round(16.0) };
        laying.piece(Key::Mail(Bit::Card(of.into())), badge, |dc| {
            let glyph = if self.flat() { Text::plain_glyphs(painter, px(26.0), WHITE)? } else { Text::glyphs(painter, px(26.0), WHITE)? };
            let (gw, gh) = glyph.measure(of)?;
            fill(dc, Shape { x: 0.0, y: 0.0, ..badge }, RAISED)?;
            glyph.draw(dc, of, ((side - gw) / 2.0).round(), ((side - gh) / 2.0).round(), f32::MAX)
        })?;
        let under = self.mail_says(laying, (x + beside, y + ((side - high) / 2.0).round().max(0.0), w - beside), name, &self.face)? + px(2.0);
        self.mail_says(laying, (x + beside, under, w - beside), says, &self.dim)?;
        Ok(y + high.max(side) + px(IN))
    }

    /// That a mailbox went but Windows kept its password, if so. Where it ends.
    pub(super) fn mail_left(&self, laying: &mut Laying) -> Result<f32> {
        if !self.quick.mail.left {
            return Ok(0.0);
        }
        let (text, (x, w)) = (crate::say("Windows kept its password: delete it in Windows' Credential Manager.", "Windows ha conservado su contraseña: bórrala en el Administrador de credenciales de Windows."), self.form_room());
        Ok(self.mail_warns(laying, (x, 0.0, w), text)? + self.px(12.0))
    }

    /// A mailbox is added, all of it in a card: what it is for, its address, what its provider asks for, and its password.
    pub(super) fn mail_form(&self, painter: &Painter, laying: &mut Laying, form: &Form) -> Result<f32> {
        let (px, say, (x, w)) = (|v: f32| self.px(v), crate::say::<&'static str>, self.form_inside());
        let from = self.mail_left(laying)?;
        let mut y = self.mail_heads(painter, laying, (from, ENVELOPE), (say("See your last messages here", "Mira aquí tus últimos mensajes"), say("lumbak only reads, and changes nothing. The password stays in Windows, on this PC.", "lumbak solo lee, no cambia nada. La contraseña se queda en Windows, en este PC.")))?;
        y = self.mail_line(painter, laying, (x, y, w), form, Slot::Address)? + px(12.0);
        let stage = form.stage();
        match &stage {
            Stage::Refused => {
                y = self.mail_warns(laying, (x, y, w), why(Fail::Microsoft))?;
                return Ok(self.mail_card(painter, laying, "add", (from, y + px(IN)))? - px(GAP));
            }
            Stage::Microsoft(outlook) => {
                let asks = if outlook.is_some() {
                    say("You sign in on Microsoft's page, in your browser. First turn on IMAP in Outlook on the web: Settings > Mail > Forwarding and IMAP.", "Inicias sesión en la página de Microsoft, en tu navegador. Antes activa IMAP en Outlook en la web: Configuración > Correo > Reenvío e IMAP.")
                } else {
                    say("You sign in on Microsoft's page, in your browser. Your organization may have to approve lumbak first.", "Inicias sesión en la página de Microsoft, en tu navegador. Puede que tu organización tenga que aprobar lumbak antes.")
                };
                y = self.mail_says(laying, (x, y, w), asks, &self.dim)? + px(12.0);
                if let Some(fail) = form.fail {
                    y = self.mail_warns(laying, (x, y, w), why(fail))? + px(12.0);
                }
                // (What stops it isn't where what began it was: a second click there does nothing.)
                y = if form.sent {
                    let y = self.mail_button(painter, laying, (x, y, w), (say("Waiting for Microsoft…", "Esperando a Microsoft…"), false), None)? + px(8.0);
                    self.mail_button(painter, laying, (x, y, w), (say("Cancel", "Cancelar"), false), Some(Act::Stop))?
                } else {
                    self.mail_button(painter, laying, (x, y, w), (say("Sign in with Microsoft", "Iniciar sesión con Microsoft"), true), Some(Act::Sign))?
                };
                if let Some(outlook) = outlook.filter(|_| !form.sent && form.fail == Some(Fail::Shut)) {
                    let name = outlook.name;
                    y = self.mail_button(painter, laying, (x, y + px(8.0), w), (&crate::say(format!("Open the {name} page"), format!("Abrir la página de {name}")), false), Some(Act::Page))?;
                }
                return Ok(self.mail_card(painter, laying, "add", (from, y + px(IN)))? - px(GAP));
            }
            Stage::Known(provider) => {
                let name = provider.name;
                let asks = if provider.app_password {
                    crate::say(format!("{name} asks for a password made only for lumbak. Create it on its page and paste it here."), format!("{name} pide una contraseña hecha solo para lumbak. Créala en su página y pégala aquí."))
                } else {
                    crate::say(format!("It is your usual {name} password. First let other programs read your mail: its page says how."), format!("Es tu contraseña de siempre de {name}. Antes permite que otros programas lean tu correo: su página dice cómo."))
                };
                y = self.mail_says(laying, (x, y, w), &asks, &self.dim)? + px(10.0);
                let opens = if form.went { say("Open the page again", "Abrir la página otra vez").into() } else { crate::say(format!("Open the {name} page"), format!("Abrir la página de {name}")) };
                y = self.mail_button(painter, laying, (x, y, w), (&opens, !form.went), Some(Act::Page))? + px(10.0);
            }
            Stage::Own if form.asks => y = self.mail_line(painter, laying, (x, y, w), form, Slot::Server)? + px(10.0),
            Stage::Own => y = self.mail_says(laying, (x, y, w), say("lumbak will look for its server.", "lumbak buscará su servidor."), &self.dim)? + px(10.0),
            Stage::Writing => {}
        }
        if !matches!(stage, Stage::Writing) {
            y = self.mail_line(painter, laying, (x, y, w), form, Slot::Password)? + px(12.0);
        }
        if let Some(fail) = form.fail {
            y = self.mail_warns(laying, (x, y, w), why(fail))? + px(12.0);
        }
        // (What it is for now stands out once there is something to go on with.)
        let (what, ready) = match &stage {
            Stage::Writing => (say("Continue", "Continuar"), !form.address.text().is_empty()),
            _ if form.sent => (say("Connecting…", "Conectando…"), false),
            _ => (say("Connect", "Conectar"), !form.password.text().is_empty()),
        };
        y = self.mail_button(painter, laying, (x, y, w), (what, ready), (!form.sent).then_some(Act::Go))?;
        // (Nothing in such an address says whether it is.)
        if matches!(stage, Stage::Own) && !form.sent && oauth::client().is_some() {
            y = self.mail_button(painter, laying, (x, y + px(8.0), w), (say("Sign in with Microsoft", "Iniciar sesión con Microsoft"), false), Some(Act::Sign))?;
        }
        Ok(self.mail_card(painter, laying, "add", (from, y + px(IN)))? - px(GAP))
    }

    pub(super) fn mail_button(&self, painter: &Painter, laying: &mut Laying, at: (f32, f32, f32), (text, lit): (&str, bool), act: Option<Act>) -> Result<f32> {
        self.form_button(painter, laying, Key::Mail(Bit::Button(text.into(), lit)), at, (text, lit), act.map(Spot::Mail))
    }

    /// A line of the page that adds one.
    fn mail_line(&self, painter: &Painter, laying: &mut Laying, at: (f32, f32, f32), form: &Form, slot: Slot) -> Result<f32> {
        let looks = match slot {
            Slot::Address => (ENVELOPE, crate::say("Your e-mail address", "Tu dirección de correo")),
            Slot::Server => ("\u{E774}", crate::say("Its server, like imap.example.com", "Su servidor, como imap.ejemplo.com")),
            Slot::Password => ("\u{E72E}", crate::say("Paste the password here", "Pega aquí la contraseña")),
        };
        self.form_line(painter, laying, (Key::Mail(Bit::Slot(slot)), Spot::Mail(Act::Slot(slot))), at, looks, (form.field(slot), form.on == slot && !form.sent))
    }
}
