//! What Windows has of cryptography (CNG), for the vaults of passwords.
use windows::Win32::Security::Cryptography::{BCRYPT_USE_SYSTEM_PREFERRED_RNG, BCryptGenRandom};

/// Fills it with what nobody can guess. Whether it could.
pub fn random(out: &mut [u8]) -> bool {
    unsafe { BCryptGenRandom(None, out, BCRYPT_USE_SYSTEM_PREFERRED_RNG) }.is_ok()
}

#[cfg(test)]
mod tests {
    #[test]
    fn it_fills_all_and_never_the_same() {
        let (mut a, mut b) = ([0u8; 64], [0u8; 64]);
        assert!(super::random(&mut a) && super::random(&mut b) && a != b && a[32..] != [0; 32]);
    }
}
