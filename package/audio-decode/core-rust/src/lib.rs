//! What:
//!     The public Rust library that reads the player's audio formats from a caller-owned byte source.
//!     Each module owns one container or codec stage and they share packet types across containers.
//! Why:
//!     The library owns packet interpretation,
//!     while the apps own access to files,
//!     cancellation and sound output.
//!     The package README records source provenance and the format comparisons.
//!     `#![forbid(unsafe_code)]` makes the compiler reject any `unsafe` block in this crate,
//!     while the vendored decoder crates keep their own internal unsafe code.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export * as matroska_block from './matroska_block.ts';
//! export * as playback from './playback.ts';
//! // ...
//! ```

#![forbid(unsafe_code)]

/// What:
///     `matroska_block` exposes the Matroska and WebM block parser to readers.
///     A Matroska block can hold more than one audio packet,
///     with its own lacing,
///     duration and trim fields.
/// Why:
///     Both containers pack multiple audio packets into one block in the same way,
///     so the Matroska reader and the duration probe share this parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as matroska_block from './matroska_block.ts';
/// ```
pub mod matroska_block;

/// What:
///     `flac` exposes the FLAC frame decoder separately from the WAVE stream reader.
///     It validates frame headers and checksums and turns subframes into interleaved `f32` samples.
/// Why:
///     A FLAC packet can arrive from a native file,
///     an Ogg page or a Matroska block,
///     so the decoder must not depend on one container.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as flac from './flac.ts';
/// ```
pub mod flac;
/// What:
///     `pcm` shares integer and companded PCM conversion across containers.
///     WAVE and AIFF differ in layout and byte order but use the same amplitude scale.
/// Why:
///     One sample conversion keeps the two lossless readers producing equal output for equal samples,
///     and the module stays private because callers reach it through the container readers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as pcm from './pcm.ts';
/// ```
mod pcm;

/// What:
///     `wave` reads RIFF WAVE files and WAVE-formatted streams.
///     It supports integer and floating-point PCM,
///     A-law and mu-law companding,
///     and Microsoft ADPCM and IMA ADPCM blocks.
/// Why:
///     WAVE is the player's uncompressed baseline and shares PCM conversion with AIFF.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as wave from './wave.ts';
/// ```
pub mod wave;

/// What:
///     `aiff` reads AIFF and compressed AIFF directly from the caller's source.
/// Why:
///     Apple audio containers store the sampling clock and byte order separately,
///     so they need their own header reader beside the shared PCM decoder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as aiff from './aiff.ts';
/// ```
pub mod aiff;

/// What:
///     `opus` publishes the stateful Opus packet decoder.
/// Why:
///     Both apps use the same floating-point decoding and reset policy,
///     so one packet decoder serves every Opus container.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as opus from './opus.ts';
/// ```
pub mod opus;

/// What:
///     `ogg` exports the sequential Ogg Opus packet reader.
/// Why:
///     Container checks and codec behaviour can be tested independently on identical packets,
///     and the Ogg page parser serves both Ogg codecs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as ogg from './ogg.ts';
/// ```
pub mod ogg;

/// What:
///     `matroska` exposes the Matroska and WebM reader after its block and packet types.
/// Why:
///     A complete block can hold more than one packet,
///     each with its own trims and timing,
///     and the reader selects the first supported audio track.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as matroska from './matroska.ts';
/// ```
pub mod matroska;

/// What:
///     `alac` decodes Apple Lossless packets with an ALAC codec configuration.
/// Why:
///     MP4 can deliver exact lossless samples without a player callback,
///     and CAF also carries ALAC packets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as alac from './alac.ts';
/// ```
pub mod alac;

/// What:
///     `aac` exports low-complexity and high-efficiency AAC decoding,
///     including spectral band replication and parametric stereo.
/// Why:
///     Both players can consume MP4 packets without launching an external process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as aac from './aac.ts';
/// ```
pub mod aac;

/// What:
///     `opus_playback` shares priming,
///     output gain,
///     packet trims and seeking between both Opus readers.
/// Why:
///     The caller keeps its file access and cancellation policy,
///     so only the decoder state and trim math live here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as opus_playback from './opus_playback.ts';
/// ```
pub mod opus_playback;

/// What:
///     `playback` provides one reversible file probe and playback cursor over every supported format.
///     `Opened::open` classifies a source by its signature and returns either a primed track or the original handle.
/// Why:
///     A missing filename on Android must not change how a file plays,
///     and both apps must open and seek the same files through one route.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as playback from './playback.ts';
/// ```
pub mod playback;

/// What:
///     `prefix` locates the actual stream after ID3 tags and zero padding.
/// Why:
///     File details and playback need the same byte origin for tagged non-MPEG media,
///     and an APEv2 or ID3v1 trailer must not hide the final audio frame.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as prefix from './prefix.ts';
/// ```
pub mod prefix;

/// What:
///     `mp4_clock` keeps MP4 presentation timing independent of codec and storage.
///     It turns sample tables and an edit list into packet trims and output frame positions.
/// Why:
///     An edit can cut across more than one AAC or Opus access unit,
///     so timing needs to live apart from the packet reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as mp4Clock from './mp4_clock.ts';
/// ```
pub mod mp4_clock;

/// What:
///     `mp4` locates progressive MP4 audio packets in a complete or held file.
/// Why:
///     The timing table describes positions in time,
///     not byte addresses,
///     so packet locations need their own chunk index and box walker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as mp4 from './mp4.ts';
/// ```
pub mod mp4;

/// What:
///     `mp4_playback` primes and seeks MP4 audio on the shared packet timeline.
/// Why:
///     The decoder backend must never apply the stream's edit a second time,
///     and the two apps need one MP4 playback entry point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as mp4Playback from './mp4_playback.ts';
/// ```
pub mod mp4_playback;

/// What:
///     `vorbis` shares the synthesis history of each Vorbis stream across containers.
/// Why:
///     Ogg and Matroska both deliver compressed Vorbis packets,
///     and the overlap-add window must persist across packet boundaries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as vorbis from './vorbis.ts';
/// ```
pub mod vorbis;

/// What:
///     `mp3` reads Layer III audio from an existing seekable handle.
/// Why:
///     Leading tags should not require a filename hint or a second open,
///     and MP3 seeking rebuilds the preceding compressed data and filter history.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as mp3 from './mp3.ts';
/// ```
pub mod mp3;

/// What:
///     `elementary` opens unwrapped MPEG Layer I,
///     Layer II and AAC audio.
/// Why:
///     Direct media handles and ID3 prefixes often have no useful file extension,
///     and an audio stream can arrive without a container signature.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as elementary from './elementary.ts';
/// ```
pub mod elementary;

/// What:
///     `ogg_vorbis` routes both Ogg codecs from the first verified page.
/// Why:
///     Re-reading the first page could stall a remote file and repeat the checksum,
///     so one reader hands it to the packet decoder after verifying it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as oggVorbis from './ogg_vorbis.ts';
/// ```
pub mod ogg_vorbis;

/// What:
///     The `playback_fixture_tests` module compares every player fixture through a complete source
///     and through one without length queries.
/// Why:
///     Tests stay in a sidecar file while the package rule requires them beside the code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './playback_fixture_tests.ts';
/// ```
#[cfg(test)]
mod playback_fixture_tests;

/// What:
///     `source` accepts files,
///     memory buffers and forward-only providers from either player.
/// Why:
///     A provider pipe cannot answer ordinary file length or rewind queries,
///     so the bounded replay window and `Access` mode live in this one module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as source from './source.ts';
/// ```
pub mod source;

/// What:
///     `ogg_flac` decodes FLAC packets in Ogg with the shared lossless decoder.
/// Why:
///     Page boundaries and frame boundaries need not coincide,
///     so the Ogg mapping header and packet reassembly sit beside the FLAC decoder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as oggFlac from './ogg_flac.ts';
/// ```
pub mod ogg_flac;

/// What:
///     `caf` reads Core Audio Format by signature on otherwise unnamed handles.
/// Why:
///     A container can arrive under a misleading filename extension,
///     and CAF carries PCM,
///     A-law,
///     mu-law,
///     IMA ADPCM,
///     FLAC,
///     ALAC and AAC.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as caf from './caf.ts';
/// ```
pub mod caf;
