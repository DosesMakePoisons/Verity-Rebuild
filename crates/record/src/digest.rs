//! SHA-256 compression and final padding for Record seals.
//! Used by: part heads, part bodies and asset verification.

/// Sea 4 fixes the size of every SHA-256 result, including seals and asset hashes.
pub(crate) const FINGERPRINT_BYTES: usize = 32;
pub(crate) type Fingerprint = [u8; FINGERPRINT_BYTES];

const INITIAL: [u32; 8] = [
    0x6a09_e667,
    0xbb67_ae85,
    0x3c6e_f372,
    0xa54f_f53a,
    0x510e_527f,
    0x9b05_688c,
    0x1f83_d9ab,
    0x5be0_cd19,
];
const ROUND: [u32; 64] = [
    0x428a_2f98,
    0x7137_4491,
    0xb5c0_fbcf,
    0xe9b5_dba5,
    0x3956_c25b,
    0x59f1_11f1,
    0x923f_82a4,
    0xab1c_5ed5,
    0xd807_aa98,
    0x1283_5b01,
    0x2431_85be,
    0x550c_7dc3,
    0x72be_5d74,
    0x80de_b1fe,
    0x9bdc_06a7,
    0xc19b_f174,
    0xe49b_69c1,
    0xefbe_4786,
    0x0fc1_9dc6,
    0x240c_a1cc,
    0x2de9_2c6f,
    0x4a74_84aa,
    0x5cb0_a9dc,
    0x76f9_88da,
    0x983e_5152,
    0xa831_c66d,
    0xb003_27c8,
    0xbf59_7fc7,
    0xc6e0_0bf3,
    0xd5a7_9147,
    0x06ca_6351,
    0x1429_2967,
    0x27b7_0a85,
    0x2e1b_2138,
    0x4d2c_6dfc,
    0x5338_0d13,
    0x650a_7354,
    0x766a_0abb,
    0x81c2_c92e,
    0x9272_2c85,
    0xa2bf_e8a1,
    0xa81a_664b,
    0xc24b_8b70,
    0xc76c_51a3,
    0xd192_e819,
    0xd699_0624,
    0xf40e_3585,
    0x106a_a070,
    0x19a4_c116,
    0x1e37_6c08,
    0x2748_774c,
    0x34b0_bcb5,
    0x391c_0cb3,
    0x4ed8_aa4a,
    0x5b9c_ca4f,
    0x682e_6ff3,
    0x748f_82ee,
    0x78a5_636f,
    0x84c8_7814,
    0x8cc7_0208,
    0x90be_fffa,
    0xa450_6ceb,
    0xbef9_a3f7,
    0xc671_78f2,
];

/// Works one 64-byte block into the state (FIPS 180-4, section 6.2.2).
///
/// The 64 rounds are taken in four groups of sixteen. The block's own sixteen words drive the
/// first group. Each later group is driven by the next sixteen words of the message schedule,
/// which are worked from the sixteen before them, so only sixteen words are ever held.
/// Used by: `fingerprint`, `asset_fingerprints`, `finish`.
fn compress(state: &mut [u32; 8], block: &[u8; 64]) {
    let mut words = [0_u32; 16];
    for (word, bytes) in words.iter_mut().zip(block.as_chunks::<4>().0) {
        *word = u32::from_be_bytes(*bytes);
    }
    let mut working = *state;
    for (group, constants) in ROUND.as_chunks::<16>().0.iter().enumerate() {
        if group > 0 {
            words = next_sixteen(words);
        }
        working = sixteen_rounds(working, &words, constants);
    }
    for (sum, word) in state.iter_mut().zip(working) {
        *sum = sum.wrapping_add(word);
    }
}

/// Sixteen rounds of the compression, one for each word with its round constant.
/// Used by: `compress`.
fn sixteen_rounds(mut working: [u32; 8], words: &[u32; 16], constants: &[u32; 16]) -> [u32; 8] {
    for (word, constant) in words.iter().zip(constants) {
        let [
            word_a,
            word_b,
            word_c,
            word_d,
            word_e,
            word_f,
            word_g,
            word_h,
        ] = working;
        let choose = word_g ^ (word_e & (word_f ^ word_g));
        let majority = word_b ^ ((word_a ^ word_b) & (word_c ^ word_b));
        let upper = word_e.rotate_right(6) ^ word_e.rotate_right(11) ^ word_e.rotate_right(25);
        let lower = word_a.rotate_right(2) ^ word_a.rotate_right(13) ^ word_a.rotate_right(22);
        let first = word_h
            .wrapping_add(upper)
            .wrapping_add(choose)
            .wrapping_add(*constant)
            .wrapping_add(*word);
        working = [
            first.wrapping_add(lower).wrapping_add(majority),
            word_a,
            word_b,
            word_c,
            word_d.wrapping_add(first),
            word_e,
            word_f,
            word_g,
        ];
    }
    working
}

/// The next sixteen words of the message schedule, from the sixteen before them.
///
/// Each new word is made from the words 16, 15, 7 and 2 places before it. From the third new
/// word on, the word 2 places before is itself new; from the eighth on, so is the word 7
/// places before; and for the last, so is the word 15 places before. Writing the sixteen out
/// keeps every word in a named place, with no index that could be out of range.
/// Used by: `compress`.
#[allow(
    clippy::similar_names,
    reason = "The sixteen earlier words and the sixteen new ones are numbered by place."
)]
fn next_sixteen(earlier: [u32; 16]) -> [u32; 16] {
    let [
        w0,
        w1,
        w2,
        w3,
        w4,
        w5,
        w6,
        w7,
        w8,
        w9,
        w10,
        w11,
        w12,
        w13,
        w14,
        w15,
    ] = earlier;
    let n0 = schedule_word(w0, w1, w9, w14);
    let n1 = schedule_word(w1, w2, w10, w15);
    let n2 = schedule_word(w2, w3, w11, n0);
    let n3 = schedule_word(w3, w4, w12, n1);
    let n4 = schedule_word(w4, w5, w13, n2);
    let n5 = schedule_word(w5, w6, w14, n3);
    let n6 = schedule_word(w6, w7, w15, n4);
    let n7 = schedule_word(w7, w8, n0, n5);
    let n8 = schedule_word(w8, w9, n1, n6);
    let n9 = schedule_word(w9, w10, n2, n7);
    let n10 = schedule_word(w10, w11, n3, n8);
    let n11 = schedule_word(w11, w12, n4, n9);
    let n12 = schedule_word(w12, w13, n5, n10);
    let n13 = schedule_word(w13, w14, n6, n11);
    let n14 = schedule_word(w14, w15, n7, n12);
    let n15 = schedule_word(w15, n0, n8, n13);
    [
        n0, n1, n2, n3, n4, n5, n6, n7, n8, n9, n10, n11, n12, n13, n14, n15,
    ]
}

/// One word of the message schedule, from the words 16, 15, 7 and 2 places before it, in
/// that order (FIPS 180-4, section 6.2.2, step 1).
/// Used by: `next_sixteen`.
fn schedule_word(
    sixteen_before: u32,
    fifteen_before: u32,
    seven_before: u32,
    two_before: u32,
) -> u32 {
    let sigma0 =
        fifteen_before.rotate_right(7) ^ fifteen_before.rotate_right(18) ^ (fifteen_before >> 3);
    let sigma1 = two_before.rotate_right(17) ^ two_before.rotate_right(19) ^ (two_before >> 10);
    sixteen_before
        .wrapping_add(sigma0)
        .wrapping_add(seven_before)
        .wrapping_add(sigma1)
}
/// Computes the 32 SHA-256 bytes of the exact input.
/// Used by: `wire::append_part`, `parts::read_candidate`, `AssetBytes::read`.
pub fn fingerprint(bytes: &[u8]) -> Fingerprint {
    let mut state = INITIAL;
    let (blocks, tail) = bytes.as_chunks::<64>();
    for block in blocks {
        compress(&mut state, block);
    }
    finish(state, tail, u64::try_from(bytes.len()).unwrap_or(u64::MAX))
}
pub(crate) const ASSET_CHUNK: usize = 8192;

/// Read exactly the declared body once. Return its seal and the hashes needed to check each
/// chunk again during delivery. A short read fails the whole lookup.
/// Used by: `wire::verified_copy`.
pub(crate) fn asset_fingerprints(
    input: &mut impl std::io::Read,
    length: u64,
) -> std::io::Result<(Fingerprint, Vec<Fingerprint>)> {
    let mut state = INITIAL;
    let mut buffer = [0; ASSET_CHUNK];
    let mut chunks = Vec::new();
    for offset in (0..length).step_by(ASSET_CHUNK) {
        let take = length
            .saturating_sub(offset)
            .min(crate::wire::to_count(ASSET_CHUNK));
        let amount = usize::try_from(take).map_err(std::io::Error::other)?;
        let bytes = buffer
            .get_mut(..amount)
            .ok_or(std::io::ErrorKind::InvalidData)?;
        input.read_exact(bytes)?;
        chunks.push(fingerprint(bytes));
        let (blocks, tail) = bytes.as_chunks::<64>();
        for block in blocks {
            compress(&mut state, block);
        }
        // All full chunks are SHA block aligned. Only the final chunk can have a tail.
        if !tail.is_empty() {
            return Ok((finish(state, tail, length), chunks));
        }
    }
    Ok((finish(state, &[], length), chunks))
}
/// Pad the remaining bytes with the bit length of the whole message and return the big-endian
/// SHA-256 digest.
/// Used by: `fingerprint`, `asset_fingerprints`.
fn finish(mut state: [u32; 8], tail: &[u8], length: u64) -> Fingerprint {
    let mut final_block = [0_u8; 64];
    for (target, byte) in final_block
        .iter_mut()
        .zip(tail.iter().copied().chain([0x80]))
    {
        *target = byte;
    }
    if tail.len() >= 56 {
        compress(&mut state, &final_block);
        final_block.fill(0);
    }
    for (target, byte) in final_block
        .iter_mut()
        .rev()
        .zip(length.wrapping_mul(8).to_le_bytes())
    {
        *target = byte;
    }
    compress(&mut state, &final_block);
    let mut digest = [0; FINGERPRINT_BYTES];
    for (target, word) in digest.as_chunks_mut::<4>().0.iter_mut().zip(state) {
        target.copy_from_slice(&word.to_be_bytes());
    }
    digest
}

/// Reuse compressed SHA-256 blocks for append-only magazine writes.
#[derive(Clone)]
pub(crate) struct Prefix {
    state: [u32; 8],
    tail: Vec<u8>,
    length: u64,
}
impl Prefix {
    pub(crate) fn new() -> Self {
        Self {
            state: INITIAL,
            tail: Vec::new(),
            length: 0,
        }
    }
    pub(crate) fn extend(&mut self, bytes: &[u8]) {
        self.length = self.length.wrapping_add(crate::wire::to_count(bytes.len()));
        let mut input = std::mem::take(&mut self.tail);
        input.extend_from_slice(bytes);
        let (blocks, tail) = input.as_chunks::<64>();
        for block in blocks {
            compress(&mut self.state, block);
        }
        self.tail = tail.to_vec();
    }
    pub(crate) fn seal(&self) -> Fingerprint {
        finish(self.state, &self.tail, self.length)
    }
}
