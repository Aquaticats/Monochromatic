//! Music-folder level recording on the Android cache actor.
//!
//! What:
//! `ActorState::record_music_folder_levels` stores levels read from the music folder's
//! facts file in the shared gain table,
//! ranked with the private cache's decisions.
//! Why:
//! a library whose levels stand in the file has them without waiting for the keystore,
//! and a whole measurement still beats an estimate.

/// Import the decision kind and key helper from `truepeak-core`.
use truepeak_core::{
    DecisionKind,
    track_gain_key,
};

/// Import the actor state these operations extend.
use crate::service_actor::ActorState;

/// One level from the music folder facts file.
pub(crate) struct MusicFolderLevel {
    /// Track address the level belongs to.
    pub(crate) uri: String,
    /// Normalization gain.
    pub(crate) gain: f32,
    /// Whether the level was a whole measurement or an estimate.
    pub(crate) kind: DecisionKind,
}

/// Music-folder level recording on the actor thread.
impl ActorState {
    /// Record every level read from the music folder file.
    pub(crate) fn record_music_folder_levels(
        &mut self,
        levels: &[MusicFolderLevel],
    ) {
        for level in levels {
            self.gain_ranking.record(
                &mut self.gain_table,
                track_gain_key(&level.uri),
                level.gain,
                level.kind,
                true,
            );
        }
    }

    /// Drop every changed track's music-folder level from the table and its ranking memory.
    pub(crate) fn forget_music_folder_levels(
        &mut self,
        uris: &[String],
    ) {
        for uri in uris {
            self.gain_ranking
                .forget(&mut self.gain_table, track_gain_key(uri));
        }
    }
}
