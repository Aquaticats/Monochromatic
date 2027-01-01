//! What:
//!  The facts the settling-clone lines read,
//!  from the binding records,
//!  the notice the service recorded and the pool.
//! Why:
//!  The reason is read where the records keep it and never worked out a second time,
//!  and the gather only reads:
//!  it takes no lock,
//!  syncs no pool and removes nothing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const facts = gatherSettlingClones(commonDir, new Date(), openReads);
//! ```

/// The seam the pool is asked through.
use super::clone_facts_reads::CloneFactsReads;
/// The property that counts the room.
use super::clone_retention_checks::{
    AccountingFacts,
    USED_PROPERTY,
};
/// The facts the check takes.
use super::settling_clone_checks::{
    SettlingCloneFacts,
    SettlingClonesFacts,
};
/// What one read of the pool answered.
use super::zfs_checks_reading::Reading;
/// What a person can do about a settling clone,
/// by whether its worktree is gone.
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::whether_the_recorded_worktree_is_gone::{
    TheNameAnswers,
    the_next_step_for_a_settling_clone,
    the_ways_forward,
};
/// The record that says a clone is settling.
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
/// The phase and reason words.
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::{
    Phase,
    SettleReason,
};
/// The one reader of a binding record,
/// and the ways it can refuse.
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::record_publication::{
    RecordRefusalAtTheFile,
    read_binding,
};
/// Where the records are and how they are named.
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::{
    RecordKind,
    binding_name,
    home_folder,
    record_name_of,
};
/// The words the service recorded for a clone it could not settle.
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::settling_clone_notices::kept_settling_sentence;
/// Whether the slot and registration are gone.
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::whether_the_recorded_worktree_is_gone::the_worktree_is_gone;
/// Import the borrowed path type.
/// What:
///     `Path` is a borrowed filesystem path;
///     its owned sibling is `PathBuf`.
/// Why:
///     The common Git directory and the record folder are paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: paths are strings.
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import the clock the record's age is read against.
/// What:
///     `SystemTime` is a point on the wall clock,
///     `Duration` the span between two.
/// Why:
///     A file's last write is a `SystemTime`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Date` and `fs.statSync(path).mtime`.
/// ```
use std::time::{
    Duration,
    SystemTime,
};

/// What:
///  One record that says its clone is settling,
///  with the slot it is filed under and how long ago it was written.
///  `Box` is not needed:
///  the record is owned here.
/// Why:
///  The pool is opened only when such a record exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SettlingRecord = { slot: string; record: BindingRecord; settledFor: number };
/// ```
struct SettlingRecord {
    slot: String,
    record: BindingRecord,
    settled_for: Duration,
}

/// What:
///  One slot's binding record when its clone is settling,
///  nothing when it is not,
///  or why it could not be read.
///  `Result<Option<T>, String>` is three answers in one type.
/// Why:
///  A record nobody could read must not read as a slot with nothing settling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function settlingRecordOf(home: string, slot: string, now: Date): SettlingRecord | undefined // throws why
/// ```
fn settling_record_of(
    home: &Path,
    slot: &str,
    now: SystemTime,
) -> Result<Option<SettlingRecord>, String> {
    // What:     `match` takes the record or the refusal apart; a path through `::` names one refusal.
    // Why:      A binding listed a moment ago and gone now was removed by the pass that settled it,
    //           so there is nothing to report and nothing to add again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { record = readBinding(home, slot); } catch (e) { if (e === 'missing') return undefined; throw e; }
    // ```
    let record: BindingRecord = match read_binding(home, slot) {
        Ok(record) => record,
        Err(RecordRefusalAtTheFile::Missing) => return Ok(None),
        Err(refusal) => return Err(refusal.message(&home.join(binding_name(slot)))),
    };
    if record.phase != Phase::Settling {
        return Ok(None);
    }
    // What:     `match` on the answer of the look at the record's file.
    // Why:      A look that failed leaves the age unknown, which is said rather than guessed.
    let settled_for: Duration =
        match how_long_ago_written(home.join(binding_name(slot)).as_path(), now) {
            Ok(Some(age)) => age,
            // Gone between the read and this look: settled, like a record gone before the read.
            Ok(None) => return Ok(None),
            Err(error) => {
                return Err(format!(
                    "when the record of the slot `{slot}` was written cannot be read ({error})"
                ));
            }
        };
    // `Some(...)` is "a value is here"; `String::from` copies the borrowed slot into owned text.
    return Ok(Some(SettlingRecord {
        slot: String::from(slot),
        record,
        settled_for,
    }));
}

/// What:
///  How long ago the file at one path was last written,
///  or nothing when no file stands there.
///  `std::io::Result` is a value or the operating system's error.
/// Why:
///  The age is the time since the record entered settling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function howLongAgoWritten(path: string, now: Date): number | undefined // throws
/// ```
fn how_long_ago_written(
    path: &Path,
    now: SystemTime,
) -> std::io::Result<Option<Duration>> {
    // What:     `symlink_metadata` asks about the name itself; `match` takes its answer apart.
    //           `?` hands an error straight to the caller and takes the value out otherwise.
    // Why:      A missing file is an answer of its own, and every other failure is the caller's to word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const at = fs.lstatSync(path, { throwIfNoEntry: false })?.mtime;
    // ```
    let looked: std::fs::Metadata = match std::fs::symlink_metadata(path) {
        Ok(facts) => facts,
        // The `if` guard picks the one error that means "no file".
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    let at: SystemTime = looked.modified()?;
    // A clock set back makes the span negative, which reads as just written.
    return Ok(Some(now.duration_since(at).unwrap_or_default()));
}

/// What:
///  Every binding record in the settling phase,
///  in slot order,
///  and why any could not be read.
///  `(A, B)` is a pair returned together.
/// Why:
///  The age is the time since the record's last write,
///  which is when it entered settling:
///  a pass that fails writes no binding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function settlingRecords(commonDir: string, now: Date): [SettlingRecord[], string[]]
/// ```
fn settling_records(
    common_dir: &Path,
    now: SystemTime,
) -> (Vec<SettlingRecord>, Vec<String>) {
    let home: PathBuf = home_folder(common_dir);
    let mut found: Vec<SettlingRecord> = Vec::new();
    let mut unread: Vec<String> = Vec::new();
    // What:     `match` takes the listing or the error; the `if` guard picks the one error that means "no folder".
    // Why:      A repository that never made a clone has no record folder, which is nothing to report.
    let entries = match std::fs::read_dir(home.as_path()) {
        Ok(listed) => listed,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return (found, unread),
        Err(error) => {
            unread.push(format!(
                "the clone record folder {} cannot be listed ({error})",
                home.display()
            ));
            return (found, unread);
        }
    };
    let mut slots: Vec<String> = Vec::new();
    for listed in entries {
        // What:     each entry can itself fail to be read; `match` takes it apart.
        // Why:      A listing cut short must not read as "nothing is settling".
        let name: std::ffi::OsString = match listed {
            Ok(entry) => entry.file_name(),
            Err(error) => {
                unread.push(format!(
                    "the clone record folder was listed only in part ({error})"
                ));
                continue;
            }
        };
        // `let Some(..) = .. else` takes the value out or skips this name.
        let Some(record) = name.to_str().and_then(record_name_of) else {
            continue;
        };
        if record.kind == RecordKind::Binding {
            slots.push(record.slot);
        }
    }
    slots.sort();
    for slot in slots {
        // `match` takes the slot's three endings: a record to list, nothing to list, or why it was not read.
        match settling_record_of(home.as_path(), slot.as_str(), now) {
            Ok(Some(settling)) => found.push(settling),
            Ok(None) => {}
            Err(why) => unread.push(why),
        }
    }
    return (found, unread);
}

/// What:
///  ZFS's `used` of one object,
///  or why it could not be had.
///  `&dyn CloneFactsReads` borrows "anything that answers these reads".
/// Why:
///  A dataset's `used` includes its snapshots,
///  and a snapshot's is what destroying it alone would free.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function usedBytes(reads: CloneFactsReads, object: string): number | { why: string }
/// ```
fn used_bytes(
    reads: &dyn CloneFactsReads,
    object: &str,
) -> Result<u64, String> {
    return match reads.accounting(object) {
        Reading::Read(held) => {
            let facts: AccountingFacts = held;
            match facts.used.number() {
                Some(bytes) => Ok(bytes),
                None => Err(facts.used.describe(USED_PROPERTY)),
            }
        }
        Reading::Missing {
            why,
        }
        | Reading::Unreadable {
            why,
        } => Err(why),
    };
}

/// What:
///  What the clone's recorded name answers on the pool now.
///  `&dyn CloneFactsReads` borrows "anything that answers these reads".
/// Why:
///  A destroy is advised only where the name answers the recorded dataset.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatTheNameAnswers(reads: CloneFactsReads, clone: string): TheNameAnswers
/// ```
fn what_the_name_answers(
    reads: &dyn CloneFactsReads,
    clone: &str,
) -> TheNameAnswers {
    // `match` takes the three answers of a read apart.
    return match reads.clone_identity(clone) {
        Reading::Read(found) => TheNameAnswers::ADataset {
            guid: found.guid,
            createtxg: found.createtxg,
        },
        Reading::Missing {
            why: _why,
        } => TheNameAnswers::NoDataset,
        Reading::Unreadable {
            why,
        } => TheNameAnswers::Unread(why),
    };
}

/// What:
///  Why one clone is still there and what a person can do,
///  from the reason the records keep.
///  `(A, B)` is a pair.
/// Why:
///  The reason is the notice's own,
///  read for the clone the binding names and only while that binding is its proof settle;
///  what to do is worked out now.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whyAndWhatToDo(commonDir, settling): [string, string | undefined]
/// ```
fn why_and_what_to_do(
    common_dir: &Path,
    settling: &SettlingRecord,
    live: &TheNameAnswers,
) -> (String, Option<String>) {
    let record: &BindingRecord = &settling.record;
    let slot: &str = settling.slot.as_str();
    // What:     `if let` takes the sentence out when one is recorded for the clone this binding names.
    // Why:      The notice's file is named by its clone, so an earlier clone of the slot answers nothing here.
    if let Some(sentence) = kept_settling_sentence(common_dir, slot, record) {
        // What:     `.rsplit_once` cuts at the last occurrence and answers both halves, or nothing without one.
        //           `match` takes the two cases; `.to_string()` copies a borrowed half into owned text.
        // Why:      The service's reason is history and stays; what it advised is worked out again,
        //           because the name can answer another dataset by now.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const cut = sentence.lastIndexOf(' Ways forward: ');
        // const why = cut === -1 ? sentence : sentence.slice(0, cut);
        // ```
        let why: String = match sentence.rsplit_once(" Ways forward: ") {
            Some((reason, _advised)) => reason.to_string(),
            None => sentence,
        };
        return (why, Some(the_ways_forward(slot, record, live)));
    }
    let step: String = the_next_step_for_a_settling_clone(slot, record, live);
    if !the_worktree_is_gone(record) {
        return (
            String::from(
                "the worktree still stands, and the commit service settles only a clone whose worktree is gone",
            ),
            Some(step),
        );
    }
    // A pass of the service helps only a proof refusal.
    if record.settle_reason == Some(SettleReason::Proof) {
        return (
            String::from(
                "the worktree is gone and the commit service has recorded no reason; it tries after a commit lands in this repository, and a step that stopped part-way is only in its journal",
            ),
            Some(format!(
                "commit in this repository so a pass runs; if the clone stays, {step}"
            )),
        );
    }
    return (
        String::from(
            "the worktree is gone, and the commit service settles by itself only a clone whose proof was refused",
        ),
        Some(step),
    );
}

/// What:
///  Every settling clone of one repository with its room and reason.
///  `Reads: CloneFactsReads` names one kind of reader;
///  `impl FnOnce() -> Reads` is a function that makes it and is called at most once.
/// Why:
///  Opening the pool is skipped for the repositories with nothing settling,
///  which are nearly all of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gatherSettlingClones<R extends CloneFactsReads>(commonDir: string, now: Date, open: () => R): SettlingClones
/// ```
pub(crate) fn gather_settling_clones<Reads: CloneFactsReads>(
    common_dir: &Path,
    now: SystemTime,
    open: impl FnOnce() -> Reads,
) -> SettlingClonesFacts {
    let (records, unread) = settling_records(common_dir, now);
    let mut clones: Vec<SettlingCloneFacts> = Vec::new();
    if records.is_empty() {
        return SettlingClonesFacts {
            clones,
            unread,
        };
    }
    // What:     `open()` calls the function, which makes the reader.
    // Why:      One open serves every clone.
    let reads: Reads = open();
    for settling in records {
        let record: &BindingRecord = &settling.record;
        let clone_room: Result<u64, String> = used_bytes(&reads, record.clone_dataset.as_str());
        let live: TheNameAnswers = what_the_name_answers(&reads, record.clone_dataset.as_str());
        let (why, what_to_do) = why_and_what_to_do(common_dir, &settling, &live);
        clones.push(SettlingCloneFacts {
            // `.clone()` copies the owned text, because the record is still borrowed here.
            slot: settling.slot.clone(),
            clone: record.clone_dataset.clone(),
            reason: match record.settle_reason {
                Some(reason) => String::from(reason.word()),
                None => String::from("none recorded"),
            },
            settled_for: settling.settled_for,
            why,
            what_to_do,
            origin_snapshot: record.origin_snapshot.clone(),
            origin_room: used_bytes(&reads, record.origin_snapshot.as_str()),
            clone_room,
        });
    }
    return SettlingClonesFacts {
        clones,
        unread,
    };
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "settling_clone_gathering_tests.rs"]
mod tests;
