//! The mailboxes there are, how each is, and the lock over them.
use super::*;

/// How a mailbox is, in plain words.
pub(super) fn state(kept: &Kept, now: i64) -> String {
    let say = crate::say::<&'static str>;
    match (kept.fail, kept.ago()) {
        _ if kept.busy => say("Reading…", "Leyendo…").into(),
        (Some(Fail::Rejected), _) => say("Password refused. Click here to paste a new one.", "Contraseña rechazada. Haz clic aquí para pegar otra.").into(),
        (Some(Fail::SignIn), _) => say("Microsoft wants you to sign in again. Click here.", "Microsoft pide que vuelvas a iniciar sesión. Haz clic aquí.").into(),
        (Some(fail), _) => why(fail).into(),
        (None, Some(ago)) if kept.inbox.is_some() => {
            let time = crate::lang::time(Some(&crate::lang::local(now - ago.as_secs() as i64)), false);
            crate::say(format!("Last read at {time}"), format!("Última lectura: {time}"))
        }
        _ => say("Not read yet", "Sin leer todavía").into(),
    }
}

/// Why one can't be read or added, and what to do.
pub(super) fn why(fail: Fail) -> &'static str {
    let say = crate::say::<&'static str>;
    match fail {
        Fail::Address => say("That isn't a whole address. Write it like name@example.com.", "Esa dirección no está completa. Escríbela como nombre@ejemplo.com."),
        Fail::Server => say("That isn't the name of a server. Write it like imap.example.com.", "Eso no es el nombre de un servidor. Escríbelo como imap.ejemplo.com."),
        Fail::Microsoft => say("Outlook, Hotmail and Microsoft 365 can't be added yet: they only let in programs registered with Microsoft.", "Outlook, Hotmail y Microsoft 365 no se pueden añadir todavía: solo admiten programas registrados en Microsoft."),
        Fail::SignIn => say("The sign-in with Microsoft is over. Sign in again.", "El inicio de sesión con Microsoft ha terminado. Vuelve a iniciar sesión."),
        Fail::Denied => say("Microsoft gave no permission. If you didn't say no, your organization may have to approve lumbak first.", "Microsoft no ha dado permiso. Si no lo has rechazado tú, puede que tu organización tenga que aprobar lumbak antes."),
        Fail::Shut => say("The mailbox didn't open. Check that IMAP is on in it, and that you signed in with this same address.", "El buzón no se ha abierto. Comprueba que tiene IMAP activado y que has iniciado sesión con esta misma dirección."),
        Fail::NoServer => say("lumbak didn't find its server. Write it here: your provider's help has it, as IMAP.", "lumbak no ha encontrado su servidor. Escríbelo aquí: está en la ayuda de tu proveedor, como IMAP."),
        Fail::Offline => say("Its server doesn't answer. Check your connection and try again.", "Su servidor no responde. Revisa tu conexión y vuelve a probar."),
        Fail::Untrusted => say("The server couldn't prove who it is, so your password wasn't sent. Check its name, or try on another network.", "El servidor no ha podido demostrar quién es y no se le ha enviado tu contraseña. Revisa su nombre o prueba en otra red."),
        Fail::Rejected => say("The address or the password was refused. Paste it again, or make a new one.", "Ha rechazado la dirección o la contraseña. Vuelve a pegarla o crea otra."),
        Fail::Busy => say("Its server is busy. Try again in a few minutes.", "Su servidor está ocupado. Prueba dentro de unos minutos."),
        Fail::Unexpected => say("Its server answered something lumbak doesn't understand. Try again later.", "Su servidor ha respondido algo que lumbak no entiende. Prueba más tarde."),
        Fail::Gone => say("This message isn't in the mailbox any more.", "Este mensaje ya no está en el buzón."),
        Fail::NotKept => say("Windows didn't keep what opens the mailbox. Try again.", "Windows no ha guardado lo que abre el buzón. Vuelve a probar."),
    }
}

/// Why Windows Hello didn't.
pub(super) fn stuck(why: Refused) -> &'static str {
    let say = crate::say::<&'static str>;
    match why {
        Refused::Gone => say("Windows Hello can't open it any more: its PIN or its key is another. Take the lock off and write the password of each mailbox again.", "Windows Hello ya no puede abrirlo: su PIN o su clave son otros. Quita el bloqueo y vuelve a escribir la contraseña de cada buzón."),
        _ => say("Windows Hello can't be used now. Check in Windows' settings that it is set up.", "Windows Hello no se puede usar ahora. Comprueba en la configuración de Windows que está activado."),
    }
}

impl Bar {
    /// The mailboxes, each with how it is and what takes it away; and at the end, adding one.
    pub(super) fn mail_boxes(&self, painter: &Painter, laying: &mut Laying, told: &Told) -> Result<f32> {
        let (px, (x, w), r) = (|v: f32| self.px(v), self.form_room(), self.form_round(CORNER));
        let mut y = self.mail_left(laying)?;
        for (n, one) in told.boxes.iter().enumerate() {
            let armed = self.quick.mail.armed.as_ref() == Some(&one.address);
            let says = if armed { crate::say("Press again to take it away, and its password with it.", "Pulsa otra vez para quitarlo, y su contraseña con él.") } else { &one.says };
            let (left, bin, side) = (px(WORDS + 4.0), px(34.0), px(ROUND));
            let room = w - left - bin - px(14.0);
            let ((_, nh), sh) = (self.face.measure(&one.address)?, self.dim.high(says, room, 4)?);
            let at = Shape { x, y, w, h: (nh + sh + px(22.0)).max(px(MAILBOX)), r };
            if one.refused {
                laying.spots.push((at, Spot::Mail(Act::Box(n))));
            }
            laying.piece(Key::Mail(Bit::Box(one.address.clone(), says.into())), at, |dc| {
                fill(dc, Shape { x: 0.0, y: 0.0, ..at }, RAISED)?;
                let circle = Shape { x: px(IN), y: ((at.h - side) / 2.0).round(), w: side, h: side, r: side / 2.0 };
                // (One of nobody known has its letter.)
                match marks::of(one.mark).filter(|_| one.mark != marks::ANY) {
                    Some(mark) => lumbak_compose::mark(dc, mark, (circle.x + px(MARK), circle.y + px(MARK)), side - 2.0 * px(MARK))?,
                    None => self.form_circle(dc, circle, (&letter(&one.address), hue(&one.address, "", HUES.len())), &self.face)?,
                }
                let top = ((at.h - nh - sh) / 2.0).round();
                self.face.draw(dc, &one.address, left, top, room)?;
                self.dim.write(dc, says, (left, top + nh), room, 4)
            })?;
            let away = Shape { x: x + w - bin - px(8.0), y: y + ((at.h - px(32.0)) / 2.0).round(), w: bin, h: px(32.0), r: self.form_round(16.0) };
            laying.spots.push((away, Spot::Mail(Act::Bin(n))));
            laying.piece(Key::Mail(Bit::Bin(one.address.clone(), armed)), away, |dc| {
                if armed {
                    fill(dc, Shape { x: 0.0, y: 0.0, ..away }, RED)?;
                }
                sign(dc, &self.glyph, self.screen.scale, 0.0, 0.0, BIN).map(drop)
            })?;
            y += at.h + px(GAP);
        }
        y = self.mail_goes(laying, y, ("\u{E710}", crate::say("Add a mailbox", "Añadir un buzón")), Act::New)? + px(GAP);
        self.mail_lock(painter, laying, y)
    }

    /// Whether Windows Hello opens the mail, and what that is; and what locks it now.
    fn mail_lock(&self, painter: &Painter, laying: &mut Laying, from: f32) -> Result<f32> {
        let (px, say, (x, w), desk) = (|v: f32| self.px(v), crate::say::<&'static str>, self.form_inside(), &self.quick.mail);
        let on = match desk.turning {
            Some(Turn::On) => true,
            Some(Turn::Off) => false,
            _ => desk.lock != Lock::Off,
        };
        let (high, room) = (px(36.0), w - px(SWITCH.0) - px(12.0));
        let (y, text) = (from + px(6.0), say("Lock with Windows Hello", "Bloquear con Windows Hello"));
        let (_, th) = self.face.measure(text)?;
        self.mail_says(laying, (x, y + ((high - th) / 2.0).round(), room), text, &self.face)?;
        self.form_switch(painter, laying, (Key::Mail(Bit::Switch), Spot::Mail(Act::Lock(if on { Turn::Off } else { Turn::On }))), (x + w - px(SWITCH.0), y, high), on)?;
        let mut y = self.mail_says(laying, (x, y + high, w), say("Your passwords stay sealed until you open the mail with your face, finger or PIN. While it is locked nothing is read and no notifications come.", "Tus contraseñas quedan selladas hasta que abras el correo con tu cara, tu huella o tu PIN. Mientras está bloqueado no se lee nada ni llegan notificaciones."), &self.dim)?;
        if let Some(why) = desk.stuck {
            y = self.mail_warns(laying, (x, y + px(10.0), w), stuck(why))?;
        }
        if desk.lock == Lock::Open {
            y = self.mail_button(painter, laying, (x, y + px(12.0), w), (say("Lock now", "Bloquear ahora"), false), Some(Act::Lock(Turn::Shut)))?;
        }
        Ok(self.mail_card(painter, laying, "lock", (from, y + px(IN)))? - px(GAP))
    }

    /// It is locked: what opens it.
    pub(super) fn mail_locked(&self, painter: &Painter, laying: &mut Laying) -> Result<f32> {
        let (px, say, (x, w), desk) = (|v: f32| self.px(v), crate::say::<&'static str>, self.form_inside(), &self.quick.mail);
        let mut y = self.mail_heads(painter, laying, (0.0, PADLOCK), (say("Your mail is locked", "El correo está bloqueado"), say("Once open, it stays so until you lock it or lumbak closes.", "Una vez abierto, sigue así hasta que lo bloquees o se cierre lumbak.")))?;
        if let Some(why) = desk.stuck {
            y = self.mail_warns(laying, (x, y, w), stuck(why))? + px(12.0);
        }
        // (While Windows asks there is nothing to press here.)
        let free = desk.turning.is_none();
        y = if desk.stuck == Some(Refused::Gone) {
            self.mail_button(painter, laying, (x, y, w), (say("Take the lock off", "Quitar el bloqueo"), true), free.then_some(Act::Lock(Turn::Lose)))?
        } else {
            self.mail_button(painter, laying, (x, y, w), (say("Open with Windows Hello", "Abrir con Windows Hello"), true), free.then_some(Act::Lock(Turn::Open)))?
        };
        Ok(self.mail_card(painter, laying, "locked", (0.0, y + px(IN)))? - px(GAP))
    }
}
