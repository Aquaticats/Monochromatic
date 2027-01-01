// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     Read the Apple Lossless magic cookie:
//!     the big-endian configuration block a CAF or MP4 file stores for the decoder.
//!     It carries the maximum frames per packet,
//!     the bit depth,
//!     the predictor history constants,
//!     the number of channels and the sample rate.
//! Why:
//!     A decoder needs these numbers before it can safely read one packet.
//!     The port follows FFmpeg n9.1 `libavcodec/alac.c` `alac_set_info` and `alac_decode_init`,
//!     copyright (c) 2005 David Hammerton,
//!     original licence LGPL-2.1-or-later.
//!     Apple's `ALACMagicCookieDescription.txt` defines the channel tags and the legacy atom wrappers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class Config {
//!   static parse(cookie: Uint8Array): Config;
//!   readonly frames: number;
//!   readonly depth: number;
//!   readonly layout: readonly number[];
//! }
//! ```

/// What:
///     `invalid` builds the failure an unreadable cookie returns.
///     It is imported from the parent `alac` module,
///     where it wraps `io::Error` with the `InvalidData` kind.
/// Why:
///     Every bad cookie in this file is invalid data,
///     so sharing the parent's constructor gives one error shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Imported from ./alac.rs
/// throw Object.assign(new Error(message), { kind: 'InvalidData' });
/// ```
use super::invalid;
/// What:
///     `std::io` is Rust's standard input and output module.
///     `io` is the module path used as `io::Result`,
///     and `io::Error` is the error type the parent's `invalid` returns.
/// Why:
///     `parse` returns either a checked `Config` or an `io::Error`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: throw an Error.
/// ```
use std::io;

/// What:
///     `CONFIG_BYTES: usize = 24` is the fixed size in bytes of Apple's `ALACSpecificConfig`
///     and of the optional `ALACChannelLayoutInfo` that may follow it.
///     `usize` is the memory-sized unsigned integer (its siblings `u32` and `u16` are fixed-width);
///     it is chosen because the value measures slice lengths and array sizes.
/// Why:
///     Both records are fixed-width fields read by splitting the cookie into this many bytes at a time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CONFIG_BYTES = 24;
/// ```
const CONFIG_BYTES: usize = 24;
/// What:
///     `PREFIX_BYTES: usize = 3 * size_of::<u32>()` is the 12-byte header of a QuickTime full atom:
///     a 32-bit size,
///     a four-byte type and a 32-bit version with flags.
///     `size_of::<u32>()` asks the compiler for the byte width of a 32-bit word.
/// Why:
///     A wrapped cookie's atom header is skipped before the configuration fields are read,
///     and naming the header width keeps the three field offsets clear.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PREFIX_BYTES = 3 * 4;
/// ```
const PREFIX_BYTES: usize = 3 * size_of::<u32>();
/// What:
///     `MAX_FRAMES: u32 = 16 * 4_096` is the largest frame count per packet this decoder accepts,
///     which is 65,536.
///     `u32` matches the 32-bit field in the cookie (its siblings `u16` and `u64` are narrower or wider).
/// Why:
///     The previous player's `AlacDecoder::try_new` accepted at most sixteen blocks of 4,096 frames,
///     and Apple's default is 4,096 frames as measured on `tone.alac.m4a` and `seek.alac.m4a`.
///     Keeping the old limit rejects a bogus four-byte count before it can reserve huge buffers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_FRAMES = 16 * 4096;
/// ```
const MAX_FRAMES: u32 = 16 * 4_096;

/// What:
///     `LAYOUTS` maps each supported Apple channel layout tag to the speaker destination of every coded channel.
///     The type is an array of eight pairs:
///     a `u16` layout tag and a borrowed slice `&[usize]` of destination indexes (its siblings are `Vec` and arrays).
///     `usize` is the index type (its siblings `u8` and `u32` are narrower or fixed);
///     it is chosen because these values index rows of samples.
/// Why:
///     ALAC puts the center channel first in surround streams and the low-frequency channel last,
///     while the player expects front left and right before them.
///     For 6.1 and 7.1,
///     the rear center or the extra front pair precedes the side channels as on the old path.
///     See `ALACMagicCookieDescription.txt` section "Channel Layout Tags" and FFmpeg n9.1 `alac_data.c`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const destination = layouts[count - 1].order[codedChannel];
/// ```
const LAYOUTS: [(u16, &[usize]); 8] = [
    (100, &[0]),
    (101, &[0, 1]),
    (113, &[2, 0, 1]),
    (116, &[2, 0, 1, 3]),
    (120, &[2, 0, 1, 3, 4]),
    (124, &[2, 0, 1, 4, 5, 3]),
    (142, &[2, 0, 1, 5, 6, 4, 3]),
    (127, &[2, 4, 5, 0, 1, 6, 7, 3]),
];

/// What:
///     `Config` is the checked stream configuration the decoder keeps for the whole stream.
///     Only the fields the decoder uses are stored:
///     bit rates and average packet sizes in the cookie are hints and never drive allocations.
/// Why:
///     Every packet decode reads these bounds and constants,
///     and parsing them once keeps each packet free of repeated validation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Config = {
///   frames: number;
///   depth: number;
///   historyMultiplier: number;
///   initialHistory: number;
///   riceLimit: number;
///   layout: readonly number[];
///   rate: number;
/// };
/// ```
pub(super) struct Config {
    /// What:
    ///     `frames: usize` is the cookie's maximum number of frames in one packet.
    ///     `usize` matches the per-channel sample counts in the decoder's slices;
    ///     its siblings `u32` and `u16` would need widening on every loop bound.
    /// Why:
    ///     A packet may not declare more frames than this,
    ///     and the decoder sizes its scratch planes from it.
    pub(super) frames: usize,
    /// What:
    ///     `depth: u32` is the bit depth of one sample.
    ///     Its allowed values are 16,
    ///     20,
    ///     24 and 32.
    ///     `u32` matches the bit-count arithmetic in the decoder (its siblings `u8` and `u16` cannot hold shifted widths).
    /// Why:
    ///     Sample conversion and residual widths subtract and shift by this number.
    pub(super) depth: u32,
    /// What:
    ///     `history_multiplier: u32` is Apple's `pb` byte,
    ///     the base multiplier for the adaptive Rice history (0 to 255).
    ///     `u32` avoids casts in the 32-bit history arithmetic (its siblings `u8` and `u16` would widen on every use).
    /// Why:
    ///     The predictor scales its error history by this value.
    pub(super) history_multiplier: u32,
    /// What:
    ///     `initial_history: u32` is Apple's `mb` byte,
    ///     the history value a channel starts each packet with.
    ///     `u32` joins directly with the 32-bit history arithmetic.
    /// Why:
    ///     Rice decoding resets its adaptive history to this value for every channel of every packet.
    pub(super) initial_history: u32,
    /// What:
    ///     `rice_limit: u32` is Apple's `kb` byte,
    ///     the largest Rice parameter the decoder may use for one value.
    ///     `u32` joins directly with the parameter arithmetic.
    /// Why:
    ///     A crafted stream could ask for a huge shift;
    ///     clamping the parameter to this limit bounds it.
    pub(super) rice_limit: u32,
    /// What:
    ///     `layout: &'static [usize]` borrows the destination order selected from `LAYOUTS`.
    ///     `&'static` means the slice lives for the whole program;
    ///     its sibling `Vec<usize>` would own a heap copy for no reason.
    /// Why:
    ///     `LAYOUTS` is a compile-time table,
    ///     so borrowing a row avoids copying it per decoder.
    pub(super) layout: &'static [usize],
    /// What:
    ///     `rate: u32` is the output sample rate in frames per second from the cookie.
    ///     `u32` matches the 32-bit rate field (its siblings `u16` and `u64` are narrower or wider).
    /// Why:
    ///     Containers compare their own stream rate against this one,
    ///     and the player displays it.
    pub(super) rate: u32,
}

/// What:
///     `unwrap_cookie` strips the optional QuickTime atom wrappers from a cookie
///     and returns the 24-byte configuration and anything after it.
///     `cookie: &[u8]` borrows the caller's bytes,
///     and the returned `io::Result<&[u8]>` either borrows the same bytes or carries an error.
/// Why:
///     A raw MP4 cookie starts at the configuration,
///     a codec adapter may hand over an `alac` full atom,
///     and Apple's older layout wraps it in an `frma` atom plus a trailing empty atom.
///     One function accepts all three shapes for every caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unwrapCookie(cookie: Uint8Array): Uint8Array {
///   // strip the legacy frma header and 8-byte terminator, then the alac atom header
///   return body;
/// }
/// ```
fn unwrap_cookie(cookie: &[u8]) -> io::Result<&[u8]> {
    // What:
    //     `if let Some(wrapped) = cookie.strip_prefix(b"\0\0\0\x0cfrmaalac") { ... } else { cookie }`
    //     tests whether the cookie starts with Apple's legacy twelve-byte `frma` wrapper:
    //     a size of 12 and the type `frma` followed by the codec type `alac`.
    //     `strip_prefix` returns the rest after the prefix when it matches,
    //     and `b"..."` is a byte string literal (its text is a TS `Uint8Array` of the same bytes).
    //     The `if let Some(...) = ... else { ... }` is a pattern test with a value in both arms.
    // Why:
    //     Apple's legacy "Compatibility" cookie wraps the `alac` atom inside this `frma` atom,
    //     and the inner bytes after it are what the rest of this function reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wrapped = cookie.subarray(0, 12) equals "\0\0\0\x0cfrmaalac" ? cookie.subarray(12) : undefined;
    // ```
    let bytes = if let Some(wrapped) = cookie.strip_prefix(b"\0\0\0\x0cfrmaalac") {
        // What:
        //     `wrapped.strip_suffix(b"\0\0\0\x08\0\0\0\0")` removes Apple's trailing empty eight-byte atom,
        //     and `.unwrap_or(wrapped)` falls back to the unchanged bytes when no terminator is present.
        //     `Option<T>.unwrap_or(value)` returns the wrapped slice or the fallback without failing.
        // Why:
        //     The legacy layout ends in an empty atom,
        //     while some writers omit it;
        //     either way the atom bytes before the extension are the same.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const withoutTerminator = wrapped.endsWith(TERMINATOR) ? wrapped.slice(0, -8) : wrapped;
        // ```
        wrapped
            .strip_suffix(b"\0\0\0\x08\0\0\0\0")
            .unwrap_or(wrapped)
    } else {
        // No legacy wrapper: keep the cookie as given.
        cookie
    };
    // What:
    //     `bytes.get(4..8) == Some(b"alac")` checks whether bytes four through seven are the atom type `alac`.
    //     `get(range)` returns `Some(slice)` when the range lies inside the slice and `None` otherwise,
    //     and `Some(b"alac")` compares against the four type bytes.
    // Why:
    //     A wrapped cookie carries a full atom header before its configuration,
    //     and a raw cookie carries the configuration directly.
    //     Checking the type field tells the two apart without trusting the length alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (equalsBytes(bytes.subarray(4, 8), "alac")) { ... }
    // ```
    if bytes.get(4..8) == Some(b"alac") {
        // What:
        //     `bytes.split_at_checked(PREFIX_BYTES)` splits the slice at the atom header's twelve bytes,
        //     returning `Some((prefix, body))` when long enough and `None` otherwise.
        // Why:
        //     The header is read before its body,
        //     and a truncated header must fail rather than index past the slice.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (bytes.length < PREFIX_BYTES) throw invalid("Incomplete ALAC configuration atom");
        // const prefix = bytes.subarray(0, 12), body = bytes.subarray(12);
        // ```
        let Some((prefix, body)) = bytes.split_at_checked(PREFIX_BYTES) else {
            return Err(invalid("Incomplete ALAC configuration atom"));
        };
        // What:
        //     `u32::from_be_bytes(*prefix.first_chunk().expect("atom size")) as usize` reads the atom's size field.
        //     `first_chunk()` returns the first four bytes as an `Option<&[u8; 4]>`,
        //     `expect` panics with its message if that fails (here the twelve-byte prefix guarantees four bytes),
        //     `*` copies the array out of the borrow,
        //     `u32::from_be_bytes` reads it big-endian,
        //     and `as usize` widens it for a length comparison.
        // Why:
        //     The size field says how much of the slice the atom claims to cover,
        //     and a value disagreeing with the actual bytes means a broken atom.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const size = new DataView(prefix.buffer, prefix.byteOffset).getUint32(0, false);
        // ```
        let size = u32::from_be_bytes(*prefix.first_chunk().expect("atom size")) as usize;
        // What:
        //     The condition rejects an atom whose declared size is neither the whole slice
        //     nor the fixed header plus one configuration record,
        //     or whose version and flag bytes are not all zero.
        //     `prefix[8..] != [0; 4]` compares four bytes against an array of four zeros.
        // Why:
        //     This reader understands no versioned extensions,
        //     and a size naming another body length would misplace every field after it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if ((size !== bytes.length && size !== 12 + 24) || !allZero(prefix.subarray(8))) throw invalid(...);
        // ```
        if (size != bytes.len() && size != PREFIX_BYTES + CONFIG_BYTES) || prefix[8..] != [0; 4] {
            return Err(invalid("Invalid ALAC configuration atom"));
        }
        // Hand back the bytes after the atom header: the configuration record and any extension.
        return Ok(body);
    }
    // Not a wrapped atom: the cookie itself starts at the configuration.
    return Ok(bytes);
}

/// What:
///     `check_layout` validates the optional `chan` layout atom that may follow the configuration.
///     `layout: &[u8]` is the borrowed extension bytes,
///     `expected: u16` is the layout tag the channel count maps to in `LAYOUTS`,
///     and `channels: u8` is the channel count from the configuration.
///     `u16` is the tag's width and `u8` the one-byte count field.
/// Why:
///     A layout atom can name a different layout than the channel count implies,
///     and playback would then write the wrong channels into the player's speaker order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkLayout(layout: Uint8Array, expected: number, channels: number): void {
///   if (layout.length === 0) return;
///   if (!matches(layout, expected, channels)) throw invalid("ALAC channel layout disagrees with the configuration");
/// }
/// ```
fn check_layout(
    layout: &[u8],
    expected: u16,
    channels: u8,
) -> io::Result<()> {
    // What:
    //     `if layout.is_empty() { return Ok(()); }` accepts cookies that carry no layout atom.
    //     `Ok(())` is the success value of a `Result` that holds nothing (the unit value `()`).
    // Why:
    //     The layout atom is optional,
    //     and most files rely on the default layout for their channel count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (layout.length === 0) return;
    // ```
    if layout.is_empty() {
        return Ok(());
    }
    // What:
    //     The condition checks the whole fixed shape of Apple's 24-byte `chan` atom:
    //     its size byte `0x18` and type `chan` and zero version/flags,
    //     the two-byte layout tag and two-byte channel count,
    //     and eight reserved zero bytes at the end.
    //     `layout.starts_with(prefix)` tests a byte prefix,
    //     and `layout[12..14] != expected.to_be_bytes()` compares the stored tag bytes with the expected big-endian bytes.
    // Why:
    //     Any other byte means the atom disagrees with the channel count,
    //     or is an extension this reader would misread.
    //     Hex byte string literals such as `b"\0\0\0\x18chan\0\0\0\0"` spell the fixed atom header.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (layout.length !== 24
    //   || !startsWith(layout, [0,0,0,0x18,'c','h','a','n',0,0,0,0])
    //   || readU16(layout, 12) !== expected
    //   || readU16(layout, 14) !== channels
    //   || !allZero(layout.subarray(16))) throw invalid(...);
    // ```
    if layout.len() != CONFIG_BYTES
        || !layout.starts_with(b"\0\0\0\x18chan\0\0\0\0")
        || layout[12..14] != expected.to_be_bytes()
        || layout[14..16] != u16::from(channels).to_be_bytes()
        || layout[16..] != [0; 8]
    {
        return Err(invalid(
            "ALAC channel layout disagrees with the configuration",
        ));
    }
    // Every field matched the channel count, so the layout atom is accepted.
    return Ok(());
}

/// What:
///     The `impl Config` block holds the cookie parser.
///     Its methods are called as `Config::parse(cookie)`.
/// Why:
///     Parsing returns a validated `Config`,
///     and keeping it next to the type lets the fields stay private to the ALAC module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // static methods on Config
/// ```
impl Config {
    /// What:
    ///     `parse` reads one magic cookie and returns the checked stream configuration.
    /// Why:
    ///     Every field the decoder later reads is validated here before any packet is accepted:
    ///     the frame length,
    ///     channel count and rate must be positive,
    ///     the depth and version must be supported,
    ///     and the optional layout atom must agree.
    ///     The fixed prefix is read before any slice is indexed by field offset.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static parse(cookie: Uint8Array): Config {
    ///   const fields = new DataView(cookie.buffer);
    ///   // read and validate each field
    ///   return config;
    /// }
    /// ```
    pub(super) fn parse(cookie: &[u8]) -> io::Result<Self> {
        // Unwrap any legacy frma or alac atom header first.
        let data = unwrap_cookie(cookie)?;
        // What:
        //     `data.split_first_chunk::<CONFIG_BYTES>()` splits off the first 24 bytes as a fixed array,
        //     returning `Some((config, extension))`: the configuration record and anything after it.
        //     The `let Some(...) = ... else { ... }` returns early when the cookie is too short.
        // Why:
        //     Every field except the flags sits at a fixed offset inside these 24 bytes,
        //     and reading them only after the length check prevents an out-of-bounds panic.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (data.length < 24) throw invalid("Incomplete ALAC magic cookie");
        // const config = data.subarray(0, 24), extension = data.subarray(24);
        // ```
        let Some((config, extension)) = data.split_first_chunk::<CONFIG_BYTES>() else {
            return Err(invalid("Incomplete ALAC magic cookie"));
        };
        // What:
        //     `u32::from_be_bytes(*config.first_chunk().expect("frame length"))` reads the first four bytes
        //     as the cookie's frame length.
        // Why:
        //     The frame length bounds how many samples one packet may contain.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const frames = readU32BE(config, 0);
        // ```
        let frames = u32::from_be_bytes(*config.first_chunk().expect("frame length"));
        // What:
        //     `u32::from_be_bytes(*config.last_chunk().expect("sample rate"))` reads the last four bytes
        //     as the sample rate in frames per second.
        // Why:
        //     The rate is the output clock every container checks against its own stream rate.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const rate = readU32BE(config, 20);
        // ```
        let rate = u32::from_be_bytes(*config.last_chunk().expect("sample rate"));
        // What:
        //     `config[9]` is the one-byte channel count field.
        //     Square brackets index a slice by byte offset and yield a `u8`.
        // Why:
        //     The count selects the layout row and must be at least one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const channels = config[9];
        // ```
        let channels = config[9];
        // What:
        //     This check rejects a cookie whose frame length or rate or channel count is zero.
        // Why:
        //     Zero frames would make every packet decode nothing,
        //     a zero rate would divide by zero in duration math,
        //     and a zero channel count would index before the layout table.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (frames === 0 || rate === 0 || channels === 0) throw invalid("ALAC frame length, channel count and rate must be positive");
        // ```
        if frames == 0 || rate == 0 || channels == 0 {
            return Err(invalid(
                "ALAC frame length, channel count and rate must be positive",
            ));
        }
        // What:
        //     `LAYOUTS.get(usize::from(channels - 1))` looks up the layout row for this channel count,
        //     returning `Some(&(tag, layout))` or `None` when the count is above eight.
        //     `channels - 1` converts a one-based count to a zero-based table index,
        //     and `usize::from(channels)` widens the byte without a lossy cast.
        //     The pattern destructures the pair into the tag and the order slice, both borrowed.
        // Why:
        //     Only layouts 1 through 8 have a speaker order the player knows.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const entry = LAYOUTS[channels - 1];
        // if (entry === undefined) throw invalid("ALAC supports at most eight channels");
        // const [tag, layout] = entry;
        // ```
        let Some(&(tag, layout)) = LAYOUTS.get(usize::from(channels - 1)) else {
            return Err(invalid("ALAC supports at most eight channels"));
        };
        // Validate the optional explicit channel layout atom against the same channel count.
        check_layout(extension, tag, channels)?;
        // What:
        //     The condition accepts only version 0 (field 4),
        //     bit depths 16,
        //     20,
        //     24 or 32 (field 5) and a frame length at most `MAX_FRAMES`.
        //     `matches!(config[5], 16 | 20 | 24 | 32)` tests a value against several alternatives at once;
        //     the `|` between them is an or-pattern, not bitwise OR.
        //     `io::Error::new(io::ErrorKind::Unsupported, ...)` builds the failure directly
        //     to mark a well-formed cookie this decoder does not support.
        // Why:
        //     Other versions or depths need a different reconstruction,
        //     and a huge frame length would size buffers past what playback needs.
        //     Unsupported is distinct from invalid data so a caller can report the difference.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (config[4] !== 0 || ![16, 20, 24, 32].includes(config[5]) || frames > MAX_FRAMES) {
        //   throw Object.assign(new Error("Unsupported ALAC version, bit depth or frame length"), { kind: 'Unsupported' });
        // }
        // ```
        if config[4] != 0 || !matches!(config[5], 16 | 20 | 24 | 32) || frames > MAX_FRAMES {
            return Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "Unsupported ALAC version, bit depth or frame length",
            ));
        }
        // What:
        //     `Ok(Self { ... })` builds the configuration record and wraps it as the success value.
        //     Apple calls the history multiplier,
        //     initial value and Rice width `pb`,
        //     `mb` and `kb`;
        //     fields 6,
        //     7 and 8 of the cookie hold them.
        //     The `as` casts widen the bytes to `u32` and `frames as usize` widens the frame length.
        // Why:
        //     Every checked value is now safe to use for the life of the stream.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return {
        //   frames, depth: config[5], historyMultiplier: config[6], initialHistory: config[7],
        //   riceLimit: config[8], layout, rate,
        // };
        // ```
        return Ok(Self {
            frames: frames as usize,
            depth: u32::from(config[5]),
            history_multiplier: u32::from(config[6]),
            initial_history: u32::from(config[7]),
            rice_limit: u32::from(config[8]),
            layout,
            rate,
        });
    }
}
