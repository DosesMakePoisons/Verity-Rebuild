//! SHA-256 compression and final padding for Record seals.
//! Used by: part heads, part bodies and asset verification.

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

#[allow(
    clippy::many_single_char_names,
    reason = "FIPS 180-4 uses a through h for the eight working words."
)]
fn compress(state: &mut [u32; 8], block: &[u8; 64]) {
    let mut schedule = [0_u32; 16];
    for (word, bytes) in schedule.iter_mut().zip(block.as_chunks::<4>().0) {
        *word = u32::from_be_bytes(*bytes);
    }
    let mut working_state = *state;
    for (index, constant) in ROUND.into_iter().enumerate() {
        let [a, b, c, d, e, f, g, h] = working_state;
        let word = schedule_word(&schedule, index);
        schedule.rotate_left(1);
        if let Some(last) = schedule.last_mut() {
            *last = word;
        }
        // Where e is set, switch from g to f. For majority, switch from b
        // only where both of the other words differ from b.
        let choose = g ^ (e & (f ^ g));
        let majority = b ^ ((a ^ b) & (c ^ b));
        let upper = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
        let lower = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
        let first = h
            .wrapping_add(upper)
            .wrapping_add(choose)
            .wrapping_add(constant)
            .wrapping_add(word);
        working_state = [
            first.wrapping_add(lower).wrapping_add(majority),
            a,
            b,
            c,
            d.wrapping_add(first),
            e,
            f,
            g,
        ];
    }
    for (sum, word) in state.iter_mut().zip(working_state) {
        *sum = sum.wrapping_add(word);
    }
}
fn schedule_word(schedule: &[u32; 16], index: usize) -> u32 {
    let [
        old,
        second,
        _,
        _,
        _,
        _,
        _,
        _,
        _,
        ninth,
        _,
        _,
        _,
        _,
        fourteenth,
        _,
    ] = *schedule;
    if index < 16 {
        return old;
    }
    let sigma0 = second.rotate_right(7) ^ second.rotate_right(18) ^ (second >> 3);
    let sigma1 = fourteenth.rotate_right(17) ^ fourteenth.rotate_right(19) ^ (fourteenth >> 10);
    old.wrapping_add(sigma0)
        .wrapping_add(ninth)
        .wrapping_add(sigma1)
}
/// Computes the 32 SHA-256 bytes of the exact input.
/// Used by: `wire::append_part`, `Walk::metadata_part`.
pub fn fingerprint(bytes: &[u8]) -> [u8; 32] {
    let mut state = INITIAL;
    let (blocks, tail) = bytes.as_chunks::<64>();
    for block in blocks {
        compress(&mut state, block);
    }
    finish(state, tail, u64::try_from(bytes.len()).unwrap_or(u64::MAX))
}
pub(crate) const ASSET_CHUNK: usize = 8192;

pub(crate) fn asset_fingerprints(
    input: &mut impl std::io::Read,
    length: u64,
) -> std::io::Result<([u8; 32], Vec<[u8; 32]>)> {
    let mut state = INITIAL;
    let mut buffer = [0; ASSET_CHUNK];
    let mut chunks = Vec::new();
    for offset in (0..length).step_by(ASSET_CHUNK) {
        let take = length
            .saturating_sub(offset)
            .min(crate::wire::size(ASSET_CHUNK));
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
fn finish(mut state: [u32; 8], tail: &[u8], length: u64) -> [u8; 32] {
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
    let mut digest = [0; 32];
    for (target, word) in digest.as_chunks_mut::<4>().0.iter_mut().zip(state) {
        target.copy_from_slice(&word.to_be_bytes());
    }
    digest
}
