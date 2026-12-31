//! FLAC frame headers and checksums,
//! ported to safe Rust from FFmpeg n9.1.
//! `libavcodec/flac.c` (Copyright (c) 2009 Justin Ruggles) and
//! `libavcodec/flacdata.c` (Copyright (c) 2003 Alex Beregszaszi).
//! Modified on 2026-12-31 to parse a borrowed prefix independently of its container.
//! LGPL-3.0-or-later.

/// Borrow the same bit reader as the subframes and return the same invalid-data errors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Bits, invalid } from "./flac_bits";
/// ```
use super::bits::{
    Bits,
    invalid,
};
/// The public reader returns standard I/O results to fit file and memory sources alike.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in. Throw an Error to propagate invalid input.
/// ```
use std::io;

/// What:
/// a small copyable record of the fields needed for packet boundaries and timing.
/// Why:
/// a scanner can validate a candidate without decoding or allocating any sound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FrameHeader = Readonly<{ channels: number, bitsPerSample: number,
///   samples: number, sampleRate: number, number: bigint, variableBlockSize: boolean,
///   headerBytes: number, assignment: number }>;
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FrameHeader {
    /// Number of samples per interleaved output frame,
    /// between one and eight.
    pub channels: u8,
    /// Original width before stereo decorrelation,
    /// resolved against STREAMINFO.
    pub bits_per_sample: u8,
    /// Number of samples per channel in this block.
    pub samples: u32,
    /// Samples per second,
    /// or zero when the container must supply the STREAMINFO rate.
    pub sample_rate: u32,
    /// Index of the first sample for a variable-block stream,
    /// otherwise index of this block.
    pub number: u64,
    /// Which meaning to give `number`.
    pub variable_block_size: bool,
    /// Prefix length through the header checksum,
    /// in bytes.
    pub header_bytes: usize,
    /// Retain the four wire bits until the channel samples are reconstructed.
    pub(super) assignment: u8,
}

/// The right sample is encoded relative to the left one.
/// Smaller codes use independent channels.
pub(super) const LEFT_SIDE: u8 = 8;
/// The left sample is encoded relative to the right one.
pub(super) const RIGHT_SIDE: u8 = 9;
/// The average and difference represent the original stereo pair.
pub(super) const MID_SIDE: u8 = 10;

/// FLAC's four-bit block size code.
/// Zero entries need special handling.
const BLOCK_LENGTHS: [u32; 16] = [
    0, 192, 576, 1152, 2304, 4608, 0, 0, 256, 512, 1024, 2048, 4096, 8192, 16384, 32768,
];
/// Code zero means STREAMINFO.
/// Codes 12 through 14 carry another field.
const RATES: [u32; 12] = [
    0, 88200, 176400, 192000, 8000, 16000, 22050, 24000, 32000, 44100, 48000, 96000,
];
/// Code zero means STREAMINFO.
/// Code three is reserved.
const WIDTHS: [u8; 8] = [0, 8, 12, 0, 16, 20, 24, 32];

/// What:
/// compute one byte's contribution to the frame CRC ahead of playback.
/// Why:
/// a table saves eight polynomial steps per byte of compressed audio.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const table = Uint16Array.from({ length: 256 }, (_, byte) => remainder(byte << 8));
/// ```
const fn crc_table() -> [u16; 256] {
    // FFmpeg AV_CRC_16_ANSI uses the FLAC polynomial x^16 + x^15 + x^2 + 1.
    const POLYNOMIAL: u16 = 0x8005;
    // One entry per possible input byte.
    let mut table = [0; 256];
    let mut byte = 0;
    while byte < table.len() {
        // Start with the byte at the high end.
        let mut value = (byte as u16) << u8::BITS;
        let mut steps = 0;
        while steps < u8::BITS {
            // Discard each leading bit after accounting for its contribution.
            value = if value & (1 << (u16::BITS - 1)) != 0 {
                (value << 1) ^ POLYNOMIAL
            } else {
                value << 1
            };
            steps += 1;
        }
        table[byte] = value;
        byte += 1;
    }
    return table;
}

/// The contribution of each byte to a full eight-byte CRC update.
/// Applying a zero byte advances an existing remainder by eight polynomial steps.
const fn crc_positions() -> [[u16; 256]; 8] {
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

/// Compute the frame CRC over every byte including any fractional final word.
pub(super) fn crc16(bytes: &[u8]) -> u16 {
    // Independent byte lookups in a word can execute together on modern CPUs.
    static TABLE: [[u16; 256]; 8] = crc_positions();
    let mut value = 0_u16;
    let (words, tail) = bytes.as_chunks::<8>();
    for &[a, b, c, d, e, f, g, h] in words {
        // Feed the previous remainder into the leading two bytes in network order.
        let [high, low] = value.to_be_bytes();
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
    for &byte in tail {
        let index = (value >> u8::BITS) ^ u16::from(byte);
        value = (value << u8::BITS) ^ TABLE[0][usize::from(index)];
    }
    return value;
}

/// Header CRC using the FLAC polynomial x^8 + x^2 + x + 1 (FFmpeg AV_CRC_8_ATM).
pub(super) fn crc8(bytes: &[u8]) -> u8 {
    // Even a complete header is short enough to check bit by bit.
    const POLYNOMIAL: u8 = 0x07;
    let mut value = 0_u8;
    for &byte in bytes {
        value ^= byte;
        for _ in 0..u8::BITS {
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
/// FLAC extends UTF-8's integer encoding through seven bytes,
/// beyond Unicode.
/// Why:
/// avoid accepting a false sync in compressed data with a bad continuation byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// while (remaining--) number = (number << 6n) | continuation();
/// ```
fn read_number(
    bits: &mut Bits<'_>,
    variable: bool,
) -> io::Result<u64> {
    // `?` forwards a truncated header before any arithmetic on a missing field.
    let first = bits.small(8)?;
    let width = first.leading_ones();
    if width == 0 {
        // A plain seven-bit value.
        return Ok(u64::from(first));
    }
    // Six bytes fit the fixed-block 31-bit frame index. Seven fit a 36-bit sample index.
    if width == 1 || width > 7 || (width == 7 && !variable) {
        return Err(invalid("FLAC frame number has an invalid prefix"));
    }
    // Remove leading ones and the zero separating them from the payload.
    let mut number = u64::from(first & (u8::MAX >> width));
    for _ in 1..width {
        // Continuations begin with binary 10.
        if bits.small(2)? != 0b10 {
            return Err(invalid("FLAC frame number has an invalid continuation"));
        }
        number = (number << 6) | bits.read(6)?;
    }
    // The shortest encoding wins. One byte has seven data bits. After two bytes each
    // additional byte contributes six payload bits but costs one bit in the prefix.
    let shorter_bits = if width == 2 { 7 } else { 5 * (width - 1) + 1 };
    if number < (1_u64 << shorter_bits) {
        return Err(invalid("FLAC frame number uses more bytes than required"));
    }
    return Ok(number);
}

/// What:
/// parse a FLAC frame at the start of `packet` and validate the header CRC.
/// Why:
/// the stream reader needs timing before it knows where the next packet starts.
/// `bits_per_sample` is the STREAMINFO width or zero if the frame must specify it.
///
/// # Errors
///
/// Returns an invalid-data error for truncation,
/// reserved fields,
/// a depth mismatch or bad CRC.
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
    let mut bits = Bits::new(packet);
    if bits.read(15)? != 0x7ffc {
        return Err(invalid("FLAC frame sync is missing"));
    }
    let variable_block_size = bits.small(1)? != 0;
    let block_code = bits.small(4)?;
    let rate_code = bits.small(4)?;
    let assignment = bits.small(4)?;
    let width_code = bits.small(3)?;
    if bits.small(1)? != 0 || width_code == 3 || assignment > MID_SIDE {
        return Err(invalid("FLAC header uses a reserved field"));
    }
    let channels = if assignment < LEFT_SIDE {
        assignment + 1
    } else {
        2
    };
    // The three-bit code indexes all eight entries.
    let explicit = WIDTHS[usize::from(width_code)];
    if explicit != 0 && bits_per_sample != 0 && explicit != bits_per_sample {
        return Err(invalid("FLAC frame depth disagrees with STREAMINFO"));
    }
    let depth = explicit.max(bits_per_sample);
    if !(4..=32).contains(&depth) {
        return Err(invalid("FLAC sample width must be 4 through 32 bits"));
    }
    // A short final frame is allowed, even if its length is below the stream minimum.
    let number = read_number(&mut bits, variable_block_size)?;
    let samples = match block_code {
        0 => return Err(invalid("FLAC block size code zero is reserved")),
        6 => u32::from(bits.small(8)?) + 1,
        7 => (bits.read(16)? + 1) as u32,
        other => BLOCK_LENGTHS[usize::from(other)],
    };
    // FLAC_MAX_BLOCKSIZE in libavcodec/flac.h.
    if samples > u32::from(u16::MAX) {
        return Err(invalid("FLAC block exceeds 65535 samples per channel"));
    }
    // Explicit rates are in kHz, Hz or tens of Hz depending on the code.
    let sample_rate = match rate_code {
        12 => u32::from(bits.small(8)?) * 1000,
        13 => bits.read(16)? as u32,
        14 => bits.read(16)? as u32 * 10,
        15 => return Err(invalid("FLAC sample rate code 15 is reserved")),
        other => RATES[usize::from(other)],
    };
    if rate_code != 0 && sample_rate == 0 {
        return Err(invalid("FLAC explicit sample rate is zero"));
    }
    // Reading the checksum byte proves the prefix through it is present.
    bits.small(8)?;
    let header_bytes = packet.len() - bits.unread_bytes();
    if crc8(&packet[..header_bytes]) != 0 {
        return Err(invalid("FLAC header checksum mismatch"));
    }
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

/// Header-only probes work without a payload or frame footer.
#[cfg(test)]
#[path = "flac_header_tests.rs"]
mod tests;
