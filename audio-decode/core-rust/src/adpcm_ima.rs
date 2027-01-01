// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     Decode IMA ADPCM blocks in Microsoft WAVE and QuickTime CAF,
//!     including packed three-bit IMA codes.
//!     ADPCM stores each sample as a small code that adjusts a running predictor and step index;
//!     every block carries its own starting predictor and index.
//! Why:
//!     WAVE IMA ADPCM and QuickTime IMA in CAF share the same step table and nibble transitions
//!     but pack their codes differently,
//!     and each block is independently decodable after a seek.
//!     Adapted on 2026-12-31 from FFmpeg n9.1 `libavcodec/adpcm.c` and `adpcm_data.c`,
//!     copyright (c) 2001-2003 The FFmpeg project.
//!     The IMA tables come from the ADPCM reference implementation identified by FFmpeg.
//!     The four-bit arithmetic follows `adpcm_ima_expand_nibble`
//!     and the player's previous single-rounding convention.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function decode<const THREE extends boolean>(block: Uint8Array, channels: number, output: Float32Array): void;
//! export function quicktime(bytes: Uint8Array, channels: number): Float32Array;
//! ```

/// What:
///     `SCALE` is the output scale that turns a signed 16-bit predictor amplitude into a player float.
///     `f32` is single precision (its siblings `f64` and `i16` lose portability or the fractional range).
/// Why:
///     Mono and stereo blocks use the same normalized sample range as the other PCM formats.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SCALE } from './adpcm.ts';
/// ```
use super::SCALE;
/// What:
///     `std::io` is Rust's standard input and output module.
///     `io` is the module path for `io::Result`,
///     `Error` is the shared error type and `ErrorKind` names the broad error category.
/// Why:
///     The initial step index is the only block field that can name a nonexistent step,
///     so the block is rejected before any samples are looked up or partial PCM is exposed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: an Error with a kind.
/// ```
use std::io::{
    self,
    Error,
    ErrorKind,
};

/// What:
///     `STEPS` is IMA's step size for each allowed eight-bit state,
///     taken from FFmpeg `ff_adpcm_step_table`.
///     The type is a fixed-size array of eighty-nine signed 32-bit integers stored inline
///     (its siblings `&[i32]` and `Vec<i32>` borrow or grow).
///     `i32` holds the largest step (32767) and the products formed with it.
/// Why:
///     Every decoded code scales its delta by the current step,
///     and the step index moves up or down the same table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STEPS = [7, 8, 9, /* ... */, 32767];
/// ```
const STEPS: [i32; 89] = [
    7, 8, 9, 10, 11, 12, 13, 14, 16, 17, 19, 21, 23, 25, 28, 31, 34, 37, 41, 45, 50, 55, 60, 66,
    73, 80, 88, 97, 107, 118, 130, 143, 157, 173, 190, 209, 230, 253, 279, 307, 337, 371, 408, 449,
    494, 544, 598, 658, 724, 796, 876, 963, 1060, 1166, 1282, 1411, 1552, 1707, 1878, 2066, 2272,
    2499, 2749, 3024, 3327, 3660, 4026, 4428, 4871, 5358, 5894, 6484, 7132, 7845, 8630, 9493,
    10442, 11487, 12635, 13899, 15289, 16818, 18500, 20350, 22385, 24623, 27086, 29794, 32767,
];

/// What:
///     `CHANGE` is the four-bit index adjustment for each magnitude,
///     indexed by the code's three magnitude bits without the sign bit.
/// Why:
///     A loud code moves the step index up faster than a quiet one moves it down.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHANGE = [-1, -1, -1, -1, 2, 4, 6, 8];
/// ```
const CHANGE: [i32; 8] = [-1, -1, -1, -1, 2, 4, 6, 8];
/// What:
///     `THREE_CHANGE` is the index adjustment for three-bit codes,
///     from FFmpeg `adpcm_index_table3`.
/// Why:
///     Three-bit IMA codes use a shorter progression than four-bit codes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THREE_CHANGE = [-1, -1, 1, 2];
/// ```
const THREE_CHANGE: [i32; 4] = [-1, -1, 1, 2];

/// What:
///     `TRANSITIONS` stores the four-bit IMA transitions as a lookup table:
///     each entry packs the signed predictor delta in its high bits
///     and the next step index in its low seven bits.
///     The type is a fixed array of 128 rows of 16 signed 32-bit integers,
///     built at compile time by the block expression.
///     A seven-bit index covers all eighty-nine steps,
///     and padding the other rows keeps every masked lookup in bounds even on malformed input.
/// Why:
///     Four-bit decoding runs per sample,
///     and one table lookup replaces a multiply and several shifts in the inner loop.
///     `Channel::read` rejects the unused indices before reading a code,
///     and `quicktime` clamps its index into the valid range.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TRANSITIONS: number[][] = buildTable();
/// ```
const TRANSITIONS: [[i32; 16]; 128] = {
    // Start with a zeroed 128 by 16 table; unused rows stay zero.
    let mut table = [[0; 16]; 128];
    // Walk the eighty-nine real step rows.
    let mut step = 0;
    while step < STEPS.len() {
        // Walk all sixteen four-bit codes for this step.
        let mut code = 0;
        while code < 16 {
            // What:
            //     `let magnitude = code & 7;` keeps the three magnitude bits without the sign bit.
            // Why:
            //     The low three bits scale the delta, while bit three is the sign.
            let magnitude = code & 7;
            // What:
            //     `let delta = ((2 * magnitude as i32 + 1) * STEPS[step]) >> 3;` is IMA's delta:
            //     twice the magnitude plus one times the step size,
            //     divided by eight with an arithmetic shift.
            //     `as i32` widens the magnitude (it is a loop counter),
            //     `>>` is a right shift that divides by eight keeping the sign,
            //     and `STEPS[step]` is the step size for this row.
            // Why:
            //     The reference IMA formula predicts each sample's change from the code's magnitude.
            let delta = ((2 * magnitude as i32 + 1) * STEPS[step]) >> 3;
            // What:
            //     `let signed = if code & 8 == 0 { delta } else { -delta };` applies the sign bit.
            //     Bit three of the code (`& 8`) marks a negative delta.
            // Why:
            //     Four-bit IMA codes store the sign in their high nibble bit.
            let signed = if code & 8 == 0 { delta } else { -delta };
            // What:
            //     `let change = step as i32 + CHANGE[magnitude];` is the raw next step index.
            //     `CHANGE[magnitude]` looks up how far this magnitude moves the index.
            // Why:
            //     The next code uses a larger or smaller step depending on this code's loudness.
            let change = step as i32 + CHANGE[magnitude];
            // The largest allowed step index (88).
            let last = (STEPS.len() - 1) as i32;
            // What:
            //     `let next = if change < 0 { 0 } else if change > last { last } else { change };`
            //     clamps the next index to the table's bounds.
            // Why:
            //     A code at either end of the table must stay inside it.
            let next = if change < 0 {
                0
            } else if change > last {
                last
            } else {
                change
            };
            // What:
            //     `table[step][code] = (signed << 8) | next;` packs both results into one entry.
            //     `signed << 8` moves the delta above the seven-bit index,
            //     and `|` joins them.
            // Why:
            //     One table read then yields both the predictor delta and the next index.
            table[step][code] = (signed << 8) | next;
            // Next code.
            code += 1;
        }
        // Next step row.
        step += 1;
    }
    // The block's value is the completed table, which the compiler stores inline in the binary.
    table
};

/// What:
///     `Channel` is one channel's predictor state for the duration of the current block:
///     a signed 16-bit predictor held in a 32-bit word and a step index into `STEPS`.
/// Why:
///     Every block is independently decodable after a seek,
///     so each channel keeps its state only until the block ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Channel = { predictor: number; index: number };
/// ```
struct Channel {
    /// What:
    ///     `predictor: i32` is the running sample value,
    ///     widened from signed 16-bit so the next delta is added before clamping.
    ///     `i32` holds the clamped sum (its siblings `i16` and `i64` would overflow or waste a wider word).
    /// Why:
    ///     Each decoded code adds its delta to this value and clamps it back to sixteen bits.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// predictor: number;
    /// ```
    predictor: i32,
    /// What:
    ///     `index: i32` is the current position in the eighty-nine-entry `STEPS` table.
    ///     `i32` lets the clamped arithmetic stay signed (its siblings `usize` and `u8` would need casts around the negative change).
    /// Why:
    ///     Each code advances this index and scales the next delta by the step there.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// index: number;
    /// ```
    index: i32,
}

/// What:
///     The `impl Channel` block holds initialising from a block header and expanding codes.
/// Why:
///     Both the WAVE path and the QuickTime path decode through the same channel arithmetic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods on Channel
/// ```
impl Channel {
    /// What:
    ///     `read` initialises a channel from its four-byte WAVE block header:
    ///     a little-endian signed predictor,
    ///     one step index and one reserved byte.
    ///     `header: &[u8]` borrows the channel's four header bytes.
    /// Why:
    ///     The predictor is the first sample and the index picks the step size for the first code.
    ///
    /// # Errors
    /// Returns an invalid-data error when the index names a step beyond the table.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static read(header: Uint8Array): Channel {
    ///   const index = header[2];
    ///   if (index >= STEPS.length) throw invalid("IMA ADPCM step index exceeds 88");
    ///   return { predictor: new DataView(header.buffer).getInt16(0, true), index };
    /// }
    /// ```
    fn read(header: &[u8]) -> io::Result<Self> {
        // The step index is the header's third byte.
        let index = header[2];
        // What:
        //     The check rejects an index at or above the eighty-nine-entry table.
        //     `usize::from(index)` widens the byte for comparison with `STEPS.len()`,
        //     and `88` is the highest valid state the message names.
        // Why:
        //     A malformed block index would index past the step table on the first code.
        if usize::from(index) >= STEPS.len() {
            return Err(Error::new(
                ErrorKind::InvalidData,
                "IMA ADPCM step index exceeds 88",
            ));
        }
        // What:
        //     `Ok(Self { ... })` wraps the channel state:
        //     `i32::from(i16::from_le_bytes([header[0], header[1]]))` reads the little-endian predictor
        //     and widens it to 32 bits,
        //     and `i32::from(index)` widens the byte index.
        // Why:
        //     The arm's widening happens here once so the per-code arithmetic stays 32-bit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { predictor, index };
        // ```
        return Ok(Self {
            predictor: i32::from(i16::from_le_bytes([header[0], header[1]])),
            index: i32::from(index),
        });
    }

    /// What:
    ///     `update` clamps the index and predictor after a signed delta and returns the new sample.
    ///     `change: i32` is the index adjustment and `signed_delta: i32` the predictor change.
    ///     `#[inline]` asks the compiler to inline the small body.
    /// Why:
    ///     The three-bit path computes its delta outside the table,
    ///     and both paths clamp the predictor into signed sixteen-bit space before using it as the next sample.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// update(change: number, signedDelta: number): number {
    ///   this.index = clamp(this.index + change, 0, 88);
    ///   this.predictor = clamp(this.predictor + signedDelta, -32768, 32767);
    ///   return this.predictor * SCALE;
    /// }
    /// ```
    #[inline]
    fn update(
        &mut self,
        change: i32,
        signed_delta: i32,
    ) -> f32 {
        // What:
        //     `self.index = (self.index + change).clamp(0, (STEPS.len() - 1) as i32);`
        //     adds the adjustment and clamps it to the valid step range.
        //     `.clamp(low, high)` returns the value limited to an inclusive range,
        //     and `(STEPS.len() - 1) as i32` is the highest index 88.
        // Why:
        //     The step index must always name an entry in `STEPS`.
        self.index = (self.index + change).clamp(0, (STEPS.len() - 1) as i32);
        // What:
        //     `self.predictor = (self.predictor + signed_delta).clamp(i32::from(i16::MIN), i32::from(i16::MAX));`
        //     adds the delta and clamps to signed sixteen-bit range.
        //     `i16::MIN` and `i16::MAX` are -32768 and 32767 widened to `i32`.
        // Why:
        //     The predictor is a 16-bit PCM sample and must not wrap into noise.
        self.predictor =
            (self.predictor + signed_delta).clamp(i32::from(i16::MIN), i32::from(i16::MAX));
        // What:
        //     `self.predictor as f32 * SCALE` converts the predictor to a float and scales it to player range.
        // Why:
        //     Every decoder method returns one player-ready sample.
        return self.predictor as f32 * SCALE;
    }

    /// What:
    ///     `four` expands one four-bit WAVE/TIME code from the prebuilt transition table.
    ///     `code: u8` is the stored byte,
    ///     whose low nibble is the code.
    ///     `#[inline]` asks the compiler to inline it because it runs once per sample.
    /// Why:
    ///     Four-bit codes have a three-bit magnitude,
    ///     and combining the terms before shifting preserves the previous player's PCM when the step size is odd.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// four(code: number): number {
    ///   const entry = TRANSITIONS[this.index & 127][code & 15];
    ///   this.index = entry & 127;
    ///   this.predictor = clamp(this.predictor + (entry >> 8), -32768, 32767);
    ///   return this.predictor * SCALE;
    /// }
    /// ```
    #[inline]
    fn four(
        &mut self,
        code: u8,
    ) -> f32 {
        // What:
        //     `TRANSITIONS[(self.index & 127) as usize][usize::from(code & 15)]` looks up the transition row and column.
        //     `self.index & 127` masks the index to seven bits (always below 128 because it was clamped),
        //     `as usize` makes it a list index,
        //     `code & 15` takes the low nibble,
        //     and `usize::from(...)` widens the code for the column index.
        // Why:
        //     One packed table read yields both the delta and the next index.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const entry = TRANSITIONS[this.index & 127][code & 15];
        // ```
        let entry = TRANSITIONS[(self.index & 127) as usize][usize::from(code & 15)];
        // `entry & 127` is the next step index packed in the low seven bits.
        self.index = entry & 127;
        // What:
        //     `(self.predictor + (entry >> 8)).clamp(...)` adds the packed signed delta (`entry >> 8`)
        //     and clamps the predictor to signed sixteen-bit range.
        //     `>>` is an arithmetic shift that keeps the delta's sign.
        // Why:
        //     The predictor is a 16-bit sample and must not wrap.
        self.predictor =
            (self.predictor + (entry >> 8)).clamp(i32::from(i16::MIN), i32::from(i16::MAX));
        // Convert the clamped predictor to a scaled player float.
        return self.predictor as f32 * SCALE;
    }

    /// What:
    ///     `three` expands one three-bit IMA code using the separately rounded terms from FFmpeg's
    ///     `adpcm_ima_wav_expand_nibble`.
    ///     `code: u8` holds the three-bit code in its low bits.
    ///     `#[inline]` asks the compiler to inline it because it runs once per sample.
    /// Why:
    ///     Three-bit IMA packs more codes per byte,
    ///     and its delta rounds each term separately before adding them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// three(code: number): number {
    ///   const step = STEPS[this.index];
    ///   const delta = (step >> 2) + (step >> 1) * (code & 1) + step * ((code >> 1) & 1);
    ///   const signed = (code & 4) === 0 ? delta : -delta;
    ///   return this.update(THREE_CHANGE[code & 3], signed);
    /// }
    /// ```
    #[inline]
    fn three(
        &mut self,
        code: u8,
    ) -> f32 {
        // What:
        //     `let step = STEPS[self.index as usize];` reads the step size for the current index.
        //     `as usize` lets the signed index address the array (it was clamped to 0..=88).
        // Why:
        //     Three-bit IMA computes its delta directly from the step size.
        let step = STEPS[self.index as usize];
        // What:
        //     `let delta = (step >> 2) + (step >> 1) * i32::from(code & 1) + step * i32::from((code >> 1) & 1);`
        //     adds the three separately shifted terms of the three-bit formula.
        //     Each bit of the code selects a term,
        //     `i32::from(bool)` is not used here but the `& 1` mask yields 0 or 1 widened by `i32::from`.
        // Why:
        //     Each term rounds before it is added,
        //     which is what the three-bit expansion computes.
        let delta =
            (step >> 2) + (step >> 1) * i32::from(code & 1) + step * i32::from((code >> 1) & 1);
        // What:
        //     `let signed = if code & 4 == 0 { delta } else { -delta };` applies the sign bit.
        //     Bit two (`code & 4`) marks a negative delta.
        // Why:
        //     The sign bit is separate from the two magnitude bits.
        let signed = if code & 4 == 0 { delta } else { -delta };
        // What:
        //     `self.update(THREE_CHANGE[usize::from(code & 3)], signed)` adjusts the index from the code's low two bits
        //     and clamps the predictor before returning the sample.
        // Why:
        //     The three-bit progression moves the index by its own table.
        return self.update(THREE_CHANGE[usize::from(code & 3)], signed);
    }
}

/// What:
///     `packed` collects the three 32-bit words of one channel into a 96-bit value.
///     `bytes: &[u8]` borrows the 12-byte group (per channel),
///     `channels: usize` is the stream's channel count,
///     and `channel: usize` selects the lane to read.
/// Why:
///     Three-bit codes straddle 32-bit word boundaries,
///     and stereo carries one left and one right word alternately and must be deinterleaved before extracting those codes.
///     `u128` is the unsigned 128-bit integer (its siblings `u64` and `u32` are narrower),
///     chosen because ninety-six bits span three words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function packed(bytes: Uint8Array, channels: number, channel: number): bigint {
///   let value = 0n;
///   for (let i = 0; i < 3; i++) value |= BigInt(readU32LE(bytes, (i * channels + channel) * 4)) << BigInt(i * 32);
///   return value;
/// }
/// ```
fn packed(
    bytes: &[u8],
    channels: usize,
    channel: usize,
) -> u128 {
    // What:
    //     `let words = bytes.as_chunks::<4>().0;` splits the bytes into four-byte chunks and keeps the chunks.
    //     `.0` takes the first half of the returned pair (the remainder is discarded).
    // Why:
    //     Each channel's code words are four bytes long and read as 32-bit integers.
    let words = bytes.as_chunks::<4>().0;
    // Start the assembled value at zero.
    let mut value = 0_u128;
    // What:
    //     `for i in 0..3` walks the three words that hold thirty-two three-bit codes for one channel.
    // Why:
    //     Thirty-two codes at three bits each fill ninety-six bits, three words.
    for i in 0..3 {
        // What:
        //     `u32::from_le_bytes(words[i * channels + channel])` reads word `i` of this channel.
        //     Stereo stores words interleaved by channel,
        //     so the word index is `i * channels + channel`.
        // Why:
        //     Deinterleaving by the channel count must happen before the codes are extracted.
        let word = u32::from_le_bytes(words[i * channels + channel]);
        // What:
        //     `value |= u128::from(word) << (i * u32::BITS as usize);` places the word at bit `32 * i`.
        //     `|` is bitwise OR, `<<` shifts left, and `u128::from` widens the word.
        // Why:
        //     The three words form one continuous bit field of codes.
        value |= u128::from(word) << (i * u32::BITS as usize);
    }
    // Bits 0 through 95 now hold this channel's codes, ready for the three-bit loop.
    return value;
}

/// What:
///     `three_bit` decodes each 12-byte group (per channel) of the block into 32 samples per channel.
///     `data: &[u8]` borrows the code bytes,
///     `out: &mut [f32]` is the output slice to fill,
///     `channels: usize` is the channel count,
///     `left` is the first channel's state,
///     and `mut right: Option<&mut Channel>` is the second channel's state when the block is stereo.
/// Why:
///     A twelve-byte group holds thirty-two three-bit codes for every channel,
///     so one call decodes many samples at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function threeBit(data: Uint8Array, out: Float32Array, channels: number, left: Channel, right?: Channel): void { ... }
/// ```
fn three_bit(
    data: &[u8],
    out: &mut [f32],
    channels: usize,
    left: &mut Channel,
    mut right: Option<&mut Channel>,
) {
    // What:
    //     `for (bytes, samples) in data.chunks_exact(12 * channels).zip(out.chunks_exact_mut(32 * channels))`
    //     walks each group of code bytes together with the output samples it fills.
    //     `chunks_exact(12 * channels)` yields fixed-size slices of one code group,
    //     `chunks_exact_mut(32 * channels)` yields mutable slices for the matching 32 frames,
    //     and `zip` pairs them by index.
    // Why:
    //     Each code group is self-contained and fills exactly its share of the output.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let at = 0; at + 12 * channels <= data.length; at += 12 * channels) { ... }
    // ```
    for (bytes, samples) in data
        .chunks_exact(12 * channels)
        .zip(out.chunks_exact_mut(32 * channels))
    {
        // What:
        //     `let mut a = packed(bytes, channels, 0);` collects the first channel's 96-bit code field.
        //     `mut` lets the loop consume three bits at a time with `>>=`.
        // Why:
        //     The codes are read from the low bits upward.
        let mut a = packed(bytes, channels, 0);
        // What:
        //     `if let Some(other) = right.as_deref_mut() { ... }` runs the stereo path when a second channel exists.
        //     `as_deref_mut()` turns `Option<&mut Channel>` into `Option<&mut Channel>` and mutably borrows the inner channel;
        //     the `if let` binds that borrowed channel as `other`.
        // Why:
        //     A stereo block decodes two channels into interleaved pairs, while a mono block fills every sample in turn.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const other = right; if (other !== undefined) { ... } else { ... }
        // ```
        if let Some(other) = right.as_deref_mut() {
            // What:
            //     `let mut b = packed(bytes, channels, 1);` collects the second channel's 96-bit code field.
            // Why:
            //     Stereo groups carry both channels' codes side by side.
            let mut b = packed(bytes, channels, 1);
            // What:
            //     `for pair in samples.as_chunks_mut::<2>().0` walks the output in two-float frames.
            //     `as_chunks_mut::<2>()` yields mutable two-float arrays and `.0` keeps those rows.
            // Why:
            //     Each frame holds one left and one right sample.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (let at = 0; at < samples.length; at += 2) { ... }
            // ```
            for pair in samples.as_chunks_mut::<2>().0 {
                // What:
                //     `*pair = [left.three(a as u8), other.three(b as u8)];` writes one frame:
                //     the low three bits of each channel's field decoded by the channel's own state.
                //     `*pair` writes through the mutable reference,
                //     and `a as u8` narrows the field so the low three bits are the code.
                // Why:
                //     The low bits hold the next three-bit code of each channel.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // pair[0] = left.three(Number(a & 7n)); pair[1] = other.three(Number(b & 7n));
                // ```
                *pair = [left.three(a as u8), other.three(b as u8)];
                // Advance both fields past the three bits each code consumed.
                a >>= 3;
                b >>= 3;
            }
        } else {
            // Mono: fill every output sample from the single channel's field.
            for sample in samples {
                // What:
                //     `*sample = left.three(a as u8);` decodes the low three bits as the next sample and stores it.
                //     `*sample` writes through the mutable borrow.
                // Why:
                //     A mono block has one code per sample.
                *sample = left.three(a as u8);
                // Drop the three consumed bits.
                a >>= 3;
            }
        }
    }
}

/// What:
///     `decode<const THREE: bool>` restores one checked IMA WAVE block into `output`.
///     `const THREE: bool` is a compile-time switch choosing the three-bit or four-bit packing,
///     so the compiler builds one copy of the function for each.
///     `block: &[u8]` borrows the stored block,
///     `channels: usize` is how many channels its header holds,
///     and `output: &mut [f32]` is the destination slice,
///     already sized to the block's frames.
/// Why:
///     Four-bit stereo stores groups of four bytes per channel,
///     and the layout was validated before this call,
///     so it only needs to pick the packing and walk the codes.
///
/// # Errors
/// Returns an invalid-data error when a block header's step index is out of range.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decode<const THREE extends boolean>(block: Uint8Array, channels: number, output: Float32Array): void {
///   // read channel headers, then decode the payload with the chosen packing
/// }
/// ```
pub(super) fn decode<const THREE: bool>(
    block: &[u8],
    channels: usize,
    output: &mut [f32],
) -> io::Result<()> {
    // What:
    //     `let mut left = Channel::read(block)?;` reads the first channel's four-byte header,
    //     and `output[0] = left.predictor as f32 * SCALE;` stores its initial sample.
    //     `?` returns an invalid step-index error early.
    // Why:
    //     The header's predictor is the first sample of the block,
    //     before any code adjusts it.
    let mut left = Channel::read(block)?;
    output[0] = left.predictor as f32 * SCALE;
    // What:
    //     `let data = &block[4 * channels..];` borrows the code bytes after all channel headers.
    //     `&block[n..]` is a read-only slice from byte `n` to the end.
    // Why:
    //     Every channel's four-byte header precedes the code payload.
    let data = &block[4 * channels..];
    // What:
    //     `if channels == 1 { ... }` runs the mono path and returns early;
    //     the stereo path below reads the second channel header and fills interleaved pairs.
    // Why:
    //     A mono block has one code stream, while a stereo block alternates two.
    if channels == 1 {
        // What:
        //     `let out = &mut output[1..];` borrows the output after the first sample,
        //     whose value the header already supplied.
        //     `&mut ...` is a mutable borrow of that tail slice.
        // Why:
        //     The remaining codes fill the remaining samples in order.
        let out = &mut output[1..];
        // Three-bit packing decodes twelve-byte groups into thirty-two samples.
        if THREE {
            three_bit(data, out, channels, &mut left, None);
        } else {
            // What:
            //     The four-bit mono loop pairs each byte with two output samples:
            //     the low nibble always precedes the high one in IMA WAVE.
            //     `data.iter().zip(out.as_chunks_mut::<2>().0)` walks bytes together with two-sample rows,
            //     the pattern `(&byte, pair)` copies the byte and borrows the row mutably,
            //     and `[left.four(byte), left.four(byte >> 4)]` decodes low then high nibble through the same channel state.
            // Why:
            //     Each byte stores two consecutive codes, low nibble first.
            for (&byte, pair) in data.iter().zip(out.as_chunks_mut::<2>().0) {
                // Decode the low nibble then the high nibble as two consecutive samples.
                *pair = [left.four(byte), left.four(byte >> 4)];
            }
        }
        // Return here so the stereo path below never runs for a mono block.
        return Ok(());
    }
    // What:
    //     `let mut right = Channel::read(&block[4..])?;` reads the second channel's header at bytes four to seven,
    //     and `output[1] = right.predictor as f32 * SCALE;` stores its initial sample.
    // Why:
    //     A stereo block's headers are laid out one after the other,
    //     and the second predictor is the second sample of the block.
    let mut right = Channel::read(&block[4..])?;
    output[1] = right.predictor as f32 * SCALE;
    // Borrow the output after the two initial samples.
    let out = &mut output[2..];
    // Three-bit stereo decodes pairs per frame with both channel states.
    if THREE {
        three_bit(data, out, channels, &mut left, Some(&mut right));
    } else {
        // What:
        //     The four-bit stereo loop walks eight-byte groups and sixteen-sample output rows.
        //     `data.as_chunks::<8>().0` yields eight-byte groups (four bytes per channel),
        //     `out.as_chunks_mut::<16>().0` yields rows of sixteen samples,
        //     and `zip` pairs them by group index.
        //     Inside, `samples.as_chunks_mut::<4>().0.iter_mut().enumerate()` walks each four-sample frame row with its index,
        //     `bytes[index]` is the first channel's byte and `bytes[index + 4]` the second's.
        //     Storing `[left.four(a), right.four(b), left.four(a >> 4), right.four(b >> 4)]`
        //     interleaves left and right directly so their independent predictor chains can run in parallel.
        // Why:
        //     Stereo stores groups of four bytes per channel,
        //     and interleaving the two channels lets the arithmetic be independent.
        for (bytes, samples) in data
            .as_chunks::<8>()
            .0
            .iter()
            .zip(out.as_chunks_mut::<16>().0)
        {
            for (index, group) in samples.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                // The first channel's byte for this frame pair.
                let a = bytes[index];
                // The second channel's byte for this frame pair.
                let b = bytes[index + 4];
                // Decode two frames of both channels, low nibble before high.
                *group = [
                    left.four(a),
                    right.four(b),
                    left.four(a >> 4),
                    right.four(b >> 4),
                ];
            }
        }
    }
    // Both channel chains filled their lanes of `output`; nothing is left to check.
    return Ok(());
}

/// What:
///     `quicktime` decodes one QuickTime IMA block from a Core Audio Format file into interleaved floats.
///     `bytes: &[u8]` borrows the whole block and `channels: u16` is the stream's channel count.
/// Why:
///     FFmpeg n9.1 `libavcodec/adpcm.c` `ADPCM_IMA_QT` describes the big-endian preamble and low nibble first.
///     The old player kept independent block predictors and one rounding step,
///     so a random seek reproduces playback.
///
/// # Errors
/// Returns an invalid-data error when the channel count is not mono or stereo or the block length is wrong.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function quicktime(bytes: Uint8Array, channels: number): Float32Array {
///   if ((channels !== 1 && channels !== 2) || bytes.length !== channels * 34) throw invalid("invalid QuickTime IMA block");
///   // decode each 34-byte channel block into 64 frames
/// }
/// ```
pub(crate) fn quicktime(
    bytes: &[u8],
    channels: u16,
) -> io::Result<Vec<f32>> {
    /// What:
    ///     `BLOCK` is the size in bytes of one channel's QuickTime IMA block:
    ///     a two-byte preamble and thirty-two bytes of nibble pairs.
    /// Why:
    ///     A QuickTime IMA block is exactly this size per channel.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const BLOCK = 34;
    /// ```
    const BLOCK: usize = 34;
    /// What:
    ///     `FRAMES` is the number of audio frames one QuickTime IMA block decodes to:
    ///     two header bytes plus thirty-two pairs of residuals is sixty-four samples per channel.
    /// Why:
    ///     The output buffer and the per-channel loop both use this count.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const FRAMES = 64;
    /// ```
    const FRAMES: usize = 64;
    // What:
    //     `let width = usize::from(channels);` widens the channel count for slice math.
    // Why:
    //     The expected block length is this count times a channel block.
    let width = usize::from(channels);
    // What:
    //     The check rejects a channel count that is not mono or stereo and a block whose length is wrong.
    //     `matches!(width, 1 | 2)` tests the two allowed counts,
    //     and `bytes.len() != width * BLOCK` checks the exact expected length.
    // Why:
    //     Other channel counts have no defined QuickTime layout,
    //     and a short block cannot decode a whole frame.
    if !matches!(width, 1 | 2) || bytes.len() != width * BLOCK {
        return Err(Error::new(
            ErrorKind::InvalidData,
            "invalid QuickTime IMA block",
        ));
    }
    // What:
    //     `let mut out = vec![0.0; FRAMES * width];` allocates the interleaved output,
    //     one float per channel per frame for the whole block.
    // Why:
    //     Each channel writes its own lane of every frame.
    let mut out = vec![0.0; FRAMES * width];
    // What:
    //     `for (lane, block) in bytes.as_chunks::<BLOCK>().0.iter().enumerate()` walks one 34-byte block per channel
    //     together with its lane index.
    //     `as_chunks::<BLOCK>()` yields fixed 34-byte slices and `.0` keeps them;
    //     `lane` is the channel number and `block` borrows its bytes.
    // Why:
    //     Each channel has its own preamble and residue bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let lane = 0; lane < channels; lane++) { const block = bytes.subarray(lane * BLOCK, (lane + 1) * BLOCK); ... }
    // ```
    for (lane, block) in bytes.as_chunks::<BLOCK>().0.iter().enumerate() {
        // What:
        //     `let prefix = i16::from_be_bytes([block[0], block[1]]);` reads the big-endian two-byte preamble.
        // Why:
        //     The preamble packs the initial predictor and step index in sixteen bits.
        let prefix = i16::from_be_bytes([block[0], block[1]]);
        // What:
        //     `predictor: i32::from(prefix & !0x7f)` keeps the upper nine bits as a signed predictor.
        //     `!0x7f` is bitwise NOT of the low seven bits, so the mask clears them,
        //     and `i32::from` widens the masked signed sixteen-bit value.
        // Why:
        //     The upper nine bits hold a signed predictor,
        //     already scaled to the sixteen-bit sample range.
        let mut state = Channel {
            predictor: i32::from(prefix & !0x7f),
            index: i32::from(prefix & 0x7f).min((STEPS.len() - 1) as i32),
        };
        // What:
        //     `for (pair, &byte) in block[2..].iter().enumerate()` walks the thirty-two residue bytes with their index.
        //     `block[2..]` borrows the block after its preamble,
        //     and the pattern `&byte` copies each byte by value.
        // Why:
        //     Each residue byte holds two nibble codes for two consecutive frames.
        for (pair, &byte) in block[2..].iter().enumerate() {
            // What:
            //     `let at = lane + 2 * pair * width;` is the output index of this pair's first frame in this channel.
            //     `pair` is the byte index, two frames per byte, and `width` interleaves channels.
            // Why:
            //     Each channel writes into its own lane of the interleaved output.
            let at = lane + 2 * pair * width;
            // What:
            //     `out[at] = state.four(byte);` decodes the low nibble into the first frame,
            //     and `out[at + width] = state.four(byte >> 4);` decodes the high nibble into the second.
            //     `byte >> 4` shifts the high nibble down.
            // Why:
            //     QuickTime IMA stores the low nibble first, as the WAVE path does.
            out[at] = state.four(byte);
            out[at + width] = state.four(byte >> 4);
        }
    }
    // What:
    //     `Ok(out)` wraps the decoded interleaved samples as the success value.
    // Why:
    //     Every frame of every channel was filled from its residue bytes.
    return Ok(out);
}
