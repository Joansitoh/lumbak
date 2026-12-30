//! A vault opened with Windows Hello.
//!
//! Hello has a key for each vault, that never leaves Windows (nor the TPM, where there is one) and signs only once the user has shown their
//! face, finger or PIN. To seal the vault's own key, 32 random bytes are signed, and what seals is made **of that signature**. The random bytes are kept
//! beside what they sealed; the signature isn't. To open it they are signed again: without Windows asking there is nothing to open it with.
//! It is never enough for Windows to say "yes, it is them" (`UserConsentVerifier`): that is an answer, and a program can be made to skip an answer.
//!
//! It rests on the same bytes giving the same signature each time, as RSA's (PKCS #1 v1.5), which is what these keys are, do. Were it ever another, the vault
//! would ask for its master password, no less.
//!
//! What this protects from, and what not, is in `docs/PASSWORDS.md`.
use crate::{cng, status};
use lumbak_core::vault::ciphers::Raw;
use lumbak_core::vault::lock::Real;
use lumbak_core::vault::wipe;
use std::ffi::c_void;
use std::thread::sleep;
use std::time::{Duration, Instant};
use windows::Security::Credentials::{KeyCredential, KeyCredentialCreationOption, KeyCredentialManager, KeyCredentialStatus};
use windows::Storage::Streams::{Buffer, IBuffer};
use windows::Win32::System::WinRT::IBufferByteAccess;
use windows::Win32::UI::WindowsAndMessaging::{FindWindowW, GetForegroundWindow, SetForegroundWindow};
use windows::core::{HRESULT, HSTRING, IUnknown, IUnknown_Vtbl, Interface, PCWSTR, Result as Said, factory, interface, w};

/// Why it didn't open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// The user closed it, or would rather type.
    Closed,
    /// Hello's key isn't there any more, or isn't the one that sealed this (its PIN was reset, say). It won't open ever again: forget what was
    /// sealed and ask for the master password.
    Gone,
    /// Windows can't now.
    Unable,
}

/// The user has just clicked on what asks for Hello, in that window. Whoever handles the click makes one there and hands it over; it serves
/// once, and only at once. (Any program can ask for the prompt of our key and hope that the user accepts it. If ours never comes by itself,
/// one that does is to be mistrusted.)
pub struct Click {
    window: isize,
    at: Instant,
}

impl Click {
    /// How long a worker may take to get to it.
    const FRESH: Duration = Duration::from_secs(3);

    pub fn now(window: isize) -> Click {
        Click { window, at: Instant::now() }
    }

    fn window(self, now: Instant) -> Result<isize, Refused> {
        if now.saturating_duration_since(self.at) < Self::FRESH { Ok(self.window) } else { Err(Refused::Unable) }
    }
}

// ---- What the rest calls

/// Whether this PC has Hello, and it is set up. It asks the user nothing. Blocks: on a worker thread.
pub fn able(_: &Real) -> bool {
    status::com();
    KeyCredentialManager::IsSupportedAsync().and_then(|asked| asked.join()).unwrap_or(false)
}

/// A new key of Hello's for that vault, in place of the one it had, and the vault's own `key` sealed with it: what is given is to be kept with the
/// vault's copy, and says nothing by itself. The vault has to have been opened with its master password. (`key` gives it, and is asked again once Windows has
/// answered: nobody has it meanwhile, and if the vault was locked there is none.)
///
/// **Only right after a click of the user's**: Windows asks for them, and may do it twice (to make it, and to use it). Blocks until they
/// answer: on a worker thread, never the loop's.
pub fn start(_: &Real, vault: u32, key: &dyn Fn() -> Option<Raw>, click: Click) -> Result<Vec<u8>, Refused> {
    let window = click.window(Instant::now())?;
    let hello = made(&name(vault), window)?;
    seal(vault, key, |asked| signed(&hello, asked, window))
}

/// The vault's own key, out of what [`start`] gave.
///
/// **Only right after a click of the user's**: Windows asks for them. Blocks until they answer: on a worker thread, never the loop's. By then
/// Windows may have been locked: ask `vault::lock::Lock::opened` before anything is opened with it.
pub fn open(_: &Real, vault: u32, sealed: &[u8], click: Click) -> Result<Raw, Refused> {
    let window = click.window(Instant::now())?;
    unseal(vault, sealed, |asked| {
        status::com();
        let found = KeyCredentialManager::OpenAsync(&name(vault)).and_then(|asked| asked.join()).map_err(|_| Refused::Unable)?;
        went(found.Status())?;
        signed(&found.Credential().map_err(|_| Refused::Unable)?, asked, window)
    })
}

/// Hello's key for that vault is no more; also if there was none. It asks nothing. Blocks: on a worker thread. False: it may still be there.
/// (By itself it opens nothing.)
pub fn forget(_: &Real, vault: u32) -> bool {
    status::com();
    let name = name(vault);
    let left = |found: Said<KeyCredentialStatus>| found.is_ok_and(|status| status == KeyCredentialStatus::NotFound);
    KeyCredentialManager::DeleteAsync(&name).and_then(|asked| asked.join()).is_ok()
        || left(KeyCredentialManager::OpenAsync(&name).and_then(|asked| asked.join()).and_then(|found| found.Status()))
}

/// The mail's own, which is no vault (`crate::mail::lock`): no vault has this number.
pub(crate) const MAIL: u32 = u32::MAX;

/// Something sealed with a key that Hello gave back, and that is of no use under another name. (What seals is another each time.)
pub(crate) fn shut(key: &Raw, name: &str, what: &[u8]) -> Option<Vec<u8>> {
    let mut asked = [0; ASKED];
    if !cng::random(&mut asked) {
        return None;
    }
    Some([&asked[..], &ours::seal(&made_of(key, &asked)?, name.as_bytes(), what)?].concat())
}

pub(crate) fn unshut(key: &Raw, name: &str, sealed: &[u8]) -> Option<Raw> {
    let (asked, sealed) = sealed.split_at_checked(ASKED)?;
    ours::open(&made_of(key, asked)?, name.as_bytes(), sealed)
}

fn name(vault: u32) -> HSTRING {
    HSTRING::from(format!("lumbak:vault:{vault}"))
}

// ---- What is sealed: the 32 bytes that were signed, the key sealed, and its tag

const ASKED: usize = 32;
const TAG: usize = 16;
/// A vault's key has 64 bytes, or some more in its newer form.
const LONGEST: usize = 1024;
/// A signature shorter than any of the kinds there are isn't one, and what is made of it could be guessed.
const SHORTEST: usize = 64;

/// `sign`: Hello's, or a made-up one in the tests.
fn seal(vault: u32, key: &dyn Fn() -> Option<Raw>, sign: impl FnOnce(&[u8]) -> Result<Raw, Refused>) -> Result<Vec<u8>, Refused> {
    let mut asked = [0; ASKED];
    let fits = |key: &Raw| !key.is_empty() && key.len() <= LONGEST;
    // (Looked at first, so that the user isn't asked for nothing.)
    if !key().is_some_and(|key| fits(&key)) || !cng::random(&mut asked) {
        return Err(Refused::Unable);
    }
    let by = made_of(&sign(&asked)?, &asked).ok_or(Refused::Unable)?;
    let sealed = ours::seal(&by, &vault.to_le_bytes(), &key().filter(fits).ok_or(Refused::Unable)?).ok_or(Refused::Unable)?;
    Ok([&asked[..], &sealed].concat())
}

fn unseal(vault: u32, sealed: &[u8], sign: impl FnOnce(&[u8]) -> Result<Raw, Refused>) -> Result<Raw, Refused> {
    // (Looked at first, so that the user isn't asked for nothing.)
    if sealed.len() <= ASKED + TAG || sealed.len() > ASKED + TAG + LONGEST {
        return Err(Refused::Gone);
    }
    let (asked, sealed) = sealed.split_at(ASKED);
    let by = made_of(&sign(asked)?, asked).ok_or(Refused::Unable)?;
    ours::open(&by, &vault.to_le_bytes(), sealed).ok_or(Refused::Gone)
}

/// The key that seals, out of a signature.
fn made_of(signature: &Raw, asked: &[u8]) -> Option<Raw> {
    if signature.len() < SHORTEST { None } else { cng::expand(&cng::extract(asked, signature)?, b"lumbak vault hello 1", 32) }
}

/// AES-256-GCM both ways. (`cng` only opens: nothing else here seals.)
mod ours {
    use super::{Raw, TAG};
    use windows::Win32::Security::Cryptography::{
        BCRYPT_AES_GCM_ALG_HANDLE, BCRYPT_AUTHENTICATED_CIPHER_MODE_INFO, BCRYPT_AUTHENTICATED_CIPHER_MODE_INFO_VERSION, BCRYPT_FLAGS, BCRYPT_KEY_HANDLE, BCryptDecrypt,
        BCryptDestroyKey, BCryptEncrypt, BCryptGenerateSymmetricKey,
    };

    /// What was sealed, and its tag. `with` isn't in it, and it doesn't open without the same.
    pub fn seal(key: &[u8], with: &[u8], text: &[u8]) -> Option<Vec<u8>> {
        let (mut out, mut tag) = (vec![0; text.len()], [0; TAG]);
        gcm(key, with, text, &mut out, &mut tag, true)?;
        out.extend(tag);
        Some(out)
    }

    pub fn open(key: &[u8], with: &[u8], sealed: &[u8]) -> Option<Raw> {
        let (text, tag) = sealed.split_last_chunk::<TAG>()?;
        let mut out = Raw::new(vec![0; text.len()]);
        gcm(key, with, text, out.whole(), &mut tag.clone(), false).map(|()| out)
    }

    fn gcm(key: &[u8], with: &[u8], text: &[u8], out: &mut [u8], tag: &mut [u8; TAG], sealing: bool) -> Option<()> {
        // It may be always the same because no key seals twice: each is made of 32 random bytes of its own.
        let mut nonce = [0u8; 12];
        let how = BCRYPT_AUTHENTICATED_CIPHER_MODE_INFO {
            cbSize: size_of::<BCRYPT_AUTHENTICATED_CIPHER_MODE_INFO>() as u32,
            dwInfoVersion: BCRYPT_AUTHENTICATED_CIPHER_MODE_INFO_VERSION,
            pbNonce: nonce.as_mut_ptr(),
            cbNonce: nonce.len() as u32,
            // (Only read.)
            pbAuthData: with.as_ptr().cast_mut(),
            cbAuthData: with.len() as u32,
            pbTag: tag.as_mut_ptr(),
            cbTag: TAG as u32,
            ..Default::default()
        };
        let (how, mut long, mut made) = (Some((&raw const how).cast()), 0, BCRYPT_KEY_HANDLE::default());
        let whole = out.len();
        let done = unsafe {
            BCryptGenerateSymmetricKey(BCRYPT_AES_GCM_ALG_HANDLE, &mut made, None, key, 0).ok().ok()?;
            let done = if sealing {
                BCryptEncrypt(made, Some(text), how, None, Some(&mut *out), &mut long, BCRYPT_FLAGS(0))
            } else {
                BCryptDecrypt(made, Some(text), how, None, Some(&mut *out), &mut long, BCRYPT_FLAGS(0))
            };
            _ = BCryptDestroyKey(made);
            done
        };
        if done.is_ok() && long as usize == whole {
            return Some(());
        }
        lumbak_core::vault::wipe(out);
        None
    }
}

// ---- Windows'

/// Since Windows 11 24H2 the prompt can be told which window asks, and comes over it. (`windows` doesn't have these two yet. Of the first three
/// methods, which every WinRT object has, only the places are held: never call them. A `WindowId` is the window's own number.)
#[interface("30b1b9c9-61ef-43e8-88ac-cc433b38d1a6")]
unsafe trait ICreateWithWindow: IUnknown {
    fn iids(&self) -> HRESULT;
    fn class(&self) -> HRESULT;
    fn trust(&self) -> HRESULT;
    fn create(&self, window: u64, name: *mut c_void, option: KeyCredentialCreationOption, asked: *mut *mut c_void) -> HRESULT;
}

#[interface("050deb3b-b19c-4635-9df6-5650d66c62b1")]
unsafe trait ISignWithWindow: IUnknown {
    fn iids(&self) -> HRESULT;
    fn class(&self) -> HRESULT;
    fn trust(&self) -> HRESULT;
    fn sign(&self, window: u64, data: *mut c_void, asked: *mut *mut c_void) -> HRESULT;
}

/// What one of those two gives, as what it is.
fn given<T: Interface>(ask: impl FnOnce(*mut *mut c_void) -> HRESULT) -> Said<T> {
    let mut asked = std::ptr::null_mut();
    ask(&mut asked).ok()?;
    if asked.is_null() {
        return Err(windows::core::Error::empty());
    }
    unsafe { IUnknown::from_raw(asked) }.cast()
}

/// Windows asks the user, and a key is made.
fn made(name: &HSTRING, window: isize) -> Result<KeyCredential, Refused> {
    status::com();
    let ask = || {
        let option = KeyCredentialCreationOption::ReplaceExisting;
        let asked = factory::<KeyCredentialManager, ICreateWithWindow>()
            // (It takes the text as Windows has it, and only reads it.)
            .and_then(|with| given(|asked| unsafe { with.create(window as u64, std::mem::transmute_copy(name), option, asked) }))
            .or_else(|_| KeyCredentialManager::RequestCreateAsync(name, option))?;
        bring(|| asked.Status().is_ok_and(|status| status.0 == GOING));
        asked.join()
    };
    let made = ask().map_err(|_| Refused::Unable)?;
    went(made.Status())?;
    made.Credential().map_err(|_| Refused::Unable)
}

/// Windows asks the user, and those bytes are signed.
fn signed(by: &KeyCredential, bytes: &[u8], window: isize) -> Result<Raw, Refused> {
    let ask = || {
        let data = Buffer::Create(bytes.len() as u32)?;
        data.SetLength(bytes.len() as u32)?;
        let data: IBuffer = data.cast()?;
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), data.cast::<IBufferByteAccess>()?.Buffer()?, bytes.len()) };
        let asked = by
            .cast::<ISignWithWindow>()
            .and_then(|with| given(|asked| unsafe { with.sign(window as u64, data.as_raw(), asked) }))
            .or_else(|_| by.RequestSignAsync(&data))?;
        bring(|| asked.Status().is_ok_and(|status| status.0 == GOING));
        asked.join()
    };
    let signed = ask().map_err(|_| Refused::Unable)?;
    went(signed.Status())?;
    signed.Result().and_then(|signature| taken(&signature)).map_err(|_| Refused::Unable)
}

/// What is in it, that is left clear.
fn taken(from: &IBuffer) -> Said<Raw> {
    let long = from.Length()? as usize;
    unsafe {
        let at = from.cast::<IBufferByteAccess>()?.Buffer()?;
        if at.is_null() || long == 0 {
            return Ok(Raw::default());
        }
        let bytes = std::slice::from_raw_parts_mut(at, long);
        let key = Raw::new(bytes.to_vec());
        wipe(bytes);
        Ok(key)
    }
}

fn went(status: Said<KeyCredentialStatus>) -> Result<(), Refused> {
    match status {
        Ok(KeyCredentialStatus::Success) => Ok(()),
        Ok(KeyCredentialStatus::UserCanceled | KeyCredentialStatus::UserPrefersPassword) => Err(Refused::Closed),
        Ok(KeyCredentialStatus::NotFound) => Err(Refused::Gone),
        _ => Err(Refused::Unable),
    }
}

/// `AsyncStatus::Started`.
const GOING: i32 = 0;

/// The prompt is another program's window, and one asked for by a program that hasn't the focus, as a taskbar never has, may come up behind the rest.
/// Windows lets us bring it to the front because the last click was on us. It is looked for while it is `going`, and for no more than a moment.
fn bring(going: impl Fn() -> bool) {
    const PROMPT: PCWSTR = w!("Credential Dialog Xaml Host");
    for _ in 0..60 {
        if !going() {
            return;
        }
        if let Ok(prompt) = unsafe { FindWindowW(PROMPT, None) }
            && (unsafe { GetForegroundWindow() } == prompt || unsafe { SetForegroundWindow(prompt) }.as_bool())
        {
            return;
        }
        sleep(Duration::from_millis(50));
    }
}

/// None of these asks Windows Hello anything: the signer is made up.
#[cfg(test)]
mod tests {
    use super::*;

    const VAULT: u32 = 3;

    fn hex(text: &str) -> Vec<u8> {
        (0..text.len()).step_by(2).map(|at| u8::from_str_radix(&text[at..at + 2], 16).unwrap()).collect()
    }

    /// As Hello does: the same bytes, the same signature. Another `key` is another PIN, PC or user.
    fn signer(key: u8) -> impl Fn(&[u8]) -> Result<Raw, Refused> {
        move |asked| Ok(Raw::new((0..8).flat_map(|n| cng::expand(&cng::extract(&[key; 32], asked).unwrap(), &[n], 32).unwrap().to_vec()).collect()))
    }

    fn vaults_own() -> Raw {
        Raw::new((0..64).collect())
    }

    #[test]
    fn gcm_is_the_standards() {
        // NIST's GCM, test case 14: a key, a nonce and a text of zeros.
        let sealed = ours::seal(&Raw::new(vec![0; 32]), &[], &[0; 16]).unwrap();
        assert!(sealed == hex("cea7403d4d606b6e074ec5d3baf39d18d0d1c8a799996bf0265b98b5d48ab919"));
    }

    #[test]
    fn locked_while_windows_asked_nothing_is_sealed() {
        let there = std::cell::Cell::new(true);
        let sealed = seal(VAULT, &|| there.get().then(vaults_own), |asked| {
            there.set(false);
            signer(1)(asked)
        });
        assert!(sealed.is_err_and(|why| why == Refused::Unable));
    }

    #[test]
    fn what_was_sealed_opens_with_the_same_signature() {
        let sealed = seal(VAULT, &|| Some(vaults_own()), signer(1)).unwrap();
        assert!(unseal(VAULT, &sealed, signer(1)).is_ok_and(|key| key[..] == vaults_own()[..]));
    }

    #[test]
    fn it_is_never_sealed_twice_the_same() {
        assert!(seal(VAULT, &|| Some(vaults_own()), signer(1)).unwrap() != seal(VAULT, &|| Some(vaults_own()), signer(1)).unwrap());
    }

    /// Rule 11: with all that is on the disk, and without the signature.
    #[test]
    fn it_does_not_open_without_the_signature() {
        let sealed = seal(VAULT, &|| Some(vaults_own()), signer(1)).unwrap();
        assert!(!sealed.windows(8).any(|some| vaults_own().windows(8).any(|key| key == some)));
        assert!(unseal(VAULT, &sealed, signer(2)).is_err_and(|why| why == Refused::Gone), "another key of Hello's");
        for not_one in [Vec::new(), vec![0; SHORTEST - 1]] {
            assert!(unseal(VAULT, &sealed, |_| Ok(Raw::new(not_one))).is_err_and(|why| why == Refused::Unable));
        }
        for guess in [vec![0; 256], sealed.clone(), sealed[..ASKED].repeat(8)] {
            assert!(unseal(VAULT, &sealed, |_| Ok(Raw::new(guess))).is_err_and(|why| why == Refused::Gone));
        }
    }

    #[test]
    fn nothing_is_sealed_with_what_is_no_signature() {
        assert!(seal(VAULT, &|| Some(vaults_own()), |_| Ok(Raw::new(Vec::new()))).is_err_and(|why| why == Refused::Unable));
    }

    #[test]
    fn who_closes_it_gets_nothing() {
        let sealed = seal(VAULT, &|| Some(vaults_own()), signer(1)).unwrap();
        for why in [Refused::Closed, Refused::Gone, Refused::Unable] {
            assert!(unseal(VAULT, &sealed, |_| Err(why)).is_err_and(|said| said == why));
            assert!(seal(VAULT, &|| Some(vaults_own()), |_| Err(why)).is_err_and(|said| said == why));
        }
    }

    #[test]
    fn no_byte_of_it_can_be_changed_nor_missing() {
        let sealed = seal(VAULT, &|| Some(vaults_own()), signer(1)).unwrap();
        for at in 0..sealed.len() {
            let mut other = sealed.clone();
            other[at] ^= 1;
            assert!(unseal(VAULT, &other, signer(1)).is_err_and(|why| why == Refused::Gone), "byte {at}");
            assert!(unseal(VAULT, &sealed[..at], signer(1)).is_err_and(|why| why == Refused::Gone), "cut at {at}");
        }
    }

    #[test]
    fn one_vaults_does_not_open_as_another() {
        let sealed = seal(VAULT, &|| Some(vaults_own()), signer(1)).unwrap();
        assert!(unseal(VAULT + 1, &sealed, signer(1)).is_err_and(|why| why == Refused::Gone));
    }

    #[test]
    fn what_cannot_open_asks_the_user_nothing() {
        for sealed in [vec![0; ASKED + TAG], vec![0; ASKED + TAG + LONGEST + 1]] {
            assert!(unseal(VAULT, &sealed, |_| panic!("asked")).is_err());
        }
        assert!(seal(VAULT, &|| Some(Raw::new(vec![0; LONGEST + 1])), |_| panic!("asked")).is_err() && seal(VAULT, &|| None, |_| panic!("asked")).is_err());
    }

    #[test]
    fn a_click_does_not_last() {
        let click = || Click::now(7);
        assert!(click().window(Instant::now()).is_ok_and(|window| window == 7));
        assert!(click().window(Instant::now() + Click::FRESH).is_err());
    }

    #[test]
    fn what_windows_says_is_understood() {
        assert_eq!(went(Ok(KeyCredentialStatus::Success)), Ok(()));
        assert_eq!(went(Ok(KeyCredentialStatus::UserPrefersPassword)), Err(Refused::Closed));
        assert_eq!(went(Ok(KeyCredentialStatus::NotFound)), Err(Refused::Gone));
        assert_eq!(went(Ok(KeyCredentialStatus::SecurityDeviceLocked)), Err(Refused::Unable));
        assert_eq!(went(Ok(KeyCredentialStatus(99))), Err(Refused::Unable));
    }

    /// Its buffer is left clear once the signature is out of it.
    #[test]
    fn a_signature_is_not_left_in_windows_buffer() {
        status::com();
        let buffer = Buffer::Create(64).unwrap();
        buffer.SetLength(64).unwrap();
        let buffer: IBuffer = buffer.cast().unwrap();
        let bytes = || unsafe { std::slice::from_raw_parts_mut(buffer.cast::<IBufferByteAccess>().unwrap().Buffer().unwrap(), 64) };
        bytes().fill(7);
        assert!(taken(&buffer).unwrap()[..] == [7; 64] && bytes() == [0; 64]);
    }

    /// Rule 4. (With `Debug` or `Display` there would be two that fit, and this wouldn't compile.)
    #[test]
    fn a_key_cannot_be_printed() {
        trait Dumb<Of> {
            fn is() {}
        }
        struct Debugs;
        struct Displays;
        impl<T> Dumb<()> for T {}
        impl<T: std::fmt::Debug> Dumb<Debugs> for T {}
        impl<T: std::fmt::Display> Dumb<Displays> for T {}
        <Raw as Dumb<_>>::is();
        <Click as Dumb<_>>::is();
        <lumbak_core::vault::Secret as Dumb<_>>::is();
        <crate::vault_file::Kept as Dumb<_>>::is();
    }
}
