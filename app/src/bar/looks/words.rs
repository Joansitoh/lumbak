//! The menus of the menu bar in the look of macOS (docs/MACOS.md): under our mark, of the PC; under the app's name, of the app in front; and
//! beside it File, Edit, View and Window, or Go with the desktop in front. Windows has no list of what a program offers, so those have what
//! nearly all of them do by the same keys, which are said beside each: a click types them in that window and nowhere else.
use crate::bar::apps::menu::{About, Act, Of, Offer};
use crate::bar::*;
use crate::say;
use lumbak_platform::power::Action;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Word {
    /// Our mark.
    Mark,
    /// The app's name.
    App,
    File,
    Edit,
    View,
    Window,
    Go,
}

/// What an item of those menus does, if no other menu has it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Do {
    /// Something of Windows' opens, or a folder.
    Open(&'static str),
    /// To be asked before it is done; done; and no, after all.
    Ask(Action),
    Power(Action),
    Never,
    /// All the windows but the app's are minimised; and all of them come back.
    Others,
    All,
    /// The window in front is closed, minimised, or as big as its monitor (or back to its size).
    Close,
    Minimize,
    Grow,
    /// Those keys, at once.
    Keys(&'static [u32]),
}

const CTRL: u32 = 0x11;
const SHIFT: u32 = 0x10;
const WIN: u32 = 0x5B;

impl Word {
    /// What there is on the bar, with a window in front or not.
    pub(in crate::bar) fn all(window: bool) -> &'static [Word] {
        if window { &[Word::Mark, Word::App, Word::File, Word::Edit, Word::View, Word::Window] } else { &[Word::Mark, Word::App, Word::Go] }
    }

    /// (The first two aren't words of ours.)
    pub(in crate::bar) fn text(self) -> &'static str {
        match self {
            Word::Mark | Word::App => "",
            Word::File => say("File", "Archivo"),
            Word::Edit => say("Edit", "Edición"),
            Word::View => say("View", "Visualización"),
            Word::Window => say("Window", "Ventana"),
            Word::Go => say("Go", "Ir"),
        }
    }

    /// What its menu has, of that app, whose window `front` is. (After a tab, the keys of each.)
    fn offers(self, app: Option<&Button>, name: &str, front: isize) -> Vec<Vec<Offer>> {
        use Do::*;
        let offer = |act, sign, name: String| Offer { act, sign, name };
        let does = |what, sign, name: &str| offer(Act::Word(what), sign, name.into());
        let opens = |what, sign, name| does(Open(what), sign, name);
        match self {
            Word::Mark => vec![
                vec![opens("ms-settings:about", "\u{E946}", say("About this PC", "Acerca de este PC"))],
                vec![
                    opens("ms-settings:", "\u{E713}", say("System settings…", "Ajustes del sistema…")),
                    offer(Act::Settings, "\u{E771}", say("lumbak settings…", "Ajustes de lumbak…").into()),
                    opens("ms-windows-store://home", "\u{E719}", "Microsoft Store"),
                ],
                vec![offer(Act::Tasks, "\u{E9D9}", format!("{}\tCtrl+Shift+Esc", say("Force quit…", "Forzar salida…")))],
                vec![
                    does(Power(Action::Sleep), "\u{E708}", say("Sleep", "Reposo")),
                    does(Ask(Action::Restart), "\u{E777}", say("Restart…", "Reiniciar…")),
                    does(Ask(Action::ShutDown), "\u{E7E8}", say("Shut down…", "Apagar…")),
                ],
                vec![
                    does(Power(Action::Lock), "\u{E72E}", &format!("{}\tWin+L", say("Lock screen", "Bloquear pantalla"))),
                    does(Ask(Action::SignOut), "\u{F3B1}", say("Sign out…", "Cerrar sesión…")),
                ],
            ],
            Word::App if app.is_none() => vec![vec![
                opens("ms-settings:personalization-background", "\u{E771}", say("Change the background…", "Cambiar el fondo…")),
                opens("ms-settings:display", "\u{E7F4}", say("Display settings…", "Ajustes de pantalla…")),
            ], vec![does(All, "\u{E7B3}", say("Show all", "Mostrar todo"))]],
            Word::App => vec![
                vec![
                    offer(Act::Minimize, "\u{ED1A}", say("Hide {}", "Ocultar {}").replace("{}", name)),
                    does(Others, "", say("Hide others", "Ocultar otros")),
                    does(All, "\u{E7B3}", say("Show all", "Mostrar todo")),
                ],
                vec![offer(Act::Close, "\u{E711}", say("Quit {}", "Salir de {}").replace("{}", name))],
            ],
            Word::File => {
                // (A key that names a running process says nothing of how to start it.)
                let named = app.is_some_and(|app| !app.app.starts_with("proc:") && !app.app.starts_with("hwnd:"));
                let mut first = vec![does(Keys(&[CTRL, 0x4F]), "\u{E8E5}", &format!("{}\tCtrl+O", say("Open…", "Abrir…")))];
                if named {
                    first.insert(0, offer(Act::New, "\u{E78B}", say("New window", "Nueva ventana").into()));
                }
                vec![
                    first,
                    vec![
                        does(Close, "\u{E711}", &format!("{}\tAlt+F4", say("Close window", "Cerrar ventana"))),
                        does(Keys(&[CTRL, 0x53]), "\u{E74E}", &format!("{}\tCtrl+S", say("Save", "Guardar"))),
                        does(Keys(&[CTRL, SHIFT, 0x53]), "", &format!("{}\tCtrl+{}+S", say("Save as…", "Guardar como…"), say("Shift", "Mayús"))),
                    ],
                    vec![does(Keys(&[CTRL, 0x50]), "\u{E749}", &format!("{}\tCtrl+P", say("Print…", "Imprimir…")))],
                ]
            }
            Word::Edit => vec![
                vec![
                    does(Keys(&[CTRL, 0x5A]), "\u{E7A7}", &format!("{}\tCtrl+Z", say("Undo", "Deshacer"))),
                    does(Keys(&[CTRL, 0x59]), "\u{E7A6}", &format!("{}\tCtrl+Y", say("Redo", "Rehacer"))),
                ],
                vec![
                    does(Keys(&[CTRL, 0x58]), "\u{E8C6}", &format!("{}\tCtrl+X", say("Cut", "Cortar"))),
                    does(Keys(&[CTRL, 0x43]), "\u{E8C8}", &format!("{}\tCtrl+C", say("Copy", "Copiar"))),
                    does(Keys(&[CTRL, 0x56]), "\u{E77F}", &format!("{}\tCtrl+V", say("Paste", "Pegar"))),
                    does(Keys(&[CTRL, 0x41]), "\u{E8B3}", &format!("{}\tCtrl+A", say("Select all", "Seleccionar todo"))),
                ],
                vec![does(Keys(&[CTRL, 0x46]), "\u{E721}", &format!("{}\tCtrl+F", say("Find…", "Buscar…")))],
                vec![
                    does(Keys(&[WIN, 0x48]), "\u{E720}", &format!("{}\tWin+H", say("Start dictation", "Iniciar dictado"))),
                    does(Keys(&[WIN, 0xBE]), "\u{E76E}", &format!("{}\tWin+.", say("Emoji and symbols", "Emojis y símbolos"))),
                ],
            ],
            Word::View => vec![
                // (The keypad's: the others are elsewhere on each keyboard.)
                vec![
                    does(Keys(&[CTRL, 0x30]), "", &format!("{}\tCtrl+0", say("Actual size", "Tamaño real"))),
                    does(Keys(&[CTRL, 0x6B]), "\u{E8A3}", &format!("{}\tCtrl++", say("Zoom in", "Ampliar"))),
                    does(Keys(&[CTRL, 0x6D]), "\u{E71F}", &format!("{}\tCtrl+-", say("Zoom out", "Reducir"))),
                ],
                vec![does(Keys(&[0x7A]), "\u{E740}", &format!("{}\tF11", say("Full screen", "Pantalla completa")))],
            ],
            Word::Window => {
                let windows = app.iter().flat_map(|app| &app.windows).map(|w| offer(Act::Window(w.hwnd), if w.hwnd == front { "\u{E73E}" } else { "" }, w.title.replace('\t', " ")));
                vec![
                    vec![does(Minimize, "\u{E921}", say("Minimize", "Minimizar")), does(Grow, "\u{E922}", say("Zoom", "Zoom"))],
                    vec![
                        does(Keys(&[WIN, 0x25]), "\u{E90C}", &format!("{}\tWin+←", say("Left half", "Mitad izquierda"))),
                        does(Keys(&[WIN, 0x27]), "\u{E90D}", &format!("{}\tWin+→", say("Right half", "Mitad derecha"))),
                    ],
                    windows.collect(),
                ]
            }
            Word::Go => vec![
                vec![
                    opens("shell:Personal", "\u{E8A5}", say("Documents", "Documentos")),
                    opens("shell:Desktop", "\u{E7F4}", say("Desktop", "Escritorio")),
                    opens("shell:Downloads", "\u{E896}", say("Downloads", "Descargas")),
                    opens("shell:Profile", "\u{E80F}", say("Home", "Inicio")),
                ],
                vec![
                    opens("shell:MyComputerFolder", "\u{E977}", say("This PC", "Este equipo")),
                    opens("shell:NetworkPlacesFolder", "\u{E968}", say("Network", "Red")),
                    opens("shell:RecycleBinFolder", "\u{E74D}", say("Recycle Bin", "Papelera de reciclaje")),
                ],
            ],
        }
    }
}

impl Bar {
    /// The menu of that word opens, about the app in front; or the one that is open goes there and says this.
    pub fn word_menu(&mut self, engine: &Engine, painter: &Painter, word: Word, app: Option<&Button>) -> Result<()> {
        let Some((name, front)) = self.front_said(word) else { return Ok(()) };
        let offers = word.offers(app, &name, front);
        self.menu(engine, painter, (0.0, 0.0), Some(&About { on: Hit::Word(word), name: "", of: Of::Offers(&offers) }))
    }

    /// That menu asks whether the PC is to do that.
    pub fn word_asks(&mut self, engine: &Engine, painter: &Painter, action: Action) -> Result<()> {
        let (what, yes, sign) = match action {
            Action::Restart => (say("Restart the PC now?", "¿Reiniciar el equipo ahora?"), say("Restart", "Reiniciar"), "\u{E777}"),
            Action::SignOut => (say("Sign out now?", "¿Cerrar la sesión ahora?"), say("Sign out", "Cerrar sesión"), "\u{F3B1}"),
            _ => (say("Shut down the PC now?", "¿Apagar el equipo ahora?"), say("Shut down", "Apagar"), "\u{E7E8}"),
        };
        let offers = [vec![Offer { act: Act::Word(Do::Power(action)), sign, name: yes.into() }, Offer { act: Act::Word(Do::Never), sign: "", name: say("Cancel", "Cancelar").into() }]];
        self.menu(engine, painter, (0.0, 0.0), Some(&About { on: Hit::Word(Word::Mark), name: what, of: Of::Offers(&offers) }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lumbak_platform::wins::Win;

    fn app(key: &str) -> Button {
        let window = |hwnd, title: &str| Win { hwnd, title: title.into(), app: key.into(), minimized: false };
        Button { app: key.into(), windows: vec![window(4, "One"), window(5, "Two\tthings")], recent: 1 }
    }

    #[test]
    fn the_windows_are_listed_and_the_one_in_front_is_marked() {
        let offers = Word::Window.offers(Some(&app("a.exe")), "A", 5);
        let all: Vec<_> = offers[2].iter().map(|one| (one.act, one.sign, &one.name[..])).collect();
        assert_eq!(all, [(Act::Window(4), "", "One"), (Act::Window(5), "\u{E73E}", "Two things")]);
    }

    #[test]
    fn what_cuts_the_session_is_asked_first() {
        let all: Vec<_> = Word::Mark.offers(None, "", 0).into_iter().flatten().map(|one| one.act).collect();
        for action in [Action::Restart, Action::ShutDown, Action::SignOut] {
            assert!(all.contains(&Act::Word(Do::Ask(action))) && !all.contains(&Act::Word(Do::Power(action))));
        }
    }

    #[test]
    fn an_app_that_names_only_a_process_has_no_new_window() {
        let has = |key: &str| Word::File.offers(Some(&app(key)), "A", 4).iter().flatten().any(|one| one.act == Act::New);
        assert!(has("a.exe") && !has("proc:a.exe"));
    }

    /// The keys that are said are the ones that are typed.
    #[test]
    fn each_with_keys_says_them() {
        for one in Word::all(true).iter().flat_map(|word| word.offers(Some(&app("a.exe")), "A", 4)).flatten() {
            if let Act::Word(Do::Keys(keys)) = one.act {
                let said = one.name.split_once('\t').expect("they are said").1;
                assert_eq!(said.starts_with("Ctrl"), keys[0] == CTRL, "{said}");
                assert_eq!(said.starts_with("Win"), keys[0] == WIN, "{said}");
                let last = said.chars().last().filter(char::is_ascii_uppercase);
                assert!(last.is_none_or(|last| *keys.last().unwrap() == last as u32), "{said}");
            }
        }
    }
}
