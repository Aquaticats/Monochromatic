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
///  What a person can do about a clone that is still settling,
///  to stand after "Ways forward:"
///  or "What to do:".
///  `&str` is borrowed text and `String` is owned text.
/// Why:
///  An add run for a gone worktree would make a new worktree nobody asked for,
///  so only a standing one is finished by the add.
///  For a gone one the settling command does not fit:
///  it refuses while the clone stands,
///  stops at the missing registration once the clone is gone,
///  and never destroys the origin snapshot.
///  The commit service's pass does all three for a proof refusal whose clone is gone,
///  and it settles no other reason.
///  The notice and `doctor` both ask this one function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theNextStepForASettlingClone(slot: string, record: Binding): string
/// ```
pub(crate) fn the_next_step_for_a_settling_clone(
    slot: &str,
    record: &BindingRecord,
) -> String {
    if !the_worktree_is_gone(record) {
        // `format!` builds the text with the slot in its place.
        return format!("run the add again at `{slot}`");
    }
    // `.as_bytes()` views the text as the raw bytes the quoter takes.
    let dataset: String = shell_quote(record.clone_dataset.as_bytes());
    let confirmed: String = format!(
        "after confirming the clone and everything in it may be lost, run `zfs destroy -r -- {dataset}`"
    );
    if record.settle_reason == Some(SettleReason::Proof) {
        return format!(
            "{confirmed}, then commit in this repository: the commit service's next pass destroys the origin snapshot and removes the records"
        );
    }
    let origin: String = shell_quote(record.origin_snapshot.as_bytes());
    return format!(
        "{confirmed} and `zfs destroy -- {origin}`, which frees the room; the records of the slot stay"
    );
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "whether_the_recorded_worktree_is_gone_tests.rs"]
mod tests;
