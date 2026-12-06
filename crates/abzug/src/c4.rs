//! C4 id of a byte string (SHA-512, written in base 58), the hash the ASC MHL chain file
//! holds for each generation. Built here: `deny.toml` says "in doubt: build it ourselves",
//! and it is the only use of SHA-512 in the program.

const BLOCK: usize = 128;
const LENGTH_BYTES: usize = 16;
const DIGEST_BYTES: usize = 64;
const ID_LEN: usize = 90;
const PREFIX: &str = "c4";
const BASE: u32 = 58;
const ZERO_DIGIT: char = '1';
/// Digits of the C4 alphabet: base 58 without `0`, `O`, `I` and `l`.
const ALPHABET: &[u8; 58] = b"123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";

/// Start state of SHA-512: fractions of the square roots of the first 8 primes.
const H0: [u64; 8] = [
    0x6a09e667f3bcc908,
    0xbb67ae8584caa73b,
    0x3c6ef372fe94f82b,
    0xa54ff53a5f1d36f1,
    0x510e527fade682d1,
    0x9b05688c2b3e6c1f,
    0x1f83d9abfb41bd6b,
    0x5be0cd19137e2179,
];

/// Round constants: fractions of the cube roots of the first 80 primes.
#[rustfmt::skip]
const K: [u64; 80] = [
    0x428a2f98d728ae22, 0x7137449123ef65cd, 0xb5c0fbcfec4d3b2f,
    0xe9b5dba58189dbbc, 0x3956c25bf348b538, 0x59f111f1b605d019,
    0x923f82a4af194f9b, 0xab1c5ed5da6d8118, 0xd807aa98a3030242,
    0x12835b0145706fbe, 0x243185be4ee4b28c, 0x550c7dc3d5ffb4e2,
    0x72be5d74f27b896f, 0x80deb1fe3b1696b1, 0x9bdc06a725c71235,
    0xc19bf174cf692694, 0xe49b69c19ef14ad2, 0xefbe4786384f25e3,
    0x0fc19dc68b8cd5b5, 0x240ca1cc77ac9c65, 0x2de92c6f592b0275,
    0x4a7484aa6ea6e483, 0x5cb0a9dcbd41fbd4, 0x76f988da831153b5,
    0x983e5152ee66dfab, 0xa831c66d2db43210, 0xb00327c898fb213f,
    0xbf597fc7beef0ee4, 0xc6e00bf33da88fc2, 0xd5a79147930aa725,
    0x06ca6351e003826f, 0x142929670a0e6e70, 0x27b70a8546d22ffc,
    0x2e1b21385c26c926, 0x4d2c6dfc5ac42aed, 0x53380d139d95b3df,
    0x650a73548baf63de, 0x766a0abb3c77b2a8, 0x81c2c92e47edaee6,
    0x92722c851482353b, 0xa2bfe8a14cf10364, 0xa81a664bbc423001,
    0xc24b8b70d0f89791, 0xc76c51a30654be30, 0xd192e819d6ef5218,
    0xd69906245565a910, 0xf40e35855771202a, 0x106aa07032bbd1b8,
    0x19a4c116b8d2d0c8, 0x1e376c085141ab53, 0x2748774cdf8eeb99,
    0x34b0bcb5e19b48a8, 0x391c0cb3c5c95a63, 0x4ed8aa4ae3418acb,
    0x5b9cca4f7763e373, 0x682e6ff3d6b2b8a3, 0x748f82ee5defb2fc,
    0x78a5636f43172f60, 0x84c87814a1f0ab72, 0x8cc702081a6439ec,
    0x90befffa23631e28, 0xa4506cebde82bde9, 0xbef9a3f7b2c67915,
    0xc67178f2e372532b, 0xca273eceea26619c, 0xd186b8c721c0c207,
    0xeada7dd6cde0eb1e, 0xf57d4f7fee6ed178, 0x06f067aa72176fba,
    0x0a637dc5a2c898a6, 0x113f9804bef90dae, 0x1b710b35131c471b,
    0x28db77f523047d84, 0x32caab7b40c72493, 0x3c9ebe0a15c9bebc,
    0x431d67c49c100d4c, 0x4cc5d4becb3e42b6, 0x597f299cfc657e2a,
    0x5fcb6fab3ad6faec, 0x6c44198c4a475817,
];

/// The message, then `0x80`, zeros and its bit length, a multiple of the block size.
fn padded(data: &[u8]) -> Vec<u8> {
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % BLOCK != BLOCK - LENGTH_BYTES {
        msg.push(0);
    }
    let bits = (data.len() as u128) * 8;
    msg.extend_from_slice(&bits.to_be_bytes());
    msg
}

/// Mixes one 128-byte block into the state.
fn compress(state: &mut [u64; 8], block: &[u8; BLOCK]) {
    let mut w = [0u64; 80];
    for (slot, word) in w.iter_mut().zip(block.as_chunks::<8>().0) {
        *slot = u64::from_be_bytes(*word);
    }
    for i in 16..80 {
        let s0 = w[i - 15].rotate_right(1) ^ w[i - 15].rotate_right(8) ^ (w[i - 15] >> 7);
        let s1 = w[i - 2].rotate_right(19) ^ w[i - 2].rotate_right(61) ^ (w[i - 2] >> 6);
        w[i] = w[i - 16]
            .wrapping_add(s0)
            .wrapping_add(w[i - 7])
            .wrapping_add(s1);
    }

    let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = *state;
    for i in 0..80 {
        let s1 = e.rotate_right(14) ^ e.rotate_right(18) ^ e.rotate_right(41);
        let choose = (e & f) ^ (!e & g);
        let t1 = h
            .wrapping_add(s1)
            .wrapping_add(choose)
            .wrapping_add(K[i])
            .wrapping_add(w[i]);
        let s0 = a.rotate_right(28) ^ a.rotate_right(34) ^ a.rotate_right(39);
        let majority = (a & b) ^ (a & c) ^ (b & c);
        let t2 = s0.wrapping_add(majority);
        h = g;
        g = f;
        f = e;
        e = d.wrapping_add(t1);
        d = c;
        c = b;
        b = a;
        a = t1.wrapping_add(t2);
    }
    for (slot, add) in state.iter_mut().zip([a, b, c, d, e, f, g, h]) {
        *slot = slot.wrapping_add(add);
    }
}

fn sha512(data: &[u8]) -> [u8; DIGEST_BYTES] {
    let mut state = H0;
    for block in padded(data).as_chunks::<BLOCK>().0 {
        compress(&mut state, block);
    }
    let mut digest = [0u8; DIGEST_BYTES];
    for (out, word) in digest.as_chunks_mut::<8>().0.iter_mut().zip(state) {
        *out = word.to_be_bytes();
    }
    digest
}

/// The C4 id of `data`: `c4` and 88 base 58 digits (`1` is zero), 90 characters.
///
/// ```text
/// sha512(data) = 64 bytes, read as one big number, divided by 58 again and again;
/// the remainders, last first, are the digits.
/// ```
pub(crate) fn c4_id(data: &[u8]) -> String {
    let mut number = sha512(data).to_vec();
    let mut digits = Vec::with_capacity(ID_LEN);
    while number.iter().any(|&b| b != 0) {
        let mut rest = 0u32;
        for byte in number.iter_mut() {
            let current = (rest << 8) | u32::from(*byte);
            *byte = (current / BASE) as u8;
            rest = current % BASE;
        }
        digits.push(char::from(ALPHABET[rest as usize]));
    }
    let pad = ID_LEN - PREFIX.len() - digits.len();
    let mut id = String::from(PREFIX);
    id.extend(std::iter::repeat_n(ZERO_DIGIT, pad));
    id.extend(digits.iter().rev());
    id
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The first generation of the ASC MHL repository's example and the C4 its chain file
    /// holds for it (examples/scenarios/Output/scenario_02).
    #[test]
    fn matches_the_reference_chain_hash() {
        let mhl = include_bytes!("../tests/fixtures/ref-0001.mhl");
        assert_eq!(
            c4_id(mhl),
            "c43qQABrjeiU3kteaNFtgwufQRLKxgMJEZfNSj6LcZ8fKwB568U8As9eScRsnb64NfqiAYzjNUXs81tAxPB77PUThb"
        );
    }

    /// Empty input and a message that needs a second padding block.
    #[test]
    fn sha512_known_answers() {
        let hex = |d: [u8; DIGEST_BYTES]| d.iter().map(|b| format!("{b:02x}")).collect::<String>();
        assert!(hex(sha512(b"")).starts_with("cf83e1357eefb8bdf1542850d66d8007"));
        assert!(hex(sha512(b"abc")).starts_with("ddaf35a193617abacc417349ae204131"));
        let long = [b'a'; 112];
        assert!(hex(sha512(&long)).starts_with("c01d080efd492776a1c43bd23dd99d0a"));
    }
}
