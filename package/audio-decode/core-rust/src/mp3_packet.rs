// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     Decode MPEG audio packets extracted by MP4 and Matroska.
//!     Unlike raw files,
//!     the container supplies timestamps,
//!     encoder delay and padding.
//!     This module decodes every coded frame in one container packet,
//!     including frames omitted by a seek,
//!     and shares the Layer III boundary parser with `mp3_frames`.
//! Why:
//!     A container packet can hold one or several self-contained MPEG frames and may trim any part of them.
//!     Playback and peak measurement need the same decoded samples as continuous playback,
//!     so trimming happens after all frames in the packet have advanced decoder history.
//!     Layer I and II use the subband decoder while Layer III uses the reservoir-aware decoder.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class PacketDecoder {
//!   static new(rate: number, channels: number): PacketDecoder {}
//!   static fromPacket(packet: Uint8Array): PacketDecoder {}
//!   frames(packet: Uint8Array): bigint {}
//!   decode(packet: Uint8Array, trimStart: bigint, trimEnd: bigint): Float32Array {}
//!   reset(): void {}
//! }
//! ```

/// What:
///     `super::frames` is the parent `mp3` module's packet boundary parser.
///     It provides `parse`,
///     `side_start`,
///     `main_start` and the layout helpers used to validate and split MPEG frames.
/// Why:
///     Container packets and raw MP3 files must accept exactly the same frame headers and byte offsets,
///     so this module borrows the shared parser instead of duplicating header validation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parse, sideStart, mainStart } from "./mp3_frames.ts";
/// ```
use super::frames;

/// What:
///     `restart` is the side module that refills the Layer III bit reservoir and tracks synthesis history after a seek.
///     It adds the reservoir-priming and history-length methods to `PacketDecoder`.
/// Why:
///     Restart state belongs beside the decoder rather than in the byte-stream reader,
///     and the sidecar name matches `mp3_packet_history.rs` beside this file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Restart } from "./mp3_packet_history.ts";
/// ```
#[path = "mp3_packet_history.rs"]
mod restart;

/// What:
///     `rusty_mp3` is the repository's adapted MPEG audio decoder crate.
///     `Mp3Decode` is its Layer III stateful decoder,
///     `header::FrameHeader` is its Layer III frame header,
///     and `layer12` provides the Layer I and II types:
///     `Layer`,
///     `Layer12Decode` and `Layer12Header`.
/// Why:
///     This module decodes every MPEG audio layer found in container packets,
///     so it imports the Layer III decoder and the shared subband decoder.
///     `FrameHeader` and `Layer12Header` are parsed here first so packet shape and trim counts are known before decoding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No Node module decodes MPEG audio. The Rust crate in src/vendor/rusty-mp3-decoder supplies it.
/// type Mp3Decode = { decodeFrame(header: FrameHeader, side: Uint8Array, main: Uint8Array): Float32Array };
/// type Layer12Decode = { tryDecodeFrame(header: Layer12Header, frame: Uint8Array): Float32Array };
/// ```
use rusty_mp3::{
    Mp3Decode,
    header::FrameHeader,
    layer12::{
        Layer,
        Layer12Decode,
        Layer12Header,
    },
};

/// What:
///     `std::io` is Rust's standard input and output module.
///     `io` is the module itself,
///     used as `io::Result` and `io::Error`;
///     `ErrorKind` is the category enum used to mark unsupported or damaged packet input.
/// Why:
///     The container readers and the shared playback layer pass errors through `io::Error`,
///     so every malformed packet here becomes `ErrorKind::InvalidData` that the host can report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a function throws an Error with a `kind`.
/// ```
use std::io::{
    self,
    ErrorKind,
};

/// What:
///     `invalid` builds an `io::Error` whose kind is `InvalidData` from a fixed message string.
///     `reason: &'static str` borrows a string literal that lives for the whole program;
///     its sibling `String` would allocate a new owned message on every failure.
/// Why:
///     An invalid container packet must not be mistaken for end of playback,
///     so every malformed header or decode answer carries the invalid-data category instead of an empty sample block.
///     All messages in this file are fixed literals,
///     so no allocation is needed on the error path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function invalid(reason: string): Error {
///   return Object.assign(new Error(reason), { kind: "InvalidData" });
/// }
/// ```
fn invalid(reason: &'static str) -> io::Error {
    // What:
    //     `return io::Error::new(ErrorKind::InvalidData, reason)` builds the error value and returns it.
    // Why:
    //     Every caller needs a ready `Result` failure with the invalid-data category.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Object.assign(new Error(reason), { kind: "InvalidData" });
    // ```
    return io::Error::new(ErrorKind::InvalidData, reason);
}

/// What:
///     `decoder_error` converts one imported `rusty_mp3::Error` into an `io::Error` marked `InvalidData`.
///     Its sibling `invalid` takes a fixed message,
///     while this function preserves the imported decoder's own error text and category.
/// Why:
///     Header parse and frame decode both fail through the imported error type,
///     and the shared host interface expects the invalid-data category with the original reason preserved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decoderError(error: Error): Error {
///   return Object.assign(new Error(String(error)), { kind: "InvalidData" });
/// }
/// ```
fn decoder_error(error: rusty_mp3::Error) -> io::Error {
    // What:
    //     `io::Error::new(ErrorKind::InvalidData, error)` wraps the imported error value as the source message.
    // Why:
    //     Losing the decoder's explanation would make a damaged packet look like an unattributed bad layout.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Object.assign(new Error(String(error)), { kind: "InvalidData" });
    // ```
    return io::Error::new(ErrorKind::InvalidData, error);
}

/// What:
///     `Kind` identifies the coding family and layer that must remain stable across one track.
///     `Subband(Layer)` holds Layer I or II,
///     while `Layer3` marks the Layer III reservoir decoder.
///     Its siblings are the full headers in `Coding`,
///     which are too detailed for a simple equality check.
///     `#[derive(Clone, Copy, PartialEq, Eq)]` generates copying and the equality used by `check`.
/// Why:
///     The coding layer must remain stable even for variable-rate audio,
///     because Layers I and II share the subband decoder with different synthesis timelines while Layer III has a bit reservoir.
///     A small copyable value lets `check` compare the current and previous family without borrowing headers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Kind = { layer: "Subband"; value: Layer } | { layer: "Layer3" };
/// ```
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// What:
    ///     `Subband(Layer)` carries whether this stream is Layer I or Layer II.
    /// Why:
    ///     Layer I and II share the subband decoder but have different synthesis timelines,
    ///     so the layer number must stay the same for the whole track.
    Subband(
        /// Layer I or Layer II marker carried by this subband family.
        Layer,
    ),
    /// What:
    ///     `Layer3` marks a Layer III stream without carrying its header.
    /// Why:
    ///     Layer III can refer to compressed data from earlier packets,
    ///     and this family marker keeps it distinct from the subband layers.
    Layer3,
}

/// What:
///     `Coding` retains the full parsed frame header until that frame is decoded.
///     `Subband(Layer12Header)` holds a Layer I or II header and `Layer3(FrameHeader)` a Layer III header.
/// Why:
///     The decoder needs the complete header fields,
///     and keeping the parsed header avoids reparsing the same bytes before decode.
///     Its sibling `Kind` is the reduced equality value derived from this enum.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Coding = { kind: "Subband"; header: Layer12Header } | { kind: "Layer3"; header: FrameHeader };
/// ```
enum Coding {
    /// What:
    ///     `Subband(Layer12Header)` owns a parsed Layer I or II header.
    /// Why:
    ///     The subband decoder API takes this header to find bitrate,
    ///     layer and frame length.
    Subband(
        /// Parsed Layer I or Layer II header kept until decode.
        Layer12Header,
    ),
    /// What:
    ///     `Layer3(FrameHeader)` owns a parsed Layer III header.
    /// Why:
    ///     The reservoir-aware decoder needs this header for granule count,
    ///     channel mode and side-information length.
    Layer3(
        /// Parsed Layer III header kept until decode.
        FrameHeader,
    ),
}

/// What:
///     `Frame<'a>` is one validated compressed MPEG frame plus its checked audio layout.
///     `data: &'a [u8]` borrows the packet bytes,
///     `coding` holds the parsed header,
///     `rate` and `channels` are the output clock and width,
///     and `samples` is the per-channel frame count.
///     `'a` ties the borrowed `data` slice to the caller's packet buffer,
///     which outlives every use of this frame.
/// Why:
///     Codecs can put multiple self-contained MPEG frames into one container packet,
///     so each frame carries its own header,
///     rate,
///     width and sample count while sharing the caller's packet memory.
///     Borrowing avoids copying each compressed frame before decode;
///     its siblings `Vec<u8>` and `[u8; N]` would own or fix the bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Frame = { data: Uint8Array; coding: Coding; rate: number; channels: number; samples: bigint };
/// ```
struct Frame<'a> {
    /// What:
    ///     `data: &'a [u8]` borrows the complete frame bytes,
    ///     including its header and any checksum word.
    ///     Its siblings `Vec<u8>` and `[u8; N]` are an owned growable buffer and a fixed array.
    /// Why:
    ///     The frame bytes live in the caller's packet slice until decoding finishes,
    ///     and borrowing lets several frames of one packet be validated without copying.
    ///     `Vec<u8>` would allocate a copy per frame and `[u8; N]` cannot hold variable-length frames.
    data: &'a [u8],
    /// What:
    ///     `coding: Coding` is the parsed header that tells which decoder consumes this frame.
    /// Why:
    ///     `one` selects the Layer III or subband decoder from this value.
    coding: Coding,
    /// What:
    ///     `rate: u32` is the sample frames per second in each channel.
    ///     `u32` matches the MPEG sample-rate field;
    ///     its siblings `u64`,
    ///     `i32` and `usize` are wider,
    ///     signed or platform-sized.
    /// Why:
    ///     Every frame in a track must keep this clock,
    ///     which `PacketDecoder::check` compares against the container's declared rate.
    rate: u32,
    /// What:
    ///     `channels: u16` is the interleaved channel count,
    ///     one or two for MPEG audio.
    ///     `u16` matches the public playback channel type;
    ///     its siblings `u8`,
    ///     `u32` and `usize` are narrower or need casts.
    /// Why:
    ///     Same-track layout checks and interleaved trim arithmetic need the width.
    channels: u16,
    /// What:
    ///     `samples: u64` is the per-channel sample frame count this frame decodes to.
    ///     `u64` matches the packet timing accumulator's width;
    ///     its siblings `u32`,
    ///     `usize` and `i64` would be narrower,
    ///     platform-sized or signed.
    /// Why:
    ///     A packet can contain several frames and the sum must not overflow on long container packets,
    ///     while the public frames count is a 64-bit value.
    samples: u64,
}

/// What:
///     The `impl<'a> Frame<'a>` block parses frames from borrowed packet bytes and exposes their family.
/// Why:
///     Parsing and splitting belong on `Frame` so `take` and `header` can share one header validation path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods grouped on the Frame type.
/// ```
impl<'a> Frame<'a> {
    /// What:
    ///     `take` splits one complete frame from the front of a borrowed slice cursor and advances the cursor.
    ///     `bytes: &mut &'a [u8]` is a mutable borrow of a borrowed byte slice:
    ///     the outer `&mut` lets this function move the cursor while the inner `&[u8]` is the packet bytes.
    ///     Its sibling `&'a [u8]` alone could not advance the caller's cursor.
    /// Why:
    ///     A container packet may hold multiple frames,
    ///     so each `take` removes one complete frame and leaves the remainder for the next call.
    ///     The cursor advances only after a full frame exists,
    ///     so a truncated frame is not half-consumed.
    ///
    /// # Errors
    ///
    /// Returns `InvalidData` for an incomplete header or a frame longer than the remaining bytes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// take(cursor: { bytes: Uint8Array }): Frame {
    ///   const [frame, size] = Frame.header(cursor.bytes);
    ///   if (cursor.bytes.length < size) throw invalid("truncated MPEG audio frame");
    ///   const data = cursor.bytes.subarray(0, size);
    ///   cursor.bytes = cursor.bytes.subarray(size);
    ///   return { ...frame, data };
    /// }
    /// ```
    fn take(bytes: &mut &'a [u8]) -> io::Result<Self> {
        // What:
        //     `Self::header(bytes)?` validates the header without consuming it,
        //     returning a partly filled `Frame` template and the total frame byte size;
        //     `mut frame` makes that template writable so `data` can be filled below.
        // Why:
        //     Header validation supplies rate,
        //     channels and sample count before the payload length is checked.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let [frame, size] = Frame.header(bytes);
        // ```
        let (mut frame, size) = Self::header(bytes)?;
        // What:
        //     `bytes.split_at_checked(size)` returns `Some((data, remainder))` when at least `size` bytes remain,
        //     and `None` otherwise.
        //     The `let Some((data, remainder)) = ... else` is a let-else early return when the packet is too short.
        //     `data` borrows the complete frame and `remainder` borrows the bytes after it.
        // Why:
        //     A truncated frame is invalid data,
        //     and not advancing the cursor on that error keeps the caller's slice unchanged.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (bytes.bytes.length < size) throw invalid("truncated MPEG audio frame");
        // const data = bytes.bytes.subarray(0, size);
        // const remainder = bytes.bytes.subarray(size);
        // ```
        let Some((data, remainder)) = bytes.split_at_checked(size) else {
            // `Err(invalid(...))` returns the fixed invalid-data error for a short frame.
            return Err(invalid("truncated MPEG audio frame"));
        };
        // What:
        //     `*bytes = remainder` writes through the mutable borrow,
        //     moving the caller's slice cursor past the bytes just split off.
        // Why:
        //     The next `take` in a multi-frame packet starts at the next frame header.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // bytes.bytes = remainder;
        // ```
        *bytes = remainder;
        // What:
        //     `frame.data = data` fills the header template with the borrowed frame bytes.
        // Why:
        //     The returned `Frame` now owns its header fields and borrows the complete compressed frame.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // frame.data = data;
        // ```
        frame.data = data;
        // `Ok(frame)` hands back the frame whose bytes and header facts are now aligned at this packet position.
        return Ok(frame);
    }

    /// What:
    ///     `header` validates just the first four bytes of a packet and describes one MPEG frame without requiring its body.
    ///     `bytes: &'a [u8]` borrows at least the candidate header bytes.
    ///     The returned tuple `(Self, usize)` pairs a partly filled `Frame` with the total frame byte length.
    /// Why:
    ///     A seek path can validate a single-frame packet header without reading or copying the payload,
    ///     and `take` reuses the same header validation before splitting the complete frame.
    ///     The parser tries Layer III first and falls back to the Layer I/II header parser,
    ///     because both share the same leading sync word.
    ///
    /// # Errors
    ///
    /// Returns `InvalidData` for a short header,
    /// a malformed header or a free-format frame whose size is not in the header.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// header(bytes: Uint8Array): [Frame, number] {
    ///   if (bytes.length < 4) throw invalid("incomplete MPEG packet header");
    ///   const prefix = bytes.subarray(0, 4);
    ///   if (parseLayer3(prefix)) { ... } else { const h = parseLayer12(prefix); ... }
    ///   return [frame, size];
    /// }
    /// ```
    fn header(bytes: &'a [u8]) -> io::Result<(Self, usize)> {
        // What:
        //     `bytes.first_chunk::<4>()` returns `Some(&[u8; 4])` when four bytes exist,
        //     and `None` for a shorter slice.
        //     `let Some(&prefix) = ... else` copies the four-byte array out of the borrow
        //     or returns the incomplete-header error early.
        // Why:
        //     Both header parsers take a fixed four-byte array,
        //     and checking its presence first avoids indexing a short packet.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (bytes.length < 4) throw invalid("incomplete MPEG packet header");
        // const prefix = bytes.subarray(0, 4);
        // ```
        let Some(&prefix) = bytes.first_chunk::<4>() else {
            // `Err(invalid(...))` returns the fixed error for a packet too short to hold a header.
            return Err(invalid("incomplete MPEG packet header"));
        };
        // What:
        //     This `if let` tries the Layer III parser `frames::parse(prefix)`.
        //     When it succeeds, `header` is the Layer III header and the branch records its frame size,
        //     sample rate,
        //     channel count,
        //     per-frame sample count and `Coding::Layer3(header)`.
        //     `as u16` and `as u64` widen the header's small channel and sample counts.
        // Why:
        //     The shared parser returns `Option` because Layer I and II use a different header layout;
        //     a successful Layer III parse fixes all five frame facts in one place.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let coding, rate, channels, samples, size;
        // if (parse(prefix)) {
        //   const header = parse(prefix);
        //   size = header.frameSize(); rate = header.sampleRate;
        //   channels = header.channelModeChannels; samples = BigInt(header.samplesPerFrame);
        //   coding = { kind: "Layer3", header };
        // } else { ... }
        // ```
        let (coding, rate, channels, samples, size) = if let Some(header) = frames::parse(prefix) {
            // `header.frame_size()` is the total frame length in bytes from the validated header.
            let length = header.frame_size();
            // `header.sample_rate` is the MPEG sample clock in frames per second.
            let clock = header.sample_rate;
            // `header.channel_mode.channels() as u16` narrows the small channel count to the public width.
            let width = header.channel_mode.channels() as u16;
            // `header.version.samples_per_frame() as u64` widens the granule-derived sample count.
            let count = header.version.samples_per_frame() as u64;
            // The tuple groups the five facts for the shared return below.
            (Coding::Layer3(header), clock, width, count, length)
        } else {
            // What:
            //     `Layer12Header::parse(prefix).map_err(decoder_error)?` tries the Layer I/II parser,
            //     converts its crate error to invalid data, and propagates failure.
            // Why:
            //     A sync word that is not Layer III must be a valid Layer I or II header or this packet is invalid.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const header = parseLayer12(prefix);
            // ```
            let header = Layer12Header::parse(prefix).map_err(decoder_error)?;
            // What:
            //     `header.frame_size()` returns `Some(length)` for a bitrate-coded frame or `None` for a free-format frame.
            //     `let Some(length) = ... else` returns the free-format error because container packets carry no size scanner here.
            // Why:
            //     A free-format frame's length is the distance to the next sync word,
            //     which a single container packet cannot establish without a stream scanner.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (header.frameSize() === undefined) throw invalid("free-format MPEG packet has no frame length");
            // const length = header.frameSize();
            // ```
            let Some(length) = header.frame_size() else {
                // `Err(invalid(...))` returns the fixed error for a container free-format packet.
                return Err(invalid("free-format MPEG packet has no frame length"));
            };
            // `header.sample_rate` is the subband layer's sample clock.
            let clock = header.sample_rate;
            // `header.channels() as u16` narrows the Layer I/II channel count to the public width.
            let width = header.channels() as u16;
            // `header.samples_per_frame() as u64` widens the layer's per-frame sample count.
            let count = header.samples_per_frame() as u64;
            // The tuple groups the same five facts for the shared return below.
            (Coding::Subband(header), clock, width, count, length)
        };
        // What:
        //     `Ok((Self { data: bytes, coding, rate, channels, samples }, size))`
        //     builds a frame whose `data` still points at the whole remaining packet because `take` will narrow it later.
        //     The returned tuple pairs that frame with the header's total size.
        // Why:
        //     Header-only validation must return the size while `take` fills the exact frame slice.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [{ data: bytes, coding, rate, channels, samples }, size];
        // ```
        return Ok((
            Self {
                data: bytes,
                coding,
                rate,
                channels,
                samples,
            },
            size,
        ));
    }

    /// What:
    ///     `kind` reduces this frame's `Coding` header to the small `Kind` family value.
    /// Why:
    ///     `PacketDecoder::check` compares every frame against the track's first family without comparing entire headers.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// kind(): Kind {
    ///   return this.coding.kind === "Layer3" ? { layer: "Layer3" } : { layer: "Subband", value: this.coding.header.layer };
    /// }
    /// ```
    fn kind(&self) -> Kind {
        // What:
        //     `match &self.coding` borrows the frame's header enum read-only.
        //     The `Layer3(_)` arm returns `Kind::Layer3` and the `Subband(header)` arm copies the layer into `Kind::Subband`.
        // Why:
        //     Only the family and subband layer matter for the same-track stability check.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.coding.kind === "Layer3" ? { layer: "Layer3" } : { layer: "Subband", value: this.coding.header.layer };
        // ```
        return match &self.coding {
            // A Layer III header maps to the Layer III family marker.
            Coding::Layer3(_) => Kind::Layer3,
            // A subband header maps to the subband family and copies its Layer I or II value.
            Coding::Subband(header) => Kind::Subband(header.layer),
        };
    }
}

/// What:
///     `History` owns the large decoder state chosen for this stream's layer.
///     `Layer3(Box<Mp3Decode>)` holds the Layer III decoder and `Subband(Box<Layer12Decode>)` the subband decoder.
///     `Box<T>` stores the large transform on the heap and owns it;
///     its siblings `Rc<T>` and `Arc<T>` add shared ownership this single decoder does not need.
/// Why:
///     Keeping the large transforms off the stack and allocating only the selected one
///     lets one `PacketDecoder` stay small until the first frame identifies its layer.
///     The two decoders have different state shapes,
///     so an enum selects the active one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type History = { kind: "Layer3"; decoder: Mp3Decode } | { kind: "Subband"; decoder: Layer12Decode };
/// ```
enum History {
    /// What:
    ///     `Layer3(Box<Mp3Decode>)` owns the reservoir-aware Layer III decoder.
    /// Why:
    ///     Layer III frames can refer to earlier compressed data and need cross-frame transform state.
    Layer3(
        /// Heap-owned Layer III decoder with its reservoir and transform history.
        Box<Mp3Decode>,
    ),
    /// What:
    ///     `Subband(Box<Layer12Decode>)` owns the shared Layer I and II subband decoder.
    /// Why:
    ///     Both earlier layers use one subband synthesis filter bank with per-layer sample counts.
    Subband(
        /// Heap-owned Layer I and II subband decoder.
        Box<Layer12Decode>,
    ),
}

/// What:
///     `PacketDecoder` decodes already demultiplexed MPEG audio packets on one sample clock.
///     `rate` and `channels` are the track's declared output layout,
///     `kind` remembers the first observed layer family,
///     `history` lazily owns the chosen decoder,
///     and `restart` stores seek geometry and reservoir state.
/// Why:
///     Containers supply complete packets with their own timestamps and trims,
///     and this type enforces one stable layout while letting the layer family stay fixed across seeks.
///     It is public because MP4 and Matroska both call it through the `mp3` module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class PacketDecoder {
///   private rate: number;
///   private channels: number;
///   private kind?: Kind;
///   private history?: History;
///   private restart: Restart;
/// }
/// ```
pub struct PacketDecoder {
    /// What:
    ///     `rate: u32` is the declared original sample clock before any device resampling.
    ///     `u32` matches the container's sample-rate field;
    ///     its siblings `u64`,
    ///     `i32` and `usize` are wider,
    ///     signed or platform-sized.
    /// Why:
    ///     Every frame is checked against this clock so a track cannot change rate mid-stream.
    rate: u32,
    /// What:
    ///     `channels: u16` is the declared interleaved output width,
    ///     one or two for MPEG audio.
    ///     `u16` matches the public playback channel type;
    ///     its siblings `u8`,
    ///     `u32` and `usize` are narrower or need casts.
    /// Why:
    ///     The width sizes interleaved output and validates every frame's channel mode.
    channels: u16,
    /// What:
    ///     `kind: Option<Kind>` is the first frame's layer family once known,
    ///     or `None` before the first packet.
    ///     `Option<T>` is Rust's `T | undefined`;
    ///     its sibling `Result<T, E>` carries an error while an unset family here is a normal opening state.
    /// Why:
    ///     `new` is called before any packet reveals whether the stream is Layer I,
    ///     II or III,
    ///     and once known every later packet must agree.
    kind: Option<Kind>,
    /// What:
    ///     `history: Option<History>` holds the active decoder after the first frame allocates it.
    ///     `Option` distinguishes "not allocated yet" from an existing decoder;
    ///     `Some` holds one and `None` means reset dropped it.
    /// Why:
    ///     Allocating a decoder only when the layer is known avoids choosing the wrong transform,
    ///     and reset clears it so a seek starts clean.
    history: Option<History>,
    /// What:
    ///     `restart: restart::Restart` stores the Layer III reservoir,
    ///     frame geometry and synthesis history length used during seeks.
    /// Why:
    ///     The container seek path asks this type how many frames to prime and reset the reservoir through it.
    restart: restart::Restart,
}

/// What:
///     The `impl PacketDecoder` block holds construction,
///     validation,
///     decode and reset operations.
/// Why:
///     Container readers only need these methods and keep the internal header and history types private.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods grouped on the PacketDecoder type.
/// ```
impl PacketDecoder {
    /// What:
    ///     `new` configures a decoder from the container's sample clock and channel layout before any packet arrives.
    ///     `rate` is frames per second and `channels` is one or two;
    ///     other rates or widths are rejected as invalid data.
    /// Why:
    ///     Some containers declare the layout up front and expect packet layout checks against it.
    ///     A zero clock would divide by zero and MPEG audio supports only mono or stereo here.
    ///
    /// # Errors
    ///
    /// Rejects a missing clock or a layout beyond MPEG mono or stereo.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(rate: number, channels: number): PacketDecoder {
    ///   if (rate === 0 || (channels !== 1 && channels !== 2)) throw invalid("invalid MPEG audio output layout");
    ///   return { rate, channels, kind: undefined, history: undefined, restart: Restart.default() };
    /// }
    /// ```
    pub fn new(
        rate: u32,
        channels: u16,
    ) -> io::Result<Self> {
        // What:
        //     This condition rejects a zero sample rate or a channel count other than one or two.
        //     `!matches!(channels, 1 | 2)` is true when the channel width is neither 1 nor 2.
        // Why:
        //     MPEG audio has mono or stereo output,
        //     and a zero clock cannot convert frames to seconds.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (rate === 0 || (channels !== 1 && channels !== 2)) throw invalid("invalid MPEG audio output layout");
        // ```
        if rate == 0 || !matches!(channels, 1 | 2) {
            // `Err(invalid(...))` returns the fixed invalid-layout error.
            return Err(invalid("invalid MPEG audio output layout"));
        }
        // What:
        //     `Ok(Self { ... })` stores the declared layout and starts with unknown kind,
        //     default restart geometry and no decoder.
        // Why:
        //     The first packet will establish the layer and allocate only its decoder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { rate, channels, kind: undefined, history: undefined, restart: Restart.default() };
        // ```
        return Ok(Self {
            rate,
            channels,
            kind: None,
            restart: restart::Restart::default(),
            history: None,
        });
    }

    /// What:
    ///     `from_packet` infers the clock and layout when a container omits or approximates them.
    ///     `packet: &[u8]` borrows the first container packet;
    ///     a local cursor lets `Frame::take` read its first frame.
    /// Why:
    ///     Matroska tracks may declare an approximate rate or width,
    ///     so the first real frame establishes the exact layout and layer family.
    ///     A complete first frame is required to read both the header and its total size.
    ///
    /// # Errors
    ///
    /// The packet must start with a complete MPEG frame.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static fromPacket(packet: Uint8Array): PacketDecoder {
    ///   const frame = Frame.take({ bytes: packet });
    ///   return { rate: frame.rate, channels: frame.channels, kind: frame.kind(), restart: Restart.fromFrame(frame), history: undefined };
    /// }
    /// ```
    pub fn from_packet(mut packet: &[u8]) -> io::Result<Self> {
        // What:
        //     `Frame::take(&mut packet)?` parses and splits the first complete frame,
        //     advancing the local borrowed cursor and returning an error early when no complete frame exists.
        // Why:
        //     The first frame supplies the exact rate,
        //     width and layer family for this track.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const frame = Frame.take({ bytes: packet });
        // ```
        let frame = Frame::take(&mut packet)?;
        // What:
        //     `Ok(Self { .. })` copies the frame's rate and channels,
        //     records its kind as the first family and builds restart geometry from the same frame.
        // Why:
        //     All later packets are checked against these inferred values.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { rate: frame.rate, channels: frame.channels, kind: frame.kind(), restart: Restart.fromFrame(frame), history: undefined };
        // ```
        return Ok(Self {
            rate: frame.rate,
            channels: frame.channels,
            kind: Some(frame.kind()),
            restart: restart::Restart::from_frame(&frame),
            history: None,
        });
    }

    /// What:
    ///     `rate` returns the original sample clock before any device resampling.
    /// Why:
    ///     The player device and seek timing use the track's own rate.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// rate(): number { return this.rate; }
    /// ```
    pub fn rate(&self) -> u32 {
        return self.rate;
    }

    /// What:
    ///     `channels` returns the interleaved output width.
    /// Why:
    ///     Interleaved sample layout and mixer setup need the width.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// channels(): number { return this.channels; }
    /// ```
    pub fn channels(&self) -> u16 {
        return self.channels;
    }

    /// What:
    ///     `check` validates a frame's rate,
    ///     channel width and layer family against this track's expected values before decoder state changes.
    ///     `kind` is the family to compare against,
    ///     either this decoder's remembered kind or the kind from an earlier frame of the same packet.
    /// Why:
    ///     A layout change inside one track would produce interleaved samples with the wrong rate or width,
    ///     so it is rejected before decoding mutates history.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// check(frame: Frame, kind: Kind | undefined): void {
    ///   if (frame.rate !== this.rate || frame.channels !== this.channels || (kind !== undefined && kind !== frame.kind())) {
    ///     throw invalid("MPEG packet layout changed within a track");
    ///   }
    /// }
    /// ```
    fn check(
        &self,
        frame: &Frame<'_>,
        kind: Option<Kind>,
    ) -> io::Result<()> {
        // What:
        //     The condition compares the borrowed frame's rate and channels with the stored layout,
        //     then uses `matches!(kind, Some(value) if value != frame.kind())` to compare an existing family.
        //     `Frame<'_>` uses an anonymous lifetime for the borrowed packet bytes that only need to last this call.
        // Why:
        //     All three facts must stay fixed for a track;
        //     a missing kind before the first packet skips only the family comparison.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (frame.rate !== this.rate || frame.channels !== this.channels || (kind !== undefined && kind !== frame.kind())) {
        //   throw invalid("MPEG packet layout changed within a track");
        // }
        // ```
        if frame.rate != self.rate
            || frame.channels != self.channels
            || matches!(kind, Some(value) if value != frame.kind())
        {
            // `Err(invalid(...))` returns the fixed layout-change error before any decode happens.
            return Err(invalid("MPEG packet layout changed within a track"));
        }
        // `Ok(())` reports that rate, width and layer family all matched so the caller may decode this frame.
        return Ok(());
    }

    /// What:
    ///     `frames` counts the sample frames in a container packet before container trims,
    ///     without advancing any decoder history.
    ///     `packet: &[u8]` borrows all bytes of the packet,
    ///     and a local mutable cursor walks its frames.
    ///     `self.kind` seeds the family comparison and each frame's kind is checked against the previous one.
    /// Why:
    ///     The container clock needs the packet's decoded length before choosing trims or advancing playback,
    ///     and this count must not allocate or mutate a decoder.
    ///
    /// # Errors
    ///
    /// Returns incomplete packets and layout changes as invalid input.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// frames(packet: Uint8Array): bigint {
    ///   let count = 0n;
    ///   let kind = this.kind;
    ///   while (true) {
    ///     const frame = Frame.take({ bytes: packet });
    ///     this.check(frame, kind);
    ///     kind = frame.kind();
    ///     count += frame.samples;
    ///     if (packet.length === 0) return count;
    ///   }
    /// }
    /// ```
    pub fn frames(
        &self,
        mut packet: &[u8],
    ) -> io::Result<u64> {
        // What:
        //     `count: u64 = 0` starts the per-channel sample total for this packet.
        // Why:
        //     Each frame's count is added here before trimming, and the total is the public return value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let count = 0n;
        // ```
        let mut count = 0_u64;
        // What:
        //     `kind` starts as the track's remembered family so the first frame is checked against it when known.
        // Why:
        //     A packet decoded before the first frame has no family, while later packets must match the track.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let kind = this.kind;
        // ```
        let mut kind = self.kind;
        // What:
        //     This loop takes one frame per iteration from the local packet cursor until no bytes remain.
        // Why:
        //     A single container packet can carry several self-contained MPEG frames,
        //     and their sample counts and layout checks must all be accounted for.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (true) {
        // ```
        loop {
            // What:
            //     `Frame::take(&mut packet)?` parses and splits the next complete frame,
            //     borrowing the local packet cursor for mutation and returning early on a malformed or short frame.
            // Why:
            //     Each iteration consumes exactly one frame and validates its header before its count is trusted.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const frame = Frame.take({ bytes: packet });
            // ```
            let frame = Frame::take(&mut packet)?;
            // What:
            //     `self.check(&frame, kind)?` verifies this frame against the declared layout and the previous frame's family.
            // Why:
            //     A layout change between frames of one packet is just as invalid as a change between packets.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.check(frame, kind);
            // ```
            self.check(&frame, kind)?;
            // What:
            //     `kind = Some(frame.kind())` wraps the current frame's family in `Some` and stores it for the next iteration.
            // Why:
            //     All frames in one packet must share a layer family.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // kind = frame.kind();
            // ```
            kind = Some(frame.kind());
            // What:
            //     `count.checked_add(frame.samples)` adds the frame's samples and returns `None` on `u64` overflow.
            //     `let Some(next) = ... else` returns the overflow error instead of wrapping the count.
            // Why:
            //     A wrapped count would report the wrong packet length to the container clock.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // count = count + frame.samples;
            // ```
            let Some(next) = count.checked_add(frame.samples) else {
                // `Err(invalid(...))` returns the fixed overflow error for this packet count.
                return Err(invalid("MPEG sample count overflow"));
            };
            // `count = next` stores the checked running sum for the next iteration or the return.
            count = next;
            // What:
            //     `packet.is_empty()` tests whether the local cursor has consumed every byte.
            // Why:
            //     Only an empty remainder means this packet's frame count is complete.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (packet.length === 0) return count;
            // ```
            if packet.is_empty() {
                // `Ok(count)` returns the accumulated per-channel frames once the packet cursor is empty.
                return Ok(count);
            }
        }
    }

    /// What:
    ///     `one` decodes one already split frame,
    ///     validates layout,
    ///     records the layer family and restart geometry on first use,
    ///     allocates the matching history decoder lazily,
    ///     and converts decoder errors to invalid data.
    ///     A Layer III frame lacking reservoir history still deposits its bytes for subsequent frames,
    ///     including during a seek.
    /// Why:
    ///     The container packet decoder handles several frames per call,
    ///     so this helper centralises the per-frame validation,
    ///     lazy decoder selection and error conversion.
    ///     `frame: &Frame<'_>` borrows the split frame for the duration of one decode.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// one(frame: Frame): Float32Array {
    ///   this.check(frame, this.kind);
    ///   this.kind = frame.kind();
    ///   if (this.restart.synthesis === 0n) this.restart = Restart.fromFrame(frame);
    ///   const history = (this.history ??= makeDecoder(frame.coding));
    ///   return decodeWith(history, frame);
    /// }
    /// ```
    fn one(
        &mut self,
        frame: &Frame<'_>,
    ) -> io::Result<Vec<f32>> {
        // What:
        //     `self.check(frame, self.kind)?` checks a borrowed frame against this decoder's stored layout and family.
        // Why:
        //     Every frame, including later frames of a multi-frame packet,
        //     must match the track before decoder state is touched.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.check(frame, this.kind);
        // ```
        self.check(frame, self.kind)?;
        // What:
        //     `self.kind = Some(frame.kind())` records this frame's family for subsequent checks.
        // Why:
        //     The first frame fixes the family; later frames compare against it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.kind = frame.kind();
        // ```
        self.kind = Some(frame.kind());
        // What:
        //     `if self.restart.synthesis == 0` tests whether restart geometry is still unset.
        //     `Restart::from_frame(frame)` fills it from the frame's MPEG version, layer and channel mode.
        // Why:
        //     Geometry is stable for a track,
        //     so the first frame establishes it and later frames keep their reservoir across consumes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.restart.synthesis === 0n) this.restart = Restart.fromFrame(frame);
        // ```
        if self.restart.synthesis == 0 {
            self.restart = restart::Restart::from_frame(frame);
        }
        // What:
        //     `match &mut self.history` borrows the optional decoder mutably.
        //     `Some(history)` reuses the existing decoder,
        //     while `slot @ None` constructs the matching `History` variant with `Box::default()`
        //     and inserts it into the slot.
        //     `Box::default()` allocates a default decoder on the heap; `slot.insert(fresh)` places it and returns a reference.
        // Why:
        //     The layer is only known at first use,
        //     so the decoder is allocated lazily and then reused across all frames and seeks after reset recreation.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let history = this.history;
        // if (!history) this.history = history = makeDecoder(frame.coding);
        // ```
        let history = match &mut self.history {
            // `Some(history)` borrows the existing layer decoder for this frame.
            Some(history) => history,
            // `slot @ None` captures the absent slot and inserts the freshly chosen decoder.
            slot @ None => {
                // `fresh` is the selected layer decoder allocated on the heap.
                let fresh = match frame.coding {
                    // A Layer III header selects the reservoir-aware decoder.
                    Coding::Layer3(_) => History::Layer3(Box::default()),
                    // A Layer I or II header selects the shared subband decoder.
                    Coding::Subband(_) => History::Subband(Box::default()),
                };
                // `slot.insert(fresh)` stores the decoder in the optional slot and yields its mutable reference.
                slot.insert(fresh)
            }
        };
        // What:
        //     `match (history, &frame.coding)` pairs the mutable decoder with the borrowed header.
        //     In the Layer III arm,
        //     `frames::main_start(header)` and `frames::side_start(header)` split header,
        //     side information and main data,
        //     and `&frame.data[side_start..main]` borrows side information while `&frame.data[start..]` borrows main data.
        //     The subband arm passes the borrowed frame bytes to `try_decode_frame`.
        //     The wildcard arm returns an incompatible-history error.
        // Why:
        //     Each decoder consumes its own header fields and byte slices,
        //     and an impossible mismatch between stored history and frame family is reported rather than guessed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let decoded;
        // if (history.kind === "Layer3" && frame.coding.kind === "Layer3") {
        //   const start = mainStart(frame.coding.header);
        //   const side = frame.data.subarray(sideStart(frame.coding.header), start);
        //   decoded = this.restart.reservoir.decode(history.decoder, frame.coding.header, side, frame.data.subarray(start));
        // } else if (history.kind === "Subband" && frame.coding.kind === "Subband") {
        //   decoded = history.decoder.tryDecodeFrame(frame.coding.header, frame.data);
        // } else throw invalid("incompatible MPEG packet history");
        // ```
        let decoded = match (history, &frame.coding) {
            // `History::Layer3(decoder), Coding::Layer3(header)` decodes one Layer III frame with reservoir support.
            (History::Layer3(decoder), Coding::Layer3(header)) => {
                // `start` is the byte offset where main data begins after header, CRC and side information.
                let start = frames::main_start(header);
                // `side` borrows the side-information bytes between the header/CRC and main data.
                let side = &frame.data[frames::side_start(header)..start];
                // `self.restart.reservoir.decode(...)` returns the decoded Layer III samples or a crate error.
                self.restart
                    .reservoir
                    .decode(decoder, header, side, &frame.data[start..])
            }
            // `History::Subband(decoder), Coding::Subband(header)` decodes one Layer I or II frame.
            (History::Subband(decoder), Coding::Subband(header)) => {
                // `decoder.try_decode_frame(header, frame.data)` decodes the complete frame or returns a crate error.
                decoder.try_decode_frame(header, frame.data)
            }
            // Any other pairing can only be an internal inconsistency, so it becomes invalid data.
            _ => return Err(invalid("incompatible MPEG packet history")),
        };
        // What:
        //     `decoded.map_err(decoder_error)` converts an `Ok` sample vector unchanged
        //     and turns an `Err` crate error into the invalid-data `io::Error` through the named function.
        // Why:
        //     Both decoder variants return `rusty_mp3::Result<Vec<f32>>`,
        //     and callers expect the shared `io::Result` with invalid-data category.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return decoded.ok ? decoded.value : throw decoderError(decoded.error);
        // ```
        return decoded.map_err(decoder_error);
    }

    /// What:
    ///     `decode` decodes every self-contained frame in one container packet,
    ///     concatenating their interleaved samples,
    ///     then drops `trim_start` frames from the front and `trim_end` frames from the back per channel.
    ///     A fully trimmed packet still contributes synthesis and reservoir history.
    ///     `packet: &[u8]` borrows the packet bytes;
    ///     a local cursor walks all frames.
    /// Why:
    ///     Containers can pack several frames or trim any part of one packet,
    ///     and trimming after all frames are decoded keeps decoder state correct for the next packet.
    ///     The returned `Vec<f32>` owns the interleaved samples the player will mix or measure.
    ///
    /// # Errors
    ///
    /// Returns invalid headers,
    /// layout changes and decoder failures.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// decode(packet: Uint8Array, trimStart: bigint, trimEnd: bigint): Float32Array {
    ///   let output = new Float32Array();
    ///   while (packet.length > 0) {
    ///     const frame = Frame.take({ bytes: packet });
    ///     output.push(...this.one(frame));
    ///   }
    ///   // trim whole frames from both ends using the channel width
    /// }
    /// ```
    pub fn decode(
        &mut self,
        mut packet: &[u8],
        trim_start: u64,
        trim_end: u64,
    ) -> io::Result<Vec<f32>> {
        // What:
        //     `Frame::take(&mut packet)?` splits the first frame and propagates a header or truncation error.
        //     `let first` owns that header description while borrowing packet bytes.
        // Why:
        //     A packet has at least one frame; taking it first lets `output` be initialised from its decode.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const first = Frame.take({ bytes: packet });
        // ```
        let first = Frame::take(&mut packet)?;
        // What:
        //     `self.one(&first)?` decodes the first frame and returns its owned sample vector as `output`.
        // Why:
        //     Starting from the first frame's result avoids a separate empty allocation for the common one-frame packet.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let output = this.one(first);
        // ```
        let mut output = self.one(&first)?;
        // What:
        //     This loop processes the remaining frames of a multi-frame packet until the local cursor is empty.
        // Why:
        //     A container packet may hold several self-contained MPEG frames whose samples must be concatenated in order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (packet.length > 0) {
        // ```
        while !packet.is_empty() {
            // What:
            //     `Frame::take(&mut packet)?` splits the next frame and returns an error early on a malformed or short one.
            // Why:
            //     Every frame in the packet must be valid and decoded before trims are applied.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const next = Frame.take({ bytes: packet });
            // ```
            let next = Frame::take(&mut packet)?;
            // What:
            //     `output.extend(self.one(&next)?)` decodes the next frame and appends all its interleaved samples.
            // Why:
            //     `output` becomes the complete concatenated PCM before container trims cut either end.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // output.extend(this.one(next));
            // ```
            output.extend(self.one(&next)?);
        }
        // What:
        //     `width` is the channel count as `usize` for multiplying frame offsets by interleaved sample count.
        // Why:
        //     Trims count frames per channel, so every range in the flat sample vector uses this width.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const width = this.channels;
        // ```
        let width = usize::from(self.channels);
        // What:
        //     `count` is the total decoded frame count per channel from dividing the flat sample length by width.
        // Why:
        //     Both trim operations work in whole frames before converting back to sample offsets.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const count = output.length / width;
        // ```
        let count = output.len() / width;
        // What:
        //     `after` is the kept frame count after dropping up to `trim_end` frames from the back,
        //     computed with `saturating_sub` of the narrowed trim count.
        //     `usize::try_from(trim_end).unwrap_or(usize::MAX)` widens and caps the trim so a huge value drops everything.
        // Why:
        //     End trimming cannot remove more frames than the packet decoded.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const after = Math.max(0, count - Number(trimEnd));
        // ```
        let after = count.saturating_sub(usize::try_from(trim_end).unwrap_or(usize::MAX));
        // What:
        //     `before` is the front trim capped at the frames remaining after the end trim.
        //     The same `try_from` fallback prevents a huge `u64` from wrapping when converted to an index.
        // Why:
        //     Front and back trims together cannot remove more than the packet holds.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const before = Math.min(after, Number(trimStart));
        // ```
        let before = after.min(usize::try_from(trim_start).unwrap_or(usize::MAX));
        // What:
        //     `output.truncate(after * width)` keeps only the frames before the end trim.
        // Why:
        //     Removing the tail first leaves a contiguous range whose front can then be drained in one operation.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // output.length = after * width;
        // ```
        output.truncate(after * width);
        // What:
        //     When `before` is nonzero, `output.drain(..before * width)` removes the leading interleaved samples.
        // Why:
        //     The container's front trim starts at a frame boundary and must stay channel-aligned.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (before !== 0) output.splice(0, before * width);
        // ```
        if before != 0 {
            output.drain(..before * width);
        }
        // `Ok(output)` returns the trimmed interleaved samples only after all frames in the packet advanced decoder history.
        return Ok(output);
    }

    /// What:
    ///     `reset` drops the active decoder history and clears the cached bit reservoir after the container repositions its cursor.
    ///     It keeps `kind` and `restart` geometry because the track's layer and frame shape do not change on a seek.
    /// Why:
    ///     A seek must start a clean transform and reservoir while still knowing how many synthesis frames and how much main data the track needs to prime.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// reset(): void {
    ///   this.history = undefined;
    ///   this.restart.reservoir = Reservoir.default();
    /// }
    /// ```
    pub fn reset(&mut self) {
        // What:
        //     `self.history = None` drops the optional decoder and its transform state.
        // Why:
        //     A repositioned packet must not reuse overlap or synthesis samples from the old position.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.history = undefined;
        // ```
        self.history = None;
        // What:
        //     `self.restart.reservoir = super::seek::Reservoir::default()` replaces the cached main-data bytes with an empty default reservoir.
        //     `super::seek::Reservoir` is the sibling module's public-within-mp3 type.
        // Why:
        //     The new anchor's main data must come from priming packets, not from bytes before the seek target.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.restart.reservoir = Reservoir.default();
        // ```
        self.restart.reservoir = super::seek::Reservoir::default();
    }
}
