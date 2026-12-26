//! Which files the background sweeps of one controller have taken,
//! so that each file is read once.
//!
//! A newer sweep takes over from an earlier one:
//! the earlier one takes no further track,
//! and what it has in hand is finished,
//! is reported under the newer generation,
//! and is not read again.

/// Import the hash map of the standard library.
/// What:
///     `HashMap` is the standard key to value table.
/// It is TS's `Map`.
/// Why:
///     Each taken file is looked up by its fingerprint.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: new Map<bigint, Taken>()
/// ```
use std::collections::HashMap;
/// Import the lock of the standard library.
/// What:
///     `Mutex<T>` wraps a value so that only one thread at a time can touch it.
/// Why:
///     Workers of several sweeps share the one table.
/// A lock is needed because
///     "is it taken,
/// and if not take it" is one step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: JavaScript runs one piece of code at a time.
/// ```
use std::sync::Mutex;
/// Import the shared number that needs no lock.
/// What:
///     `AtomicU64` is an unsigned 64 bit number that threads read and write safely;
///     `Ordering` says how those reads and writes are ordered against other memory.
/// Why:
///     Every worker asks between two tracks which sweep is the newest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: let newest = 0;
/// ```
use std::sync::atomic::{
    AtomicU64,
    Ordering,
};

/// Import the measured level of one file.
/// What:
///     `Decision` is the small record a finished measurement gives (peak,
/// gain,
/// kind).
/// Why:
///     A newer sweep reports a finished file from this record instead of reading it again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Decision } from 'truepeak-core';
/// ```
use truepeak_core::Decision;

/// Where one taken file stands.
#[derive(Clone, Copy)]
pub(super) enum Taken {
    /// A worker is reading it now.
    InHand,
    /// It was measured,
    /// and `told` is the newest sweep generation the window has heard it under.
    Measured {
        /// What the measurement gave.
        decision: Decision,
        /// Sweep generation of the last report.
        told: u64,
    },
}

/// What a sweep does with a file it wants.
pub(crate) enum Claim {
    /// Nobody has it:
    /// this worker reads it.
    Read,
    /// Another worker has it,
    /// or this generation was already told:
    /// nothing to do.
    Leave,
    /// It was measured under an earlier generation:
    /// report it,
    /// without reading.
    /// The measured level to report.
    Report(
        /// The value this variant carries.
        Decision,
    ),
}

/// The files taken by the sweeps of one controller,
/// and which sweep is the newest.
#[derive(Default)]
pub(crate) struct TracksTaken {
    /// Generation of the newest sweep started.
    newest: AtomicU64,
    /// Fingerprint to state.
    /// One lock,
    /// held for one table step and never across a read of the drive.
    pub(super) files: Mutex<HashMap<u64, Taken>>,
}

/// The steps on the table.
impl TracksTaken {
    /// Records that a sweep of `generation` starts.
    /// An older number never lowers the newest.
    pub(crate) fn sweep_starts(
        &self,
        generation: u64,
    ) {
        // What:     `fetch_max` stores the larger of the old and new number in one step.
        // Why:      A refresh sweep that starts late must not take over from a newer load.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // newest = Math.max(newest, generation);
        // ```
        self.newest.fetch_max(generation, Ordering::AcqRel);
    }

    /// The generation reports are tagged with,
    /// so that what an earlier sweep finishes still counts.
    pub(crate) fn newest(&self) -> u64 {
        // Read the newest generation; no `;` below means it is the return value.
        return self.newest.load(Ordering::Acquire);
    }

    /// True when a newer sweep took over from the sweep of `generation`.
    pub(crate) fn taken_over(
        &self,
        generation: u64,
    ) -> bool {
        return self.newest() > generation;
    }

    /// Takes a fingerprint for a sweep of `generation`,
    /// or says why it must not be read.
    pub(crate) fn claim(
        &self,
        key: u64,
        generation: u64,
    ) -> Claim {
        // What:     lock the table, recovering it if a thread panicked while holding it.
        //           `&self.files` lends the lock; `mut` lets this function change the table.
        // Why:      Look and take must be one step.
        let mut files = crate::mutex_poison_recovery::lock_recovering_from_poison(&self.files);
        // What:     `match` on `Option`: `None` (not in the table) or `Some(state)`.
        //           `.copied()` gives the value itself instead of a borrow of it.
        // Why:      Each state has its own answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const state = files.get(key);
        // ```
        match files.get(&key).copied() {
            None => {
                files.insert(key, Taken::InHand);
                return Claim::Read;
            }
            Some(Taken::InHand) => return Claim::Leave,
            Some(Taken::Measured {
                decision,
                told,
            }) => {
                if told >= generation {
                    return Claim::Leave;
                }
                files.insert(
                    key,
                    Taken::Measured {
                        decision,
                        told: generation,
                    },
                );
                return Claim::Report(decision);
            }
        }
    }

    /// Records a finished measurement and returns the generation to report it under.
    pub(crate) fn measured(
        &self,
        key: u64,
        decision: Decision,
    ) -> u64 {
        let mut files = crate::mutex_poison_recovery::lock_recovering_from_poison(&self.files);
        let told = self.newest();
        files.insert(
            key,
            Taken::Measured {
                decision,
                told,
            },
        );
        return told;
    }

    /// Gives a fingerprint back after a failed read,
    /// so a later sweep tries again.
    pub(crate) fn release(
        &self,
        key: u64,
    ) {
        let mut files = crate::mutex_poison_recovery::lock_recovering_from_poison(&self.files);
        files.remove(&key);
    }
}
