//! What:
//!     Dispatch files by their signatures.
//!     The caller supplies one already-open,
//!     interruptible handle,
//!     and a format probe either primes a playable stream or returns that same handle
//!     at its original position for the remaining formats.
//! Why:
//!     The players need one entry point that recognizes every supported file by content,
//!     including files without a useful filename,
//!     and leaves an unrecognized handle exactly as it found it.
//!     The probe must not seek a partial download to the end just to discover it is a WAVE file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function open<R extends ReadSeek>(input: R, access: Access): Opened<R>;
//! ```

/// What:
///     `crate` names this package's own library.
///     `flac::{FlacPlayback, FlacProbe}` are the native FLAC playback type and its probe result;
///     `mp3` is the Layer III reader;
///     `mp4_playback` is the MP4 playback layer;
///     `opus::RATE` is the fixed 48 kHz Opus output clock;
///     `opus_playback::Playback` is the shared Opus playback cursor;
///     and `wave::{WavePlayback, WaveProbe}` are the WAVE playback type and its probe result.
/// Why:
///     One signature table returns one `Track` enum,
///     so each format's probe must produce the same playback interface behind that enum.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FlacPlayback, FlacProbe } from './flac.ts';
/// import * as mp3 from './mp3.ts';
/// import * as mp4_playback from './mp4_playback.ts';
/// import { RATE } from './opus.ts';
/// import { Playback } from './opus_playback.ts';
/// import { WavePlayback, WaveProbe } from './wave.ts';
/// ```
use crate::{
    flac::{
        FlacPlayback,
        FlacProbe,
    },
    mp3,
    mp4_playback,
    opus::RATE,
    opus_playback::Playback,
    wave::{
        WavePlayback,
        WaveProbe,
    },
};
/// What:
///     `std::io` is Rust's standard input and output module.
///     `io` is the module path for `io::Result` and `io::Error`,
///     `Read` and `Seek` are the source traits,
///     and `SeekFrom` names a cursor target.
/// Why:
///     The probe can read and rewind any handle that implements both traits,
///     and a failed seek must return an `io::Error` to the player.
///     In TS a function would throw an `Error` and await a file handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a thrown Error and a file handle with read() and seek().
/// ```
use std::io::{
    self,
    Read,
    Seek,
    SeekFrom,
};

/// What:
///     `Access` is what the caller knows about a source before opening it:
///     `ForwardOnly` cannot rewind at all,
///     `Held` can rewind but may still be receiving bytes,
///     and `Complete` has every byte available for end-relative reads.
/// Why:
///     The caller knows whether the end of the file can be read without waiting for
///     another piece of the download or another trip to a removable drive,
///     while a format probe only sees a byte stream.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Access = 'ForwardOnly' | 'Held' | 'Complete';
/// ```
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Access {
    /// A pipe or stream that cannot be put back after a read.
    ForwardOnly,
    /// A growing or partially available source that can rewind and seek.
    Held,
    /// A source with every byte already available.
    Complete,
}

/// What:
///     `Opened<R>` is the result of one format probe:
///     `Ready` carries a primed playable track that owns the handle,
///     and `Other` returns that same handle unchanged for the remaining formats.
/// Why:
///     Errors from the device propagate,
///     while a file that no reader claims must reach the next reader with its cursor intact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Opened<R> = { kind: 'Ready'; track: Track<R> } | { kind: 'Other'; source: R };
/// ```
pub enum Opened<R> {
    /// What:
    ///     `Ready(Box<Track<R>>)` holds a primed track inside a heap-allocated `Track` enum.
    ///     `Box<T>` is a unique owning pointer;
    ///     its siblings `Rc<T>` and `Arc<T>` share ownership between holders,
    ///     which a probe result never does.
    /// Why:
    ///     The track owns the only handle and its previously decoded first chunk,
    ///     and boxing keeps the `Opened` value small when returned through the public API.
    ///     `Rc` and `Arc` would add reference counting for one owner.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'Ready', track: Track<R> }
    /// ```
    Ready(
        /// What:
        ///     `Box<Track<R>>` is the boxed track enum itself,
        ///     one heap allocation holding the chosen format.
        /// Why:
        ///     The variant owns the dispatch enum so `Opened` stays a small value for every format.
        Box<Track<R>>,
    ),
    /// What:
    ///     `Other(R)` carries the original handle unchanged in the original `R` type.
    /// Why:
    ///     No reader claimed the bytes,
    ///     so the caller must get its own handle back without a box or conversion.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'Other', source: input }
    /// ```
    Other(
        /// What:
        ///     `R` is the caller's source type,
        ///     generic so the probe never boxes or erases it on refusal.
        /// Why:
        ///     The caller receives the exact handle it passed in,
        ///     with its position restored.
        R,
    ),
}

/// What:
///     `Track<R>` is the enum of every supported playback format:
///     each variant owns one decoded/primed playback cursor for that format.
///     An enum with data is a tagged union:
///     a value is exactly one of these variants,
///     and the variant tag says which playback type owns the handle.
/// Why:
///     Every player needs one uniform rate/channels/duration/chunk/seek interface
///     while each format keeps its own decoder state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Track<R> =
///   | { kind: 'Wave'; source: WavePlayback<R> }
///   | { kind: 'Aiff'; source: AiffPlayback<R> }
///   | { kind: 'Caf'; source: CafPlayback<R> }
///   | { kind: 'Flac'; source: FlacPlayback<R> }
///   | { kind: 'Opus'; source: OpusPlayback<R> }
///   | { kind: 'Mp4'; source: Mp4Playback<R> }
///   | { kind: 'Matroska'; source: MatroskaPlayback<R> }
///   | { kind: 'Mp3'; source: Mp3Playback<R> }
///   | { kind: 'Elementary'; source: ElementaryPlayback<R> }
///   | { kind: 'OggVorbis'; source: OggVorbisPlayback<R> }
///   | { kind: 'OggFlac'; source: OggFlacPlayback<R> };
/// ```
pub enum Track<R> {
    /// What:
    ///     `Wave(WavePlayback<R>)` is a primed RIFF WAVE playback cursor.
    /// Why:
    ///     The WAVE probe returns a playback object that owns the handle and its first chunk.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'Wave'; source: WavePlayback<R> }
    /// ```
    Wave(
        /// The WAVE playback cursor produced by `WaveProbe::open`.
        WavePlayback<R>,
    ),
    /// What:
    ///     `Aiff(crate::aiff::Playback<R>)` is a primed AIFF or AIFF-C playback cursor.
    /// Why:
    ///     AIFF carries a different byte order and sample layout from WAVE,
    ///     so it has its own playback type.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'Aiff'; source: AiffPlayback<R> }
    /// ```
    Aiff(
        /// The AIFF playback cursor from the AIFF probe.
        crate::aiff::Playback<R>,
    ),
    /// What:
    ///     `Caf(Box<crate::caf::Playback<R>>)` is a boxed Core Audio Format playback cursor.
    /// Why:
    ///     CAF supports several codecs in one variant,
    ///     and its playback state is large enough to keep the enum small when boxed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'Caf'; source: CafPlayback<R> }
    /// ```
    Caf(
        /// The boxed CAF playback cursor from the Core Audio Format probe.
        Box<crate::caf::Playback<R>>,
    ),
    /// What:
    ///     `Flac(FlacPlayback<R>)` is a primed native FLAC playback cursor.
    /// Why:
    ///     The native FLAC reader keeps only a small metadata record and window,
    ///     so its playback value fits inline in the enum.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'Flac'; source: FlacPlayback<R> }
    /// ```
    Flac(
        /// The native FLAC playback cursor from `FlacProbe::open`.
        FlacPlayback<R>,
    ),
    /// What:
    ///     `Opus(Box<Playback<R>>)` is a boxed Opus playback cursor.
    /// Why:
    ///     The Opus decoder owns a large synthesis state,
    ///     so boxing keeps every `Track` value small.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'Opus'; source: OpusPlayback<R> }
    /// ```
    Opus(
        /// The boxed Opus playback cursor shared by the Ogg and Matroska probes.
        Box<Playback<R>>,
    ),
    /// What:
    ///     `Mp4(Box<mp4_playback::Playback<R>>)` is a boxed progressive or fragmented MP4 playback cursor.
    /// Why:
    ///     The MP4 reader's index and clock are large,
    ///     so its playback state lives on the heap behind this box.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'Mp4'; source: Mp4Playback<R> }
    /// ```
    Mp4(
        /// The boxed MP4 playback cursor from `mp4_playback::Playback::probe`.
        Box<mp4_playback::Playback<R>>,
    ),
    /// What:
    ///     `Matroska(Box<crate::matroska::Playback<R>>)` is a boxed Matroska or WebM playback cursor.
    /// Why:
    ///     The Matroska reader keeps packet queues and track layout data,
    ///     so its playback state is boxed to match the other large variants.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'Matroska'; source: MatroskaPlayback<R> }
    /// ```
    Matroska(
        /// The boxed Matroska playback cursor from the Matroska probe.
        Box<crate::matroska::Playback<R>>,
    ),
    /// What:
    ///     `Mp3(Box<mp3::Playback<R>>)` is a boxed MPEG Layer III playback cursor.
    /// Why:
    ///     The MP3 reader retains filter and reservoir history,
    ///     so its playback state is boxed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'Mp3'; source: Mp3Playback<R> }
    /// ```
    Mp3(
        /// The boxed Layer III playback cursor from the MP3 probe.
        Box<mp3::Playback<R>>,
    ),
    /// What:
    ///     `Elementary(Box<crate::elementary::Playback<R>>)` is a boxed raw MPEG or AAC playback cursor.
    /// Why:
    ///     Raw elementary streams can be Layer I,
    ///     Layer II or AAC,
    ///     and the shared enum stores the decoder state on the heap.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'Elementary'; source: ElementaryPlayback<R> }
    /// ```
    Elementary(
        /// The boxed elementary-stream playback cursor from the elementary probe.
        Box<crate::elementary::Playback<R>>,
    ),
    /// What:
    ///     `OggVorbis(Box<crate::ogg_vorbis::Playback<R>>)` is a boxed Ogg Vorbis playback cursor.
    /// Why:
    ///     The Vorbis decoder keeps overlap-add history between packets,
    ///     so its playback value is boxed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'OggVorbis'; source: OggVorbisPlayback<R> }
    /// ```
    OggVorbis(
        /// The boxed Ogg Vorbis playback cursor from the Ogg Vorbis probe.
        Box<crate::ogg_vorbis::Playback<R>>,
    ),
    /// What:
    ///     `OggFlac(Box<crate::ogg_flac::Playback<R>>)` is a boxed Ogg FLAC playback cursor.
    /// Why:
    ///     Ogg FLAC wraps the native FLAC stream with page state,
    ///     so its playback value is boxed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'OggFlac'; source: OggFlacPlayback<R> }
    /// ```
    OggFlac(
        /// The boxed Ogg FLAC playback cursor from the Ogg FLAC probe.
        Box<crate::ogg_flac::Playback<R>>,
    ),
}

/// What:
///     The `impl<R: Read + Seek> Opened<R>` block holds the signature probe
///     that turns one handle into a primed track or gives it back.
/// Why:
///     The probe is the only place that knows which bytes name which format,
///     and the generic `R` lets the caller keep its own handle type on refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods on the Opened result type.
/// ```
impl<R: Read + Seek> Opened<R> {
    /// What:
    ///     `open` reads the signature at the current position,
    ///     skips recognized leading tags and zero padding,
    ///     and asks the matching format probe to prime a track.
    ///     A source marked `ForwardOnly` is returned untouched.
    ///     An unrecognized file returns `Other` with the cursor back at its original offset.
    /// Why:
    ///     Opening the wrong reader may walk metadata or seek to the end.
    ///     In particular,
    ///     forward-only sources cannot be put back after reading a prefix.
    ///     In TypeScript,
    ///     `return selectReader(input.peek(4), input, access)`.
    ///
    /// # Errors
    ///
    /// A seek or read error from the underlying source propagates,
    /// including cancellation while waiting for more bytes.
    pub fn open(
        mut input: R,
        access: Access,
    ) -> io::Result<Self> {
        if access == Access::ForwardOnly {
            // A forward-only source cannot be rewound after a signature read.
            return Ok(Self::Other(input));
        }
        // What:
        //     `input.stream_position()?` asks the source for its current absolute offset.
        //     The `?` returns an error or unwraps the offset.
        // Why:
        //     A refused candidate must be rewound to this exact position,
        //     including when the source is embedded in a larger file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const origin = await input.position();
        // ```
        let origin = input.stream_position()?;
        // What:
        //     `let Some((start, magic)) = ... else { ... }` destructures the present `Option`
        //     returned by `locate_at`, or runs the early return when no signature was found.
        //     `start` is the absolute offset of the candidate signature,
        //     and `magic` is the eight bytes starting there.
        // Why:
        //     An unrecognized file gives its handle straight back,
        //     and the locator has already restored the cursor to `origin` on refusal.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const located = await locateAt(input, origin);
        // if (located === undefined) return { kind: 'Other', source: input };
        // const [start, magic] = located;
        // ```
        let Some((start, magic)) = crate::prefix::locate_at(&mut input, origin)? else {
            return Ok(Self::Other(input));
        };
        // Classify and prime the candidate format with the positioned handle.
        let mut result = Self::payload(input, access, start, magic)?;
        // Even when a valid ID3 tag or zero prefix precedes an unrelated
        // file,
        // the next reader must receive the original byte boundary.
        if start != origin
            && let Self::Other(remaining) = &mut result
        {
            // What:
            //     `&mut result` lends the result mutably so its `Other` handle can be rewound in place.
            //     The `if let` extracts `remaining` only when the variant is `Other`.
            // Why:
            //     A prefix can belong to a different format,
            //     and a failed candidate must not leave the caller's cursor past that prefix.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (start !== origin && result.kind === 'Other') await result.source.seek(origin);
            // ```
            remaining.seek(SeekFrom::Start(origin))?;
        }
        // Return the probe result after any needed cursor restoration.
        return Ok(result);
    }

    /// Classify the candidate only after the common prefix has been consumed.
    /// What:
    ///     `payload` checks the eight-byte signature against the supported formats
    ///     and calls the matching probe with the handle positioned at `start`.
    ///     `access` tells that probe whether the whole file is available.
    /// Why:
    ///     Each format reader owns its own first-packet validation,
    ///     and keeping classification here gives the shared probe one signature table.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// switch (signatureAt(magic)) {
    ///   case 'mpeg': return probeMpeg(input, access);
    ///   case 'mp4': return probeMp4(input, start, access === Access.Complete);
    ///   // ...
    /// }
    /// ```
    fn payload(
        input: R,
        access: Access,
        start: u64,
        magic: [u8; 8],
    ) -> io::Result<Self> {
        // The MPEG audio and ADTS sync word starts with eleven one bits in the first two bytes.
        let sync = magic[0] == 0xff && magic[1] & 0xe0 == 0xe0;
        if sync {
            // MP3 needs a complete file only when the caller says the tail is available.
            let complete = access == Access::Complete;
            // What:
            //     `magic[1] & 0x06 == 0x02` tests the two layer bits for Layer III.
            //     Bitwise `&` masks them, and `==` compares the masked value.
            //     The `match` below handles both the MP3 probe result and the fallback handle.
            // Why:
            //     ADTS AAC sync uses different layer bits,
            //     so only Layer III sync goes to the MP3 reader first.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let remaining = input;
            // if ((magic[1] & 0x06) === 0x02) {
            //   const probed = await probeMp3(input, complete);
            //   if (probed.kind === 'Ready') return ready(probed.player);
            //   remaining = probed.original;
            // }
            // ```
            let remaining = if magic[1] & 0x06 == 0x02 {
                match mp3::Probe::open(input, complete)? {
                    mp3::Probe::Ready(player) => {
                        return Ok(Self::Ready(Box::new(Track::Mp3(player))));
                    }
                    mp3::Probe::Other(original) => original,
                }
            } else {
                // What:
                //     This `else` keeps the original handle when the sync word is not Layer III.
                // Why:
                //     An ADTS AAC stream has no MP3 reader work to try,
                //     so it goes straight to the elementary probe.
                input
            };
            // What:
            //     `match crate::elementary::Probe::open(...)?` branches on the elementary probe result:
            //     `Ready(player)` wraps it as an elementary track,
            //     and `Other(original)` returns the unchanged handle as `Self::Other`.
            // Why:
            //     Raw Layer I/II and ADTS AAC share the same signature path,
            //     and an unclaimed handle must stay available to the caller.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const probed = await probeElementary(remaining, complete);
            // return probed.kind === 'Ready' ? ready({ kind: 'Elementary', source: probed.player }) : other(probed.original);
            // ```
            return match crate::elementary::Probe::open(remaining, complete)? {
                crate::elementary::Probe::Ready(player) => {
                    Ok(Self::Ready(Box::new(Track::Elementary(player))))
                }
                crate::elementary::Probe::Other(original) => Ok(Self::Other(original)),
            };
        }
        if &magic[4..] == b"ftyp" {
            // What:
            //     `&magic[4..]` borrows the last four signature bytes,
            //     which are the MP4 `ftyp` box type after its length field.
            //     `b"ftyp"` is a byte-string literal.
            // Why:
            //     An MP4/M4A file starts with a length followed by the file type box type,
            //     so the signature check starts four bytes into the window.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (ascii(magic.subarray(4)) === 'ftyp') return probeMp4(input, start, access === Access.Complete);
            // ```
            return mp4_playback::Playback::probe(input, start, access == Access::Complete);
        }
        // What:
        //     `match &magic[..4]` compares the first four bytes against each container marker.
        //     The byte-string patterns select the reader for each marker,
        //     and `_` returns an unclaimed handle.
        // Why:
        //     RIFF,
        //     FLAC,
        //     Ogg,
        //     CAF and AIFF each have a fixed four-byte signature,
        //     while Matroska uses a four-byte EBML header ID checked below.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (ascii(magic.subarray(0, 4))) {
        //   case 'caff': return probeCaf(input, start, access);
        //   case 'FORM': return probeAiff(input, start, access);
        //   case 'RIFF': return probeWave(input);
        //   case 'fLaC': return probeFlac(input, access);
        //   case 'OggS': return probeOgg(input, access === Access.Complete);
        //   default: return probeMatroskaOrOther(input, start, access);
        // }
        // ```
        match &magic[..4] {
            b"caff" => return crate::caf::Playback::probe(input, start, access),
            b"FORM" => return crate::aiff::Playback::probe(input, start, access),
            b"RIFF" => {
                // A RIFF container is WAVE here, and the WAVE probe can still decline it for another reader.
                return match WaveProbe::open(input, true)? {
                    WaveProbe::Ready(wave) => Ok(Self::Ready(Box::new(Track::Wave(wave)))),
                    WaveProbe::Other(original) => Ok(Self::Other(original)),
                };
            }
            b"fLaC" => {
                // What:
                //     The FLAC probe returns either a primed `FlacPlayback` or the original handle.
                //     When the source is `Complete`,
                //     `flac.recover_duration()?` fills a zero STREAMINFO sample count from the final frame.
                //     `mut flac` makes the playback value mutable inside this arm.
                // Why:
                //     A pipe-encoded FLAC has no total sample count in STREAMINFO,
                //     and a complete file can supply it before the first sound without seeking a held file.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const probed = await probeFlac(input, true);
                // if (probed.kind === 'Other') return other(probed.original);
                // if (access === Access.Complete) await probed.player.recoverDuration();
                // return ready({ kind: 'Flac', source: probed.player });
                // ```
                return match FlacProbe::open(input, true)? {
                    FlacProbe::Ready(mut flac) => {
                        if access == Access::Complete {
                            // A complete file may recover its final frame boundary before playback.
                            flac.recover_duration()?;
                        }
                        // Wrap the primed FLAC cursor as the chosen track variant.
                        Ok(Self::Ready(Box::new(Track::Flac(flac))))
                    }
                    FlacProbe::Other(original) => Ok(Self::Other(original)),
                };
            }
            b"OggS" => return crate::ogg_vorbis::probe(input, access == Access::Complete),
            // Matroska and WebM begin with the EBML header ID from RFC 8794 section 11.2.
            &[0x1a, 0x45, 0xdf, 0xa3] => {
                return crate::matroska::Playback::probe(input, start, access);
            }
            // No supported signature matched;
            // return the handle for another reader.
            _ => return Ok(Self::Other(input)),
        }
    }
}

/// What:
///     The `impl<R: Read + Seek> Track<R>` block gives every format one uniform playback interface:
///     output rate,
///     channels,
///     duration,
///     video presence,
///     largest packet,
///     next chunk and seek by seconds.
/// Why:
///     Both players and the peak meter work on whatever format `Opened::open` returned
///     without matching every variant themselves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods on the Track union, each switching on the variant tag.
/// ```
impl<R: Read + Seek> Track<R> {
    /// What:
    ///     `rate` returns the output sample rate in frames per second.
    ///     Every container variant asks its own playback object;
    ///     Opus always answers its fixed 48 kHz `RATE`.
    /// Why:
    ///     The sound output device must be configured with this rate before samples arrive.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// rate(): number { return this.kind === 'Opus' ? RATE : this.source.rate(); }
    /// ```
    pub fn rate(&self) -> u32 {
        return match self {
            Self::Aiff(source) => source.rate(),
            Self::Caf(source) => source.rate(),
            Self::Wave(source) => source.reader().rate(),
            Self::Flac(source) => source.rate(),
            Self::Elementary(source) => source.rate(),
            Self::Mp3(source) => source.rate(),
            Self::OggVorbis(source) => source.rate(),
            Self::OggFlac(source) => source.rate(),
            Self::Opus(_) => RATE,
            Self::Matroska(source) => source.rate(),
            Self::Mp4(source) => source.reader().description().rate,
        };
    }

    /// What:
    ///     `channels` returns the number of samples per output frame.
    /// Why:
    ///     Interleaving and device layout are chosen from this count,
    ///     and it can differ from the encoded stream after parametric stereo.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// channels(): number { return this.source.channels(); }
    /// ```
    pub fn channels(&self) -> u16 {
        return match self {
            Self::Aiff(source) => source.channels(),
            Self::Caf(source) => source.channels(),
            Self::Wave(source) => source.reader().channels(),
            Self::Flac(source) => source.channels(),
            Self::Elementary(source) => source.channels(),
            Self::Mp3(source) => source.channels(),
            Self::OggVorbis(source) => source.channels(),
            Self::OggFlac(source) => source.channels(),
            Self::Opus(source) => source.channels(),
            Self::Matroska(source) => source.channels(),
            Self::Mp4(source) => source.reader().description().channels,
        };
    }

    /// What:
    ///     `duration_secs` returns the known duration in seconds,
    ///     or zero while the file's end remains unknown.
    ///     A complete FLAC with a recovered final frame answers its real count,
    ///     while a held FLAC before EOF answers zero.
    /// Why:
    ///     The player shows the length in the control bar without waiting for the whole file,
    ///     and a streaming source may not know the final count yet.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// durationSecs(): number { return this.source.durationSecs(); }
    /// ```
    pub fn duration_secs(&self) -> f64 {
        return match self {
            Self::Aiff(source) => source.duration_secs(),
            Self::Caf(source) => source.duration_secs(),
            Self::Wave(source) => source.duration_secs(),
            Self::Flac(source) => source.duration_secs(),
            Self::Elementary(source) => source.duration_secs(),
            Self::Mp3(source) => source.duration_secs(),
            Self::OggVorbis(source) => source.duration_secs(),
            Self::OggFlac(source) => source.duration_secs(),
            Self::Opus(source) => source.duration_secs(),
            Self::Matroska(source) => source.duration_secs(),
            Self::Mp4(source) => source.duration_secs(),
        };
    }

    /// What:
    ///     `has_video` answers whether the container carries a video track,
    ///     which read-ahead policy treats separately from static cover art.
    /// Why:
    ///     A video file may need a different buffering window than an audio-only file,
    ///     and only the containers that can carry video need to inspect their tracks.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// hasVideo(): boolean { return ['Opus', 'Matroska', 'Mp4'].includes(this.kind) && this.source.hasVideo(); }
    /// ```
    pub fn has_video(&self) -> bool {
        return match self {
            Self::Opus(source) => source.has_video(),
            Self::Matroska(source) => source.has_video(),
            Self::Mp4(source) => source.reader().has_video(),
            Self::Wave(_)
            | Self::Elementary(_)
            | Self::Aiff(_)
            | Self::Caf(_)
            | Self::Flac(_)
            | Self::Mp3(_)
            | Self::OggVorbis(_)
            | Self::OggFlac(_) => false,
        };
    }

    /// What:
    ///     `largest_packet_bytes` returns the largest compressed packet size the format declares,
    ///     or zero when unknown.
    ///     `as u64` widens the MP4 reader's `usize` packet size to match the other formats.
    /// Why:
    ///     The read-ahead margin is chosen from the compressed packet size,
    ///     and a zero tells the player that no estimate is available yet.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// largestPacketBytes(): bigint { return BigInt(this.source.largestPacketBytes()); }
    /// ```
    pub fn largest_packet_bytes(&self) -> u64 {
        return match self {
            Self::Aiff(source) => source.largest_packet_bytes(),
            Self::Caf(source) => source.largest_packet_bytes(),
            Self::Wave(source) => source.largest_packet_bytes(),
            Self::Flac(source) => source.largest_packet_bytes(),
            Self::Elementary(source) => source.largest_packet_bytes(),
            Self::Mp3(source) => source.largest_packet_bytes(),
            Self::OggVorbis(source) => source.largest_packet_bytes(),
            Self::OggFlac(source) => source.largest_packet_bytes(),
            Self::Opus(source) => source.largest_packet_bytes(),
            Self::Matroska(source) => source.largest_packet_bytes(),
            Self::Mp4(source) => source.reader().largest_packet_bytes() as u64,
        };
    }

    /// What:
    ///     `next_chunk` returns interleaved sound up to a packet boundary,
    ///     or an empty vector at end of stream.
    /// Why:
    ///     The host loop repeatedly asks for the next chunk until it sees the empty end marker.
    ///
    /// # Errors
    ///
    /// Corrupt packet data and drive errors propagate as `io::Error`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async nextChunk(): Promise<Float32Array> { return this.source.nextChunk(); }
    /// ```
    pub fn next_chunk(&mut self) -> io::Result<Vec<f32>> {
        return match self {
            Self::Aiff(source) => source.next_chunk(),
            Self::Caf(source) => source.next_chunk(),
            Self::Wave(source) => source.next_chunk(),
            Self::Flac(source) => source.next_chunk(),
            Self::Elementary(source) => source.next_chunk(),
            Self::Mp3(source) => source.next_chunk(),
            Self::OggVorbis(source) => source.next_chunk(),
            Self::OggFlac(source) => source.next_chunk(),
            Self::Opus(source) => source.next_chunk(),
            Self::Matroska(source) => source.next_chunk(),
            Self::Mp4(source) => source.next_chunk(),
        };
    }

    /// What:
    ///     `seek_seconds` seeks from the first audible frame to the given second.
    ///     Each codec reconstructs its own history after the jump,
    ///     and negative or NaN positions clamp to the start in most formats.
    /// Why:
    ///     The player's scrubber works in seconds,
    ///     while each container and codec computes its sample-exact restart differently.
    ///
    /// # Errors
    ///
    /// A drive error during positioning or a format that rejects the target returns an error.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async seekSeconds(seconds: number): Promise<void> { return this.source.seekSeconds(seconds); }
    /// ```
    pub fn seek_seconds(
        &mut self,
        seconds: f64,
    ) -> io::Result<()> {
        return match self {
            Self::Aiff(source) => source.seek_seconds(seconds),
            Self::Caf(source) => source.seek_seconds(seconds),
            Self::Wave(source) => source.seek_seconds(seconds),
            Self::Flac(source) => source.seek_seconds(seconds),
            Self::Elementary(source) => source.seek_seconds(seconds),
            Self::Mp3(source) => source.seek_seconds(seconds),
            Self::OggVorbis(source) => source.seek_seconds(seconds),
            Self::OggFlac(source) => source.seek_seconds(seconds),
            Self::Opus(source) => source.seek_seconds(seconds),
            Self::Matroska(source) => source.seek_seconds(seconds),
            Self::Mp4(source) => source.seek_seconds(seconds),
        };
    }
}

/// What:
///     The `tests` module exercises the public probe with pipes,
///     cancellations and real player fixtures in a sidecar file.
/// Why:
///     The package rule keeps tests beside their code in a separate file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './playback_tests.ts';
/// ```
#[cfg(test)]
#[path = "playback_tests.rs"]
mod tests;
