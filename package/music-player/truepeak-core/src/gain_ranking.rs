//! Decision-kind ranking for the in-memory gain table shared by both apps.
//!
//! What:
//! `GainRanking` stores the decision kind of each table entry and the levels recorded
//! from the music folder,
//! so a whole measurement beats an estimate and a file level
//! survives a missing or weaker private-cache decision.
//! Why:
//! both players fill one table from the encrypted cache and the music folder file;
//! keeping the ordering here makes the two apps agree.

/// Import the map holding per-track ranks and music-folder levels.
use std::collections::HashMap;
/// Import the shared table writer,
/// key and decision kind.
use crate::{
    DecisionKind,
    GainsOfTracksHeldInMemory,
    TrackGainKey,
};

/// Rank a decision kind so a whole measurement beats an estimate.
pub fn gain_kind_rank(kind: DecisionKind) -> u8 {
    return match kind {
        DecisionKind::ProbeEstimate => 1,
        DecisionKind::ShortFullScan => 2,
        DecisionKind::FullScanExact => 3,
    };
}

/// Per-track decision ranks and music-folder levels kept beside the gain table.
pub struct GainRanking {
    /// Decision kind of each table entry.
    gain_ranks: HashMap<TrackGainKey, DecisionKind>,
    /// Levels recorded from the music folder,
    /// kept across cache clears and weaker decisions.
    music_folder_gains: HashMap<TrackGainKey, (f32, DecisionKind)>,
    /// Whether each held table entry came from the music folder rather than the private cache.
    entry_from_music_folder: HashMap<TrackGainKey, bool>,
}

/// Default construction of the empty ranking state.
impl Default for GainRanking {
    /// Build the empty ranking state through the named constructor.
    fn default() -> GainRanking {
        return Self::new();
    }
}

/// Gain-table ranking methods.
impl GainRanking {
    /// Build the empty ranking state.
    pub fn new() -> GainRanking {
        return GainRanking {
            gain_ranks: HashMap::new(),
            music_folder_gains: HashMap::new(),
            entry_from_music_folder: HashMap::new(),
        };
    }

    /// Store one gain with its decision kind,
    /// ranking a whole measurement before an estimate.
    pub fn record(
        &mut self,
        gains: &mut GainsOfTracksHeldInMemory,
        key: TrackGainKey,
        gain: f32,
        kind: DecisionKind,
        from_music_folder: bool,
    ) {
        if from_music_folder {
            self.music_folder_gains.insert(key, (gain, kind));
        }
        if let Some(existing) = self.gain_ranks.get(&key)
            && gain_kind_rank(*existing) > gain_kind_rank(kind)
        {
            return;
        }
        self.gain_ranks.insert(key, kind);
        self.entry_from_music_folder.insert(key, from_music_folder);
        gains.record(key, gain);
    }

    /// Drop one track's rank and music-folder level and remove its table entry.
    pub fn forget(
        &mut self,
        gains: &mut GainsOfTracksHeldInMemory,
        key: TrackGainKey,
    ) {
        self.gain_ranks.remove(&key);
        self.music_folder_gains.remove(&key);
        self.entry_from_music_folder.remove(&key);
        gains.remove(key);
    }

    /// Repopulate music-folder levels after the table was cleared.
    pub fn restore_after_clear(
        &mut self,
        gains: &mut GainsOfTracksHeldInMemory,
    ) {
        self.gain_ranks.clear();
        self.entry_from_music_folder.clear();
        for (key, (gain, kind)) in &self.music_folder_gains {
            self.gain_ranks.insert(*key, *kind);
            self.entry_from_music_folder.insert(*key, true);
            gains.record(*key, *gain);
        }
    }

    /// Say whether a missing private-cache decision must keep the file's level.
    pub fn keeps_missing_decision(&self, key: TrackGainKey) -> bool {
        return self.music_folder_gains.contains_key(&key);
    }

    /// Remove a table entry whose private-cache decision is missing.
    pub fn remove_missing(
        &mut self,
        gains: &mut GainsOfTracksHeldInMemory,
        key: TrackGainKey,
    ) {
        self.gain_ranks.remove(&key);
        self.entry_from_music_folder.remove(&key);
        gains.remove(key);
    }

    /// Say whether a held table entry came from the music folder,
    /// so a private-cache fill may still compare its own decision.
    pub fn entry_from_music_folder(&self, key: TrackGainKey) -> bool {
        return self.entry_from_music_folder.get(&key).copied().unwrap_or(false);
    }

    /// Read a track's file level when one was recorded.
    pub fn music_folder_level(&self, key: TrackGainKey) -> Option<(f32, DecisionKind)> {
        return self.music_folder_gains.get(&key).copied();
    }
}
