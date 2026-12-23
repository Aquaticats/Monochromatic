//! Decision-kind ranking for the peak-cache actor's in-memory gain table.
//!
//! What:
//! `GainRanking` stores the decision kind of each table entry and the levels recorded
//! from the music folder so a whole measurement beats an estimate and a file level
//! survives a missing or weaker private-cache decision.
//! Why:
//! the table must keep the best level for a track while the music-folder file and
//! the private cache fill it from two sources.

/// Import the map holding per-track ranks and music-folder levels.
use std::collections::HashMap;
/// Import the borrowed track path key type.
use std::path::Path;
/// Import the shared table writer,
/// key and decision kind.
use truepeak_core::{
    DecisionKind,
    GainsOfTracksHeldInMemory,
    TrackGainKey,
};
/// Import the table key derivation shared with the gain-table module.
use super::actor_gains::key_of_path;
/// Import the actor state these methods extend.
use super::actor::ActorState;

/// Rank a decision kind so a whole measurement beats an estimate.
fn gain_kind_rank(kind: DecisionKind) -> u8 {
    return match kind {
        DecisionKind::ProbeEstimate => 1,
        DecisionKind::ShortFullScan => 2,
        DecisionKind::FullScanExact => 3,
    };
}

/// Per-track decision ranks and music-folder levels kept beside the gain table.
pub(super) struct GainRanking {
    /// Decision kind of each table entry.
    gain_ranks: HashMap<TrackGainKey, DecisionKind>,
    /// Levels recorded from the music folder,
    /// kept across cache clears and weaker decisions.
    music_folder_gains: HashMap<TrackGainKey, (f32, DecisionKind)>,
}

/// Gain-table ranking methods.
impl GainRanking {
    /// Build the empty ranking state.
    pub(super) fn new() -> GainRanking {
        return GainRanking {
            gain_ranks: HashMap::new(),
            music_folder_gains: HashMap::new(),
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
        let key = key_of_path(path);
        if from_music_folder {
            self.music_folder_gains.insert(key, (gain, kind));
        }
        if let Some(existing) = self.gain_ranks.get(&key)
            && gain_kind_rank(*existing) > gain_kind_rank(kind)
        {
            return;
        }
        self.gain_ranks.insert(key, kind);
        gains.record(key, gain);
    }

    /// Drop one track's rank and music-folder level and remove its table entry.
    pub(super) fn forget(
        &mut self,
        gains: &mut GainsOfTracksHeldInMemory,
        path: &Path,
    ) {
        let key = key_of_path(path);
        self.gain_ranks.remove(&key);
        self.music_folder_gains.remove(&key);
        gains.remove(key);
    }

    /// Repopulate music-folder levels after the table was cleared.
    pub(super) fn restore_after_clear(
        &mut self,
        gains: &mut GainsOfTracksHeldInMemory,
    ) {
        self.gain_ranks.clear();
        for (key, (gain, kind)) in &self.music_folder_gains {
            self.gain_ranks.insert(*key, *kind);
            gains.record(*key, *gain);
        }
    }

    /// Say whether a missing private-cache decision must keep the file's level.
    pub(super) fn keeps_missing_decision(&self, key: TrackGainKey) -> bool {
        return self.music_folder_gains.contains_key(&key);
    }

    /// Remove a table entry whose private-cache decision is missing.
    pub(super) fn remove_missing(
        &mut self,
        gains: &mut GainsOfTracksHeldInMemory,
        key: TrackGainKey,
    ) {
        self.gain_ranks.remove(&key);
        gains.remove(key);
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
