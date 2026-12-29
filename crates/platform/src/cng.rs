//! What Windows has of cryptography (CNG), for the vaults of passwords. What a vault makes of it is `lumbak_core::vault`'s.
use lumbak_core::vault::ciphers::{Ciphers, Hash, Raw};
use std::ffi::c_void;
use windows::Win32::Foundation::NTSTATUS;
use windows::Win32::Security::Cryptography::{
    BCRYPT_AES_CBC_ALG_HANDLE, BCRYPT_AES_ECB_ALG_HANDLE, BCRYPT_AES_GCM_ALG_HANDLE, BCRYPT_ALG_HANDLE, BCRYPT_AUTHENTICATED_CIPHER_MODE_INFO,
    BCRYPT_AUTHENTICATED_CIPHER_MODE_INFO_VERSION, BCRYPT_BLOCK_PADDING, BCRYPT_FLAGS, BCRYPT_HMAC_SHA1_ALG_HANDLE, BCRYPT_HMAC_SHA256_ALG_HANDLE,
    BCRYPT_HMAC_SHA512_ALG_HANDLE, BCRYPT_KEY_HANDLE, BCRYPT_OAEP_PADDING_INFO, BCRYPT_PAD_OAEP, BCRYPT_RSA_ALG_HANDLE, BCRYPT_RSAPRIVATE_BLOB, BCRYPT_SHA1_ALGORITHM,
    BCRYPT_SHA256_ALG_HANDLE, BCRYPT_SHA256_ALGORITHM, BCRYPT_USE_SYSTEM_PREFERRED_RNG, BCryptDecrypt, BCryptDeriveKeyPBKDF2, BCryptEncrypt, BCryptGenRandom,
    BCryptGenerateSymmetricKey, BCRYPT_HASH_HANDLE, BCryptCreateHash, BCryptFinishHash, BCryptHash, BCryptHashData, BCryptImportKeyPair, CNG_RSA_PRIVATE_KEY_BLOB, CRYPT_PRIVATE_KEY_INFO, CryptDecodeObjectEx, PKCS_PRIVATE_KEY_INFO, X509_ASN_ENCODING,
};
use windows::Win32::System::Memory::VirtualLock;
use windows::core::{Owned, PCSTR};

/// Fills it with what nobody can guess. Whether it could.
pub fn random(out: &mut [u8]) -> bool {
    unsafe { BCryptGenRandom(None, out, BCRYPT_USE_SYSTEM_PREFERRED_RNG) }.is_ok()
}

/// The same of what comes in pieces.
pub struct Sha256(Owned<BCRYPT_HASH_HANDLE>);

impl Sha256 {
    pub fn new() -> Option<Self> {
        let mut hash = BCRYPT_HASH_HANDLE::default();
        unsafe { BCryptCreateHash(BCRYPT_SHA256_ALG_HANDLE, &mut hash, None, None, 0).is_ok().then(|| Self(Owned::new(hash))) }
    }

    pub fn add(&mut self, piece: &[u8]) { _ = unsafe { BCryptHashData(*self.0, piece, 0) }; }

    pub fn end(self) -> Option<[u8; 32]> {
        let mut hash = [0; 32];
        unsafe { BCryptFinishHash(*self.0, &mut hash, 0) }.is_ok().then_some(hash)
    }
}

pub fn sha256(of: &[u8]) -> Option<[u8; 32]> {
    let mut hash = [0; 32];
    unsafe { BCryptHash(BCRYPT_SHA256_ALG_HANDLE, None, of, &mut hash) }.is_ok().then_some(hash)
}

/// HKDF with SHA-256 ([RFC 5869](https://www.rfc-editor.org/rfc/rfc5869)), its two halves.
pub fn extract(salt: &[u8], key: &[u8]) -> Option<Raw> {
    Cng.hmac(Hash::Sha256, salt, key)
}

pub fn expand(key: &[u8], info: &[u8], long: usize) -> Option<Raw> {
    let mut out = Raw::new(Vec::with_capacity(long + 32));
    let mut last = Raw::default();
    for count in 1..=u8::try_from(long.div_ceil(32)).ok()? {
        last = Cng.hmac(Hash::Sha256, key, &Raw::new([&last, info, &[count]].concat()))?;
        out.add(&last);
    }
    out.cut(long);
    Some(out)
}

/// A buffer of that many bytes filled by `with`, which says how many it wrote. (Wiped if it couldn't, too: it may have begun.)
fn filled(long: usize, with: impl FnOnce(&mut [u8], &mut u32) -> NTSTATUS) -> Option<Raw> {
    let (mut out, mut wrote) = (vec![0; long], long as u32);
    let done = with(&mut out, &mut wrote).is_ok();
    let mut out = Raw::new(out);
    out.cut(wrote as usize);
    done.then_some(out)
}

/// An AES key of 256 bits. (Windows wipes its own copy when it goes.)
fn aes(how: BCRYPT_ALG_HANDLE, key: &[u8]) -> Option<Owned<BCRYPT_KEY_HANDLE>> {
    let mut made = BCRYPT_KEY_HANDLE::default();
    (key.len() == 32 && unsafe { BCryptGenerateSymmetricKey(how, &mut made, None, key, 0) }.is_ok()).then(|| unsafe { Owned::new(made) })
}

/// What GCM takes besides the key and the text. (It only reads the first two; and the tag too, when it opens.)
fn sealed_with(nonce: &[u8], aad: &[u8], tag: *mut u8) -> BCRYPT_AUTHENTICATED_CIPHER_MODE_INFO {
    BCRYPT_AUTHENTICATED_CIPHER_MODE_INFO {
        cbSize: size_of::<BCRYPT_AUTHENTICATED_CIPHER_MODE_INFO>() as u32,
        dwInfoVersion: BCRYPT_AUTHENTICATED_CIPHER_MODE_INFO_VERSION,
        pbNonce: nonce.as_ptr().cast_mut(),
        cbNonce: nonce.len() as u32,
        pbAuthData: aad.as_ptr().cast_mut(),
        cbAuthData: aad.len() as u32,
        pbTag: tag,
        cbTag: TAG as u32,
        ..Default::default()
    }
}

const TAG: usize = 16;

/// XAES-256-GCM's own key and nonce for one message ([C2SP](https://c2sp.org/XAES-256-GCM)), from the key and its 24 bytes.
fn extended(key: &[u8], nonce: &[u8]) -> Option<Raw> {
    let block = aes(BCRYPT_AES_ECB_ALG_HANDLE, key)?;
    let ecb = |of: &[u8]| filled(of.len(), |out, wrote| unsafe { BCryptEncrypt(*block, Some(of), None, None, Some(out), wrote, BCRYPT_FLAGS(0)) });
    // (CMAC's first subkey, and the two blocks of its count.)
    let l = u128::from_be_bytes(ecb(&[0; 16])?[..].try_into().ok()?);
    let k1 = l << 1 ^ if l >> 127 == 1 { 0x87 } else { 0 };
    let part = |count: u8| {
        let mut m = [0; 16];
        m[..4].copy_from_slice(&[0, count, b'X', 0]);
        m[4..].copy_from_slice(nonce.get(..12)?);
        Some((u128::from_be_bytes(m) ^ k1).to_be_bytes())
    };
    ecb(&[part(1)?, part(2)?].concat())
}

/// `CryptDecodeObjectEx`, into a buffer of ours that is wiped.
fn decoded(what: PCSTR, der: &[u8]) -> Option<Raw> {
    let mut long = 0;
    unsafe { CryptDecodeObjectEx(X509_ASN_ENCODING, what, der, 0, None, None, &mut long) }.ok()?;
    let mut out = vec![0u8; long as usize];
    let done = unsafe { CryptDecodeObjectEx(X509_ASN_ENCODING, what, der, 0, None, Some(out.as_mut_ptr().cast()), &mut long) }.is_ok();
    let out = Raw::new(out);
    done.then_some(out)
}

/// Windows', for the vaults.
pub struct Cng;

impl Ciphers for Cng {
    fn sha256(&self, of: &[u8]) -> Option<[u8; 32]> {
        sha256(of)
    }

    fn hmac(&self, hash: Hash, key: &[u8], of: &[u8]) -> Option<Raw> {
        let (how, long) = match hash {
            Hash::Sha1 => (BCRYPT_HMAC_SHA1_ALG_HANDLE, 20),
            Hash::Sha256 => (BCRYPT_HMAC_SHA256_ALG_HANDLE, 32),
            Hash::Sha512 => (BCRYPT_HMAC_SHA512_ALG_HANDLE, 64),
        };
        filled(long, |out, _| unsafe { BCryptHash(how, Some(key), of, out) })
    }

    fn pbkdf2(&self, password: &[u8], salt: &[u8], rounds: u32) -> Option<Raw> {
        filled(32, |out, _| unsafe { BCryptDeriveKeyPBKDF2(BCRYPT_HMAC_SHA256_ALG_HANDLE, Some(password), Some(salt), rounds.into(), out, 0) })
    }

    fn expand(&self, key: &[u8], info: &[u8]) -> Option<Raw> {
        expand(key, info, 32)
    }

    fn cbc(&self, key: &[u8], iv: &[u8], sealed: &[u8]) -> Option<Raw> {
        let mut iv: [u8; 16] = iv.try_into().ok()?;
        let key = aes(BCRYPT_AES_CBC_ALG_HANDLE, key).filter(|_| !sealed.is_empty() && sealed.len().is_multiple_of(16))?;
        filled(sealed.len(), |out, wrote| unsafe { BCryptDecrypt(*key, Some(sealed), None, Some(&mut iv), Some(out), wrote, BCRYPT_BLOCK_PADDING) })
    }

    fn random(&self, out: &mut [u8]) -> bool {
        random(out)
    }

    fn cbc_seals(&self, key: &[u8], iv: &[u8], plain: &[u8]) -> Option<Vec<u8>> {
        let mut iv: [u8; 16] = iv.try_into().ok()?;
        let key = aes(BCRYPT_AES_CBC_ALG_HANDLE, key)?;
        filled((plain.len() / 16 + 1) * 16, |out, wrote| unsafe { BCryptEncrypt(*key, Some(plain), None, Some(&mut iv), Some(out), wrote, BCRYPT_BLOCK_PADDING) }).map(Raw::bare)
    }

    fn gcm(&self, key: &[u8], nonce: &[u8], aad: &[u8], sealed: &[u8]) -> Option<Raw> {
        let (sealed, tag) = sealed.split_last_chunk::<TAG>().filter(|_| nonce.len() == 12)?;
        let key = aes(BCRYPT_AES_GCM_ALG_HANDLE, key)?;
        let with = sealed_with(nonce, aad, tag.as_ptr().cast_mut());
        filled(sealed.len(), |out, wrote| unsafe {
            BCryptDecrypt(*key, Some(sealed), Some((&raw const with).cast::<c_void>()), None, Some(out), wrote, BCRYPT_FLAGS(0))
        })
    }

    fn xaes(&self, key: &[u8], nonce: &[u8], aad: &[u8], sealed: &[u8]) -> Option<Raw> {
        let (_, last) = nonce.split_at_checked(12)?;
        self.gcm(&extended(key, nonce)?, last, aad, sealed)
    }

    // ponytail: the page stays so for as long as lumbak runs, since other keys may be in it. There are some fifty for a program, and memory that is given back is
    // used again; past them Windows says no and the key is as any other memory is. One page of our own for all of them, if that is ever seen.
    fn stays(&self, bytes: &[u8]) {
        _ = unsafe { VirtualLock(bytes.as_ptr().cast(), bytes.len()) };
    }

    fn oaep(&self, hash: Hash, private: &[u8], sealed: &[u8]) -> Option<Raw> {
        let hash = match hash {
            Hash::Sha1 => BCRYPT_SHA1_ALGORITHM,
            Hash::Sha256 => BCRYPT_SHA256_ALGORITHM,
            Hash::Sha512 => return None,
        };
        // PKCS #8 is a wrapping, with the RSA key inside in its own.
        let outer = decoded(PKCS_PRIVATE_KEY_INFO, private).filter(|o| o.len() >= size_of::<CRYPT_PRIVATE_KEY_INFO>())?;
        let info = unsafe { outer.as_ptr().cast::<CRYPT_PRIVATE_KEY_INFO>().read_unaligned() };
        // SAFETY: Windows wrote it, and it points into `outer`, which is still here.
        let inner = decoded(CNG_RSA_PRIVATE_KEY_BLOB, unsafe { std::slice::from_raw_parts(info.PrivateKey.pbData, info.PrivateKey.cbData as usize) })?;
        let mut key = BCRYPT_KEY_HANDLE::default();
        unsafe { BCryptImportKeyPair(BCRYPT_RSA_ALG_HANDLE, None, BCRYPT_RSAPRIVATE_BLOB, &mut key, &inner, 0) }.ok().ok()?;
        let key = unsafe { Owned::new(key) };
        let with = BCRYPT_OAEP_PADDING_INFO { pszAlgId: hash, ..Default::default() };
        filled(sealed.len(), |out, wrote| unsafe { BCryptDecrypt(*key, Some(sealed), Some((&raw const with).cast::<c_void>()), None, Some(out), wrote, BCRYPT_PAD_OAEP) })
    }
}

#[cfg(test)]
mod made_up;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod written;
