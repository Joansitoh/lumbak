# Passwords

lumbak can show what is in the user's password manager: its names, and one secret at a time when it is asked for. It is a client of
its own, **not affiliated with Bitwarden** nor with any other. It only reads.

## Where each part is

| | |
|---|---|
| `crates/core/src/vault.rs` | What a vault is for the rest: entries, what is asked, how it is |
| `crates/core/src/vault/lock.rs` | When a vault locks by itself, and that a trial copy has none |
| `crates/core/src/vault/make.rs` | New passwords |
| `crates/platform/src/clipboard.rs` | `copy_secret`: out of Windows' history and of other PCs, and cleared after 30 s |
| `crates/platform/src/cng.rs` | What Windows has of cryptography |
| `crates/platform/src/hello.rs` | A vault opened with Windows Hello |
| `crates/platform/src/vault_file.rs` | The copy of a vault on this PC |

## The rules

1. Nothing is ever written to a server: the only requests are a fixed list (prelogin, token, sync, revision date). *Core: the list is an enum; there is no function
   that takes a free address.*
2. Secrets go only to the vault's own server, over HTTPS, with no redirects. *Core.*
3. On disk only what is encrypted. *The test connects a made-up vault and looks for its names and passwords in every byte of the data folder.*
4. No secret can be printed: its types have no `Debug` or `Display`. *It doesn't compile.*
5. Of what goes by a shared key, no MAC or a wrong one: nothing is decrypted. *Core: every byte of a message is changed in turn.*
6. Whatever a server or a file says has a ceiling: size, depth, items, KDF rounds and memory. *Core, with cut and changed bytes, as the mail's.*
7. KDF numbers below the floor (PBKDF2 5,000; Argon2 16 MiB, 2 rounds) are refused, so a false server can't ask for a cheap hash. For a known account, numbers that
   got worse are asked about. *Core.*
8. Locking leaves no key, name or address in memory. *Core: the state after locking equals a new one.*
9. It locks on Windows' lock, on sleep and after its time. *Core, with a made-up clock.*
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

When Windows locks, when the PC sleeps, when the session or lumbak ends, and after an hour without use (or 5 minutes, 15 minutes, 4 hours, or only when Windows
locks). There is no "never". What was being opened when Windows locked doesn't open. At rest there is no timer, and with a vault open there is one.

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
