//! What:
//!  What any scratch folder of this wrapper must be and what it sheds:
//!  the check that a folder is this account's private directory,
//!  how old an entry must be before a preparation removes it,
//!  the sweep that removes the stale entries of one folder,
//!  oldest first,
//!  each within a ceiling,
//!  and which commit scratch trees a later command removes,
//!  as against which it leaves alone because the command that made them may still be reading them.
//!  A commit tree is the one entry of a scratch place the age rule is not left to the caller:
//!  a commit can hold its tree for as long as a person leaves an editor open in the scratch repository,
//!  so a command renews its tree while it lives
//!  (`service_scratch_renewal.rs`),
//!  and a tree goes only once it has not been written for `SCRATCH_TREE_ABANDONED_AFTER`
//!  and no request the service holds still names it
//!  (`service_scratch_trees_of_queued_requests.rs`).
//!  What an entry of a commit tree is named the program states and this file receives:
//!  the prefix of that name is a field of the names a caller hands in,
//!  and what an identity may hold is here.
//! Why:
//!  `scratch_location.rs` says where the two scratch folders are and prepares them;
//!  what a folder must be before anything of this account is written in it,
//!  and what a later command collects out of it,
//!  are the same for the per-user folder and the repository one,
//! so they are here and both callers read one rule.
//!  The sweep runs on every preparation,
//!  so what a killed process left does not accumulate without bound.
//!  Reading the process that made a tree instead asked `/proc` a question that cannot answer this:
//!  a killed client's tree was collected at once,
//! from under the landing that still needed it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const s = await lstat(path); // throws unless a directory of this account, mode 0700
//! const stale = (await readdir(dir)).filter(mayGo).sort(byAge).slice(0, 8);
//! for (const entry of stale) await removeWithin(entry, ceiling);
//! ```

/// The mode a private directory ends with,
/// and the call that sets it,
/// which only Unix has.
#[cfg(unix)]
#[cfg(unix)]
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_or_folder_the_account_alone_may_read_and_write::{
    PRIVATE_DIRECTORY_MODE,
    protect_path,
};
/// Debug lines for problems that never fail a command.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
/// What a sweep's removal body is.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::tree_held_by_a_live_process::SweepRemovalBody;
/// What one removal answered,
/// and the call that removes one entry within the ceiling the caller gives it.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::scratch_entry_removal::{
    Removal,
};
/// The record of which paths a preparation proved private,
/// which the check below notes in a test build.
#[cfg(test)]
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::private_scratch_places::test_proofs;
/// Whether a request the service holds still names a tree,
/// which a tree is spared by.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::service_scratch_trees_of_queued_requests::is_held;
/// The folder's path and the path of one entry in it,
/// and the clock their ages are measured on.
use std::path::{
    Path,
    PathBuf,
};
use std::time::{
    Duration,
    SystemTime,
};

/// The tag of this module's diagnostics,
///  which names the job these lines are about:
///  the scratch folder and its sweep.
/// Why:
///  The program's own name is the field every rendered line already carries,
///  which the program states,
///  so the tag says nothing about it
///  and a library that wrote the program's name here could not stand beside another program.
pub(crate) const TAG: &str = "scratch";

/// How old an entry must be before a preparation removes it:
///  far longer than any command of the wrapper runs,
/// so a live process never loses a file.
/// Measured:
/// the longest command in the commit timing log (1,051 commits,
/// 2026-11-02T09:01:37Z to 2026-11-03T15:10:12Z) took 750.6 s and the longest worktree add in the
///  add timing log (48 adds) 539.7 s;
/// a day is about a hundred times the longest.
/// The patience for an owner of another namespace
///  (`FOREIGN_OWNER_PATIENCE`,
/// twice `MERGE_LOCK_CEILING`) is far under a day.
/// A wait for a live program's lock ends at a ceiling:
/// one minute (`LANDING_LOCK_CEILING`,
/// `MERGE_LOCK_CEILING`) or ten for the service's own hold (`SERVICE_HOLD_CEILING`,
/// `wait_ceilings.rs`),
/// so no command that waits on one comes near this age.
///  Kept as the coordinator's pick under the owner's delegation,
/// open to the owner's veto (`doc/planning/cli-git-shipped-limits-audit.md`,
/// "Sizes and ages of the service's own housekeeping").
pub const SCRATCH_STALE_AFTER: Duration = Duration::from_secs(24 * 60 * 60);

/// What:
///  Whether a byte may appear in a request identity or a scratch directory identity:
/// an ASCII letter or digit,
/// or a hyphen.
/// Why:
///  Both are used in file names,
///  so no identity can name a path,
///  and a name that holds something else is never taken for a scratch directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isIdentityByte = (byte: number) => /[A-Za-z0-9-]/.test(String.fromCharCode(byte));
/// ```
pub fn is_identity_byte(byte: &u8) -> bool {
    return byte.is_ascii_alphanumeric() || *byte == b'-';
}

/// How old a commit scratch tree must be before any command may remove it.
///  Measured:
/// the longest whole commit in the commit timing log of 2026-11-03 was 750.6 s,
///  and `ANSWER_CEILING` ends every wait of a commit at 20 minutes
///  (`wait_ceilings.rs`);
///  a live command renews its tree every `SCRATCH_REFRESH_EVERY`,
///  so only a tree whose command is gone reaches this age,
///  the longest a landing reads one (a whole commit at `ANSWER_CEILING`) is far below it,
///  and a tree this service still holds for a queued request is kept against every collection of it
///  (`service_scratch_trees_of_queued_requests.rs`).
///  Two hours is six times that ceiling.
pub const SCRATCH_TREE_ABANDONED_AFTER: Duration = Duration::from_secs(2 * 60 * 60);

/// The most entries one sweep removes,
/// so collecting what earlier commands left never becomes the work this command is doing.
///  Measured:
/// a commit's scratch tree of 2026-11-09 held 9,081,951 bytes in three files on this host,
///  so eight of them are about 73 MiB,
///  and the next command removes the next eight.
pub const SCRATCH_TREES_REMOVED_PER_COMMAND: usize = 8;

/// How long before `now` the entry was last modified,
/// or nothing when the time cannot be told or lies in the future.
fn age_before(
    metadata: &std::fs::Metadata,
    now: SystemTime,
) -> Option<Duration> {
    let modified: SystemTime = metadata.modified().ok()?;
    return now.duration_since(modified).ok();
}

/// Whether `path` is named as one of this program's commit scratch trees:
/// the prefix its caller states,
/// and an identity of letters,
/// digits and dashes.
fn names_a_trees_file(
    path: &Path,
    commit_tree_prefix: &str,
) -> bool {
    let Some(name) = path.file_name().and_then(std::ffi::OsStr::to_str) else {
        return false;
    };
    let Some(identity) = name.strip_prefix(commit_tree_prefix) else {
        return false;
    };
    return !identity.is_empty() && identity.as_bytes().iter().all(is_identity_byte);
}

/// What:
///  Whether the entry at `path`,
/// listed with `metadata`,
/// may be removed now.
/// Why:
///   Two rules that disagree undo each other,
///  so the sweep of a scratch place and every other collection ask this one question.
///  A commit tree goes once it has not been written for `SCRATCH_TREE_ABANDONED_AFTER`
///  and no request this service holds still names it:
///  its command renews it while it lives,
///  the landing that reads it does so inside that age,
///  and a request whose answer was lost before it landed keeps its tree out of a collection's reach,
///  however old it is,
///  until the service is done with that request.
///  Every other entry of a scratch place is the wrapper's own and goes by the age the caller gives it,
///  because nothing else ever collects it.
///  An entry whose age cannot be told,
///  and one dated in the future,
///  is never old enough:
/// a wrong clock must not delete live files.
///  The prefix a commit tree is named with is the caller's (`ScratchPlaceNames`):
///  a library that spelled it could not stand beside another program,
///  so the program states it and this file reads it as one value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mayGo(entry, metadata, now, day, commitTreePrefix) // true when nothing may still read it
/// ```
pub fn may_go(
    path: &Path,
    metadata: &std::fs::Metadata,
    now: SystemTime,
    max_age: Duration,
    commit_tree_prefix: &str,
) -> bool {
    let age: Option<Duration> = age_before(metadata, now);
    let tree: bool = names_a_trees_file(path, commit_tree_prefix) && metadata.is_dir();
    // A tree one of this service's requests still lands on is nobody's but that request's, however long its queue.
    if tree && is_held(path) {
        return false;
    }
    let allowed: Duration = if tree {
        SCRATCH_TREE_ABANDONED_AFTER
    } else {
        max_age
    };
    // What: The age is the whole of the question this function answers; who holds the tree is the removal's to ask.
    // Why:  A forward step of the clock, as time synchronisation makes after a suspend and a resume, makes the tree of a
    //       commit that is running look hours old, and a look that let go here would let the removal take that tree under its
    //       commit: every sweep removes through `remove_as_a_sweep`, which takes the claim and keeps it through the removal
    //       (`tree_held_by_a_live_process.rs`).
    //       Asking the claim here as well would be a second question whose answer nobody uses, and a reader would take it for
    //       the guard.
    return match age {
        Some(found) => found > allowed,
        None => false,
    };
}

/// What:
///  Accept `path` only if it is a real directory (not a link) of this user that no one else can enter,
///  tightening a looser mode of a directory this user owns.
/// Why:
///   Another account that could write into the directory could plant a link or read the files,
///  and a link in place of the directory could redirect every write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const s = await lstat(path); if (!s.isDirectory() || s.uid !== process.geteuid()) throw ...; if (s.mode & 0o077) await chmod(path, 0o700);
/// ```
#[cfg(unix)]
pub(crate) fn assert_private_directory(path: &Path) -> std::io::Result<()> {
    // `MetadataExt` gives the owner and the mode bits.
    use std::os::unix::fs::MetadataExt;
    // A control reads which paths were proved and which were never asked about
    //  (`scratch_location_privacy_proofs_test_support.rs`).
    #[cfg(test)]
    test_proofs::note(path);
    let metadata: std::fs::Metadata = std::fs::symlink_metadata(path)?;
    if !metadata.is_dir() {
        return Err(std::io::Error::other(
            "it is a link or a file, not a directory",
        ));
    }
    // SAFETY: `geteuid` has no preconditions.
    let owner: u32 = unsafe { libc::geteuid() };
    if metadata.uid() != owner {
        return Err(std::io::Error::other("it belongs to another account"));
    }
    if metadata.mode() & 0o077 != 0 {
        protect_path(path, PRIVATE_DIRECTORY_MODE)?;
    }
    return Ok(());
}

/// What:
///  Accept `path` only if it is a real directory.
/// Why:
///   Ownership and modes are Unix notions;
///  other platforms keep their inherited access rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (!(await lstat(path)).isDirectory()) throw ...;
/// ```
// UNTESTED ON WINDOWS: no gate compiles or runs this branch (the crate does not build for Windows; README, Requirements).
#[cfg(not(unix))]
pub(crate) fn assert_private_directory(path: &Path) -> std::io::Result<()> {
    if !std::fs::symlink_metadata(path)?.is_dir() {
        return Err(std::io::Error::other(
            "it is a link or a file, not a directory",
        ));
    }
    return Ok(());
}

/// The order two stale entries are removed in:
/// the older one first,
/// so a machine that keeps making them loses the oldest.
fn older_first(
    left: &(SystemTime, PathBuf),
    right: &(SystemTime, PathBuf),
) -> std::cmp::Ordering {
    return left.0.cmp(&right.0);
}

/// What:
///  Remove every entry of `directory` last modified more than `max_age` before `now`,
///  within `ceiling` for each entry,
///  and return how many it removed.
///  A link is removed itself and never followed;
///  a directory is removed with its contents.
/// Why:
///   A process killed between making a scratch file and removing it leaves the file behind,
///  and nothing else would ever collect it.
///  The directory belongs to the wrapper alone,
///  so every entry in it is the wrapper's;
///  an entry modified in the future is kept,
///  because a wrong clock must not delete live files.
///  Each removal goes through `remove_within`,
///  so an entry whose deletion stalls costs the caller `ceiling` and no more,
///  and what did not finish stays for a later sweep.
///  Which entry may go is `may_go`'s to decide,
///  the same decision the collection a preparation does makes,
///  so a tree whose owner still runs is kept however old it is.
///  At most `SCRATCH_TREES_REMOVED_PER_COMMAND` entries go per call,
///  oldest first,
///  so a backlog left by killed commands delays one command by that many removals and never by its whole length.
///  The prefix a commit tree is named with is the caller's,
///  as it is for `may_go`:
///  a library that spelled the program's own name could not stand beside another program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stale = (await readdir(dir)).filter(mayGo).sort(byAge).slice(0, 8);
/// for (const entry of stale) await removeWithin(entry, ceiling);
/// ```
pub fn sweep_stale(
    directory: &Path,
    now: SystemTime,
    max_age: Duration,
    ceiling: Duration,
    commit_tree_prefix: &str,
) -> usize {
    let entries: std::fs::ReadDir = match std::fs::read_dir(directory) {
        Ok(found) => found,
        Err(error) => {
            debug(
                TAG,
                format!(
                    "could not list {} for stale entries: {error}",
                    directory.display()
                )
                .as_str(),
            );
            return 0;
        }
    };
    // What may go, in the order it goes: the oldest first, so the entries a machine keeps making are the ones that survive.
    let mut stale: Vec<(SystemTime, PathBuf)> = Vec::new();
    for listed in entries {
        let entry: std::fs::DirEntry = match listed {
            Ok(found) => found,
            Err(error) => {
                debug(
                    TAG,
                    format!(
                        "could not read an entry of {}: {error}",
                        directory.display()
                    )
                    .as_str(),
                );
                continue;
            }
        };
        let path: PathBuf = entry.path();
        let metadata: std::fs::Metadata = match std::fs::symlink_metadata(&path) {
            Ok(found) => found,
            Err(error) => {
                debug(
                    TAG,
                    format!("could not inspect {}: {error}", path.display()).as_str(),
                );
                continue;
            }
        };
        // One decision, shared with the collection a preparation does: a commit tree stays while the command that made it runs,
        //  however old it is, and every other entry of the place goes by its age.
        if !may_go(path.as_path(), &metadata, now, max_age, commit_tree_prefix) {
            continue;
        }
        stale.push((metadata.modified().unwrap_or(SystemTime::UNIX_EPOCH), path));
    }
    stale.sort_by(older_first);
    let mut removed: usize = 0;
    for (_, path) in stale.iter().take(SCRATCH_TREES_REMOVED_PER_COMMAND) {
        // What: A sweep removes a stale entry only while it holds the claim on it, and holds it until the removal is over.
        // Why:  A forward step of the wall clock makes a tree a command wrote moments ago look hours old;
        //       a sweep that looked and let go would then remove the tree under the live command that claimed it in between
        //       (`tree_held_by_a_live_process.rs`, `remove_as_a_sweep`).
        match crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::tree_held_by_a_live_process::remove_as_a_sweep(
            path.as_path(),
            RemovalWithinCeiling { ceiling },
        ) {
            crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::tree_held_by_a_live_process::SweptRemoval::Removed(Removal::Finished) => removed += 1,
            crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::tree_held_by_a_live_process::SweptRemoval::Removed(Removal::Unfinished) => debug(
                TAG,
                format!(
                    "the stale {} was still being removed after {ceiling:?}",
                    path.display()
                )
                .as_str(),
            ),
            crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::tree_held_by_a_live_process::SweptRemoval::Removed(Removal::Failed(error)) => debug(
                TAG,
                format!("could not remove the stale {}: {error}", path.display()).as_str(),
            ),
            crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::tree_held_by_a_live_process::SweptRemoval::HeldByALiveProcess => {}
        }
    }
    return removed;
}

/// What:
///  One removal that runs within the control's ceiling.
/// Why:
///  The sweep's removal body carries its ceiling in a named type rather than a closure this crate cannot keep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RemovalWithinCeiling { constructor(readonly ceiling: Duration) {} }
/// ```
struct RemovalWithinCeiling {
    /// How long the removal may wait before it goes on alone.
    ceiling: Duration,
}

impl SweepRemovalBody for RemovalWithinCeiling {
    fn remove(
        self,
        path: &Path,
        claim: Option<crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::tree_held_by_a_live_process::HeldTree>,
    ) -> Removal {
        return crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::scratch_entry_removal::remove_within_keeping(
            path,
            self.ceiling,
            claim,
        );
    }
}

/// Which entries may go is controlled in the test module.
#[cfg(test)]
#[path = "a_private_scratch_folder_and_the_stale_entries_a_sweep_removes_tests.rs"]
mod tests;
