//! Windows' vault of passwords (Credential Manager), where the keys the user pastes are kept: under lumbak's name, as v1
//! kept them, so a key given to v1 is here too. They are read when a provider is asked, and go nowhere else.
//!
//! What other programs keep there is only read. The names of ours: `lumbak:<id>` a provider's key, `lumbak:<id>:<n>` that of
//! another account with it (`core::ai::Ai::id`), `lumbak:mail:<address>` a mailbox and `lumbak:vault:<which>` a password manager.
//! No provider is called `mail` nor `vault`, so none is another's.
use windows::Win32::Foundation::ERROR_NOT_FOUND;
use windows::Win32::Security::Credentials::{CRED_PERSIST_LOCAL_MACHINE, CRED_TYPE_GENERIC, CREDENTIALW, CredDeleteW, CredFree, CredReadW, CredWriteW};
use windows::core::{HSTRING, PWSTR, Result};

pub(crate) fn ours(id: &str) -> String {
    format!("lumbak:{id}")
}

/// The key kept for that provider.
pub fn key(id: &str) -> Option<String> {
    read(&ours(id)).map(|c| c.1)
}

/// Keep it, in place of the one there was.
pub fn keep(id: &str, key: &str) -> Result<()> {
    let name = HSTRING::from(ours(id));
    let mut secret = key.as_bytes().to_vec();
    let entry = CREDENTIALW {
        Type: CRED_TYPE_GENERIC,
        // (It is only read, whatever its type says.)
        TargetName: PWSTR(name.as_ptr().cast_mut()),
        CredentialBlobSize: secret.len() as u32,
        CredentialBlob: secret.as_mut_ptr(),
        Persist: CRED_PERSIST_LOCAL_MACHINE,
        ..Default::default()
    };
    let kept = unsafe { CredWriteW(&entry, 0) };
    lumbak_core::mail::wipe(&mut secret);
    kept
}

/// It is gone; also if there was none.
pub fn forget(id: &str) -> Result<()> {
    match unsafe { CredDeleteW(&HSTRING::from(ours(id)), CRED_TYPE_GENERIC, None) } {
        Err(e) if e.code() == ERROR_NOT_FOUND.to_hresult() => Ok(()),
        done => done,
    }
}

/// What is kept by that whole name: whose it is, if that is said, and the secret.
pub fn read(name: &str) -> Option<(String, String)> {
    let mut entry: *mut CREDENTIALW = std::ptr::null_mut();
    unsafe {
        CredReadW(&HSTRING::from(name), CRED_TYPE_GENERIC, None, &mut entry).ok()?;
        let of = entry.as_ref()?;
        let secret = if of.CredentialBlob.is_null() { Vec::new() } else { std::slice::from_raw_parts(of.CredentialBlob, of.CredentialBlobSize as usize).to_vec() };
        let user = if of.UserName.is_null() { String::new() } else { of.UserName.to_string().unwrap_or_default() };
        CredFree(entry.cast());
        Some((user, String::from_utf8(secret).ok().filter(|s| !s.is_empty())?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// It writes in this PC's own vault, under a made-up name, and leaves nothing: only when it is asked for by name
    /// (`cargo test -p lumbak-platform -- --ignored vault`).
    #[test]
    #[ignore = "writes in this PC's vault"]
    fn a_key_is_kept_changed_and_forgotten() {
        let id = format!("made-up-{}", std::process::id());
        assert!(key(&id).is_none() && forget(&id).is_ok());
        keep(&id, "one").unwrap();
        keep(&id, "another").unwrap();
        let kept = key(&id);
        forget(&id).unwrap();
        assert!(kept.as_deref() == Some("another") && key(&id).is_none());
    }
}
