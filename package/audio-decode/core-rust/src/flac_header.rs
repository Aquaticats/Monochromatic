//! What:
//!     FLAC frame headers and checksums,
//!     ported to safe Rust from FFmpeg n9.1.
//!     The checksums cover the frame header and the compressed frame body,
//!     and a parsed `FrameHeader` holds the fields a packet boundary and the sample clock need.
//! Why:
//!     The stream reader needs timing before it knows where the next packet starts,
//!     and a container can hand the decoder one frame without its own metadata.
//!     The port follows `libavcodec/flac.c` (Copyright (c) 2009 Justin Ruggles) and
//!     `libavcodec/flacdata.c` (Copyright (c) 2003 Alex Beregszaszi),
//!     modified on 2026-12-31 to parse a borrowed prefix independently of its container.
//!     LGPL-3.0-or-later.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function frameHeader(packet: Uint8Array, bitsPerSample: number): FrameHeader;
//! export function crc8(bytes: Uint8Array): number;
//! export function crc16(bytes: Uint8Array): number;
//! ```

/// What:
///     `super` names the parent `flac` module.
///     From it this file borrows `Bits`,
///     the MSB-first bit reader,
///     and `invalid`,
///     the helper that builds an `io::Error` with the invalid-data category.
/// Why:
///     The frame header and the subframes read bits the same way,
///     so both share one reader and one way to reject corrupt fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Bits, invalid } from './flac_bits.ts';
/// ```
use super::bits::{
    Bits,
    invalid,
};
/// What:
///     `std::io` is Rust's standard input and output module,
///     and `io` is its module path for `io::Result` and `io::Error`.
/// Why:
///     The public reader returns standard I/O results to fit file and memory sources alike,
///     and a malformed header must answer with an error rather than a sentinel value.
///     In TS a function would throw an `Error`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in. Throw an Error to propagate invalid input.
/// ```
use std::io;

/// What:
///     `FrameHeader` is a small copyable record of the fields needed for packet boundaries and timing.
///     `#[derive(Clone, Copy, Debug, Eq, PartialEq)]` asks the compiler to generate code
///     that copies every field,
///     prints the record for tests,
///     and compares two headers by value.
/// Why:
///     A scanner can validate a candidate without decoding or allocating any sound,
///     and callers pass the header on by value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FrameHeader = Readonly<{
///   channels: number;
///   bitsPerSample: number;
///   samples: number;
///   sampleRate: number;
///   number: bigint;
///   variableBlockSize: boolean;
///   headerBytes: number;
///   assignment: number;
/// }>;
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FrameHeader {
    /// What:
    ///     `channels: u8` is the number of interleaved channels,
    ///     between one and eight.
    ///     Its siblings `u16`,
    ///     `u32`,
    ///     `u64` and `usize` are wider integer types;
    ///     they are unnecessary because the wire field holds at most eight channels.
    /// Why:
    ///     The decoder uses the count to split one block into channel planes,
    ///     and the wire format's three-bit field plus the stereo codes limits it to eight.
    ///     `u64` and `usize` would widen every channel loop for a value that never exceeds eight.
    pub channels: u8,
    /// What:
    ///     `bits_per_sample: u8` is the original sample width in bits before stereo decorrelation,
    ///     resolved against the stream's STREAMINFO depth when the header leaves it implicit.
    /// Why:
    ///     The decoder scales samples from this width and checks that a side channel has one extra bit.
    ///     `u8` holds FLAC's 4 through 32 bit range;
    ///     its wider siblings `u32` and `usize` would not add range.
    pub bits_per_sample: u8,
    /// What:
    ///     `samples: u32` is the number of samples per channel in this block.
    /// Why:
    ///     The sample count advances the playback clock,
    ///     and `u32` matches the 16-bit block-length field and its largest permitted block of 65535;
    ///     `u16` cannot hold the widest block and `u64` or `usize` would widen the arithmetic for no gain.
    pub samples: u32,
    /// What:
    ///     `sample_rate: u32` is the stream's samples per second from this header,
    ///     or zero when the header delegates the rate to STREAMINFO.
    /// Why:
    ///     The decoder checks a coded rate against the stream layout,
    ///     and explicit rates are in hertz up to 655350,
    ///     which fits `u32` and matches the other rates in the crate;
    ///     its siblings `u16` and `u8` are too narrow and `u64` wider than needed.
    pub sample_rate: u32,
    /// What:
    ///     `number: u64` is either the index of the first sample in a variable-block stream
    ///     or the block index of a fixed-block stream.
    ///     `u64` is a 64-bit unsigned integer;
    ///     its siblings `u32`,
    ///     `usize` and `i64` are narrower or signed.
    /// Why:
    ///     FLAC encodes up to a 36-bit sample number,
    ///     and a variable-block stream can therefore exceed the 32-bit fixed-block frame index.
    ///     `u32` would truncate a long recording,
    ///     `usize` varies by platform,
    ///     and `i64` would accept negative numbers the wire format cannot carry.
    pub number: u64,
    /// What:
    ///     `variable_block_size: bool` says which meaning `number` has:
    ///     `true` means `number` is a first-sample number,
    ///     and `false` means it is a block index.
    /// Why:
    ///     The stream maps both shapes onto one sample position,
    ///     so the caller needs the bit that chose the encoding.
    pub variable_block_size: bool,
    /// What:
    ///     `header_bytes: usize` is the prefix length through the header checksum in bytes.
    ///     `usize` is the machine's index width;
    ///     its siblings `u32` and `u64` would need casts at every slice access.
    /// Why:
    ///     The decoder starts reading subframes after the header,
    ///     and a candidate scanner advances by this many bytes to the next possible frame.
    pub header_bytes: usize,
    /// What:
    ///     `assignment: u8` retains the four-bit channel assignment code until channel samples are reconstructed.
    /// Why:
    ///     The subframe reader uses the code to add one bit to the stereo difference channel,
    ///     and keeping the raw code avoids repeating the three-way comparison later.
    pub(super) assignment: u8,
}

/// What:
///     `LEFT_SIDE: u8` is the channel assignment code meaning the left channel is coded plainly
///     and the right channel is stored as left minus right.
///     Its sibling `RIGHT_SIDE` stores the right channel and the difference,
///     and `MID_SIDE` stores the average and the difference.
/// Why:
///     Stereo decorrelation needs one extra bit on the difference channel,
///     and the assignment code tells the decoder which channel that is.
///     `u8` matches the four-bit wire field derived from the header.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LEFT_SIDE = 8;
/// ```
pub(super) const LEFT_SIDE: u8 = 8;
/// What:
///     `RIGHT_SIDE: u8` is the assignment code with the right channel plain and the difference first.
///     Its siblings are `LEFT_SIDE` and `MID_SIDE`.
/// Why:
///     The decoder orders the two channels differently for each stereo code,
///     so the code has to be retained until restoration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RIGHT_SIDE = 9;
/// ```
pub(super) const RIGHT_SIDE: u8 = 9;
/// What:
///     `MID_SIDE: u8` is the assignment code with the average and difference channels.
///     Its siblings are `LEFT_SIDE` and `RIGHT_SIDE`.
/// Why:
///     Codes above this value are reserved,
///     and this constant is the boundary the header check uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MID_SIDE = 10;
/// ```
pub(super) const MID_SIDE: u8 = 10;

/// What:
///     `BLOCK_LENGTHS: [u32; 16]` maps a four-bit block size code to its sample count per channel.
///     Entries zero,
///     six and seven are placeholders because those codes use special handling.
/// Why:
///     Most block lengths have one standard value,
///     so a table replaces a long conditional chain in the hot header parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BLOCK_LENGTHS = [0, 192, 576, 1152, 2304, 4608, 0, 0, 256, 512, 1024, 2048, 4096, 8192, 16384, 32768];
/// ```
const BLOCK_LENGTHS: [u32; 16] = [
    0, 192, 576, 1152, 2304, 4608, 0, 0, 256, 512, 1024, 2048, 4096, 8192, 16384, 32768,
];
/// What:
///     `RATES: [u32; 12]` maps a four-bit sample rate code below twelve to a rate in hertz.
///     Entry zero delegates the rate to STREAMINFO,
///     and codes twelve through fifteen are handled outside the table.
/// Why:
///     Common FLAC rates fit a tiny table,
///     and looking one up is cheaper than comparing every possible value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RATES = [0, 88200, 176400, 192000, 8000, 16000, 22050, 24000, 32000, 44100, 48000, 96000];
/// ```
const RATES: [u32; 12] = [
    0, 88200, 176400, 192000, 8000, 16000, 22050, 24000, 32000, 44100, 48000, 96000,
];
/// What:
///     `WIDTHS: [u8; 8]` maps a three-bit sample width code to bits per sample.
///     Code zero delegates to STREAMINFO and code three is reserved.
/// Why:
///     FLAC stores a few common widths compactly,
///     and the table keeps the parser free of repeated match arms.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WIDTHS = [0, 8, 12, 0, 16, 20, 24, 32];
/// ```
const WIDTHS: [u8; 8] = [0, 8, 12, 0, 16, 20, 24, 32];

/// What:
///     Compute one byte's contribution to the frame CRC ahead of playback.
///     `const fn` runs this at compile time,
///     and the returned table has one `u16` entry per possible input byte.
/// Why:
///     A table saves eight polynomial steps per byte of compressed audio,
///     and the FLAC frame checksum is verified for every decoded frame.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const table = Uint16Array.from({ length: 256 }, (_, byte) => remainder(byte << 8));
/// ```
const fn crc_table() -> [u16; 256] {
    // FFmpeg AV_CRC_16_ANSI uses the FLAC polynomial x^16 + x^15 + x^2 + 1.
    /// What:
    ///     `POLYNOMIAL: u16` is that CRC-16 polynomial in its low 16 bits,
    ///     and the local constant is visible only inside this function.
    /// Why:
    ///     Naming the polynomial beside the loop that shifts by it
    ///     keeps the number from reading as an unexplained magic value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const POLYNOMIAL = 0x8005;
    /// ```
    const POLYNOMIAL: u16 = 0x8005;
    // One entry per possible input byte.
    // `let mut table = [0; 256]` creates a fixed 256-entry array on the stack;
    // the `mut` marker allows the loop below to fill each slot.
    let mut table = [0; 256];
    // `let mut byte = 0` is the loop index, starting at the first table entry.
    let mut byte = 0;
    // Fill one table entry for every possible byte value.
    while byte < table.len() {
        // Start with the byte at the high end of the 16-bit remainder.
        // `<<` shifts left and discards bits that pass the top.
        let mut value = (byte as u16) << u8::BITS;
        let mut steps = 0;
        // Advance one polynomial step for each of the eight bits of the byte.
        while steps < u8::BITS {
            // Discard each leading bit after accounting for its contribution.
            // `&` masks one bit and `^` is exclusive-or.
            // A leading one is folded back with the polynomial; a leading zero only shifts.
            value = if value & (1 << (u16::BITS - 1)) != 0 {
                (value << 1) ^ POLYNOMIAL
            } else {
                value << 1
            };
            steps += 1;
        }
        // Store the finished remainder for this input byte.
        table[byte] = value;
        byte += 1;
    }
    // The tail expression has no semicolon, so it is this function's return value:
    // the completed lookup table.
    return table;
}

/// The contribution of each byte to a full eight-byte CRC update.
/// Applying a zero byte advances an existing remainder by eight polynomial steps.
const fn crc_positions() -> [[u16; 256]; 8] {
    // What:
    //     `[crc_table(); 8]` repeats the first table eight times into an array of arrays,
    //     and `let mut tables` lets each of the later slices be built by the loop.
    // Why:
    //     The fast CRC reads eight independent bytes per update,
    //     and each position needs the base table shifted by the eleven polynomial steps that a zero byte adds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tables = Array.from({ length: 8 }, () => crcTable());
    // ```
    let mut tables = [crc_table(); 8];
    let mut pos = 1;
    while pos < tables.len() {
        let mut byte = 0;
        while byte < 256 {
            let prior = tables[pos - 1][byte];
            // The high byte feeds back into the base polynomial table.
            tables[pos][byte] = (prior << 8) ^ tables[0][(prior >> 8) as usize];
            byte += 1;
        }
        pos += 1;
    }
    return tables;
}

/// What:
///     Compute the FLAC frame CRC-16 over every byte including any fractional final word.
///     The result is zero for a complete valid frame.
/// Why:
///     Every decoded frame and every candidate tail frame is verified with this checksum,
///     and processing eight bytes at once keeps the cost low beside subframe decoding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function crc16(bytes: Uint8Array): number {
///   const table = crcPositions();
///   let value = 0;
///   for (const word of chunksOfEight(bytes)) {
///     value = table[7][word[0] ^ high(value)]
///       ^ table[6][word[1] ^ low(value)]
///       ^ table[5][word[2]] ^ table[4][word[3]]
///       ^ table[3][word[4]] ^ table[2][word[5]]
///       ^ table[1][word[6]] ^ table[0][word[7]];
///   }
///   for (const byte of tail(bytes)) value = (value << 8) ^ table[0][(value >> 8) ^ byte];
///   return value;
/// }
/// ```
pub(super) fn crc16(bytes: &[u8]) -> u16 {
    // Independent byte lookups in a word can execute together on modern CPUs.
    /// What:
    ///
    ///     A `static` is a value with one address for the whole program run;
    ///     this one is initialised once by the compiler from the constant function above.
    /// Why:
    ///     Building the 8-by-256 table calls the polynomial loop thousands of times,
    ///     so it must happen once at compile time rather than on every frame CRC.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const TABLE = crcPositions();
    /// ```
    static TABLE: [[u16; 256]; 8] = crc_positions();
    // What:
    //     `0_u16` is a 16-bit unsigned zero with a type suffix,
    //     and `let mut value` lets the loop replace it with each running remainder.
    // Why:
    //     The remainder always fits a `u16` because the polynomial is degree 16.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let value = 0;
    // ```
    let mut value = 0_u16;
    // What:
    //     `bytes.as_chunks::<8>()` splits the slice into complete eight-byte arrays and a remainder slice.
    //     The tuple pattern `(words, tail)` binds both halves at once.
    // Why:
    //     The parallel CRC reads one whole eight-byte word at a time,
    //     and the remaining fewer-than-eight bytes need a separate byte loop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [words, tail] = chunksOfEight(bytes);
    // ```
    let (words, tail) = bytes.as_chunks::<8>();
    // `for &[a, b, c, d, e, f, g, h] in words` walks each eight-byte array,
    // and the `&[a, ...]` pattern copies each `u8` out of the borrowed array by position.
    for &[a, b, c, d, e, f, g, h] in words {
        // Feed the previous remainder into the leading two bytes in network order.
        // `to_be_bytes` splits the 16-bit remainder into its high byte first.
        let [high, low] = value.to_be_bytes();
        // What:
        //     The eight lookups are combined with `^`,
        //     Rust's bitwise exclusive-or operator.
        //     TypeScript writes the same operator for integers with `^`.
        // Why:
        //     Each table row absorbs one byte at its position in the word,
        //     and exclusive-or combines the independent polynomial contributions.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // value = TABLE[7][a ^ high] ^ TABLE[6][b ^ low] ^ TABLE[5][c] ^ TABLE[4][d]
        //   ^ TABLE[3][e] ^ TABLE[2][f] ^ TABLE[1][g] ^ TABLE[0][h];
        // ```
        value = TABLE[7][usize::from(a ^ high)]
            ^ TABLE[6][usize::from(b ^ low)]
            ^ TABLE[5][usize::from(c)]
            ^ TABLE[4][usize::from(d)]
            ^ TABLE[3][usize::from(e)]
            ^ TABLE[2][usize::from(f)]
            ^ TABLE[1][usize::from(g)]
            ^ TABLE[0][usize::from(h)];
    }
    // At most seven trailing bytes remain after the parallel updates.
    // `for &byte in tail` copies each `u8` out of the borrowed slice for the byte loop.
    for &byte in tail {
        // What:
        //     `(value >> u8::BITS) ^ u16::from(byte)` combines the high byte of the remainder
        //     with the next input byte.
        //     `>>` is an unsigned right shift, and `u16::from(byte)` widens the byte.
        // Why:
        //     A single-byte update feeds the input byte in at the low end of the register.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const index = (value >>> 8) ^ byte;
        // ```
        let index = (value >> u8::BITS) ^ u16::from(byte);
        // Shift the remainder up for the next byte and fold in the table entry.
        value = (value << u8::BITS) ^ TABLE[0][usize::from(index)];
    }
    // The tail expression returns the final CRC remainder.
    return value;
}

/// Header CRC using the FLAC polynomial x^8 + x^2 + x + 1 (FFmpeg AV_CRC_8_ATM).
pub(super) fn crc8(bytes: &[u8]) -> u8 {
    // Even a complete header is short enough to check bit by bit.
    /// What:
    ///     `POLYNOMIAL: u8` is the eight-bit FLAC header polynomial with its top bit omitted,
    ///     stored only inside this function.
    /// Why:
    ///     The loop below folds each leading bit back with this polynomial,
    ///     and naming it shows where the two hex digits come from.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const POLYNOMIAL = 0x07;
    /// ```
    const POLYNOMIAL: u8 = 0x07;
    // Start with a zero remainder and accumulate every byte of the header.
    let mut value = 0_u8;
    for &byte in bytes {
        // Feed the next byte into the remainder before shifting its eight bits.
        value ^= byte;
        // `0..u8::BITS` is a half-open range that runs eight times, once per bit.
        for _ in 0..u8::BITS {
            // Fold a leading one with the polynomial; a leading zero only shifts.
            value = if value & (1 << (u8::BITS - 1)) != 0 {
                (value << 1) ^ POLYNOMIAL
            } else {
                value << 1
            };
        }
    }
    return value;
}

/// What:
///     FLAC extends UTF-8's integer encoding through seven bytes,
///     beyond Unicode.
///     `read_number` reads one such coded frame or sample number from the bit reader,
///     and `variable` says whether the seven-byte form is allowed.
/// Why:
///     The coded number is the first variable-length field of a frame header,
///     and the strict continuation checks avoid accepting a false sync in compressed data.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// while (remaining--) number = (number << 6n) | continuation();
/// ```
fn read_number(
    bits: &mut Bits<'_>,
    variable: bool,
) -> io::Result<u64> {
    // What:
    //     `bits.small(8)?` reads one byte from the bit reader.
    //     The `?` is Rust's propagation operator:
    //     on `Err` it returns the error from `read_number`,
    //     and on `Ok` it yields the byte.
    // Why:
    //     A truncated header must fail before any arithmetic on a missing field,
    //     and the first byte's leading ones decide the whole number encoding.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = bits.read(8); // throws on truncated input
    // ```
    let first = bits.small(8)?;
    // What:
    //     `first.leading_ones()` counts how many of the byte's high bits are one.
    //     The result is an integer in the 0 through 8 range,
    //     and the comparison below decides how many continuation bytes follow.
    // Why:
    //     The number of leading ones in the first byte is the length code,
    //     so no separate length field exists on the wire.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const width = Math.clz32(first) ^ 32; // count leading ones
    // ```
    let width = first.leading_ones();
    if width == 0 {
        // A plain seven-bit value.
        // What:
        //     `Ok(u64::from(first))` wraps the byte converted to `u64` as a success result.
        // Why:
        //     A first byte starting with zero already holds the entire number in its low seven bits.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return BigInt(first);
        // ```
        return Ok(u64::from(first));
    }
    // Six bytes fit the fixed-block 31-bit frame index.
    // Seven fit a 36-bit sample index.
    if width == 1 || width > 7 || (width == 7 && !variable) {
        // What:
        //     `Err(invalid(...))` wraps the invalid-data error in the failure variant of `io::Result`.
        //     Its sibling `Ok` wraps a successful value.
        // Why:
        //     A one-leading-one prefix, more than seven bytes or a seven-byte fixed-block number
        //     cannot be a valid FLAC number,
        //     and the header parser has no partial answer to return.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw invalid('FLAC frame number has an invalid prefix');
        // ```
        return Err(invalid("FLAC frame number has an invalid prefix"));
    }
    // Remove leading ones and the zero separating them from the payload.
    // What:
    //     `u8::MAX >> width` is an unsigned shift that fills with zeros,
    //     producing a mask with its highest `width` bits cleared.
    //     `first & mask` keeps the payload bits, and `u64::from` widens them.
    // Why:
    //     The first byte carries the high payload bits after the length prefix.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let number = BigInt(first & (0xff >>> width));
    // ```
    let mut number = u64::from(first & (u8::MAX >> width));
    // Read each continuation byte and append its six payload bits.
    for _ in 1..width {
        // Continuations begin with binary 10.
        // `0b10` is a binary literal for the value two.
        if bits.small(2)? != 0b10 {
            // A continuation byte without the `10` prefix makes the number malformed.
            return Err(invalid("FLAC frame number has an invalid continuation"));
        }
        // Shift the accumulated value up six bits and append the continuation's payload.
        number = (number << 6) | bits.read(6)?;
    }
    // The shortest encoding wins.
    // One byte has seven data bits.
    // After two bytes each additional byte contributes six payload bits but costs one bit in the prefix.
    // What:
    //     `shorter_bits` is the number of payload bits the next shorter encoding would carry.
    //     `1_u64 << shorter_bits` is the smallest number that needs this many bytes.
    // Why:
    //     FLAC rejects overlong encodings so a header has exactly one valid byte sequence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const shorterBits = width === 2 ? 7 : 5 * (width - 1) + 1;
    // if (number < (1n << BigInt(shorterBits))) throw invalid('overlong number');
    // ```
    let shorter_bits = if width == 2 { 7 } else { 5 * (width - 1) + 1 };
    if number < (1_u64 << shorter_bits) {
        // The value would fit in fewer bytes, so the encoding is not canonical.
        return Err(invalid("FLAC frame number uses more bytes than required"));
    }
    // Hand back the decoded number with a success result.
    return Ok(number);
}

/// What:
///     `frame_header` parses a FLAC frame at the start of `packet` and validates the header CRC.
///     `bits_per_sample` is the STREAMINFO width or zero if the frame must specify it.
/// Why:
///     The stream reader needs timing before it knows where the next packet starts,
///     and a matching header alone cannot establish that the rest of the frame is intact.
///
/// # Errors
///
/// Returns an invalid-data error for truncation,
/// reserved fields,
/// a depth mismatch or a bad CRC.
/// A matching header alone cannot establish that the rest of the frame is intact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function frameHeader(packet: Uint8Array, bitsPerSample: number): FrameHeader;
/// ```
pub fn frame_header(
    packet: &[u8],
    bits_per_sample: u8,
) -> io::Result<FrameHeader> {
    // The 14 sync bits and the reserved zero occupy the first 15 bits.
    // What:
    //     `Bits::new(packet)` borrows the packet bytes and starts a fresh MSB-first bit cursor.
    //     `let mut bits` makes the cursor reassignable as fields are read.
    // Why:
    //     Every following field is packed tightly without byte alignment,
    //     so a plain byte slice cannot address the fields directly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bits = new Bits(packet);
    // ```
    let mut bits = Bits::new(packet);
    // What:
    //     `bits.read(15)?` reads the 15-bit sync and reserved field.
    //     `0x7ffc` is the FLAC sync code followed by the reserved zero.
    //     The `?` returns an error if the packet is shorter than the field.
    // Why:
    //     Checking the sync first stops compressed data or another format from being parsed as a frame.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (bits.read(15) !== 0x7ffc) throw invalid('FLAC frame sync is missing');
    // ```
    if bits.read(15)? != 0x7ffc {
        return Err(invalid("FLAC frame sync is missing"));
    }
    // The next single bit selects variable-block sample numbering.
    let variable_block_size = bits.small(1)? != 0;
    // The four-bit block-size code selects a table entry or an explicit length.
    let block_code = bits.small(4)?;
    // The four-bit rate code selects a table entry or an explicit rate.
    let rate_code = bits.small(4)?;
    // The four-bit channel assignment code says how channels are coded.
    let assignment = bits.small(4)?;
    // The three-bit width code selects a sample depth.
    let width_code = bits.small(3)?;
    if bits.small(1)? != 0 || width_code == 3 || assignment > MID_SIDE {
        // What:
        //     The condition rejects a reserved low bit,
        //     the reserved width code three,
        //     and channel assignment codes above the stereo mid-side code.
        // Why:
        //     RFC 9639 section 9 reserves these bit patterns,
        //     and a reserved value has no defined sample layout to decode.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (bits.read(1) !== 0 || widthCode === 3 || assignment > 10) throw invalid('reserved field');
        // ```
        return Err(invalid("FLAC header uses a reserved field"));
    }
    // Independent channel assignments encode the channel count as code plus one;
    // the three stereo codes at eight and above always mean two channels.
    // What:
    //     `if assignment < LEFT_SIDE { ... } else { ... }` is a conditional expression:
    //     its value is the chosen branch's last expression without a semicolon.
    // Why:
    //     The same four-bit assignment field holds either an independent channel count
    //     or one of the three two-channel decorrelation modes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const channels = assignment < LEFT_SIDE ? assignment + 1 : 2;
    // ```
    let channels = if assignment < LEFT_SIDE {
        assignment + 1
    } else {
        2
    };
    // The three-bit code indexes all eight entries.
    // What:
    //     `usize::from(width_code)` widens the three-bit code to the slice index type,
    //     and `WIDTHS[...]` indexes the eight-entry table.
    //     The cast is explicit because Rust will not index with a `u8` directly.
    // Why:
    //     The code is wire data and can address any of the eight table entries.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const explicit = WIDTHS[widthCode];
    // ```
    let explicit = WIDTHS[usize::from(width_code)];
    if explicit != 0 && bits_per_sample != 0 && explicit != bits_per_sample {
        // An explicit width that disagrees with STREAMINFO would make the decoder scale samples wrongly.
        return Err(invalid("FLAC frame depth disagrees with STREAMINFO"));
    }
    // Either the header or STREAMINFO supplies the width;
    // `max` picks the nonzero one and checks the result below.
    let depth = explicit.max(bits_per_sample);
    // FLAC allows 4 through 32 bits per sample, so a smaller or larger depth is corrupt.
    if !(4..=32).contains(&depth) {
        return Err(invalid("FLAC sample width must be 4 through 32 bits"));
    }
    // A short final frame is allowed,
    // even if its length is below the stream minimum.
    let number = read_number(&mut bits, variable_block_size)?;
    // What:
    //     `match block_code` compares the four-bit code against fixed patterns and a catch-all arm.
    //     Arm `0` rejects the reserved code,
    //     arm `6` reads an eight-bit block length and adds one,
    //     arm `7` reads a sixteen-bit length and adds one,
    //     and the catch-all indexes `BLOCK_LENGTHS`.
    // Why:
    //     The same four-bit field has three shapes:
    //     a table entry,
    //     a one-byte explicit size,
    //     and a two-byte explicit size,
    //     with two reserved codes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let samples: number;
    // if (blockCode === 0) throw invalid('reserved block size');
    // else if (blockCode === 6) samples = bits.read(8) + 1;
    // else if (blockCode === 7) samples = bits.read(16) + 1;
    // else samples = BLOCK_LENGTHS[blockCode];
    // ```
    let samples = match block_code {
        0 => return Err(invalid("FLAC block size code zero is reserved")),
        6 => u32::from(bits.small(8)?) + 1,
        7 => (bits.read(16)? + 1) as u32,
        other => BLOCK_LENGTHS[usize::from(other)],
    };
    // FLAC_MAX_BLOCKSIZE in libavcodec/flac.h.
    // `u32::from(u16::MAX)` widens the 16-bit maximum so both sides compare as `u32`.
    if samples > u32::from(u16::MAX) {
        // A longer block cannot fit the 16-bit frame size limits and the decoder's sample buffer.
        return Err(invalid("FLAC block exceeds 65535 samples per channel"));
    }
    // Explicit rates are in kHz, Hz or tens of Hz depending on the code.
    // What:
    //     `match rate_code` picks the rate source:
    //     code 12 reads a byte of kilohertz,
    //     code 13 reads a two-byte hertz value,
    //     code 14 reads a two-byte tens-of-hertz value,
    //     code 15 is reserved,
    //     and every other code indexes `RATES`.
    // Why:
    //     FLAC stores the common rates in a table and rare rates in the frame,
    //     and each explicit unit needs its own scale factor.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let sampleRate: number;
    // if (rateCode === 12) sampleRate = bits.read(8) * 1000;
    // else if (rateCode === 13) sampleRate = bits.read(16);
    // else if (rateCode === 14) sampleRate = bits.read(16) * 10;
    // else if (rateCode === 15) throw invalid('reserved rate');
    // else sampleRate = RATES[rateCode];
    // ```
    let sample_rate = match rate_code {
        12 => u32::from(bits.small(8)?) * 1000,
        13 => bits.read(16)? as u32,
        14 => bits.read(16)? as u32 * 10,
        15 => return Err(invalid("FLAC sample rate code 15 is reserved")),
        other => RATES[usize::from(other)],
    };
    if rate_code != 0 && sample_rate == 0 {
        // A coded rate of zero has no meaningful clock;
        // only code zero may delegate to STREAMINFO.
        return Err(invalid("FLAC explicit sample rate is zero"));
    }
    // What:
    //     `bits.small(8)?` consumes the header CRC byte.
    //     Its value is checked below by recomputing the CRC over the header bytes,
    //     so the read result itself is discarded.
    // Why:
    //     Reading the byte proves the prefix through the checksum is present in the packet,
    //     and the `?` turns a truncated header into an error at this point.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // bits.read(8);
    // ```
    bits.small(8)?;
    // What:
    //     `packet.len() - bits.unread_bytes()` is the number of bytes the parser has passed.
    //     The subtraction excludes the unread tail from the whole packet length.
    // Why:
    //     The header length is needed to find where the subframes start and to verify the CRC over exactly the header.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const headerBytes = packet.length - bits.unreadBytes();
    // ```
    let header_bytes = packet.len() - bits.unread_bytes();
    if crc8(&packet[..header_bytes]) != 0 {
        // `&packet[..header_bytes]` borrows the header prefix only;
        // a nonzero CRC8 means the header was corrupted in transit.
        return Err(invalid("FLAC header checksum mismatch"));
    }
    // What:
    //     `Ok(FrameHeader { ... })` builds the success variant around the record
    //     using field shorthand: each field name takes the local variable of the same name.
    //     The function has no trailing semicolon here, but `return` still names the value explicitly.
    // Why:
    //     The caller receives every validated field in one value,
    //     and reaching this point means all header checks passed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { channels, bitsPerSample: depth, samples, sampleRate, number,
    //   variableBlockSize, headerBytes, assignment };
    // ```
    return Ok(FrameHeader {
        channels,
        bits_per_sample: depth,
        samples,
        sample_rate,
        number,
        variable_block_size,
        header_bytes,
        assignment,
    });
}

/// What:
///     The `tests` module holds header-only probes that work without a payload or frame footer.
/// Why:
///     Tests stay in a sidecar file while the package rule requires them beside their code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './flac_header_tests.ts';
/// ```
#[cfg(test)]
#[path = "flac_header_tests.rs"]
mod tests;
