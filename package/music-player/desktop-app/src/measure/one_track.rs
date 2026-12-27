//! One track of a sweep:
//! look at it,
//! take it,
//! read it,
//! store and report what was found.

/// A worker's turn to read.
use super::reading_turns::Turn;
/// The answers of the table of taken files.
use super::tracks_taken_by_sweeps::Claim;
/// What the sweep shares,
/// and reporting the unreadable files.
use super::{
    SweepShared,
    report_unreadable,
};
/// The report sent back to the controller.
use crate::sweep_report::SweepReport;
/// The row values the window shows.
use crate::track_measure::{
    measure_from_decision,
    measure_from_duration,
};
/// Import borrowed paths.
use std::path::Path;
/// Import the ordering of the shared flag's reads.
use std::sync::atomic::Ordering;

/// Measures one track unless it is known or taken,
/// then stores and reports the result.
/// Why:
///      A track that cannot be looked at or decoded is logged and left out,
/// and the sweep moves on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function measureOne(path: string, shared: SweepShared, turn: Turn): void
/// ```
pub(super) fn measure_one(
    path: &Path,
    shared: &SweepShared,
    turn: &Turn,
) -> bool {
    // An eject ends reads in the middle of a track: what comes of such a reading is not kept.
    let refused_before: u64 = crate::files_on_the_drive::refusals();
    // Looking at the file is a request to the drive too.
    // What: `wait_to_read` answers false once a quit was asked for.
    // Why: the fingerprint and every file read after it must not start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!turn.waitToRead()) return true;
    // ```
    if !turn.wait_to_read() {
        return true;
    }
    // What:     `let stamped = { ... }` runs a block and stores its last expression in `stamped`.
    //           `_open_while_stamping` is an `OpenOnTheDrive` guard that counts the metadata look as an open look on the drive;
    //           the block ends right after the stamp and drops it.
    // Why:      an eject must wait for this metadata look, and no look may start once the drive is leaving.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stamped = (() => {
    //   const openWhileStamping = OpenOnTheDrive.unlessTheDriveLeavesForAStamp();
    //   return shared.sweeps.drive.stamp(path);
    // })();
    // ```
    let stamped = {
        // What:     `match ... { Ok(guard) => guard, Err(_) => { ... } }` unwraps the `Result` from the guard call.
        //           `Ok` is the success case and holds the guard; `Err` is the refusal when the drive is leaving.
        // Why:      a refused look gives the track back instead of touching the drive.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let openWhileStamping: OpenOnTheDrive;
        // try {
        //   openWhileStamping = OpenOnTheDrive.unlessTheDriveLeavesForAStamp();
        // } catch {
        //   tracing.debug({ path }, "stamp refused: the drive is leaving");
        //   return false;
        // }
        // ```
        let _open_while_stamping =
            match crate::files_on_the_drive::OpenOnTheDrive::unless_the_drive_leaves_for_a_stamp() {
                Ok(guard) => guard,
                Err(_) => {
                    tracing::debug!(path = %path.display(), "stamp refused: the drive is leaving");
                    return false;
                }
            };
        // What:     `shared.sweeps.drive.stamp(path)` asks the drive for the file's size and modification time.
        //           It is the block's last expression, so its value becomes `stamped`; the guard drops when the block ends.
        // Why:      the fingerprint and the facts stamp come from this one look while the guard keeps the drive counted open.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return shared.sweeps.drive.stamp(path);
        // ```
        shared.sweeps.drive.stamp(path)
    };
    // What:     `let Some(..) = .. else` takes the value out or leaves early.
    // Why:      A file without a fingerprint cannot be cached, so there is nothing to store.
    let Some((key, stamp)) = stamped else {
        tracing::debug!(path = %path.display(), "skip: no fingerprint");
        return !shared.gate.is_drive_leaving();
    };
    if shared
        .sweeps
        .known_silent(path, stamp.size, stamp.time_nanos)
    {
        tracing::debug!(path = %path.display(), "skip: the file has no sound");
        return !shared.gate.is_drive_leaving();
    }
    // What:     `match` on the table's answer: read the file, leave it, or report what is already known.
    // Why:      No file is read twice for the same size and modified time, however often a sweep starts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (claim.kind) { case 'leave': return; case 'report': report(claim.decision); return; }
    // ```
    match shared.sweeps.taken.claim(key, shared.generation) {
        Claim::Read => {}
        Claim::Leave => {
            tracing::debug!(key, "skip: another sweep took it");
            return true;
        }
        Claim::Report(decision) => {
            hand_over(path, stamp, decision, shared.generation, shared);
            return true;
        }
    }
    let measured = shared.sweeps.drive.measure(path);
    // Refused while this ran, or failed on a drive that is leaving: give the track back and measure it later.
    if crate::files_on_the_drive::refusals() != refused_before
        || (measured.is_err() && shared.gate.is_drive_leaving())
    {
        shared.sweeps.taken.release(key);
        return false;
    }
    // What: stop a read that failed because the quit was asked for, without telling the file as unplayable.
    // Why: the quit ends the sweep and its partial read says nothing about the file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (measured.isErr() && SweepGate.shared().isQuitting()) { taken.release(key); return true; }
    // ```
    if measured.is_err() && crate::sweep_gate::SweepGate::shared().is_quitting() {
        shared.sweeps.taken.release(key);
        return true;
    }
    // A request that was silent for long and then failed says nothing about the file:
    // it is left for a later sweep and nobody is told.
    if measured.is_err() && turn.is_silent() {
        tracing::debug!(path = %path.display(), "skip: the drive was silent");
        shared.sweeps.taken.release(key);
        return true;
    }
    let decision = match measured {
        Ok(decision) => decision,
        Err(failure) => {
            tracing::debug!(path = %path.display(), cause = %failure.cause, "skip: decode failed");
            // What:     release the claim, remember the failure, and report the row's length without a peak.
            // Why:      A failure is retried by the next sweep (D113); the row must not keep the peak of the
            //           file that was there before; the failures of one sweep are reported together.
            shared.sweeps.taken.release(key);
            if failure.no_sound {
                shared
                    .sweeps
                    .note_silent(path, stamp.size, stamp.time_nanos);
            } else if !failure.denied {
                // A file the system denies is the person's own setting: nothing is told about it.
                let mut failed =
                    crate::mutex_poison_recovery::lock_recovering_from_poison(&shared.failed);
                failed.push(path.to_path_buf());
                drop(failed);
            }
            (shared.sink)(SweepReport::Measures {
                generation: shared.sweeps.taken.newest(),
                measures: vec![(
                    path.to_path_buf(),
                    measure_from_duration(shared.sweeps.drive.duration_secs(path)),
                )],
            });
            // A file that answered after its sweep ended reports for itself.
            if shared.ended.load(Ordering::Acquire) && !failure.no_sound && !failure.denied {
                report_unreadable(shared);
            }
            return true;
        }
    };
    shared.sweeps.forget_silent(path);
    let generation: u64 = shared.sweeps.taken.measured(key, decision);
    tracing::debug!(key, "measured; upsert queued");
    hand_over(path, stamp, decision, generation, shared);
    return true;
}

/// Stores one level and tells the controller and the window about it.
/// What:
///     `stamp` is the size and time the file had when it was taken;
///     `generation` is the sweep the report is tagged with.
/// Why:
///     A level just measured and one an earlier sweep measured are handed over the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handOver(path: string, stamp: FileStamp, decision: Decision, generation: number, shared: SweepShared): void
/// ```
fn hand_over(
    path: &Path,
    stamp: crate::sweep_report::FileStamp,
    decision: truepeak_core::Decision,
    generation: u64,
    shared: &SweepShared,
) {
    if shared.private_levels.load(Ordering::Acquire) {
        shared.cache.upsert_path(path, decision);
    }
    // What:     Tell the controller about this measurement.
    // Why:      the level also goes into the music-folder facts in one batch later.
    if let Some(on_measured) = shared.on_measured.as_ref() {
        on_measured(path, stamp, &decision);
    }
    (shared.sink)(SweepReport::Measures {
        generation,
        measures: vec![(path.to_path_buf(), measure_from_decision(&decision))],
    });
}
