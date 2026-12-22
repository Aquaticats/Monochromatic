//! What:
//!  A self-contained SHA-256 digest for the campaign key.
//! Why:
//!  The crate's declared dependencies hold no hash library,
//!  and campaign evidence directory names must match the TypeScript key byte for byte.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { createHash } from 'node:crypto';
//! // createHash('sha256').update(text).digest('hex');
//! ```

/// What:
///  `ROUND_CONSTANTS` holds the sixty-four SHA-256 round constants.
///       `[u32; 64]` is a fixed-size array (siblings `Vec<u32>` and `&[u32]`);
///  the count is fixed by the algorithm,
///  so no heap allocation is needed.
/// Why:
///  Each compression round adds one constant from the standard.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const K = [0x428a2f98, ...];
/// ```
const ROUND_CONSTANTS: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
    0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
    0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
    0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
    0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
    0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
    0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
    0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
    0xc67178f2,
];

/// What:
///  `INITIAL_STATE` holds the eight starting hash words of SHA-256.
///       `[u32; 8]` is a fixed-size array (siblings `Vec<u32>` and `&[u32]`);
///  the algorithm fixes the count.
/// Why:
///  The digest starts from these standard constants before compressing the message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const H = [0x6a09e667, 0xbb67ae85, ...];
/// ```
const INITIAL_STATE: [u32; 8] = [
    0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
    0x5be0cd19,
];

/// What:
///  `BLOCK_BYTES` is the number of input bytes one SHA-256 compression block holds.
///       `usize` is the byte-length type every Rust slice uses (siblings `u32`,
///  `u64`).
/// Why:
///  Padded input is split into complete blocks of this size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BLOCK_BYTES = 64;
/// ```
const BLOCK_BYTES: usize = 64;

/// What:
///  `BITS_PER_BYTE` is the number of bits one input byte contributes to the length field.
///       `u64` is wide enough to hold the bit length of any message this process can hold (siblings `u32`,
///  `usize`).
/// Why:
///  SHA-256 appends the message length in bits as a 64-bit big-endian number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BITS_PER_BYTE = 8n;
/// ```
const BITS_PER_BYTE: u64 = 8;

/// What:
///  `rotate_right` rotates the bits of a 32-bit word to the right by `amount` places.
///       `u32` is the width of a SHA-256 hash word (siblings `u64`,
///  `usize`).
/// Why:
///  The sigma and capital-sigma functions mix words with right rotations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ((word >>> amount) | (word << (32 - amount))) >>> 0;
/// ```
fn rotate_right(word: u32, amount: u32) -> u32 {
    // What: `u32::rotate_right` performs one rotate without a shift-width trap.
    // Why:  The algorithm calls this mixing step every round.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return ((word >>> amount) | (word << (32 - amount))) >>> 0;
    // ```
    return word.rotate_right(amount);
}

/// What:
///  `small_sigma_zero` mixes one scheduled word for rounds sixteen through sixty-three.
/// Why:
///  The message schedule spreads earlier word differences into later rounds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sigma0(x: number): number { return rotr(x, 7) ^ rotr(x, 18) ^ (x >>> 3); }
/// ```
fn small_sigma_zero(word: u32) -> u32 {
    // What: Combine two right rotations and one logical right shift.
    // Why:  This is the lowercase sigma zero of the standard.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return rotr(x, 7) ^ rotr(x, 18) ^ (x >>> 3);
    // ```
    return rotate_right(word, 7) ^ rotate_right(word, 18) ^ (word >> 3);
}

/// What:
///  `small_sigma_one` mixes the second scheduled word for rounds sixteen through sixty-three.
/// Why:
///  The message schedule spreads earlier word differences into later rounds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sigma1(x: number): number { return rotr(x, 17) ^ rotr(x, 19) ^ (x >>> 10); }
/// ```
fn small_sigma_one(word: u32) -> u32 {
    // What: Combine two right rotations and one logical right shift.
    // Why:  This is the lowercase sigma one of the standard.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return rotr(x, 17) ^ rotr(x, 19) ^ (x >>> 10);
    // ```
    return rotate_right(word, 17) ^ rotate_right(word, 19) ^ (word >> 10);
}

/// What:
///  `big_sigma_zero` mixes the first hash word inside one compression round.
/// Why:
///  The compression round depends on the current hash state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function Sigma0(x: number): number { return rotr(x, 2) ^ rotr(x, 13) ^ rotr(x, 22); }
/// ```
fn big_sigma_zero(word: u32) -> u32 {
    // What: Combine three right rotations of the current word.
    // Why:  This is the uppercase sigma zero of the standard.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return rotr(x, 2) ^ rotr(x, 13) ^ rotr(x, 22);
    // ```
    return rotate_right(word, 2) ^ rotate_right(word, 13) ^ rotate_right(word, 22);
}

/// What:
///  `big_sigma_one` mixes the eighth hash word inside one compression round.
/// Why:
///  The compression round depends on the current hash state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function Sigma1(x: number): number { return rotr(x, 6) ^ rotr(x, 11) ^ rotr(x, 25); }
/// ```
fn big_sigma_one(word: u32) -> u32 {
    // What: Combine three right rotations of the current word.
    // Why:  This is the uppercase sigma one of the standard.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return rotr(x, 6) ^ rotr(x, 11) ^ rotr(x, 25);
    // ```
    return rotate_right(word, 6) ^ rotate_right(word, 11) ^ rotate_right(word, 25);
}

/// What:
///  `compress_block` folds one 64-byte block into the eight-word hash state.
///       `&mut [u32; 8]` borrows the state for mutation (sibling `[u32; 8]` would move it),
///  and `&[u8; 64]` borrows the block read-only.
/// Why:
///  Every input block changes the running digest state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function compressBlock(state: Uint32Array, block: Uint8Array): void { ... }
/// ```
fn compress_block(
    state: &mut [u32; 8],
    block: &[u8; BLOCK_BYTES],
) {
    // What: `schedule` holds the sixty-four expanded message words for this block.
    // Why:  Rounds sixteen onward read words derived from earlier words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const w = new Uint32Array(64);
    // ```
    let mut schedule: [u32; 64] = [0; 64];
    // What: Fill the first sixteen schedule words from big-endian bytes of the block.
    // Why:  SHA-256 treats every four input bytes as one big-endian 32-bit word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let i = 0; i < 16; i++) w[i] = (block[4*i]<<24)|...;
    // ```
    let mut word_index: usize = 0;
    while word_index < 16 {
        let offset = word_index * 4;
        schedule[word_index] = u32::from_be_bytes([
            block[offset],
            block[offset + 1],
            block[offset + 2],
            block[offset + 3],
        ]);
        word_index += 1;
    }
    // What: Expand the schedule into the remaining forty-eight words.
    // Why:  Every round needs its own message word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let i = 16; i < 64; i++) w[i] = sigma1(w[i-2]) + w[i-7] + sigma0(w[i-15]) + w[i-16];
    // ```
    let mut expand_index: usize = 16;
    while expand_index < 64 {
        schedule[expand_index] = small_sigma_one(schedule[expand_index - 2])
            .wrapping_add(schedule[expand_index - 7])
            .wrapping_add(small_sigma_zero(schedule[expand_index - 15]))
            .wrapping_add(schedule[expand_index - 16]);
        expand_index += 1;
    }
    // What: Copy the eight state words into the round working variables.
    // Why:  The rounds update working variables before adding them back to the state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let [a, b, c, d, e, f, g, h] = state;
    // ```
    let mut working_a: u32 = state[0];
    let mut working_b: u32 = state[1];
    let mut working_c: u32 = state[2];
    let mut working_d: u32 = state[3];
    let mut working_e: u32 = state[4];
    let mut working_f: u32 = state[5];
    let mut working_g: u32 = state[6];
    let mut working_h: u32 = state[7];
    // What: Run all sixty-four compression rounds.
    // Why:  Each round mixes the message word and round constant into the state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let i = 0; i < 64; i++) { ... }
    // ```
    let mut round_index: usize = 0;
    while round_index < 64 {
        // What: `choice` selects bits from f or g according to e.
        // Why:  This is the round's choose function.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const ch = (e & f) ^ (~e & g);
        // ```
        let choice: u32 = (working_e & working_f) ^ (!working_e & working_g);
        // What: `majority` selects the majority bit of a, b and c.
        // Why:  This is the round's majority function.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const maj = (a & b) ^ (a & c) ^ (b & c);
        // ```
        let majority: u32 = (working_a & working_b)
            ^ (working_a & working_c)
            ^ (working_b & working_c);
        // What: `first_sum` combines h, Sigma1(e), choice, the round constant and message word.
        // Why:  The round adds this sum to d and e.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const temp1 = (h + Sigma1(e) + ch + K[i] + w[i]) >>> 0;
        // ```
        let first_sum: u32 = working_h
            .wrapping_add(big_sigma_one(working_e))
            .wrapping_add(choice)
            .wrapping_add(ROUND_CONSTANTS[round_index])
            .wrapping_add(schedule[round_index]);
        // What: `second_sum` combines Sigma0(a) and majority.
        // Why:  The round adds this sum to the new a.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const temp2 = (Sigma0(a) + maj) >>> 0;
        // ```
        let second_sum: u32 = big_sigma_zero(working_a).wrapping_add(majority);
        working_h = working_g;
        working_g = working_f;
        working_f = working_e;
        working_e = working_d.wrapping_add(first_sum);
        working_d = working_c;
        working_c = working_b;
        working_b = working_a;
        working_a = first_sum.wrapping_add(second_sum);
        round_index += 1;
    }
    // What: Add the working variables back into the state words.
    // Why:  The next block starts from this updated digest state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // state[0] = (state[0] + a) >>> 0; ...
    // ```
    state[0] = state[0].wrapping_add(working_a);
    state[1] = state[1].wrapping_add(working_b);
    state[2] = state[2].wrapping_add(working_c);
    state[3] = state[3].wrapping_add(working_d);
    state[4] = state[4].wrapping_add(working_e);
    state[5] = state[5].wrapping_add(working_f);
    state[6] = state[6].wrapping_add(working_g);
    state[7] = state[7].wrapping_add(working_h);
}

/// What:
///  `sha256_hex(bytes: &[u8]) -> String` returns the lowercase hexadecimal SHA-256 digest of a byte slice.
///       `&[u8]` borrows the input read-only (siblings `Vec<u8>` and `&str`),
///  and `String` owns the 64-character digest because callers keep it past the call.
/// Why:
///  Campaign keys hash the exact serialized image,
///  command and product conditions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// createHash('sha256').update(bytes).digest('hex');
/// ```
pub fn sha256_hex(bytes: &[u8]) -> String {
    // What: Start from the standard initial hash state.
    // Why:  SHA-256 begins every digest with these eight words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const state = Uint32Array.from(INITIAL_STATE);
    // ```
    let mut state: [u32; 8] = INITIAL_STATE;
    // What: Process every complete 64-byte block of the message.
    // Why:  Each full block changes the state in order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let offset = 0; offset + 64 <= bytes.length; offset += 64) compressBlock(state, bytes.subarray(offset, offset + 64));
    // ```
    let full_blocks = bytes.len() / BLOCK_BYTES;
    let mut block_index: usize = 0;
    while block_index < full_blocks {
        let offset = block_index * BLOCK_BYTES;
        let mut block: [u8; BLOCK_BYTES] = [0; BLOCK_BYTES];
        block.copy_from_slice(&bytes[offset..offset + BLOCK_BYTES]);
        compress_block(&mut state, &block);
        block_index += 1;
    }
    // What: Copy the remaining message bytes into one zeroed padding buffer.
    // Why:  The final block or two need the 0x80 marker and the bit length appended.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tail = new Uint8Array(128); tail.set(bytes.subarray(fullBlocks * 64)); tail[remaining] = 0x80;
    // ```
    let remainder = bytes.len() - full_blocks * BLOCK_BYTES;
    let mut padded: [u8; 2 * BLOCK_BYTES] = [0; 2 * BLOCK_BYTES];
    padded[..remainder].copy_from_slice(&bytes[full_blocks * BLOCK_BYTES..]);
    padded[remainder] = 0x80;
    // What: Decide whether the length field fits in the same final block or needs one more.
    // Why:  SHA-256 reserves the last eight bytes of a block for the length,
    //  so a remainder over fifty-five bytes gets an extra block.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const blocks = remainder < 56 ? 1 : 2;
    // ```
    let padding_blocks: usize = if remainder < 56 { 1 } else { 2 };
    let length_offset = padding_blocks * BLOCK_BYTES - 8;
    // What: Write the message bit length as a big-endian 64-bit number into the final eight bytes.
    // Why:  This binds the padded digest to the exact message length.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bitLength = BigInt(bytes.length) * 8n; writeBigUInt64BE(padded, length_offset, bitLength);
    // ```
    let bit_length: u64 = (bytes.len() as u64).wrapping_mul(BITS_PER_BYTE);
    let length_bytes = bit_length.to_be_bytes();
    padded[length_offset..length_offset + 8].copy_from_slice(&length_bytes);
    // What: Compress the one or two prepared padding blocks.
    // Why:  The final digest state covers the whole padded message.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let i = 0; i < blocks; i++) compressBlock(state, padded.subarray(i * 64, (i + 1) * 64));
    // ```
    let mut pad_index: usize = 0;
    while pad_index < padding_blocks {
        let start = pad_index * BLOCK_BYTES;
        let mut block: [u8; BLOCK_BYTES] = [0; BLOCK_BYTES];
        block.copy_from_slice(&padded[start..start + BLOCK_BYTES]);
        compress_block(&mut state, &block);
        pad_index += 1;
    }
    // What: Render the eight state words as 64 lowercase hexadecimal characters.
    // Why:  The campaign key slices the first twelve characters of this digest.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [...state].map((word) => word.toString(16).padStart(8, '0')).join('');
    // ```
    let mut digest = String::with_capacity(64);
    let mut render_index: usize = 0;
    while render_index < state.len() {
        digest.push_str(&format!("{:08x}", state[render_index]));
        render_index += 1;
    }
    // What: Return the owned hexadecimal digest.
    // Why:  Callers keep the key text beyond this function's stack frame.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return digest;
    // ```
    return digest;
}
