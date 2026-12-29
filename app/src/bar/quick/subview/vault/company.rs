//! The pages of signing in to one, once its server and address are written: with the master password or through the user's company; while the browser has it; and the
//! master password after it.
use super::page::{key, said, why};
use super::*;
use lumbak_compose::Ring;
use lumbak_core::vault::company;

/// What turns while the browser is waited for, and its line; and the sign in it.
const WAITS: f32 = 44.0;
const THICK: f32 = 3.0;
const BROWSER: &str = "\u{E774}";

impl Bar {
    /// The two ways in. Which one it is the server may not say, and the user knows.
    pub(super) fn vault_enter(&self, painter: &Painter, laying: &mut Laying) -> Result<f32> {
        let (px, say, desk, (x, w)) = (|v: f32| self.px(v), crate::say::<&'static str>, &self.quick.vault, self.form_inside());
        let mut y = self.vault_whose(laying, (x, px(IN), w))?;
        y = self.vault_asks(painter, laying, y, &[Slot::Master], (say("Connect", "Conectar"), say("Connecting…", "Conectando…")))?;
        let text = say("The master password isn't kept: it is only asked for to open your vault.", "La contraseña maestra no se guarda: solo se pide para abrir tu bóveda.");
        y = self.form_says(laying, said(text), (x, y + px(12.0), w), text, &self.dim)?;
        let from = self.form_card(painter, laying, key(Bit::Card(0)), (0.0, y + px(IN)))?;
        let text = say("If at work you open Bitwarden with your company's account, like Microsoft's (SSO).", "Si en el trabajo abres Bitwarden con la cuenta de tu empresa, como la de Microsoft (SSO).");
        y = self.form_says(laying, said(text), (x, from + px(IN), w), text, &self.dim)? + px(12.0);
        let (refused, fail) = (desk.vault(0).is_some_and(|one| one.fail == Some(Fail::Company)), desk.company_fails());
        if let Some(fail) = fail {
            let text = why(fail, desk.page, false);
            y = self.form_warns(laying, said(text), (x, y + px(2.0), w), text)? + px(12.0);
        }
        // (Trying again changes nothing for one that has no master password at all.)
        let refused = refused || fail.is_some_and(|fail| !matches!(fail, Fail::Devices | Fail::Connector));
        y = self.vault_by_company(painter, laying, (x, y, w), refused)?;
        Ok(self.form_card(painter, laying, key(Bit::Card(1)), (from, y + px(IN)))? - px(GAP))
    }

    /// Whose account it is, as it was written.
    fn vault_whose(&self, laying: &mut Laying, (x, y, w): (f32, f32, f32)) -> Result<f32> {
        let Some(whose) = self.quick.vault.whose() else { return Ok(y) };
        Ok(self.form_says(laying, said(&whose), (x, y, w), &whose, &self.face)? + self.px(12.0))
    }

    /// The button of the company's way.
    pub(super) fn vault_by_company(&self, painter: &Painter, laying: &mut Laying, at: (f32, f32, f32), lit: bool) -> Result<f32> {
        let (text, ready) = (crate::say("Sign in with your company", "Entrar con tu empresa"), !self.quick.vault.works());
        self.form_button(painter, laying, key(Bit::Button(text.into(), lit && ready)), at, (text, lit && ready), ready.then_some(Spot::Vault(Act::Company)))
    }

    /// One that is open, and whose server wants its user again: through the company, so there is no password to write.
    pub(super) fn vault_company_again(&self, painter: &Painter, laying: &mut Laying, id: u32) -> Result<f32> {
        let (px, desk, (x, w)) = (|v: f32| self.px(v), &self.quick.vault, self.form_inside());
        let text = crate::say("Bitwarden wants you to sign in again. Until then your passwords go on opening here, as they were.", "Bitwarden pide que vuelvas a iniciar sesión. Mientras, tus contraseñas se siguen abriendo aquí, como estaban.");
        let mut y = self.form_says(laying, said(text), (x, px(IN), w), text, &self.dim)? + px(12.0);
        if let Some(fail) = desk.fails() {
            let text = why(fail, desk.page, false);
            y = self.form_warns(laying, said(text), (x, y, w), text)? + px(12.0);
        }
        y = self.vault_by_company(painter, laying, (x, y, w), true)?;
        Ok(self.form_card(painter, laying, key(Bit::Card(id)), (0.0, y + px(IN)))? - px(GAP))
    }

    /// The browser has it.
    pub(super) fn vault_away(&self, painter: &Painter, laying: &mut Laying) -> Result<f32> {
        let (px, say, desk, (x, w)) = (|v: f32| self.px(v), crate::say::<&'static str>, &self.quick.vault, self.form_inside());
        let (side, back) = (px(WAITS), desk.works());
        let at = Shape { x, y: px(IN), w: side, h: side, r: 0.0 };
        let part = laying.piece(key(Bit::Turns), at, |dc| {
            let (gw, gh) = self.glyph.measure(BROWSER)?;
            self.glyph.draw(dc, BROWSER, ((side - gw) / 2.0).round(), ((side - gh) / 2.0).round(), f32::MAX)
        })?;
        if part.new {
            // (It turns by the compositor, for as long as it is waited for and no longer.)
            let ring = Ring::turning(painter, side, px(THICK), self.lit(false), Color { A: 0, ..WHITE }, company::WAITS as u32 * 1000)?;
            part.piece.surface.visual().Children()?.InsertAtTop(ring.visual())?;
            part.inside = Inside::Ring { _left: None, _ring: ring };
        }
        let texts = if back {
            [say("Signing in…", "Iniciando sesión…"), say("Your company let you in. Your vault is being brought.", "Tu empresa te ha dejado entrar. Se está trayendo tu bóveda.")]
        } else {
            [say("Go on in your browser", "Sigue en tu navegador"), say("Sign in there with your company's account. When you finish, this goes on by itself. If you close it, it waits for you.", "Inicia sesión allí con la cuenta de tu empresa. Cuando termines, esto sigue solo. Si lo cierras, te espera.")]
        };
        let (beside, high) = (side + px(12.0), self.face.measure(texts[0])?.1);
        let title = Shape { x: x + beside, y: at.y + ((side - high) / 2.0).round(), w: w - beside, h: high, r: 0.0 };
        laying.piece(said(texts[0]), title, |dc| self.face.draw(dc, texts[0], 0.0, 0.0, title.w))?;
        let mut y = self.form_says(laying, said(texts[1]), (x, at.y + side + px(12.0), w), texts[1], &self.dim)? + px(14.0);
        let again = say("Open the page again", "Abrir otra vez la página");
        y = self.form_button(painter, laying, key(Bit::Button(again.into(), false)), (x, y, w), (again, false), (!back).then_some(Spot::Vault(Act::Again)))? + px(GAP);
        let cancel = say("Cancel", "Cancelar");
        y = self.form_button(painter, laying, key(Bit::Button(cancel.into(), false)), (x, y, w), (cancel, false), Some(Spot::Vault(Act::Back)))?;
        Ok(self.form_card(painter, laying, key(Bit::Card(0)), (0.0, y + px(IN)))? - px(GAP))
    }

    /// The company let them in: what opens the vault.
    pub(super) fn vault_master(&self, painter: &Painter, laying: &mut Laying) -> Result<f32> {
        let (px, say, desk, (x, w)) = (|v: f32| self.px(v), crate::say::<&'static str>, &self.quick.vault, self.form_inside());
        let mut y = self.vault_whose(laying, (x, px(IN), w))?;
        let mut words = (say("Open", "Abrir"), say("Opening…", "Abriendo…"));
        if desk.weaker == Some(desk.signs) {
            let text = why(Fail::Weaker, desk.page, false);
            y = self.form_warns(laying, said(text), (x, y, w), text)? + px(12.0);
            words.0 = say("Yes, it was me", "Sí, he sido yo");
        } else {
            let text = say("Your company let you in. Now your master password, which opens the vault. It isn't kept or sent.", "Tu empresa te ha dejado entrar. Ahora tu contraseña maestra, que abre la bóveda. No se guarda ni se envía.");
            y = self.form_says(laying, said(text), (x, y, w), text, &self.dim)? + px(12.0);
        }
        y = self.vault_asks(painter, laying, y, &[Slot::Master], words)?;
        Ok(self.form_card(painter, laying, key(Bit::Card(0)), (0.0, y + px(IN)))? - px(GAP))
    }
}
