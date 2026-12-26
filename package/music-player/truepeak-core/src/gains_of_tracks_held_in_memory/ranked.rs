//! What is known of one track beside its gain:
//! how the gain was measured,
//! and the music folder's own level.
//!
//! All of it lives in the table's entry,
//! so it is bounded by the table and leaves with the entry.
//! Four bits of the stored key hold it (`parts::STATE_BITS`),
//! so an entry stays twelve bytes.
//! Only a folder level that differs from the held gain needs room of its own,
//! in `folder_levels_behind`,
//! which gets only the room the entries leave free.

/// Import the lookup of one key's entry.
use super::parts::find_existing_entry;

/// Import the stored entry and the helpers that split a stored key into key and state.
use super::parts::{
    GainEntry,
    bare_key,
    tagged_key,
};

/// Import the table this file adds methods to.
use super::{
    GainsOfTracksHeldInMemory,
    TrackGainKey,
};

/// Import the decision kind and the order of the kinds.
use crate::{
    DecisionKind,
    gain_ranking::gain_kind_rank,
};

/// The two state bits holding the rank of the held gain's kind,
/// zero for a gain stored without a kind.
const RANK: u8 = 0b0011;

/// The two state bits saying what the music folder says about the track.
const FOLDER: u8 = 0b1100;

/// The music folder gave no level.
const NO_FOLDER_LEVEL: u8 = 0b0000;

/// The held gain is the music folder's level.
const HELD_IS_FOLDER_LEVEL: u8 = 0b0100;

/// The held gain is the private cache's,
/// and the folder's level has the same gain and kind.
const FOLDER_LEVEL_IS_THE_SAME: u8 = 0b1000;

/// The held gain is the private cache's,
/// and the folder's level differs.
const FOLDER_LEVEL_IS_BEHIND: u8 = 0b1100;

/// How many entries' room one remembered differing folder level is charged.
const ROOM_OF_A_LEVEL_BEHIND: usize = 2;

/// The kind whose rank is `rank`.
fn kind_of_rank(rank: u8) -> DecisionKind {
    return match rank {
        1 => DecisionKind::ProbeEstimate,
        2 => DecisionKind::ShortFullScan,
        // Only the three ranks of `gain_kind_rank` are ever stored beside a folder level.
        _ => DecisionKind::FullScanExact,
    };
}

/// Ranked writes and reads of what is known of a track.
impl GainsOfTracksHeldInMemory {
    /// What:
    ///     `record_ranked` stores a gain with the way it was measured and where it came from.
    ///     A gain of a lower rank than the held one does not replace it.
    ///     `Option<T>` (sibling:
    ///     a sentinel value) says whether the track has an entry at all.
    /// Why:
    ///     A track whose entry left the table has no rank left,
    ///     so any level that comes back for it is taken.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// recordRanked(key: Key, gain: number, kind: Kind, fromFolder: boolean): void
    /// ```
    pub(crate) fn record_ranked(
        &mut self,
        key: TrackGainKey,
        gain: f32,
        kind: DecisionKind,
        from_music_folder: bool,
    ) {
        let bare: TrackGainKey = bare_key(key);
        let rank: u8 = gain_kind_rank(kind);
        let old: Option<GainEntry> = self.held_entry(bare);
        let mut folder: Option<(f32, DecisionKind)> = self.music_folder_level(bare);
        // What:     `if let ... && ...` runs the block only for a present entry of a higher rank.
        // Why:      A better gain stays held; only what the folder says may change.
        if let Some(entry) = old
            && entry.state() & RANK > rank
        {
            // A private-cache answer changes nothing, and a folder level already held stays the better one.
            if !from_music_folder || entry.state() & FOLDER == HELD_IS_FOLDER_LEVEL {
                return;
            }
            self.store(bare, entry.gain, entry.state() & RANK, Some((gain, kind)));
            return;
        }
        if from_music_folder {
            // What:     `put` writes the entry, evicting or refusing at the bound.
            // Why:      The folder's level is the held one, so nothing differs from it.
            self.put(tagged_key(bare, rank | HELD_IS_FOLDER_LEVEL), gain);
            self.folder_levels_behind.remove(&bare);
            self.trim_folder_levels_behind();
            return;
        }
        // A private-cache gain keeps the folder level it takes over from.
        folder = folder.filter(|_level| return old.is_some());
        self.store(bare, gain, rank, folder);
    }

    /// Store a private-cache gain and,
    /// beside it,
    /// what the folder says.
    fn store(
        &mut self,
        bare: TrackGainKey,
        gain: f32,
        rank: u8,
        folder: Option<(f32, DecisionKind)>,
    ) {
        // What:     `match` picks the folder bits for the three cases of `Option` with a guard.
        //           `to_bits` compares two floats by their exact bits.
        // Why:      Only a differing level needs to be remembered apart.
        let folder_bits: u8 = match folder {
            None => NO_FOLDER_LEVEL,
            Some((level, kind))
                if level.to_bits() == gain.to_bits() && gain_kind_rank(kind) == rank =>
            {
                FOLDER_LEVEL_IS_THE_SAME
            }
            Some(_) => FOLDER_LEVEL_IS_BEHIND,
        };
        self.put(tagged_key(bare, rank | folder_bits), gain);
        match folder {
            Some(level)
                if folder_bits == FOLDER_LEVEL_IS_BEHIND && self.held_entry(bare).is_some() =>
            {
                self.folder_levels_behind.insert(bare, level);
            }
            _ => {
                self.folder_levels_behind.remove(&bare);
            }
        }
        self.trim_folder_levels_behind();
    }

    /// The stored entry of a track,
    /// if the table holds one.
    fn held_entry(
        &self,
        key: TrackGainKey,
    ) -> Option<GainEntry> {
        // What:     `load()` borrows the current snapshot; `?` returns `None` for an absent key.
        let snapshot = self.shared.snapshot.load();
        let (part, entry) = find_existing_entry(&snapshot.parts, bare_key(key))?;
        return Some(snapshot.parts[part].entries[entry]);
    }

    /// What the music folder said about a track the table holds.
    pub(crate) fn music_folder_level(
        &self,
        key: TrackGainKey,
    ) -> Option<(f32, DecisionKind)> {
        let entry: GainEntry = self.held_entry(key)?;
        return match entry.state() & FOLDER {
            HELD_IS_FOLDER_LEVEL | FOLDER_LEVEL_IS_THE_SAME => {
                Some((entry.gain, kind_of_rank(entry.state() & RANK)))
            }
            // What:     `.get(..).copied()` copies the remembered pair out of the map, if it is still there.
            FOLDER_LEVEL_IS_BEHIND => self.folder_levels_behind.get(&bare_key(key)).copied(),
            _ => None,
        };
    }

    /// Say whether the music folder gave a level for a track the table holds.
    pub(crate) fn has_music_folder_level(
        &self,
        key: TrackGainKey,
    ) -> bool {
        return self
            .held_entry(key)
            .is_some_and(|entry| return entry.state() & FOLDER != NO_FOLDER_LEVEL);
    }

    /// Say whether the held gain of a track is the music folder's.
    pub(crate) fn held_is_music_folder_level(
        &self,
        key: TrackGainKey,
    ) -> bool {
        return self
            .held_entry(key)
            .is_some_and(|entry| return entry.state() & FOLDER == HELD_IS_FOLDER_LEVEL);
    }

    /// Give up remembered differing levels until they fit the room the entries leave free.
    pub(super) fn trim_folder_levels_behind(&mut self) {
        let snapshot = self.shared.snapshot.load();
        // What:     `saturating_sub` stops at zero instead of wrapping around.
        let free: usize = snapshot.max_entries.saturating_sub(snapshot.entry_count);
        while self.folder_levels_behind.len() * ROOM_OF_A_LEVEL_BEHIND > free {
            self.folder_levels_behind.pop_first();
        }
    }

    /// The entries that survive a clear:
    /// those the music folder gave a level,
    /// holding that level.
    pub(super) fn entries_of_folder_levels(&self) -> Vec<GainEntry> {
        let snapshot = self.shared.snapshot.load();
        let mut survivors: Vec<GainEntry> = Vec::new();
        // What:     `.iter().flat_map(..)` walks every entry of every part in key order.
        for entry in snapshot
            .parts
            .iter()
            .flat_map(|part| return part.entries.iter())
        {
            if let Some((gain, kind)) = self.music_folder_level(entry.key()) {
                let state: u8 = gain_kind_rank(kind) | HELD_IS_FOLDER_LEVEL;
                survivors.push(GainEntry {
                    tagged_key: tagged_key(entry.key(), state),
                    gain,
                });
            }
        }
        return survivors;
    }
}
