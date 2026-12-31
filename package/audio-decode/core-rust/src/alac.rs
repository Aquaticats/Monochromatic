// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     Decode one Apple Lossless Audio Codec (ALAC) packet at a time into float samples.
//!     ALAC is a lossless codec:
//!     the decoded samples equal the samples the encoder was given.
//!     An ALAC packet is a series of elements,
//!     each holding one channel or a stereo pair of prediction-coded samples.
//! Why:
//!     Music Player plays ALAC inside CAF,
//!     MP4 and Matroska,
//!     and this file owns the packet syntax shared by those containers.
//!     The port is a Rust adaptation on 2026-12-31 of FFmpeg n9.1 `libavcodec/alac.c`,
//!     `alac_data.c`,
//!     `alac_data.h` and `alacdsp.c`,
//!     copyright (c) 2005 David Hammerton,
//!     original licence LGPL-2.1-or-later.
//!     The player supplies the stream configuration and one compressed packet at a time.
//!     No decoder history crosses a packet boundary,
//!     including after a seek.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class Decoder {
//!   static open(cookie: Uint8Array): Decoder;
//!   rate(): number;
//!   channels(): number;
//!   decode(packet: Uint8Array): Float32Array;
//!   packetFrames(packet: Uint8Array): number;
//! }
//! ```

/// What:
///     The `bits` module reads bit fields and Rice values from one packet
///     and lives in `alac_bits.rs`.
/// Why:
///     `decode`,
///     `packet_frames`,
///     `audio_header` and `element` read every tag and header through `Bits`,
///     so the bit cursor and Rice decoding sit in a sibling file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Bits } from './alac_bits.ts';
/// ```
#[path = "alac_bits.rs"]
mod bits;
/// What:
///     The `cookie` module parses Apple's stream configuration and lives in `alac_cookie.rs`.
/// Why:
///     The magic cookie is read once per stream and its checks are independent of packet decoding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Config } from './alac_cookie.ts';
/// ```
#[path = "alac_cookie.rs"]
mod cookie;
/// What:
///     The `prediction` module restores samples from their prediction errors and lives in `alac_prediction.rs`.
/// Why:
///     Keeping the adaptive filter in its own file leaves this one to the packet's element structure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Predictor } from './alac_prediction.ts';
/// ```
#[path = "alac_prediction.rs"]
mod prediction;

/// What:
///     `Bits` is the bit cursor over one packet.
/// Why:
///     `decode` and `packet_frames` read the element tags and headers through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { Bits } from './alac_bits.ts';
/// ```
use bits::Bits;
/// What:
///     `Config` is the checked stream configuration.
/// Why:
///     The decoder keeps it for the stream's lifetime to validate and size each packet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { Config } from './alac_cookie.ts';
/// ```
use cookie::Config;
/// What:
///     `Predictor` is the per-channel adaptive predictor.
/// Why:
///     Each audio element starts with one predictor per channel it holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { Predictor } from './alac_prediction.ts';
/// ```
use prediction::Predictor;
/// What:
///     `std::io` is Rust's standard input and output module,
///     used through `io::Result` and `io::Error`.
/// Why:
///     Opening a decoder and decoding a packet return errors instead of panicking on bad input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: throw an Error.
/// ```
use std::io;

/// What:
///     `invalid` builds the error returned for malformed ALAC data.
///     `message: &'static str` is a borrowed string literal baked into the binary
///     (its sibling `String` would allocate a copy that outlives the call);
///     `&'static` means it lives for the whole program,
///     and the returned `io::Error` carries the `InvalidData` kind.
/// Why:
///     A malformed packet must not look like a drive failure,
///     because callers treat a drive error differently from bad data.
///     A static message needs no allocation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function invalid(message: string): Error {
///   return Object.assign(new Error(message), { kind: 'InvalidData' });
/// }
/// ```
fn invalid(message: &'static str) -> io::Error {
    // Build a new error value with the InvalidData category and the fixed reason.
    return io::Error::new(io::ErrorKind::InvalidData, message);
}

/// What:
///     `MONO` is the three-bit ALAC element tag (0) for one mono channel.
///     `u32` matches the union of all tag and header fields the bit cursor returns
///     (its siblings `u8` and `u16` would need widening when compared with the cursor's output).
/// Why:
///     An audio element begins with a tag that says whether it holds one channel or a pair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MONO = 0;
/// ```
const MONO: u32 = 0;
/// What:
///     `PAIR` is the tag (1) for a stereo pair of channels coded together.
/// Why:
///     A pair shares its residual width and may use a stereo decorrelation weight.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PAIR = 1;
/// ```
const PAIR: u32 = 1;
/// What:
///     `LOW_FREQUENCY` is the tag (3) for one low-frequency channel element.
/// Why:
///     The low-frequency channel carries one channel like `MONO`,
///     and only its tag name follows the format's syntax.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LOW_FREQUENCY = 3;
/// ```
const LOW_FREQUENCY: u32 = 3;
/// What:
///     `DATA` is the tag (4) for a data-stream element,
///     which carries metadata bytes and no sound.
/// Why:
///     The decoder skips it with `skip_metadata` while looking for audio elements.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DATA = 4;
/// ```
const DATA: u32 = 4;
/// What:
///     `FILL` is the tag (6) for a fill element of ignored bytes.
/// Why:
///     A stream may pad a packet between audio elements,
///     and the decoder must skip those bytes without decoding them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FILL = 6;
/// ```
const FILL: u32 = 6;
/// What:
///     `END` is the tag (7) that ends the packet's element list.
/// Why:
///     Every element after `END` is padding,
///     and the decoder returns its output when it sees the tag.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const END = 7;
/// ```
const END: u32 = 7;

/// What:
///     `Decoder` holds the stream configuration and the scratch planes used to decode one element.
///     `first` is the plane for the first channel of an element and `second` the plane for the second,
///     if the element is a pair.
///     The type is `Vec<i32>` (a growable owned list of signed 32-bit integers),
///     whose siblings `&[i32]` and `[i32; N]` borrow or fix the length;
///     `Vec` is chosen because its length follows the packet's frame count at run time.
/// Why:
///     An ALAC element is either one channel or a pair.
///     Writing samples straight into the interleaved result and reusing the planes for later elements
///     avoids a fresh allocation per element.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Decoder { config: Config; first: Int32Array; second: Int32Array }
/// ```
pub struct Decoder {
    /// What:
    ///     `config` is the checked configuration parsed from the magic cookie.
    /// Why:
    ///     Every packet is validated against its bit depth,
    ///     channel layout and frame limits.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// config: Config;
    /// ```
    config: Config,
    /// What:
    ///     `first` is the decoded sample plane of the first channel in an element.
    /// Why:
    ///     Channels are predicted separately and only combined into the interleaved output at the end.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// first: Int32Array;
    /// ```
    first: Vec<i32>,
    /// What:
    ///     `second` is the decoded sample plane of the second channel of a pair element.
    /// Why:
    ///     The stereo decorrelation mixes the two planes before output.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// second: Int32Array;
    /// ```
    second: Vec<i32>,
}

/// What:
///     The `impl Decoder` block holds opening,
///     packet decoding and the configuration queries.
/// Why:
///     A decoder is created once per stream and called once per packet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods grouped on Decoder.
/// ```
impl Decoder {
    /// What:
    ///     `open` parses Apple's magic cookie and returns a decoder with empty sample buffers.
    /// Why:
    ///     A file can be inspected or scanned before any packet is decoded,
    ///     so sample buffers are allocated only when the first packet arrives.
    ///
    /// # Errors
    /// Returns an error for inconsistent configuration fields or unsupported sizes and versions.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static open(cookie: Uint8Array): Decoder {
    ///   return new Decoder(Config.parse(cookie));
    /// }
    /// ```
    pub fn open(cookie: &[u8]) -> io::Result<Self> {
        // What:
        //     `Ok(Self { config: Config::parse(cookie)?, first: Vec::new(), second: Vec::new() })`
        //     wraps the new decoder as a success value.
        //     `Config::parse(cookie)?` parses the cookie and propagates its error with `?`,
        //     `Vec::new()` makes an empty growable list (its length is set on the first packet),
        //     and `Self` names the type being built.
        // Why:
        //     Nothing is allocated until a packet needs the planes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { config: Config.parse(cookie), first: [], second: [] };
        // ```
        return Ok(Self {
            config: Config::parse(cookie)?,
            first: Vec::new(),
            second: Vec::new(),
        });
    }

    /// What:
    ///     `rate` returns the output sample rate in frames per second from the cookie.
    /// Why:
    ///     A container checks its own stream rate against this value,
    ///     and the player displays it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// rate(): number { return this.config.rate; }
    /// ```
    pub fn rate(&self) -> u32 {
        return self.config.rate;
    }

    /// What:
    ///     `channels` returns the number of samples per interleaved frame,
    ///     which is the length of the configured layout.
    ///     `.len()` yields a `usize` and `as u16` narrows it (the layout is at most eight channels).
    /// Why:
    ///     The player needs the channel count to interpret interleaved samples.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// channels(): number { return this.config.layout.length; }
    /// ```
    pub fn channels(&self) -> u16 {
        return self.config.layout.len() as u16;
    }

    /// What:
    ///     `decode` decodes one complete ALAC packet into interleaved float samples.
    ///     Each element is a mono channel or a stereo pair;
    ///     data and fill elements are skipped,
    ///     and the `END` tag finishes the packet.
    /// Why:
    ///     The final element can declare fewer frames than the cookie maximum.
    ///     All channels must report exactly the same length before any samples leave the decoder,
    ///     so the packet is refused rather than returning a half-filled buffer.
    ///
    /// # Errors
    /// Rejects truncated audio,
    /// unsupported syntax elements and conflicting channel counts.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// decode(packet: Uint8Array): Float32Array {
    ///   const samples = decoder.decode(packet);
    ///   return samples;
    /// }
    /// ```
    pub fn decode(
        &mut self,
        bytes: &[u8],
    ) -> io::Result<Vec<f32>> {
        // What:
        //     `Bits::new(bytes)?` creates a bit cursor at the packet's first bit,
        //     and `?` returns early if the packet is impossibly long.
        // Why:
        //     Every field of the packet is read through this cursor.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const bits = new Bits(bytes);
        // ```
        let mut bits = Bits::new(bytes)?;
        // What:
        //     `Vec::new()` starts the interleaved output empty.
        //     `Vec<f32>` is a growable owned list of floats (its siblings `&[f32]` and `[f32; N]` borrow or fix the length);
        //     it is chosen because the length is known only after the first audio header.
        // Why:
        //     The first element's header gives the packet's frame count and sizes the output.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const output: number[] = [];
        // ```
        let mut output = Vec::new();
        // `coded` counts the channels decoded so far, used to pick each element's place in the layout.
        let mut coded = 0;
        // Read element tags until the `END` tag returns.
        loop {
            // What:
            //     `bits.take(3)?` reads the three-bit element tag.
            //     `?` returns early on a truncated tag.
            // Why:
            //     The element list is a sequence of tags, so the loop reads one tag per element.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const tag = bits.take(3);
            // ```
            let tag = bits.take(3)?;
            // What:
            //     `match tag { ... }` chooses what kind of element this tag names,
            //     with `MONO | PAIR | LOW_FREQUENCY` as one or-pattern arm and `_` as the fallback.
            // Why:
            //     Each tag names a different element layout.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // switch (tag) { case MONO: case PAIR: case LOW_FREQUENCY: ...; case DATA: case FILL: ...; case END: ...; default: ...; }
            // ```
            match tag {
                // One of the audio element tags holds either one channel or a pair.
                MONO | PAIR | LOW_FREQUENCY => {
                    // `if tag == PAIR { 2 } else { 1 }` is an expression yielding this element's channel count.
                    let width = if tag == PAIR { 2 } else { 1 };
                    // What:
                    //     `self.config.layout.get(coded..coded + width)` borrows this element's destination indexes,
                    //     returning `Some(slice)` when the range fits and `None` when the packet names more channels than the layout has.
                    //     The `let Some(...) = ... else` returns an invalid-data error on `None`.
                    // Why:
                    //     Each element writes into the slice of layout destinations it covers.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const destinations = layout.slice(coded, coded + width);
                    // if (destinations.length !== width) throw invalid("ALAC packet has too many channels");
                    // ```
                    let Some(destinations) = self.config.layout.get(coded..coded + width) else {
                        return Err(invalid("ALAC packet has too many channels"));
                    };
                    // Decode the element's channels into its destination positions.
                    // `&mut bits` lends the cursor to `element`, which advances it.
                    self.element(&mut bits, destinations, &mut output)?;
                    // Account for the channels this element filled.
                    coded += width;
                }
                // Data-stream and fill elements carry no sound; their length is read and skipped.
                DATA | FILL => skip_metadata(&mut bits, tag)?,
                // The end tag closes the packet after every configured channel has arrived.
                END => {
                    // What:
                    //     The comparison checks whether the packet ended before all channels of the layout were decoded.
                    // Why:
                    //     Returning a short packet would play the wrong number of channels per frame.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // if (coded !== layout.length) throw invalid("ALAC packet ended before all channels arrived");
                    // ```
                    if coded != self.config.layout.len() {
                        return Err(invalid("ALAC packet ended before all channels arrived"));
                    }
                    // What:
                    //     `return Ok(output)` hands the finished interleaved samples to the caller and leaves the loop.
                    // Why:
                    //     The `END` tag is the normal end of a complete packet.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // return output;
                    // ```
                    return Ok(output);
                }
                // Any other three-bit tag is a syntax element this decoder does not implement.
                _ => {
                    return Err(io::Error::new(
                        io::ErrorKind::Unsupported,
                        "Unsupported ALAC syntax element",
                    ));
                }
            }
        }
    }

    /// What:
    ///     `packet_frames` reads the first audio element's frame count without decoding its samples.
    /// Why:
    ///     A Matroska packet can be shorter than the cookie's maximum packet size,
    ///     and seeking and duration probes need the real count before decoding.
    ///     Full decoding verifies that every remaining channel agrees with this count.
    ///
    /// # Errors
    /// Returns errors for malformed headers,
    /// missing audio and unsupported syntax elements.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// packetFrames(packet: Uint8Array): number {
    ///   return firstAudioElement(packet).frames;
    /// }
    /// ```
    pub fn packet_frames(
        &self,
        bytes: &[u8],
    ) -> io::Result<u32> {
        // Start a cursor at the packet's first bit, failing on an impossible length.
        let mut bits = Bits::new(bytes)?;
        // Walk elements until the first audio element's header supplies the frame count.
        loop {
            // Read one three-bit element tag.
            let tag = bits.take(3)?;
            match tag {
                // The first audio element is the one whose header answers the question.
                MONO | PAIR | LOW_FREQUENCY => {
                    // What:
                    //     `let (_, frames) = self.audio_header(&mut bits)?;` validates the element header
                    //     and discards its flag word with `_`, keeping the frame count.
                    //     `&mut bits` lends the cursor for the header read,
                    //     and `?` returns its error.
                    // Why:
                    //     The frame count field is read the same way full decoding reads it.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const frames = this.audioHeader(bits).frames;
                    // ```
                    let (_, frames) = self.audio_header(&mut bits)?;
                    // What:
                    //     `Ok(frames as u32)` narrows the frame count to the caller's 32-bit type.
                    // Why:
                    //     The cookie bounds the frame count below `u16::MAX`,
                    //     so the narrowing cannot lose a bit.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // return frames;
                    // ```
                    return Ok(frames as u32);
                }
                // Data and fill elements precede the audio; skip them and keep looking.
                DATA | FILL => skip_metadata(&mut bits, tag)?,
                // An `END` before any audio element means the packet contains no sound.
                END => return Err(invalid("ALAC packet contains no audio")),
                // Any other tag is a syntax element this decoder does not implement.
                _ => {
                    return Err(io::Error::new(
                        io::ErrorKind::Unsupported,
                        "Unsupported ALAC syntax element",
                    ));
                }
            }
        }
    }

    /// What:
    ///     `max_packet_frames` returns the cookie's frame count,
    ///     the size of every regular packet except a final partial one.
    /// Why:
    ///     Callers that read packets ahead of the decoder need the largest frame count a packet can have.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// maxPacketFrames(): number { return this.config.frames; }
    /// ```
    pub(crate) fn max_packet_frames(&self) -> u32 {
        return self.config.frames as u32;
    }

    /// What:
    ///     `audio_header` validates the audio element's flag word and returns the flag word and frame count.
    ///     `bits` is the packet cursor lent mutably for the read;
    ///     the returned pair is `(u32, usize)`:
    ///     the twenty-bit header word and the frame count sized for indexing.
    /// Why:
    ///     Probing (`packet_frames`) and full decoding must agree on every rule,
    ///     so both read the audio header through this one function.
    ///
    /// # Errors
    /// Returns an error for reserved set bits,
    /// an explicit frame count outside the configured range,
    /// or a truncated header.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// audioHeader(bits: Bits): [header: number, frames: number] {
    ///   const header = bits.take(20);
    ///   if ((header & 0xfff0) !== 0) throw invalid("Reserved ALAC header bits are set");
    ///   const frames = (header & 8) !== 0 ? bits.take(32) : this.config.frames;
    ///   if (frames === 0 || frames > this.config.frames) throw invalid(...);
    ///   return [header, frames];
    /// }
    /// ```
    fn audio_header(
        &self,
        bits: &mut Bits<'_>,
    ) -> io::Result<(u32, usize)> {
        // What:
        //     `bits.take(20)?` reads the audio header's twenty bits:
        //     four instance bits,
        //     twelve reserved zero bits and four flags.
        //     `?` returns early on a truncated header.
        // Why:
        //     The header tells an escaped raw-PCM element,
        //     the low-byte count and the explicit frame count from its flags.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const header = bits.take(20);
        // ```
        let header = bits.take(20)?;
        // What:
        //     `header & 0xfff0 != 0` tests the twelve reserved bits (and any bit above twenty).
        //     `&` is bitwise AND with the mask of all but the four flag bits.
        // Why:
        //     A future format could put meaning in those bits,
        //     and this decoder must not ignore them silently.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if ((header & 0xfff0) !== 0) throw invalid("Reserved ALAC header bits are set");
        // ```
        if header & 0xfff0 != 0 {
            return Err(invalid("Reserved ALAC header bits are set"));
        }
        // What:
        //     `let frames = if header & 8 != 0 { bits.take(32)? as usize } else { self.config.frames };`
        //     picks the explicit or default frame count.
        //     The `if`/`else` expression yields a value:
        //     flag bit 8 asks for an explicit 32-bit count from the stream (read with `?` and widened by `as usize`),
        //     otherwise the cookie's frame count is used.
        // Why:
        //     Regular packets share the cookie's length,
        //     while a final partial packet or a variable-size stream states its own.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const frames = (header & 8) !== 0 ? bits.take(32) : this.config.frames;
        // ```
        let frames = if header & 8 != 0 {
            bits.take(32)? as usize
        } else {
            self.config.frames
        };
        // What:
        //     This condition rejects a frame count of zero or one above the cookie's maximum.
        // Why:
        //     Zero frames would decode nothing while still advancing the packet,
        //     and a larger count would let a packet overrun the buffers sized from the cookie.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (frames === 0 || frames > this.config.frames) throw invalid("ALAC frame count exceeds its configuration or is zero");
        // ```
        if frames == 0 || frames > self.config.frames {
            return Err(invalid(
                "ALAC frame count exceeds its configuration or is zero",
            ));
        }
        // Hand back the header word and the checked frame count.
        return Ok((header, frames));
    }

    /// What:
    ///     `element` decodes one audio element.
    ///     That element is a mono channel or a stereo pair.
    ///     `bits` is the packet cursor,
    ///     `destinations: &[usize]` borrows the layout positions this element fills,
    ///     and `output: &mut Vec<f32>` is the interleaved output buffer to grow and write into.
    /// Why:
    ///     One element header identifies whether the element is one channel or a pair,
    ///     whether the packet is partial,
    ///     whether samples carry separately stored low bytes,
    ///     and whether the samples are stored raw (escaped) instead of prediction-coded.
    ///
    /// # Errors
    /// Returns an error for mismatched frame counts,
    /// invalid low-byte counts,
    /// channel mixing parameters out of range and truncated sample data.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// element(bits: Bits, destinations: number[], output: number[]): void {
    ///   // read header, escape path or compressed path, then write samples
    /// }
    /// ```
    fn element(
        &mut self,
        bits: &mut Bits<'_>,
        destinations: &[usize],
        output: &mut Vec<f32>,
    ) -> io::Result<()> {
        // Read the element header and its checked frame count.
        let (header, frames) = self.audio_header(bits)?;
        // The stream's total channel count, the stride between frames in the interleaved output.
        let channels = self.config.layout.len();
        // What:
        //     The output length check makes every element in a packet declare the same frame count.
        //     `output.is_empty()` is true before the first element;
        //     `output.resize(frames * channels, 0.0)` grows the list to frames times channels filled with zeros;
        //     `else if output.len() != frames * channels` returns an error when a later element disagrees.
        //     Cookie bounds guarantee that `frames * channels` fits even on 32-bit players.
        // Why:
        //     A packet's elements share one frame count,
        //     and the output must be sized before any channel writes into it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (output.length === 0) output.length = frames * channels;
        // else if (output.length !== frames * channels) throw invalid("ALAC elements disagree on the number of frames");
        // ```
        if output.is_empty() {
            output.resize(frames * channels, 0.0);
        } else if output.len() != frames * channels {
            return Err(invalid("ALAC elements disagree on the number of frames"));
        }

        // The stream's sample bit depth from the cookie.
        let depth = self.config.depth;
        // What:
        //     `((header >> 1) & 3) * u8::BITS` reads the header's two-bit low-byte count
        //     and turns it into a number of bits (0, 8, 16 or 24).
        //     `>> 1` moves the two-bit field down past the escape bit,
        //     `& 3` keeps those two bits,
        //     and `* u8::BITS` multiplies by eight.
        // Why:
        //     ALAC can store the low bits of each sample separately from its prediction-coded high part.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const low = ((header >> 1) & 3) * 8;
        // ```
        let low = ((header >> 1) & 3) * u8::BITS;
        // What:
        //     The check rejects a low-byte count at or above the sample depth
        //     or wider than sixteen bits.
        // Why:
        //     The high part would then have zero or negative width,
        //     or the low bits could not be read with one `take`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (low >= depth || low > 16) throw invalid("Invalid ALAC low-byte count");
        // ```
        if low >= depth || low > u16::BITS {
            return Err(invalid("Invalid ALAC low-byte count"));
        }
        // What:
        //     `if header & 1 != 0` tests the header's escape flag,
        //     which means the samples are stored raw rather than prediction-coded.
        // Why:
        //     An escaped element stores each sample directly in `depth` bits,
        //     so the prediction and Rice decoding must be skipped.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if ((header & 1) !== 0) { ... }
        // ```
        if header & 1 != 0 {
            // What:
            //     `for row in output.chunks_exact_mut(channels)` walks the interleaved output in whole frames.
            //     `chunks_exact_mut` yields mutable slices of exactly `channels` floats and drops any remainder (which cannot exist);
            //     each `row` is one frame with one slot per channel.
            // Why:
            //     Sample values arrive per channel per frame,
            //     and each one must land in its channel's slot of the frame.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (let at = 0; at < output.length; at += channels) { const row = output.subarray(at, at + channels); ... }
            // ```
            for row in output.chunks_exact_mut(channels) {
                // What:
                //     `for &channel in destinations` walks this element's destination channel indexes by value.
                // Why:
                //     A mono element fills one slot per frame,
                //     and a pair fills two in the layout's speaker order.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // for (const channel of destinations) { ... }
                // ```
                for &channel in destinations {
                    // What:
                    //     `row[channel] = float(bits.signed(depth)?, depth)` reads one signed sample
                    //     and converts it to a player float.
                    //     `bits.signed(depth)?` reads `depth` bits as a signed integer,
                    //     and `float(...)` scales it to -1.0 through 1.0.
                    //     `destinations` is the layout order, so channel 0 here may be the center speaker.
                    // Why:
                    //     Escaped samples are stored in the original PCM width including 32-bit PCM.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // row[channel] = float(bits.signed(depth), depth);
                    // ```
                    row[channel] = float(bits.signed(depth)?, depth);
                }
            }
            // The escaped element is complete.
            return Ok(());
        }

        // What:
        //     `let paired = destinations.len() == 2;` records whether this element decodes a stereo pair.
        // Why:
        //     A pair shares one residual width and may carry a stereo decorrelation weight.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const paired = destinations.length === 2;
        // ```
        let paired = destinations.len() == 2;
        // What:
        //     `let width = depth - low + u32::from(paired);` is the bit width of the coded residuals:
        //     the high part of a sample plus one stereo prediction bit for a pair.
        //     `u32::from(paired)` converts the bool to 0 or 1.
        // Why:
        //     A pair's prediction shares a bit between the two channels,
        //     so its residuals are one bit wider than a mono channel's of the same depth.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const width = depth - low + (paired ? 1 : 0);
        // ```
        let width = depth - low + u32::from(paired);
        // What:
        //     This check rejects a residual width wider than a signed 32-bit word
        //     or a cookie that left the Rice limit at zero.
        // Why:
        //     A wider width would shift past 32 bits,
        //     and a zero Rice limit would make every scalar decode fail obscurely.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (width > 32 || this.config.riceLimit === 0) throw invalid("Invalid ALAC compressed sample or Rice width");
        // ```
        if width > i32::BITS || self.config.rice_limit == 0 {
            return Err(invalid("Invalid ALAC compressed sample or Rice width"));
        }
        // What:
        //     `bits.take(8)?` reads the eight-bit stereo mixing shift,
        //     and `bits.signed(8)?` reads the eight-bit stereo mixing weight as signed.
        // Why:
        //     Even a mono element reads both bytes,
        //     because the format places them in the shared element header;
        //     the weight and shift say how the two channels were mixed for a pair.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const shift = bits.take(8);
        // const weight = bits.signed(8);
        // ```
        let shift = bits.take(8)?;
        // Apple's `ALCDecoder.cpp` reads the mixing weight as a signed `int8_t`.
        let weight = bits.signed(8)?;
        // What:
        //     The condition rejects a shift of 32 or more when a weight is used,
        //     and rejects any nonzero weight or shift on a mono element.
        // Why:
        //     Shifting a 32-bit value by 32 or more is invalid,
        //     and a mono element has no second channel to mix.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if ((weight !== 0 && shift >= 32) || (!paired && (weight !== 0 || shift !== 0))) throw invalid("Invalid ALAC channel mixing parameters");
        // ```
        if (weight != 0 && shift >= i32::BITS) || (!paired && (weight != 0 || shift != 0)) {
            return Err(invalid("Invalid ALAC channel mixing parameters"));
        }
        // What:
        //     `Predictor::read(bits, &self.config)?` reads the first channel's predictor header.
        //     `&self.config` lends the stream configuration read-only to the reader.
        // Why:
        //     Prediction state starts immediately after the mixing fields.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const first = Predictor.read(bits, this.config);
        // ```
        let mut first = Predictor::read(bits, &self.config)?;
        // What:
        //     A pair element has a second predictor header;
        //     `if paired { Some(Predictor::read(bits, &self.config)?) } else { None }`
        //     wraps it in `Option`.
        //     `Some(...)` is the present variant and `None` the absent one;
        //     `?` returns an error from the read.
        //     `mut` allows passing the second predictor mutably to `decode` below.
        // Why:
        //     A mono element has only one channel and no second header.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const second = paired ? Predictor.read(bits, this.config) : undefined;
        // ```
        let mut second = if paired {
            Some(Predictor::read(bits, &self.config)?)
        } else {
            None
        };
        // What:
        //     `let mut extra = *bits;` copies the cursor before the low bytes are skipped.
        //     `*bits` dereferences the mutable borrow to copy the cursor value;
        //     the cursor is `Copy`, so this saves its position without touching the packet bytes.
        //     `mut` lets `extra` be advanced later with `take`.
        // Why:
        //     The low bytes are interleaved before both residual planes in the packet,
        //     but they are reattached after reversing the stereo matrix,
        //     so their start position must be remembered while the residuals are decoded.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let extra = { ...bits };
        // ```
        let mut extra = *bits;
        // What:
        //     `bits.skip(frames * destinations.len() * low as usize)?` advances the main cursor past
        //     all the saved low bytes (one per frame per channel of this element).
        //     `as usize` widens the bit count for the skip and `?` returns a truncation error.
        // Why:
        //     The prediction-coded residuals start after the low-byte block.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // bits.skip(frames * destinations.length * low);
        // ```
        bits.skip(frames * destinations.len() * low as usize)?;
        // What:
        //     `self.first.resize(frames, 0)` grows or shrinks the first plane to this packet's frame count,
        //     filling new slots with zero.
        // Why:
        //     The plane may hold a longer packet from an earlier call,
        //     and this packet may be a shorter final one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.first.length = frames; // zero-filled for new entries
        // ```
        self.first.resize(frames, 0);
        // Decode the first channel's residuals and rebuild its samples into the plane.
        first.decode(bits, &self.config, width, &mut self.first)?;
        // What:
        //     `if let Some(predictor) = &mut second { ... }` runs only for a pair element.
        //     The pattern borrows the second predictor mutably,
        //     and `&mut` makes that borrow.
        // Why:
        //     A mono element has no second channel plane to decode.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (second !== undefined) { ... }
        // ```
        if let Some(predictor) = &mut second {
            // Size the second plane to the packet's frames.
            self.second.resize(frames, 0);
            // Decode the second channel's residuals and rebuild its samples.
            predictor.decode(bits, &self.config, width, &mut self.second)?;
            // A nonzero weight means the two channels were decorrelated and must be unmixed.
            if weight != 0 {
                // What:
                //     `for (left, right) in self.first.iter_mut().zip(&mut self.second)` walks both planes together,
                //     yielding a mutable reference to each channel's sample for the same frame.
                //     `iter_mut` borrows the first plane mutably,
                //     `&mut self.second` borrows the second mutably,
                //     and `zip` matches them by index up to the shorter (equal) length.
                // Why:
                //     The stereo matrix mixes each frame's two channels together,
                //     so both channels of one frame must be updated in place.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // for (let i = 0; i < frames; i++) { const left = this.first[i], right = this.second[i]; ... }
                // ```
                for (left, right) in self.first.iter_mut().zip(&mut self.second) {
                    // Keep the transmitted difference before overwriting the right sample.
                    let difference = *right;
                    // What:
                    //     `*right = left.wrapping_sub(difference.wrapping_mul(weight) >> shift);`
                    //     reconstructs the right channel first:
                    //     multiply the difference by the weight (mod 2^32),
                    //     shift right arithmetically by the stream's shift,
                    //     and subtract that from the left sample to get the right.
                    //     `*right` writes through the mutable borrow,
                    //     `left.wrapping_sub(...)` subtracts from the left sample (a shared borrow dereferenced to a value),
                    //     and `>>` is an arithmetic shift of the signed product.
                    // Why:
                    //     FFmpeg `alacdsp.c` `decorrelate_stereo` reconstructs the right channel first,
                    //     then adds the signed difference back to get the left.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // right = left - ((Math.imul(difference, weight) >> shift);
                    // ```
                    *right = left.wrapping_sub(difference.wrapping_mul(weight) >> shift);
                    // What:
                    //     `*left = right.wrapping_add(difference)` adds the difference to the reconstructed right channel to get the left.
                    // Why:
                    //     The encoder stored the right channel as the difference of two mixes,
                    //     so the left is the right plus that difference.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // left = right + difference;
                    // ```
                    *left = right.wrapping_add(difference);
                }
            }
        }
        // What:
        //     `if low == u8::BITS && !paired` selects the one-byte mono case that has a fast path;
        //     `extra.restore_bytes(&mut self.first)?` reattaches each stored low byte to its high sample.
        // Why:
        //     24-bit mono streams put one byte per sample in the low-byte block,
        //     and one vectorized pass restores them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (low === 8 && !paired) extra.restoreBytes(this.first);
        // ```
        if low == u8::BITS && !paired {
            extra.restore_bytes(&mut self.first)?;
        // What:
        //     `else if low != 0` handles every other arrangement with low bytes.
        // Why:
        //     Stereo or wider low blocks interleave the bytes in channel order after unmixing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // else if (low !== 0) { ... }
        // ```
        } else if low != 0 {
            // What:
            //     `for index in 0..frames` walks each frame in order.
            // Why:
            //     Each frame carries a low-bit field for the first channel and, for a pair,
            //     one for the second.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (let index = 0; index < frames; index++) { ... }
            // ```
            for index in 0..frames {
                // What:
                //     `self.first[index] = (self.first[index] << low) | extra.take(low)? as i32;`
                //     shifts the predicted high part left by the low-byte width,
                //     ORs the next `low` bits read from the saved cursor,
                //     and stores the whole sample.
                //     `<<` shifts, `|` is bitwise OR,
                //     `extra.take(low)?` reads the field and propagates a truncation error,
                //     and `as i32` reinterprets the unsigned field as signed two's complement.
                // Why:
                //     The saved low bytes were taken before the residuals;
                //     reading them in order after unmixing puts each back under its sample.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // this.first[index] = (this.first[index] << low) | extra.take(low);
                // ```
                self.first[index] = (self.first[index] << low) | extra.take(low)? as i32;
                // A pair element stores the second channel's low bits right after the first's.
                if paired {
                    // `self.second[index] << low` shifts the second plane's high part and ORs its low bits.
                    self.second[index] = (self.second[index] << low) | extra.take(low)? as i32;
                }
            }
        }
        // Write both planes into the interleaved output at this element's destination positions.
        self.write_samples(destinations, output);
        // The element's channels are complete.
        return Ok(());
    }

    /// What:
    ///     `write_samples` converts the decoded planes into the interleaved float output
    ///     at the element's destination channel positions.
    ///     Mono and ordinary stereo have their own loops so contiguous conversion can vectorize.
    /// Why:
    ///     The two most common layouts (one channel,
    ///     and stereo in layout order) avoid the general per-index path.
    ///     The layout order is not always channel order:
    ///     surround streams may put another speaker first.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// writeSamples(destinations: number[], output: Float32Array): void {
    ///   // fill output with float(first[i], depth) and float(second[i], depth)
    /// }
    /// ```
    fn write_samples(
        &self,
        destinations: &[usize],
        output: &mut [f32],
    ) {
        // The stream's sample bit depth, passed to each float conversion.
        let depth = self.config.depth;
        // The total channel count, the frame stride of the interleaved output.
        let channels = self.config.layout.len();
        // What:
        //     `match (channels, destinations)` tests the total channel count together with
        //     this element's destination slice, so the specialized arms cover mono and in-order stereo.
        //     Patterns `(1, _)` and `(2, [0, 1])` match a tuple,
        //     with `_` ignoring a field and `[0, 1]` matching a two-element slice of exact values.
        //     The `_` arm is the general loop for every other layout.
        // Why:
        //     Mono has one slot per frame and stereo fills both slots in order when the destinations are 0 and 1.
        //     A surround layout needs the general index path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (channels === 1) { ... } else if (channels === 2 && destinations[0] === 0 && destinations[1] === 1) { ... } else { ... }
        // ```
        match (channels, destinations) {
            // Mono: one sample per frame, so the output and the first plane are the same length.
            (1, _) => {
                // What:
                //     `for (sample, &first) in output.iter_mut().zip(&self.first)` walks output slots
                //     paired with the first plane's samples, borrowing each output element mutably and
                //     each sample by value.
                // Why:
                //     Writing each value straight into the output avoids an intermediate buffer.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // for (let i = 0; i < output.length; i++) output[i] = float(this.first[i], depth);
                // ```
                for (sample, &first) in output.iter_mut().zip(&self.first) {
                    // Convert one sample and store it in its output slot.
                    *sample = float(first, depth);
                }
            }
            // In-order stereo: rows of two floats, left then right.
            (2, [0, 1]) => {
                // What:
                //     `output.as_chunks_mut::<2>().0.iter_mut()` walks the output as mutable two-float rows.
                //     `as_chunks_mut::<2>()` returns `(rows, remainder)` and `.0` keeps the rows;
                //     each row is a `&mut [f32; 2]`.
                //     `.zip(&self.first).zip(&self.second)` pairs each row with one sample from each plane.
                //     The tuple pattern `((row, &left), &right)` destructures the nested pairs.
                // Why:
                //     Each frame's two samples come from the two planes at the same index,
                //     and the fixed two-slot row lets the loop vectorize.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // for (let i = 0; i < this.first.length; i++) { output[2*i] = float(this.first[i], depth); output[2*i+1] = float(this.second[i], depth); }
                // ```
                for ((row, &left), &right) in output
                    .as_chunks_mut::<2>()
                    .0
                    .iter_mut()
                    .zip(&self.first)
                    .zip(&self.second)
                {
                    // Write the left sample into slot 0 of the frame.
                    row[0] = float(left, depth);
                    // Write the right sample into slot 1 of the frame.
                    row[1] = float(right, depth);
                }
            }
            // Every other layout: place each channel by its destination index.
            _ => {
                // What:
                //     `for (index, row) in output.chunks_exact_mut(channels).enumerate()` walks each frame's
                //     row of `channels` floats together with its index.
                //     `enumerate()` adds the zero-based frame number to each item.
                // Why:
                //     A surround element may fill channel 2 while another element filled 0 and 1,
                //     so the frame index selects each plane's sample and the destination index picks the slot.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // for (let index = 0; index < output.length / channels; index++) { ... }
                // ```
                for (index, row) in output.chunks_exact_mut(channels).enumerate() {
                    // Fill the first channel's slot of this frame with its converted sample.
                    row[destinations[0]] = float(self.first[index], depth);
                    // A pair element fills a second slot, found with the optional `get(1)`.
                    if let Some(&second) = destinations.get(1) {
                        // Write the second channel's converted sample into its layout slot.
                        row[second] = float(self.second[index], depth);
                    }
                }
            }
        }
    }
}

/// What:
///     `float` converts one signed ALAC sample to a player float,
///     left-aligned to the signed 32-bit PCM convention before dividing by 2^31.
///     `sample` is the decoder's 32-bit sample and `depth` the stream's sample bit width.
/// Why:
///     Left-aligning shifts the sample's own sign bit to bit 31,
///     so the top bit of a narrow sample becomes the sign bit of the 32-bit value,
///     which also drops the stereo prediction bit from narrower samples.
///     Dividing by 2^31 maps the signed range to -1.0 through nearly +1.0.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function float(sample: number, depth: number): number {
///   return Math.fround((sample << (32 - depth)) / 2 ** 31);
/// }
/// ```
#[inline]
fn float(
    sample: i32,
    depth: u32,
) -> f32 {
    // What:
    //     `(sample << (i32::BITS - depth)) as f32 / (1u32 << (i32::BITS - 1)) as f32`:
    //     shift the sample left so its sign bit lands at bit 31,
    //     reinterpret it as a float via `as f32`,
    //     and divide by `2 ** 31` as a float.
    //     `i32::BITS` is 32,
    //     `1u32 << 31` is the unsigned divisor 2147483648 built without a signed overflow,
    //     and `as f32` converts both.
    // Why:
    //     One arithmetic step scales any supported bit depth onto the same -1.0 to 1.0 range.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Math.fround((sample << (32 - depth)) / 2147483648);
    // ```
    return (sample << (i32::BITS - depth)) as f32 / (1u32 << (i32::BITS - 1)) as f32;
}

/// What:
///     `skip_metadata` reads and discards one data-stream or fill element.
///     `bits` is the packet cursor.
///     `tag: u32` is the element's tag,
///     which decides the element's header layout.
/// Why:
///     Apple's data-stream and fill elements carry no sound.
///     Each extension field adds to a saturated count in the element header,
///     and their bytes must be skipped before the next tag can be read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function skipMetadata(bits: Bits, tag: number): void {
///   if (tag === DATA) {
///     bits.skip(4); const aligned = bits.take(1) !== 0; let count = bits.take(8);
///     const length = count === 255 ? count + bits.take(8) : count;
///     if (aligned) bits.align();
///     bits.skip(length * 8);
///   } else {
///     const count = bits.take(4);
///     const length = count === 15 ? count - 1 + bits.take(8) : count;
///     bits.skip(length * 8);
///   }
/// }
/// ```
fn skip_metadata(
    bits: &mut Bits<'_>,
    tag: u32,
) -> io::Result<()> {
    // What:
    //     The `if tag == DATA { ... } else { ... }` expression computes the element's payload length in bytes
    //     from a layout that depends on its tag.
    //     `DATA` elements carry four reserved bits,
    //     one alignment bit and an eight-bit count that extends by one byte when the count is all ones.
    //     `FILL` elements carry a four-bit count that extends by one byte when the count is 15.
    //     `?` inside each arm propagates a truncated header,
    //     and `u32::from(u8::MAX)` widens the all-ones count.
    // Why:
    //     The two metadata elements share the job of advancing the cursor
    //     but read differently sized count fields and optional alignment padding.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = tag === DATA ? readDataLength(bits) : readFillLength(bits);
    // ```
    let bytes = if tag == DATA {
        // Skip the four reserved bits that begin a data-stream element.
        bits.skip(4)?;
        // Read the one-bit alignment flag; a true value pads to the next byte boundary later.
        let aligned = bits.take(1)? != 0;
        // Read the eight-bit length count.
        let count = bits.take(8)?;
        // What:
        //     `if count == u32::from(u8::MAX) { count + bits.take(8)? } else { count }`
        //     is the length: an all-ones count means one more byte holds the rest of the length.
        // Why:
        //     The eight-bit count saturates at 255 and the extension byte adds to it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const length = count === 255 ? count + bits.take(8) : count;
        // ```
        let length = if count == u32::from(u8::MAX) {
            count + bits.take(8)?
        } else {
            count
        };
        // When the alignment flag is set, move to the next byte boundary.
        if aligned {
            bits.align()?;
        }
        // The data-stream element's payload length in bytes.
        length
    } else {
        // Read the four-bit count of a fill element.
        let count = bits.take(4)?;
        // What:
        //     `if count == 15 { count - 1 + bits.take(8)? } else { count }`
        //     is the fill length: the all-ones value 15 is a prefix and its own first byte,
        //     so fourteen counts as the first part added to the extension byte.
        // Why:
        //     The four-bit count saturates at 15,
        //     and subtracting one avoids double-counting that saturated value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const length = count === 15 ? count - 1 + bits.take(8) : count;
        // ```
        if count == 15 {
            count - 1 + bits.take(8)?
        } else {
            count
        }
    };
    // What:
    //     `bits.skip(bytes as usize * u8::BITS as usize)` advances the cursor past the payload bytes.
    //     `as usize` widens the byte count and the times-eight to a bit count,
    //     then `?` returns early if the payload passes the packet end.
    // Why:
    //     The cursor is left on the next element's tag after the payload.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return bits.skip(bytes * 8);
    // ```
    return bits.skip(bytes as usize * u8::BITS as usize);
}

/// What:
///     The `tests` module holds the decoder's unit tests in a sidecar file.
/// Why:
///     The package rule keeps tests beside the shipped module in their own file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './alac_tests.ts';
/// ```
#[cfg(test)]
#[path = "alac_tests.rs"]
mod tests;
