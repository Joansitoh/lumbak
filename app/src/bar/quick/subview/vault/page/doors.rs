//! What is asked before the vaults open: which, where it is, and what opens it.
use super::*;

impl Bar {
    /// A line to write in.
    pub(in crate::bar::quick::subview::vault) fn vault_line(&self, painter: &Painter, laying: &mut Laying, at: (f32, f32, f32), slot: Slot) -> Result<f32> {
        let desk = &self.quick.vault;
        self.form_line(painter, laying, (key(Bit::Slot(slot)), Spot::Vault(Act::Slot(slot))), at, hint(slot), (desk.line(slot), desk.form.on == slot && !desk.works()))
    }

    /// The lines of the page, what went wrong, and the button that goes on: `what` it says, and while it does it.
    pub(in crate::bar::quick::subview::vault) fn vault_asks(&self, painter: &Painter, laying: &mut Laying, mut y: f32, slots: &[Slot], (what, does): (&str, &str)) -> Result<f32> {
        let (px, desk, (x, w)) = (|v: f32| self.px(v), &self.quick.vault, self.form_inside());
        for slot in slots {
            y = self.vault_line(painter, laying, (x, y, w), *slot)? + px(10.0);
        }
        if let Some(fail) = desk.fails().filter(|fail| (*fail != Fail::Weaker || desk.weaker.is_none()) && desk.company_fails().is_none()) {
            let text = why(fail, desk.page, desk.form.on == Slot::Server);
            y = self.form_warns(laying, said(text), (x, y + px(2.0), w), text)? + px(12.0);
        }
        let (works, ready) = (desk.works(), slots.iter().all(|slot| !desk.line(*slot).text().is_empty()));
        let text = if works { does } else { what };
        self.form_button(painter, laying, key(Bit::Button(text.into(), ready && !works)), (x, y + px(2.0), w), (text, ready && !works), (!works).then_some(Spot::Vault(Act::Go)))
    }

    /// Nothing is connected: which manager.
    pub(super) fn vault_choose(&self, painter: &Painter, laying: &mut Laying) -> Result<f32> {
        let (px, say, (x, w)) = (|v: f32| self.px(v), crate::say::<&'static str>, self.form_inside());
        let texts = [say("Find and copy your passwords here", "Busca y copia aquí tus contraseñas"), say("Your vault only changes when you press Save.", "Tu bóveda solo cambia cuando pulsas Guardar.")];
        let mut y = self.form_says(laying, said(texts[0]), (x, px(IN), w), texts[0], &self.face)? + px(2.0);
        y = self.form_says(laying, said(texts[1]), (x, y, w), texts[1], &self.dim)?;
        y = self.form_card(painter, laying, key(Bit::Card(0)), (0.0, y + px(IN)))?;
        y = self.form_goes(laying, key(Bit::Goes(BITWARDEN.into())), y, ("\u{E8D7}", BITWARDEN), Spot::Vault(Act::Manager))? + px(12.0);
        let text = say("lumbak is not affiliated with Bitwarden.", "lumbak no está afiliado a Bitwarden.");
        self.form_says(laying, said(text), (x, y, w), text, &self.dim)
    }

    /// One is connected: its server and the address; or what its second step asks for.
    pub(super) fn vault_connect(&self, painter: &Painter, laying: &mut Laying) -> Result<f32> {
        let (px, say, desk, (x, w)) = (|v: f32| self.px(v), crate::say::<&'static str>, &self.quick.vault, self.form_inside());
        let mut y = px(IN);
        if desk.page == Page::Connect {
            y = self.vault_servers(painter, laying, (x, y, w))? + px(12.0);
        }
        let text = match (desk.page, desk.vault(desk.signs).map(|one| one.stage)) {
            (Page::Key, _) => say("lumbak can't do your second step. Use your API key: it is on Bitwarden's page, in Settings, Security, Keys.", "lumbak no puede hacer tu segundo paso. Usa tu clave de API: está en la página de Bitwarden, en Ajustes, Seguridad, Claves."),
            (Page::Step, Some(Stage::Needs(Step::Mail))) => say("We've asked Bitwarden to mail you a code.", "Hemos pedido a Bitwarden que te mande un código por correo."),
            (Page::Step, Some(Stage::Needs(Step::NewDevice))) => say("Bitwarden doesn't know this PC yet and has mailed you a code.", "Bitwarden aún no conoce este PC y te ha mandado un código por correo."),
            (Page::Step, Some(Stage::Needs(Step::YubiKey))) => say("Touch your YubiKey.", "Toca tu YubiKey."),
            (Page::Step, _) => say("Write the code of your authenticator app.", "Escribe el código de tu app de autenticación."),
            _ => "",
        };
        let page = desk.page == Page::Connect;
        if !page {
            y = self.form_says(laying, said(text), (x, y, w), text, &self.dim)? + px(12.0);
        }
        if desk.page == Page::Key {
            let opens = say("Open Bitwarden's page", "Abrir la página de Bitwarden");
            y = self.form_button(painter, laying, key(Bit::Button(opens.into(), false)), (x, y, w), (opens, false), Some(Spot::Vault(Act::Web)))? + px(10.0);
        }
        let words = if page { (say("Continue", "Continuar"), say("Looking…", "Mirando…")) } else { (say("Continue", "Continuar"), say("Connecting…", "Conectando…")) };
        y = self.vault_asks(painter, laying, y, &desk.slots(), words)?;
        Ok(self.form_card(painter, laying, key(Bit::Card(0)), (0.0, y + px(IN)))? - px(GAP))
    }

    /// Which server it is on.
    fn vault_servers(&self, painter: &Painter, laying: &mut Laying, at: (f32, f32, f32)) -> Result<f32> {
        let names = ["bitwarden.com", "bitwarden.eu", crate::say("My server", "Mi servidor")];
        let all: Vec<(&str, Act, bool)> = names.into_iter().enumerate().map(|(n, name)| (name, Act::Server(n), self.quick.vault.form.server == n)).collect();
        self.vault_among(painter, laying, 0, at, &all)
    }

    /// One that is locked: nothing of what it has, but how it is opened.
    pub(super) fn vault_unlock(&self, painter: &Painter, laying: &mut Laying, id: u32) -> Result<f32> {
        let (px, say, desk, (x, w)) = (|v: f32| self.px(v), crate::say::<&'static str>, &self.quick.vault, self.form_inside());
        let (mut y, mut words) = (px(IN), (say("Open", "Abrir"), say("Opening…", "Abriendo…")));
        if desk.again {
            words = (say("Sign in", "Iniciar sesión"), say("Signing in…", "Iniciando sesión…"));
        }
        if desk.by_company(id) {
            return self.vault_company_again(painter, laying, id);
        }
        // (It is on the page for as long as going on means a yes.)
        if desk.weaker == Some(id) {
            let text = why(Fail::Weaker, desk.page, false);
            y = self.form_warns(laying, said(text), (x, y, w), text)? + px(12.0);
            words.0 = say("Yes, it was me", "Sí, he sido yo");
        }
        y = self.vault_asks(painter, laying, y, &[Slot::Master], words)?;
        // (Changed since elsewhere, it is through the company that they come in with the new one.)
        if desk.vault(id).is_some_and(|one| one.fail == Some(Fail::Company) || one.company && one.fail == Some(Fail::Wrong)) {
            y = self.vault_by_company(painter, laying, (x, y + px(GAP), w), true)?;
        }
        // (It keeps its place while the vault is opened: nothing goes from under the pointer.)
        if desk.vault(id).is_some_and(|one| one.stage == Stage::Locked { hello: true } || one.stage == Stage::Working && one.hello == Some(true)) {
            let ready = !desk.works();
            let (text, first) = (say("Open with Windows Hello", "Abrir con Windows Hello"), ready && desk.form.master.text().is_empty());
            y = self.form_button(painter, laying, key(Bit::Button(text.into(), first)), (x, y + px(GAP), w), (text, first), ready.then_some(Spot::Vault(Act::Hello(id))))?;
        }
        Ok(self.form_card(painter, laying, key(Bit::Card(id)), (0.0, y + px(IN)))? - px(GAP))
    }
}
