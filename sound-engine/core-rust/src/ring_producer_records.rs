//! The plain records the ring producer keeps and hands back:
//! the staged next song,
//! the song that became audible,
//! and what one push did.
//!
//! What:
//! `StagedSong` is the next song opened behind the audible one,
//! `AudibleNext` is that song once the boundary was crossed,
//! and `RingPush` is how many samples went into the ring and whether it is full.
//! Why:
//! These are data only;
//! the crate names no file,
//! no list and no song,
//! so a song is one `u64` ticket the player chose.

/// What:
///     `use truepeak_core::LateGainChange;` brings the level movement state the staged record keeps.
/// Why:
///     A seek back to the audible track restores its very own movement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { LateGainChange } from "truepeak-core";
/// ```
use truepeak_core::LateGainChange;

/// What:
///     `use crate::audio_spec::AudioSpec;` brings the format of a decoded stream from this crate.
/// Why:
///     The staged record and the audible notice report rate,
///     channels and length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AudioSpec } from "./audio_spec";
/// ```
use crate::audio_spec::AudioSpec;

/// What:
///     `struct StagedSong` is the next song that was opened while the previous one still sounds.
///  `song: u64` is an opaque ticket the player chose
///  (not `usize`/`u32`:
///     the player owns its range and only hands it back);
///  the other fields are the formats and the previous level state.
/// Why:
///     The crate knows no songs and no paths,
///     so a song is one number and the rest stays here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StagedSong = { song: number; spec: AudioSpec; previousSpec: AudioSpec; previousGainChange: LateGainChange };
/// ```
pub struct StagedSong {
    /// What:
    ///     `song: u64` is the player's opaque number for the staged next song.
    /// Why:
    ///     The player matches it against its queue when the next song becomes audible.
    pub song: u64,
    /// What:
    ///     `spec: AudioSpec` is the staged song's rate,
    ///     channels and length.
    /// Why:
    ///     The player announces the track's length when it becomes audible.
    pub spec: AudioSpec,
    /// What:
    ///     `previous_spec: AudioSpec` is the format of the still-audible track.
    /// Why:
    ///     A seek in the last second asks the audible track's length for the seek bar.
    pub previous_spec: AudioSpec,
    /// What:
    ///     `previous_gain_change: LateGainChange` is the audible track's level state when the next one was staged.
    /// Why:
    ///     A seek back to the audible track continues its level from where it was.
    pub previous_gain_change: LateGainChange,
}

/// What:
///     `pub struct AudibleNext` is what the part tells the player when the staged song became audible.
///  `song: u64` is the opaque ticket;
///  `spec: AudioSpec` is its format.
/// Why:
///     The player moves its queue and announces the name and length,
///     which only it knows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AudibleNext = { song: number; spec: AudioSpec };
/// ```
pub struct AudibleNext {
    /// What:
    ///     `pub song: u64` is the opaque ticket the player staged.
    /// Why:
    ///     The player resolves the number back to its song.
    pub song: u64,
    /// What:
    ///     `pub spec: AudioSpec` is the format now audible.
    /// Why:
    ///     The player announces the track's duration.
    pub spec: AudioSpec,
}

/// What:
///     `pub struct RingPush` is what one push call did.
///  `pushed_samples: usize` is how many samples the ring accepted
///  (`usize` because ring methods count in memory indices,
///     not `u32`/`u64`);
///  `ring_is_full: bool` says the ring took no more.
/// Why:
///     The player records the pushed frames in the clock and drops a heard-first sign when the ring is full.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RingPush = { pushedSamples: number; ringIsFull: boolean };
/// ```
pub struct RingPush {
    /// What:
    ///     `pub pushed_samples: usize` is how many samples went into the ring.
    /// Why:
    ///     The player counts them as pushed frames in its clock.
    pub pushed_samples: usize,
    /// What:
    ///     `pub ring_is_full: bool` is true when samples stay waiting.
    /// Why:
    ///     The player clears its heard-until-sound sign while the ring is full.
    pub ring_is_full: bool,
}
