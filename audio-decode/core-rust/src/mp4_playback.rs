//! What:
//!     The shared playback layer for progressive and fragmented MP4 audio.
//!     It builds the decoder described by the selected track and returns interleaved `f32` samples on demand.
//! Why:
//!     Both music players need one object that opens an MP4 file,
//!     reports its rate,
//!     channels and duration,
//!     returns the next audible block and seeks by seconds with enough decoder history.
//!     Decode pre-roll before exposing samples,
//!     including fully trimmed AAC blocks.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class Mp4Playback<R extends ReadSeek> {
//!   static probe(input: R, start: bigint, tailAvailable: boolean): Opened<R>;
//!   nextChunk(): Float32Array;
//!   seekSeconds(seconds: number): void;
//! }
//! ```

/// What:
///     `crate` names this package's own library.
///     `aac`,
///     `alac`,
///     `flac`,
///     `mp3` and `opus` are the package's audio decoders;
///     `mp4::{Codec, Description, Pcm, Reader}` are the container's codec tag,
///     track description,
///     PCM layout and packet reader;
///     and `playback::{Opened, Track}` are the shared probe result and track enum this layer plugs into.
/// Why:
///     The MP4 reader hands out compressed packets,
///     and this file turns each packet into output samples with the decoder its description names.
///     `Opened` and `Track` let the shared probe return a ready MP4 track beside the other formats.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { aac, alac, flac, mp3, opus } from './decoders.ts';
/// import { Codec, Description, Pcm, Reader } from './mp4.ts';
/// import { Opened, Track } from './playback.ts';
/// ```
use crate::{
    aac,
    alac,
    flac,
    mp3,
    mp4::{
        Codec,
        Description,
        Pcm,
        Reader,
    },
    opus,
    playback::{
        Opened,
        Track,
    },
};
/// What:
///     `Cow<'_, [f32]>` is Rust's copy-on-write float slice:
///     it holds either a borrowed `&[f32]` without copying
///     or an owned `Vec<f32>` that already allocated its samples.
///     Its siblings `&[f32]` cannot own decoded samples and `Vec<f32>` always owns them.
/// Why:
///     Some decoders return a view into their own buffer while others build a new sample list,
///     and `Cow` lets each return what it has without forcing a copy.
///     The `'_` lifetime borrows from the decoder until the next decode call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Samples = { kind: 'borrowed'; data: Float32Array } | { kind: 'owned'; data: Float32Array };
/// ```
use std::borrow::Cow;
/// What:
///     `std::io` supplies `io::Result` and `io::Error`,
///     `ErrorKind` names the broad failure category,
///     `Read` and `Seek` are the source traits,
///     and `SeekFrom` names an absolute byte position for rewinding a refused source.
/// Why:
///     Every probe,
///     read and decode returns an `io::Result`,
///     and a refused source is rewound to the position where the probe began.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Throw new Error with a kind property; seek a handle to { kind: 'start', offset }.
/// ```
use std::io::{
    self,
    ErrorKind,
    Read,
    Seek,
    SeekFrom,
};

/// What:
///     `Decoder` is the enum of the selected MP4 sample description's decoder.
///     An enum with data is a tagged union:
///     a value is exactly one of these variants.
///     Each variant holds one of the package's decoders:
///     `Opus`,
///     `Aac`,
///     `Alac`,
///     `MpegAudio`,
///     `Flac` (its stream info) and `Pcm` (its layout tag).
///     `Box<T>` in a variant is a unique heap pointer to the decoder,
///     so the enum stays one small value
///     while the decoder's state lives on the heap.
///     Its siblings `Rc<T>` and `Arc<T>` share ownership between holders,
///     which playback never needs.
/// Why:
///     The MP4 reader owns presentation trims and drops fully hidden packets only after they have advanced the decoder.
///     Playback dispatches each packet to whichever codec the file declared.
///     A TS analogue is a union of classes,
///     with a `switch` on the tag.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Decoder =
///   | { kind: 'Opus'; decoder: OpusDecoder }
///   | { kind: 'Aac'; decoder: AacDecoder }
///   | { kind: 'Alac'; decoder: AlacDecoder }
///   | { kind: 'MpegAudio'; decoder: PacketDecoder }
///   | { kind: 'Flac'; decoder: StreamInfo }
///   | { kind: 'Pcm'; decoder: Pcm };
/// ```
enum Decoder {
    /// What:
    ///     `Opus(Box<opus::Decoder>)` is the Opus decoder at its fixed 48 kHz output rate.
    /// Why:
    ///     Opus packets carry their own frame duration and channel layout is configured once,
    ///     so the boxed decoder keeps its prediction state between packets.
    Opus(
        /// The boxed Opus decoder that keeps prediction state between packets.
        Box<opus::Decoder>,
    ),
    /// What:
    ///     `Aac(Box<aac::Decoder>)` is the AAC-LC,
    ///     HE-AAC or HE-AAC v2 decoder built from AudioSpecificConfig.
    /// Why:
    ///     The AAC decoder keeps overlap,
    ///     spectral band replication and noise-phase state across packets,
    ///     and the boxed value owns that history for one track.
    Aac(
        /// The boxed AAC decoder that keeps overlap,
        /// spectral band and noise-phase history.
        Box<aac::Decoder>,
    ),
    /// What:
    ///     `Alac(Box<alac::Decoder>)` is the Apple Lossless decoder configured from its magic cookie.
    /// Why:
    ///     Each ALAC packet carries its own predictor history,
    ///     and the boxed decoder holds the configuration.
    Alac(
        /// The boxed ALAC decoder holding the magic cookie configuration.
        Box<alac::Decoder>,
    ),
    /// What:
    ///     `MpegAudio(Box<mp3::PacketDecoder>)` is the MPEG Layers I,
    ///     II and III packet decoder.
    /// Why:
    ///     MPEG audio uses a bit reservoir and synthesis history across packets,
    ///     so the boxed decoder keeps that state and reports its seek history.
    MpegAudio(
        /// The boxed MPEG packet decoder holding the bit reservoir and synthesis history.
        Box<mp3::PacketDecoder>,
    ),
    /// What:
    ///     `Flac(flac::StreamInfo)` is the parsed FLAC stream information that decodes one packet independently.
    /// Why:
    ///     FLAC frame headers carry their own predictors and checksums,
    ///     so stream info alone is enough to decode each packet without persistent state or an extra allocation.
    Flac(
        /// The parsed FLAC stream information used to decode each packet independently.
        flac::StreamInfo,
    ),
    /// What:
    ///     `Pcm(Pcm)` is the QuickTime PCM layout tag,
    ///     which decodes a block without state.
    /// Why:
    ///     PCM output is read from fixed-width integer or float samples and needs no history across packets.
    Pcm(
        /// The QuickTime PCM layout tag used to convert each raw block.
        Pcm,
    ),
}

/// What:
///     `opus_error` converts an `opus::Error` from the Opus decoder into an `io::Error` with kind `InvalidData`.
/// Why:
///     The playback interface returns `io::Error`,
///     and a malformed Opus packet is invalid container data just like a broken MP4 table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function opusError(error: OpusError): Error {
///   return Object.assign(new Error(String(error)), { kind: 'InvalidData' });
/// }
/// ```
fn opus_error(error: opus::Error) -> io::Error {
    // Wrap the decoder error with the InvalidData category so callers see one error type.
    return io::Error::new(ErrorKind::InvalidData, error);
}

/// What:
///     The `impl Decoder` block holds opening,
///     decoding and resetting the selected codec decoder.
/// Why:
///     Every decoder variant answers the same three questions,
///     and grouping them lets the playback layer call them without exposing each codec's own API.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods on Decoder
/// ```
impl Decoder {
    /// What:
    ///     `open` builds the decoder variant named by `info.codec` from the track description.
    ///     It validates that an ALAC decoder's own rate and channel count agree with the description.
    /// Why:
    ///     Opening the decoder while probing proves the configuration and layout agree before any packet is exposed.
    ///     An inconsistent ALAC output layout would otherwise mix channels or run at the wrong rate silently.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static open(info: Description): Decoder {
    ///   switch (info.codec.kind) { ... }
    /// }
    /// ```
    fn open(info: &Description) -> io::Result<Self> {
        // What:
        //     `return Ok(match info.codec { ... })` matches on the borrowed codec tag and wraps the chosen decoder in `Ok`.
        //     `&` borrows `info` for the duration of the call and copies no bytes.
        // Why:
        //     Building the decoder needs the codec tag and configuration,
        //     and every branch either returns a decoder or propagates a constructor error with `?`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return openDecoderFor(info.description);
        // ```
        return Ok(match info.codec {
            // A PCM layout tag already carries everything needed to decode raw samples.
            Codec::Pcm(layout) => Self::Pcm(layout),
            // FLAC stream info is copied out of the description and holds the sample rate and channel count.
            Codec::Flac(stream) => Self::Flac(stream),
            // MPEG audio builds a packet decoder from the declared rate and channel count.
            Codec::MpegAudio => {
                Self::MpegAudio(Box::new(mp3::PacketDecoder::new(info.rate, info.channels)?))
            }
            // Opus uses the channel count as `u8` and the signed output gain from `dOps`;
            // `map_err(opus_error)?` converts and propagates a decoder error.
            Codec::Opus => Self::Opus(Box::new(
                opus::Decoder::from_stream(info.channels as u8, info.gain_q8)
                    .map_err(opus_error)?,
            )),
            // AAC reads the AudioSpecificConfig bytes and builds the LC or HE decoder from them.
            Codec::Aac | Codec::HeAac => Self::Aac(Box::new(aac::Decoder::open(&info.config)?)),
            // ALAC opens from its cookie and must report the description's rate and channels.
            Codec::Alac => {
                // Build the ALAC decoder from the magic cookie.
                let decoder = alac::Decoder::open(&info.config)?;
                // An ALAC output layout that disagrees with the container description would play at the wrong speed or channel count.
                if decoder.rate() != info.rate || decoder.channels() != info.channels {
                    return Err(io::Error::new(
                        ErrorKind::InvalidData,
                        "inconsistent ALAC output layout",
                    ));
                }
                // Wrap the validated ALAC decoder in its boxed variant.
                Self::Alac(Box::new(decoder))
            }
        });
    }

    /// What:
    ///     `decode_packet` decodes one compressed packet and returns its interleaved output samples as a `Cow`.
    ///     `number` is the track's packet number,
    ///     used by AAC's history state,
    ///     and `bytes` is the packet payload.
    /// Why:
    ///     Different codecs return either borrowed or owned samples
    ///     and need the packet number only for AAC-LC and HE-AAC state restoration.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// decodePacket(number: number, bytes: Uint8Array): Samples {
    ///   switch (this.kind) { ... }
    /// }
    /// ```
    fn decode_packet(
        &mut self,
        number: u32,
        bytes: &[u8],
    ) -> io::Result<Cow<'_, [f32]>> {
        // What:
        //     `match self` borrows the enum mutably for the call, and each arm runs the codec's decode method.
        //     `.map(Cow::Owned)` wraps an owned `Vec<f32>` in the `Cow::Owned` variant;
        //     `.map(Cow::Borrowed)` wraps a borrowed slice in `Cow::Borrowed`.
        // Why:
        //     The playback layer treats both variants as a slice of interleaved samples without caring which codec produced them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (this.kind) { case 'Pcm': return { kind: 'owned', data: ... }; ... }
        // ```
        return match self {
            // PCM decodes a raw block into styled floats.
            Self::Pcm(layout) => layout.decode(bytes).map(Cow::Owned),
            // FLAC decodes one frame into owned floats using the stream info.
            Self::Flac(stream) => stream.decode_packet(bytes, 0, 0).map(Cow::Owned),
            // MPEG audio decodes one frame into owned floats.
            Self::MpegAudio(decoder) => decoder.decode(bytes, 0, 0).map(Cow::Owned),
            // Opus decodes a packet and borrows its own output buffer, converting errors with `opus_error`.
            Self::Opus(decoder) => decoder
                .decode_borrowed(bytes)
                .map(Cow::Borrowed)
                .map_err(opus_error),
            // AAC decodes with the packet number so per-stream history state can follow the packet sequence.
            Self::Aac(decoder) => decoder.decode_numbered(number, bytes, 0).map(Cow::Owned),
            // ALAC decodes one packet from its own predictor state into owned floats.
            Self::Alac(decoder) => decoder.decode(bytes).map(Cow::Owned),
        };
    }

    /// What:
    ///     `reset` clears the stateful part of the decoder after a seek.
    /// Why:
    ///     A seek can jump to a different packet,
    ///     and history from before the jump would be applied to sound at the new position.
    ///     Opus,
    ///     AAC and MPEG audio keep history;
    ///     ALAC,
    ///     PCM and FLAC state is self-contained in each packet.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// reset(): void {
    ///   switch (this.kind) { case 'Opus': ...; break; case 'Alac': case 'Pcm': case 'Flac': break; }
    /// }
    /// ```
    fn reset(&mut self) {
        // Match the decoder variant to reset only the codecs that keep cross-packet history.
        match self {
            // Clear Opus prediction history.
            Self::Opus(decoder) => decoder.reset(),
            // Clear AAC overlap, spectral band and noise-phase history.
            Self::Aac(decoder) => decoder.reset(),
            // Clear the MPEG bit reservoir and synthesis history.
            Self::MpegAudio(decoder) => decoder.reset(),
            // ALAC stores all predictor coefficients and history in the packet, so there is nothing to clear;
            // the empty `{}` arm is the `()` value and discards the borrowed decoder.
            Self::Alac(_) | Self::Pcm(_) | Self::Flac(_) => {}
        }
    }
}

/// What:
///     `Playback<R>` is one ready MP4 track that produces interleaved `f32` samples from an owned source `R`.
///     `R` is a generic type parameter for any `Read + Seek` source,
///     like the one `Reader<R>` owns.
/// Why:
///     The shared `Track::Mp4` variant holds this object,
///     which keeps the reader,
///     the decoder,
///     the first decoded chunk and the seek state together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Playback<R extends ReadSeek> {
///   private reader: Reader<R>;
///   private decoder: Decoder;
///   private firstChunk?: Float32Array;
///   private seekFrame: bigint;
///   private groupPcm: boolean;
///   private primeUntil: number;
/// }
/// ```
pub struct Playback<R> {
    /// What:
    ///     `reader: Reader<R>` owns the MP4 source and its packet and timing tables.
    /// Why:
    ///     Playback asks the reader for the description,
    ///     clock and next packet,
    ///     and the reader moves the source cursor as packets are read.
    reader: Reader<R>,
    /// What:
    ///     `decoder: Decoder` is the packet decoder the track description selected.
    /// Why:
    ///     Each packet read from the reader is fed here to turn compressed bytes into float samples.
    decoder: Decoder,
    /// What:
    ///     `first_chunk: Option<Vec<f32>>` holds the first decoded audible block while the probe checks it exists,
    ///     and is returned once by the first `next_chunk`.
    ///     A `Vec<f32>` is a growable heap list of 32-bit floats,
    ///     like `Float32Array` in TS;
    ///     its siblings `&[f32]` borrow samples and `[f32; N]` fixes the length.
    /// Why:
    ///     The probe must decode one block to prove the clock,
    ///     configuration and decoder agree,
    ///     but the caller needs that sound when playback begins rather than losing it.
    ///     `Option` is `Vec<f32> | undefined`,
    ///     so `None` after consumption says no first block is waiting.
    first_chunk: Option<Vec<f32>>,
    /// What:
    ///     `seek_frame: u64` is the output frame the listener asked for on the last seek,
    ///     or zero when no seek is pending.
    ///     The next packets before this frame are discarded after decoding so the audible start lands on the requested sample.
    /// Why:
    ///     A seek lands on a packet boundary;
    ///     this count records how far into that packet the listener wants to start,
    ///     so preceding audible frames are skipped.
    ///     `u64` matches output frame positions;
    ///     `u32` would truncate long files and `usize` varies by platform.
    seek_frame: u64,
    /// What:
    ///     `group_pcm: bool` says whether `next_chunk` should ask the reader to group consecutive PCM packets into one block.
    /// Why:
    ///     PCM frames are fixed-width and can be grouped for playback,
    ///     while compressed packets must stay one per decode call.
    ///     It stays false until the first decoded audible block,
    ///     then true so later PCM reads are grouped.
    group_pcm: bool,
    /// What:
    ///     `prime_until: u32` is the packet number below which packets only rebuild decoder history after a seek,
    ///     or zero when no priming is pending.
    ///     Hidden packets before this number restore MPEG main data or AAC overlap.
    /// Why:
    ///     An AAC or MPEG seek must decode preceding packets to reconstruct overlap or the bit reservoir,
    ///     but those packets' sound is discarded while their timing is still validated.
    ///     `u32` matches packet numbers;
    ///     `u64`,
    ///     `i32` and `usize` are wider,
    ///     signed,
    ///     or platform-sized.
    prime_until: u32,
}

/// What:
///     `METADATA_LIMIT` is the largest retained movie head or metadata payload this layer allows,
///     rounded up to a power of two.
///     The measured basis is FFmpeg n9.1 looping `tone-short-2.5.mp4` with stream copy for two hours,
///     which produced a 12,284,068-byte movie.
///     `usize` is the length type used by slices and the reader's metadata allowance;
///     `u32` maxes out at 4 GiB and `u64` would need casts at slice boundaries.
/// Why:
///     Rounding the measured table size up to a power of two leaves headroom for retained playback tables.
///     Artwork and padding can exceed this allowance because the reader skips them.
///     `next_power_of_two()` computes the smallest power of two at or above its receiver.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const METADATA_LIMIT = 1 << Math.ceil(Math.log2(12_284_068));
/// ```
pub(crate) const METADATA_LIMIT: usize = 12_284_068_usize.next_power_of_two();
/// What:
///     `PACKET_LIMIT` is the largest single compressed packet this layer allows,
///     rounded up to a power of two.
///     The measured basis is the one-hour stream copy of the same fixture,
///     whose movie header reached 6,142,392 bytes,
///     the previous per-packet limit.
///     `usize` matches the reader's packet allowance type;
///     `u32` maxes out at 4 GiB and `u64` would need casts when sizing buffers.
/// Why:
///     A malformed packet size must not make the reader allocate beyond a fixed bound.
///     This keeps the previous per-packet limit derived from the one-hour copy.
///     Other formats such as CAF share the same constants through this module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PACKET_LIMIT = 1 << Math.ceil(Math.log2(6_142_392));
/// ```
pub(crate) const PACKET_LIMIT: usize = 6_142_392_usize.next_power_of_two();

/// What:
///     `fallback` rewinds a refused source and hands it to the caller as `Opened::Other`,
///     unless the failure is a real device error.
///     `input` is the source,
///     `start` is the byte position where the probe began,
///     and `error` is the failure to classify.
/// Why:
///     An unsupported file type,
///     a truncated header or a broken table lets another reader try the same handle.
///     Device failures and cancellation must stay visible so the caller can retry or report them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fallback(input: R, start: bigint, error: Error): Opened<R> {
///   if (![Unsupported, UnexpectedEof, InvalidData].includes(error.kind)) throw error;
///   input.seek({ kind: 'start', offset: start });
///   return { kind: 'other', input };
/// }
/// ```
fn fallback<R: Seek>(
    mut input: R,
    start: u64,
    error: io::Error,
) -> io::Result<Opened<R>> {
    // What:
    //     `matches!(error.kind(), ErrorKind::Unsupported | ErrorKind::UnexpectedEof | ErrorKind::InvalidData)`
    //     tests whether the error category is one of the three format-refusal kinds.
    //     `matches!` is a macro that compares a value against a pattern without writing a full `match` block.
    // Why:
    //     Only a format refusal should fall back to another reader;
    //     an I/O failure such as a cancelled read must propagate to the caller.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (![Unsupported, UnexpectedEof, InvalidData].includes(error.kind)) throw error;
    // ```
    if !matches!(
        error.kind(),
        ErrorKind::Unsupported | ErrorKind::UnexpectedEof | ErrorKind::InvalidData
    ) {
        // Return the original device error without rewinding or claiming another reader should try.
        return Err(error);
    }
    // Rewind the handle to the exact position where the probe started so the next reader sees the original stream.
    input.seek(SeekFrom::Start(start))?;
    // `Opened::Other(input)` hands the rewound handle back as the not-claimed variant.
    return Ok(Opened::Other(input));
}

/// What:
///     The `impl<R: Read + Seek> Playback<R>` block holds the probe,
///     reader accessors,
///     sample production and seek logic.
/// Why:
///     Playback drives a readable,
///     seekable source,
///     and all its operations need both traits to read packets and reposition on a seek.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods on Playback<R>.
/// ```
impl<R: Read + Seek> Playback<R> {
    /// What:
    ///     `probe` opens the MP4 reader and decoder,
    ///     decodes the first audible block to prove they agree,
    ///     and returns either a ready `Track::Mp4` or the rewound source as `Opened::Other`.
    ///     `input` is the source,
    ///     `start` is where the MP4 file starts,
    ///     and `tail_available` says whether an end seek is allowed.
    /// Why:
    ///     Priming proves that the clock,
    ///     configuration and first block agree.
    ///     Device failure must stay distinct from an unsupported format.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static probe(input: R, start: bigint, tailAvailable: boolean): Opened<R> {
    ///   const reader = Reader.open(input, METADATA_LIMIT, PACKET_LIMIT, tailAvailable);
    ///   const decoder = Decoder.open(reader.description());
    ///   const stream = new Playback(reader, decoder);
    ///   const chunk = stream.nextChunk();
    ///   if (chunk.length === 0) return fallback(reader.intoInner(), start, invalid("no audible MP4 packet"));
    ///   stream.firstChunk = chunk;
    ///   return { kind: 'ready', track: { kind: 'Mp4', stream } };
    /// }
    /// ```
    pub(crate) fn probe(
        input: R,
        start: u64,
        tail_available: bool,
    ) -> io::Result<Opened<R>> {
        // Open the MP4 reader with the bounded metadata and packet allowances; on refusal fall back with the source.
        let opened = Reader::open(input, METADATA_LIMIT, PACKET_LIMIT, tail_available);
        // What:
        //     `match opened` extracts `Ok(reader)` or the failure pair `Err((source, error))`.
        //     `(source, error)` is a tuple pattern matching the `Result`'s error payload.
        // Why:
        //     A failed open returns the original source in tuple form,
        //     so the probe can rewind and offer it to another reader.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let reader: Reader<R>;
        // try { reader = opened; } catch (e) { return fallback(e.source, start, e.error); }
        // ```
        let reader = match opened {
            // `Ok(reader)` is the successful open value.
            Ok(reader) => reader,
            // `Err((source, error))` is the failure carrying the returned source and its error.
            Err((source, error)) => return fallback(source, start, error),
        };
        // Build the codec decoder from the parsed description; on failure return the reader's source.
        let decoder = match Decoder::open(reader.description()) {
            // `Ok(value)` is the opened decoder.
            Ok(value) => value,
            // `Err(error)` is a decoder refusal; `reader.into_inner()` recovers the source.
            Err(error) => return fallback(reader.into_inner(), start, error),
        };
        // Create the playback state with no first chunk, no pending seek and no priming.
        let mut stream = Self {
            reader,
            decoder,
            first_chunk: None,
            seek_frame: 0,
            group_pcm: false,
            prime_until: 0,
        };
        // Decode the first audible block to prove the clock, decoder and packets agree.
        let chunk = match stream.next_chunk() {
            // A nonempty first block is a usable track.
            Ok(chunk) if !chunk.is_empty() => chunk,
            // An empty first block means no audible packet exists, so the file is refused.
            Ok(_) => {
                return fallback(
                    stream.reader.into_inner(),
                    start,
                    io::Error::new(ErrorKind::InvalidData, "no audible MP4 packet"),
                );
            }
            // A decode or read failure returns the source through the same refusal path.
            Err(error) => return fallback(stream.reader.into_inner(), start, error),
        };
        // Save the first block so the first `next_chunk` returns it instead of dropping it.
        stream.first_chunk = Some(chunk);
        // What:
        //     `Opened::Ready(Box::new(Track::Mp4(Box::new(stream))))` nests two boxes:
        //     one `Box` for the shared `Track` and one for this MP4 playback value inside its enum variant.
        //     `Box::new` heap-allocates the value; its siblings `Rc::new` and `Arc::new` would share it across owners.
        // Why:
        //     The shared `Track` enum stays small while each playback object's state lives on the heap.
        //     `Rc` and `Arc` add shared reference counting that one owner never needs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: 'ready', track: { kind: 'Mp4', playback: stream } };
        // ```
        return Ok(Opened::Ready(Box::new(Track::Mp4(Box::new(stream)))));
    }

    /// What:
    ///     `reader` borrows the MP4 reader so the player can read rate,
    ///     channels,
    ///     duration and video presence.
    /// Why:
    ///     The shared `Track` methods answer those questions from the reader's description and clock.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// reader(): Reader<R> { return this.reader; }
    /// ```
    pub(crate) fn reader(&self) -> &Reader<R> {
        // Borrow the owned reader read-only.
        return &self.reader;
    }

    /// What:
    ///     `duration_secs` returns the track's audible duration in seconds for display.
    /// Why:
    ///     The player shows track length as frames divided by the output sample rate,
    ///     and a fragmented movie without a hint reports zero until it knows more.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// durationSecs(): number {
    ///   const frames = this.reader.durationFrames() ?? 0n;
    ///   return Number(frames) / this.reader.description().rate;
    /// }
    /// ```
    pub(crate) fn duration_secs(&self) -> f64 {
        // `unwrap_or(0)` substitutes zero when no duration hint exists; `as f64` converts the frame count for division.
        return self.reader.duration_frames().unwrap_or(0) as f64
            / f64::from(self.reader.description().rate);
    }

    /// What:
    ///     `next_chunk` decodes the next audible block of interleaved `f32` samples,
    ///     returning the first primed block when one is waiting and an empty vector at the end.
    ///     It skips priming packets before `prime_until`,
    ///     validates the decoder's output size,
    ///     applies the clock's trims and the requested seek offset,
    ///     and transfers an owned decoder buffer without copying when no front trim is needed.
    /// Why:
    ///     The shared track interface returns one block per call until an empty one marks the end,
    ///     while the MP4 clock owns packet trims and hidden-packet rules.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// nextChunk(): Float32Array {
    ///   if (this.firstChunk) return this.firstChunk;
    ///   while (const packet = this.reader.nextGroup(this.groupPcm)) {
    ///     const samples = this.decoder.decodePacket(packet.number, packet.bytes);
    ///     const span = this.reader.clock().packet(packet.number, samples.length / width);
    ///     // apply trims and seek offset
    ///   }
    ///   return [];
    /// }
    /// ```
    pub(crate) fn next_chunk(&mut self) -> io::Result<Vec<f32>> {
        // What:
        //     `self.first_chunk.take()` moves the optional first block out of the field, leaving `None` behind.
        //     `if let Some(chunk) = ...` returns it once; the next call sees `None` and decodes forward.
        // Why:
        //     Probing already decoded this block, and playback must not decode it a second time.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const first = this.firstChunk; this.firstChunk = undefined; if (first) return first;
        // ```
        if let Some(chunk) = self.first_chunk.take() {
            // Hand the primed block to the caller.
            return Ok(chunk);
        }
        // Channel count converted to `usize` for sample-slice arithmetic; `width` is samples per output frame.
        let width = usize::from(self.reader.description().channels);
        // A PCM decoder uses the clock's one-tick block path instead of per-packet timing.
        let pcm = matches!(self.decoder, Decoder::Pcm(_));
        // What:
        //     `while let Some(packet) = self.reader.next_group(self.group_pcm)?` loops over packets,
        //     binding the borrowed `Packet` while its buffer is valid, and stops at `None`.
        //     The `?` propagates a read or fragment error immediately.
        // Why:
        //     One call may need several packets when packets are trimmed away or priming-only,
        //     so the loop continues until one produces audible samples or the track ends.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (const packet = this.reader.nextGroup(this.groupPcm)) { ... }
        // ```
        while let Some(packet) = self.reader.next_group(self.group_pcm)? {
            // Copy the packet number before borrowing the decoder mutably.
            let number = packet.number;
            // Priming packets only advance decoder history; their sound is discarded.
            if number < self.prime_until {
                // What:
                //     `match &mut self.decoder` borrows the decoder mutably and runs only the arms for codecs with priming.
                // Why:
                //     Only MPEG audio and AAC keep history that must be rebuilt from earlier packets;
                //     other codecs need no hidden priming packets.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (this.decoder.kind === 'MpegAudio') { ...; continue; }
                // if (this.decoder.kind === 'Aac') { ...; continue; }
                // ```
                match &mut self.decoder {
                    // MPEG audio feeds the packet into its seek history without producing sound.
                    Decoder::MpegAudio(decoder) => {
                        decoder.prime(packet.bytes)?;
                        continue;
                    }
                    // AAC decodes the packet to restore overlap and validates its timing.
                    Decoder::Aac(decoder) => {
                        // Preserve the same timing validation for an overlap-only block.
                        decoder.decode_numbered(number, packet.bytes, u64::MAX)?;
                        self.reader
                            .clock()
                            .packet(number, decoder.packet_frames())?;
                        continue;
                    }
                    // Other codecs never set `prime_until`, so they fall through to normal decoding.
                    _ => {}
                }
            }
            // Decode this packet with the selected codec.
            let samples = self.decoder.decode_packet(number, packet.bytes)?;
            // Every output frame must hold exactly one sample per channel.
            if !samples.len().is_multiple_of(width) {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    "incomplete MP4 output frame",
                ));
            }
            // Convert the decoded frame count to `u32`, returning invalid data if it exceeds the type.
            let decoded = match u32::try_from(samples.len() / width) {
                // `Ok(frames)` is the successful narrowed frame count.
                Ok(frames) => frames,
                // `Err(_)` means the block has more frames than an MP4 timing count can hold.
                Err(_) => {
                    return Err(io::Error::new(ErrorKind::InvalidData, "MP4 block too long"));
                }
            };
            // Ask the clock for the packet's presentation timing: grouped PCM uses the one-tick block path, other codecs the table.
            let span = if pcm {
                self.reader.clock().pcm(number, decoded)?
            } else {
                self.reader.clock().packet(number, decoded)?
            };
            // What:
            //     `begin` is the first frame index to keep from this packet:
            //     the decode position minus the requested seek frame, never earlier than the packet's front trim.
            //     `i128::from` widens numbers to a signed 128-bit integer for subtraction across negative timestamps.
            // Why:
            //     A seek target can start inside a packet;
            //     the requested frame becomes the start of the kept block while earlier audible frames in the packet are skipped.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const begin = Math.max(BigInt(this.seekFrame) - span.timestamp, BigInt(span.trimStart));
            // ```
            let begin =
                (i128::from(self.seek_frame) - span.timestamp).max(i128::from(span.trim_start));
            // The exclusive end frame is the decoded count minus the tail trim.
            let end = decoded - span.trim_end;
            // A packet entirely before the requested position is discarded after decoding.
            if begin >= i128::from(end) {
                continue;
            }
            // The requested start is consumed, and later PCM reads may group consecutive frames.
            self.seek_frame = 0;
            self.group_pcm = true;
            // The kept sample range in the interleaved array: frames times channels.
            let range = begin as usize * width..end as usize * width;
            // What:
            //     `match samples` distinguishes the borrowed and owned `Cow` variants.
            //     `Cow::Borrowed(data)` is a borrowed sample slice; `data[range].to_vec()` copies the kept samples into a new `Vec<f32>`.
            //     `Cow::Owned(mut data)` owns a `Vec<f32>` that can be mutated; `mut` allows in-place trimming.
            //     `data.copy_within(range.clone(), 0)` moves the kept range to the front,
            //     and `data.truncate(range.len())` cuts the remainder.
            //     Returning `Ok(...)` wraps the finished block as a successful decode.
            // Why:
            //     The AAC and ALAC decoders already interleaved these samples,
            //     so transferring that allocation directly and trimming in place avoids a second copy.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const out = new Float32Array(range.end - range.start);
            // out.set(data.subarray(range.start, range.end));
            // return out;
            // ```
            return Ok(match samples {
                // A borrowed codec buffer must be copied because it lives only until the next decode.
                Cow::Borrowed(data) => data[range].to_vec(),
                // An owned buffer already belongs to the caller, so trim it in place.
                Cow::Owned(mut data) => {
                    if range.start != 0 {
                        data.copy_within(range.clone(), 0);
                    }
                    data.truncate(range.len());
                    data
                }
            });
        }
        // What:
        //     `Vec::new()` creates an empty owned vector of floats, the explicit form of `[]` in TS.
        // Why:
        //     The shared track contract marks the end of sound with an empty chunk,
        //     so no more packets means a successful empty block.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [];
        // ```
        return Ok(Vec::new());
    }

    /// What:
    ///     `seek_seconds` moves playback to `seconds` into the track,
    ///     choosing decoder history,
    ///     resetting the decoder and recording the in-packet start frame.
    ///     `seconds` must be finite;
    ///     a negative value casts to frame zero and clamps to the track start,
    ///     and an overshoot to or past the end of a fully indexed track goes straight to EOF.
    /// Why:
    ///     The player seeks by time while the clock and decoders work in frames and packets.
    ///     AAC and MPEG audio need earlier packets for overlap and the bit reservoir,
    ///     while PCM,
    ///     ALAC and FLAC need no preceding history.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// seekSeconds(seconds: number): void {
    ///   const target = BigInt(Math.round(seconds * rate));
    ///   const history = decoderHistoryFrames(decoder, target);
    ///   this.reader.seekToFrame(fullyIndexed && target >= frames ? target : target - history);
    ///   this.firstChunk = undefined; this.groupPcm = false; this.seekFrame = target; this.decoder.reset();
    /// }
    /// ```
    pub(crate) fn seek_seconds(
        &mut self,
        seconds: f64,
    ) -> io::Result<()> {
        // `is_finite()` rejects NaN and both infinities before they can become a bogus frame target.
        if !seconds.is_finite() {
            // Return an InvalidInput error rather than seeking to an undefined frame.
            return Err(io::Error::new(
                ErrorKind::InvalidInput,
                "non-finite MP4 seek",
            ));
        }
        // Borrow the track description for its rate and codec.
        let info = self.reader.description();
        // Convert seconds to output frames, rounding to the nearest frame and casting to `u64`.
        let target = (seconds * f64::from(info.rate)).round() as u64;
        // The ordinary history window is the previous player's 80 ms of decoder pre-roll,
        // zero for codecs whose packets carry their own decoder state and the shared default for others.
        // PCM and lossless packets carry their own initial state.
        // The shared AAC decoder selects the number of whole blocks needed by its profile.
        let history_ms: u32 = match info.codec {
            // ALAC, PCM and FLAC need no preceding packets because each packet carries its own state.
            Codec::Alac | Codec::Pcm(_) | Codec::Flac(_) => 0,
            // AAC, HE-AAC and MPEG audio inherit the player's ordinary 80 ms pre-roll, later replaced where the decoder knows more.
            _ => 80,
        };
        // Convert milliseconds to output frames, rounding up so the window is never shorter than requested.
        let ordinary = (u64::from(info.rate) * u64::from(history_ms)).div_ceil(1000);
        // Codec-specific decoders may require more history than the ordinary window.
        let history = if let Decoder::Aac(decoder) = &self.decoder {
            // AAC starts priming at the packet containing the target itself, then asks the decoder how many frames back it needs.
            self.prime_until = self.reader.clock().packet_at(target).unwrap_or(0);
            decoder.seek_history_frames()
        } else if let Decoder::MpegAudio(decoder) = &self.decoder {
            // Layer III uses two synthesis frames plus up to 511 bytes of main data from earlier packets.
            // At low bit rates that prefix spans much more than the player's ordinary 80 ms pre-roll.
            // Ask the decoder how many synthesis frames its filter needs, then find that frame's earliest packet.
            let synthesis = decoder.synthesis_history_frames();
            let earliest = target.saturating_sub(synthesis);
            self.prime_until = if earliest > 0 {
                self.reader.clock().packet_at(earliest).unwrap_or(0)
            } else {
                0
            };
            // A fixed packet size lets the decoder calculate the main-data bytes needed for its bit reservoir.
            let size = self.reader.fixed_packet_bytes(synthesis / 2);
            // The decoder's own history frame count is used when larger than the ordinary 80 ms pre-roll.
            ordinary.max(decoder.seek_history_frames(size))
        } else {
            // Opus and other stateless codecs use the ordinary window.
            ordinary
        };
        // An overshoot can go directly to EOF without reconstructing a tail.
        let origin = if self.reader.fully_indexed() && target >= self.reader.clock().frames() {
            target
        } else {
            target.saturating_sub(history)
        };
        // Tell the reader to position its packet cursor at the history start frame.
        self.reader.seek_to_frame(origin);
        // Drop any saved first chunk, stop grouping PCM until the next audible block, and record the requested start frame.
        self.first_chunk = None;
        self.group_pcm = false;
        self.seek_frame = target;
        // Clear decoder history from the previous position before reading forward from the new one.
        self.decoder.reset();
        // `Ok(())` reports the seek was accepted and the next chunk starts at the requested frame.
        return Ok(());
    }
}
