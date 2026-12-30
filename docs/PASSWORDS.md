# Passwords

lumbak can show what is in the user's password manager: its names, and one secret at a time when it is asked for. It can also change it, when they press Save: edit an entry, make another, put
them in folders, and in the bin and out of it. It is a client of its own, **not affiliated with Bitwarden** nor with any other.

## Where each part is

| | |
|---|---|
| `crates/core/src/vault.rs` | What a vault is for the rest: entries, what is asked, how it is |
| `crates/core/src/vault/lock.rs` | When a vault locks by itself, and that a trial copy has none |
| `crates/core/src/vault/make.rs` | New passwords, phrases of words and usernames: how one is made (`Recipe`), and how strong that is |
| `crates/core/src/vault/find.rs` | Search: every name, user, host, folder and name of a field, folded, in one text that is wiped as it goes; which entry is which across a sync (`tag`); and what of an address may be opened |
| `crates/platform/src/input/clipboard.rs` | `copy_secret`: out of Windows' history and of other PCs, and cleared after 30 s |
| `crates/platform/src/net/hello.rs` | A vault opened with Windows Hello |
| `crates/platform/src/net/vault_file.rs` | The copy of a vault on this PC |
| `crates/core/src/vault/argon.rs` | Argon2id and its BLAKE2b, that Windows hasn't |
| `crates/core/src/vault/ciphers.rs` | What is asked of the system's cryptography, and the bytes that are wiped when let go of |
| `crates/core/src/vault/cbor.rs` | The least of CBOR and COSE |
| `crates/core/src/vault/bitwarden.rs` | The keys, from the master password to an item's |
| `crates/core/src/vault/item.rs` | An open vault, from what the server sent |
| `crates/core/src/vault/draft.rs` | What the user is editing (`Draft`): what is wrong with it, and whether anything changed |
| `crates/core/src/vault/write.rs` | What can be changed (`Write`), the body that is sent for it, and what the answer makes of the copy |
| `crates/core/src/vault/totp.rs` | Codes |
| `crates/core/src/vault/company.rs` | Signing in through the user's company: the page's address, what comes back from it, and what a server says of an email |
| `crates/platform/src/net/cng.rs` | What Windows has of cryptography, as `ciphers.rs` asks for it |
| `app/src/bar/quick/subview/vault.rs` | The page in the quick settings: its state, its keys, what each press does, and `Holds`, by which it is told of the vaults and asks for things |
| `app/src/bar/quick/subview/vault/page.rs` | How it is laid and painted |
| `app/src/bar/quick/subview/vault/company.rs` | The pages of signing in: with the master password or through the company, while the browser has it, and the master password after it |
| `app/src/bar/quick/subview/vault/stays.rs` | At which step the page was when it closed, for as long as that is remembered |
| `app/src/bar/quick/subview/vault/making.rs` | The page that makes something new |
| `app/src/bar/quick/subview/vault/edit.rs` | An entry being written: its lines, where the keyboard goes, what stops it, saving it and leaving it |
| `app/src/bar/quick/subview/vault/fields.rs` | How that is laid and painted |
| `app/src/bar/quick/subview/vault/order.rs` | What is done with a whole entry, or with a folder: a new one, a favourite, another folder, the bin and "Undo" |
| `app/src/bar/quick/subview/vault/menu.rs` | The menu of an entry, and that of a line being written |
| `app/src/bar/quick/subview/vault/wide.rs` | The page seen bigger: its columns, and what is in the first |
| `app/src/trial/vault.rs` | `--fake-vault`: made-up managers. `trial/vault/changed.rs` is how they are once something is changed in them |
| `crates/core/src/vault/door.rs` | All that is ever asked of a server, and what each answer means |
| `crates/core/src/base/back.rs`, `crates/platform/src/net/back.rs` | What a browser brings back, and the port of this PC it comes to. The mailboxes' signing in has it too |
| `crates/platform/src/net/vaults.rs` | It carries that, opens the company's page, and nothing else |
| `app/src/feeds/vaults.rs` | Who holds the vaults: how each is, what is asked of it, and locking. What takes a while is in `vaults/work.rs` |

## What is sent, and to where

Only to the server the user chose: `identity.bitwarden.com` and `api.bitwarden.com`, the same two with `.eu`, or `/identity` and `/api` of a server of their
own, which is a host and a port and nothing else. Always over HTTPS with the certificate checked; no redirect is followed. These are all the requests there are:

| When | Where | What goes |
|---|---|---|
| Once the address is written | `POST /organizations/domain/sso/verified` | The email. It answers whether its people come in through their company, and which one |
| Back from the company's page | `POST /connect/token` | The code it gave, what proves that it was asked for from here, this PC's number and "lumbak"; and the code of the second step, if there is one |
| Signing in, first | `POST /accounts/prelogin/password` (404: `/accounts/prelogin`) | The email. It answers what the password has to go through |
| Signing in | `POST /connect/token` | The email, **a hash of the master password and never the password**, this PC's number, "lumbak" as its name |
| The second step | The same | The same, and the code |
| With an API key | The same | The key, this PC's number and "lumbak" |
| Before each sync | The same | What was given the last time to go on being signed in, or the API key |
| Each sync | `GET /accounts/revision-date` | What signs in. It answers when the vault last changed |
| Only if it changed; and after a change of ours whose answer didn't come | `GET /sync` | What signs in. It answers the vault, sealed |
| Before an edit, a favourite or a move | `GET /ciphers/{id}/details` | What signs in. It answers that item as it is now, sealed |
| Save, of a new item | `POST /ciphers` | The item, sealed |
| Save, of an edited one | `PUT /ciphers/{id}` | The whole item, sealed, and of which revision it is |
| A favourite; to a folder | `PUT /ciphers/{id}/partial` | The number of its folder, and whether it is a favourite. Both, for the server has them in one |
| To the trash; back from it | `PUT /ciphers/{id}/delete`, `/restore` | Nothing |
| A new folder; another name for it | `POST /folders`, `PUT /folders/{id}` | Its name, sealed |
| A folder away | `DELETE /folders/{id}` | Nothing. What was in it stays, in none |

- **One page is opened**, in the user's own browser: `/#/sso` of `vault.bitwarden.com`, of `vault.bitwarden.eu` or of their own server. In its address go the email, the organisation and what the way back is known by; no secret but that.
- All of them say `User-Agent: lumbak` and also `cli`, with a version of Bitwarden's: the server answers only programs it knows, in versions that aren't old. They are
  at the top of `door.rs`. When they get too old nobody signs in (`Fail::Changed`), and what is on the PC goes on opening.
- **When**: as the user connects; as a vault opens or is used, if its copy is older than ten minutes; and when they ask for it. Never by itself at rest.
- **Nothing deletes an item for good**, nor empties the trash: there is no such request. The verb is part of each one, for with another some of these do (`POST /ciphers/{id}/delete`, `DELETE /ciphers/{id}`). And in an address goes
  only a number as the server writes them (`vault::Id`): `DELETE /folders/all` would be all of them.
- Of what is sent of an item only this is in clear, as the server has it: its kind, its folder's number, whether it is a favourite and asks for the password again, how its addresses match, the kinds of its fields, and dates.
- Bitwarden's list of devices has one more, "lumbak". "Forget" doesn't take it out of there.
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
| The server says that a password isn't how that account comes in | `Fail::Company`: the page offers the company's way, with all that was written |
| On the company's page it was somebody else who signed in | `Fail::Other`. What it gave is dropped, and nothing is kept |
| The company said no; nobody came back in ten minutes; no port was free | `Fail::Denied`, `Late`, `Ports` |
| The account has no master password | `Fail::Devices` if it opens on the devices the company trusts, `Connector` if the company keeps its key, else `NoPassword`. None of them opens here |
| It locks while something is being asked | Nothing more is asked, nothing is written, and what comes is dropped. A change that was already on its way may get there: the next sync says |

## Through the user's company

A server can leave it to a company to say who its people are ("SSO": Microsoft's page, or another). **That lets lumbak in and opens nothing**: the vault opens with the master password, as any other.

1. The address is written, and its server is asked whether it comes in so. If it says yes the browser opens by itself. If it says no, doesn't know or doesn't tell, both ways are on the page and the user chooses: a company that hasn't verified its domain isn't told, and Vaultwarden
   answers the same to everybody. A name for the company is never asked for here: when it isn't known, the web page finds it by the email or asks for it.
2. The browser has the server's own web page, which goes to the company's and comes back to `http://localhost` with a code. The code, with what proves who asked for it, is changed for a session.
3. The second step, or the code that is mailed for a new device, if the server wants one: on the same pages as with a password.
4. The master password. It is tried against the account's key and **isn't sent, nor is its hash**.

- *The page's address is made here* (`Trip::page`), of the server that was looked at. One that a server sent is never opened.
- *The way back* is a port from 8065 to 8070, for the servers know only those, on 127.0.0.1 and on ::1. It is there only while the user is at the page: ten minutes at most, and it goes with a cancel, a lock or a sleep. One line at a time, 32 KB and 2 s each; one answer, and only with the
  `state` of that time, which is compared whole; whatever else comes gets a 404 and the wait goes on. Another program of this PC that got the code could do nothing with it without the verifier (PKCE, S256).
- *Who came back* has to be the address that was written: by what the session says of itself, before the vault is asked for, and by what the vault says, before it is opened.
- *The numbers of the KDF* come with the vault, for nothing asks for them before; they have the same floor, and are compared with those of the copy before the master password is used (rule 7).
- *When the session ends* it is through the company again, and an open vault goes on being open meanwhile. That one doesn't ask for the master password after it: the keys it has are the same.
- **Not known until a real server is tried**: how the first answer is written, and the words of each no. What isn't understood is as if it wasn't told: the user chooses, or it ends in a `Fail`. The second step by mail isn't offered this way: nothing says that the server sends it by itself, so
  it is the account's API key, as with the other steps that aren't here.
- It is written from the behaviour of the servers' API and from their [help](https://bitwarden.com/help/about-sso/), with none of their code.

## What is changed

`Ask::Write` has one `Write`: `Save` (a `Draft`), `Favourite`, `Move`, `Trash`, `Restore`, `NewFolder`, `NameFolder` or `DropFolder`. How it goes is `Told::wrote`: `Saving`, `Saved` with the number of the item or the folder, or `Not` with a `Fail`. The vault stays
open meanwhile, and one goes at a time.

**The danger is losing what the user has.** The server takes an item whole and throws away what isn't in it. So:

- *An edit starts from the item as the server has just given it.* Only what the user changed is sealed anew, with a new IV, by the key that the item had. All the rest goes back letter by letter, also what isn't known here: the passkeys, the linked fields, the old
  passwords, the date it was archived, whatever comes in other versions. (`write::Sent::item`.)
- *Some of what the server says isn't sent back*, for it isn't the item's or it does harm: numbers, dates and permissions of its own; `data`, that is the whole item once more and **wins over the edited one**; the first address told twice (`login.uri`), that would be there twice; and the attachments, that
  are left as they are when nothing is said of them.
- *It is looked at before it goes*: each thing sealed is opened again and compared, and the whole body is read as an item is and has to say what the user wrote.
- *A changed password* goes to the item's old ones with the date, and so does a hidden field with a name that is changed or taken away (`name: value`). Five are kept, as in Bitwarden's own.
- *An address* goes with its SHA-256, sealed: without it Bitwarden's own programs leave out the address of an item that has its own key.
- *Changed elsewhere*: the item just read is compared with the one the draft was made of, all of it. If it is another, nothing is sent (`Fail::Conflict`) and the new one is in `held`; unless it says already what the user wants. The server compares its revision too (`lastKnownRevisionDate`), but
  lets one that differs by less than a second go: what decides is what the item says when it is read again, right before, and not its date.
- *What the server answers is what is kept*, in memory and in the copy. The next sync brings all of it, whatever the revision says.
- *An answer that doesn't come*, is cut or isn't understood: nothing is sent again. The vault is brought whole, and what is there says how it went: `Saved`, or `Fail::Offline` if it isn't there. If it can't be brought either, it is `Fail::Unsure`; and the next new item or folder
  looks first whether that one got there.
- *With no connection nothing waits*: it fails, and what was typed is with whoever asked.
- *What asks for the master password again* wants it (`Ask::Check`) before it is saved or thrown away: `Fail::Again`. One time does for one.

**What can't be edited** (`Entry::fixed`; it can still be a favourite, go to a folder or to the trash): what is in the trash; an SSH key, a kind that isn't known, or an item that doesn't open; what is sealed in the second format, or in an account of it (how Bitwarden writes it is only
known from its documents); an organisation's that doesn't say the user may edit it, or that hides something from them; and one that is **odd** (`write::odd`): it isn't as the description says, it has something twice, it comes only in part, or its `data` has something that isn't in the rest. Items are made only
as the user's own, not in an organisation. An account without codes has no line for them, and the key that an item had for them stays.

Where each fact of this comes from. **No code of Bitwarden's was copied or translated**: they are the names and the behaviour of the API, written down from

- the request, the response and the rules of the server ([CipherRequestModel](https://github.com/bitwarden/server/blob/main/src/Api/Vault/Models/Request/CipherRequestModel.cs),
  [CipherResponseModel](https://github.com/bitwarden/server/blob/main/src/Api/Vault/Models/Response/CipherResponseModel.cs),
  [CiphersController](https://github.com/bitwarden/server/blob/main/src/Api/Vault/Controllers/CiphersController.cs), [FoldersController](https://github.com/bitwarden/server/blob/main/src/Api/Vault/Controllers/FoldersController.cs),
  [CipherService](https://github.com/bitwarden/server/blob/main/src/Core/Vault/Services/Implementations/CipherService.cs)): the names, the ceilings, the addresses, that `data` wins, and the second of difference that a revision may have;
- the [clients](https://github.com/bitwarden/clients/blob/main/libs/common/src/vault/services/cipher.service.ts): what goes to the old passwords; and the [SDK](https://github.com/bitwarden/sdk-internal): the hash of an address;
- [Rubywarden's API.md](https://github.com/jcs/rubywarden/blob/master/API.md): the bodies, and the sealed text that the tests compare with; and the [help](https://bitwarden.com/help/managing-items/): 30 days in the trash.

**Not known until a real account is tried**: that all the servers in use answer so. What isn't so ends in a no, or in an item that can't be edited, and not in one written wrong.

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
  opened by itself. After a sync or a save, an item that came just as it was isn't opened again (`Opened::after`). Only an item being edited has all of it open (`Draft`), twice, as it is and as it was, and both are wiped when it is let go of. An organisation can lend a login that isn't to be seen: its password, code and hidden fields aren't there.
- What fails is a `Fail`, with nothing of what was read. `Wrong`: a MAC or a tag that isn't. `Changed`: a format, or KDF numbers, that aren't accepted. `Broken`: it isn't well written.
- It is written from what Bitwarden publishes (their [security paper](https://bitwarden.com/help/bitwarden-security-white-paper/), their
  [decision on COSE](https://contributing.bitwarden.com/architecture/adr/cose-for-cryptographic-encoding), the pages of
  [their SDK's interface](https://sdk-api-docs.bitwarden.com/bitwarden_crypto/)) and from the RFCs, with none of their code.
- **Not known**: how the kind of a whole item is written in its CBOR. The two likely ways are read; in any other, the item is one that can't be read. And no vault made by
  Bitwarden has been opened yet: the tests' are sealed by a writer of ours.

## The page

*It asks and is told through one trait*, `Holds` (`told`, `asks(id, Ask, click)`, `came`, `used`). An `Ask` is answered later, off the loop, and word of it left with `WM_VAULT`; what `told` gives is then all that
the page knows. Until something real takes that place it is `Nobody`: nothing is connected, and connecting says there is no connection.
- *A vault being connected has the id 0*, until it opens under one of its own. When the user goes back from it, or cancels, it is told `Forget`.
- *Signing in takes the user somewhere else*, to the browser or to their phone, and the panel closes. Opened again within ten minutes it is at the same step (`stays.rs`), with the server and the address as they were written, in memory only. The master password, a code
  and an API key are not: they are written again (rule 12). A lock or a sleep takes all of it away. The browser may come back with the panel shut: the page has gone on when it opens.
- *While the browser has it* what turns is the compositor's: nothing is painted and there is no timer but the one of the ten minutes.
- *An entry is open to the page* only as long as its vault says `held`. What the page keeps of it is which one it is, never what it says: names are painted from the vault, and a
  secret is opened to be painted or copied, and dropped there.
- *The tile* has a padlock (`Locked`): closed while each vault wants the master password or Hello, open with one that is open, and none with no vault. While one being signed in to waits for the user it has a clock instead, "Half done". It is all that is known of the vaults with the
  page shut: neither how many there are nor what they are called.
- *Between the list and an entry* its circle and its name go from one shape to the other, on the same spring both ways, and the rest fades. Turned round half way they go on from where they are and as big
  as they are (`Piece::now`, `sized`): the ones on their way back are kept until they get there (`Desk::homing`), and go at once when a vault locks.
- *Seen bigger* it has two columns more, or one where the screen has no room for three: what can be looked at by itself (`find::shelves`, with how many each has), the list, and the page there is. The list and the page are laid by the same
  code as in the small view and as wide, each in a `Body` that goes from one place to another with what it has (`Desk::cols`, `lays`). It stays as high as it was and its arrow where it was, for the same
  press to make it small again. A shelf is known by a number that says nothing without this run's key, as an entry's; its name is painted from the vault, and all of it goes when the vault locks, for with none open there is only the small view.
- *Kept on the screen* (`vault/loose.rs`, and `app/src/acts/pinned.rs` for the loop's side): the pin beside the arrow takes them off their bar, to a card that is dragged and stays while one works. It is the same view: what it knows, the `Desk`, moves
  from one bar to the other and is in only one of them, so nothing of it is left on the bar, and asked for again there it only shows where it is. All that keeps it safe goes with it. Its window is out of the captures from before
  it is seen until it has gone. It locks with the vaults, and then it stays and asks for the password there, as small as the panel that asks for it. **That it is there is no use of them**: only a press on something of it, a key or something typed puts the
  lock off, and neither the pointer over it, nor rolling or dragging it does. Esc goes back a page and then gives the keyboard back. What is remembered is a place on the screen
  (`vault_at`), and it doesn't come by itself when lumbak starts.
- *An entry is edited where it is seen*: the pencil on its page, its menu, E there or Ctrl+E. Each thing it says goes to its line from where it was, and back. What is written is a `Draft` in the page's `Edit`; the lines are `Field`s of the
  exact text, wiped as those of a password are, and what is hidden stays in dots until its eye is pressed. A new one has the same form, with what was searched as its name and a password already made beside its line, for who wants it.
- *Nothing is sent until Save* (or Ctrl+S, or Ctrl+Enter). What doesn't let it be saved is said under its own line, and nothing is asked of anybody. While it is being saved nothing can be written and it isn't left. If it fails, all that was
  written stays and it is said at the foot; the user tries again, nobody does it for them. *Changed elsewhere too* (`Draft::onto`): what they wrote is put over what there is now, what only somebody else changed comes in, and under each thing that both changed is what
  Bitwarden has, with a button to have that one. Only another press on Save sends it. *Taken away elsewhere*, it can be saved as a new one.
- *Leaving with something written* is asked once, at the foot, with "Keep writing" lit; Esc is that too. With the panel shut it stays for when it is opened again, as long as its vault is open.
- *A lock throws away what was being written*, with the rest. A minute before it locks for its time it is said at the foot, if something is written: any key puts it off. While the user signs in again (`Fail::SignIn`) it stays, for the vault is open.
- *What asks for the master password again* asks for it to be opened to edit, and once more to be saved if the first was spent.
- *What isn't edited here* is told where it would be: passkeys and files stay with the item as they are; an SSH key, one lent by an organisation, one of the second format and one that isn't understood have no pencil, and say why. How an address is compared isn't shown, and stays as it was.
- *One press, one thing*: a favourite, another folder, to the bin and back, a new folder and another name for one. "Undo" is at the foot for some seconds after the bin, and asks for it back. Nothing is deleted for good here, nor the bin emptied: the page of what is in it says where that is done. A folder isn't
  deleted here either (the engine could: `DropFolder`).
- *The menu of a line* has cut, copy, paste and select all; of a master password or a key of the account only paste, and select all. What is copied of a hidden one goes as a password does.
- *The menu of an entry* (the right button on its row or on its page, or the menu key) is the bar's own (`bar/apps/menu.rs`), with only what that entry has. What it carries is which entry and which field,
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
- *The keyboard*: arrows choose, Enter copies the password, Ctrl+B the user, Ctrl+T the code; what asks for the master password again asks before. Ctrl+N makes a new one. While one is written Tab goes through all there is, Space presses what isn't a line, Ctrl+S saves and Esc leaves.
- *The pill* offers the code of an entry whose password was just copied, for 60 s, behind calls, notifications and anything else that has it, and not in do not disturb. What the core
  knows of it is a number of 30 seconds, not the digits (`pill::Code`).
- *2,000 entries*: only the rows in sight and near are painted.
- *What a search finds* is what has all its words, in any order, in its name, its user, the host of its addresses, its folder or the names of its fields; never in a password, a note or what a field says, nor in the path of an address. First those whose name starts with it; then, word by
  word, what begins a word before what is inside one, and the name before the rest; and among equals those last used and the favourites. Capitals and accents don't count. If nothing has them, a word of 5 letters or more may have one wrong, too many, missing or out of its place. What is in the trash is only
  found there (`Only::Trash`). 5,000 entries take from 0.1 to 1.6 ms in a release build.

## The rules

1. A server is written to only by the user's own press on Save, or on what says it does that, one item or folder each time; never by itself, never in bulk. All the requests are a fixed list. *Core: the list is an enum, with
   the verb and the path of each written out in a test; there is no function that takes a free address.*
2. Secrets go only to the vault's own server, over HTTPS, with no redirects. *Core.*
3. On disk only what is encrypted. *The test connects a made-up vault and looks for its names and passwords in every byte of the data folder.*
4. No secret can be printed: its types have no `Debug` or `Display`. *It doesn't compile.*
5. Of what goes by a shared key, no MAC or a wrong one: nothing is decrypted. *Core: every byte of a message is changed in turn.*
6. Whatever a server or a file says has a ceiling: size, depth, items, KDF rounds and memory. *Core, with cut and changed bytes, as the mail's.*
7. KDF numbers below the floor (PBKDF2 5,000; Argon2 16 MiB, 2 rounds) are refused, so a false server can't ask for a cheap hash. For a known account, numbers that
   got worse, or another salt, are asked about. An account that is here can't be connected again: that would make another vault, with nothing to compare with. One connected for the
   first time, or after it was forgotten, has only the server's certificate to go by. *Core.*
8. Locking leaves no key, name or address in memory, nor what was being saved. *Core: the state after locking equals a new one.*
9. It locks on Windows' lock, on sleep and after its time. While Windows doesn't tell of its lock, nothing opens. *Core, with a made-up clock.*
10. What is copied goes with the three formats, and is cleared only if it is still ours. *Platform.*
11. Hello's key can't be opened without the signature. *Platform, with a made-up signer.*
12. The master password is never kept, nor is it there when a panel that was closed is opened again. A password shown hides by itself. *Core.*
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
Only a request that was already on its way keeps what it sends (the hash, the code, what signs in, an item sealed) until it is answered or its time is up: 20 seconds, 30 for an item, or 120 for the vault.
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
