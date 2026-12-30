//! The user's mailboxes: which provider an address is of, what of a mailbox is kept in the settings, what is known of its
//! messages, and those of several put together in one list. How a server is talked with is [`imap`]'s, what a message's
//! header says [`header`]'s, what the message itself says [`body`]'s, and signing in on Microsoft's page [`oauth`]'s. The network and the passwords are `lumbak_platform::mail`'s.
//!
//! **Read only**: who, what about, when, and whether it was read; and the text of a message only when the user opens it. All that a server says is somebody else's: it has a
//! ceiling, and no answer, however wrong, may do more than fail. What fails is said by its kind, with nothing of what was read.
use crate::line_up::LineUp;
use std::cmp::Reverse;
use std::fmt;

pub mod body;
pub mod header;
pub mod imap;
pub mod marks;
pub mod oauth;
pub mod told;

/// A provider whose address says where its mail is.
#[derive(Debug, PartialEq, Eq)]
pub struct Provider {
    pub name: &'static str,
    /// The domains of its addresses. `name.*`: with any country's ending.
    domains: &'static [&'static str],
    /// By IMAP, on [`PORT`].
    pub server: &'static str,
    /// (Microsoft's take none: [`Mailbox::is_microsoft`].) It takes a password made for one program, and not the account's own.
    pub app_password: bool,
    /// Where that password is made; or, of one that takes the account's own, what it says of being read by other programs
    /// (most want it switched on there first).
    pub page: &'static str,
    /// The mailbox on the web.
    pub web: &'static str,
}

/// IMAP inside TLS from the first byte. There is no other way in: neither 143 nor going over to TLS half way.
pub const PORT: u16 = 993;

const ICLOUD: &str = "iCloud";
/// The mailboxes of a company, a school or whoever has a domain of their own there: nothing in their address says so.
const MICROSOFT_365: &str = "Microsoft";

/// From each one's own help, looked at in December 2026:
/// Gmail <https://developers.google.com/workspace/gmail/imap/imap-smtp>, <https://support.google.com/accounts/answer/185833>;
/// iCloud <https://support.apple.com/en-us/102525>, <https://support.apple.com/en-us/102654>;
/// Yahoo <https://help.yahoo.com/kb/SLN4075.html>, <https://help.yahoo.com/kb/SLN15241.html>;
/// AOL <https://help.aol.com/articles/how-do-i-use-other-email-applications-to-send-and-receive-my-aol-mail>;
/// Fastmail <https://www.fastmail.com/help/articles/1500000278342>;
/// Zoho <https://www.zoho.com/mail/help/imap-access.html> (a domain of the user's own has another server, so it is asked for);
/// GMX, WEB.DE and mail.com: the page in the table;
/// Microsoft's: the page in the table, and <https://learn.microsoft.com/exchange/client-developer/legacy-protocols/how-to-authenticate-an-imap-pop-smtp-application-by-using-oauth>.
pub const PROVIDERS: [Provider; 12] = [
    Provider { name: "Gmail", domains: &["gmail.com", "googlemail.com"], server: "imap.gmail.com", app_password: true, page: "https://myaccount.google.com/apppasswords", web: "https://mail.google.com/" },
    Provider { name: ICLOUD, domains: &["icloud.com", "me.com", "mac.com"], server: "imap.mail.me.com", app_password: true, page: "https://account.apple.com/", web: "https://www.icloud.com/mail" },
    Provider { name: "Yahoo", domains: &["yahoo.*", "ymail.com", "rocketmail.com", "myyahoo.com"], server: "imap.mail.yahoo.com", app_password: true, page: "https://login.yahoo.com/account/security", web: "https://mail.yahoo.com/" },
    Provider { name: "AOL", domains: &["aol.com", "aim.com"], server: "imap.aol.com", app_password: true, page: "https://help.aol.com/articles/create-and-manage-app-password", web: "https://mail.aol.com/" },
    Provider { name: "Fastmail", domains: &["fastmail.com", "fastmail.fm"], server: "imap.fastmail.com", app_password: true, page: "https://app.fastmail.com/settings/security", web: "https://app.fastmail.com/" },
    Provider { name: "Zoho", domains: &["zohomail.com", "zoho.com"], server: "imap.zoho.com", app_password: false, page: "https://www.zoho.com/mail/help/imap-access.html", web: "https://mail.zoho.com/" },
    Provider { name: "GMX", domains: &["gmx.com", "gmx.us"], server: "imap.gmx.com", app_password: false, page: "https://support.gmx.com/pop-imap/imap/server.html", web: "https://www.gmx.com/" },
    Provider { name: "GMX", domains: &["gmx.net", "gmx.de", "gmx.at", "gmx.ch"], server: "imap.gmx.net", app_password: false, page: "https://hilfe.gmx.net/pop-imap/imap/imap-serverdaten.html", web: "https://www.gmx.net/" },
    Provider { name: "WEB.DE", domains: &["web.de"], server: "imap.web.de", app_password: false, page: "https://hilfe.web.de/pop-imap/imap/imap-serverdaten.html", web: "https://web.de/" },
    Provider { name: "mail.com", domains: &["mail.com"], server: "imap.mail.com", app_password: false, page: "https://support.mail.com/pop-imap/imap/server.html", web: "https://www.mail.com/" },
    Provider { name: "Outlook", domains: &["outlook.*", "hotmail.*", "live.*", "msn.com", "windowslive.com", "passport.com"], server: oauth::SERVER, app_password: false, page: "https://support.microsoft.com/office/d088b986-291d-42b8-9564-9c414e2aa040", web: "https://outlook.live.com/mail/" },
    Provider { name: MICROSOFT_365, domains: &[], server: oauth::SERVER, app_password: false, page: "https://support.microsoft.com/office/d088b986-291d-42b8-9564-9c414e2aa040", web: "https://outlook.office.com/mail/" },
];

/// Why a mailbox can't be added or read. (By its kind and no more.)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fail {
    /// That is no address of a mailbox, or no name of a server.
    Address,
    Server,
    /// Outlook.com, Hotmail or Microsoft 365: they can't be added until lumbak is registered there ([`oauth::client`]).
    Microsoft,
    /// The user has to sign in on Microsoft's page, for the first time or again.
    SignIn,
    /// Microsoft wouldn't, for the user or their organisation said no.
    Denied,
    /// Microsoft knows who it is, and the mailbox doesn't open: IMAP is off in it, or it is of somebody else.
    Shut,
    /// Nobody knows where that domain's mail is: the user has to say its server.
    NoServer,
    /// No network, no such server, or no answer in time.
    Offline,
    /// The server can't prove that it is who it says: nothing was sent to it.
    Untrusted,
    /// It doesn't take that address with that password, or there is no password any more.
    Rejected,
    /// Not now, the server says.
    Busy,
    /// It said something that makes no sense.
    Unexpected,
    /// Windows' vault wouldn't keep the password.
    NotKept,
    /// The message isn't in the mailbox any more.
    Gone,
}

impl Fail {
    /// Only the user can mend it, so it isn't tried again until they ask.
    pub fn is_theirs(self) -> bool { matches!(self, Fail::Rejected | Fail::SignIn) }
}

/// A password: cleared from memory once done with, and with no way to be printed.
pub struct Secret(String);

impl Secret {
    pub fn new(text: String) -> Secret { Secret(text) }
    pub fn text(&self) -> &str { &self.0 }
}

impl Drop for Secret {
    fn drop(&mut self) {
        wipe(&mut std::mem::take(&mut self.0).into_bytes());
    }
}

/// (Told that somebody looks at it, the compiler can't leave the clearing out.)
pub fn wipe(bytes: &mut [u8]) {
    bytes.fill(0);
    std::hint::black_box(bytes);
}

/// One of the user's mailboxes, as the settings keep it: never with its password.
#[derive(Clone, PartialEq, Eq)]
pub struct Mailbox {
    address: String,
    /// The one the user said, or that was found. Empty: the provider's, or not known yet.
    server: String,
}

/// (The settings can be printed, and whose the mailboxes are is nobody's business.)
impl fmt::Debug for Mailbox {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { f.write_str("Mailbox") }
}

impl Mailbox {
    /// As the user typed it. With no `server`, the provider's if it is a known one.
    pub fn of(address: &str, server: &str) -> Result<Mailbox, Fail> { Mailbox::with(address, server, oauth::client().is_some()) }

    /// `signs`: lumbak can send the user to Microsoft's page.
    fn with(address: &str, server: &str, signs: bool) -> Result<Mailbox, Fail> {
        let (name, domain) = address.trim().rsplit_once('@').ok_or(Fail::Address)?;
        let domain = domain.to_ascii_lowercase();
        let plain = |b: u8| b.is_ascii_graphic() && !b"@\"\\(),:;<>[]".contains(&b);
        if name.is_empty() || name.len() > 64 || !name.bytes().all(plain) || !is_host(&domain) {
            return Err(Fail::Address);
        }
        let server = server.trim().to_ascii_lowercase();
        let mut new = Mailbox { address: format!("{name}@{domain}"), server: String::new() };
        // (Of a known one, what the file says doesn't count: its password goes to the provider's server.)
        if new.provider().is_none() && !server.is_empty() {
            if !is_host(&server) {
                return Err(Fail::Server);
            }
            // (Microsoft's has several names, and what signs in goes to one.)
            new.server = if [".outlook.com", ".office365.com"].iter().any(|m| server.ends_with(m)) { oauth::SERVER.into() } else { server };
        }
        if new.is_microsoft() && !signs { Err(Fail::Microsoft) } else { Ok(new) }
    }

    pub fn address(&self) -> &str { &self.address }

    fn domain(&self) -> &str { self.address.rsplit_once('@').map_or("", |a| a.1) }

    pub fn provider(&self) -> Option<&'static Provider> {
        PROVIDERS.iter().find(|p| p.domains.iter().any(|d| is_of(self.domain(), d)) || p.name == MICROSOFT_365 && self.server == p.server)
    }

    /// It is signed in to on Microsoft's page, and never with a password.
    pub fn is_microsoft(&self) -> bool { self.server() == Some(oauth::SERVER) }

    /// Where its mail is. None: it has to be found, or asked for.
    pub fn server(&self) -> Option<&str> {
        self.provider().map(|p| p.server).or(Some(&*self.server)).filter(|s| !s.is_empty())
    }

    /// Where the mail of a domain nobody knows usually is: under that same domain, so whoever answers there with a good
    /// certificate is of its owner.
    pub fn usual(&self) -> [String; 2] {
        ["imap", "mail"].map(|name| format!("{name}.{}", self.domain()))
    }

    /// What it is signed in as, one after another: the address, but of iCloud, whose help says the name first.
    pub fn users(&self) -> Vec<&str> {
        let name = self.address.split('@').next().filter(|_| self.provider().is_some_and(|p| p.name == ICLOUD));
        name.into_iter().chain([&*self.address]).collect()
    }

    /// The password as the user pasted it: those made for a program are shown in groups, whose spaces aren't of it.
    pub fn pasted(&self, password: &str) -> Secret {
        let grouped = self.provider().is_some_and(|p| p.app_password);
        // (Room for all of it from the start: growing would leave a copy behind.)
        let mut text = String::with_capacity(password.len());
        text.extend(password.trim_matches(['\r', '\n']).chars().filter(|c| !(grouped && c.is_whitespace())));
        Secret(text)
    }

    /// The same mailbox, whatever its server.
    pub fn is(&self, address: &str) -> bool { self.address.eq_ignore_ascii_case(address) }

    /// Its line in the settings, and back. (None: one that can't be read.)
    pub fn line(&self) -> String {
        if self.server.is_empty() { self.address.clone() } else { format!("{} {}", self.address, self.server) }
    }

    pub fn read(line: &str) -> Option<Mailbox> {
        let (address, server) = line.split_once(' ').unwrap_or((line, ""));
        Mailbox::of(address, server).ok().filter(|m| m.server().is_some())
    }
}

/// A server's name in full, and not a number.
fn is_host(name: &str) -> bool {
    let label = |l: &str| (1..=63).contains(&l.len()) && l.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') && !l.starts_with('-') && !l.ends_with('-');
    let last = name.rsplit_once('.').map_or("", |n| n.1);
    name.len() <= 253 && name.split('.').all(label) && last.bytes().any(|b| b.is_ascii_alphabetic())
}

/// `of` is a domain, or `name.*`: that name with a country's ending (`.es`, `.co.uk`), and not what somebody has under it.
fn is_of(domain: &str, of: &str) -> bool {
    // (Yahoo's in Japan is another company, with other servers.)
    let Some(name) = of.strip_suffix(".*") else { return domain == of };
    let Some(end) = domain.strip_prefix(name).and_then(|rest| rest.strip_prefix('.')) else { return false };
    let country = end.strip_prefix("com.").or(end.strip_prefix("co.")).map_or(!end.contains('.'), |c| c.len() == 2);
    country && domain != "yahoo.co.jp"
}

/// What is known of a message.
#[derive(Clone, PartialEq, Eq)]
#[cfg_attr(test, derive(Debug))]
pub struct Message {
    /// The server's number for it, which stays its own while the mailbox is there.
    pub id: u32,
    /// Who it is from: the name they gave themselves, or their address. The name is only what they say.
    pub from: String,
    /// Empty: it has none.
    pub address: String,
    pub subject: String,
    /// When, in seconds since 1970. (None: nobody says.)
    pub at: Option<i64>,
    pub unread: bool,
    /// From before the last ones, and here only because it is unread.
    pub older: bool,
}

/// What a mailbox said the last time.
#[derive(Clone, Default, PartialEq, Eq)]
#[cfg_attr(test, derive(Debug))]
pub struct Inbox {
    /// The last ones and the last unread, in the order they came.
    pub messages: Vec<Message>,
    /// How many are unread, of all there are.
    pub unread: u32,
    /// Which numbering its messages' are of: with another one, a number is another message's. (None: the server doesn't say.)
    pub valid: Option<u32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Which {
    All,
    Unread,
}

/// What the user does to a message. (There is nothing else that changes a mailbox, and nothing that deletes for good.)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    /// Read, or not.
    Seen(bool),
    /// To the folder where it waits to be deleted, or to the one where it is kept.
    Bin,
    Archive,
}

impl Inbox {
    /// As it is once that is done to one of its messages.
    pub fn change(&mut self, id: u32, what: Change) {
        let Some(at) = self.messages.iter().position(|m| m.id == id) else { return };
        let was = self.messages[at].unread;
        let is = match what {
            Change::Seen(seen) => {
                self.messages[at].unread = !seen;
                !seen
            }
            Change::Bin | Change::Archive => {
                self.messages.remove(at);
                false
            }
        };
        self.unread = self.unread.saturating_add(is.into()).saturating_sub(was.into());
    }
}

/// The messages of all those mailboxes in one list, the last first; and whose each is.
pub fn together<'a>(boxes: impl IntoIterator<Item = (&'a Mailbox, &'a Inbox)>, which: Which) -> Vec<(&'a Mailbox, &'a Message)> {
    let goes = |m: &Message| if which == Which::Unread { m.unread } else { !m.older };
    let mut all: Vec<_> = boxes.into_iter().flat_map(|(of, inbox)| inbox.messages.iter().rev().filter(|m| goes(m)).map(move |m| (of, m))).collect();
    all.line_up_by_key(|(_, m)| Reverse(m.at));
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(address: &str) -> Mailbox { Mailbox::of(address, "").unwrap() }

    fn name(address: &str) -> Option<&'static str> { of(address).provider().map(|p| p.name) }

    #[test]
    fn a_provider_is_known_by_its_domain() {
        let known = ["ana@gmail.com", " Ana@ICLOUD.com ", "a.b+c@yahoo.es", "a@yahoo.co.uk", "a@yahoo.com.mx", "a@gmx.de", "a@example.com", "a@yahoo.co.jp", "a@gmail.com.example.org", "a@yahoo.example.org"];
        assert_eq!(known.map(name), [Some("Gmail"), Some("iCloud"), Some("Yahoo"), Some("Yahoo"), Some("Yahoo"), Some("GMX"), None, None, None, None]);
    }

    #[test]
    fn microsofts_can_not_be_added_until_lumbak_is_registered() {
        for address in ["a@outlook.com", "a@hotmail.co.uk", "a@live.com.mx", "a@msn.com", "a@Outlook.es"] {
            assert_eq!(Mailbox::with(address, "imap.example.com", false), Err(Fail::Microsoft), "{address}");
            let one = Mailbox::with(address, "imap.example.com", true).unwrap();
            assert!(one.is_microsoft() && one.line() == address.to_lowercase() && one.provider().unwrap().name == "Outlook");
        }
        for server in ["outlook.office365.com", "imap-mail.outlook.com"] {
            assert_eq!(Mailbox::with("a@example.com", server, false), Err(Fail::Microsoft));
            let one = Mailbox::with("a@example.com", server, true).unwrap();
            assert!(one.is_microsoft() && one.line() == "a@example.com outlook.office365.com" && one.provider().unwrap().name == MICROSOFT_365);
        }
        assert!(["a@live.example.com", "a@example.com", "a@gmail.com"].iter().all(|address| !Mailbox::with(address, "", true).unwrap().is_microsoft()));
        assert_eq!(Mailbox::of("a@outlook.com", "").is_ok(), oauth::client().is_some());
    }

    #[test]
    fn what_is_no_address_is_refused() {
        for bad in ["", "ana", "@gmail.com", "ana@", "ana@gmail", "a b@example.com", "a\r\nb@example.com", "a\0@example.com", "a@b@example.com", "\"a\"@example.com", "ñ@example.com", "a@ex_ample.com", "a@-a.com", "a@10.0.0.1", "a@example..com"] {
            assert_eq!(Mailbox::of(bad, ""), Err(Fail::Address), "{bad:?}");
        }
        assert_eq!(Mailbox::of(&format!("{}@example.com", "a".repeat(65)), ""), Err(Fail::Address));
    }

    #[test]
    fn what_is_no_server_is_refused() {
        for bad in ["localhost", "127.0.0.1", "imap.example.com:143", "http://imap.example.com", "imap.example.com\r\n", "a b.example.com"].iter().filter(|b| b.trim() == **b) {
            assert_eq!(Mailbox::of("a@example.com", bad), Err(Fail::Server), "{bad:?}");
        }
    }

    #[test]
    fn a_known_providers_password_goes_nowhere_else() {
        assert_eq!(Mailbox::read("a@gmail.com imap.evil.example").unwrap().server(), Some("imap.gmail.com"));
    }

    #[test]
    fn its_line_comes_back_as_it_was() {
        for (address, server) in [("a@gmail.com", ""), ("Ana@example.com", "mail.example.org")] {
            let one = Mailbox::of(address, server).unwrap();
            assert_eq!(Mailbox::read(&one.line()), Some(one));
        }
        assert_eq!(["a@example.com", "", " "].map(Mailbox::read), [const { None }; 3]); // (the first has no server)
    }

    #[test]
    fn nothing_of_a_mailbox_is_printed() {
        assert_eq!(format!("{:?}", of("a@gmail.com")), "Mailbox");
    }

    #[test]
    fn icloud_is_signed_in_by_the_name_first() {
        assert_eq!(of("ana@me.com").users(), ["ana", "ana@me.com"]);
        assert_eq!(of("ana@gmail.com").users(), ["ana@gmail.com"]);
    }

    #[test]
    fn the_spaces_of_an_app_password_are_not_of_it() {
        assert_eq!(of("a@gmail.com").pasted("abcd efgh\u{a0}ijkl mnop\r\n").text(), "abcdefghijklmnop");
        assert_eq!(of("a@example.com").pasted(" a b \n").text(), " a b ");
    }

    #[test]
    fn the_pages_are_https_and_the_servers_are_servers() {
        for p in &PROVIDERS {
            assert!([p.page, p.web].iter().all(|url| url.starts_with("https://") && url.bytes().all(|b| b.is_ascii_graphic())) && is_host(p.server), "{}", p.name);
        }
    }

    fn one(id: u32, at: Option<i64>, unread: bool, older: bool) -> Message {
        Message { id, from: String::new(), address: String::new(), subject: String::new(), at, unread, older }
    }

    fn ids(boxes: &[(Mailbox, Inbox)], which: Which) -> Vec<u32> {
        together(boxes.iter().map(|(of, inbox)| (of, inbox)), which).iter().map(|m| m.1.id).collect()
    }

    #[test]
    fn what_is_done_to_a_message_counts() {
        let mut inbox = Inbox { messages: vec![one(1, None, true, false), one(2, None, false, false)], unread: 9, valid: None };
        for (id, what, unread, many) in [(1, Change::Seen(true), 8, 2), (1, Change::Seen(true), 8, 2), (2, Change::Seen(false), 9, 2), (2, Change::Bin, 8, 1), (7, Change::Bin, 8, 1), (1, Change::Archive, 8, 0)] {
            inbox.change(id, what);
            assert_eq!((inbox.unread, inbox.messages.len()), (unread, many), "{what:?}");
        }
    }

    #[test]
    fn several_go_together_by_date() {
        let boxes = [
            (of("a@gmail.com"), Inbox { messages: vec![one(1, Some(5), true, true), one(2, Some(30), false, false), one(3, Some(50), true, false)], unread: 9, valid: None }),
            (of("a@yahoo.com"), Inbox { messages: vec![one(10, None, true, false), one(11, Some(40), false, false), one(12, Some(50), true, false)], unread: 2, valid: None }),
        ];
        assert_eq!(ids(&boxes, Which::All), [3, 12, 11, 2, 10]);
        assert_eq!(ids(&boxes, Which::Unread), [3, 12, 1, 10]);
    }
}
