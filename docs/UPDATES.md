# Updates

The program asks for a newer version of itself, checks it, and changes places with it. Only the installed copy does
(`placed`): at each start, and every six hours after the last answer.

**Where it asks: GitHub's list of the releases of its repository**, as the old lumbak did (`BASE` and `FROM`, at the top
of `app/src/program/update.rs`). It takes the newest release its channel may have that has a file whose address is under that
repository's downloads and ends in `-setup.exe`, with the SHA-256 GitHub tells of it. A draft is none; a pre-release is
only for Nightly. The file has to have that hash and to say that version itself (`lumbak-version:1.2.3;`). There is no
signature: GitHub over https is who is believed, and whoever can publish a release there can update everyone.

**With a key** (`KEY`, the public half) it asks for signed feeds of ours instead, at `<BASE>/<channel>.toml`: the rest
of this page from "The feed" on. Nothing is set up for that.

## Versions

`1.2.3` is a release and `1.2.3-nightly.45` the 45th build on the way to it, so it comes before it (as in v1; the number
only has to go up: the count of commits does). A build takes its version from `LUMBAK_VERSION`; without it, it is
`Cargo.toml`'s. The exe carries it as `lumbak-version:1.2.3;`, which who verifies it looks for.

- Never to the same version nor to one before, whatever the channel. Who goes from Nightly back to Stable stays where
  they are until a release passes them.
- Stable never takes a nightly, not even from its own feed. Nightly's feed may offer a release.

## The feed

`<BASE>/stable.toml` and `<BASE>/nightly.toml`, each with the newest version of its channel:

```toml
version = "1.2.3"
url = "https://…/lumbak.exe"
sha256 = "64 hexadecimal digits: the file's SHA-256"
signature = "128 hexadecimal digits: ECDSA P-256 over that hash, r and s one after the other"
```

Publish the exe first and the feed last. All over https. 16 KB at most for the feed and 32 MB for the exe.

## The keys: once

In PowerShell 7. The private half goes to a file with a password, **outside the repo**, with a copy somewhere safe: whoever
has it can put a program on every PC that has lumbak, and without it no more updates can be signed.

```powershell
$file = "$HOME\lumbak-release.pem"          # not in the repo
$k = [Security.Cryptography.ECDsa]::Create([Security.Cryptography.ECCurve+NamedCurves]::nistP256)
$how = [Security.Cryptography.PbeParameters]::new('Aes256Cbc', 'SHA256', 600000)
$k.ExportEncryptedPkcs8PrivateKeyPem((Read-Host 'Password' -MaskInput), $how) | Set-Content $file
$q = $k.ExportParameters($false).Q
[Convert]::ToHexString($q.X + $q.Y).ToLower()   # this is KEY, in app/src/program/update.rs
```

## A release: each time

```powershell
$version = '1.2.3'; $url = 'https://…/lumbak.exe'; $feed = 'stable.toml'
$env:LUMBAK_VERSION = $version; cargo build --release -p lumbak; Remove-Item Env:LUMBAK_VERSION
$exe = 'target\release\lumbak.exe'
if (-not (Select-String -Path $exe -SimpleMatch "lumbak-version:$version;" -Quiet)) { throw 'the exe is not that version' }
$k = [Security.Cryptography.ECDsa]::Create()
$k.ImportFromEncryptedPem((Get-Content "$HOME\lumbak-release.pem" -Raw), (Read-Host 'Password' -MaskInput))
$sha = (Get-FileHash $exe -Algorithm SHA256).Hash
$signature = [Convert]::ToHexString($k.SignHash([Convert]::FromHexString($sha)))
"version = `"$version`"", "url = `"$url`"", "sha256 = `"$sha`"", "signature = `"$signature`"" | Set-Content $feed
```

To try one before it is published: put the feed, the exe (by the last part of its address) and `key.txt` (the public
key) in a folder, and `lumbak --fake-update <folder>` goes all the way with them but the swap, which it only says. It
touches no network, writes nothing and ends with 0 if it would have been put in place. It has to be newer than the copy that
reads it.

## What the program does

1. **Asks** when the clock changes its minute, never in the first ten seconds (`due`, in `core::update`): the first time since it
   started, unless it asked less than ten minutes ago, since GitHub answers 60 an hour to each address and restarts may come in a
   row; and then six hours after the last answer (`update_asked` in `state.toml`), and no sooner than fifteen minutes after
   it last asked, answered or not (`update_sought`). The clock is the user's, so a PC that wakes asks within the
   minute if it is due. Also when the button is pressed or another channel is chosen. On a thread that ends with it. If there is a
   newer one it is fetched at once, and how much of it has come is told at most ten times a second.
2. **Trusts** a file only if its hash is the feed's, the signature of that hash is good for `KEY`, and it carries the feed's
   version: without that last one an old release, truly signed, could be passed off as a new one. Only then is it written, to
   `lumbak.exe.new`, with its feed beside the settings (`update.toml`).
   It is run once then, with `--ready`, which ends at once: the antivirus looks at it while there is still a bar.
3. **Waits for the user**: it is never put in place by itself. Once for each version, and with nothing open nor full screen, the main
   pill says that there is one, with Update and Later (a dialog of Windows', where there is no such pill). For as long as it waits (`waits`):
   its card in the settings is of the accent, with its button and what is new in it (the release's page); there is a dot beside
   System in the settings and on the gear of the quick settings, and a row at the top of these; and in the menu of the bar, in every look,
   the first line updates. The card's button is the one that looked, in the same place, so a press in the half second after it
   turns (`TURNS`) is no yes. A look that fails doesn't take away one that waits.
4. **Changes places**: it starts itself again as `--update-swap` and ends as it does when it is quit, giving Windows' taskbar
   back. That process waits for it, checks the file all over again, writes the version down (`update_tried`), renames `lumbak.exe` to
   `.old` and `.new` to `lumbak.exe`, starts it with `--take` and watches it for 30 seconds.
5. **Goes back** if the new one ends in the first five seconds, or with an error in the thirty: the old file takes its name
   again and is started, and that version is not tried again but by hand. One that has run a minute throws `.old` away.

Only the copy in place does any of it (`placed` in `app/src/run/args.rs`): not a trial, nor one with `--data`, nor a debug build.

`--fake-new-version` plays all there is to say, made up, with the settings and the panel open: no network, and nothing is written or
replaced.
