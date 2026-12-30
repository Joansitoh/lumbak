//! The packs of icons that are ready to be had: which there are, whose they are, and where the picture of each app is in them.
//! None of them comes with lumbak: the pictures are fetched when the user asks for a pack, as their authors
//! had them at one commit, and from then on they are a folder of pictures like any other (`own_icons`).
//!
//! Only sets with an open licence are here, drawn anew in the manner of a system. A system's own icons are its maker's.
//!
//! Two are sets as they come. The other two are made on this PC of plain marks, white on a tile of the app's colour, which is
//! how Windows 8.1 had them, or under a glass, as Windows 7's bar looked.

use crate::settings::Look;

/// One of them.
#[derive(Debug, PartialEq)]
pub struct Ready {
    /// The folder it goes in.
    pub id: &'static str,
    pub name: &'static str,
    /// Whose it is, with its licence, and where that is said.
    pub by: &'static str,
    pub page: &'static str,
    how: How,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum How {
    Mac,
    Windows,
    Flat,
    Glass,
}

pub const READY: [Ready; 4] = [
    Ready { id: "macos", name: "macOS", by: "WhiteSur, vinceliuice (GPL-3.0)", page: "https://github.com/vinceliuice/WhiteSur-icon-theme", how: How::Mac },
    Ready { id: "windows-10", name: "Windows 10", by: "Win11, yeyushengfan258 (GPL-3.0)", page: "https://github.com/yeyushengfan258/Win11-icon-theme", how: How::Windows },
    Ready { id: "windows-81", name: "Windows 8.1", by: MARKS, page: "https://github.com/simple-icons/simple-icons", how: How::Flat },
    Ready { id: "windows-7", name: "Windows 7", by: MARKS, page: "https://github.com/simple-icons/simple-icons", how: How::Glass },
];
const MARKS: &str = "Simple Icons (CC0), Fluent UI System Icons, Microsoft (MIT)";

/// The one that goes with that look. (Vista's icons were those of Windows 7.)
pub fn of_look(look: Look) -> Option<&'static Ready> {
    let how = match look {
        Look::Macos => How::Mac,
        Look::Windows10 => How::Windows,
        Look::Windows81 => How::Flat,
        Look::Windows7 | Look::WindowsVista => How::Glass,
        Look::Islands | Look::Base | Look::Windows11 => return None,
    };
    READY.iter().find(|ready| ready.how == how)
}

// Each as it was at that commit, or in that version: what is there can't become something else. From a server made to give out the
// files of open projects one by one, which where they are kept is limited.
const MAC: &str = "https://cdn.jsdelivr.net/gh/vinceliuice/WhiteSur-icon-theme@73d8040da51a9ed74e47c7366e7e9ff437601a5c/src/apps/scalable/";
const WINDOWS: &str = "https://cdn.jsdelivr.net/gh/yeyushengfan258/Win11-icon-theme@a5b460a407da143b32f19a503d7fcebb3edf2371/src/apps/scalable/";
const BRANDS: &str = "https://cdn.jsdelivr.net/npm/simple-icons@11.0.0/icons/";
const SIGNS: &str = "https://cdn.jsdelivr.net/npm/@fluentui/svg-icons@1.1.300/icons/";

/// An app: what its file is called (each of its names, as `own_icons::Pack` asks for them), its picture in each of the two sets, and
/// its mark, which with a `=` is one of the signs, on that colour. An empty one: that set hasn't it.
type App = (&'static str, &'static str, &'static str, &'static str, u32);

/// A picture to fetch: from where, for which files, and on which colour if it is a mark.
#[derive(Debug, PartialEq)]
pub struct Picture {
    pub url: String,
    pub files: Vec<String>,
    ground: Option<u32>,
}

impl Picture {
    /// The same where its authors keep it, for when that server hasn't it: it leaves out what is of a big project now and then.
    pub fn at_home(&self) -> String {
        match self.url.strip_prefix("https://cdn.jsdelivr.net/gh/") {
            Some(rest) => format!("https://raw.githubusercontent.com/{}", rest.replacen('@', "/", 1)),
            None => self.url.clone(),
        }
    }
}

impl Ready {
    /// All it has.
    pub fn pictures(&self) -> Vec<Picture> {
        let plain = |set: &str, name: &str| (!name.is_empty()).then(|| (format!("{set}{name}.svg"), None));
        let marked = |mark: &str, colour| match mark.strip_prefix('=') {
            _ if mark.is_empty() => None,
            Some(sign) => Some((format!("{SIGNS}{sign}_24_filled.svg"), Some(colour))),
            None => Some((format!("{BRANDS}{mark}.svg"), Some(colour))),
        };
        let one = |(names, mac, windows, mark, colour): &App| {
            let (url, ground) = match self.how {
                How::Mac => plain(MAC, mac),
                How::Windows => plain(WINDOWS, windows),
                How::Flat | How::Glass => marked(mark, *colour),
            }?;
            Some(Picture { url, files: names.split('|').map(|name| format!("{name}.svg")).collect(), ground })
        };
        APPS.iter().filter_map(one).collect()
    }

    /// What goes in the file, of what came: the picture itself, or the mark on its tile. None: that is no picture.
    pub fn drawn(&self, picture: &Picture, came: &str) -> Option<String> {
        match picture.ground {
            None => came.contains("<svg").then(|| came.to_string()),
            Some(ground) => Some(tile(&outline(came)?, ground, self.how == How::Glass)),
        }
    }
}

/// The outlines of a mark, one after another. Only the letters and numbers of one are taken: they go in a drawing of ours.
fn outline(svg: &str) -> Option<String> {
    let parts: Vec<&str> = svg.split(" d=\"").skip(1).filter_map(|rest| Some(rest.split_once('"')?.0)).collect();
    let plain = |c: char| c.is_ascii_alphanumeric() || matches!(c, ' ' | '.' | ',' | '-' | '+' | '\n');
    (!parts.is_empty() && parts.iter().all(|part| part.chars().all(plain))).then(|| parts.join(" "))
}

/// A mark of 24 by 24 on a tile of 48: flat, or lit from above and under a glass.
fn tile(mark: &str, ground: u32, glass: bool) -> String {
    let [_, r, g, b] = ground.to_be_bytes();
    let light = 0.299 * r as f32 + 0.587 * g as f32 + 0.114 * b as f32;
    let ink = if light > 200.0 { "#1a1a1a" } else { "#fff" };
    // So much of the way to white, or to black.
    let to = |k: f32| {
        let one = |c: u8| if k > 0.0 { c as f32 + (255.0 - c as f32) * k } else { c as f32 * (1.0 + k) } as u8;
        format!("#{:02x}{:02x}{:02x}", one(r), one(g), one(b))
    };
    let (own, head) = (to(0.0), r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 48 48">"#);
    if !glass {
        return format!(r#"{head}<rect x="2" y="2" width="44" height="44" fill="{own}"/><path transform="translate(12 12)" fill="{ink}" d="{mark}"/></svg>"#);
    }
    let (top, foot, glow, edge) = (to(0.35), to(-0.45), to(0.75), to(-0.6));
    format!(
        r##"{head}<defs><linearGradient id="a" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{top}"/><stop offset=".5" stop-color="{own}"/><stop offset="1" stop-color="{foot}"/></linearGradient>
<radialGradient id="c" cx=".5" cy="1.05" r=".7"><stop offset="0" stop-color="{glow}" stop-opacity=".8"/><stop offset="1" stop-color="{own}" stop-opacity="0"/></radialGradient>
<linearGradient id="b" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#fff" stop-opacity=".75"/><stop offset="1" stop-color="#fff" stop-opacity=".12"/></linearGradient></defs>
<rect x="2.5" y="2.5" width="43" height="43" rx="7" fill="url(#a)" stroke="{edge}"/><rect x="3" y="3" width="42" height="42" rx="6.5" fill="url(#c)"/>
<rect x="3.5" y="3.5" width="41" height="41" rx="6" fill="none" stroke="#fff" stroke-opacity=".45"/><path transform="translate(12 13)" fill="#000" fill-opacity=".35" d="{mark}"/>
<path transform="translate(12 12)" fill="{ink}" d="{mark}"/><path d="M4 10a6 6 0 0 1 6-6h28a6 6 0 0 1 6 6v11c-12 4-28 4-40 0z" fill="url(#b)"/></svg>"##
    )
}

#[rustfmt::skip]
const APPS: &[App] = &[
    ("explorer|File Explorer", "file-manager", "file-manager", "=folder", 0xe3a21a),
    ("chrome", "google-chrome", "google-chrome", "googlechrome", 0x4285f4),
    ("firefox", "firefox", "firefox", "firefoxbrowser", 0xff7139),
    ("msedge", "microsoft-edge", "microsoft-edge", "microsoftedge", 0x0078d7),
    ("brave", "brave", "", "brave", 0xfb542b),
    ("opera", "opera", "opera", "opera", 0xff1b2d),
    ("vivaldi", "vivaldi", "vivaldi", "vivaldi", 0xef3939),
    ("arc", "", "", "arc", 0xfcbfbd),
    ("zen", "zen-browser", "", "", 0x000000),
    ("tor|Tor Browser", "browser-tor", "browser-tor", "torbrowser", 0x7d4698),
    ("thunderbird", "thunderbird", "thunderbird", "thunderbird", 0x0a84ff),
    ("discord", "discord", "discord", "discord", 0x5865f2),
    ("telegram", "telegram", "telegram", "telegram", 0x26a5e4),
    ("WhatsApp|WhatsAppDesktop|WhatsApp.Root", "whatsapp", "whatsapp", "whatsapp", 0x25d366),
    ("signal", "signal-desktop", "", "signal", 0x3a76f0),
    ("slack", "slack", "slack", "slack", 0x4a154b),
    ("teams|ms-teams|MSTeams", "teams-for-linux", "", "microsoftteams", 0x6264a7),
    ("zoom", "Zoom", "Zoom", "zoom", 0x0b5cff),
    ("skype|SkypeApp", "skype", "skype", "skype", 0x00aff0),
    ("spotify|SpotifyMusic", "spotify-client", "spotify-client", "spotify", 0x1db954),
    ("vlc", "vlc", "vlc", "vlcmediaplayer", 0xff8800),
    ("iTunes|AppleMusicWin", "", "", "applemusic", 0xfa243c),
    ("obs64", "obs", "obs", "obsstudio", 0x302e31),
    ("audacity", "audacity", "audacity", "audacity", 0x0000cc),
    ("steam|steamwebhelper", "steam", "steam", "steam", 0x000000),
    ("EpicGamesLauncher", "", "", "epicgames", 0x313131),
    ("GalaxyClient", "", "", "gogdotcom", 0x86328a),
    ("Battle.net", "battlenet", "", "battledotnet", 0x4381c3),
    ("EADesktop", "", "", "ea", 0x000000),
    ("upc|UbisoftConnect", "", "", "ubisoft", 0x000000),
    ("GamingApp|XboxPcApp", "", "", "xbox", 0x107c10),
    ("MinecraftLauncher|Minecraft", "minecraft", "minecraft", "minecraft", 0x62b47a),
    ("RobloxPlayerBeta", "roblox", "", "roblox", 0x000000),
    ("Code|VisualStudioCode", "visual-studio-code", "visualstudiocode", "visualstudiocode", 0x007acc),
    ("devenv", "", "", "visualstudio", 0x5c2d91),
    ("cursor", "", "", "", 0x000000),
    ("idea64", "idea", "idea", "intellijidea", 0x000000),
    ("pycharm64", "pycharm", "", "pycharm", 0x000000),
    ("webstorm64", "webstorm", "webstorm", "webstorm", 0x000000),
    ("rider64", "rider", "rider", "rider", 0x000000),
    ("clion64", "clion", "clion", "clion", 0x000000),
    ("phpstorm64", "phpstorm", "phpstorm", "phpstorm", 0x000000),
    ("studio64", "android-studio", "android-studio", "androidstudio", 0x3ddc84),
    ("sublime_text", "sublime-text", "sublime-text", "sublimetext", 0xff9800),
    ("notepad++", "", "", "notepadplusplus", 0x90e59a),
    ("WindowsTerminal|cmd|OpenConsole", "terminal", "terminal", "windowsterminal", 0x4d4d4d),
    ("powershell|pwsh", "terminal", "terminal", "powershell", 0x5391fe),
    ("Docker Desktop", "docker", "docker", "docker", 0x2496ed),
    ("GitHubDesktop", "github-desktop", "github", "github", 0x181717),
    ("postman", "postman", "", "postman", 0xff6c37),
    ("unity", "unityhub", "", "unity", 0x000000),
    ("UnrealEditor", "", "", "unrealengine", 0x0e1128),
    ("blender", "blender", "", "blender", 0xe87d0d),
    ("gimp|gimp-2.10|gimp-3", "gimp", "gimp", "gimp", 0x5c5543),
    ("inkscape", "inkscape", "inkscape", "inkscape", 0x000000),
    ("krita", "krita", "", "krita", 0x3babff),
    ("figma", "figma", "figma", "figma", 0xf24e1e),
    ("photoshop", "", "", "adobephotoshop", 0x31a8ff),
    ("illustrator", "", "", "adobeillustrator", 0xff9a00),
    ("Adobe Premiere Pro", "", "", "adobepremierepro", 0x9999ff),
    ("AfterFX", "", "", "adobeaftereffects", 0x9999ff),
    ("acrobat|AcroRd32", "", "", "adobeacrobatreader", 0xec1c24),
    ("resolve", "resolve", "", "", 0x000000),
    ("winword", "ms-word", "ms-word", "microsoftword", 0x2b579a),
    ("excel", "ms-excel", "ms-excel", "microsoftexcel", 0x217346),
    ("powerpnt", "ms-powerpoint", "ms-powerpoint", "microsoftpowerpoint", 0xb7472a),
    ("outlook|olk|OutlookForWindows", "ms-outlook", "ms-outlook", "microsoftoutlook", 0x0078d4),
    ("onenote", "ms-onenote", "ms-onenote", "microsoftonenote", 0x7719aa),
    ("msaccess", "access", "access", "microsoftaccess", 0xa4373a),
    ("soffice|LibreOffice", "libreoffice", "libreoffice", "libreoffice", 0x18a303),
    ("OneDrive", "", "", "microsoftonedrive", 0x0078d4),
    ("Dropbox", "dropbox", "dropbox", "dropbox", 0x0061ff),
    ("GoogleDriveFS", "google-drive", "", "googledrive", 0x4285f4),
    ("notion", "notion", "", "notion", 0x000000),
    ("obsidian", "obsidian", "", "obsidian", 0x7c3aed),
    ("evernote", "evernote", "", "evernote", 0x00a82d),
    ("todoist", "todoist", "todoist", "todoist", 0xe44332),
    ("1password", "keyring-manager", "keyring-manager", "1password", 0x1a285f),
    ("bitwarden", "bitwarden", "", "bitwarden", 0x175ddc),
    ("KeePassXC|KeePass", "", "keepassxc", "keepassxc", 0x6cac4d),
    ("qbittorrent", "qbittorrent", "qbittorrent", "", 0x000000),
    ("filezilla", "filezilla", "", "filezilla", 0xbf0000),
    ("VirtualBox", "virtualbox", "virtualbox", "virtualbox", 0x183a61),
    ("vmware|vmplayer", "vmware-workstation", "vmware-workstation", "vmware", 0x607078),
    ("TeamViewer", "teamviewer", "teamviewer", "teamviewer", 0x004680),
    ("AnyDesk", "anydesk", "", "anydesk", 0xef443b),
    ("wireshark", "wireshark", "", "wireshark", 0x1679a7),
    ("nvidia app", "nvidia", "", "nvidia", 0x76b900),
    ("ChatGPT", "", "", "openai", 0x412991),
    ("Claude", "claude", "claude", "", 0x000000),
    ("WindowsCalculator|calc", "calc", "accessories-calculator", "=calculator", 0x5c6b7a),
    ("notepad|WindowsNotepad", "accessories-text-editor", "accessories-text-editor", "=notepad", 0x2d7d9a),
    ("mspaint|Paint", "gnome-paint", "gnome-paint", "=paint_brush", 0xb4009e),
    ("Photos|Windows.Photos", "shotwell", "accessories-image-viewer", "=image", 0x0f6cbd),
    ("WindowsCamera", "accessories-camera", "accessories-camera", "=camera", 0x6b4fa0),
    ("SystemSettings|ImmersiveControlPanel", "preferences-system", "preferences-system", "=settings", 0x4c5866),
    ("Taskmgr", "utilities-system-monitor", "utilities-system-monitor", "=data_trending", 0x107c10),
    ("WindowsStore", "softwarecenter", "gnome-software", "=shopping_bag", 0x00a300),
    ("WindowsAlarms", "preferences-system-time", "preferences-system-time", "=clock", 0xc4314b),
    ("WindowsMaps", "", "gnome-maps", "=map", 0x8661c5),
    ("ScreenSketch|SnippingTool", "accessories-screenshot", "accessories-screenshot", "=cut", 0xca5010),
    ("MicrosoftStickyNotes", "basket", "basket", "=note", 0xd39300),
    ("BingWeather", "indicator-weather", "", "=weather_sunny", 0x2b88d8),
    ("windowscommunicationsapps", "internet-mail", "internet-mail", "=mail", 0x0072c6),
    ("ZuneMusic", "gnome-music", "gnome-music", "=music_note_2", 0xd83b01),
    ("ZuneVideo", "smplayer", "smplayer", "=video", 0xb4009e),
    ("WindowsSoundRecorder", "gnome-sound-recorder", "gnome-sound-recorder", "=mic", 0x00b7c3),
    ("control|ControlPanel", "preferences-system", "preferences-system", "=settings", 0x4c5866),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::own_icons::Pack;

    #[test]
    fn each_pack_has_the_apps_people_have() {
        for ready in &READY {
            let pictures = ready.pictures();
            assert!(pictures.len() > 60, "{}", ready.id);
            let pack = Pack::new(pictures.iter().flat_map(|p| p.files.clone()));
            for app in [r"C:\Program Files\Google\Chrome\Application\chrome.exe", "MSEdge", r"C:\Windows\explorer.exe", "Microsoft.WindowsCalculator_8wekyb3d8bbwe!App", "SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify", "Microsoft.Office.WINWORD.EXE.15"] {
                assert!(pack.find(app, "").is_some(), "{} {app}", ready.id);
            }
            for picture in &pictures {
                assert!(picture.url.starts_with("https://cdn.jsdelivr.net/") && !picture.url.contains(' '), "{}", picture.url);
                assert!(picture.files.iter().all(|f| !f.contains(['/', '\\', ':', '|', '?', '*', '"', '<', '>'])), "{:?}", picture.files);
            }
        }
        let of = |n: usize| READY[n].pictures()[1].at_home();
        assert_eq!(of(0), "https://raw.githubusercontent.com/vinceliuice/WhiteSur-icon-theme/73d8040da51a9ed74e47c7366e7e9ff437601a5c/src/apps/scalable/google-chrome.svg");
        assert_eq!(of(2), "https://cdn.jsdelivr.net/npm/simple-icons@11.0.0/icons/googlechrome.svg");
        // No name twice: the second would write over the first.
        let mut names: Vec<_> = APPS.iter().flat_map(|app| app.0.split('|')).map(str::to_ascii_lowercase).collect();
        let all = names.len();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), all);
    }

    #[test]
    fn a_look_that_was_a_systems_has_its_pack() {
        assert_eq!([Look::Macos, Look::Windows10, Look::Windows81, Look::Windows7, Look::WindowsVista, Look::Islands].map(|look| of_look(look).map(|ready| ready.id)), [Some("macos"), Some("windows-10"), Some("windows-81"), Some("windows-7"), Some("windows-7"), None]);
    }

    #[test]
    fn a_mark_goes_on_its_tile_and_nothing_else_of_its_file_does() {
        let [_, _, flat, glass] = &READY;
        let picture = Picture { url: String::new(), files: Vec::new(), ground: Some(0x1db954) };
        let came = r#"<svg role="img" viewBox="0 0 24 24"><title>A</title><path d="M0 0h4v4z"/><path fill="red" d="M8 8h2v2z"/></svg>"#;
        let drawn = flat.drawn(&picture, came).unwrap();
        assert!(drawn.contains("#1db954") && drawn.contains(r#"d="M0 0h4v4z M8 8h2v2z""#) && !drawn.contains("title"), "{drawn}");
        assert!(glass.drawn(&picture, came).unwrap().contains("linearGradient"));
        for bad in ["", "<html>no</html>", r#"<path d="M0 0<script>"/>"#] {
            assert_eq!(flat.drawn(&picture, bad), None, "{bad}");
        }
        // A light tile has a dark mark.
        assert!(tile("M0 0z", 0xffe01b, false).contains("#1a1a1a"));
    }
}
