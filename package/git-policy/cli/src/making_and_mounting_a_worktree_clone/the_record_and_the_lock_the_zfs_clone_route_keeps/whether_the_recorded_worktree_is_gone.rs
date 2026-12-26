//! What:
//!  Whether the worktree a binding record names is gone:
//!  its slot folder and its Git registration both.
//! Why:
//!  The commit service settles a proof-refused clone only then,
//!  and `doctor` words what a person can do by the same answer,
//!  so the two ask one function.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const gone = theWorktreeIsGone(record);
//! ```

/// The record that names the two paths.
use super::binding_record::BindingRecord;
/// The reason a settle was begun for.
use super::binding_words::SettleReason;
/// Import the pool's number for one dataset.
/// What:
///     `DatasetGuid` is a whole number ZFS gives a dataset when it is made and never changes.
///     A name,
///     its sibling,
///     can be given to another dataset.
/// Why:
///     A destroy is advised only for the dataset the record's GUID names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { DatasetGuid } from './dataset-guid';
/// ```
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
/// Import the shell quoting of one word.
/// What:
///     `shell_quote` writes bytes as one word a shell reads back unchanged.
/// Why:
///     A person pastes the commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { shellQuote } from './shell-words';
/// ```
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote;
/// Import the types that carry a path's exact bytes.
/// What:
///     `OsStr` is borrowed text as the operating system holds it,
///     the sibling of the always-UTF-8 `str`.
///     `OsStrExt` adds `from_bytes` on Unix,
///     and `as _` brings it in without a name.
/// Why:
///     A recorded path is looked at without decoding it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `fs.lstatSync(buffer)`.
/// ```
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt as _;
/// Import the borrowed path type.
/// What:
///     `Path` is a borrowed filesystem path;
///     its owned sibling is `PathBuf`.
/// Why:
///     The bytes are viewed as a path for the one look.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: paths are strings.
/// ```
use std::path::Path;

/// What:
///     Whether the path these bytes name is known to be absent.
///     `&[u8]` is a borrowed run of raw bytes,
///     not `&str`,
///     which must be UTF-8 text.
///     `OsStr::from_bytes` views the bytes as the operating system's text without decoding them,
///     and `Path::new` views that text as a path.
/// Why:
///     The record keeps a path's exact bytes,
///     so nothing has to be decoded or guessed.
///     Only `NotFound` is absence:
///     any other error leaves the worktree not known gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function onePathIsGone(bytes: Buffer): boolean
/// ```
fn one_path_is_gone(bytes: &[u8]) -> bool {
    // `symlink_metadata` asks about the name itself and follows no link there.
    // `match` takes each variant of the answer apart.
    return match std::fs::symlink_metadata(Path::new(OsStr::from_bytes(bytes))) {
        Ok(_found) => false,
        Err(error) => error.kind() == std::io::ErrorKind::NotFound,
    };
}

/// What:
///     Whether the slot folder and the Git registration are both gone.
///     `.as_deref()` views `Option<Vec<u8>>` as `Option<&[u8]>`,
///     and `.is_none_or(...)` is true for "none recorded" or when the function answers true.
/// Why:
///     A record with no registration has none left to look for;
///     a recorded one must be seen to be absent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return onePathIsGone(record.slot) && (record.registration === undefined || onePathIsGone(record.registration));
/// ```
pub(crate) fn the_worktree_is_gone(record: &BindingRecord) -> bool {
    // `&` lends the recorded bytes without copying them.
    return one_path_is_gone(&record.slot)
        && record.registration.as_deref().is_none_or(one_path_is_gone);
}

/// What:
///  What the clone's recorded name answered when the pool was last asked.
///  An `enum` is one of several named cases;
///  `u64` (not `u32` or `i64`) is the width ZFS counts transaction groups in,
///  and `String` (not the borrowed `&str`) owns the words of a failed read.
/// Why:
///  Another dataset may stand at the name by now,
///  and only the dataset the record names may be advised away.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheNameAnswers = { guid: DatasetGuid; createtxg: bigint } | 'no-dataset' | { unread: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum TheNameAnswers {
    /// A dataset stands at the name.
    ADataset {
        /// Its GUID.
        guid: DatasetGuid,
        /// The transaction group that created it.
        createtxg: u64,
    },
    /// The pool lists no dataset of that name.
    NoDataset,
    /// The pool could not be asked.
    Unread(String),
}

/// What:
///  A command line that destroys one object only while its name still answers one GUID.
///  `&str` is borrowed text;
///  the answer is an owned `String`.
///  `-r` also destroys the object's own snapshots,
///  and `""` adds no flag.
/// Why:
///  `zfs destroy` takes a name and no GUID,
///  and the name can change hands between the reading of a notice and the typing.
///  `test` and `&&` mean the same in sh,
///  bash,
///  zsh and fish.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const guardedDestroy = (name: string, guid: bigint, flag: string) => `test ... && zfs destroy ${flag}-- ${name}`;
/// ```
pub(crate) fn guarded_destroy(
    name: &str,
    guid: DatasetGuid,
    flag: &str,
) -> String {
    // `.as_bytes()` views the text as the raw bytes the quoter takes; `shell_quote` makes one shell word of them.
    let quoted: String = shell_quote(name.as_bytes());
    // `format!` builds the text with each value in its place; `.file_name()` is the GUID's digits.
    return format!(
        "`test \"$(zfs get -H -p -o value guid -- {quoted})\" = {} && zfs destroy {flag}-- {quoted}`",
        guid.file_name()
    );
}

/// What:
///  What a person can do about a clone that is still settling,
///  to stand after "Ways forward:"
///  or "What to do:".
/// Why:
///  An add run for a gone worktree would make a new worktree nobody asked for,
///  so only a standing one is finished by the add.
///  For a gone one the settling command does not fit:
///  it refuses while the clone stands,
///  stops at the missing registration once the clone is gone,
///  and never destroys the origin snapshot.
///  The commit service's pass does all three for a proof refusal whose clone is gone,
///  and it settles no other reason.
///  A destroy is named only where the name answers the recorded GUID and creation group.
///  The notice and `doctor` both ask this one function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theNextStepForASettlingClone(slot: string, record: Binding, live: TheNameAnswers): string
/// ```
pub(crate) fn the_next_step_for_a_settling_clone(
    slot: &str,
    record: &BindingRecord,
    live: &TheNameAnswers,
) -> String {
    if !the_worktree_is_gone(record) {
        return format!("run the add again at `{slot}`");
    }
    // `&str` borrows the record's own text.
    let name: &str = record.clone_dataset.as_str();
    // The read-only command that shows what stands at the name.
    let look: String = format!(
        "look at what `{name}` names with `zfs get -H -p -o property,value guid,createtxg,origin -- {}`",
        shell_quote(name.as_bytes())
    );
    // What:     `let (Some(a), Some(b)) = (x, y) else` takes both values out of two `Option`s or leaves.
    // Why:      A record without them has nothing to compare the live dataset with.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (record.cloneGuid === undefined || record.cloneCreatetxg === undefined) return noIdentity;
    // ```
    let (Some(guid), Some(createtxg)) = (record.clone_guid, record.clone_createtxg) else {
        return format!(
            "{look}; the record keeps no GUID and creation group to compare it with, so nothing is to be destroyed on this record's word"
        );
    };
    let by_proof: bool = record.settle_reason == Some(SettleReason::Proof);
    // What:     `match` takes the three cases apart; `&` borrows the answer, and `*` reads a number out of a borrow.
    // Why:      Only the recorded dataset leaves this `match`; every other answer ends the function.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (live.kind) { case 'dataset': ...; case 'no-dataset': return ...; case 'unread': return ...; }
    // ```
    match live {
        TheNameAnswers::ADataset {
            guid: found,
            createtxg: group,
        } if *found == guid && *group == createtxg => {}
        TheNameAnswers::ADataset {
            guid: found,
            createtxg: group,
        } => {
            return format!(
                "{look}; it answers GUID {} at transaction group {group}, and the record names GUID {} at transaction group {createtxg}, so it is not shown to be this record's clone and nothing is to be destroyed on this record's word",
                found.file_name(),
                guid.file_name()
            );
        }
        TheNameAnswers::NoDataset => {
            if by_proof {
                return format!(
                    "commit in this repository: the pool lists no dataset `{name}`, so the commit service's next pass destroys the origin snapshot and removes the records"
                );
            }
            return format!(
                "look for the clone with `zfs list -H -o name,origin`: the pool lists no dataset `{name}`; the origin snapshot and the records of the slot stay"
            );
        }
        TheNameAnswers::Unread(why) => {
            // What:     `.replace` answers a copy with every occurrence changed.
            // Why:      `doctor` cuts a kept sentence at its last "Ways forward:", so borrowed words must not hold one.
            let said: String = why.replace("Ways forward:", "ways forward:");
            return format!(
                "{look}; it could not be read ({said}), so it is not shown to be this record's clone and nothing is to be destroyed on this record's word"
            );
        }
    }
    let confirmed: String = format!(
        "after confirming the clone and everything in it may be lost, run {} (`zfs destroy` takes a name and no GUID, so this line reads the GUID again and destroys only while the name still answers the recorded one; a change between that read and the destroy is not covered)",
        guarded_destroy(name, guid, "-r ")
    );
    if by_proof {
        return format!(
            "{confirmed}, then commit in this repository: the commit service's next pass destroys the origin snapshot and removes the records"
        );
    }
    // What:     `match` on an `Option`: `Some` holds the snapshot's recorded GUID, `None` holds nothing.
    // Why:      Without it the snapshot at that name cannot be told from another, so no command names it.
    return match record.origin_snapshot_guid {
        Some(origin) => format!(
            "{confirmed} and {}, which frees the room; the records of the slot stay",
            guarded_destroy(record.origin_snapshot.as_str(), origin, "")
        ),
        None => format!(
            "{confirmed}; the origin snapshot `{}` stays, because the record keeps no GUID to know it by, and the records of the slot stay",
            record.origin_snapshot
        ),
    };
}

/// What:
///  The ways forward for a clone that is still settling,
///  as they stand now.
/// Why:
///  The service settles only a clone whose worktree is gone,
///  so only there does mending its proof help,
///  and the notice and `doctor` say it alike.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theWaysForward = (slot, record, live) => (gone ? 'fix ... or ' : '') + theNextStep(slot, record, live);
/// ```
pub(crate) fn the_ways_forward(
    slot: &str,
    record: &BindingRecord,
    live: &TheNameAnswers,
) -> String {
    // What:     `if` is an expression here: its chosen branch is the value.
    // Why:      A proof can be mended only for a proof refusal the service will look at again.
    let before: &str = if the_worktree_is_gone(record) {
        "fix what the proof names so the service settles the clone, or "
    } else {
        ""
    };
    return format!(
        "{before}{}",
        the_next_step_for_a_settling_clone(slot, record, live)
    );
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "whether_the_recorded_worktree_is_gone_tests.rs"]
mod tests;
