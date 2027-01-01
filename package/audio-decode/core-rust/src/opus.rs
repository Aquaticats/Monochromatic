//! What:
//!     Decode the player's mono and stereo Opus packets to interleaved,
//!     full precision samples.
//!     RFC 7845 section 4 counts time in 48 kHz frames even for narrowband packets.
//!     The container owns pre-skip and end trimming,
//!     and the decoder must see those samples to build its prediction history
//!     before the first audible frame.
//! Why:
//!     Both players use one floating-point Opus decoder with the same output gain,
//!     channel layout and reset policy,
//!     in process and without an installed library.
//!     The underlying Rust implementation is credited in `NOTICE.md`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class Decoder {
//!   static new(channels: Channels): Decoder;
//!   decodeBorrowed(packet: Uint8Array): Float32Array;
//!   reset(): void;
//! }
//! ```

/// What:
///     `opus1::Channels` is the two-value output layout enum from the `opus1` crate:
///     `Mono` has one channel and `Stereo` has two.
///     The sibling `opus1::SampleRate` is the fixed output clock,
///     and `opus1::OpusDecoder` performs the synthesis.
/// Why:
///     Re-exporting `Channels` lets callers and containers choose the layout
///     without importing the vendor crate directly,
///     while `OpusDecoder` and `SampleRate` stay internal to this file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // The package `opus1` is Rust-only here; the closest TS shape is a two-value
/// // output layout and a decoder object created at 48 kHz.
/// export { Channels };
/// ```
pub use opus1::Channels;
/// What:
///     `OpusDecoder` is the owned synthesis engine that turns one Opus packet
///     into floating-point audio and keeps prediction state across packets.
///     `SampleRate::Hz48000` is the fixed 48 kHz output clock from RFC 7845 section 4;
///     the enum's other sample rates are not used because Opus always decodes at 48 kHz.
/// Why:
///     This file maps container headers and output gain onto the decoder,
///     and packet durations,
///     pre-skip and gain are all defined at 48 kHz.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No TypeScript module: the decoder comes from the Rust `opus1` crate,
/// // so a TS port would keep its decoder class and sample rate local.
/// ```
use opus1::{
    OpusDecoder,
    SampleRate,
};

/// What:
///     `Error` is the result failure type of packet and decoder operations.
///     `EmptyPacket` and `MalformedPacket` report file faults,
///     and `Codec(opus1::Error)` wraps an error from the synthesis engine.
///     Its sibling type `io::Error` belongs to container reads outside this file.
/// Why:
///     Callers distinguish a malformed file from a device read failure and from
///     an internal codec failure that needs the vendor error as its source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class OpusError extends Error {
///   kind: 'EmptyPacket' | 'MalformedPacket' | 'Codec';
///   codecError?: Error;
/// }
/// ```
#[derive(Debug)]
pub enum Error {
    /// What:
    ///     The file contained a zero-byte packet.
    ///     It has no table of contents.
    /// Why:
    ///     An empty packet is a framing error rather than a request for loss concealment,
    ///     and it must not reach the decoder as a normal silent frame.
    EmptyPacket,
    /// What:
    ///     The identification header or the frame packing is invalid.
    /// Why:
    ///     Header parsing and the codec's invalid-packet check fail before any samples are produced.
    MalformedPacket,
    /// What:
    ///     Failure returned by the Rust synthesis engine.
    /// Why:
    ///     Keeping the vendor error lets `source()` expose its message and category.
    Codec(
        /// The owned `opus1` engine error carrying its message and category.
        opus1::Error,
    ),
}

/// What:
///     The `impl Display` block writes the user-facing message for each `Error` variant.
/// Why:
///     `io::Error::new` and error reports need a readable description of the failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Override Error's message string for every variant.
/// ```
impl std::fmt::Display for Error {
    /// What:
    ///     Write this error's message into the formatter.
    ///     `self` is the error value,
    ///     and `output` is the borrowed formatter.
    /// Why:
    ///     Rust's error formatting calls `Display` when converting this error into a container `io::Error`.
    ///
    /// In TypeScript,
    /// `toString(): string = ...`.
    fn fmt(
        &self,
        output: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        // What:
        //     `match self` branches on the error variant.
        //     `output.write_str(...)` writes one fixed string, and
        //     `std::fmt::Display::fmt(error, output)` delegates to the wrapped vendor error.
        // Why:
        //     File-level faults have fixed messages, while a codec error keeps its own.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (this.kind) {
        //   case 'EmptyPacket': return "empty Opus packet";
        //   case 'MalformedPacket': return "invalid Opus header or packet";
        //   case 'Codec': return this.codecError.message;
        // }
        // ```
        return match self {
            // A zero-byte packet has one fixed explanation.
            Self::EmptyPacket => output.write_str("empty Opus packet"),
            // A bad header or frame also has one fixed explanation.
            Self::MalformedPacket => output.write_str("invalid Opus header or packet"),
            // A codec failure reports the wrapped engine's message.
            Self::Codec(error) => std::fmt::Display::fmt(error, output),
        };
    }
}

/// What:
///     The `impl std::error::Error` block exposes an optional underlying cause.
/// Why:
///     Callers that print an error chain can show the engine's own message as the source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `cause` on a thrown Error.
/// ```
impl std::error::Error for Error {
    /// What:
    ///     Return the wrapped codec error as the cause when present,
    ///     or `None` for the two file-level errors.
    ///     `Option<&(dyn std::error::Error + 'static)>` is an optional borrowed
    ///     trait object that can be printed as an error.
    /// Why:
    ///     `Codec` owns the only error with an underlying cause.
    ///
    /// In TypeScript,
    /// `get cause(): Error | undefined`.
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        // What:
        //     `Some(error)` borrows the wrapped codec error as the present cause;
        //     `None` reports no cause for the two fixed file errors.
        // Why:
        //     Only the engine error can carry a lower-level cause.
        return match self {
            // Borrow the wrapped engine error as the source.
            Self::Codec(error) => Some(error),
            // The fixed file faults have no underlying error value.
            Self::EmptyPacket | Self::MalformedPacket => None,
        };
    }
}

/// What:
///     Output frames per second,
///     also the clock used to express the stream's initial delay.
///     `u32` matches the sample rate field width and the Opus clock;
///     its siblings `u64`,
///     `i32` and `usize` are wider,
///     signed or platform-sized.
/// Why:
///     Both players and the Ogg/Matroska header clocks count frames at 48 kHz.
pub const RATE: u32 = SampleRate::Hz48000.hz();

// The duration of an Opus packet cannot exceed 120 ms (RFC 6716 section 3.2.5).
/// What:
///     `MAX_FRAMES` is the largest number of frames one Opus packet can decode,
///     5,760 at 48 kHz,
///     derived from the 120 ms limit in RFC 6716 section 3.2.5.
///     `usize` sizes the reusable sample buffer because vector lengths use it
///     (siblings `u32`,
///     `u64`,
///     `isize` are fixed-width or signed).
/// Why:
///     Every decode call receives a buffer large enough for any legal packet,
///     so callers never need to resize before decoding.
const MAX_FRAMES: usize = RATE as usize * 120 / 1_000;

/// What:
///     `Header<'a>` names which identification record supplies the output gain.
///     `OpusHead(&'a [u8])` borrows an Ogg or Matroska little-endian OpusHead packet;
///     `PrefixedDOps(&'a [u8])` borrows an MP4 `dOps` payload with an OpusHead signature
///     prefixed and big-endian gain bytes.
///     `'a` is a lifetime:
///     it says the byte slice borrows input that must outlive the value.
///     Its sibling `Vec<u8>` would own a copy,
///     which the header check does not need.
/// Why:
///     MP4 stores multi-byte fields in network order while Ogg and Matroska use little-endian fields,
///     so one header type must remember which byte order to read.
///
/// In TypeScript,
/// `type Header = { opusHead: Uint8Array } | { prefixedDOps: Uint8Array }`.
#[derive(Clone, Copy)]
pub enum Header<'a> {
    /// What:
    ///     Ogg or Matroska OpusHead bytes with little-endian fields.
    /// Why:
    ///     Both containers store the same RFC 7845 section 5.1 packet byte for byte.
    OpusHead(
        /// Borrowed complete OpusHead packet bytes in little-endian container order.
        &'a [u8],
    ),
    /// What:
    ///     MP4 dOps with its version zero and big-endian fields,
    ///     prefixed with OpusHead.
    /// Why:
    ///     The MP4 reader prepends the signature so the shared parser can read the fields,
    ///     and only the gain word needs byte swapping.
    PrefixedDOps(
        /// Borrowed prefixed dOps bytes with big-endian gain fields.
        &'a [u8],
    ),
}

/// What:
///     The `impl Header` block reads the stream gain from either header form.
/// Why:
///     `Decoder::for_track` accepts an optional header and applies its volume once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods on the Header union.
/// ```
impl Header<'_> {
    /// What:
    ///     Read the required stream volume before playback or peak measurement.
    ///     The return value is the linear sample multiplier as `f32`.
    /// Why:
    ///     The output gain in RFC 7845 section 5.1 is signed,
    ///     with eight fractional bits,
    ///     and the file must apply the same scale to every decoded sample.
    ///
    /// In TypeScript,
    /// `linear = 10 ** (gain / (20 * 256))`.
    ///
    /// # Errors
    /// Returns `MalformedPacket` when the header bytes do not parse as OpusHead.
    fn multiplier(self) -> Result<f32, Error> {
        // What:
        //     `match self` extracts the borrowed header bytes from either variant,
        //     binding `data` to `&[u8]`.
        // Why:
        //     Both header forms are parsed the same way before any byte-order fix.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const bytes = this.opusHead ?? this.prefixedDOps;
        // ```
        let bytes = match self {
            // Either variant carries the borrowed header bytes.
            Self::OpusHead(data) | Self::PrefixedDOps(data) => data,
        };
        // What:
        //     `oxideav_opus::OpusHead::parse(bytes)` parses the header fields from the
        //     borrowed bytes, returning `Ok(parsed)` or an error.
        //     `let Ok(mut parsed) = ... else` extracts the mutable parsed header or
        //     returns `MalformedPacket`; `mut` allows the gain field to be swapped below.
        // Why:
        //     The parser validates the signature and required fields and computes
        //     the signed gain field; a malformed header cannot supply a valid silence check.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const parsed = parseOpusHead(bytes);
        // if (parsed === undefined) throw new OpusError('MalformedPacket');
        // ```
        let Ok(mut parsed) = oxideav_opus::OpusHead::parse(bytes) else {
            return Err(Error::MalformedPacket);
        };
        // What:
        //     `if let Self::PrefixedDOps(_) = self` runs its body only for the MP4
        //     variant, where the gain field is big-endian.
        //     `swap_bytes()` reverses the two bytes of the signed `i16` in place.
        // Why:
        //     The shared parser reads little-endian gain bytes; swapping corrects the
        //     MP4 network-order word without changing the other fields.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.kind === 'prefixedDOps') parsed.gain = swapBytes(parsed.gain);
        // ```
        if let Self::PrefixedDOps(_) = self {
            // Reverse the two signed gain bytes back to the intended value.
            parsed.output_gain_q7_8 = parsed.output_gain_q7_8.swap_bytes();
        }
        // `Ok(...)` wraps the linear gain multiplier as this function's success value.
        return Ok(output_gain_multiplier(parsed.output_gain_q7_8));
    }
}

/// What:
///     Turn the signed Q7.8 output gain into the linear sample multiplier.
///     `gain` is a signed 16-bit integer in units of 1/256 decibels.
///     `f32` is the 32-bit floating-point multiplier used on decoded samples;
///     its sibling `f64` holds the intermediate power before the narrowing cast.
/// Why:
///     The stream header path and the already-parsed container path must apply
///     the same RFC 7845 section 5.1 power of ten to every sample.
///
/// In TypeScript,
/// `const scale = 10 ** (gain / (20 * 256));`.
fn output_gain_multiplier(gain: i16) -> f32 {
    // What:
    //     `10.0_f64.powf(...)` raises ten to the gain in decibels divided by
    //     `20 * 256`, because one Q7.8 step is 1/256 dB and amplitude uses twenty
    //     times the base-ten logarithm of the ratio.
    //     `f64::from(gain)` widens the signed sample-free gain for the floating computation.
    //     `as f32` narrows the result to the sample multiplier width.
    // Why:
    //     RFC 7845 section 5.1 defines the output gain as a base-ten ratio,
    //     and the playable sample buffer stores 32-bit floats.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Math.fround(10 ** (gain / (20 * 256)));
    // ```
    return 10.0_f64.powf(f64::from(gain) / (20.0 * 256.0)) as f32;
}

/// What:
///     Map a codec failure to the public error type.
///     `error` is an `opus1::Error`,
///     and the return value is this file's `Error`.
/// Why:
///     Callers distinguish a malformed packet from a failure inside the synthesis engine,
///     and `opus1` exposes its own `ErrorKind` rather than this file's enum.
///
/// In TypeScript,
/// `function packetError(error: OpusError): Error { ... }`.
fn packet_error(error: opus1::Error) -> Error {
    // What:
    //     `error.kind() == opus1::ErrorKind::InvalidPacket` compares the vendor
    //     error category with the one libopus uses for corrupted compressed data.
    // Why:
    //     A packet that fails frame validation is a malformed file;
    //     other engine failures keep the vendor error as a codec failure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (error.kind === 'InvalidPacket') return new Error('MalformedPacket');
    // return new Error('Codec', error);
    // ```
    if error.kind() == opus1::ErrorKind::InvalidPacket {
        // Return the fixed malformed-packet variant.
        return Error::MalformedPacket;
    }
    // Wrap the engine error as the codec-failure variant.
    return Error::Codec(error);
}

/// What:
///     `Decoder` is one Opus decoder per stream with a fixed output channel layout.
///     `stream` is the owned synthesis engine,
///     `channels` caches the layout width,
///     `samples` is the reusable output buffer,
///     and `multiplier` is the linear gain.
///     `Box<[f32]>` is an owned fixed-length heap slice;
///     its siblings `Vec<f32>` and `&[f32]` grow or borrow,
///     while this buffer keeps its exact maximum length.
/// Why:
///     An encoder can send a mono packet inside a stereo stream.
///     Changing the number of output channels would shift the player's trim and seek positions.
///
/// In TypeScript,
/// `class Decoder { #stream: OpusDecoder }`.
pub struct Decoder {
    /// What:
    ///     `stream: OpusDecoder` is the owned `opus1` synthesis engine for one stream.
    /// Why:
    ///     It keeps the adaptive codebook and CELT prediction history between packets.
    stream: OpusDecoder,
    /// What:
    ///     `channels: usize` is the fixed output channel count,
    ///     one or two,
    ///     cached for sample-index arithmetic.
    ///     `usize` matches slice indexing and sample lengths (siblings `u32`,
    ///     `u64`,
    ///     `isize` are fixed-width or signed).
    /// Why:
    ///     Every returned sample slice and gain loop multiplies frames by this width.
    channels: usize,
    /// What:
    ///     `samples: Box<[f32]>` is the reusable decoded output buffer,
    ///     sized for the longest legal packet at this channel width.
    ///     `pub(crate)` lets the shared playback path borrow its valid prefix without copying.
    /// Why:
    ///     Decoding into one preallocated buffer avoids allocating a new sample vector
    ///     for every packet;
    ///     only callers that keep samples copy the prefix.
    pub(crate) samples: Box<[f32]>,
    /// What:
    ///     `multiplier: f32` is the linear output-gain scale applied after each decode.
    ///     `f32` matches the decoded sample type so multiplying does not widen each value;
    ///     its sibling `f64` holds only the intermediate gain calculation.
    /// Why:
    ///     The file's signed output gain belongs to the stream and must survive seeks.
    multiplier: f32,
}

/// What:
///     The `impl Decoder` block holds construction,
///     decoding,
///     gain and reset operations.
/// Why:
///     Both players obtain a decoder,
///     decode packets into borrowed or owned samples,
///     and reset history after seeks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods grouped on the Decoder class.
/// ```
impl Decoder {
    /// What:
    ///     Reuse a header the Ogg or Matroska reader already parsed.
    ///     `width` is the channel count byte,
    ///     one or two,
    ///     `gain` is the signed Q7.8 output gain,
    ///     and the return value is a configured decoder.
    /// Why:
    ///     Gain is part of the file and must survive a seek,
    ///     while Ogg and Matroska already split the header fields before building playback.
    ///
    /// In TypeScript,
    /// `const scale = 10 ** (gain / (20 * 256))`.
    ///
    /// # Errors
    /// Returns `MalformedPacket` for a channel width other than one or two,
    /// and propagates decoder construction errors.
    pub(crate) fn from_stream(
        width: u8,
        gain: i16,
    ) -> Result<Self, Error> {
        // What:
        //     `match width` maps the one-byte container channel count to the
        //     `Channels::Mono` or `Channels::Stereo` output layout;
        //     `_` returns `MalformedPacket` for any other count.
        // Why:
        //     The players decode only mono and stereo Opus streams,
        //     and the output layout must stay fixed from opening.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const channels = width === 1 ? Channels.Mono : width === 2 ? Channels.Stereo : undefined;
        // if (channels === undefined) throw new OpusError('MalformedPacket');
        // ```
        let channels = match width {
            // One channel maps to mono.
            1 => Channels::Mono,
            // Two channels map to stereo.
            2 => Channels::Stereo,
            // Any other channel count is unsupported by the players' output layout.
            _ => return Err(Error::MalformedPacket),
        };
        // Build a fresh decoder at that layout.
        let mut decoder = Self::new(channels)?;
        // What:
        //     `if gain != 0` checks whether the header asks for a non-unity volume.
        // Why:
        //     A zero gain needs no floating multiplication in the decode loop;
        //     a nonzero gain is converted once at construction.
        if gain != 0 {
            // Apply the shared RFC 7845 section 5.1 gain scale.
            decoder.multiplier = output_gain_multiplier(gain);
        }
        // `Ok(decoder)` returns the configured stream decoder.
        return Ok(decoder);
    }

    /// What:
    ///     Fix the output layout when the track opens.
    ///     `channels` selects mono or stereo output,
    ///     and the return value is a fresh decoder with unity gain.
    /// Why:
    ///     A channel count in a later packet describes coding,
    ///     independent of the output device,
    ///     so the output layout is fixed once here.
    ///
    /// In TypeScript,
    /// `this.stream = new OpusDecoder(48000, channels)`.
    ///
    /// # Errors
    /// Returns a codec error if the synthesis engine rejects the layout.
    pub fn new(channels: Channels) -> Result<Self, Error> {
        // What:
        //     `OpusDecoder::new(SampleRate::Hz48000, channels)` builds the vendor
        //     decoder at the fixed 48 kHz clock; `.map_err(Error::Codec)?` wraps and
        //     returns a construction failure.
        // Why:
        //     RFC 7845 section 4 fixes the Opus output clock at 48 kHz for every stream.
        let stream = OpusDecoder::new(SampleRate::Hz48000, channels).map_err(Error::Codec)?;
        // The channel count as a number for slice arithmetic.
        let width = channels.count();
        // What:
        //     `vec![0.0; MAX_FRAMES * width]` allocates one zero-filled `Vec<f32>`
        //     for the longest legal packet at this width, and `.into_boxed_slice()`
        //     shrinks it to a fixed-length heap slice.
        // Why:
        //     The buffer is never resized after construction, so a boxed slice
        //     stores no spare capacity and lends its prefix cheaply.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const samples = new Float32Array(MAX_FRAMES * width);
        // ```
        return Ok(Self {
            stream,
            channels: width,
            samples: vec![0.0; MAX_FRAMES * width].into_boxed_slice(),
            multiplier: 1.0,
        });
    }

    /// What:
    ///     Use the file's output gain if the container carries a decoder header.
    ///     `channels` is the chosen output layout and `header` is the optional parsed header;
    ///     the return value is a configured decoder.
    /// Why:
    ///     Normalization must measure the same signal the listener will hear,
    ///     so peak measurement and playback share the same output gain.
    ///
    /// In TypeScript,
    /// `decoder.multiplier = header?.multiplier() ?? 1`.
    ///
    /// # Errors
    /// Propagates decoder construction errors and a malformed header error.
    pub fn for_track(
        channels: Channels,
        header: Option<Header<'_>>,
    ) -> Result<Self, Error> {
        // Build a unity-gain decoder for the requested layout.
        let mut decoder = Self::new(channels)?;
        // What:
        //     `if let Some(settings) = header` extracts the optional header,
        //     borrowing it for the call; `_` in its type is the anonymous lifetime.
        // Why:
        //     A container without extra decoder data keeps unity gain,
        //     while one with a header applies its signed volume.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (header !== undefined) decoder.multiplier = header.multiplier();
        // ```
        if let Some(settings) = header {
            // Read and apply the header's linear gain; `?` returns a malformed-header error.
            decoder.multiplier = settings.multiplier()?;
        }
        // Return the configured decoder.
        return Ok(decoder);
    }

    /// What:
    ///     Decode into reusable storage,
    ///     lending the valid prefix until the next call.
    ///     `packet` borrows one compressed Opus packet,
    ///     and the return value is a borrowed slice of interleaved samples.
    ///     `&mut self` lets this call write the decoder state and reusable buffer;
    ///     the returned `&[f32]` borrows that buffer read-only until the next call.
    /// Why:
    ///     Both players trim by borrowing this slice and copy only the audible frames.
    ///     An empty packet in a file is a framing error,
    ///     not a request for loss concealment.
    ///
    /// In TypeScript,
    /// `return this.samples.subarray(0, frames * channels)`.
    ///
    /// # Errors
    /// Returns `EmptyPacket` for a zero-byte packet and `MalformedPacket` or `Codec`
    /// when the engine rejects the packet.
    pub fn decode_borrowed(
        &mut self,
        packet: &[u8],
    ) -> Result<&[f32], Error> {
        // What:
        //     `packet.is_empty()` checks whether the compressed packet has no bytes.
        // Why:
        //     RFC 6716 packets always carry a table-of-contents byte,
        //     so an empty packet is an invalid file entry rather than a lost frame.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (packet.length === 0) throw new OpusError('EmptyPacket');
        // ```
        if packet.is_empty() {
            return Err(Error::EmptyPacket);
        }
        // What:
        //     `self.stream.decode(packet, MAX_FRAMES, &mut self.samples)` asks the
        //     engine to decode into the reusable buffer with a maximum of `MAX_FRAMES`
        //     frames; `&mut self.samples` lends the buffer for writing.
        //     `.map_err(packet_error)?` maps an engine error to this file's error and returns it early.
        //     The returned `frames` is the number of decoded frames per channel.
        // Why:
        //     The packet's decoded frame count can be smaller than the buffer's capacity,
        //     so the caller needs the valid prefix length.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let frames: number;
        // try { frames = this.stream.decode(packet, MAX_FRAMES, this.samples); }
        // catch (error) { throw packetError(error); }
        // ```
        let frames = self
            .stream
            .decode(packet, MAX_FRAMES, &mut self.samples)
            .map_err(packet_error)?;
        // What:
        //     `&mut self.samples[..frames * self.channels]` borrows the valid prefix of
        //     the sample buffer as a mutable interleaved slice; the open start `..` begins
        //     at index zero and stops before `frames * channels`.
        // Why:
        //     Only those samples belong to this packet; the rest of the buffer is stale.
        let audio = &mut self.samples[..frames * self.channels];
        // What:
        //     `if self.multiplier != 1.0` skips the scaling loop when gain is unity.
        //     `for sample in audio.iter_mut()` borrows each sample mutably, and
        //     `*sample *= self.multiplier` writes the multiplied value back through the borrow.
        // Why:
        //     RFC 7845 section 5.1 gain scales every output sample exactly once after decode;
        //     skipping unity avoids a pass over the buffer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.multiplier !== 1) {
        //   for (let i = 0; i < audio.length; i++) audio[i] *= this.multiplier;
        // }
        // ```
        if self.multiplier != 1.0 {
            // Scale each sample in the valid prefix by the stream's output gain.
            for sample in audio.iter_mut() {
                *sample *= self.multiplier;
            }
        }
        // `Ok(audio)` lends the scaled valid prefix as the success value.
        return Ok(audio);
    }

    /// What:
    ///     Return samples independent of this decoder's next packet.
    ///     `packet` borrows one compressed Opus packet,
    ///     and the return value is an owned `Vec<f32>` copy.
    /// Why:
    ///     Consumers that keep complete packets,
    ///     such as the Matroska packet path,
    ///     need an owned buffer because the next decode overwrites the shared storage.
    ///
    /// In TypeScript,
    /// `return this.decodeBorrowed(packet).slice()`.
    ///
    /// # Errors
    /// Propagates the same packet errors as `decode_borrowed`.
    pub fn decode(
        &mut self,
        packet: &[u8],
    ) -> Result<Vec<f32>, Error> {
        // What:
        //     `self.decode_borrowed(packet)?` borrows the valid prefix or returns
        //     the error early; `.to_vec()` copies that slice into an owned vector.
        // Why:
        //     The copy outlives the next packet and does not block the next decode.
        return Ok(self.decode_borrowed(packet)?.to_vec());
    }

    /// What:
    ///     Discard predictions from the old position after a seek.
    /// Why:
    ///     The reader will supply the packets leading into the requested position,
    ///     so stale prediction state from the old position must not leak into them.
    ///
    /// In TypeScript,
    /// `this.stream.reset()`.
    pub fn reset(&mut self) {
        // Ask the underlying engine to clear its codec prediction and overlap state.
        self.stream.reset_state();
    }
}

/// What:
///     Check a complete stereo output buffer with a known silent packet.
///     The return value is true when the fresh stereo decoder produces exactly
///     one 20 ms frame of near-silence for the fixed packet.
/// Why:
///     The Android bridge can exercise the same code as playback on the device.
///     The table-of-contents byte selects RFC 6716 table 2 configuration 31,
///     mono and one frame,
///     and the CELT payload signals silence (section 4.3.1).
///
/// In TypeScript,
/// `return samples.length === stereoFrames * 2 && samples.every(x => Math.abs(x) <= filterFloor)`.
pub fn decodes_silence() -> bool {
    /// What:
    ///     `CELT_SILENCE` is the three-byte compressed packet used by the self-test:
    ///     one table-of-contents byte and two CELT payload bytes.
    ///     `&[u8]` is a borrowed static slice baked into the program.
    /// Why:
    ///     The Android bridge needs a known packet whose decoded silence the shared decoder can verify on the device.
    const CELT_SILENCE: &[u8] = &[0xf8, 0xff, 0xfe];
    /// What:
    ///     `CHANNELS` is the stereo output width,
    ///     two samples per frame.
    ///     `usize` matches sample and slice counts (siblings `u32`,
    ///     `u64`,
    ///     `isize` are fixed-width or signed).
    /// Why:
    ///     A mono stream decoded into stereo must produce two interleaved channels.
    const CHANNELS: usize = 2;
    /// What:
    ///     `FRAME_MILLIS` is the 20 ms duration of the test packet in milliseconds.
    ///     `usize` matches the other sample-count arithmetic in this function.
    /// Why:
    ///     The expected output length is the 48 kHz frame count for 20 ms times `CHANNELS`.
    const FRAME_MILLIS: usize = 20;
    /// What:
    ///     `FILTER_FLOOR` is the upper bound on output magnitude for a silent packet.
    ///     Opus1 and floating-point libopus add `1e-30` in the CELT de-emphasis filter to avoid subnormal values;
    ///     its 48 kHz coefficient from `modes.rs` and the 16-bit scale give this bound from a fresh decoder.
    ///     `f32` matches the decoded sample type and the filter's own precision;
    ///     its sibling `f64` is not the sample storage type.
    /// Why:
    ///     A silent packet does not decode to exact zeros because of that guard value,
    ///     so the self-test needs a measured upper bound instead of equality with zero.
    const FILTER_FLOOR: f32 = 1e-30 / ((1.0 - 0.850_006_1) * 32_768.0);
    // What:
    //     `expected` is the interleaved sample count for `FRAME_MILLIS` at `RATE`
    //     and `CHANNELS`: `RATE * FRAME_MILLIS * CHANNELS / 1_000`.
    //     `RATE as usize` narrows the constant for the sample-count arithmetic.
    // Why:
    //     The self-test checks the decoder returned exactly one 20 ms stereo frame.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const expected = Math.trunc(RATE * FRAME_MILLIS * CHANNELS / 1000);
    // ```
    let expected = RATE as usize * FRAME_MILLIS * CHANNELS / 1_000;
    // What:
    //     `let Ok(mut decoder) = Decoder::new(Channels::Stereo) else { return false; }`
    //     builds a fresh stereo decoder or returns false when the engine cannot construct one.
    //     `mut` allows `decode_borrowed` to take its mutable receiver below.
    // Why:
    //     The self-test reports a boolean to the bridge rather than returning an error.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const decoder = Decoder.new(Channels.Stereo);
    // if (decoder === undefined) return false;
    // ```
    let Ok(mut decoder) = Decoder::new(Channels::Stereo) else {
        return false;
    };
    // Decode the fixed silent packet into the decoder's borrowed output buffer,
    // returning false if the packet is rejected.
    let Ok(samples) = decoder.decode_borrowed(CELT_SILENCE) else {
        return false;
    };
    // The decoded buffer must contain exactly one 20 ms stereo frame.
    if samples.len() != expected {
        return false;
    }
    // What:
    //     `for &value in samples` borrows the sample slice and copies each `f32`
    //     out of the shared reference for the magnitude check.
    // Why:
    //     Every sample must stay within the de-emphasis guard's tiny bound for the
    //     decoder to count as producing silence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const value of samples) {
    //   if (Math.abs(value) > FILTER_FLOOR) return false;
    // }
    // ```
    for &value in samples {
        // Reject any sample whose magnitude exceeds the measured silence floor.
        if value.abs() > FILTER_FLOOR {
            return false;
        }
    }
    // `true` reports that the known silent packet decoded to the expected near-silent stereo frame.
    return true;
}

/// What:
///     The `tests` module in `opus_tests.rs` holds packet,
///     gain and reference-comparison tests.
/// Why:
///     Tests stay out of the shipped module while the package rule requires them beside their code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './opus_tests.ts';
/// ```
#[cfg(test)]
#[path = "opus_tests.rs"]
mod tests;
