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
/// The words of the commands that move a settling clone on.
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::add_state_commands::{
    ClonePresence,
    NextCommand,
    StateFacts,
    command_for,
};
/// The record that says a clone is settling.
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
/// The phase and reason words.
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::{
    Phase,
    SettleReason,
};
/// The one reader of a binding record.
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::record_publication::read_binding;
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
        let record: BindingRecord = match read_binding(home.as_path(), slot.as_str()) {
            Ok(record) => record,
            Err(refusal) => {
                unread.push(refusal.message(&home.join(binding_name(slot.as_str()))));
                continue;
            }
        };
        if record.phase != Phase::Settling {
            continue;
        }
        // What:     `.and_then` asks for the write time only when the look at the file worked.
        // Why:      Without it the clone's age is unknown, which is said rather than guessed.
        let looked: std::io::Result<std::fs::Metadata> =
            std::fs::symlink_metadata(home.join(binding_name(slot.as_str())));
        // What:     `match` on the pair of looks: the file's facts, then the write time inside them.
        // Why:      Either can fail, and both mean the age is unknown.
        let written: std::io::Result<SystemTime> = match looked {
            Ok(facts) => facts.modified(),
            Err(error) => Err(error),
        };
        let settled_for: Duration = match written {
            // A clock set back makes the span negative, which reads as just written.
            Ok(at) => now.duration_since(at).unwrap_or_default(),
            Err(error) => {
                unread.push(format!(
                    "when the record of the slot `{slot}` was written cannot be read ({error})"
                ));
                continue;
            }
        };
        found.push(SettlingRecord {
            slot,
            record,
            settled_for,
        });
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
///  Why one clone is still there and what a person can do,
///  from the reason the records keep.
///  The pair's second half is nothing when the first already says what to do.
/// Why:
///  The service's recorded sentence is the notice's own.
///  A sentence that names another clone or another GUID is an earlier clone's at this slot and is not said.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whyAndWhatToDo(commonDir, settling, cloneStands: boolean): [string, string | undefined]
/// ```
fn why_and_what_to_do(
    common_dir: &Path,
    settling: &SettlingRecord,
    clone_stands: bool,
) -> (String, Option<String>) {
    let record: &BindingRecord = &settling.record;
    let slot: &str = settling.slot.as_str();
    // What:     `if let` takes the sentence out when one is recorded, and the clone's GUID beside it.
    // Why:      The notice names its clone's dataset and GUID, which tell clones of one slot apart.
    if let Some(sentence) = kept_settling_sentence(common_dir, slot)
        && let Some(guid) = record.clone_guid
    {
        let named: String = format!("`{}`", record.clone_dataset);
        if sentence.contains(named.as_str()) && sentence.contains(guid.file_name().as_str()) {
            return (sentence, None);
        }
    }
    if !the_worktree_is_gone(record) {
        let what_to_do: String = if clone_stands {
            // The same rule the other commands of this release name a next step by.
            command_for(&StateFacts {
                phase: record.phase,
                clone: Some(ClonePresence::Stands),
                registration_stands: true,
                plan_head: None,
                checkout_begun: false,
                holds_clone_guid: record.clone_guid.is_some(),
            })
            .printed_line(slot)
        } else {
            String::from("the `clone-state` line of this slot names the command")
        };
        return (
            String::from(
                "the worktree still stands, and the commit service settles only a clone whose worktree is gone",
            ),
            Some(what_to_do),
        );
    }
    let why: &str = if record.settle_reason == Some(SettleReason::Proof) {
        "the worktree is gone and the commit service has recorded no reason; it tries after a commit lands in this repository, and a step that stopped part-way is only in its journal"
    } else {
        "the worktree is gone, and the commit service settles by itself only a clone whose proof was refused"
    };
    return (
        String::from(why),
        Some(format!(
            "commit in this repository so a pass runs; if the clone stays, {}",
            NextCommand::TheSettlingCommand.printed_line(slot)
        )),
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
        // `.is_ok()` is true when a count came back, which only a standing dataset gives.
        let (why, what_to_do) = why_and_what_to_do(common_dir, &settling, clone_room.is_ok());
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
