//! The format of a decoded stream:
//! sample rate,
//! channel count and length.
//!
//! What:
//! `AudioSpec` is the descriptor a decoder reports and the ring producer,
//! the seek bar and the output all read.
//! Why:
//! It names no file,
//! no list and no song,
//! so the sound engine crate owns it and the desktop player imports it from here.
//! The struct and its comments moved from
//! `package/music-player/desktop-app/src/decode.rs`.

// What:     `#[derive(Clone, Copy, Debug)]` auto-generates three traits: `Clone` (explicit
//           duplication), `Copy` (cheap implicit bitwise copy on assignment, since every
//           field is a plain number), `Debug` (`{:?}` printing).
// Why:      `Copy` lets us return an `AudioSpec` by value freely without ownership
//           ceremony; `Debug` helps tests print mismatches.
//
// In TS you'd write (pseudocode):
// ```ts
// // no decorator; just an interface below
// ```
#[derive(Clone, Copy, Debug, PartialEq)]
/// What:
///      `pub struct AudioSpec { ... }` declares a public record describing a decoded stream's shape.
///  Fields:
///           - `rate: u32`.
///  Unsigned 32-bit integer of samples-per-second (e.g. 44100,
///             48000).
///  Siblings a reader might expect:
///  `u16` (too small for 96000/192000),
///             `u64`/`usize` (overkill),
///  `i32` (rate is never negative).
///           - `channels: u16`.
///  Channel count (1 = mono,
///  2 = stereo).
///  Siblings:
///  `u8` (would fit,
///  but `u16` is the conventional audio-API width),
///  `usize` (that's for memory indexing),
///  `u32` (more range than any real layout needs).
///           - `duration_secs: f64`.
///  Track length in seconds as a 64-bit float.
///  Sibling:
///             `f32` (too coarse for long tracks),
///  `u64` frames (the UI thinks in seconds),
///             `Duration` (we standardised on bare f64 seconds across the engine).
/// Why:
///       Callers (engine,
///  UI,
///  tests) need rate + channels to configure PipeWire and the seek/position bar's total length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AudioSpec = { rate: number; channels: number; durationSecs: number };
/// ```
pub struct AudioSpec {
    /// What:
    ///      `pub rate: u32`.
    ///  Samples per second;
    ///  see the struct comment for the type choice.
    /// Why:
    ///       PipeWire needs the native rate to set up the stream.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// rate: number;
    /// ```
    pub rate: u32,
    /// What:
    ///      `pub channels: u16`.
    ///  Channel count;
    ///  see the struct comment for the type choice.
    /// Why:
    ///       Interleaving and PipeWire layout both need the channel count.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// channels: number;
    /// ```
    pub channels: u16,
    /// What:
    ///      `pub duration_secs: f64`.
    ///  Total seconds;
    ///  see the struct comment for the type choice.
    /// Why:
    ///       The seek bar's maximum and the "x:xx / y:yy" label use it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// durationSecs: number;
    /// ```
    pub duration_secs: f64,
}
