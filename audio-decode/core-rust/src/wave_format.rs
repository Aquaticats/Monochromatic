// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     Interpret the WAVE format chunk and describe how to turn a block of bytes into one audio frame.
//!     The format chunk names the compression tag,
//!     channel count,
//!     sample rate,
//!     block alignment and bit depth,
//!     and the extensible form adds a valid-bits count,
//!     speaker mask and subtype identifier.
//! Why:
//!     WAVE files store integer and floating-point PCM,
//!     G.711 A-law and mu-law and both block ADPCM variants,
//!     and this file checks which layout a file declares before any sample is decoded.
//!     It is a Rust port of FFmpeg n9.1 `ff_get_wav_header` and `parse_waveformatex`
//!     in `libavformat/riffdec.c` (copyright 2000 Fabrice Bellard,
//!     LGPL 2.1 or later).
//!     This port keeps samples in file order for uncompressed audio,
//!     G.711 and block ADPCM.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class Format {
//!   static read(input: Read, size: number): Format;
//!   framesPerBlock(): number;
//! }
//! export function readFormat(input: Read, size: number): Format;
//! ```

/// What:
///     `std::io` is Rust's standard input and output module.
///     `io` is the module path for `io::Result`,
///     `Error` is the shared error type,
///     `ErrorKind` names the broad error category,
///     and `Read` is the trait a byte source implements.
/// Why:
///     The format reader reports bad data or an unsupported encoding so the caller can retry another decoder with the source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: an Error with a kind, and a source with read().
/// ```
use std::io::{
    self,
    Error,
    ErrorKind,
    Read,
};

/// What:
///     `PCM` is the WAVE format tag 1 for integer PCM,
///     which comes from the codec table in FFmpeg's `libavformat/riff.c`.
///     `u32` is the unpacked tag type used in the match below (its siblings `u16` and `u8` are narrower).
/// Why:
///     The format tag selects the sample encoding together with the bit depth.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PCM = 1;
/// ```
const PCM: u32 = 1;
/// What:
///     `IEEE_FLOAT` is the WAVE format tag 3 for IEEE floating-point samples from the same table.
/// Why:
///     Float samples can share bit depths with integers,
///     so the tag and width must be matched together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const IEEE_FLOAT = 3;
/// ```
const IEEE_FLOAT: u32 = 3;
/// What:
///     `ALAW` is the WAVE format tag 6 for G.711 A-law from FFmpeg's RIFF audio table.
/// Why:
///     G.711 stores one byte per sample and needs the matching law decoder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ALAW = 6;
/// ```
const ALAW: u32 = 6;
/// What:
///     `MULAW` is the WAVE format tag 7 for G.711 mu-law.
/// Why:
///     Mu-law shares one-byte storage with A-law but uses its own table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MULAW = 7;
/// ```
const MULAW: u32 = 7;
/// What:
///     `EXTENSIBLE` is the WAVEFORMATEXTENSIBLE tag 0xfffe,
///     which moves the real encoding into the extension's subtype identifier.
///     `u16` matches the two-byte format tag field.
/// Why:
///     A file using this tag stores its codec and precision in the extension read by `read_extension`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EXTENSIBLE = 0xfffe;
/// ```
const EXTENSIBLE: u16 = 0xfffe;
/// What:
///     `MEDIA_SUBTYPE` is the twelve-byte tail of FFmpeg's `FF_MEDIASUBTYPE_BASE_GUID` from `libavformat/riff.h`.
///     The first four bytes name the codec only when the rest of its identifier matches these bytes.
///     The type is a fixed-size array of twelve bytes stored inline
///     (its siblings `&[u8]` and `Vec<u8>` borrow or grow).
/// Why:
///     Comparing the identifier tail prevents decoding another namespace's subtype as a WAVE codec.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MEDIA_SUBTYPE = [0x00, 0x00, 0x10, 0x00, 0x80, 0x00, 0x00, 0xaa, 0x00, 0x38, 0x9b, 0x71];
/// ```
const MEDIA_SUBTYPE: [u8; 12] = [
    0x00, 0x00, 0x10, 0x00, 0x80, 0x00, 0x00, 0xaa, 0x00, 0x38, 0x9b, 0x71,
];

/// What:
///     `Encoding` is the sample layout a checked format selected:
///     the two G.711 laws,
///     unsigned eight-bit samples,
///     signed integers of several widths,
///     IEEE floats or one block ADPCM layout.
///     `#[derive(Clone, Copy)]` writes the code that passes a value by copying,
///     so a caller can use an encoding without taking it away from the reader.
/// Why:
///     The decoder chooses its conversion once per block from this enum
///     instead of matching the raw format tag and bit depth for every sample.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Encoding = 'A-law' | 'mu-law' | 'ADPCM' | 'u8' | 'i16' | 'i24' | 'i32' | 'i64' | 'f32' | 'f64';
/// ```
#[derive(Clone, Copy)]
pub(super) enum Encoding {
    /// What:
    ///     `ALaw` expands one byte per channel according to G.711 A-law.
    /// Why:
    ///     A-law files use the shared A-law table.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'A-law'
    /// ```
    ALaw,
    /// What:
    ///     `MuLaw` expands one byte per channel according to G.711 mu-law.
    /// Why:
    ///     Mu-law files use the shared mu-law table.
    MuLaw,
    /// What:
    ///     `Unsigned8` is unsigned samples with silence at the midpoint (128).
    /// Why:
    ///     8-bit WAVE PCM is stored unsigned while the player uses signed floats.
    Unsigned8,
    /// What:
    ///     `Signed16` is a signed two-byte integer sample.
    /// Why:
    ///     16-bit PCM is the most common WAVE layout.
    Signed16,
    /// What:
    ///     `Signed24` is a signed three-byte integer packed without a fourth byte.
    /// Why:
    ///     24-bit PCM stores exactly three bytes per sample.
    Signed24,
    /// What:
    ///     `Signed32` is a signed four-byte integer sample.
    /// Why:
    ///     32-bit integer PCM needs the wider converter.
    Signed32,
    /// What:
    ///     `Signed64` is a signed eight-byte integer sample.
    /// Why:
    ///     64-bit integer PCM widens through the generic integer converter.
    Signed64,
    /// What:
    ///     `Float32` is an IEEE single-precision sample.
    /// Why:
    ///     IEEE float PCM stores 32-bit floats directly.
    Float32,
    /// What:
    ///     `Float64` is an IEEE double-precision sample narrowed to the player's float.
    /// Why:
    ///     IEEE float PCM can also store 64-bit doubles.
    Float64,
    /// What:
    ///     `Adpcm(Layout)` is block-compressed ADPCM with independent predictor history per block.
    ///     The `Layout` payload records the frames per block and which packing applies.
    /// Why:
    ///     Both IMA and Microsoft ADPCM decode one self-contained block at a time.
    Adpcm(
        /// The checked ADPCM block layout (frames per block and packing).
        super::adpcm::Layout,
    ),
}

/// What:
///     `Format` is the checked description of how a WAVE file stores its samples.
///     `pub(super)` shares its fields with the WAVE reader and its decoder.
/// Why:
///     The reader needs the frame width for seeking and block sizing as well as for decoding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Format = { rate: number; channels: number; frameBytes: number; encoding: Encoding; mask: bigint };
/// ```
pub(super) struct Format {
    /// What:
    ///     `rate: u32` is the sample rate on the source timeline,
    ///     in frames per second.
    ///     `u32` matches the four-byte WAVE rate field;
    ///     its siblings `u16` and `u64` are narrower or wider.
    /// Why:
    ///     Seeking and duration arithmetic use the rate as a divisor and multiplier.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// rate: number;
    /// ```
    pub(super) rate: u32,
    /// What:
    ///     `channels: u16` is the samples per frame in interleaved file order.
    ///     `u16` matches the two-byte channel field.
    /// Why:
    ///     The frame width and the speaker-mask check use the channel count.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// channels: number;
    /// ```
    pub(super) channels: u16,
    /// What:
    ///     `frame_bytes: u16` is the bytes in one complete stored block,
    ///     the WAVE block alignment.
    ///     `u16` matches the two-byte alignment field (its siblings `u32` and `usize` are wider).
    /// Why:
    ///     PCM and G.711 have one audio frame per block,
    ///     while ADPCM blocks hold many frames.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// frameBytes: number;
    /// ```
    pub(super) frame_bytes: u16,
    /// What:
    ///     `encoding` is the interpretation of each sample's bytes selected at parse time.
    /// Why:
    ///     The decoder switches on it once per block.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// encoding: Encoding;
    /// ```
    pub(super) encoding: Encoding,
    /// What:
    ///     `mask: i64` sets only the significant bits of a left-aligned integer sample.
    ///     `i64` holds a full 64-bit mask (its siblings `i32` and `u8` are narrower).
    /// Why:
    ///     Extensible PCM can declare fewer valid bits than the container width uses.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// mask: bigint;
    /// ```
    pub(super) mask: i64,
}

/// What:
///     The `impl Format` block holds the block-frame query.
/// Why:
///     The WAVE reader and the playback probe both need the frames per block for duration and seek math.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods on Format
/// ```
impl Format {
    /// What:
    ///     `frames_per_block` returns the number of audio frames in one stored block.
    ///     WAVE `nBlockAlign` addresses compressed blocks and individual uncompressed samples differently.
    /// Why:
    ///     Duration and absolute seeks use the verified samples-per-block value for compressed formats,
    ///     while every uncompressed and G.711 frame is one block.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// framesPerBlock(): number { return this.encoding.kind === 'ADPCM' ? this.encoding.layout.frames : 1; }
    /// ```
    pub(super) fn frames_per_block(&self) -> u64 {
        // What:
        //     `match self.encoding { Encoding::Adpcm(layout) => u64::from(layout.frames), _ => 1 }`
        //     returns the ADPCM layout's frame count or one for every other encoding.
        //     `Encoding::Adpcm(layout)` destructures the payload by value (the enum is `Copy`),
        //     and `u64::from(...)` widens the count for the caller's frame math.
        // Why:
        //     A compressed block expands to several frames while an uncompressed block is one frame.
        return match self.encoding {
            Encoding::Adpcm(layout) => u64::from(layout.frames),
            _ => 1,
        };
    }
}

/// What:
///     `read_extension` reads the WAVEFORMATEXTENSIBLE extension and returns its subtype and valid bits.
///     `input: &mut impl Read` borrows any byte source exclusively while reading the extension,
///     `size: u32` is the format chunk's declared byte length,
///     and `channels: u16` is the channel count for the speaker-mask check.
/// Why:
///     The extension names the real codec subtype and how many bits of each sample are valid;
///     integer samples can use fewer bits than their container,
///     for example 24 in 32.
///
/// # Errors
/// Returns errors for a short extension,
/// an inconsistent length,
/// an unknown extension size or subtype identifier or a speaker mask whose bit count differs from the channel count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readExtension(input: Read, size: number, channels: number): [subtype: number, precision: number] {
///   // read cbSize, valid bits, channel mask and subtype GUID, validating each
/// }
/// ```
fn read_extension(
    input: &mut impl Read,
    size: u32,
    channels: u16,
) -> io::Result<(u32, u16)> {
    /// What:
    ///     `BASE_BYTES` is the eighteen-byte WAVEFORMATEX base:
    ///     the sixteen PCM fields plus cbSize.
    ///     `u32` matches the chunk length type.
    /// Why:
    ///     The base size bounds the declared extension length against the chunk size.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const BASE_BYTES = 18;
    /// ```
    const BASE_BYTES: u32 = 18;
    /// What:
    ///     `EXTENSION_BYTES` is the twenty-two defined extension bytes:
    ///     valid bits (2),
    ///     channel mask (4) and the sixteen-byte subtype GUID.
    ///     `u16` matches cbSize and the valid-bits field.
    /// Why:
    ///     Only exactly this many extension bytes have a known meaning.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const EXTENSION_BYTES = 22;
    /// ```
    const EXTENSION_BYTES: u16 = 22;
    // What:
    //     The check rejects a format chunk too short to hold the base and the full extension.
    //     `BASE_BYTES + u32::from(EXTENSION_BYTES)` widens the extension count for the comparison.
    // Why:
    //     The extension read below assumes all twenty-four remaining bytes exist.
    if size < BASE_BYTES + u32::from(EXTENSION_BYTES) {
        return Err(Error::new(
            ErrorKind::InvalidData,
            "short WAVE format extension",
        ));
    }
    // What:
    //     `let mut extra = [0; size_of::<u16>() + EXTENSION_BYTES as usize];` makes a twenty-four-byte zeroed array
    //     holding cbSize (two bytes) plus the twenty-two extension bytes.
    //     A fixed-size array includes the whole extension and cannot force an allocation from an oversized format chunk.
    // Why:
    //     One fixed read reads every extension field without crossing the chunk boundary.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const extra = new Uint8Array(2 + EXTENSION_BYTES);
    // input.readExactly(extra);
    // ```
    let mut extra = [0; size_of::<u16>() + EXTENSION_BYTES as usize];
    // Read exactly the twenty-four extension bytes.
    input.read_exact(&mut extra)?;
    // What:
    //     `u16::from_le_bytes([extra[0], extra[1]])` reads the little-endian cbSize field,
    //     the extension's own byte count.
    //     WAVE stores words least-significant byte first.
    // Why:
    //     The declared length must be consistent with the chunk size and the known extension size.
    let declared = u16::from_le_bytes([extra[0], extra[1]]);
    // What:
    //     The condition rejects a declared length smaller than the known extension,
    //     or one that runs past the chunk's declared size.
    //     `BASE_BYTES + u32::from(declared) > size` adds the base to the extension count.
    // Why:
    //     Both a short and an overlapping extension would misplace the fields after it.
    if declared < EXTENSION_BYTES || BASE_BYTES + u32::from(declared) > size {
        return Err(Error::new(
            ErrorKind::InvalidData,
            "inconsistent WAVE extension length",
        ));
    }
    // Extra codec data can change how samples are packed, even under the PCM tag.
    if declared != EXTENSION_BYTES {
        return Err(Error::new(
            ErrorKind::Unsupported,
            "unknown WAVE extension data",
        ));
    }
    // Read the little-endian valid-bits count at bytes two and three.
    let precision = u16::from_le_bytes([extra[2], extra[3]]);
    // What:
    //     `u32::from_le_bytes([extra[4], extra[5], extra[6], extra[7]])` reads the four-byte speaker mask.
    // Why:
    //     Each set bit names one speaker position for a channel.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const speakers = new DataView(extra.buffer).getUint32(4, true);
    // ```
    let speakers = u32::from_le_bytes([extra[4], extra[5], extra[6], extra[7]]);
    // What:
    //     The check rejects a nonzero speaker mask whose set-bit count differs from the channel count.
    //     `speakers != 0` allows an unspecified mask,
    //     `speakers.count_ones()` counts the set bits,
    //     and `u32::from(channels)` widens the channel count.
    // Why:
    //     A mask naming another number of channels than the file declares is an inconsistent layout.
    if speakers != 0 && speakers.count_ones() != u32::from(channels) {
        return Err(Error::new(
            ErrorKind::Unsupported,
            "inconsistent WAVE speaker mask",
        ));
    }
    // What:
    //     `extra[12..] != MEDIA_SUBTYPE` compares the last twelve bytes of the sixteen-byte GUID with the expected tail.
    //     `extra[12..]` borrows from byte twelve to the end (the subtype bytes fill bytes eight through eleven).
    // Why:
    //     Comparing the identifier tail prevents decoding another namespace's subtype as a PCM codec.
    if extra[12..] != MEDIA_SUBTYPE {
        return Err(Error::new(
            ErrorKind::Unsupported,
            "unknown WAVE subtype identifier",
        ));
    }
    // What:
    //     `u32::from_le_bytes([extra[8], extra[9], extra[10], extra[11]])` reads the subtype's first four bytes.
    // Why:
    //     Those four bytes name the real codec once the GUID tail matched.
    let subtype = u32::from_le_bytes([extra[8], extra[9], extra[10], extra[11]]);
    // What:
    //     `Ok((subtype, precision))` wraps the codec tag and valid-bits count as the success pair.
    // Why:
    //     The caller matches the subtype like an ordinary format tag and applies the valid-bits mask.
    return Ok((subtype, precision));
}

/// What:
///     `read_format` reads the fixed WAVE format prefix and,
///     where present,
///     the extensible format fields or ADPCM extension,
///     returning the checked format.
///     `input` is the byte source and `size: u32` the format chunk's declared byte length.
/// Why:
///     The caller skips any remaining bytes up to the next RIFF chunk,
///     so this function reads exactly the fields it needs in order and validates every divisor.
///
/// # Errors
/// Returns invalid-data errors for short or inconsistent chunks and unsupported errors for unknown layouts or codec extensions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readFormat(input: Read, size: number): Format {
///   // read tag, channels, rate, blockAlign, bits, then dispatch on tag
/// }
/// ```
pub(super) fn read_format(
    input: &mut impl Read,
    size: u32,
) -> io::Result<Format> {
    /// What:
    ///     `LEGACY_SIZE` is the fourteen-byte WAVE format chunk without a width field;
    ///     `PCM_SIZE` is the sixteen-byte WAVEFORMAT chunk through bit depth.
    ///     `u32` matches the chunk length type.
    /// Why:
    ///     A legacy chunk lacks the bit-depth field,
    ///     and FFmpeg assumes an eight-bit sample in that case.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const LEGACY_SIZE = 14;
    /// ```
    const LEGACY_SIZE: u32 = 14;
    /// What:
    ///     `PCM_SIZE` is the full sixteen-byte WAVEFORMAT prefix through bit depth.
    /// Why:
    ///     A chunk of this size or larger carries the complete fixed WAVEFORMAT fields.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const PCM_SIZE = 16;
    /// ```
    const PCM_SIZE: u32 = 16;
    // What:
    //     The condition accepts only the fourteen-byte legacy size or a chunk at least sixteen bytes long.
    //     Any other size is shorter than even the fixed fields.
    // Why:
    //     A short chunk cannot hold the format tag,
    //     channels,
    //     rate and frame width.
    if size != LEGACY_SIZE && size < PCM_SIZE {
        return Err(Error::new(
            ErrorKind::InvalidData,
            "short WAVE format chunk",
        ));
    }
    // What:
    //     `let mut fields = [0; PCM_SIZE as usize];` is a sixteen-byte zeroed array for the fixed fields.
    //     `let prefix = size.min(PCM_SIZE) as usize;` is how many bytes to read:
    //     all sixteen for a modern chunk or only fourteen for a legacy one.
    // Why:
    //     Reading the exact prefix keeps the source at the start of any extension.
    let mut fields = [0; PCM_SIZE as usize];
    let prefix = size.min(PCM_SIZE) as usize;
    // Read the fixed prefix bytes.
    input.read_exact(&mut fields[..prefix])?;
    // What:
    //     The four reads below take the little-endian format tag,
    //     channel count,
    //     sample rate and the frame's block alignment from the fixed layout.
    //     `u16::from_le_bytes` and `u32::from_le_bytes` read little-endian words,
    //     and square brackets index the array by byte offset.
    // Why:
    //     These are the WAVEFORMAT fields that describe every encoding.
    let tag = u16::from_le_bytes([fields[0], fields[1]]);
    let channels = u16::from_le_bytes([fields[2], fields[3]]);
    let rate = u32::from_le_bytes([fields[4], fields[5], fields[6], fields[7]]);
    // Ignore the declared byte rate. The frame width and sample rate determine it exactly.
    let frame_bytes = u16::from_le_bytes([fields[12], fields[13]]);
    // What:
    //     `let bits = if size == LEGACY_SIZE { u8::BITS as u16 } else { u16::from_le_bytes([fields[14], fields[15]]) };`
    //     reads the bit depth, or assumes eight bits for a legacy chunk.
    //     `u8::BITS as u16` is eight widened for the comparison's type.
    // Why:
    //     A fourteen-byte chunk has no width field and FFmpeg assumes eight bits.
    let bits = if size == LEGACY_SIZE {
        u8::BITS as u16
    } else {
        u16::from_le_bytes([fields[14], fields[15]])
    };
    // What:
    //     `if matches!(tag, super::adpcm::IMA | super::adpcm::MICROSOFT)` tests the two ADPCM format tags.
    //     The block branch rejects a zero rate or block size,
    //     reads the ADPCM layout extension through `Layout::read`,
    //     and returns the format with the ADPCM encoding and an all-ones mask.
    //     `super::adpcm::...` names the constants in the sibling `adpcm` module,
    //     and the layout validates channels,
    //     alignment and samples per block.
    // Why:
    //     Adaptive differential PCM uses block alignment and samples per block together,
    //     and its extension layout differs from PCM's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (tag === IMA || tag === MICROSOFT) {
    //   if (rate === 0 || frameBytes === 0) throw invalid("zero ADPCM rate or block size");
    //   const layout = Layout.read(input, size, tag, channels, frameBytes, bits);
    //   return { rate, channels, frameBytes, encoding: { kind: 'ADPCM', layout }, mask: -1n };
    // }
    // ```
    if matches!(tag, super::adpcm::IMA | super::adpcm::MICROSOFT) {
        // Reject a zero rate or block size before they are used as divisors.
        if rate == 0 || frame_bytes == 0 {
            return Err(Error::new(
                ErrorKind::InvalidData,
                "zero ADPCM rate or block size",
            ));
        }
        // Read and validate the ADPCM extension from the source.
        let layout = super::adpcm::Layout::read(input, size, tag, channels, frame_bytes, bits)?;
        // What:
        //     `Ok(Format { ... })` wraps the ADPCM format:
        //     the checked fields and the layout payload.
        //     `mask: -1` keeps every bit of the decoded samples.
        // Why:
        //     The reader and the block decoder work from these checked values.
        return Ok(Format {
            rate,
            channels,
            frame_bytes,
            encoding: Encoding::Adpcm(layout),
            mask: -1,
        });
    }
    // What:
    //     `let (codec, precision) = if tag == EXTENSIBLE { read_extension(input, size, channels)? } else { ... };`
    //     resolves the codec tag and valid-bits count.
    //     An extensible chunk reads its extension through `read_extension`.
    //     Any other chunk with at least eighteen bytes reads the two-byte cbSize and rejects a nonzero value,
    //     as FFmpeg does for Cool Edit's floating-point extra bytes under the ordinary PCM tag.
    //     Otherwise the tag is widened with `u32::from` and the precision is the bit depth.
    // Why:
    //     WAVEFORMATEXTENSIBLE moves the codec tag into its extension,
    //     and other extra codec data must be refused rather than misread as PCM.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let [codec, precision] = tag === EXTENSIBLE ? readExtension(input, size, channels) : [tag, bits];
    // ```
    let (codec, precision) = if tag == EXTENSIBLE {
        read_extension(input, size, channels)?
    } else {
        // What:
        //     `if size >= PCM_SIZE + size_of::<u16>() as u32 { ... }` checks for extra codec bytes after the sixteen fixed bytes.
        //     `let mut extra = [0; size_of::<u16>()]; input.read_exact(&mut extra)?;` reads the two-byte cbSize.
        //     `u16::from_le_bytes(extra) != 0` rejects nonzero extra data as unsupported.
        // Why:
        //     Cool Edit writes floating-point samples with extra bytes under the PCM tag;
        //     recognizing them only to refuse avoids decoding them as integer PCM.
        if size >= PCM_SIZE + size_of::<u16>() as u32 {
            let mut extra = [0; size_of::<u16>()];
            input.read_exact(&mut extra)?;
            if u16::from_le_bytes(extra) != 0 {
                return Err(Error::new(
                    ErrorKind::Unsupported,
                    "unknown WAVE codec extension",
                ));
            }
        }
        // The tag is the codec and the bit depth is the precision.
        (u32::from(tag), bits)
    };
    // What:
    //     `match (codec, bits) { ... }` selects the sample encoding from the codec tag and bit depth together.
    //     G.711 laws take eight-bit codes,
    //     PCM covers 8,
    //     16,
    //     24,
    //     32 and 64 bits,
    //     and IEEE float covers 32 and 64 bits.
    //     The final pattern catches every other combination as unsupported.
    // Why:
    //     Integer and floating-point samples can have identical widths,
    //     so both fields must match together.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const encoding = lookup(codec, bits);
    // if (encoding === undefined) throw Object.assign(new Error("unsupported WAVE sample encoding"), { kind: 'Unsupported' });
    // ```
    let encoding = match (codec, bits) {
        (ALAW, 8) => Encoding::ALaw,
        (MULAW, 8) => Encoding::MuLaw,
        (PCM, 8) => Encoding::Unsigned8,
        (PCM, 16) => Encoding::Signed16,
        (PCM, 24) => Encoding::Signed24,
        (PCM, 32) => Encoding::Signed32,
        (PCM, 64) => Encoding::Signed64,
        (IEEE_FLOAT, 32) => Encoding::Float32,
        (IEEE_FLOAT, 64) => Encoding::Float64,
        // Any other combination needs a decoder or width this reader does not have.
        _ => {
            return Err(Error::new(
                ErrorKind::Unsupported,
                "unsupported WAVE sample encoding",
            ));
        }
    };
    // What:
    //     The check rejects a zero rate,
    //     channel count or frame width,
    //     any of which would divide by zero or divide a buffer length into nothing.
    // Why:
    //     Seeking and duration arithmetic use all three as divisors.
    if rate == 0 || channels == 0 || frame_bytes == 0 {
        return Err(Error::new(
            ErrorKind::InvalidData,
            "zero WAVE rate, channels or frame width",
        ));
    }
    // What:
    //     `let expected = u32::from(channels) * (u32::from(bits) / u8::BITS);` is the width the frame should have:
    //     every channel's stored sample bytes.
    //     Both factors widen to `u32` before multiplying to catch counts that overflow a 16-bit block size.
    // Why:
    //     A block alignment that differs from the sample layout would shift every channel.
    let expected = u32::from(channels) * (u32::from(bits) / u8::BITS);
    // Reject a frame width that does not equal the channel count times the stored sample width.
    if expected != u32::from(frame_bytes) {
        return Err(Error::new(
            ErrorKind::Unsupported,
            "unsupported WAVE frame packing",
        ));
    }
    // What:
    //     `let significant = if precision == 0 { bits } else { precision };` picks the valid-bits count:
    //     zero means the whole stored width is valid.
    // Why:
    //     WAVEFORMATEXTENSIBLE may declare fewer valid bits than the container width.
    let significant = if precision == 0 { bits } else { precision };
    // What:
    //     The check rejects a valid-bit count above the stored width,
    //     and any nonzero precision on a non-PCM codec.
    // Why:
    //     More valid bits than the container holds cannot exist,
    //     and G.711 or float encodings have fixed widths.
    if significant > bits || (codec != PCM && significant != bits) {
        return Err(Error::new(
            ErrorKind::Unsupported,
            "unsupported WAVE sample precision",
        ));
    }
    // What:
    //     `-1_i64 << (bits - significant)` shifts all ones left by the number of unused low bits,
    //     clearing exactly those bits.
    //     The shift is less than sixty-four because the stored width is at most sixty-four and the significant count is at least one.
    // Why:
    //     Left-aligned samples keep their declared precision in the top bits.
    let mask = -1_i64 << (bits - significant);
    // What:
    //     `Ok(Format { ... })` wraps the finished non-ADPCM format record:
    //     the checked fields,
    //     the selected encoding and the precision mask.
    // Why:
    //     The reader uses this record for block decoding and seeking.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { rate, channels, frameBytes, encoding, mask };
    // ```
    return Ok(Format {
        rate,
        channels,
        frame_bytes,
        encoding,
        mask,
    });
}
