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
//! and it leaves an entry whose name this tool never writes:
//! what the trash holds is what was claimed,
//! and a name the claim does not make is not one this tool put there.
//! The shape a claim's name has is asked of each of its three numbers,
//! so a date-first name is a person's and not a claim
//! (Low 3 of the alpha.22 read).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type TrashSweep = { bytes: number; modesAdded: string[]; failures: string[] };
//! export function emptyTrash(trash: string): TrashSweep
//! ```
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
/// Imports the device and inode each swept entry is judged by.
use crate::lean_identity::{
    Identity,
    identity_of,
};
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
    /// One line for each entry the sweep left because this tool never writes a name like that.
    pub left: Vec<String>,
    /// The directories whose owner access this sweep widened.
    pub modes_added: Vec<PathBuf>,
    /// One reason for each entry it could not finish removing.
    pub failures: Vec<String>,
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

/// The most digits a process id has on Linux:
/// `/proc/sys/kernel/pid_max` is 4194304 by default,
/// and a process id is at most that.
const PID_DIGITS: usize = 7;

/// The digits a time in nanoseconds since the Unix epoch has had since 2001-09-09,
/// which is when the count reached 19 digits and until 2286 when it reaches 20.
const NANOSECOND_DIGITS: usize = 19;

/// What:
/// `fn is_a_claim_name(name: &str) -> bool` says whether a name is one this tool's own claim writes.
/// Why:
/// A claim is named `<pid>-<nanoseconds>-<serial>-<the item's own name>` (`trash_name`),
/// so a name of three runs of digits and a rest is not enough to be one:
/// a person's note named by a date (`2026-11-28-notes`) has three runs of digits and was deleted and reported as a finished claim
/// (Low 3 of the alpha.22 read).
/// What a claim's three numbers are is therefore asked of each:
/// a process id of at most seven digits,
/// a time in nanoseconds that is either nought or exactly nineteen digits,
/// and a serial of any length.
/// A clock set before 2001 writes a shorter count,
/// and its claim is left in the trash rather than deleted:
/// the sweep fails toward keeping.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isAClaimName = (name: string): boolean => { const parts = name.split('-', 4); if (parts.length < 4) return false; const [pid, nanos, serial, rest] = parts; return rest.length > 0 && digits(pid) && pid.length <= 7 && digits(serial) && (nanos === '0' || (digits(nanos) && nanos.length === 19)); };
/// ```
fn is_a_claim_name(name: &str) -> bool {
    let mut parts = name.splitn(4, '-');
    let (Some(pid), Some(nanos), Some(serial), Some(rest)) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return false;
    };
    if rest.is_empty() {
        return false;
    }
    if !is_digits(pid) || pid.len() > PID_DIGITS {
        return false;
    }
    if !is_digits(serial) {
        return false;
    }
    return nanos == "0" || (is_digits(nanos) && nanos.len() == NANOSECOND_DIGITS);
}

/// What:
/// `fn is_digits(text: &str) -> bool` says whether a text is one or more ASCII digits and nothing else.
/// Why:
/// The three numbers of a claim's name are read as counts,
/// and a name whose field is empty or holds a letter is no claim of this tool's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isDigits = (text: string): boolean => text.length > 0 && /^[0-9]+$/.test(text);
/// ```
fn is_digits(text: &str) -> bool {
    if text.is_empty() {
        return false;
    }
    return text.chars().all(|character| {
        return character.is_ascii_digit();
    });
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
    // What: every entry the sweep deleted is named, and every entry it left because this tool never writes a name like that is
    // named with the reason.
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
                "left {path} in {}: its name is not one this tool's claims have, so it was not deleted",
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
}

/// What:
/// `pub fn empty_trash(trash: &Path) -> TrashSweep` deletes what an earlier run claimed into this trash directory and did not
/// finish deleting (it was stopped between the move and the delete),
/// names each entry it deleted,
/// leaves an entry whose name is not a claim's,
/// and reports what it freed and what it could not finish.
/// Why:
/// Everything in a trash directory that this tool claimed was judged removable,
/// so finishing the deletion discards nothing that was not already judged;
/// an entry whose name the claim does not write was not put there by this tool,
/// and a deletion a person did not ask for is not this sweep's to make.
/// Each entry is deleted under the same identity check as any claimed entry,
/// and by the same walk,
/// so what a stopped run could not get through is finished here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function emptyTrash(trash: string): TrashSweep
/// ```
pub fn empty_trash(trash: &Path) -> TrashSweep {
    let mut sweep: TrashSweep = TrashSweep::default();
    let Ok(entries) = fs::read_dir(trash) else {
        return sweep;
    };
    for entry in entries.flatten() {
        let name: String = entry.file_name().to_string_lossy().to_string();
        if !is_a_claim_name(&name) {
            sweep.left.push(entry.path().display().to_string());
            continue;
        }
        let judged: Identity = match identity_of(&entry.path()) {
            Ok(found) => found,
            Err(error) => {
                sweep
                    .failures
                    .push(format!("{}: {error}", entry.path().display()));
                continue;
            }
        };
        match delete_claimed(&entry.path(), judged, allocated_bytes_of) {
            Ok(deleted) => {
                sweep.deleted.push(entry.path().display().to_string());
                sweep.add(deleted);
            }
            Err(Refusal::Gone(_)) => {}
            Err(Refusal::PartlyRemoved {
                deleted,
                ..
            }) => {
                let reason: String = Refusal::PartlyRemoved {
                    path: entry.path(),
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
