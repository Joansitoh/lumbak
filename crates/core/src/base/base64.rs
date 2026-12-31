//! Bytes as letters, as servers want them (RFC 4648).

/// All of them, with their `=` at the end.
pub fn base64(bytes: &[u8]) -> String {
    const OF: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for three in bytes.chunks(3) {
        let n = three.iter().fold(0u32, |n, b| n << 8 | u32::from(*b)) << (8 * (3 - three.len()));
        for k in 0..4 { out.push(if k <= three.len() { char::from(OF[(n >> (18 - 6 * k)) as usize & 63]) } else { '=' }); }
    }
    out
}

#[test]
fn bytes_are_letters_with_what_is_missing_of_three() {
    assert_eq!(["", "f", "fo", "foo", "foob"].map(|of| base64(of.as_bytes())), ["", "Zg==", "Zm8=", "Zm9v", "Zm9vYg=="]);
}
