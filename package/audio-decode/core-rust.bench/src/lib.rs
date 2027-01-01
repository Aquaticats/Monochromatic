//! D203 compares the same player inputs with controls that take turns.
//! Each test module times one player path or one comparison helper against the previous player,
//! or checks a bound that the measured path must meet.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // A test-only Rust crate whose modules compare candidate and control timings.
//! ```

// What:
//     `#![forbid(unsafe_code)]` rejects any `unsafe` block in this package at compile time.
// Why:
//     This crate only times safe decoders and compares their output,
//     so an `unsafe` block here would be an accidental escape rather than a needed bridge.
#![forbid(unsafe_code)]

/// What:
///     `compare_playback_cost` is the shared measurement helper module.
///     It holds the turn rotation between candidate and two control copies,
///     the overlap check that extends a sample when controls disagree,
///     and the comparison functions tests call to record failures.
///     Its sibling `compare_playback_cost_tests` tests that helper with synthetic clock readings.
/// Why:
///     Every codec comparison must take turns and judge the median against both controls,
///     and keeping that logic in one module prevents each format test from inventing its own timing rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import "./compare_playback_cost.ts"; // tests only
/// ```
#[cfg(test)]
mod compare_playback_cost;

/// What:
///     `previous_player` is the module that runs the pre-port player's Symphonia and C Opus path
///     on the same bytes as the shared reader.
///     Its sibling `mp4_original_aac` is a codec-only upstream control for MP4 samples.
/// Why:
///     D203 requires each new path to match the player that shipped before it on identical inputs,
///     so the old path must remain available as a control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import "./previous_player"; // tests only
/// ```
#[cfg(test)]
mod previous_player;

/// What:
///     `playback_tests` is the module that checks shared-reader playback starts and whole-file drains
///     against the previous player for ordinary formats.
/// Why:
///     First sound and complete playback are separate requirements,
///     and this module runs both through the shared comparison helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import "./playback_tests"; // tests only
/// ```
#[cfg(test)]
mod playback_tests;

/// What:
///     `mp4_clock_tests` is the module that compares MP4 packet timing and edited ranges
///     with every packet from the player's pinned Symphonia fork.
/// Why:
///     The shared MP4 clock must reproduce the previous player's trims and timestamps
///     before its speed can be compared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import "./mp4_clock_tests"; // tests only
/// ```
#[cfg(test)]
mod mp4_clock_tests;

/// What:
///     `mp4_speed_tests` is the module that measures MP4 container work separately from decoding
///     and compares decoded playback with the previous player.
/// Why:
///     Isolating the container probe from codec cost shows which side changed when a ratio moves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import "./mp4_speed_tests"; // tests only
/// ```
#[cfg(test)]
mod mp4_speed_tests;

/// What:
///     `mp3_speed_tests` is the shared check module for formats whose timing has one tick per frame.
///     It compares first sound,
///     whole playback and seeks against two previous-player arms,
///     and verifies the output samples before timing.
///     Its siblings `aiff_speed_tests`,
///     `adpcm_speed_tests` and `elementary_speed_tests` reuse its `check`.
/// Why:
///     MP3,
///     WAVE ADPCM,
///     AIFF and raw elementary streams all share the same take-turn harness and selection rules,
///     so one check implementation keeps their gates comparable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import "./mp3_speed_tests"; // tests only
/// ```
#[cfg(test)]
mod mp3_speed_tests;

/// What:
///     `vorbis_speed_tests` is the module that compares the Vorbis reader's startup,
///     complete drain and repeated seeks with the previous player.
/// Why:
///     Vorbis has its own packet reconstruction and seek time,
///     and D203 requires that path to meet its own control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import "./vorbis_speed_tests"; // tests only
/// ```
#[cfg(test)]
mod vorbis_speed_tests;

/// What:
///     `matroska_tests` is the module that compares Matroska startup,
///     whole-file playback and actual seeks with the previous player.
/// Why:
///     A Matroska file may contain several tracks and audio codecs,
///     so its timing and seek controls need their own test module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import "./matroska_tests"; // tests only
/// ```
#[cfg(test)]
mod matroska_tests;

/// What:
///     `previous_seek` is the module holding the previous player's seek control,
///     its retained track and its packet-to-place trimming.
///     Its sibling `previous_seek_he_aac` is the HE-AAC seek comparator that reuses this code.
/// Why:
///     The previous player's exact seek history and pre-roll rules must be reproduced
///     so the shared player's seeks are compared against the same audible place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import "./previous_seek.ts"; // tests only
/// ```
#[cfg(test)]
mod previous_seek;

/// What:
///     `alac_speed_tests` is the module that compares the integrated Apple Lossless route
///     with the previous player for startup,
///     sustained playback and seeking.
/// Why:
///     ALAC is packet-based lossless audio whose seek and decoding costs differ from MP3 or Opus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import "./alac_speed_tests"; // tests only
/// ```
#[cfg(test)]
mod alac_speed_tests;

/// What:
///     `adpcm_speed_tests` is the module that compares WAVE ADPCM startup,
///     continuous playback and first samples after a seek with the previous player.
/// Why:
///     WAVE ADPCM uses a predictor whose integer results must match exactly before its timing is compared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import "./adpcm_speed_tests"; // tests only
/// ```
#[cfg(test)]
mod adpcm_speed_tests;

/// What:
///     `aiff_speed_tests` is the module that builds AIFF and AIFF-C fixtures and compares them
///     with the previous player,
///     including the G.711 codecs shared with WAVE.
///     Its sibling `aiff_stream_speed` holds the held-file first-sound and peak-scan comparison.
/// Why:
///     AIFF carries signed,
///     floating-point and companded PCM,
///     and each needs its own sample and speed check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import "./aiff_speed_tests.ts"; // tests only
/// ```
#[cfg(test)]
mod aiff_speed_tests;

/// What:
///     `mp4_held_speed_tests` is the module that compares the previous and shared players
///     on identical ALAC packet bytes held in memory.
/// Why:
///     Held input follows a different read path than a complete file,
///     and its first-sound,
///     full-playback,
///     seek and peak costs each need a gate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import "./mp4_held_speed_tests"; // tests only
/// ```
#[cfg(test)]
mod mp4_held_speed_tests;

/// What:
///     `elementary_speed_tests` is the module that compares raw AAC and MPEG Layer I and II with the previous player.
///     It also declares its metadata timing sibling `elementary_metadata_speed`.
/// Why:
///     Elementary streams have no container samples,
///     so their playback and duration reads need their own controls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import "./elementary_speed_tests"; // tests only
/// ```
#[cfg(test)]
mod elementary_speed_tests;

/// What:
///     `previous_clock` is the module holding the previous player's timestamp conversion helpers
///     and declaring the `previous_picture` header-probe control.
/// Why:
///     Matroska and other previous-player controls convert ticks to frames with the same time-base rules,
///     and this module keeps those conversions shared beside the picture probe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import "./previous_clock.ts"; // tests only
/// ```
#[cfg(test)]
mod previous_clock;

/// What:
///     `prefix_speed_tests` is the module that compares prefixed audio files with the previous player,
///     including metadata and padding before the real stream.
/// Why:
///     Probe prefix discovery adds work before the first FLAC packet,
///     and that startup path needs its own speed gate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import "./prefix_speed_tests"; // tests only
/// ```
#[cfg(test)]
mod prefix_speed_tests;

/// What:
///     `ogg_flac_speed_tests` is the module that compares Ogg FLAC startup,
///     playback and seeks with the previous player,
///     including Ogg CRC checks and packet assembly.
/// Why:
///     Ogg's page checksums and packet assembly add work around the FLAC decoder that the raw FLAC test does not cover.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import "./ogg_flac_speed_tests"; // tests only
/// ```
#[cfg(test)]
mod ogg_flac_speed_tests;

/// What:
///     `mp4_audio_speed_tests` compares compressed and PCM QuickTime and MP4 on first sound,
///     whole playback,
///     seek and streaming peak against the previous player.
/// Why:
///     MP4 audio may be AAC,
///     ALAC or PCM in several sample layouts,
///     and each phase has its own requirement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import "./mp4_audio_speed_tests"; // tests only
/// ```
#[cfg(test)]
mod mp4_audio_speed_tests;

/// What:
///     `caf_speed_tests` is the module that compares all CAF coding paths,
///     including variable-size Apple Lossless packets,
///     with the previous player.
/// Why:
///     CAF shares codecs with other containers but has its own packet table and variable-size framing,
///     so its routes need separate sample and timing checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import "./caf_speed_tests"; // tests only
/// ```
#[cfg(test)]
mod caf_speed_tests;

/// What:
///     `pcm_speed_tests` holds uncompressed PCM conversion to a small multiple of copying its result block.
/// Why:
///     Container read time can hide a slow converter,
///     so this gate times the shared PCM source directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import "./pcm_speed_tests"; // tests only
/// ```
#[cfg(test)]
mod pcm_speed_tests;
