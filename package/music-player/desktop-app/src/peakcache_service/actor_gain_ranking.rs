//! Decision-kind ranking for the peak-cache actor's in-memory gain table.
//!
//! What:
//! `GainRanking` stores the decision kind of each table entry and the levels recorded
//! from the music folder so a whole measurement beats an estimate and a file level
//! survives a missing or weaker private-cache decision.
//! Why:
//! the table must keep the best level for a track while the music-folder file and
//! the private cache fill it from two sources.

/// Import the borrowed track path key type.
use std::path::Path;
/// Import the shared table writer,
/// key,
/// decision kind and ranking.
use truepeak_core::{
    DecisionKind,
    GainsOfTracksHeldInMemory,
    TrackGainKey,
    gain_ranking::GainRanking as CoreGainRanking,
};
/// Import the table key derivation shared with the gain-table module.
use super::actor_gains::key_of_path;
/// Import the actor state these methods extend.
use super::actor::ActorState;

/// Per-track decision ranks and music-folder levels kept beside the gain table.
pub(super) struct GainRanking {
    /// The shared ranking state over the table's eight-byte keys.
    inner: CoreGainRanking,
}

/// Gain-table ranking methods.
impl GainRanking {
    /// Build the empty ranking state.
    pub(super) fn new() -> GainRanking {
        return GainRanking {
            inner: CoreGainRanking::new(),
        };
    }

    /// Store one gain with its decision kind,
    /// ranking a whole measurement before an estimate.
    pub(super) fn record(
        &mut self,
        gains: &mut GainsOfTracksHeldInMemory,
        path: &Path,
        gain: f32,
        kind: DecisionKind,
        from_music_folder: bool,
    ) {
        self.inner.record(gains, key_of_path(path), gain, kind, from_music_folder);
    }

    /// Drop one track's rank and music-folder level and remove its table entry.
    pub(super) fn forget(
        &mut self,
        gains: &mut GainsOfTracksHeldInMemory,
        path: &Path,
    ) {
        self.inner.forget(gains, key_of_path(path));
    }

    /// Repopulate music-folder levels after the table was cleared.
    pub(super) fn restore_after_clear(
        &mut self,
        gains: &mut GainsOfTracksHeldInMemory,
    ) {
        self.inner.restore_after_clear(gains);
    }

    /// Say whether a missing private-cache decision must keep the file's level.
    pub(super) fn keeps_missing_decision(&self, key: TrackGainKey) -> bool {
        return self.inner.keeps_missing_decision(key);
    }

    /// Remove a table entry whose private-cache decision is missing.
    pub(super) fn remove_missing(
        &mut self,
        gains: &mut GainsOfTracksHeldInMemory,
        key: TrackGainKey,
    ) {
        self.inner.remove_missing(gains, key);
    }
}

/// ActorState gain methods that route through the decision ranking.
impl ActorState {
    /// Store one new measurement in the table.
    #[cfg(test)]
    pub(super) fn record_measured_gain(
        &mut self,
        path: &Path,
        gain: f32,
    ) {
        self.gain_ranking.record(
            &mut self.gains,
            path,
            gain,
            DecisionKind::FullScanExact,
            false,
        );
    }

    /// Record one level read from the music folder file.
    pub(super) fn record_music_folder_gain(
        &mut self,
        path: &Path,
        gain: f32,
        kind: DecisionKind,
    ) {
        self.gain_ranking.record(&mut self.gains, path, gain, kind, true);
    }
}
