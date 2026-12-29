# Passwords

lumbak can show what is in the user's password manager: its names, and one secret at a time when it is asked for. It is a client of
its own, **not affiliated with Bitwarden** nor with any other. It only reads.

## Where each part is

| | |
|---|---|
| `crates/core/src/vault.rs` | What a vault is for the rest: entries, what is asked, how it is |
| `crates/core/src/vault/lock.rs` | When a vault locks by itself, and that a trial copy has none |
| `crates/core/src/vault/make.rs` | New passwords, phrases of words and usernames: how one is made (`Recipe`), and how strong that is |
| `crates/core/src/vault/find.rs` | Search: every name, user and address, folded, in one text that is wiped as it goes; which entry is which across a sync (`tag`); and what of an address may be opened |
| `crates/platform/src/clipboard.rs` | `copy_secret`: out of Windows' history and of other PCs, and cleared after 30 s |
| `crates/platform/src/hello.rs` | A vault opened with Windows Hello |
| `crates/platform/src/vault_file.rs` | The copy of a vault on this PC |
| `crates/core/src/vault/argon.rs` | Argon2id and its BLAKE2b, that Windows hasn't |
| `crates/core/src/vault/ciphers.rs` | What is asked of the system's cryptography, and the bytes that are wiped when let go of |
| `crates/core/src/vault/cbor.rs` | The least of CBOR and COSE |
| `crates/core/src/vault/bitwarden.rs` | The keys, from the master password to an item's |
| `crates/core/src/vault/item.rs` | An open vault, from what the server sent |
| `crates/core/src/vault/totp.rs` | Codes |
| `crates/platform/src/cng.rs` | What Windows has of cryptography, as `ciphers.rs` asks for it |
| `app/src/bar/quick/subview/vault.rs` | The page in the quick settings: its state, its keys, what each press does, and `Holds`, by which it is told of the vaults and asks for things |
| `app/src/bar/quick/subview/vault/page.rs` | How it is laid and painted |
| `app/src/bar/quick/subview/vault/making.rs` | The page that makes something new |
| `app/src/bar/quick/subview/vault/menu.rs` | The menu of an entry |
| `app/src/bar/quick/subview/vault/wide.rs` | The page seen bigger: its columns, and what is in the first |
| `app/src/fake_vault.rs` | `--fake-vault`: made-up managers |
| `crates/core/src/vault/door.rs` | All that is ever asked of a server, and what each answer means |
| `crates/platform/src/vaults.rs` | It carries that, and nothing else |
| `app/src/vaults.rs` | Who holds the vaults: how each is, what is asked of it, and locking. What takes a while is in `vaults/work.rs` |

## What is sent, and to where

Only to the server the user chose: `identity.bitwarden.com` and `api.bitwarden.com`, the same two with `.eu`, or `/identity` and `/api` of a server of their
own, which is a host and a port and nothing else. Always over HTTPS with the certificate checked; no redirect is followed. These are all the requests there are:

| When | Where | What goes |
|---|---|---|
| Signing in, first | `POST /accounts/prelogin/password` (404: `/accounts/prelogin`) | The email. It answers what the password has to go through |
| Signing in | `POST /connect/token` | The email, **a hash of the master password and never the password**, this PC's number, "lumbak" as its name |
| The second step | The same | The same, and the code |
| With an API key | The same | The key, this PC's number and "lumbak" |
| Before each sync | The same | What was given the last time to go on being signed in, or the API key |
| Each sync | `GET /accounts/revision-date` | What signs in. It answers when the vault last changed |
| Only if it changed | `GET /sync` | What signs in. It answers the vault, sealed |

- All of them say `User-Agent: lumbak` and also `cli`, with a version of Bitwarden's: the server answers only programs it knows, in versions that aren't old. They are
  at the top of `door.rs`. When they get too old nobody signs in (`Fail::Changed`), and what is on the PC goes on opening.
- **When**: as the user connects; as a vault opens or is used, if its copy is older than ten minutes; and when they ask for it. Never by itself at rest.
- None of these changes anything in the vault. Bitwarden's list of devices has one more, "lumbak". "Forget" doesn't take it out of there: that would be to write.
- The second steps that are only a code are here: an authenticator, a YubiKey, and a mail **when it is the account's only way**, for the server sends it by itself only then.
  With any other the account's own API key does in its place. It replaces the signing in, and not the master password.
- This PC's number is made at random once for each vault, and kept in its copy. It says nothing of the PC.

## What each thing ends in

| | |
|---|---|
| A wrong password with the vault on this PC | It is known here, and nothing is sent. Only if the session had ended is it tried with the server too: it may be a new one |
| The session ended | `sign_in`: the copy goes on opening, and the password signs in again |
| The password was changed elsewhere | The old one opens the copy until the new one signs in |
| The account's keys were changed | It locks with the next sync, and opens with the new password. Windows Hello has to be asked for again |
| The server wants the password to go through less than before | `Fail::Weaker`, with nothing of it sent. Only `Ask::Weaker` goes on |
| A sync that isn't understood | The copy there was stays |
| It locks while something is being asked | Nothing more is asked, nothing is written, and what comes is dropped |

## How the keys go

```
master password --PBKDF2 or Argon2id, with the salt--> master key --one more round--> login hash (all that is ever sent)
master key --HKDF "enc", "mac"--> stretched key --2.--> USER KEY
USER KEY --2. or 7.--> an item's own key --2. or 7.--> each of its fields
USER KEY --7.--> an item's own key --7.--> a key for one use --> the whole item, in CBOR
USER KEY --2. or 7.--> the private key --4. or 3.--> an organisation's key --> its items
```

| Written | Is | Opened by |
|---|---|---|
| `2.iv\|sealed\|mac` | AES-256-CBC with HMAC-SHA-256 over `iv` and `sealed` | A key of 64 bytes: the cipher's 32 and the MAC's 32 |
| `7.…` | A COSE_Encrypt0 with XAES-256-GCM. Its protected header says the algorithm, the key's id and what is inside | A COSE key |
| `4.…`, `3.…` | RSA-OAEP with SHA-1, with SHA-256 | The private key |
| All else | `0.` has no MAC; `5.` and `6.` are old; with no number it is post-quantum, not read yet | Nobody: `Fail::Changed` |

- **The key says what it opens**, never the string: one of the second format doesn't open what is written as of the first.
- A user key of the second format comes in a `2.` too, filled up past 64 bytes: that is how it is told from one of the first.
- A text of the second format is filled up as PKCS #7 does. An item that comes whole has `{version, content}` inside, sealed for that use and no other.
- A folder's name is sealed by the user key and a collection's by its organisation's. They are opened as the items' names are, 5,000 of each at the most and 50 for an item, and one that doesn't open isn't there. An
  organisation's name comes in clear.
- **While it is open**, names, users, addresses, what the fields are called and the names of the folders and collections are plain. Passwords, notes, codes and what is in any field stay as they came, and each is
  opened by itself. An organisation can lend a login that isn't to be seen: its password, code and hidden fields aren't there.
- What fails is a `Fail`, with nothing of what was read. `Wrong`: a MAC or a tag that isn't. `Changed`: a format, or KDF numbers, that aren't accepted. `Broken`: it isn't well written.
- It is written from what Bitwarden publishes (their [security paper](https://bitwarden.com/help/bitwarden-security-white-paper/), their
  [decision on COSE](https://contributing.bitwarden.com/architecture/adr/cose-for-cryptographic-encoding), the pages of
  [their SDK's interface](https://sdk-api-docs.bitwarden.com/bitwarden_crypto/)) and from the RFCs, with none of their code.
- **Not known**: how the kind of a whole item is written in its CBOR. The two likely ways are read; in any other, the item is one that can't be read. And no vault made by
  Bitwarden has been opened yet: the tests' are sealed by a writer of ours.

## The page

*It asks and is told through one trait*, `Holds` (`told`, `asks(id, Ask, click)`, `came`, `used`). An `Ask` is answered later, off the loop, and word of it left with `WM_VAULT`; what `told` gives is then all that
the page knows. Until something real takes that place it is `Nobody`: nothing is connected, and connecting says there is no connection.
- *A vault being connected has the id 0*, until it opens under one of its own. When its page is left half way it is told `Forget`.
- *An entry is open to the page* only as long as its vault says `held`. What the page keeps of it is which one it is, never what it says: names are painted from the vault, and a
  secret is opened to be painted or copied, and dropped there.
- *The tile* has a padlock (`Locked`): closed while each vault wants the master password or Hello, open with one that is open, and none with no vault. It is all that is known of the vaults with the
  page shut: neither how many there are nor what they are called.
- *Between the list and an entry* its circle and its name go from one shape to the other, on the same spring both ways, and the rest fades. Turned round half way they go on from where they are and as big
  as they are (`Piece::now`, `sized`): the ones on their way back are kept until they get there (`Desk::homing`), and go at once when a vault locks.
- *Seen bigger* it has two columns more, or one where the screen has no room for three: what can be looked at by itself (`find::shelves`, with how many each has), the list, and the page there is. The list and the page are laid by the same
  code as in the small view and as wide, each in a `Body` that goes from one place to another with what it has (`Desk::cols`, `lays`). It stays as high as it was and its arrow where it was, for the same
  press to make it small again. A shelf is known by a number that says nothing without this run's key, as an entry's; its name is painted from the vault, and all of it goes when the vault locks, for with none open there is only the small view.
- *Kept on the screen* (`vault/loose.rs`, and `app/pinned.rs` for the loop's side): the pin beside the arrow takes them off their bar, to a card that is dragged and stays while one works. It is the same view: what it knows, the `Desk`, moves
  from one bar to the other and is in only one of them, so nothing of it is left on the bar, and asked for again there it only shows where it is. All that keeps it safe goes with it. Its window is out of the captures from before
  it is seen until it has gone. It locks with the vaults, and then it stays and asks for the password there, as small as the panel that asks for it. **That it is there is no use of them**: only a press on something of it, a key or something typed puts the
  lock off, and neither the pointer over it, nor rolling or dragging it does. Esc goes back a page and then gives the keyboard back. What is remembered is a place on the screen
  (`vault_at`), and it doesn't come by itself when lumbak starts.
- *The menu of an entry* (the right button on its row or on its page, or the menu key) is the bar's own (`bar/menu.rs`), with only what that entry has. What it carries is which entry and which field,
  never what is in it; its words are wiped as it goes, and it goes when the vault locks. An entry that asks for the master password again has only its user copied before it, and the names of its own fields aren't told.
- *What is made* comes only from Windows' own generator, with the draws that would favour some characters thrown away; the test counts them. Each kind of character asked for is there, and as many digits and
  symbols as were asked for, in places that are chosen at random too. With nothing random from Windows there is nothing made. A phrase is of the EFF's long list, 7,776 words, which are front-coded in the
  program (33 KB).
- *How strong it is* is worked out from how it is made and not from how it looks: how many ways there are of making one, in bits, with what is known of it (that there is a symbol, that the words are of that
  list) taken off. Under 50 it is weak, under 70 fair, under 100 strong. A username isn't told as strong: it isn't a secret.
- *The choices are remembered* in `state.toml` (`vault_make`) once the page is left, as numbers and names of kinds. What was made is never written, and neither are the address or the domain that usernames are
  made of: they are forgotten as the page goes.
- *What is typed as a password* is in a `Field::secret`: dots, never given out, emptied as it is handed over and as the page goes. Pasting puts it in that line and no other.
- *What is copied* goes by `copy_secret` in a thread of its own, which clears it 30 s after though the panel is shut. Only a user, or a field of one's own that isn't hidden, goes by the common way.
- *A shown value* is the only one, and hides after 10 s.
- *Last used* is a list of numbers in memory, which say nothing without this run's key.
- *When a vault locks* its index, its rows and its pictures are dropped. A picture still fades out, half a second at the most, as everything else does.
- *Captures*: the bar's window, or that of the card kept on the screen, is `WDA_EXCLUDEFROMCAPTURE` while the page is open or its pill shows a code, and as before once that has faded.
- *The keyboard*: arrows choose, Enter copies the password, Ctrl+B the user, Ctrl+T the code; what asks for the master password again asks before.
- *The pill* offers the code of an entry whose password was just copied, for 60 s, behind calls, notifications and anything else that has it, and not in do not disturb. What the core
  knows of it is a number of 30 seconds, not the digits (`pill::Code`).
- *2,000 entries*: only the rows in sight and near are painted.

## The rules

1. Nothing is ever written to a server: the only requests are a fixed list (prelogin, token, sync, revision date). *Core: the list is an enum; there is no function
   that takes a free address.*
2. Secrets go only to the vault's own server, over HTTPS, with no redirects. *Core.*
3. On disk only what is encrypted. *The test connects a made-up vault and looks for its names and passwords in every byte of the data folder.*
4. No secret can be printed: its types have no `Debug` or `Display`. *It doesn't compile.*
5. Of what goes by a shared key, no MAC or a wrong one: nothing is decrypted. *Core: every byte of a message is changed in turn.*
6. Whatever a server or a file says has a ceiling: size, depth, items, KDF rounds and memory. *Core, with cut and changed bytes, as the mail's.*
7. KDF numbers below the floor (PBKDF2 5,000; Argon2 16 MiB, 2 rounds) are refused, so a false server can't ask for a cheap hash. For a known account, numbers that
   got worse, or another salt, are asked about. An account that is here can't be connected again: that would make another vault, with nothing to compare with. One connected for the
   first time, or after it was forgotten, has only the server's certificate to go by. *Core.*
8. Locking leaves no key, name or address in memory. *Core: the state after locking equals a new one.*
9. It locks on Windows' lock, on sleep and after its time. While Windows doesn't tell of its lock, nothing opens. *Core, with a made-up clock.*
10. What is copied goes with the three formats, and is cleared only if it is still ours. *Platform.*
11. Hello's key can't be opened without the signature. *Platform, with a made-up signer.*
12. The master password is never kept. A password shown hides by itself. *Core.*
13. Matching is by whole host. *Core: a table of lookalikes, all of which must fail.*
14. Nothing is typed without the four checks, and never Enter. *Core: every order of losing the focus.*
15. A page is never touched by UI Automation unless the user asked to type. *Platform, against a window of our own.*
16. No password, code or key is given to UI Automation, to the log, to the AI or to a capture. *Core and by eye.*
17. A trial copy (`--trial`, `--fake-…`) never opens a real vault nor reads its keys. *Core.*
18. Codes are shown only to accounts that Bitwarden gives them to. *Core.*

## On this PC

Each vault has a folder of its own, `%LOCALAPPDATA%\lumbak\vault\<number>`, with one file. In it, sealed whole for this Windows user (DPAPI): the server's last
answer as it came, the server, the email, the numbers of the KDF, what signs in to the server, and the vault's key sealed by Hello if the user wants that. The
master password is in none of it. It starts with a version, is written whole or not at all, and has a ceiling of 64 MB. One that doesn't open is set aside as
`vault.1.bad` and never written over. "Forget" removes it all.

DPAPI is for a stolen disk or a copied folder. Any program of the same user can undo it, and then sees what the server sends in clear (the email, how many items there
are, the organisations' names) and what signs in to the server. The names, passwords and notes are still encrypted by the account's keys.

## When it locks

When Windows locks, when the PC sleeps, when the session or lumbak ends, and after an hour without use (`vault_lock`: or 5 minutes, 15 minutes, 4 hours, or only when
Windows locks). There is no "never". What was being opened when Windows locked doesn't open. At rest there is no timer, and with a vault open there is one.

The keys go in the very call in which Windows tells of it (`vaults::hears`), before the PC sleeps, also those of a vault that was being opened.
Only a request that was already on its way keeps what it sends (the hash, the code, what signs in) until it is answered or its time is up: 20 seconds, or 120 for the vault.
And what is being worked out goes when it is done, which is a second or so: the master password while its hash is made, and the keys and the names of a vault while it is read. None of it opens anything by then.
What Windows itself keeps of the keys pressed and of what is painted isn't wiped by anybody, nor is the email.
The names go when lumbak's loop next turns, right after: whoever shows them may be in the middle of it. If the PC were asleep before that, they would be in memory until it wakes, and with hibernation in its file.
While a vault is open its keys are asked to stay out of the page file (`VirtualLock`). The names aren't.

## Windows Hello

Hello has a key for each vault that never leaves Windows. To seal the vault's key, Hello signs 32 random bytes, and what seals is made of that signature, which is
kept nowhere. To open it Windows has to sign them again, and for that it asks for the face, the finger or the PIN. If Hello's key is gone or is another (its PIN was
reset), nothing opens and the master password is asked for.

What it protects from:

- Whoever has the disk, a copy of the folder or a backup: without that PC's Hello, what is sealed is of no use.
- A program of the same user that reads all lumbak keeps while the vault is locked. It isn't a yes or no that can be skipped: there is nothing to open it with.

What it doesn't:

- **Whoever knows the PIN of the PC opens the vault.** So does whoever adds their finger or face to it later, for which the PIN is enough: Hello's key doesn't change
  with that, and lumbak isn't told.
- **Another program of the same user can ask Hello for the same key** and hope that the user accepts. So lumbak asks only right after a click on it: a prompt that
  comes by itself isn't ours, and is to be closed.
- On a PC without a TPM, Hello's key is kept by Windows in software, and is worth less.
- An open vault, as below.

## What this can't do

A program that runs as the same user can read what an open vault has in memory, as it can with any password manager on Windows. And
what is in the clipboard can be read by whatever asks for it, for as long as it is there.
