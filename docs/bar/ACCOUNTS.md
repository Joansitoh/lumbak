# The mailboxes and the passwords

The engines behind both. [PASSWORDS.md](../PASSWORDS.md) has the rules of the second.

## The mailboxes

**The mailboxes.** (The engine. What shows them is a subview of the quick settings.) `core::mail` knows the providers, what is asked of a
server and what its answers mean (`imap`), what a message's header says (`header`), what its text is (`body`) and how one is told in a list (`told`); `platform::mail` has the connection and the passwords;
`app/src/feeds/mail.rs` says when, and is what the view asks: `opens`, `again`, `show`, `add`, `sign`, `adding`, `cancel`, `remove`, `boxes`, `list`, `unread`, `reads`, `text`.
- *Locked with Windows Hello* (`platform::mail::lock`), if the user turns it on: all that opens the mailboxes stays in Windows' vault, sealed (AES-256-GCM) with one random key, and that key sealed by Hello. Locked, nothing is
  asked of any server. It keeps them from who reads that vault, the disk or a backup; not from a program that is already running as the user while the mail is open.

- *When it reads*: when the view opens and what is known is older than a minute, when the user asks, and every five minutes on the clock's own minute only
  while something shows how many are unread (`Mail::show`). One thread reads them one after another, leaves word of each (`WM_MAIL`) and ends with the
  last. With no mailbox there is nothing: no thread, no connection, no timer. A password that wasn't taken is tried again only when the user asks.
- *New mail tells of itself* (`core::mail::imap::ear`, `platform::mail::Live`, `app/src/feeds/mail/news.rs`; the option is `mail_notices`). Where the server has IDLE (RFC 2177) a line stays open to
  it, one for each mailbox, and **nobody waits on it**: what comes is asked of Windows ahead (`LoadAsync`), which calls back from its own pool and leaves word (`WM_MAIL`). Only then
  does a thread begin: it says DONE, asks for what came after the last one told and which of those told are still unread, goes back to IDLE, and ends. So at rest there is a socket for each mailbox, and no
  thread nor timer of ours. All that is timed hangs from the clock's own minute (`Mail::tick`): a line is renewed every 10 min (servers may hang up at 30, and some routers forget it before); one that
  was lost is tried again at once, and then after 1, 2, 4, 8 and 15 min, and only while somebody is there to see it; all at once after the PC slept (two minutes more than 90 s apart) or with
  another network. A server with no IDLE is asked every 3 min. A password that wasn't taken isn't tried again. With no mailbox, or with the option off, there is nothing.
- *What was there before is never told, nor one twice*: up to where each mailbox was told is a `Mark`, its UIDVALIDITY and a UID, kept in the state (`mail_told`) in the order of the settings,
  and nothing else of it is. The first reading only sets it; with another numbering it begins anew. What came while lumbak was shut is told as it starts, if it is still unread.
- *A notification of ours* is among those of Windows from the moment both are read (`WM_MAIL_NEWS`), with ids Windows never uses (`mail::is`), and goes through the same: do not disturb, full screen, the
  list, its stack. A click opens the message in the quick settings' mail (its page on the web in the looks of Windows, which have no such panel); its buttons mark it as read, archive it or move it to the bin
  (`Mail::change`, as in the view). It stays until it is put away, or read or gone anywhere: opened here, or somewhere else, which the server says on the same line. Several at once are one card on the pill
  ("3 new messages"), that opens the list. "Turn off all notifications" in its menu is the option itself, with its Undo.
- *Its icon is its provider's mark* (`core::mail::marks`): a few fills of SVG each, by a key (`mail:Gmail`) that is the note's app and says nothing of the mailbox. `own_icons::find` answers that key where any app's
  icon is read, on the worker (`compose::marked`: Direct2D in a bitmap in memory, with no device), so every look has it with nothing of its own; and `Bar::know` asks for those of the user's mailboxes ahead. A provider that
  isn't known has the envelope (`marks::ANY`), and so has what stands for mail of several (`marks::one_for`). The list of mailboxes paints the same marks.
- *The code in a new message* (`ear::code_of`; only with `code_notices`, and only of one the server got in the last 5 min) is looked for in its subject and, with none there, in the first 32 KB of its text, asked for
  with BODY.PEEK by the thread that heard of it. The text is dropped as soon as it has been looked at; the code goes to the pill's card (`Mail::codes`) and is gone with it. Each has a card of its own, apart from the one for several.
- *What it reads*: of the inbox, the last 30 messages and the last 30 unread, and how many are unread. Only `From`, `Subject`, `Date` and the flags, by
  EXAMINE and BODY.PEEK: reading marks, moves and deletes nothing. The date is the sender's to write: one from the future, or none, goes by
  the message that came before it.
- *What is done to a message* (`Mail::change`: read, unread, to the archive, to the bin) is done only by the user's click, to that one message by its number, and if the server
  still counts them the same way. It shows at once and its server is told after, one thing at a time; if it won't, the mailbox is read again and the list says so. To the archive and to
  the bin it is *moved* (MOVE, to the folder that the server itself marks as such): nothing is ever deleted for good, and a server that can't move is told nothing.
- *A message's text* is asked for only when the user opens it, one at a time and on its own thread, by its number (`UID FETCH … BODY.PEEK[]<0.262144>`) and only if
  the server still counts its messages the same way (UIDVALIDITY); else it is said to be gone. It stays unread there. Only its first 256 KB come, and 20,000 letters of them are shown,
  with a line that says there is more. It is kept in memory while it is open, and no longer.
- *What a message says is somebody else's too* (`core::mail::body`): its parts are gone through with a list, not by calling itself, and how many and how deep has a ceiling. Its plain
  text is taken; where there is only HTML, its words are, by a small reader that knows no styles, scripts nor pictures. Nothing in it is fetched, run or opened, and of what is attached
  only the names and sizes are told. The tests cut and change its bytes.
- *The password goes to its server and nowhere else*, inside TLS from the first byte on port 993. Windows' own sockets (`StreamSocket`) look at the
  certificate and its name; there is no other way to connect, so none to fall back to. Of a known provider the server is the table's, whatever the settings say. Of
  another domain with no server given, `imap.` and `mail.` of that same domain are knocked at, with no password. Mozilla's list isn't asked
  (it would be told whose mail it is), nor the domain's own autoconfig file (it may come without TLS and send the password anywhere).
- *What a server says is somebody else's*: a line, a piece, an answer and all of them together have ceilings, and so has the time. Nothing is built of
  brackets inside brackets. Control characters, and those that turn a text around or aren't seen, are left out of names and subjects. A name or a password goes
  quoted or by its length, and one with an end of line in it isn't sent. The tests cut and change every byte of a conversation.
- *Nothing of a mailbox is written anywhere* but its address and server in the settings (`mail_boxes`) and its password in Windows' vault
  (`lumbak:mail:<address>`; of Microsoft's, a token), kept only once its server took it. A `Mailbox` prints as "Mailbox", a `Secret` can't be printed, and what fails is said by its
  kind (`core::mail::Fail`).
- *Outlook.com, Hotmail, Live and Microsoft 365 are signed in to on Microsoft's page* (`core::mail::oauth`, `crates/platform/src/net/mail/microsoft.rs`), for they take no password by IMAP: OAuth's code with PKCE, in the user's own
  browser, that comes back to a port of this PC. Not the code that is typed on another device: Microsoft tells companies to block it, for it is what is used to rob accounts. From there on it is IMAP as in the rest.
  **lumbak has to be registered at Microsoft's** (Entra), and its number goes in `oauth::CLIENT`: it is public, there is no secret, and another program's is never used. While it is empty those mailboxes are refused
  (`Fail::Microsoft`) and nothing offers them; the tests of what shows them only go all the way with it.
  - *The port* (`platform::back`, which the passwords have too) is Windows' to choose, only on 127.0.0.1, and there only while the user is at the page: 5 min at most, and it goes with its thread as soon as nobody waits (`Adding::left`). One line at a time, 32 KB and
    2 s each. Only `GET /` with the `state` of that time is heard, whatever else comes gets a 404 and the wait goes on, and what the browser shows has no script and nothing of what was asked. The registration says
    `http://localhost`, of which Microsoft takes any port. Another program of this PC that got the code could do nothing with it without the verifier.
  - *The tokens* go to `login.microsoftonline.com` (fixed, no redirect followed) and to `outlook.office365.com`, whatever server was written; `platform::mail::signed` is where a password can't go there, nor a token anywhere
    else. In Windows' vault, where a password would be, is the one that gets others, marked (`oauth::to_vault`), and in several entries if it is longer than one holds (`lumbak:mail:<address>:2`…), which go together. The
    one that opens the mailbox is only in memory. It is renewed as something is to be read and it is ending, or isn't taken: one at a time, never by a timer, and the new one of the vault takes the place of the one before.
  - *What fails*: `SignIn`, the sign-in is over (90 days unused, another password, or taken back) and isn't tried again until the user does it; `Denied`, they or their organization said no; `Shut`, Microsoft knows who it is but
    the mailbox doesn't open, for IMAP is off in it (in personal ones it is, until it is turned on) or it is of another address.
- `--fake-mail` plays all of it with made-up people in some 60 s, a message opened in the subview and new ones that tell of themselves among it, and says on stderr only how many. No trial reads a real mailbox nor looks at a password.

## The passwords

**The passwords.** (The engine. Its page is a subview of the quick settings.) `core::vault` has the keys, the items, what is asked of a server and when one locks; `platform` carries it, and has the copy and
Windows Hello; `app/src/feeds/vaults.rs` holds the vaults. It is asked with `ask`, `used` and `choose`, and says how they are with `told`, after each `came` (`WM_VAULT`, or its timer). The page has it as a `Holds`, in which the one being connected is 0.
Each thing asked has a thread that ends with it: at rest there is none, nor a timer with every vault locked. What brings a vault and what changes something in it go one after the other (`Turn::line`), and nothing is changed but by the user's own press (`Ask::Write`). What locks them is told to `vaults::hears` from the window's procedure itself.
What is sent, to where, and the rules it keeps are in `docs/PASSWORDS.md`.
