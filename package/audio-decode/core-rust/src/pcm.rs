// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     Convert one block of stored PCM bytes into interleaved player samples.
//!     PCM here means uncompressed pulse-code modulation:
//!     each sample is a stored integer or float,
//!     and the player reads float amplitudes from -1.0 to 1.0.
//!     The file also expands the G.711 telephone companding laws (A-law and mu-law),
//!     which pack one sample per byte.
//! Why:
//!     WAVE,
//!     AIFF,
//!     CAF and Matroska all store the same PCM layouts with different byte orders,
//!     and sharing the conversion keeps one amplitude scale for every container.
//!     The port follows FFmpeg n9.1 `pcm_decode_frame` in `libavcodec/pcm.c`
//!     (copyright 2001 Fabrice Bellard,
//!     LGPL 2.1 or later).
//!     Normalizing during unpacking means the player needs no intermediate sample buffer.
//!     The G.711 table follows FFmpeg n9.1 `libavcodec/pcm_tablegen.h`,
//!     copyright 2010 Reimar Döffinger (LGPL 2.1 or later),
//!     derived from Sun Microsystems' unrestricted `g711.c`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function integers<W extends number>(bytes: Uint8Array, mask: number, unpack: (b: Uint8Array) => number): Float32Array;
//! export function floats<W extends number>(bytes: Uint8Array, unpack: (b: Uint8Array) => number): Float32Array;
//! export function signed16(bytes: Uint8Array, mask: number, unpack: (b: Uint8Array) => number): Float32Array;
//! export function alaw(bytes: Uint8Array): Float32Array;
//! export function mulaw(bytes: Uint8Array): Float32Array;
//! ```

/// What:
///     `std::io` is Rust's standard input and output module.
///     `io` is the module path used as `io::Result`,
///     `io::Error` is the error type a failed conversion returns,
///     and `ErrorKind` names the broad error category behind it.
/// Why:
///     A sound card reads floats only,
///     so a stored infinity or NaN must stop decoding with an error that names the data as invalid.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: throw an Error and mark its kind as "InvalidData".
/// throw Object.assign(new Error('non-finite PCM sample'), { kind: 'InvalidData' });
/// ```
use std::io::{
    self,
    Error,
    ErrorKind,
};

/// What:
///     `integers<const N: usize>` unpacks a block of signed integer samples.
///     `bytes: &[u8]` is a borrowed read-only byte slice:
///     `&` says the caller keeps ownership and this function only reads,
///     and `[u8]` is a contiguous run of bytes whose length is known only at run time.
///     Its siblings are `Vec<u8>` (an owned growable list),
///     `[u8; N]` (a fixed-size array),
///     and `u8` (one byte).
///     `const N: usize` is a compile-time integer parameter:
///     the compiler stamps out one copy of the function for each sample width,
///     so the slice can be split into fixed-size arrays of exactly `N` bytes.
///     `usize` is the unsigned memory-sized integer.
///     Its siblings are `u32`,
///     `u64` and `i32`,
///     which are fixed-width or signed;
///     `usize` is chosen because Rust indexes slices with it.
///     `mask: i32` is a bank of bits that clears unused low bits in left-aligned PCM.
///     Its siblings `i64` and `u8` are wider or narrower;
///     a 32-bit mask covers every sample width this function converts.
///     `unpack: impl Fn([u8; N]) -> i32 + Clone` is a function value passed in by the caller:
///     `impl Fn(...)` means "any callable type with this signature",
///     the input is one owned array of `N` bytes,
///     and the output is a signed 32-bit integer.
///     The siblings are `&mut impl Fn` (may mutate captured state),
///     a named function pointer `fn([u8; N]) -> i32`,
///     and a `Box<dyn Fn>` heap value;
///     a generic `impl Fn` costs no allocation and inlines the call.
///     The `+ Clone` bound lets the same unpacking function travel with every sample in the iterator.
///     `i32` is the signed 32-bit integer.
///     Its siblings are `i64`,
///     `i16` and `u32`,
///     which are wider,
///     narrower or unsigned;
///     no sample this function converts needs more than 32 bits.
/// Why:
///     AIFF,
///     WAVE and CAF differ only in byte order and width,
///     so the caller supplies the unpacking bytes-to-integer step
///     and this function owns scaling and masking once.
///     One generic loop keeps every width on the same scale,
///     and division by the magnitude of the most negative sample maps that sample to exactly -1.0.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function integers<N extends number>(bytes: Uint8Array, mask: number, unpack: (sample: Uint8Array) => number): Float32Array {
///   return Float32Array.from(chunks(bytes, N), (sample) => scaledInteger(sample, unpack, mask));
/// }
/// ```
pub(crate) fn integers<const N: usize>(
    bytes: &[u8],
    mask: i32,
    unpack: impl Fn([u8; N]) -> i32 + Clone,
) -> Vec<f32> {
    // What:
    //     `bytes.as_chunks::<N>()` splits the byte slice into whole `N`-byte arrays and returns
    //     `(chunks, remainder)`;
    //     the `_` pattern discards the remainder,
    //     because the format checks already prove the data is a whole number of samples.
    //     Each chunk has type `&[u8; N]`.
    // Why:
    //     Reading one fixed-width array at a time is the same shape every container's sample has.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const samples = chunkEveryComplete(bytes, N);
    // ```
    let (samples, _) = bytes.as_chunks::<N>();
    // What:
    //     `samples.iter().zip(std::iter::repeat((unpack, mask))).map(scaled_integer).collect()`
    //     pairs every sample with its own copy of the unpacker and mask and collects the converted floats.
    //     `std::iter::repeat` supplies an endless sequence of the same setting,
    //     `zip` stops at the shorter sample iterator,
    //     `.map(scaled_integer)` calls the named converter,
    //     and `.collect()` writes into a buffer sized from the exact length up front.
    // Why:
    //     `Vec::with_capacity` plus `push` checked the remaining room on every sample and kept LLVM
    //     from converting many samples at once; the iterator form compiles to a tight vector loop.
    //     Carrying the setting with each sample means nothing is captured and the closure rule stays quiet.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Float32Array.from(chunks(bytes, N), (sample) => scaledInteger(sample, unpack, mask));
    // ```
    return samples
        .iter()
        .zip(std::iter::repeat((unpack, mask)))
        .map(scaled_integer)
        .collect();
}

/// What:
///     `scaled_integer` converts one borrowed `N`-byte sample with the unpacker and mask paired beside it.
///     `(&[u8; N], (Unpack, i32))` is one iterator item:
///     a borrowed chunk and its conversion setting.
/// Why:
///     The iterator map needs a named function so the closure rule stays quiet,
///     and pairing the setting with each chunk lets the compiler inline and vectorize the loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scaledInteger<N extends number>(sample: Uint8Array, unpack: (b: Uint8Array) => number, mask: number): number {
///   return (unpack(sample) & mask) / 2 ** (N * 8 - 1);
/// }
/// ```
fn scaled_integer<const N: usize, Unpack: Fn([u8; N]) -> i32>(
    (sample, (unpack, mask)): (&[u8; N], (Unpack, i32))
) -> f32 {
    // What:
    //     `(unpack(*sample) & mask) as f32 / const { (1_u64 << (N * u8::BITS as usize - 1)) as f32 }`
    //     converts one sample and scales it by `2 ** (8N - 1)`.
    //     `*sample` copies the borrowed array out for the unpacker,
    //     `&` is bitwise AND keeping only the significant bits,
    //     and `const { ... }` folds the divisor at compile time.
    // Why:
    //     Folding the divisor lets the loop use a constant multiply instead of keeping a division value in a register.
    //     The sibling `i64` integer path made each sample twice as wide and measured slower.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return (unpack(sample) & mask) / 2 ** (N * 8 - 1);
    // ```
    return (unpack(*sample) & mask) as f32
        / const { (1_u64 << (N * u8::BITS as usize - 1)) as f32 };
}

/// What:
///     `floats<const N: usize>` converts stored 32-bit or 64-bit floating-point samples
///     to the player's 32-bit float buffer without clipping.
///     `const N: usize` is the same compile-time byte width explained on `integers`.
///     `io::Result<Vec<f32>>` is Rust's result type:
///     `Ok(list)` carries the converted samples and `Err(error)` carries why conversion stopped.
/// Why:
///     Finite floating-point samples can legitimately exceed 1.0,
///     so the converter must not clip them,
///     while an infinity or NaN would poison the player's mixer and must be rejected.
///     A 64-bit sample that rounds to infinity in single precision is rejected for the same reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function floats<N extends number>(bytes: Uint8Array, unpack: (sample: Uint8Array) => number): Float32Array {
///   const decoded: number[] = [];
///   for (const sample of chunks(bytes, N)) {
///     const value = Math.fround(unpack(sample));
///     if (!Number.isFinite(value)) throw Object.assign(new Error('non-finite PCM sample'), { kind: 'InvalidData' });
///     decoded.push(value);
///   }
///   return Float32Array.from(decoded);
/// }
/// ```
pub(crate) fn floats<const N: usize>(
    bytes: &[u8],
    unpack: impl Fn([u8; N]) -> f32 + Clone,
) -> io::Result<Vec<f32>> {
    // Split the block into whole samples of `N` bytes, discarding any remainder the format checks forbid.
    let (samples, _) = bytes.as_chunks::<N>();
    // What:
    //     `samples.iter().zip(std::iter::repeat((unpack,))).map(converted_float).collect()`
    //     converts the whole block before any finite check runs.
    //     `converted_float` is the named converter and `repeat((unpack,))` carries the unpacker with each item.
    // Why:
    //     The previous loop checked finiteness and pushed one value at a time,
    //     which left the middle of the block and stopped LLVM vectorizing the conversion.
    //     A second `all(finite_sample)` pass rejects the same bad values in the same finished block.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const decoded = Float32Array.from(chunks(bytes, N), (sample) => unpack(sample));
    // if (!decoded.every(Number.isFinite)) throw Object.assign(new Error('non-finite PCM sample'), { kind: 'InvalidData' });
    // return decoded;
    // ```
    let decoded: Vec<f32> = samples
        .iter()
        .zip(std::iter::repeat((unpack,)))
        .map(converted_float)
        .collect();
    // `all(finite_sample)` is true only when every converted value is finite.
    if !decoded.iter().all(finite_sample) {
        // What:
        //     `Err(Error::new(ErrorKind::InvalidData, "non-finite PCM sample"))` builds the failure result.
        //     `Err` wraps an `io::Error`, the error value carries the category `InvalidData` and a fixed message,
        //     and `return` hands it straight to the caller.
        // Why:
        //     An infinity or NaN cannot play as sound,
        //     so the caller must see an invalid-data error rather than silence or garbage.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw Object.assign(new Error('non-finite PCM sample'), { kind: 'InvalidData' });
        // ```
        return Err(Error::new(ErrorKind::InvalidData, "non-finite PCM sample"));
    }
    // What:
    //     `Ok(decoded)` wraps the finished list as the success variant of `io::Result`.
    // Why:
    //     Every sample passed the finite check, so the conversion succeeded.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return decoded;
    // ```
    return Ok(decoded);
}

/// What:
///     `converted_float` converts one borrowed `N`-byte chunk with the unpacker paired beside it.
///     `(&[u8; N], (Unpack,))` is one iterator item:
///     a borrowed chunk and its single-entry setting.
/// Why:
///     The iterator map needs a named function so the closure rule stays quiet,
///     and pairing the unpacker with each chunk keeps it inline in the vectorized conversion.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function convertedFloat(sample: Uint8Array, unpack: (b: Uint8Array) => number): number {
///   return Math.fround(unpack(sample));
/// }
/// ```
fn converted_float<const N: usize, Unpack: Fn([u8; N]) -> f32>(
    (sample, (unpack,)): (&[u8; N], (Unpack,))
) -> f32 {
    return unpack(*sample);
}

/// What:
///     `finite_sample` reports whether one converted float sample is neither NaN nor an infinity.
///     `&f32` borrows the value,
///     because `Iterator::all` hands its predicate a reference.
/// Why:
///     The second pass calls this named predicate,
///     keeping the closure rule quiet while rejecting
///     the same non-finite samples the early-return loop rejected.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function finiteSample(value: number): boolean { return Number.isFinite(value); }
/// ```
fn finite_sample(value: &f32) -> bool {
    return value.is_finite();
}

/// What:
///     `signed16` converts one block of signed 16-bit samples to interleaved floats.
///     `bytes` and `mask` are the same borrowed byte slice and significant-bit mask `integers` takes.
///     `unpack: impl Fn([u8; size_of::<i16>()]) -> i16 + Clone` is the byte-order reader:
///     its input is one two-byte array and its output is a signed 16-bit integer `i16`
///     (its siblings `i32` and `i64` hold wider values that this stored width never has).
///     The `+ Clone` bound lets the reader travel with each mask in the iterator.
///     `size_of::<i16>()` asks the compiler for the byte width of `i16`,
///     which is two,
///     so the array length is written as the type's own size rather than a number.
/// Why:
///     Big-endian and little-endian containers share the loop but differ in `unpack`,
///     and masking at 16 bits before widening lets LLVM vectorize the contiguous loop on AVX2 and NEON.
///     The scale uses `1.0 / -i16::MIN` (the reciprocal of 32768) as a multiply,
///     which is faster than dividing each sample.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function signed16(bytes: Uint8Array, mask: number, unpack: (word: Uint8Array) => number): Float32Array {
///   const precision = Number(BigInt.asIntN(16, mask));
///   const decoded: number[] = [];
///   for (const word of chunks(bytes, 2)) decoded.push(Math.fround(unpack(word) & precision) * (1 / 32768));
///   return Float32Array.from(decoded);
/// }
/// ```
pub(crate) fn signed16(
    bytes: &[u8],
    mask: i32,
    unpack: impl Fn([u8; size_of::<i16>()]) -> i16 + Clone,
) -> Vec<f32> {
    // What:
    //     `mask as i16` truncates the 32-bit mask to 16 bits.
    //     Keeping the conversion at 16 bits lets LLVM vectorize the contiguous loop on AVX2 and NEON.
    // Why:
    //     Every sample is a 16-bit word,
    //     so a 16-bit mask is enough and the narrow operation vectorizes.
    // Gotcha:
    //     `as` between integer widths in Rust truncates silently instead of throwing.
    //     Here the mask only ever holds the low 16 bits, so nothing significant is lost.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const precision = mask & 0xffff;
    // ```
    let precision = mask as i16;
    // Split the block into two-byte arrays and discard any trailing partial sample.
    let (words, _) = bytes.as_chunks::<{ size_of::<i16>() }>();
    // What:
    //     `words.iter().zip(std::iter::repeat((unpack, precision))).map(signed16_sample).collect()`
    //     pairs every two-byte word with its reader and mask and collects the scaled floats.
    //     `std::iter::repeat` carries the setting and `signed16_sample` is the named converter.
    // Why:
    //     `Vec::with_capacity` plus `push` checked the remaining room per sample and was measured 14.7 times slower;
    //     the iterator chain lets LLVM widen and multiply many samples at once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Float32Array.from(words, (word) => signed16Sample(word, unpack, precision));
    // ```
    return words
        .iter()
        .zip(std::iter::repeat((unpack, precision)))
        .map(signed16_sample)
        .collect();
}

/// What:
///     `signed16_sample` masks and scales one borrowed two-byte word with its reader and precision paired beside it.
///     `(&[u8; size_of::<i16>()], (Unpack, i16))` is one iterator item.
/// Why:
///     The iterator map needs a named function so the closure rule stays quiet,
///     and carrying the setting per word keeps the loop inline and vectorizable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function signed16Sample(word: Uint8Array, unpack: (w: Uint8Array) => number, precision: number): number {
///   return Math.fround(unpack(word) & precision) * (1 / 32768);
/// }
/// ```
fn signed16_sample<Unpack: Fn([u8; size_of::<i16>()]) -> i16>(
    (word, (unpack, precision)): (&[u8; size_of::<i16>()], (Unpack, i16))
) -> f32 {
    // Apply the significant-bit mask after reading the byte order.
    let signed = unpack(*word) & precision;
    // What:
    //     `f32::from(signed) * (1.0 / -f32::from(i16::MIN))` widens the masked integer and scales it by 1/32768.
    //     `f32::from(...)` converts `i16` into a single-precision float,
    //     `-f32::from(i16::MIN)` is the positive magnitude 32768.0,
    //     and multiplying by its reciprocal avoids one division per sample.
    // Why:
    //     A 16-bit sample counts from -32768 to 32767,
    //     so dividing by 32768 maps every value onto the player's -1.0 to nearly +1.0 range.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Math.fround(signed) * (1 / 32768);
    // ```
    return f32::from(signed) * (1.0 / -f32::from(i16::MIN));
}

/// What:
///     `signed8` reads one signed byte and widens it to the shared 32-bit integer sample.
/// Why:
///     AIFF stores signed 8-bit samples without a byte order,
///     and the shared integer converter works on signed 32-bit values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function signed8([sample]: Uint8Array): number { return new Int8Array([sample])[0]; }
/// ```
pub(crate) fn signed8(sample: [u8; 1]) -> i32 {
    return i32::from(i8::from_be_bytes(sample));
}

/// What:
///     `unsigned8` moves an unsigned eight-bit sample's midpoint to signed silence at zero.
/// Why:
///     WAVE and AIFF store unsigned bytes with 128 as silence,
///     while the shared integer converter expects signed values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unsigned8([sample]: Uint8Array): number { return sample - 128; }
/// ```
pub(crate) fn unsigned8([sample]: [u8; 1]) -> i32 {
    return i32::from(sample) + i32::from(i8::MIN);
}

/// What:
///     `signed24_little` reads one little-endian packed 24-bit signed sample from three bytes.
///     `[u8; 3]` is a fixed three-byte array copied by value (its sibling `&[u8]` borrows a slice).
/// Why:
///     WAVE,
///     AIFF-C,
///     CAF,
///     MP4 and Matroska share packed 24-bit little-endian samples.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function signed24Little([low, middle, high]: Uint8Array): number {
///   return new DataView(new Uint8Array([0, low, middle, high]).buffer).getInt32(0, true) >> 8;
/// }
/// ```
pub(crate) fn signed24_little([low, middle, high]: [u8; 3]) -> i32 {
    return i32::from_le_bytes([0, low, middle, high]) >> u8::BITS;
}

/// What:
///     `signed24_big` reads one big-endian packed 24-bit signed sample from three bytes.
/// Why:
///     AIFF,
///     CAF,
///     MP4 and Matroska store packed 24-bit big-endian samples high byte first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function signed24Big([high, middle, low]: Uint8Array): number {
///   return new DataView(new Uint8Array([high, middle, low, 0]).buffer).getInt32(0, false) >> 8;
/// }
/// ```
pub(crate) fn signed24_big([high, middle, low]: [u8; 3]) -> i32 {
    return i32::from_be_bytes([high, middle, low, 0]) >> u8::BITS;
}

/// What:
///     `signed32_little` reads one little-endian four-byte signed sample as signed 32-bit.
/// Why:
///     AIFF-C `23ni`,
///     CAF and Matroska share little-endian 32-bit integer samples.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function signed32Little(word: Uint8Array): number { return new DataView(word.buffer).getInt32(0, true); }
/// ```
pub(crate) fn signed32_little(word: [u8; 4]) -> i32 {
    return i32::from_le_bytes(word);
}

/// What:
///     `signed32_big` reads one big-endian four-byte signed sample as signed 32-bit.
/// Why:
///     AIFF,
///     CAF and Matroska share big-endian 32-bit integer samples.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function signed32Big(word: Uint8Array): number { return new DataView(word.buffer).getInt32(0, false); }
/// ```
pub(crate) fn signed32_big(word: [u8; 4]) -> i32 {
    return i32::from_be_bytes(word);
}

/// What:
///     `float64_big` reads one big-endian double-precision sample and narrows it to the player's single precision.
/// Why:
///     AIFF and CAF store big-endian 64-bit float samples while the player reads 32-bit floats.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function float64Big(word: Uint8Array): number { return Math.fround(new DataView(word.buffer).getFloat64(0, false)); }
/// ```
pub(crate) fn float64_big(word: [u8; 8]) -> f32 {
    return f64::from_be_bytes(word) as f32;
}

/// What:
///     `float64_little` reads one little-endian double-precision sample and narrows it to the player's single precision.
/// Why:
///     CAF and Matroska store little-endian 64-bit float samples while the player reads 32-bit floats.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function float64Little(word: Uint8Array): number { return Math.fround(new DataView(word.buffer).getFloat64(0, true)); }
/// ```
pub(crate) fn float64_little(word: [u8; 8]) -> f32 {
    return f64::from_le_bytes(word) as f32;
}

/// What:
///     `signed64_sample` masks and scales one little-endian eight-byte integer sample.
///     `(&[u8; 8], i64)` is a borrowed sample array paired with the significant-bit mask.
/// Why:
///     WAVE is the only container here with 64-bit integer samples,
///     and its mask needs all 64 bits so the generic 32-bit converter stays narrow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function signed64Sample(word: Uint8Array, mask: bigint): number {
///   return Number(new DataView(word.buffer).getBigInt64(0, true) & mask) / 9223372036854775808;
/// }
/// ```
fn signed64_sample((word, mask): (&[u8; 8], i64)) -> f32 {
    return (i64::from_le_bytes(*word) & mask) as f32
        / const { (1_u64 << (size_of::<i64>() * u8::BITS as usize - 1)) as f32 };
}

/// What:
///     `signed64` converts one block of little-endian 64-bit signed integer samples to floats.
///     `mask` clears unused low bits exactly as on `integers`.
/// Why:
///     WAVE supports 64-bit PCM,
///     and keeping its wider mask and integer type separate keeps the common converter at 32 bits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function signed64(bytes: Uint8Array, mask: bigint): Float32Array {
///   return Float32Array.from(chunks(bytes, 8), (word) => signed64Sample(word, mask));
/// }
/// ```
pub(crate) fn signed64(
    bytes: &[u8],
    mask: i64,
) -> Vec<f32> {
    let (samples, _) = bytes.as_chunks::<{ size_of::<i64>() }>();
    return samples
        .iter()
        .zip(std::iter::repeat(mask))
        .map(signed64_sample)
        .collect();
}

/// What:
///     `const PACKET_FRAMES: u32 = 1152` is the number of audio frames in one playback packet
///     for AIFF and WAVE G.711 streams.
///     `const` marks a compile-time constant and `u32` is the unsigned 32-bit integer.
///     Its siblings `u16`,
///     `u64` and `usize` are narrower or wider.
/// Why:
///     The previous player handed G.711 audio in packets of 1152 frames,
///     taken from Symphonia bf59f2e `symphonia-format-riff/src/common.rs` `MAX_FRAMES_PER_PACKET`,
///     independently of channel count and sample width.
///     Keeping the same packet size keeps seeks and read-ahead windows identical to the old player.
///     `u32` is chosen because the value is small and arithmetic with frame counts uses it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PACKET_FRAMES = 1152;
/// ```
pub(crate) const PACKET_FRAMES: u32 = 1152;

/// What:
///     `const CODES: usize = 1 << u8::BITS` is the number of distinct G.711 codewords.
///     That number is 256:
///     every possible value of one stored byte.
///     `<<` is a bit shift to the left,
///     so `1 << 8` doubles 1 eight times.
///     `usize` is the memory-sized unsigned integer that array lengths and indexes use.
///     Its siblings `u16` and `u32` would also fit 256,
///     but array lengths in this file are `usize`.
/// Why:
///     Both laws encode one sample in one byte and expand by table lookup,
///     so the table's length is the count of all byte values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CODES = 1 << 8;
/// ```
const CODES: usize = 1 << u8::BITS;

/// What:
///     `law_table(mu: bool) -> [f32; CODES]` builds the 256-entry expansion table of one G.711 law.
///     `mu: bool` picks the law:
///     `true` builds mu-law and `false` builds A-law.
///     Its sibling type is the enum `Encoding` in `wave_format.rs`,
///     which the callers use instead of a boolean.
///     `const fn` means the function can run at compile time,
///     and the return type `[f32; CODES]` is a fixed-size array of 256 floats stored inline
///     (its siblings `Vec<f32>` and `&[f32]` grow at run time or borrow).
/// Why:
///     Each stored byte maps to a fixed amplitude,
///     so expanding once at compile time turns every byte in a song into one table lookup.
///     A table baked into the binary costs no work at playback and never changes.
///     The high bit of the stored byte codes the sign for both laws,
///     and both signs of mu-law silence must yield exact integer zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lawTable(mu: boolean): Float32Array {
///   const table = new Float32Array(256);
///   // ... fill each entry ...
///   return table;
/// }
/// ```
const fn law_table(mu: bool) -> [f32; CODES] {
    /// What:
    ///     `SIGN` is the stored byte's top bit,
    ///     where 1 means positive for both G.711 laws.
    ///     `u8` is the unsigned byte type (its siblings `u16` and `u32` are wider).
    /// Why:
    ///     The sign test masks with this one constant instead of a bare hexadecimal number.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const SIGN = 0x80;
    /// ```
    const SIGN: u8 = 0x80;
    /// What:
    ///     `ALTERNATING` is A-law's mask of every other bit (0x55),
    ///     XORed with the stored byte to undo the even-bit inversion the law applies on the wire.
    /// Why:
    ///     A named mask keeps the number out of the arithmetic below.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const ALTERNATING = 0x55;
    /// ```
    const ALTERNATING: u8 = 0x55;
    /// What:
    ///     `BIAS` is mu-law's 0x84 offset (132) added to the linear magnitude.
    ///     `i32` is a signed 32-bit integer (its siblings `u16` and `u64` are unsigned or wider),
    ///     chosen because the shifted magnitudes can exceed 16 bits.
    /// Why:
    ///     The bias is part of mu-law's expansion formula and is named here once.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const BIAS = 0x84;
    /// ```
    const BIAS: i32 = 0x84;
    // What:
    //     `[0.0; CODES]` creates an array of 256 zeros to fill.
    //     `let mut` makes the binding mutable, so entries can be written in the loop.
    // Why:
    //     The compile-time loop below fills every entry once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const table = new Float32Array(256);
    // ```
    let mut table = [0.0; CODES];
    // `let mut index = 0` is a loop cursor: `mut` allows `index += 1` at the bottom of the loop.
    let mut index = 0;
    // Loop over all 256 codewords.
    while index < CODES {
        // `index as u8` narrows the index to the one byte value it stands for.
        let byte = index as u8;
        // What:
        //     `if mu { !byte } else { byte ^ ALTERNATING }` produces the code to decode.
        //     `!byte` is bitwise NOT for `u8` (flips all eight bits),
        //     `^` is bitwise XOR,
        //     and the `if`/`else` expression yields a value, like a ternary in TS.
        // Why:
        //     Mu-law stores the complement of the code,
        //     while A-law inverts every even bit,
        //     so undoing each makes the segment and interval fields read the same way.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const code = mu ? (~byte & 0xff) : (byte ^ ALTERNATING);
        // ```
        let code = if mu { !byte } else { byte ^ ALTERNATING };
        // What:
        //     `(code & 0x70) >> 4` extracts three bits into a segment number 0 to 7.
        //     `&` is bitwise AND and `>>` is a right shift that moves those bits down.
        // Why:
        //     Both laws code the amplitude as a three-bit exponent (segment) and a four-bit interval.
        let segment = (code & 0x70) >> 4;
        // `code & 0x0f` keeps the low four quantization-interval bits, then widens them to signed `i32`.
        let interval = (code & 0x0f) as i32;
        // What:
        //     `magnitude` is the linear amplitude before applying the sign.
        //     Mu-law shifts `interval * 8 + BIAS` left by the segment and subtracts the bias again.
        //     A-law uses `2 * interval + 1` shifted left three bits in segment zero,
        //     and `2 * interval + 1 + 32` shifted left by `segment + 2` in the other segments.
        //     `<<` is a left bit shift, which multiplies by a power of two.
        // Why:
        //     These two formulas are the G.711 expansion curves;
        //     they turn a compact logarithmic code into a linear amplitude.
        // Gotcha:
        //     The `if`/`else` chain is an expression whose last arm is this value;
        //     there is no `return` inside the branches.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const magnitude = mu ? (((interval << 3) + BIAS) << segment) - BIAS
        //   : segment === 0 ? (2 * interval + 1) << 3
        //   : (2 * interval + 1 + 32) << (segment + 2);
        // ```
        let magnitude = if mu {
            (((interval << 3) + BIAS) << segment) - BIAS
        } else if segment == 0 {
            (2 * interval + 1) << 3
        } else {
            (2 * interval + 1 + 32) << (segment + 2)
        };
        // What:
        //     `if byte & SIGN != 0 { magnitude } else { -magnitude }` applies the stored sign bit.
        //     `byte & SIGN` is nonzero when the top bit is set.
        // Why:
        //     Both laws store positive values with the high bit set,
        //     so the same test works for both tables.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const signed = (byte & SIGN) !== 0 ? magnitude : -magnitude;
        // ```
        let signed = if byte & SIGN != 0 {
            magnitude
        } else {
            -magnitude
        };
        // What:
        //     `signed as f32 / -(i16::MIN as f32)` converts the linear integer to a float and divides by 32768.
        //     `i16::MIN` is the constant -32768, the most negative 16-bit signed integer,
        //     and negating it gives the positive divisor 32768.0.
        // Why:
        //     G.711 decoders produce 16-bit-scale integers,
        //     and dividing by 32768 puts them on the same -1.0 to 1.0 scale as every other PCM layout.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // table[index] = signed / 32768;
        // ```
        table[index] = signed as f32 / -(i16::MIN as f32);
        // Advance to the next codeword.
        index += 1;
    }
    // The block's value is the table, which the compiler stores inline in the binary.
    return table;
}

/// What:
///     `alaw(bytes: &[u8]) -> Vec<f32>` expands one block of G.711 A-law bytes
///     into interleaved player samples in channel order.
///     `bytes` is a borrowed byte slice and the returned `Vec<f32>` is an owned list of floats.
/// Why:
///     WAVE,
///     AIFF and CAF all store A-law one byte per sample,
///     and the player expects floats.
///     A table lookup per byte is the fastest expansion the law allows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function alaw(bytes: Uint8Array): Float32Array {
///   return Float32Array.from(bytes, (byte) => TABLE[byte]);
/// }
/// ```
pub(crate) fn alaw(bytes: &[u8]) -> Vec<f32> {
    // What:
    //     `bytes.iter().map(alaw_sample).collect()` expands each stored byte through the named A-law lookup.
    //     `alaw_sample` keeps its own compile-time table and `.collect()` sizes the result once.
    // Why:
    //     The previous `Vec::with_capacity` plus `push` loop was measured 3.8 times slower;
    //     the iterator form lets LLVM expand many bytes at once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Float32Array.from(bytes, alawSample);
    // ```
    return bytes.iter().map(alaw_sample).collect();
}

/// What:
///     `alaw_sample` looks up one borrowed A-law byte in its own compile-time expansion table.
///     `&u8` borrows the byte handed by `Iterator::map`.
/// Why:
///     A named table lookup keeps the closure rule quiet and lets the iterator vectorize the loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function alawSample(byte: number): number {
///   const TABLE = lawTable(false);
///   return TABLE[byte];
/// }
/// ```
fn alaw_sample(byte: &u8) -> f32 {
    /// What:
    ///     `const TABLE: [f32; CODES] = law_table(false);` evaluates the A-law table at compile time
    ///     and stores it inside this function.
    ///     The type is a fixed-size array of `CODES` floats (its siblings `Vec<f32>` and `&[f32]` grow or borrow),
    ///     chosen because the table never changes size.
    /// Why:
    ///     A local constant is built once per binary and needs no lazy initialization at run time.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const TABLE = lawTable(false);
    /// ```
    const TABLE: [f32; CODES] = law_table(false);
    // `usize::from(byte)` widens the byte to an index without a lossy cast.
    return TABLE[usize::from(*byte)];
}

/// What:
///     `mulaw(bytes: &[u8]) -> Vec<f32>` expands one block of G.711 mu-law bytes
///     into interleaved player samples in channel order.
///     It has the same borrowed input and owned float output as `alaw`.
/// Why:
///     Mu-law shares A-law's one-byte storage and differs only in its table,
///     so the same loop with `law_table(true)` produces its samples.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mulaw(bytes: Uint8Array): Float32Array {
///   return Float32Array.from(bytes, (byte) => TABLE[byte]);
/// }
/// ```
pub(crate) fn mulaw(bytes: &[u8]) -> Vec<f32> {
    // What:
    //     `bytes.iter().map(mulaw_sample).collect()` expands each stored byte through the named mu-law lookup.
    //     `mulaw_sample` keeps its own compile-time table and `.collect()` sizes the result once.
    // Why:
    //     The previous `Vec::with_capacity` plus `push` loop was measured 3.8 times slower;
    //     the iterator form lets LLVM expand many bytes at once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Float32Array.from(bytes, mulawSample);
    // ```
    return bytes.iter().map(mulaw_sample).collect();
}

/// What:
///     `mulaw_sample` looks up one borrowed mu-law byte in its own compile-time expansion table.
///     `&u8` borrows the byte handed by `Iterator::map`.
/// Why:
///     A named table lookup keeps the closure rule quiet and lets the iterator vectorize the loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mulawSample(byte: number): number {
///   const TABLE = lawTable(true);
///   return TABLE[byte];
/// }
/// ```
fn mulaw_sample(byte: &u8) -> f32 {
    /// What:
    ///     `TABLE` is the compile-time mu-law expansion table,
    ///     the same fixed-size array type as the A-law table.
    /// Why:
    ///     Each stored byte maps to one table entry,
    ///     so expansion is a single lookup per byte.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const TABLE = lawTable(true);
    /// ```
    const TABLE: [f32; CODES] = law_table(true);
    // `usize::from(byte)` widens the byte to an index without a lossy cast.
    return TABLE[usize::from(*byte)];
}

/// What:
///     `tests` is the sidecar file with the converter value and error checks.
/// Why:
///     The checks cover every 16-bit value and the old wide-integer formulas without lengthening this file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // tests in pcm_tests.ts
/// ```
#[cfg(test)]
#[path = "pcm_tests.rs"]
mod tests;
