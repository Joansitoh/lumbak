//! What Windows' ciphers and what is made of them say, against what was published. The vaults are [`super::made_up`]'s.
use super::*;
use lumbak_core::vault::totp::Codes;

pub fn hex(text: &str) -> Vec<u8> {
    let text: Vec<u8> = text.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    text.chunks(2).map(|two| u8::from_str_radix(std::str::from_utf8(two).unwrap(), 16).unwrap()).collect()
}

fn is(made: Option<Raw>, hex_of: &str) -> bool {
    made.is_some_and(|made| made[..] == hex(hex_of))
}

#[test]
fn it_fills_all_and_never_the_same() {
    let (mut a, mut b) = ([0u8; 64], [0u8; 64]);
    assert!(random(&mut a) && random(&mut b) && a != b && a[32..] != [0; 32]);
}

/// RFC 4231, cases 1, 2 and 6; and RFC 2202's first two for SHA-1.
#[test]
fn hmac_is_the_one_of_its_rfcs() {
    let hi = |hash| Cng.hmac(hash, &hex("0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b"), b"Hi There");
    let jefe = |hash| Cng.hmac(hash, b"Jefe", b"what do ya want for nothing?");
    assert!(is(hi(Hash::Sha1), "b617318655057264e28bc0b6fb378c8ef146be00") && is(jefe(Hash::Sha1), "effcdf6ae5eb2fa2d27416d5f184df9c259a7c79"));
    assert!(is(hi(Hash::Sha256), "b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7"));
    assert!(is(jefe(Hash::Sha256), "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843"));
    assert!(is(hi(Hash::Sha512), "87aa7cdea5ef619d4ff0b4241a1d6cb02379f4e2ce4ec2787ad0b30545e17cdedaa833b7d6b8a702038b274eaea3f4e4be9d914eeb61f1702e696c203a126854"));
    assert!(is(jefe(Hash::Sha512), "164b7a7bfcf819e2e395fbe73b56e0a387bd64222e831fd610270cd7ea2505549758bf75c05a994a6d034f65f8f0e6fdcaeab1a34d4a6b4b636e070a38bce737"));
    assert!(is(Cng.hmac(Hash::Sha256, &[0xaa; 131], b"Test Using Larger Than Block-Size Key - Hash Key First"), "60e431591ee0b67f0d8a26aacbf5b77f8e0bc6213728c5140546040f0ee37f54"));
}

/// RFC 7914, 11: what is asked for here is the first 32 bytes of its 64.
#[test]
fn pbkdf2_is_the_one_of_rfc_7914() {
    assert!(is(Cng.pbkdf2(b"passwd", b"salt", 1), "55ac046e56e3089fec1691c22544b605f94185216dde0465e68b9d57c20dacbc"));
    assert!(is(Cng.pbkdf2(b"Password", b"NaCl", 80_000), "4ddcd8f60b98be21830cee5ef22701f9641a4418d04c0414aeff08876b34ab56"));
}

/// RFC 5869, A.1 to A.3.
#[test]
fn hkdf_is_the_one_of_rfc_5869() {
    let run = |from: u8, long: u8| (0..long).map(|n| from.wrapping_add(n)).collect::<Vec<u8>>();
    let (one, three) = (extract(&run(0, 13), &[0x0b; 22]).unwrap(), extract(b"", &[0x0b; 22]).unwrap());
    assert!(one[..] == hex("077709362c2e32df0ddc3f0dc47bba6390b6c73bb50f9c3122ec844ad7c2b3e5"));
    assert!(is(expand(&one, &run(0xf0, 10), 42), "3cb25f25faacd57a90434f64d0362f2a2d2d0a90cf1a5a4c5db02d56ecc4c5bf34007208d5b887185865"));
    assert!(is(expand(&three, b"", 42), "8da4e775a563c18f715f802a063c5a31b8a11f5c5ee1879ec3454e5f3c738d2d9d201395faa4b61a96c8"));
    let two = extract(&run(0x60, 80), &run(0, 80)).unwrap();
    assert!(two[..] == hex("06a6b88c5853361a06104c9ceb35b45cef760014904671014a193f40c15fc244"));
    let long = expand(&two, &run(0xb0, 80), 82).unwrap();
    assert!(long.len() == 82 && long[..80] == hex("b11e398dc80327a1c8e7f78c596a49344f012eda2d4efad8a050cc4c19afa97c59045a99cac7827271cb41c65e590e09da3275600c2f09b8367793a9aca3db71cc30c58179ec3e87c14c01d5c1f3434f"));
    // (And what the vaults ask for is the first 32 of it.)
    assert!(Ciphers::expand(&Cng, &two, &run(0xb0, 80)).unwrap()[..] == long[..32]);
}

/// The two of C2SP's: with the first bit of L at 0, and at 1.
#[test]
fn xaes_is_the_one_of_c2sp() {
    let nonce = b"ABCDEFGHIJKLMNOPQRSTUVWX";
    assert!(is(extended(&[1; 32], nonce), "c8612c9ed53fe43e8e005b828a1631a0bbcb6ab2f46514ec4f439fcfd0fa969b"));
    assert!(is(extended(&[3; 32], nonce), "e9c621d4cdd9b11b00a6427ad7e559aeedd66b3857646677748f8ca796cb3fd8"));
    let sealed = hex("986ec1832593df5443a179437fd083bf3fdb41abd740a21f71eb769d");
    assert!(Cng.xaes(&[1; 32], nonce, b"", &hex("ce546ef63c9cc60765923609b33a9a1974e96e52daf2fcf7075e2271")).unwrap()[..] == b"XAES-256-GCM"[..]);
    assert!(Cng.xaes(&[3; 32], nonce, b"c2sp.org/XAES-256-GCM", &sealed).unwrap()[..] == b"XAES-256-GCM"[..]);
    for at in 0..sealed.len() {
        let mut changed = sealed.clone();
        changed[at] ^= 1;
        assert!(Cng.xaes(&[3; 32], nonce, b"c2sp.org/XAES-256-GCM", &changed).is_none(), "{at}");
    }
    assert!(Cng.xaes(&[3; 32], nonce, b"c2sp.org/XAES-256-GCm", &sealed).is_none() && Cng.xaes(&[3; 32], &nonce[..23], b"", &sealed).is_none() && Cng.xaes(&[3; 31], nonce, b"", &sealed).is_none());
    assert!((0..sealed.len()).all(|long| Cng.xaes(&[3; 32], nonce, b"c2sp.org/XAES-256-GCM", &sealed[..long]).is_none()));
}

/// Project Wycheproof's `aes_cbc_pkcs5_test`, number 147.
#[test]
fn cbc_is_the_one_of_wycheproof() {
    let (key, iv) = (hex("96e1e4896fb2cd05f133a6a100bc5609a7ac3ca6d81721e922dadd69ad07a892"), hex("e70d83a77a2ce722ac214c00837acedf"));
    let sealed = hex("a615a39ff8f59f82cf72ed13e1b01e32459700561be112412961365c7a0b58aa7a16d68c065e77ebe504999051476bd7");
    assert!(is(Cng.cbc(&key, &iv, &sealed), "91a17e4dfcc3166a1add26ff0e7c12056e8a654f28a6de24f4ba739ceb5b5b18"));
    assert!([0, 15, 47].iter().all(|long| Cng.cbc(&key, &iv, &sealed[..*long]).is_none()) && Cng.cbc(&key, &iv[..15], &sealed).is_none() && Cng.cbc(&key[..16], &iv, &sealed).is_none());
}

/// Project Wycheproof's `rsa_oaep_2048_sha1_mgf1sha1_test` and `…sha256…`, number 4: their keys too, that somebody else wrote.
#[test]
fn oaep_is_the_one_of_wycheproof() {
    for (hash, key, sealed) in [(Hash::Sha1, SHA1_KEY, SHA1_SEALED), (Hash::Sha256, SHA256_KEY, SHA256_SEALED)] {
        let (key, sealed) = (hex(key), hex(sealed));
        assert!(Cng.oaep(hash, &key, &sealed).unwrap()[..] == b"123400"[..]);
        let other = if hash == Hash::Sha1 { Hash::Sha256 } else { Hash::Sha1 };
        assert!(Cng.oaep(other, &key, &sealed).is_none() && Cng.oaep(hash, &key, &sealed[..255]).is_none() && Cng.oaep(hash, &key, b"").is_none());
        for at in [0, 100, 255] {
            let mut changed = sealed.clone();
            changed[at] ^= 1;
            assert!(Cng.oaep(hash, &key, &changed).is_none(), "{at}");
        }
        // (A key cut short, or that is another thing.)
        assert!((0..key.len()).step_by(37).all(|long| Cng.oaep(hash, &key[..long], &sealed).is_none()) && Cng.oaep(hash, &sealed, &sealed).is_none());
    }
}

/// RFC 6238, appendix B. (Its secret is as long as each hash, as its errata say.)
#[test]
fn codes_are_those_of_rfc_6238() {
    let of = |hash: &str, long: usize| {
        let secret: Vec<u8> = b"1234567890".iter().copied().cycle().take(long).collect();
        let bits = secret.iter().fold(String::new(), |all, b| format!("{all}{b:08b}"));
        let base32: String = bits.as_bytes().chunks(5).map(|five| {
            let n = five.iter().chain(b"0000").take(5).fold(0, |n, b| n * 2 + usize::from(b - b'0'));
            char::from(b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567"[n])
        }).collect();
        Codes::read(&format!("otpauth://totp/x?secret={base32}&digits=8&algorithm={hash}")).unwrap()
    };
    let all = [of("SHA1", 20), of("SHA256", 32), of("SHA512", 64)];
    for (now, codes) in [
        (59, ["94287082", "46119246", "90693936"]), (1111111109, ["07081804", "68084774", "25091201"]), (1111111111, ["14050471", "67062674", "99943326"]),
        (1234567890, ["89005924", "91819424", "93441116"]), (2000000000, ["69279037", "90698825", "38618901"]), (20000000000, ["65353130", "77737706", "47863826"]),
    ] {
        for (of, code) in all.iter().zip(codes) {
            assert!(of.at(&Cng, now).unwrap().code.text() == code, "{now} {code}");
        }
    }
    // (One period before, it was the next one; and how long each lasts.)
    let now = all[0].at(&Cng, 1111111111 - 30).unwrap();
    assert!(now.next.text() == "14050471" && now.code.text() == "07081804" && now.left == 29);
    assert_eq!([0, 29, 30, 59].map(|now| all[0].at(&Cng, now).unwrap().left), [30, 1, 30, 1]);
    assert!(all[0].at(&Cng, u64::MAX).is_some());
}

/// Not published anywhere: five of its alphabet, and the number of RFC 4226's appendix D for the same count.
#[test]
fn steams_are_five_of_its_letters() {
    let codes = Codes::read("steam://GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ").unwrap();
    // (Count 1: 1094287082, which in base 26 from its last figure is 14 13 22 16 11.)
    let mut number = 1_094_287_082usize;
    let letters: String = (0..5).map(|_| { let c = b"23456789BCDFGHJKMNPQRTVWXY"[number % 26]; number /= 26; char::from(c) }).collect();
    assert!(codes.at(&Cng, 59).unwrap().code.text() == letters);
}

pub const SHA1_KEY: &str = "\
    308204bc020100300d06092a864886f70d0101010500048204a6308204a20201000282010100bd31c7a02691d2d9587ef6a946ff788544ccadd4b2988ad62086792a6bf96c8616b4ad1331\
    7d2270b901d0fcd1d880cb8f52fb87304a5258c11b38dfeae8df670aeee7ea1d0d9df8e00e80847e41e5989ed402d44e78b30fef17b5671d3adbf8685e4dc204499ecd1863e1d5aff28a7c\
    f66eadf31fec9236c120add13451522c647c9832a672cd64d328c1c322183f4661d09bda60b8dd5f0328da5420821424afdabb1a80c5d12763a1b0238cd89d0742bfc50b6a2fcb701d8242\
    18f9826f4f78a23a2b5aa42ace7f175376fb6cbdb2bad293ba583d4d31c6b8f9029e46b13689249855f505756e00e225a6a45a18769bd8d2b3a4acb9f1c23d3e51882561e5020301000102\
    8201000747d520ca9b2dfc0335cf94301140b8102fb838c92ea99917e354e25709602dc0cdef231ff26ad2dfabbc391e723072a4ef52929f3f1cf0216e44c0093030f8ac29096faef28933\
    bc9b924287014e2e935e2145be4752ccb82cb7646271936979cab73f521eeb27855ac2a410834ae5082eb62ef6f9899ee5cbb624a8d8c04ab7edcf78fe135d0f808f63b5de6e071779bf1d\
    9eaaf8d3ef965486f2c52625e6e57a651c7bbd0197c99c057b3860a3260c864a11b3cf22ba44de3a3b3f3117e64ebf9a91f626ebb3f3c26d1b0bb80753468d4bf6a997b28335f20ed8c384\
    d7558360a9ae9755661fa3749846b174e6bf330e52d09941f6ccd7de5004779f9bb902818100fe3d238d376a3856d9592fd4961c17a7fb0fa39d442e9df22e7eda115c648c5cb738df89ea\
    92d8378558d0d9c1cf3d8bff740d3743a0140a6a7523e9176c2953b2c11d7f44691cf8bec2b34fb59c649535983319488118c03118ae7445e70df466ce98671260f05d5068ce777da97e2b\
    a84779490500ceb4ff7f62ceca9a147f02818100be814af26bf3c27115bc7595d0d12a1af7713feca877ae6e6d858825eda3d192704774f42e1ae1b67f1739e8c45a0476388070fa545b7c\
    c96b8a44003bc8d07fde73f5bcdd18268395dcc2842b5023ff14b352382607b7179a5ea330840fc45045d86e0acc4feb135f0ab9b7ce6b8eb5f5a575f2a2a8de299c0d3f506df4879b0281\
    8061bb4cf4572e0cf44ddefc0503a34ef0b31142fb0c9fc2f5bb2be656302732d1dd590e8d6cd0002fefa1c1bf43c28fcd4668ed3fa64e5e05d700aaca4ac7b867455af924d83e73f5a717\
    1f68efce6bd7f3df4b1d5802d069e935acb263c0bb5b8d3db3d64379624cecc12d453fd82cf9495a18649a78c1fd500e3f04715ba3af0281806649dbe920a7a8ceb982108cd9ab85752749\
    8aae52a2b86918ab6b381a4a2cbbf94794f78b4de9c5e8a59af56d807c06d23dbcebdca1a6f62ba4f8f03b298f32294a9036d16c2739de1cc3e0ddb4d12f2479487b57882afa246c0e297d\
    af4d94607c5e51b3f4715f5c57d0f26d867901209db02010d0a541284640a9b9f0636302818039ec606f5c9f1f33d964606e128e9e90cff932772c5715aa759816d504efe2c46206f3379a\
    a61d31f88e726b50dd80b8ce8558a0d7408525f58c3399ce32e239d70941f12d21e7761c043e0b02220d25ffd03571c7ae5bbd59c31f48120676f9d7c370a749d8491bdfcea01662a136c8\
    5d349b6c710fc6f6ebf8a7a79b62adc3";
/// "123400", sealed for it.
const SHA1_SEALED: &str = "\
    25a918a0c7985a72f18f6b6216d0e2d19a9b42a4d5b680e995c3c5c584966e29c6179877cfd0317f9e4dcdc87f76714994e4407cd868842350e28f328b3f33746a897ea9995575f328be7f\
    9912369482ae1a66ff5b7a1c8ac8fd4e5771e58077b54a55db6c6849ff288d50de0ee1e45bfdf81ffaed16971f19abae660338a3a9240a0b732984fadcd28a85c680f0dac8b73306481a09\
    6f700706e91f7c100ce64e1c6bbabd419807dc167f1f924edc6f44a69b75a7c72989b25ce35480433bc456c6afa93a0e9b4156d75863f9440ae442eefd213b8a3f53a065daa8cd0206886d\
    1544c3bfecaf62659cfa591da5e920d7d4370a9aabf7f9983fade101da2dba";
pub const SHA256_KEY: &str = "\
    308204bd020100300d06092a864886f70d0101010500048204a7308204a30201000282010100a2b451a07d0aa5f96e455671513550514a8a5b462ebef717094fa1fee82224e637f9746d3f\
    7cafd31878d80325b6ef5a1700f65903b469429e89d6eac8845097b5ab393189db92512ed8a7711a1253facd20f79c15e8247f3d3e42e46e48c98e254a2fe9765313a03eff8f17e1a02939\
    7a1fa26a8dce26f490ed81299615d9814c22da610428e09c7d9658594266f5c021d0fceca08d945a12be82de4d1ece6b4c03145b5d3495d4ed5411eb878daf05fd7afc3e09ada0f1126422\
    f590975a1969816f48698bcbba1b4d9cae79d460d8f9f85e7975005d9bc22c4e5ac0f7c1a45d12569a62807d3b9a02e5a530e773066f453d1f5b4c2e9cf7820283f742b9d5020301000102\
    82010024cdc62317f5d72a6f6ba6cc9632899b01d1ff28867d72f61688995bc855a4e420a8405250089bdb13cf8e09543827b748b9d27fbb2b4d9e20af8c5a6a862796d1a4cc18ad16ea67\
    8bc1bd4a83bbbe9c5e57453b5ce7388e41a3ba4ce2b77b4438a229e954f720dae0353dc088ac8a76b26dc276f8e1b7851ddd6398ad16ff2e78195123b9b036e945c38c9d12434f6df76fe2\
    2359eb3e1ac9c011678fc926fad3ae475a4fffff55feb2d147e9c894f4c0e29a599e762462482d968bf42780945fc0d2c31c573c4431b8f4fe8b8c67bec815abd44f7a86edca1c23087373\
    58d2c2ae5e2e0e2dadf730980262377e58b13b7d9992060a0bc870ccfdb4a9319ee102818100dc431050f782e894fb5248247d98cb7d58b8d1e24f3b55d041c56e4de086b0d5bb028bda42\
    eeb5d234d5681e5809d415e6a289ad4cfbf78f978f6c35814f50eebff1c5b80a69f788e81e6bab5ddaa78369d659d143ec6f17e79813a575cfad9c569156b90113e2e9110ad9e7b48a1c93\
    48a6e653321191290ea36cfb3a5b18f102818100bd1a81e7977f9898122273ae3222b598ea5fb19eb4eabc38308a5e32196603b2e500ffb79f5b886816611debc472fac45544070beb057c\
    941378a6868af3b7a03d3f9880ec47d5e089b94fbde542aba9ae8d72c57088d7abf5b131f39098f7bc160f90536abc9492fd4e06f3ed7299d4b97bb03677207d95669f140cfbc20f250281\
    8100a94b528b28f291599121d91952ffd1c7f21d7c1479d99d478885fb161870ee1218bf08472612dbe5497e8d9c650688e09c786961ae3e2c354dc48ae34514759c4c23c4588488961dc0\
    6b414e61c0e1e7fbbd2923d31532fe289f96da220711e58c14019808e00414276933bb07e4efb9b4a9b37656917205209f33f09515d7c10281803af0e72a933aef09ff2503df78bafed531\
    c02ff1a2bc437c540cdcbd4ad35435cf511763596543480629b114ca7f780ff7efa32ea0cb6e000d6d9ea1f2ef71fd9cf9948422a165557e37e755edfe70d90b920502eb478bc98a63f788\
    ce3a0f856d6ede7251a383bfa8fa480a81a925af7b3cc538c4bab8c9f7597ffb68011d8d0281802640fbfbcfefb163ee7a87b6483a66ee41f956d90fa8a7939bfc042ee0924b1b7993d044\
    5f758d51933e85179c0320b0c968b48a91c38b5be923e1097c0c562f88d42294b6a2759bafa5428a74f1270874e45f6fcc60f21602de5eccd143cf31241f5921b5ad3983fb54ef17be3b28\
    5367e50c999c67247b552fe4bfce945f7b";
/// "123400", sealed for it.
const SHA256_SEALED: &str = "\
    0da290b0bf71a1141b2adc62b5b42b07fc52520cb05d1f39ccca7b7c22d379a6c2f2d93143d057050140527a1e5638243938b531ec3de7014b0151301e49b9fa433482a02abdfd94193dc9\
    c70157e557776a69ded01ecbeac405133595c61165a428b6284729a4746b47d2bbaca9d7432c3b5693591cfee488eb3c68ddb6cde0dd61cfc6952423f994abecee34f5683732b29934a2c4\
    98ad48cdd30c149177189f48eefd9cc7232df18be11ff5f7e3af7319e3115997c599e2d8f7f4f663dcc40032d403436d3058a5ea66473660f0e195281ec6eba997d2a951ca6ca5f3c11271\
    5c89da1d3dfb20a21940594ed10ade90ed7452b753757d7241cb8a803c373a";
