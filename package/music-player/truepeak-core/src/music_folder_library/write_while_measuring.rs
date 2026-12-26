//! The write of the facts file while measuring runs:
//! how large the file will be,
//! how long ago the last write was,
//! and the write itself when `when_a_write_is_due` says so.

/// Import the frame encoding,
/// so that the waiting records can be counted in bytes.
/// What:
///     `encode_frame` turns one record into the bytes the file holds for it.
/// Why:
///     The size the file will have is its size now plus the bytes of what waits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { encodeFrame } from "../appended_records";
/// ```
use crate::appended_records::encode_frame;
/// Import the enum of record kinds.
/// What:
///     `Record` wraps a fact or a listening state.
/// Why:
///     The encoder takes a `Record` and the waiting facts are bare facts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Record } from "../appended_records";
/// ```
use crate::appended_records::Record;
/// Import the clock point type.
/// What:
///     `Instant` is a point on a clock that only runs forward.
/// Why:
///     A wall clock set back would hold every write off.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: performance.now()
/// ```
use std::time::Instant;
/// Import the rule.
/// What:
///     `write_is_due` answers from a size,
/// a time passed,
/// whether the last write failed,
/// and how many levels wait.
/// Why:
///     The rule is tested without a library.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeIsDue } from "./when_a_write_is_due";
/// ```
use super::when_a_write_is_due::write_is_due;
/// Import the answer of a write.
/// What:
///     `FlushResult` lists what was written,
/// what was kept and why.
/// Why:
///     A due write answers like any other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type FlushResult } from "./types";
/// ```
use super::types::FlushResult;
/// Import the library the methods belong to.
/// What:
///     `MusicFolderLibrary` holds one opened folder.
/// Why:
///     `impl` adds methods to it from this file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MusicFolderLibrary } from "../music_folder_library";
/// ```
use super::MusicFolderLibrary;

/// What the library remembers about its facts writes,
/// to say when the next one is due.
pub(crate) struct WritePace {
    /// What:
    ///     `Box<dyn Fn() -> Instant + Send>` is any function that answers the time,
    ///     kept on the heap;
    ///     `Send` lets it move to another thread.
    /// Why:
    ///     A test hands in its own clock and waits for nothing.
    pub(crate) clock: Box<dyn Fn() -> Instant + Send>,
    /// When the last write was tried,
    /// taken when it ended,
    /// so a write that waited on a silent drive is not followed by another at once.
    pub(crate) tried_at: Option<Instant>,
    /// Whether that write failed.
    pub(crate) failed: bool,
    /// How many waiting records `waiting_bytes` covers,
    /// so that each is encoded once and not at every song.
    pub(crate) counted: usize,
    /// Bytes those records take in the file.
    pub(crate) waiting_bytes: u64,
}

/// What:
///     `impl Default` says how to make the value nobody chose anything for.
/// Why:
///     The library starts with the system's clock and no write behind it.
impl Default for WritePace {
    /// The system's clock,
    /// nothing written and nothing counted.
    fn default() -> WritePace {
        // What:     A tail expression is the return value; `Box::new(Instant::now)` puts the function in a box.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { clock: () => performance.now(), triedAt: undefined, failed: false, counted: 0, waitingBytes: 0 };
        // ```
        return WritePace {
            clock: Box::new(Instant::now),
            tried_at: None,
            failed: false,
            counted: 0,
            waiting_bytes: 0,
        };
    }
}

/// The methods that time the facts writes.
impl MusicFolderLibrary {
    /// What:
    ///     `&mut self` borrows the library to change it.
    /// Why:
    ///     Tests of both apps move time without waiting.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// setClock(clock: () => number): void
    /// ```
    pub fn set_clock(&mut self, clock: Box<dyn Fn() -> Instant + Send>) {
        self.pace.clock = clock;
    }

    /// What:
    ///     `Option<FlushResult>` is `Some(result)` when a write was made and `None` when none was due.
    /// Why:
    ///     Both apps ask after each measured song,
    ///     so that a player that is killed keeps what it measured up to the last write.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// flushFactsIfDue(): FlushResult | undefined
    /// ```
    pub fn flush_facts_if_due(&mut self) -> Option<FlushResult> {
        // What:     `is_empty` says whether nothing waits; `None` is the absent answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.pendingFacts.length === 0) return undefined;
        // ```
        if self.pending_facts.is_empty() {
            return None;
        }
        // What:     A `for` over the records not counted yet; `&self.pending_facts[from..]` lends the tail of the list.
        //           `.clone()` copies a record because the encoder takes it wrapped in a `Record`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const fact of this.pendingFacts.slice(counted)) waitingBytes += encodeFrame(fact).length;
        // ```
        for fact in &self.pending_facts[self.pace.counted..] {
            // A record that cannot be encoded fails at the write, which says so.
            if let Ok(frame) = encode_frame(&Record::Fact(fact.clone())) {
                self.pace.waiting_bytes += frame.len() as u64;
            }
        }
        self.pace.counted = self.pending_facts.len();
        // What:     `.map(...)` runs the function only when there is a time; `saturating_duration_since` never goes below zero.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const since = triedAt === undefined ? undefined : Math.max(0, clock() - triedAt);
        // ```
        let now: Instant = (self.pace.clock)();
        let since = self.pace.tried_at.map(|at| return now.saturating_duration_since(at));
        let file_bytes: u64 = self.facts_slot.length + self.pace.waiting_bytes;
        if !write_is_due(file_bytes, since, self.pace.failed, self.pending_facts.len()) {
            return None;
        }
        // What:     `Some(...)` wraps the answer as present.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.flushFacts();
        // ```
        return Some(self.flush_facts());
    }

    /// What:
    ///     Note that a write of the facts file has ended,
    ///     and whether it failed.
    /// Why:
    ///     The wait starts when the write ends,
    ///     whoever asked for it.
    pub(crate) fn note_a_facts_write(&mut self, failed: bool) {
        self.pace.tried_at = Some((self.pace.clock)());
        self.pace.failed = failed;
        // A write that worked emptied the waiting list; a failed one left it as counted.
        if !failed {
            self.pace.counted = 0;
            self.pace.waiting_bytes = 0;
        }
    }
}

/// The tests of the rule and of the write it leads to.
#[cfg(test)]
#[path = "write_while_measuring_tests.rs"]
mod tests;

/// What one facts write of waiting levels costs on a million-song file.
/// Only on Unix:
/// the crate that measures the growth is empty on other systems,
/// and what is counted here does not depend on the system.
#[cfg(all(test, unix))]
#[path = "waiting_levels_write_tests.rs"]
mod waiting_levels_write_tests;
