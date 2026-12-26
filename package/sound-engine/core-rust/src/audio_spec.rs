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
//! and the shared true-peak crate already defines the same three fields
//! (`package/music-player/truepeak-core/src/source.rs`),
//! so this crate hands that one type on instead of copying it.

/// What:
///     `pub use truepeak_core::AudioSpec;` hands on the stream descriptor from the shared true-peak crate.
///  `pub use` re-exports another crate's public type,
///  so callers keep writing `monochromatic_sound_engine::AudioSpec`.
/// Why:
///       The ring producer and the desktop player's decoders report one type,
///  so a format passes between them without a conversion.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type { AudioSpec } from "truepeak-core";
/// ```
pub use truepeak_core::AudioSpec;
