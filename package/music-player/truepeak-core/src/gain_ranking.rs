//! Decision-kind ranking for the in-memory gain table shared by both apps.
//!
//! What:
//! `GainRanking` writes a level into the table with its decision kind and its origin,
//! so a whole measurement beats an estimate
//! and a file level survives a missing or weaker private-cache decision.
//! It keeps nothing of its own:
//! all that is known of a track is in the table's entry,
//! so it is bounded by the table and is gone when the table lets the track go.
//! Why:
//! both players fill one table from the encrypted cache and the music folder file;
//! keeping the ordering here makes the two apps agree.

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

/// What the gain table and its ranking take of memory.
#[cfg(test)]
#[path = "gain_ranking_tests.rs"]
mod tests;

/// The ranked way into the gain table.
/// It holds no state.
#[derive(Default)]
pub struct GainRanking;

/// Gain-table ranking methods.
impl GainRanking {
    /// Build the ranking.
    pub fn new() -> GainRanking {
        return GainRanking;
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
        gains.record_ranked(key, gain, kind, from_music_folder);
    }

    /// Drop everything known of one track.
    pub fn forget(
        &mut self,
        gains: &mut GainsOfTracksHeldInMemory,
        key: TrackGainKey,
    ) {
        gains.remove(key);
    }

    /// Say whether a missing private-cache decision must keep the file's level.
    pub fn keeps_missing_decision(
        &self,
        gains: &GainsOfTracksHeldInMemory,
        key: TrackGainKey,
    ) -> bool {
        return gains.has_music_folder_level(key);
    }

    /// Remove a table entry whose private-cache decision is missing.
    pub fn remove_missing(
        &mut self,
        gains: &mut GainsOfTracksHeldInMemory,
        key: TrackGainKey,
    ) {
        gains.remove(key);
    }

    /// Say whether a held table entry came from the music folder,
    /// so a private-cache fill may still compare its own decision.
    pub fn entry_from_music_folder(
        &self,
        gains: &GainsOfTracksHeldInMemory,
        key: TrackGainKey,
    ) -> bool {
        return gains.held_is_music_folder_level(key);
    }

    /// Read a track's file level when one was recorded.
    pub fn music_folder_level(
        &self,
        gains: &GainsOfTracksHeldInMemory,
        key: TrackGainKey,
    ) -> Option<(f32, DecisionKind)> {
        return gains.music_folder_level(key);
    }
}
