//! What:
//! The finish of an earlier run's claims:
//! what one pass over the trash directory freed,
//! every entry it deleted,
//! and the sweep that deletes the entries another run claimed there and did not finish deleting.
//! Why:
//! A run stopped between the move and the delete leaves judged entries in the trash,
//! and the next pass finishes them under the same identity check as any claimed entry.
//! The sweep names every entry it deletes,
//! because a deletion nothing reported read as an entry still lying there
//! (Low 9 of the alpha.21 read),
//! and it leaves an entry whose name records no judgement:
//! what the trash holds is what was claimed,
//! and a name the claim does not make carries no identity that was judged.
//! The judgement travels in the claim's name
//! (`h1-<pid>-<nanoseconds>-<serial>-<device>-<inode>-<handle digest>-<name>`),
//! so an entry whose name records no identity,
//! or whose identity is no longer the one its name records,
//! is left where it is and named.
//! A pass that found a path swapped for another entry left the entry it moved for a person,
//! and this sweep must not be the second attempt that deletes it without a judgement.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type TrashSweep = { bytes: number; modesAdded: string[]; failures: string[] };
//! export function emptyTrash(trash: string, deadline: Deadline): TrashSweep
//! ```
/// Imports the identity a claim's name records.
use super::claim_into_trash::judged_identity_of_trash_name;
/// Imports the deletion a swept entry goes through,
/// and the rule the tool counts bytes by.
use super::deletion_walk::{
    allocated_bytes_of,
    delete_claimed,
};
/// Imports what a finished deletion did.
use super::item_and_deletion_record::Deleted;
/// Imports the refusals a swept entry can answer with.
use super::refusal_text::Refusal;
/// Imports the instant the sweep must be over by.
use crate::lean_identity::Deadline;
/// Imports the directory reading the sweep lists the trash with.
use std::fs;
/// Imports the path of the trash directory and the owned path type a widened directory is named by.
use std::path::{
    Path,
    PathBuf,
};
/// What:
/// `pub struct TrashSweep` is what finishing an earlier run's claims did.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct TrashSweep {
    /// The disk bytes the finished claims freed.
    pub bytes: u64,
    /// One line for each entry the sweep deleted,
    /// so a person sees what went.
    pub deleted: Vec<String>,
    /// One line for each entry the sweep left because its name records no judgement.
    pub left: Vec<String>,
    /// The directories whose owner access this sweep widened.
    pub modes_added: Vec<PathBuf>,
    /// One reason for each entry it could not finish removing.
    pub failures: Vec<String>,
    /// Whether the deadline stopped the sweep with entries still in the trash.
    /// Why it is its own field:
    /// a sweep that stopped short is neither a failure nor a finished one,
    /// and the next pass judges the rest again from the same names.
    pub cut: bool,
}

/// What one finished deletion adds to a sweep.
impl TrashSweep {
    /// Adds what a finished deletion did.
    fn add(
        &mut self,
        deleted: Deleted,
    ) {
        self.bytes += deleted.bytes;
        self.modes_added.extend(deleted.modes_added);
    }
}

/// What:
/// `pub fn emit_sweep(sweep: &TrashSweep, trash: &Path, log: &mut Vec<String>)` prints what a sweep deleted,
/// what it left,
/// what it widened and what it could not finish.
/// Why:
/// Each of the three passes that sweep a trash folder says the same things about it,
/// and three copies of the lines is three places for one of them to go silent
/// (Low 3 of the alpha.22 read,
/// where two of the three printed neither list).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function emitSweep(sweep: TrashSweep, trash: string, log: string[]): void
/// ```
pub fn emit_sweep(
    sweep: &TrashSweep,
    trash: &Path,
    log: &mut Vec<String>,
) {
    // What: every entry the sweep deleted is named, and every entry it left because its name records no judgement is named with
    // the reason.
    // Why: the sweep emptied the trash without a line, so an entry a person had been told would stay for them went silently
    // (Low 9 of the alpha.21 read).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const path of sweep.deleted) emit(`finished an earlier run's claim in ${path}`);
    // for (const path of sweep.left) emit(`left ${path} in ${trash}: ...`);
    // ```
    for path in &sweep.deleted {
        crate::lean_run_report::emit(log, format!("finished an earlier run's claim in {path}"));
    }
    for path in &sweep.left {
        crate::lean_run_report::emit(
            log,
            format!(
                "left {path} in {}: its name records no identity that was judged with a file handle. Check the entry by hand before removing it",
                trash.display()
            ),
        );
    }
    if !sweep.modes_added.is_empty() {
        crate::lean_run_report::emit(
            log,
            format!(
                "finished an earlier run's deletion in {} ({} disk bytes){};",
                trash.display(),
                sweep.bytes,
                crate::lean_removal::modes_named(&sweep.modes_added)
            ),
        );
    }
    for failure in &sweep.failures {
        crate::lean_run_report::emit(
            log,
            format!(
                "could not finish an earlier run's deletion in {}: {failure}",
                trash.display()
            ),
        );
    }
    if sweep.cut {
        crate::lean_run_report::emit(
            log,
            format!(
                "the run's deadline passed while finishing an earlier run's deletions in {}; what was not reached waits for the next run",
                trash.display()
            ),
        );
    }
}

/// What:
/// `pub fn empty_trash(trash: &Path, deadline: &Deadline) -> TrashSweep` deletes what an earlier run claimed into this trash
/// directory and did not finish deleting (it was stopped between the move and the delete),
/// names each entry it deleted,
/// leaves an entry whose name records no judgement,
/// and reports what it freed and what it could not finish.
/// Why:
/// A claim's name records the identity it was judged at,
/// so an entry in the trash is deletable only when its name records that judgement and the entry still has that identity.
/// The sweep is not a licence to delete what is merely here:
/// a pass that found a path swapped for another entry left the entry it moved in the trash for a person,
/// and this sweep must not be the second attempt that deletes it without a judgement.
/// An entry whose name records no judgement,
/// or whose identity is no longer the one its name records,
/// is left where it is and reported.
/// Each entry is otherwise deleted under the same identity check as any claimed entry,
/// and by the same walk,
/// so what a stopped run could not get through is finished here.
/// The walk obeys the run's deadline and stops with `cut` set,
/// leaving the rest of the trash to the next pass,
/// because a trash a killed pass filled may hold thousands of entries and nothing else bounds the loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function emptyTrash(trash: string, deadline: Deadline): TrashSweep
/// ```
pub fn empty_trash(
    trash: &Path,
    deadline: &Deadline,
) -> TrashSweep {
    let mut sweep: TrashSweep = TrashSweep::default();
    let Ok(entries) = fs::read_dir(trash) else {
        return sweep;
    };
    // What: the entries are sorted by name before any is deleted.
    // Why: a directory's order is the file system's, so a sweep the deadline stopped would stop at a different entry on the next
    // pass; sorting makes the point it stopped at the same one a person can read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const paths = readdirSync(trash).sort();
    // ```
    let mut paths: Vec<PathBuf> = Vec::new();
    for entry in entries.flatten() {
        paths.push(entry.path());
    }
    paths.sort();
    for path in paths {
        if deadline.passed() {
            sweep.cut = true;
            break;
        }
        let Some(judged) = judged_identity_of_trash_name(&path) else {
            sweep.left.push(path.display().to_string());
            continue;
        };
        match delete_claimed(&path, judged, allocated_bytes_of) {
            Ok(deleted) => {
                sweep.deleted.push(path.display().to_string());
                sweep.add(deleted);
            }
            Err(Refusal::Gone(_)) => {}
            Err(Refusal::PartlyRemoved {
                deleted,
                ..
            }) => {
                let reason: String = Refusal::PartlyRemoved {
                    path,
                    deleted: deleted.clone(),
                }
                .to_string();
                sweep.add(deleted);
                sweep.failures.push(reason);
            }
            Err(refusal) => sweep.failures.push(refusal.to_string()),
        }
    }
    return sweep;
}
