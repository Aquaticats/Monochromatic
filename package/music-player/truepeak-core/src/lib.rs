//! Shared true-peak core for the desktop and Android music players.
//!
//! "True peak" (a.k.a.
//!  inter-sample peak) is the highest level the analog waveform
//! reaches AFTER a DAC reconstructs it between the stored samples;
//!  it can sit above the largest stored sample.
//!  This crate estimates it by oversampling each channel
//! ~4x with a cubic (Catmull-Rom) interpolation and taking the largest magnitude seen,
//!  then turns that estimate into one constant per-track gain that brings the
//! track down to a -1 dBTP ceiling (never up),
//!  so playback cannot overflow the converter.
//!
//! Both flavors used to carry their own copy of this logic,
//!  with the Android copy adding an older windowing policy and a `1.26` safety factor that this crate does NOT ship.
//!  The crate owns the meter,
//!  the gain math,
//!  the decoded-audio source contract,
//!  the window-placement math,
//!  and the versioned policy identity that keys the persistent decision cache.
//!  Platform crates supply decoded audio through [`TruePeakSource`] and drive the policy;
//!  the measurement and gain rules live here.
//!
//! The probe resolver,
//!  the track fingerprint (feature `fingerprint`),
//!  and the SQLite decision cache (feature `service`) sit on top of that foundation.
//!  There is no classifier:
//!  the shipped policy is classifier-free.

/// The shared Catmull-Rom true-peak meter and its whole-buffer helper.
mod meter;

/// The decoded-audio source contract and the `AudioSpec` describing a stream.
mod source;

/// The single error type the fallible source methods return.
mod error;

/// Attenuate-only normalization gain and the dB helpers around it.
mod gain;

/// Moves a playing track's gain to a gain that arrives late at no more than one decibel per second.
mod late_gain_change;

/// Even window placement across a long track,
///  in interleaved frames.
mod window;

/// The versioned policy and the identity tuple that keys cache rows.
mod policy;

/// The per-provenance probe buckets and the track provenance signals.
mod bucketpolicy;

/// The frontier-zoom probe measuring bins beside the loudest heard so far.
mod probe;

/// The one owner of the probe's bin selection:
///  bones seeds,
///  the even pass,
///  and the neighbour climb.
mod probe_selection;

/// FLAC frame-size profiling without decoding:
///  the lossless bones channel.
mod bones;

/// Probe inputs (provenance and bones) derived from the file itself.
mod inputs;

/// The gain decision types the resolver produces.
mod decision;

/// The resolver that drives a source through the policy to a gain decision.
mod resolve;

/// The track fingerprint (the opaque cache key),
///  behind the `fingerprint` feature.
#[cfg(feature = "fingerprint")]
mod fingerprint;

/// Key,
/// ID,
/// and input derivations for the encrypted peak cache (behind `service`).
#[cfg(feature = "service")]
pub mod cache_derive;

/// Memory budget sizing for the encrypted peak cache (behind `service`).
#[cfg(feature = "service")]
pub mod cache_budget;

/// Record encoding,
/// clustering,
/// and version selection for the encrypted peak cache (behind `service`).
#[cfg(feature = "service")]
pub mod cache_record;

/// Content IDs from small header and tail reads (behind `service`).
#[cfg(feature = "service")]
pub mod cache_content;

/// Time and Opus lock records (behind `service`).
#[cfg(feature = "service")]
pub mod cache_locks;

/// Encrypted immutable segment store (behind `service`).
#[cfg(feature = "service")]
pub mod cache_store;

/// The file of appended records for the music folder cache (behind `service`).
/// What:
///     `pub mod appended_records;` declares the versioned appended-record file
///     used by both apps for track facts and listening state.
/// Why:
///     One shared implementation owns the framing,
/// checksums,
/// names and rewrite rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as appendedRecords from "./appended_records.ts";
/// ```
#[cfg(feature = "service")]
pub mod appended_records;

/// One library's cache files kept in its music folder (behind `service`).
/// What:
///     `pub mod music_folder_library;` declares the shared logic that opens the own two files,
/// takes over other devices' files,
/// writes batches,
/// notes positions and rewrites under the next number.
/// Why:
///     Both apps share one set of cache rules while each implements only the folder operations its platform allows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as musicFolderLibrary from "./music_folder_library.ts";
/// ```
#[cfg(feature = "service")]
pub mod music_folder_library;

/// The facts of one music library held in memory (behind `service`).
/// What:
///     `pub mod facts_of_a_library;` declares the module that recognizes files,
///     takes over another device's levels,
///     and says which facts records to write.
/// Why:
///     Both apps share one owner of the library facts before they read or write the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as factsOfALibrary from "./facts_of_a_library.ts";
/// ```
#[cfg(feature = "service")]
pub mod facts_of_a_library;

/// Single-generation folder-open flow for the encrypted peak cache (behind `service`).
#[cfg(feature = "service")]
pub mod cache_flow;

/// Multi-generation encrypted peak cache root handling broken keystores (behind `service`).
#[cfg(feature = "service")]
pub mod cache_library;

/// Broken-keystore notice and ask-once decisions (behind `service`).
#[cfg(feature = "service")]
pub mod cache_keystore_notices;

/// Quiet keystore retry schedule and its test clock (behind `service`).
#[cfg(feature = "service")]
pub mod cache_keystore_retry;

/// The in-memory table of measured track gains shared by both apps (behind `service`).
/// What:
///     `pub mod gains_of_tracks_held_in_memory;` declares the single-writer,
///     lock-free-read table of eight-byte track keys and four-byte gains.
/// Why:
///     A track start reads its saved gain from memory without waiting for the cache actor,
///     and both apps share this one bounded table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as gainsOfTracksHeldInMemory from "./gains_of_tracks_held_in_memory.ts";
/// ```
#[cfg(feature = "service")]
pub mod gains_of_tracks_held_in_memory;

/// Decision-kind ranking for the shared in-memory gain table (behind `service`).
#[cfg(feature = "service")]
pub mod gain_ranking;

/// Unit and integration tests for the encrypted peak cache (behind `service`).
#[cfg(all(test, feature = "service"))]
mod cache_privacy_tests;

/// What:
///     `mod cache_cap_change_test_support` attaches the shared fixture helpers for the cap-change tests.
/// Why:
///     The cap-change test files share one on-disk library fixture path under the code-line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // cache_cap_change_test_support.ts
/// ```
#[cfg(all(test, feature = "service"))]
mod cache_cap_change_test_support;

/// What:
///     `mod cache_cap_change_open_page_preload_tests` attaches the open-page and preload cap-change tests.
/// Why:
///     Those tests stay in their own sidecar under the code-line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // cache_cap_change_open_page_preload.unit.test.ts
/// ```
#[cfg(all(test, feature = "service"))]
mod cache_cap_change_open_page_preload_tests;

/// What:
///     `mod cache_cap_change_unsaved_older_locked_tests` attaches the unsaved,
///     older-generation,
///     and locked cap tests.
/// Why:
///     Those tests stay in their own sidecar under the code-line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // cache_cap_change_unsaved_older_locked.unit.test.ts
/// ```
#[cfg(all(test, feature = "service"))]
mod cache_cap_change_unsaved_older_locked_tests;

/// What:
///     `mod cache_cap_change_one_megabyte_tests` attaches the one-megabyte cap test.
/// Why:
///     The one-megabyte test stays in its own sidecar under the code-line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // cache_cap_change_one_megabyte.unit.test.ts
/// ```
#[cfg(all(test, feature = "service"))]
mod cache_cap_change_one_megabyte_tests;

/// What:
///     `mod cache_budget_tests` attaches the sidecar tests for the automatic,
///     chosen,
///     and largest caps.
/// Why:
///     The budget helper tests live beside the cache tests but stay separate from database fixtures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // cache_budget.unit.test.ts
/// ```
#[cfg(all(test, feature = "service"))]
mod cache_budget_tests;

/// Re-exports the meter type and its whole-buffer convenience function.
pub use crate::meter::{
    TruePeakMeter,
    true_peak_interleaved,
};

/// Re-exports the decoded-audio source contract and its stream descriptor.
pub use crate::source::{
    AudioSpec,
    TruePeakSource,
};

/// Re-exports the fallible-source error type.
pub use crate::error::TruePeakError;

/// Re-exports the ceiling constant and the gain and dB functions.
pub use crate::gain::{
    CEILING,
    normalization_gain,
    peak_dbtp,
    probe_estimated_peak,
};

/// Re-exports the caller-owned late gain state and its one-decibel-per-second limit.
pub use crate::late_gain_change::{
    LateGainChange,
    MAX_LEVEL_CHANGE_DB_PER_SECOND,
};

/// Re-exports the window-placement helpers.
pub use crate::window::{
    WindowPlacement,
    window_frame_starts,
};

/// Re-exports the policy type,
///  its identity tuple,
///  the shipped default policy,
///  and the decoder-stack id derivation.
pub use crate::policy::{
    CacheIdentity,
    Policy,
    default_policy,
    stack_id,
};

/// Re-exports the file-derived probe inputs (provenance and bones in one call).
pub use crate::inputs::{
    probe_inputs_from_bytes,
    probe_inputs_from_file,
};

/// Re-exports the per-provenance probe dials and the provenance signals.
pub use crate::bucketpolicy::{
    BucketProbe,
    BucketTable,
    TrackProvenance,
};

/// Re-exports the one owner of the probe's bin selection,
///  the measurement contract it asks,
///  and what one selection measured;
///  the bench sidecar replays its corpus through them.
pub use crate::probe_selection::{
    ProbeBins,
    ProbeGrid,
    ProbeSelection,
    select_probe_bins,
};

/// Re-exports the lossless bones profiling helpers,
///  the slot width they spread bytes over,
///  and their error.
pub use crate::bones::{
    BONES_SLOT_SECS,
    BonesError,
    bones_hot_bins,
    flac_bones_profile,
};

/// Re-exports the gain decision and its kind.
pub use crate::decision::{
    Decision,
    DecisionKind,
    PeakKind,
};

/// Re-exports the policy resolver,
///  its provenance-aware form,
///  and the always-exact full-scan resolver (warming upgrade).
pub use crate::resolve::{
    resolve_decision,
    resolve_decision_for,
    resolve_full_scan,
};

/// Re-exports the track fingerprint function and its domain tag,
///  behind the `fingerprint` feature.
#[cfg(feature = "fingerprint")]
pub use crate::fingerprint::{
    FINGERPRINT_DOMAIN_TAG,
    track_fingerprint,
};

/// Re-exports primary encrypted peak cache types,
/// behind the `service` feature.
#[cfg(feature = "service")]
pub use crate::cache_library::{
    Answer as KeystoreAnswer,
    Library as PrivacyCacheLibrary,
    Unlocked as PrivacyCacheUnlocked,
};

/// Re-export the outcome of a cache preload call,
/// behind the `service` feature.
/// What:
///     `PreloadOutcome` tells whether preload held every record,
///     filled the cache budget,
///     stopped at its read-size slice with more left,
///     or found the cache locked.
/// Why:
///     Callers of `Library::preload` and `Cache::preload` name the same answer type from the crate root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { PreloadOutcome } from './cache_store.ts';
/// ```
#[cfg(feature = "service")]
pub use crate::cache_store::PreloadOutcome;

/// Re-exports the broken-keystore notice decision types,
/// behind the `service` feature.
#[cfg(feature = "service")]
pub use crate::cache_keystore_notices::{
    KEYSTORE_NOTICE_DELAY,
    KeystoreNotice,
    KeystoreNoticeDecider,
    KeystoreNoticeDecision,
    KeystoreNoticeEvent,
    KeystoreScreenRows,
};

/// Re-exports the shared quiet keystore retry schedule and test clock,
/// behind the `service` feature.
#[cfg(feature = "service")]
pub use crate::cache_keystore_retry::{
    KEYSTORE_RETRY_SPACING,
    KEYSTORE_RETRY_WINDOW,
    KeystoreRetry,
    KeystoreRetryClock,
    KeystoreRetryStep,
};

/// Re-exports single-generation encrypted cache types,
/// behind the `service` feature.
#[cfg(feature = "service")]
pub use crate::cache_flow::{
    Cache as PrivacyCache,
    DEFAULT_READ_SIZE as PRIVACY_CACHE_DEFAULT_READ_SIZE,
    Listed as PrivacyCacheListed,
    Opened as PrivacyCacheOpened,
    Track as PrivacyCacheTrack,
};

/// Re-exports content ID helpers,
/// behind the `service` feature.
#[cfg(feature = "service")]
pub use crate::cache_content::{
    FileReadAt,
    Format as ContentFormat,
    ReadAt,
    content_id,
};

/// Re-exports the in-memory track-gain table,
/// its reader handle,
/// its key type,
/// and its key derivation,
/// behind the `service` feature.
/// What:
///     These names are the public surface both apps use to derive keys and read or fill gains.
/// Why:
///     Re-exporting them at the crate root matches the other service types the apps already import.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { GainsOfTracksHeldInMemory, GainsOfTracksReader, TrackGainKey, trackGainKey } from './gains_of_tracks_held_in_memory.ts';
/// ```
#[cfg(feature = "service")]
pub use crate::gains_of_tracks_held_in_memory::{
    GainsOfTracksHeldInMemory,
    GainsOfTracksReader,
    TRACK_GAIN_KEY_DOMAIN_TAG,
    TrackGainKey,
    track_gain_key,
    track_gain_key_from_bytes,
};

/// Registers the unit-test scratch root,
/// placed in the build directory instead of `/tmp`.
#[cfg(test)]
mod test_scratch;
