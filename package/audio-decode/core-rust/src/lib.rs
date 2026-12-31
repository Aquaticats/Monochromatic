//! Read the player's audio formats from a caller-owned byte source.
//!
//! The library owns packet interpretation.
//! The apps own access to files,
//! cancellation and sound output.
//! See the package README for source provenance.

#![forbid(unsafe_code)]

// What: Expose the Matroska and WebM block parser to readers.
// Why: Both containers pack multiple audio packets into one block in the same way.
// In TypeScript, `export * as matroska_block from "./matroska_block"`.
pub mod matroska_block;

// What: Expose the FLAC frame decoder separately from the WAVE stream reader.
// Why: A FLAC packet can arrive from more than one kind of container.
// In TypeScript, `export * as flac from "./flac"`, likewise for wave.
pub mod flac;
// What: Share integer and companded PCM conversion across containers.
// Why: WAVE and AIFF differ in layout and byte order but use the same amplitude scale.
// In TypeScript, `import * as pcm from "./pcm"`.
mod pcm;

pub mod wave;

// What: Read AIFF and compressed AIFF directly from the caller's source.
// Why: Apple audio containers store the sampling clock and byte order separately.
// In TypeScript, `export * as aiff from "./aiff"`.
pub mod aiff;

// What: Publish the stateful Opus packet decoder.
// Why: Both apps use the same floating-point decoding and reset policy.
// In TypeScript, `export * as opus from "./opus"`.
pub mod opus;

// What: Export the sequential Ogg Opus packet reader.
// Why: Check the container clock and the codec independently on identical packets.
// In TypeScript, `export * as ogg from "./ogg"`.
pub mod ogg;

// What: Expose the Matroska and WebM reader after its block and packet types.
// Why: A complete block can hold more than one packet, each with its own trims.
// In TypeScript, `export * as matroska from "./matroska"`.
pub mod matroska;

// What: Decode Apple Lossless packets with an ALAC codec configuration.
// Why: MP4 can now deliver exact lossless samples without a player callback.
// In TypeScript, `export * as alac from "./alac"`.
pub mod alac;

// What: Export low-complexity and high-efficiency AAC.
// Why: Both players can now consume MP4 packets without launching an external process.
// In TypeScript, `export * as aac from "./aac"`.
pub mod aac;

// What: Share priming, gain, packet trims and seeking between both Opus readers.
// Why: The caller keeps its file access and cancellation policy.
// In TypeScript, `export * as opus_playback from "./opus_playback"`.
pub mod opus_playback;

// What: Provide one reversible file probe and playback cursor.
// Why: A missing filename on Android must not change how a file plays.
// In TypeScript, `export * as playback from "./playback"`.
pub mod playback;

// What: Locate the actual stream after ID3 tags and zero padding.
// Why: File details and playback need the same byte origin for tagged non-MPEG media.
// In TypeScript, `export * as prefix from "./prefix"`.
pub mod prefix;

// What: Keep MP4 presentation timing independent of codec and storage.
// Why: An edit can cut across more than one AAC or Opus access unit.
// In TypeScript, `export * as mp4Clock from "./mp4_clock"`.
pub mod mp4_clock;

// What: Locate progressive MP4 audio packets in a complete seekable file.
// Why: The timing table describes positions in time, not byte addresses.
// In TypeScript, `export * as mp4 from "./mp4"`.
pub mod mp4;

// What: Prime and seek MP4 audio on the shared packet timeline.
// Why: The decoder backend must never apply the stream's edit a second time.
// In TypeScript, `export * as mp4Playback from "./mp4_playback"`.
pub mod mp4_playback;

// What: Share the synthesis history of each Vorbis stream across containers.
// Why: Ogg and Matroska both deliver compressed Vorbis packets.
// In TypeScript, `export * as vorbis from "./vorbis"`.
pub mod vorbis;

// What: Read Layer III audio from an existing seekable handle.
// Why: Leading tags should not require a filename hint or a second open.
// In TypeScript, `export * as mp3 from "./mp3"`.
pub mod mp3;

// What: Open unwrapped MPEG Layer I, Layer II and AAC audio.
// Why: Direct media handles and ID3 prefixes often have no useful file extension.
// In TypeScript, `export * as elementary from "./elementary"`.
pub mod elementary;

// What: Route both Ogg codecs from the first verified page.
// Why: Re-reading it could stall a remote file and repeat the checksum.
// In TypeScript, `export * as oggVorbis from "./ogg_vorbis"`.
pub mod ogg_vorbis;

#[cfg(test)]
mod playback_fixture_tests;

// What: Accept files, memory buffers and forward-only providers from either player.
// Why: A provider pipe cannot answer ordinary file length or rewind queries.
// In TypeScript, `export * as source from "./source"`.
pub mod source;

// What: Decode FLAC packets in Ogg with the shared lossless decoder.
// Why: Page boundaries and frame boundaries need not coincide.
// In TypeScript, `export * as oggFlac from "./ogg_flac"`.
pub mod ogg_flac;

// What: Read Core Audio Format by signature on otherwise unnamed handles.
// Why: A container can arrive under a misleading filename extension.
// In TypeScript, `export * as caf from "./caf"`.
pub mod caf;
