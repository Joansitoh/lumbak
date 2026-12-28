//! Argon2id ([RFC 9106](https://www.rfc-editor.org/rfc/rfc9106)) and the BLAKE2b it is made of
//! ([RFC 7693](https://www.rfc-editor.org/rfc/rfc7693)): the one thing a vault takes that Windows hasn't.
//!
//! All it works on is wiped: what was hashed can be found from it with less work than the hash was meant to cost.
use std::hint::black_box;

const IV: [u64; 8] = [
    0x6a09_e667_f3bc_c908, 0xbb67_ae85_84ca_a73b, 0x3c6e_f372_fe94_f82b, 0xa54f_f53a_5f1d_36f1,
    0x510e_527f_ade6_82d1, 0x9b05_688c_2b3e_6c1f, 0x1f83_d9ab_fb41_bd6b, 0x5be0_cd19_137e_2179,
];
const SIGMA: [[u8; 16]; 10] = [
    [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
    [14, 10, 4, 8, 9, 15, 13, 6, 1, 12, 0, 2, 11, 7, 5, 3],
    [11, 8, 12, 0, 5, 2, 15, 13, 10, 14, 3, 6, 7, 1, 9, 4],
    [7, 9, 3, 1, 13, 12, 11, 14, 2, 6, 5, 10, 4, 0, 15, 8],
    [9, 0, 5, 7, 2, 4, 10, 15, 14, 1, 11, 12, 6, 8, 3, 13],
    [2, 12, 6, 10, 0, 11, 8, 3, 4, 13, 7, 5, 15, 14, 1, 9],
    [12, 5, 1, 15, 14, 13, 4, 10, 0, 7, 6, 3, 9, 2, 8, 11],
    [13, 11, 7, 14, 12, 1, 3, 9, 5, 0, 15, 4, 8, 6, 2, 10],
    [6, 15, 14, 9, 11, 3, 0, 8, 12, 2, 13, 7, 1, 4, 10, 5],
    [10, 2, 8, 4, 7, 6, 1, 5, 15, 11, 9, 14, 3, 12, 13, 0],
];
/// The four words that are mixed at once, first by columns and then by diagonals: the same in both.
const MIXES: [[usize; 4]; 8] =
    [[0, 4, 8, 12], [1, 5, 9, 13], [2, 6, 10, 14], [3, 7, 11, 15], [0, 5, 10, 15], [1, 6, 11, 12], [2, 7, 8, 13], [3, 4, 9, 14]];

fn clear<T: Copy + Default>(of: &mut [T]) {
    of.fill(T::default());
    black_box(of);
}

struct Blake {
    h: [u64; 8],
    /// How many bytes were hashed, and what waits for its 128 to be whole.
    done: u64,
    waits: [u8; 128],
    have: usize,
}

impl Drop for Blake {
    fn drop(&mut self) {
        clear(&mut self.h);
        clear(&mut self.waits);
    }
}

impl Blake {
    /// Of `long` bytes (1 to 64) and with a key of `key` (0 to 64), which is then the first block it is fed.
    fn new(long: usize, key: usize) -> Blake {
        let mut h = IV;
        h[0] ^= 0x0101_0000 ^ (key as u64) << 8 ^ long as u64;
        Blake { h, done: 0, waits: [0; 128], have: 0 }
    }

    fn feed(&mut self, mut bytes: &[u8]) {
        while !bytes.is_empty() {
            // (Only when more comes: the last block is mixed in another way, and it isn't known to be the last until the end.)
            if self.have == 128 {
                self.mix(false);
            }
            let (now, rest) = bytes.split_at(bytes.len().min(128 - self.have));
            self.waits[self.have..self.have + now.len()].copy_from_slice(now);
            self.have += now.len();
            bytes = rest;
        }
    }

    fn mix(&mut self, last: bool) {
        self.done += self.have as u64;
        let mut m = [0u64; 16];
        for (word, bytes) in m.iter_mut().zip(self.waits.as_chunks::<8>().0) {
            *word = u64::from_le_bytes(*bytes);
        }
        let mut v = [0u64; 16];
        v[..8].copy_from_slice(&self.h);
        v[8..].copy_from_slice(&IV);
        v[12] ^= self.done;
        if last {
            v[14] = !v[14];
        }
        for round in 0..12 {
            let order = &SIGMA[round % 10];
            for (at, [a, b, c, d]) in MIXES.into_iter().enumerate() {
                v[a] = v[a].wrapping_add(v[b]).wrapping_add(m[usize::from(order[at * 2])]);
                v[d] = (v[d] ^ v[a]).rotate_right(32);
                v[c] = v[c].wrapping_add(v[d]);
                v[b] = (v[b] ^ v[c]).rotate_right(24);
                v[a] = v[a].wrapping_add(v[b]).wrapping_add(m[usize::from(order[at * 2 + 1])]);
                v[d] = (v[d] ^ v[a]).rotate_right(16);
                v[c] = v[c].wrapping_add(v[d]);
                v[b] = (v[b] ^ v[c]).rotate_right(63);
            }
        }
        for (k, h) in self.h.iter_mut().enumerate() {
            *h ^= v[k] ^ v[k + 8];
        }
        clear(&mut m);
        clear(&mut v);
        clear(&mut self.waits);
        self.have = 0;
    }

    /// As many bytes as it was made for.
    fn end(mut self, out: &mut [u8]) {
        self.mix(true);
        for (to, from) in out.chunks_mut(8).zip(self.h) {
            to.copy_from_slice(&from.to_le_bytes()[..to.len()]);
        }
    }
}

fn blake2b(out: &mut [u8], parts: &[&[u8]]) {
    let mut hash = Blake::new(out.len(), 0);
    parts.iter().for_each(|part| hash.feed(part));
    hash.end(out);
}

/// H': the same, of any length.
fn long(out: &mut [u8], parts: &[&[u8]]) {
    let size = (out.len() as u32).to_le_bytes();
    let mut hash = Blake::new(out.len().min(64), 0);
    hash.feed(&size);
    parts.iter().for_each(|part| hash.feed(part));
    if out.len() <= 64 {
        return hash.end(out);
    }
    let mut v = [0u8; 64];
    hash.end(&mut v);
    let (mut at, all) = (0, out.len());
    while all - at > 64 {
        out[at..at + 32].copy_from_slice(&v[..32]);
        at += 32;
        let mut next = [0u8; 64];
        let size = (all - at).min(64);
        blake2b(&mut next[..size], &[&v]);
        v = next;
        clear(&mut next);
    }
    out[at..].copy_from_slice(&v[..all - at]);
    clear(&mut v);
}

/// 1 KiB of its memory.
type Block = [u64; 128];
/// A lane is filled in four stretches, and between one and the next all the lanes wait for each other.
const SLICES: usize = 4;

/// What a hash costs, on purpose.
#[derive(Clone, Copy)]
pub struct Cost {
    /// KiB.
    pub memory: u32,
    pub rounds: u32,
    pub lanes: u32,
}

/// False: numbers that can't be, or there wasn't so much memory. Who asks looks first at whether they are sensible.
pub fn argon2id(out: &mut [u8], password: &[u8], salt: &[u8], cost: Cost) -> bool {
    hash(out, password, salt, [&[], &[]], cost)
}

/// `more`: the secret and the associated data of the specification.
fn hash(out: &mut [u8], password: &[u8], salt: &[u8], more: [&[u8]; 2], cost: Cost) -> bool {
    let lanes = cost.lanes as usize;
    if !(1..=64).contains(&lanes) || cost.rounds == 0 || out.len() < 4 || (cost.memory as usize) < 2 * SLICES * lanes {
        return false;
    }
    // How long each stretch is, and a lane.
    let stretch = cost.memory as usize / (SLICES * lanes);
    let (lane, total) = (stretch * SLICES, stretch * SLICES * lanes);
    let mut memory: Vec<Block> = Vec::new();
    if memory.try_reserve_exact(total).is_err() {
        return false;
    }
    memory.resize(total, [0; 128]);

    let mut seed = [0u8; 64];
    let mut start = Blake::new(64, 0);
    for number in [cost.lanes, out.len() as u32, cost.memory, cost.rounds, 0x13, 2] {
        start.feed(&number.to_le_bytes());
    }
    for part in [password, salt, more[0], more[1]] {
        start.feed(&(part.len() as u32).to_le_bytes());
        start.feed(part);
    }
    start.end(&mut seed);
    let mut bytes = [0u8; 1024];
    for l in 0..lanes {
        for at in 0..2 {
            long(&mut bytes, &[&seed, &(at as u32).to_le_bytes(), &(l as u32).to_le_bytes()]);
            for (word, bytes) in memory[l * lane + at].iter_mut().zip(bytes.as_chunks::<8>().0) {
                *word = u64::from_le_bytes(*bytes);
            }
        }
    }
    clear(&mut seed);

    for pass in 0..cost.rounds as usize {
        for slice in 0..SLICES {
            // (Of this slice each lane has its own stretch to write; what it reads of the others' is of the rest.)
            let (mut ours, mut done) = (Vec::with_capacity(lanes), Vec::with_capacity(lanes * SLICES));
            for (at, part) in memory.chunks_mut(stretch).enumerate() {
                if at % SLICES == slice {
                    ours.push(part);
                    done.push(&[][..]);
                } else {
                    done.push(&*part);
                }
            }
            let place = Place { pass, slice, lanes, stretch, total, rounds: cost.rounds };
            // ponytail: one lane after another. Each could be on a thread of its own here, if a hash ever takes too long.
            for (lane, own) in ours.into_iter().enumerate() {
                place.fill(lane, own, &done);
            }
        }
    }

    let mut last = [0u64; 128];
    for l in 0..lanes {
        last.iter_mut().zip(&memory[l * lane + lane - 1]).for_each(|(a, b)| *a ^= b);
    }
    for (bytes, word) in bytes.as_chunks_mut::<8>().0.iter_mut().zip(last) {
        *bytes = word.to_le_bytes();
    }
    long(out, &[&bytes]);
    clear(&mut bytes);
    clear(&mut last);
    memory.fill([0; 128]);
    black_box(&mut memory[..]);
    true
}

/// Which stretch is being filled.
struct Place {
    pass: usize,
    slice: usize,
    lanes: usize,
    stretch: usize,
    total: usize,
    rounds: u32,
}

impl Place {
    /// `own`: the stretch of this lane. `done`: all of them, lane by lane; empty, those of this slice.
    fn fill(&self, lane: usize, own: &mut [Block], done: &[&[Block]]) {
        let Place { pass, slice, stretch, .. } = *self;
        let mut work = [0u64; 256];
        // In the first half of the first pass, what is read doesn't depend on the password: nobody learns of it by how long it takes.
        let blind = pass == 0 && slice < 2;
        let mut ask: Block = [0; 128];
        for (word, n) in ask.iter_mut().zip([pass, lane, slice, self.total, self.rounds as usize, 2]) {
            *word = n as u64;
        }
        let mut told: Block = [0; 128];
        // (Its first two blocks were made of the password itself.)
        let from = if pass == 0 && slice == 0 { 2 } else { 0 };
        for at in from..stretch {
            if blind && (at == from || at % 128 == 0) {
                ask[6] = (at / 128 + 1) as u64;
                let mut half = [0; 128];
                mix(&[0; 128], &ask, &mut half, false, &mut work);
                mix(&[0; 128], &half, &mut told, false, &mut work);
            }
            let (before, rest) = own.split_at_mut(at);
            let last = match before.last() {
                Some(last) => last,
                None => &done[lane * SLICES + (slice + SLICES - 1) % SLICES][stretch - 1],
            };
            let j = if blind { told[at % 128] } else { last[0] };
            let theirs = if pass == 0 && slice == 0 { lane } else { (j >> 32) as usize % self.lanes };
            // How many blocks may be read: those of the other slices there are, and of ours what is written.
            let whole = if pass == 0 { slice } else { SLICES - 1 } * stretch;
            let many = if theirs == lane { whole + at - 1 } else { whole - usize::from(at == 0) };
            let j1 = j & 0xffff_ffff;
            let back = (many as u64 * ((j1 * j1) >> 32)) >> 32;
            let first = if pass == 0 { 0 } else { (slice + 1) % SLICES * stretch };
            let block = (first + many - 1 - back as usize) % (stretch * SLICES);
            let read = if block / stretch == slice { &before[block % stretch] } else { &done[theirs * SLICES + block / stretch][block % stretch] };
            mix(last, read, &mut rest[0], pass > 0, &mut work);
        }
        clear(&mut work);
    }
}

/// G: two blocks into one. `over`: what was there is mixed in too.
fn mix(x: &Block, y: &Block, out: &mut Block, over: bool, work: &mut [u64; 256]) {
    let (r, q) = work.split_at_mut(128);
    for k in 0..128 {
        r[k] = x[k] ^ y[k];
        q[k] = r[k];
    }
    let (Some(q), Some(r)) = (q.first_chunk_mut::<128>(), r.first_chunk::<128>()) else { return };
    for row in 0..8 {
        turn(q, row * 16, 2);
    }
    for column in 0..8 {
        turn(q, column * 2, 16);
    }
    for k in 0..128 {
        out[k] = q[k] ^ r[k] ^ if over { out[k] } else { 0 };
    }
}

/// P: eight pairs of words, the first at `from` and each `step` after the one before.
#[inline(always)]
fn turn(all: &mut Block, from: usize, step: usize) {
    let mut v = [0u64; 16];
    for k in 0..8 {
        v[k * 2] = all[(from + k * step) & 127];
        v[k * 2 + 1] = all[(from + k * step + 1) & 127];
    }
    for [a, b, c, d] in MIXES {
        let times = |a: u64, b: u64| a.wrapping_add(b).wrapping_add((a & 0xffff_ffff).wrapping_mul(b & 0xffff_ffff).wrapping_mul(2));
        v[a] = times(v[a], v[b]);
        v[d] = (v[d] ^ v[a]).rotate_right(32);
        v[c] = times(v[c], v[d]);
        v[b] = (v[b] ^ v[c]).rotate_right(24);
        v[a] = times(v[a], v[b]);
        v[d] = (v[d] ^ v[a]).rotate_right(16);
        v[c] = times(v[c], v[d]);
        v[b] = (v[b] ^ v[c]).rotate_right(63);
    }
    for k in 0..8 {
        all[(from + k * step) & 127] = v[k * 2];
        all[(from + k * step + 1) & 127] = v[k * 2 + 1];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(text: &str) -> Vec<u8> {
        let text: Vec<u8> = text.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
        text.chunks(2).map(|two| u8::from_str_radix(std::str::from_utf8(two).unwrap(), 16).unwrap()).collect()
    }

    #[test]
    fn blake2b_of_abc_is_the_one_of_rfc_7693() {
        let mut out = [0; 64];
        blake2b(&mut out, &[b"a", b"", b"bc"]);
        assert_eq!(out[..], hex("BA80A53F981C4D0D6A2797B69F12F6E94C212F14685AC4B74B12BB6FDBFFA2D17D87C5392AAB792DC252D5DE4533CC9518D38AA8DBF1925AB92386EDD4009923"));
    }

    /// Its appendix E: every size about the edges of a block, with a key and with none, all in one hash.
    #[test]
    fn blake2b_passes_the_self_test_of_rfc_7693() {
        let made = |long: usize, seed: u32| {
            let (mut a, mut b) = (0xDEAD_4BADu32.wrapping_mul(seed), 1u32);
            let next = |_| {
                let t = a.wrapping_add(b);
                (a, b) = (b, t);
                (t >> 24) as u8
            };
            (0..long).map(next).collect::<Vec<u8>>()
        };
        let mut all = Blake::new(32, 0);
        for size in [20, 32, 48, 64] {
            for long in [0, 3, 128, 129, 255, 1024] {
                let of = made(long, long as u32);
                let mut out = vec![0; size];
                blake2b(&mut out, &[&of]);
                all.feed(&out);
                let mut key = made(size, size as u32);
                key.resize(128, 0);
                let mut keyed = Blake::new(size, size);
                keyed.feed(&key);
                keyed.feed(&of);
                keyed.end(&mut out);
                all.feed(&out);
            }
        }
        let mut out = [0; 32];
        all.end(&mut out);
        assert_eq!(out[..], hex("C23A7800D98123BD10F506C61E29DA5603D763B8BBAD2E737F5E765A7BCCD475"));
    }

    #[test]
    fn argon2id_is_the_one_of_rfc_9106() {
        let mut out = [0; 32];
        assert!(hash(&mut out, &[1; 32], &[2; 16], [&[3; 8], &[4; 12]], Cost { memory: 32, rounds: 3, lanes: 4 }));
        assert_eq!(out[..], hex("0d640df58d78766c08c037a34a8b53c9d01ef0452d75b65eb52520e96b01e659"));
    }

    /// The RFC's is of 32 KiB, too little for a stretch to be longer than the 128 numbers that are made at once. These are OpenSSL's, of the sizes
    /// that a vault has. (And one whose memory isn't a whole number of stretches.)
    #[test]
    fn argon2id_is_the_one_of_openssl() {
        const SALT: &[u8] = b"0123456789abcdef";
        let of = |password: &str, salt: &[u8], [memory, rounds, lanes]: [u32; 3], is: &str| {
            let is = hex(is);
            let mut out = vec![0; is.len()];
            assert!(argon2id(&mut out, password.as_bytes(), salt, Cost { memory, rounds, lanes }));
            assert_eq!(out, is, "{memory} {rounds} {lanes}");
        };
        of("made up", SALT, [4096, 2, 1], "3c3487207eed99d58b13d9b21e888ae6608235444178abab23254b2ca6d2af1b");
        of("made up", SALT, [16_384, 2, 4], "fc769ccdb5a2ad6d8193a20504c4120d68b0853d98331ea3be07f481dd4259b4");
        of("contraseña ñ 密码", &SALT.repeat(2), [5003, 3, 3], "5e76070efdec051ceb99366f1ecaeaa5a5343f6664d970ccf5a2a6eed6d2e873");
        of("made up", SALT, [8192, 5, 2], "fa021cf0ffa6a5d7535e72540405a27a273c57d83608ab444982bbe5db51a0cfcf15670564ec603943a5019dccd1c0a99297de0ddb1025d40f121560b1143fee");
        of(&"long".repeat(100), SALT, [2048, 1, 16], "649edf7f1e55ba01d98161f18b1dc942472716be79996f1f5bf6510758de684d383e5ec028fcbaf501a6f6b005c28ca8aaaab8abe3d071e006d9c1319ba7432b30e33b435520739075e27a4b362f13d2");
    }

    #[test]
    fn numbers_that_can_not_be_are_no_hash() {
        for (memory, rounds, lanes) in [(0, 1, 1), (7, 1, 1), (64, 0, 1), (64, 1, 0), (64, 1, 65), (31, 1, 4), (u32::MAX, 1, 0)] {
            assert!(!argon2id(&mut [0; 32], b"p", b"somesalt", Cost { memory, rounds, lanes }), "{memory} {rounds} {lanes}");
        }
        assert!(argon2id(&mut [0; 32], b"", b"", Cost { memory: 8, rounds: 1, lanes: 1 }));
    }

    /// `cargo test --release -p lumbak-core argon -- --nocapture` says what one costs.
    #[test]
    fn what_one_costs() {
        let cost = if cfg!(debug_assertions) { Cost { memory: 1024, rounds: 1, lanes: 4 } } else { Cost { memory: 64 * 1024, rounds: 3, lanes: 4 } };
        let since = std::time::Instant::now();
        assert!(argon2id(&mut [0; 32], b"made up", b"somebody@example.com", cost));
        println!("Argon2id, {} KiB, {} rounds, {} lanes: {:?}", cost.memory, cost.rounds, cost.lanes, since.elapsed());
    }
}
