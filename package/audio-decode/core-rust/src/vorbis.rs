//! What:
//!     Shared Vorbis I packet decoding for Ogg and Matroska.
//!     Vorbis I sections 4.3.8 and 4.3.9 define the window overlap and speaker order.
//!     The Apache-2.0 `rusty_vorbis` decoder produces the waveform in Vorbis order
//!     and can release some samples from a long block early.
//!     The player needs the same channel order and packet boundaries as the previous reader.
//! Why:
//!     Both the Ogg Vorbis reader and the Matroska reader hand complete packets to this adapter,
//!     which corrects the early long-block tail and reorders speakers once for both.
//!     See `NOTICE.md` for upstream credits.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class Decoder {
//!   constructor(identification: Uint8Array, comment: Uint8Array, setup: Uint8Array);
//!   decode(packet: Uint8Array): Float32Array;
//! }
//! ```

/// What:
///     `rusty_vorbis::decode::Decoder` is the third-party Vorbis I packet synthesizer.
///     `as Synthesis` renames the imported type inside this file so the Vorbis code can call
///     its raw packet methods without clashing with this file's wrapping `Decoder`.
/// Why:
///     This file keeps `rusty_vorbis`'s synthesis state and exposes a player-shaped `Decoder`
///     that fixes early long-block output,
///     channel order and header checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No TypeScript module: the synthesis decoder comes from the Rust `rusty_vorbis` crate,
/// // so a TS port would keep its decoder class in this file's scope.
/// ```
use rusty_vorbis::decode::Decoder as Synthesis;
/// What:
///     `std::io` is Rust's standard input and output module,
///     used as `io::Result`,
///     `io::Error` and `io::ErrorKind`.
/// Why:
///     Header validation and packet decoding report malformed data and unsupported layouts
///     through the same `io::Error` type the container readers use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a thrown Error with a `kind` property.
/// ```
use std::io;

/// What:
///     Build the fixed `InvalidData` error used for a malformed Vorbis comment packet.
/// Why:
///     Several validation branches need the same error without repeating the string,
///     and callers distinguish invalid comment data from an unsupported channel layout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function malformedComments(): Error {
///   return Object.assign(new Error("Invalid Vorbis comments"), { kind: 'InvalidData' });
/// }
/// ```
fn malformed_comments() -> io::Error {
    // `io::Error::new(io::ErrorKind::InvalidData, ...)` creates an error whose category
    // is `InvalidData` and whose message is the fixed borrowed string.
    return io::Error::new(io::ErrorKind::InvalidData, "Invalid Vorbis comments");
}

/// What:
///     Check Vorbis I section 5 lengths and the required framing bit in place.
///     `comment` borrows the complete comment header packet,
///     and the return value is `()` on success.
/// Why:
///     The decoder uses no tags.
///     Allocating a string for every tag would retain artwork and let a count of
///     empty comments amplify the packet size.
///     Parsing each length as a cursor into the same borrowed bytes keeps memory bounded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function validateComments(comment: Uint8Array): void {
///   readVendor();
///   for (const field of comments) skip(field.length);
///   requireFramingBit();
/// }
/// ```
///
/// # Errors
/// A wrong signature,
/// a truncated length or field,
/// or a missing framing bit is `InvalidData`.
fn validate_comments(comment: &[u8]) -> io::Result<()> {
    // What:
    //     `comment.strip_prefix(b"\x03vorbis")` returns `Some(rest)` with the seven
    //     header bytes removed when the packet starts with type 3 and the ASCII name
    //     `vorbis`, or `None` otherwise.
    //     `match ... { Some(rest) => rest, None => return Err(...) }` binds the remaining
    //     borrowed bytes or fails the packet.
    // Why:
    //     Vorbis I section 4.2.1 gives the comment header packet type 3 followed by
    //     the common `vorbis` name; every length after this point must start in `rest`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!comment.startsWith(COMMENT_SIGNATURE)) throw malformedComments();
    // let rest = comment.subarray(7);
    // ```
    let mut rest = match comment.strip_prefix(b"\x03vorbis") {
        // Continue with the bytes after the signature.
        Some(rest) => rest,
        // Return the fixed invalid-comment error when the signature is absent.
        None => return Err(malformed_comments()),
    };
    // What:
    ///     `fn number(bytes: &mut &[u8]) -> Option<usize>` is a nested helper that
    ///     reads one little-endian 32-bit length or count from the borrowed cursor.
    ///     `&mut &[u8]` is a mutable borrow of a borrowed byte slice:
    ///     the outer `&mut` lets the helper move the caller's cursor while inner `&[u8]`
    ///     is the remaining bytes it points at.
    ///     `Option<usize>` is an optional unsigned memory-sized integer,
    ///     with `Some(value)` for a complete read and `None` when fewer than four bytes remain.
    /// Why:
    ///     Vorbis I section 5.2.1 stores lengths and the comment count as unaligned 32-bit little-endian words,
    ///     and every caller needs the same four-byte consume-or-fail step.
    ///     `Option` avoids an error branch inside the helper;
    ///     `usize` is chosen because the value immediately indexes byte slices,
    ///     whose lengths use `usize` (siblings `u32`,
    ///     `u64`,
    ///     `isize` are fixed-width or signed).
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function number(cursor: { bytes: Uint8Array; at: number }): number | undefined {
    ///   if (cursor.at + 4 > cursor.bytes.length) return undefined;
    ///   const word = cursor.bytes.subarray(cursor.at, cursor.at + 4);
    ///   cursor.at += 4;
    ///   return new DataView(word.buffer).getUint32(0, true);
    /// }
    /// ```
    fn number(bytes: &mut &[u8]) -> Option<usize> {
        // What:
        //     `bytes.split_first_chunk()?` splits the first four bytes off the borrowed
        //     slice when enough remain, returning `Some((word, following))`;
        //     `word` is `&[u8; 4]` and `following` is the rest, or it yields `None`.
        //     The trailing `?` on `Option` returns early with `None` when the read fails.
        // Why:
        //     A length or count cut short means the comment packet is truncated,
        //     and the cursor must not advance on an incomplete word.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (bytes.length < 4) return undefined;
        // const word = bytes.subarray(0, 4);
        // const following = bytes.subarray(4);
        // ```
        let (word, following) = bytes.split_first_chunk()?;
        // What:
        //     `*bytes = following` writes through the mutable borrow, moving the
        //     caller's slice cursor past the four bytes just read.
        // Why:
        //     The next field begins immediately after this length word.
        *bytes = following;
        // What:
        //     `u32::from_le_bytes(*word)` reads the four borrowed bytes as an unsigned
        //     32-bit little-endian integer;
        //     `*word` copies the array out of the shared reference and `as usize` widens it
        //     for slice arithmetic on this 64-bit target.
        // Why:
        //     Vorbis I section 5.2.1 stores these fields least-significant byte first,
        //     and the resulting value must be usable as a byte length.
        //     A `u32` alone cannot index a slice without a cast; `usize` is the indexing type.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const value = new DataView(word.buffer).getUint32(0, true);
        // return value;
        // ```
        // `Some(...)` wraps the decoded value as the present `Option` variant.
        return Some(u32::from_le_bytes(*word) as usize);
    }
    // What:
    //     `number(&mut rest)` reads the vendor string's length, lending the cursor
    //     mutably, and the `let Some(vendor) = ...` pattern extracts it or returns
    //     the invalid-comment error when the word is missing.
    // Why:
    //     Vorbis I section 5.2.3 encodes the vendor length before the vendor bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const vendor = number(rest);
    // if (vendor === undefined) throw malformedComments();
    // ```
    let Some(vendor) = number(&mut rest) else {
        return Err(malformed_comments());
    };
    // What:
    //     `rest.get(vendor..)` returns `Some(after)` containing the remaining bytes
    //     after skipping `vendor` bytes, or `None` if fewer than `vendor` remain.
    // Why:
    //     The vendor string content is not retained, only skipped,
    //     and a length larger than the packet must fail before any allocation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (rest.length < vendor) throw malformedComments();
    // rest = rest.subarray(vendor);
    // ```
    let Some(remaining) = rest.get(vendor..) else {
        return Err(malformed_comments());
    };
    // Continue with the bytes after the vendor string.
    rest = remaining;
    // Read the user-comment count with the same `number` helper.
    let Some(count) = number(&mut rest) else {
        return Err(malformed_comments());
    };
    // What:
    //     `for _ in 0..count` loops once per declared comment field,
    //     ignoring the loop index because only the cursor advances.
    // Why:
    //     Each comment is a 32-bit length followed by that many arbitrary bytes;
    //     the loop skips every field to reach the final framing bit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = 0; index < count; index++) {
    //   // read one length and skip its field bytes
    // }
    // ```
    for _ in 0..count {
        // Read this comment field's byte length.
        let Some(size) = number(&mut rest) else {
            return Err(malformed_comments());
        };
        // Skip the field content with the same checked slice step.
        let Some(after_field) = rest.get(size..) else {
            return Err(malformed_comments());
        };
        // Move the cursor to the next comment field or the framing byte.
        rest = after_field;
    }
    // What:
    //     `rest.first()` borrows the first remaining byte as `Option<&u8>`, and
    //     `matches!(rest.first(), Some(byte) if *byte & 1 != 0)` is true when it
    //     exists and its least significant bit is 1.
    //     `& 1` is bitwise AND with the bit the Vorbis bitpacker writes first.
    // Why:
    //     Vorbis I section 4.2.1 requires the comment header's framing bit to be set;
    //     reading the byte itself avoids decoding any tag text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const framing = rest[0];
    // if (framing === undefined || (framing & 1) === 0) throw malformedComments();
    // ```
    if !matches!(rest.first(), Some(byte) if *byte & 1 != 0) {
        return Err(malformed_comments());
    }
    // `Ok(())` reports that every declared field fit and the framing bit is set.
    return Ok(());
}

/// What:
///     Keep an unsupported format distinguishable from a corrupt packet.
///     `error` is a `rusty_vorbis::Error`,
///     and the return value is an `io::Error`
///     with either `Unsupported` or `InvalidData` kind carrying the original error.
/// Why:
///     Callers inspect `io::ErrorKind` to decide whether another reader may handle the file;
///     collapsing every synthesis error to invalid data would hide a valid unsupported profile.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function packetError(error: VorbisError): Error {
///   const kind = (error.kind === 'Unsupported' || error.kind === 'Unimplemented')
///     ? 'Unsupported' : 'InvalidData';
///   return Object.assign(new Error(String(error)), { kind });
/// }
/// ```
fn packet_error(error: rusty_vorbis::Error) -> io::Error {
    // What:
    //     `match error` branches on the vendor error enum.
    //     `Unsupported(_)` and `Unimplemented(_)` share an `Unsupported` category;
    //     `_` catches every malformed or synthesis failure as `InvalidData`.
    // Why:
    //     A well-formed stream with an unsupported feature should return the source
    //     for a different reader, while corrupt bytes are an invalid-data fault.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const kind = error.kind === 'Unsupported' || error.kind === 'Unimplemented'
    //   ? 'Unsupported' : 'InvalidData';
    // ```
    let kind = match error {
        // An unsupported or unimplemented Vorbis feature keeps the unsupported kind.
        rusty_vorbis::Error::Unsupported(_) | rusty_vorbis::Error::Unimplemented(_) => {
            io::ErrorKind::Unsupported
        }
        // Every other vendor error marks malformed or undecodable packet data.
        _ => io::ErrorKind::InvalidData,
    };
    // `io::Error::new(kind, error)` stores the original vendor error as the source,
    // converting it into the shared `io::Error` type.
    return io::Error::new(kind, error);
}

/// What:
///     `Decoder` wraps the third-party synthesis decoder and keeps the overlapping
///     transform and any samples owed to the next packet.
///     `synthesis` is the synthesis engine,
///     `previous_block` remembers the last packet's transform size,
///     `early` holds samples completed early for a following short packet,
///     and `first_long` keeps a long primer packet for seek recovery.
/// Why:
///     For a long block followed by a short one,
///     Vorbis can complete the intervening flat portion of the window before the short packet arrives.
///     Returning it then would shift the player's packet timestamps and trims,
///     so this wrapper holds it until the owning packet is decoded.
///
/// In TypeScript,
/// `class Decoder { synthesis; previousBlock; early; firstLong }`.
pub struct Decoder {
    /// What:
    ///     `synthesis: Synthesis` is the owned `rusty_vorbis` decoder state.
    ///     `Synthesis` is an alias for the imported third-party type explained above.
    /// Why:
    ///     It performs the inverse MDCT,
    ///     floor and residue decode and keeps the window overlap state between packets.
    synthesis: Synthesis,
    /// What:
    ///     `previous_block: Option<usize>` is the transform window size of the previous packet,
    ///     or absent before the first packet.
    ///     `Option<T>` is Rust's `T | undefined`,
    ///     with present `Some` and absent `None`;
    ///     its sibling `Result<T, E>` carries a value or an error.
    ///     `usize` is the unsigned index-sized integer (siblings `u32`,
    ///     `u64`,
    ///     `i64`),
    ///     chosen because it is added to and compared with slice and allocation lengths.
    /// Why:
    ///     Vorbis I section 4.3.8 computes the returned frame count from the previous
    ///     and current block sizes,
    ///     so the next packet needs the previous size.
    previous_block: Option<usize>,
    /// What:
    ///     `early: Vec<f32>` is an owned buffer of interleaved 32-bit floating-point
    ///     samples already completed at the end of a long packet but owed to the following short packet.
    ///     `Vec<T>` is a growable heap list;
    ///     its siblings `&[T]` and `[T; N]` only borrow or fix the length,
    ///     while this list must grow with the block size.
    /// Why:
    ///     Holding the early tail prevents a packet from returning more frames than its
    ///     `(previous + current) / 4` timestamp interval.
    early: Vec<f32>,
    /// What:
    ///     `first_long: Option<Vec<u8>>` stores the first audio packet's owned bytes
    ///     when that first packet uses the long window,
    ///     so a short successor can replay it.
    ///     `Option` marks whether a long primer is waiting;
    ///     `Vec<u8>` owns the compressed bytes.
    /// Why:
    ///     Vorbis does not return data from the first frame,
    ///     but a long primer followed by a short block hides a flat right shoulder that the second packet needs.
    first_long: Option<Vec<u8>>,
}

/// What:
///     The `impl Decoder` block holds header construction,
///     packet timing queries
///     and packet synthesis.
/// Why:
///     Every use of the wrapper starts from the three stream headers and then asks
///     for block sizes,
///     frames or decoded samples.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods grouped on the Decoder class.
/// ```
impl Decoder {
    /// What:
    ///     Initialize from the three complete packet headers,
    ///     without Ogg framing.
    ///     `identification` is the 30-byte identification header,
    ///     `comment` is the validated comment header,
    ///     and `setup` is the setup header;
    ///     the return value is a configured `Decoder`.
    /// Why:
    ///     The same headers appear in Matroska's private track data,
    ///     so Ogg and Matroska share this constructor instead of framing-specific setup.
    ///
    /// In TypeScript,
    /// `new Decoder(identification, comment, setup)`.
    ///
    /// # Errors
    /// An invalid header or a layout without a defined speaker order fails before decoding.
    pub fn new(
        identification: &[u8],
        comment: &[u8],
        setup: &[u8],
    ) -> io::Result<Self> {
        // Vorbis I section 4.3.9 specifies speaker assignments up to 7.1.
        // The channel count follows the identification signature and version.
        /// What:
        ///     `const CHANNEL: usize` is the byte offset of the channel count in the identification packet:
        ///     seven bytes of packet type and `vorbis` name plus
        ///     the four-byte version word from Vorbis I section 4.2.2.
        ///     `usize` is used for byte offsets because slice indexing uses it
        ///     (siblings `u32`,
        ///     `u64`,
        ///     `i64` are fixed-width or signed).
        /// Why:
        ///     The one-byte channel count follows the fixed common header fields,
        ///     and reading it here avoids parsing a second copy of the identification packet.
        const CHANNEL: usize = b"\x01vorbis".len() + size_of::<u32>();
        // What:
        //     `identification.get(CHANNEL)` returns `Option<&u8>` for the channel byte.
        //     `matches!(..., Some(&n) if n > 8)` tests that a byte exists and is above 8.
        //     `&n` copies the byte out of the borrowed reference for the comparison.
        // Why:
        //     Vorbis I section 4.3.9 defines standard speaker order only for one through
        //     eight channels; a longer layout has no order this player can apply,
        //     so it is an `Unsupported` failure rather than corrupt data.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const channelCount = identification[11];
        // if (channelCount !== undefined && channelCount > 8) {
        //   throw Object.assign(new Error("Vorbis channel layout has no standard speaker order"),
        //     { kind: 'Unsupported' });
        // }
        // ```
        if matches!(identification.get(CHANNEL), Some(&n) if n > 8) {
            return Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "Vorbis channel layout has no standard speaker order",
            ));
        }
        // Validate the real comment packet with the allocation-free checker before
        // discarding its tag text.
        validate_comments(comment)?;
        // A valid vendor length and comment count of zero followed by the framing bit.
        /// What:
        ///     `const EMPTY: &[u8]` is a borrowed static byte string holding the comment header signature,
        ///     zero vendor length,
        ///     zero comment count and the set framing bit.
        ///     `&'static [u8]` is a borrowed byte slice baked into the program.
        /// Why:
        ///     `Synthesis::new` parses the comment header even though synthesis never uses tags;
        ///     giving it a fixed empty valid header avoids storing artwork or any text.
        const EMPTY: &[u8] = b"\x03vorbis\0\0\0\0\0\0\0\0\x01";
        // What:
        //     `Synthesis::new(identification, EMPTY, setup)` parses and validates the
        //     three headers with `rusty_vorbis`; `.map_err(packet_error)?` converts any
        //     vendor error and returns it early.
        //     `&` arguments borrow the three header byte slices for the call.
        // Why:
        //     The synthesis engine's constructor owns the decode tables and rejects
        //     undecodable headers before any audio packet arrives.
        let synthesis = Synthesis::new(identification, EMPTY, setup).map_err(packet_error)?;
        // `Ok(Self { ... })` returns the configured wrapper with empty overlap history
        // and no remembered long primer.
        return Ok(Self {
            synthesis,
            previous_block: None,
            early: Vec::new(),
            first_long: None,
        });
    }

    /// What:
    ///     Frames per second as declared in the identification header.
    /// Why:
    ///     The container clock and both players convert frame positions and durations with it.
    pub fn rate(&self) -> u32 {
        // Borrow the synthesis state and return its identification sample rate.
        return self.synthesis.sample_rate();
    }

    /// What:
    ///     Samples per interleaved frame.
    /// Why:
    ///     The players multiply offsets by this count to slice interleaved samples
    ///     and configure the output channel count.
    pub fn channels(&self) -> usize {
        // Return the channel count parsed from the identification header.
        return self.synthesis.channels();
    }

    /// What:
    ///     Vorbis I section 4.3.8 places adjacent packet centers a quarter of each window apart,
    ///     and both sizes are powers of two.
    ///     The return value is the greatest common frame step between possible packet timestamps:
    ///     one short quarter,
    ///     or one half when both window sizes agree.
    /// Why:
    ///     The Matroska reader needs this grid to align sparse timestamps and detect
    ///     windows that could not belong to this stream.
    ///
    /// In TypeScript,
    /// `return (1 << ident.blocksize_0) / (ident.blocksize_0 === ident.blocksize_1 ? 2 : 4);`.
    pub(crate) fn frame_grid(&self) -> u32 {
        // Borrow the parsed identification header to read its two block sizes.
        let ident = self.synthesis.ident();
        // What:
        //     `divisor` uses `2` when the short and long block sizes are equal and
        //     `4` otherwise; both are frame divisors for `u32`.
        // Why:
        //     With equal windows every packet interval is half a window,
        //     while unequal windows allow quarter-window steps.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const divisor = ident.blocksize_0 === ident.blocksize_1 ? 2 : 4;
        // ```
        let divisor = if ident.blocksize_0 == ident.blocksize_1 {
            // Two equal windows overlap by half of one window.
            2
        } else {
            // Different windows can meet at a quarter-window step.
            4
        };
        // What:
        //     `1_u32 << ident.blocksize_0` builds the short window's frame size
        //     by shifting one left by the exponent stored in the header.
        // Why:
        //     The header stores powers of two as exponents, so the actual frame count
        //     needs the shift before dividing by the window step.
        //     `u32` holds window sizes up to 8192 and grid values cleanly.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return (1 << ident.blocksize_0) / divisor;
        // ```
        return (1_u32 << ident.blocksize_0) / divisor;
    }

    /// What:
    ///     Maximum frames returned by decode,
    ///     used to bound seek history.
    ///     Two adjacent long blocks complete one half of a long block.
    ///     A shorter neighbor can only reduce this packet interval.
    /// Why:
    ///     The Matroska Vorbis seek path keeps this many preceding frames worth of packets,
    ///     and tests assert the longest observed packet equals this bound.
    ///
    /// In TypeScript,
    /// `return (1 << blocksize_1) / 2;`.
    pub fn max_frames_per_packet(&self) -> usize {
        // `1usize << blocksize_1` builds the long window size; dividing by two
        // gives the largest `(previous + current) / 4` interval in frames.
        return (1usize << self.synthesis.ident().blocksize_1) / 2;
    }

    /// What:
    ///     Return the mode's block size without changing overlap history.
    ///     `packet` borrows one compressed Vorbis audio packet,
    ///     and the return value is its transform window size in frames.
    /// Why:
    ///     The packet clock needs each packet's window size before decoding,
    ///     and a seek predecessor only needs its size to count frame intervals.
    ///
    /// In TypeScript,
    /// `return synthesis.packetBlocksize(packet);`.
    ///
    /// # Errors
    /// Reports missing or invalid audio mode bits.
    pub fn block_size(
        &self,
        packet: &[u8],
    ) -> io::Result<u32> {
        // The identification header permits only powers of two up to 8192.
        // What:
        //     `self.synthesis.packet_blocksize(packet)` reads the packet's header bits
        //     without decoding audio or changing overlap history.
        //     `.map_err(packet_error)?` converts a vendor error and returns it early.
        // Why:
        //     Container timing and seek preparation need the window size before paying
        //     for a full synthetic decode.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const size = this.synthesis.packetBlocksize(packet);
        // return size;
        // ```
        let size = self
            .synthesis
            .packet_blocksize(packet)
            .map_err(packet_error)?;
        // What:
        //     `size as u32` narrows the returned `usize` frame count to the player's
        //     four-byte timing field; Vorbis I limits it to at most 8192.
        // Why:
        //     Packet timing and the Matroska packet record store block sizes as `u32`.
        return Ok(size as u32);
    }

    /// What:
    ///     Forget overlap history after a seek.
    ///     The next packet primes synthesis.
    /// Why:
    ///     A seek jumps to a new predecessor packet;
    ///     stale overlap samples from the old position would corrupt the first decoded audio after the jump.
    pub fn reset(&mut self) {
        // Clear the synthesis engine's window and previous-frame state.
        self.synthesis.reset();
        // Forget the previous block size so the next decoded packet is treated as a primer.
        self.previous_block = None;
        // Forget any stored long primer packet from the old position.
        self.first_long = None;
        // Drop any early samples owed to a packet from the old position.
        self.early.clear();
    }

    /// What:
    ///     Decode a complete packet into unclipped interleaved samples.
    ///     The first packet returns an empty vector.
    ///     Each subsequent packet returns a quarter of the previous block plus a
    ///     quarter of the current one per channel.
    /// Why:
    ///     Readers can assign timestamps without decoding earlier packets twice,
    ///     and the only samples returned for a packet belong to that packet's interval.
    ///
    /// In TypeScript,
    /// `const frames = decoder.decode(packet)`.
    ///
    /// # Errors
    /// Invalid header bits,
    /// inconsistent windows and undecodable audio are rejected.
    pub fn decode(
        &mut self,
        packet: &[u8],
    ) -> io::Result<Vec<f32>> {
        // Read the current packet's transform window size without changing state;
        // `as usize` widens it for slice math, and `?` propagates a mode error early.
        let block = self.block_size(packet)? as usize;
        // What:
        //     `let Some(previous) = self.previous_block else { ... }` extracts the
        //     previous window size when one exists, or runs the first-packet branch.
        //     That branch decodes the primer, stores this block size, and returns an
        //     empty sample vector as `Ok(Vec::new())`.
        // Why:
        //     Vorbis I section 4.3.8 returns no audio from the first frame;
        //     the frame only primes the overlap for the next packet.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const previous = this.previousBlock;
        // if (previous === undefined) {
        //   this.synthesis.decode(packet);
        //   this.previousBlock = block;
        //   if (block > (1 << blocksize_0)) this.firstLong = packet.slice();
        //   return new Float32Array();
        // }
        // ```
        let Some(previous) = self.previous_block else {
            // Decode the priming packet so the synthesis engine keeps its right window;
            // `?` returns a header or packet error before updating the wrapper.
            self.synthesis.decode(packet).map_err(packet_error)?;
            // Remember this window size for the next packet's frame count.
            self.previous_block = Some(block);
            // Only a long primer immediately followed by a short block can
            // leave complete samples hidden in a primer's unreturned right edge.
            // What:
            //     `1 << self.synthesis.ident().blocksize_0` computes the short window size,
            //     and `block > ...` tests whether this first packet used the long window.
            // Why:
            //     Only a long primer needs its bytes kept to expose that hidden shoulder
            //     if the next packet turns out short.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (block > (1 << ident.blocksize_0)) this.firstLong = packet.slice();
            // ```
            if block > 1 << self.synthesis.ident().blocksize_0 {
                // Store an owned copy of the primer's compressed bytes for `recover_flat_tail`.
                self.first_long = Some(packet.to_vec());
            }
            // Return an empty owned sample vector for the priming packet.
            return Ok(Vec::new());
        };
        // What:
        //     `if let Some(primer) = self.first_long.take() && block < previous`
        //     takes any stored long primer out of the optional field and checks that
        //     the current block is shorter than the previous one.
        //     The body replays the primer and extracts its flat shoulder before decoding this packet.
        // Why:
        //     A long block followed by a short one hides `(long - short) / 4` flat
        //     frames at the primer's right edge; replaying it once exposes those frames
        //     so the current packet can return its full interval.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const primer = this.firstLong; this.firstLong = undefined;
        // if (primer !== undefined && block < previous) {
        //   this.recoverFlatTail(primer, (previous - block) / 4);
        // }
        // ```
        if let Some(primer) = self.first_long.take()
            && block < previous
        {
            // Rebuild the flat right shoulder of the primer for the short block;
            // `?` propagates a packet error before decoding the current packet.
            self.recover_flat_tail(&primer, (previous - block) / 4)?;
        }
        // Number of samples per interleaved frame.
        let width = self.channels();
        // What:
        //     `needed` is the sample count this packet returns:
        //     `(previous + block) / 4` frames per channel times `width` channels.
        // Why:
        //     Vorbis I section 4.3.8 fixes the returned interval between adjacent
        //     window centers, so the player's packet timestamps stay aligned.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const needed = ((previous + block) / 4) * width;
        // ```
        let needed = (previous + block) / 4 * width;
        // What:
        //     `self.synthesis.packet_frames(packet)` asks the vendor engine how many
        //     frames it will produce from this packet's header bits, without decoding.
        //     `.map_err(packet_error)?` converts and returns any header error.
        // Why:
        //     The wrapper must know the raw incoming count before adding early samples
        //     and checking whether the windows cover the declared interval.
        let incoming = self.synthesis.packet_frames(packet).map_err(packet_error)?;
        // How many samples are already waiting in the early buffer.
        let retained = self.early.len();
        // What:
        //     `total` is the interleaved sample count after combining retained early
        //     samples with the incoming frames times the channel width.
        //     `incoming * width` widens to sample count; `retained` is already samples.
        // Why:
        //     The output vector is resized to this exact length before decoding writes
        //     into its tail.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const total = retained + incoming * width;
        // ```
        let total = retained + incoming * width;
        // The short window size in frames, used to allow an early long-block tail.
        let short = 1 << self.synthesis.ident().blocksize_0;
        // What:
        //     `longest` is the largest sample count this packet may produce:
        //     the needed interval plus the extra flat tail `(block - short) / 4`
        //     frames per channel when the current block is long.
        // Why:
        //     A long block can release its fully overlapped tail early,
        //     and that excess is retained for the next short packet rather than returned now.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const longest = needed + ((block - short) / 4) * width;
        // ```
        let longest = needed + (block - short) / 4 * width;
        // A malformed sequence of long windows claiming a short successor
        // must not accumulate a growing queue of unclaimed samples.
        // What:
        //     The condition rejects two inconsistent states:
        //     retaining early samples while the block does not shrink,
        //     or a sample total that matches neither the needed interval nor the longest early-tail length.
        // Why:
        //     Without this check a corrupt packet sequence could keep appending early
        //     samples forever or return a length that breaks timestamps.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if ((retained !== 0 && block >= previous)
        //     || (total !== needed && total !== longest)) {
        //   throw Object.assign(new Error("Vorbis packet windows do not cover the declared block interval"),
        //     { kind: 'InvalidData' });
        // }
        // ```
        if (retained != 0 && block >= previous) || (total != needed && total != longest) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Vorbis packet windows do not cover the declared block interval",
            ));
        }
        // What:
        //     `std::mem::take(&mut self.early)` moves the early sample vector out,
        //     leaving an empty vector in the field without cloning its bytes.
        // Why:
        //     The output vector begins with any early samples already completed,
        //     and `take` lets us build on that ownership without a copy.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const output = this.early;
        // this.early = new Float32Array();
        // ```
        let mut output = std::mem::take(&mut self.early);
        // What:
        //     `output.resize(total, 0.0)` grows or shrinks the owned sample vector
        //     to exactly `total` samples, filling new slots with `0.0f32`.
        // Why:
        //     The decoder writes the incoming interleaved samples into the tail
        //     starting at `retained`, and the vector must be large enough first.
        output.resize(total, 0.0);
        // What:
        //     `self.synthesis.decode_interleaved(packet, &mut output[retained..])`
        //     lends the packet bytes and a mutable slice of the output starting after
        //     any retained early samples;
        //     `&mut output[retained..]` is a mutable borrow of that contiguous tail.
        //     `.map_err(packet_error)?` returns a decode error early.
        // Why:
        //     Decoding writes the packet's new frames directly beside the retained samples,
        //     avoiding a temporary planar copy for this wrapper.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.synthesis.decodeInterleaved(packet, output.subarray(retained));
        // ```
        self.synthesis
            .decode_interleaved(packet, &mut output[retained..])
            .map_err(packet_error)?;
        // Remember this packet's window size for the next packet's interval.
        self.previous_block = Some(block);
        // What:
        //     `output.len() > needed` checks whether this packet produced more samples
        //     than it owns now.
        //     `output.split_off(needed)` moves the excess tail into a new owned vector
        //     and shortens `output` to `needed` samples.
        // Why:
        //     The excess is a flat right shoulder that belongs to the following short packet;
        //     returning it now would shift later packet timestamps.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (output.length > needed) this.early = output.slice(needed);
        // output = output.slice(0, needed);
        // ```
        if output.len() > needed {
            self.early = output.split_off(needed);
        }
        // What:
        //     `reorder(&mut output, width)` lends the interleaved sample vector
        //     to the speaker-order conversion, which changes it in place.
        // Why:
        //     Vorbis I section 4.3.9 orders channels differently from the player's output layout,
        //     and the swap must happen before the samples leave this wrapper.
        reorder(&mut output, width);
        // `Ok(output)` returns the owned interleaved samples as this packet's result.
        return Ok(output);
    }

    /// What:
    ///     A seek may start on the long block preceding a short one.
    ///     Replay that primer once to expose its right shoulder.
    ///     Only this flat shoulder is retained,
    ///     so the synthetic left overlap is discarded.
    ///     `primer` borrows the long packet's compressed bytes and `frames` is the shoulder's frame count per channel.
    /// Why:
    ///     After `reset`,
    ///     the first decoder call on the predecessor returns no samples,
    ///     so replaying it with itself as context produces the flat tail needed by the short packet.
    ///
    /// In TypeScript,
    /// `recoverFlatTail(primer, frames)` copies the final `frames` planar samples into `early`.
    fn recover_flat_tail(
        &mut self,
        primer: &[u8],
        frames: usize,
    ) -> io::Result<()> {
        // What:
        //     `self.synthesis.decode(primer)` decodes the primer packet with the
        //     synthesis state already holding its window from the prior first decode.
        //     `total` is the returned frame count (`usize`), and `?` returns a codec error.
        // Why:
        //     The synthesis engine now has the primer's right window as its current
        //     context, so the short packet decoded next will lap against it.
        let total = self.synthesis.decode(primer).map_err(packet_error)?;
        // What:
        //     `total.checked_sub(frames)` subtracts the wanted shoulder length from
        //     the produced frame count and returns `Some(start)` or `None` on underflow.
        //     `let Some(start) = ... else` rejects a primer shorter than the shoulder.
        // Why:
        //     `start` is the index of the first flat shoulder frame in the planar channel output.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (total < frames) {
        //   throw Object.assign(new Error("Vorbis priming window is shorter than its non-overlapping tail"),
        //     { kind: 'InvalidData' });
        // }
        // const start = total - frames;
        // ```
        let Some(start) = total.checked_sub(frames) else {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Vorbis priming window is shorter than its non-overlapping tail",
            ));
        };
        // Number of interleaved samples per frame.
        let width = self.channels();
        // What:
        //     `self.early.resize(frames * width, 0.0)` makes the early buffer hold
        //     exactly the shoulder's interleaved sample count, zero-filled first.
        // Why:
        //     The loop below fills one channel at a time into each row of this buffer.
        self.early.resize(frames * width, 0.0);
        // What:
        //     `for channel in 0..width` loops over channel indices in order.
        // Why:
        //     The synthesis engine exposes planar output (`channel(c)`), while the
        //     early buffer is interleaved, so each channel fills its own column.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let channel = 0; channel < width; channel++) {
        //   const plane = synthesis.channel(channel).subarray(start);
        //   for (let row = 0; row < frames; row++) {
        //     this.early[row * width + channel] = plane[row];
        //   }
        // }
        // ```
        for channel in 0..width {
            // What:
            //     `self.synthesis.channel(channel)` borrows the planar samples for this channel,
            //     and `[start..]` slices from the start of the flat shoulder to the end.
            //     `plane` is a borrowed `&[f32]`.
            // Why:
            //     Only the already-overlapped flat tail belongs to the next short packet;
            //     the earlier synthetic overlap with the replay itself is discarded.
            let plane = &self.synthesis.channel(channel)[start..];
            // What:
            //     `self.early.chunks_exact_mut(width)` yields mutable row slices of one
            //     frame each, and `.zip(plane)` pairs each row with one planar sample.
            //     `(row, sample)` destructures the pair into a mutable row slice and borrowed sample.
            // Why:
            //     The early buffer is interleaved, so each frame's channel slot receives
            //     the matching planar sample for this channel.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (const [row, sample] of rows(this.early, width).zip(plane)) {
            //   row[channel] = sample;
            // }
            // ```
            for (row, sample) in self.early.chunks_exact_mut(width).zip(plane) {
                // `*sample` reads the borrowed value and writes it into this channel's slot.
                row[channel] = *sample;
            }
        }
        // `Ok(())` reports that the early shoulder buffer is ready for the short packet.
        return Ok(());
    }
}

/// What:
///     Map the Vorbis speaker sequence to the player's interleaved layout.
///     `samples` is a mutable borrowed slice of interleaved frames,
///     and `channels` is the number of samples in each frame.
/// Why:
///     The front pair must precede center,
///     followed by LFE,
///     rear and side pairs.
///     Vorbis I section 4.3.9 places center between the front channels and LFE last,
///     while the players expect front-left,
///     front-right,
///     center,
///     LFE,
///     rear,
///     side.
///     Mono,
///     stereo and quad already have the desired ordering.
///
/// In TypeScript,
/// `for (const frame of frames) moveSpeakers(frame)`.
fn reorder(
    samples: &mut [f32],
    channels: usize,
) {
    // What:
    //     `matches!(channels, 1 | 2 | 4)` tests whether the layout is mono,
    //     stereo or quadraphonic, all of whose channel order needs no change.
    // Why:
    //     Returning early avoids frame loops for the common mono and stereo streams.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (channels === 1 || channels === 2 || channels === 4) return;
    // ```
    if matches!(channels, 1 | 2 | 4) {
        return;
    }
    // What:
    //     `samples.chunks_exact_mut(channels)` splits the flat sample slice into
    //     mutable slices of exactly one interleaved frame each; `for row in ...`
    //     borrows each frame mutably so its channel slots can be swapped.
    // Why:
    //     Every frame of a multichannel stream must undergo the same speaker permutation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let offset = 0; offset < samples.length; offset += channels) {
    //   const row = samples.subarray(offset, offset + channels);
    //   // ...
    // }
    // ```
    for row in samples.chunks_exact_mut(channels) {
        // Move center after both front channels.
        // What:
        //     `row.swap(1, 2)` exchanges the samples at channel positions 1 and 2
        //     inside the mutable frame slice.
        // Why:
        //     Vorbis places front-left at 0, center at 1 and front-right at 2 for
        //     three or more channels; the player expects front-left, front-right, center.
        row.swap(1, 2);
        // What:
        //     `if channels >= 6` checks for layouts that include a low-frequency channel.
        // Why:
        //     In Vorbis layouts of six or more channels, LFE is the last channel,
        //     while the player expects it immediately after center.
        if channels >= 6 {
            // LFE belongs immediately after center.
            // What:
            //     `row[3..]` is the mutable tail slice from channel 3 to the end;
            //     `rotate_right(1)` moves its last element (LFE) to its front in place.
            // Why:
            //     For 5.1 through 7.1 Vorbis puts LFE last; rotating the tail
            //     places it directly after center without another allocation.
            row[3..].rotate_right(1);
        }
        // What:
        //     `if channels >= 7` checks for six or more channels with a rear/side pair.
        // Why:
        //     Vorbis places the side pair before the rear center or rear pair for
        //     6.1 and 7.1, while the players expect rear before side.
        if channels >= 7 {
            // Rear center or the rear pair goes before the side pair.
            // What:
            //     `row[4..]` is the mutable tail from channel 4 to the end;
            //     `rotate_left(2)` moves its first two elements (side left and side right)
            //     behind the remaining rear center or rear pair.
            // Why:
            //     This maps Vorbis 6.1 and 7.1 channel order to the player's rear-then-side layout.
            row[4..].rotate_left(2);
        }
    }
}

/// What:
///     The `tests` module in `vorbis_tests.rs` holds speaker-order and comment-case tests.
/// Why:
///     Tests stay out of the shipped module while the package rule requires them beside their code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './vorbis_tests.ts';
/// ```
#[cfg(test)]
#[path = "vorbis_tests.rs"]
mod tests;
