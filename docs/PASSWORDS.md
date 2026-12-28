# Passwords

lumbak can show what is in the user's password manager: its names, and one secret at a time when it is asked for. It is a client of
its own, **not affiliated with Bitwarden** nor with any other. It only reads.

## Where each part is

| | |
|---|---|
| `crates/core/src/vault.rs` | What a vault is for the rest: entries, what is asked, how it is |
| `crates/core/src/vault/make.rs` | New passwords |
| `crates/platform/src/clipboard.rs` | `copy_secret`: out of Windows' history and of other PCs, and cleared after 30 s |
| `crates/platform/src/cng.rs` | What Windows has of cryptography |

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

## What this can't do

A program that runs as the same user can read what an open vault has in memory, as it can with any password manager on Windows. And
what is in the clipboard can be read by whatever asks for it, for as long as it is there.
