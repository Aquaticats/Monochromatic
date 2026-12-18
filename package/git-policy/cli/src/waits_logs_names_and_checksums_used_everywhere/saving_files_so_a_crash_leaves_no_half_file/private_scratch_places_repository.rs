//! What:
//!  The repository scratch directory,
//!  the paths a later attempt may use,
//!  and the helpers the scratch places share.
//! Why:
//!  The scratch places keep their per-user functions in `private_scratch_places.rs`;
//!  the repository scratch and its sweeps live here.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const directory = prepareRepositoryScratch(commonDirectory, names);
//! ```

/// The stale age and the sweep of stale entries.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_private_scratch_folder_and_the_stale_entries_a_sweep_removes::{
    SCRATCH_STALE_AFTER,
    TAG,
    assert_private_directory,
    sweep_stale,
};
/// Private directory creation.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_or_folder_the_account_alone_may_read_and_write::create_private_directory;
/// Debug lines for problems that never fail a command.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
/// Removing one scratch entry within its ceiling.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::scratch_entry_removal::{
    Removal,
    SCRATCH_REMOVAL_CEILING,
    remove_within,
};
use std::path::{
    Path,
    PathBuf,
};
use std::time::{
    Duration,
    SystemTime,
};

/// What:
///  The names the scratch places are made under,
///  which the program that keeps scratch passes in:
///  the folder inside the user's state directory,
///  the word the program's own sentences about it begin with,
///  the folder of repository scratch together with the name an earlier release gave it,
///  and the prefix a commit's scratch tree inside that folder is named with.
/// Why:
///  Every one of those names is the program's,
///  and a library that wrote one itself could not stand beside another program,
///  so they arrive as one value and this file spells none of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ScratchPlaceNames = { stateFolder: string; messagePrefix: string; repositoryFolder: string; earlierRepositoryFolder: string; commitTreePrefix: string };
/// ```
#[derive(Clone, Copy, Debug)]
pub struct ScratchPlaceNames<'a> {
    /// The folder the user's scratch lives in,
    ///  inside the state directory the environment names.
    pub state_folder: &'a str,
    /// What this program's own sentences about that folder begin with.
    pub message_prefix: &'a str,
    /// The folder inside a Git common directory that holds repository scratch.
    pub repository_folder: &'a str,
    /// The name an earlier release gave that folder,
    ///  whose entries a sweep still collects.
    pub earlier_repository_folder: &'a str,
    /// The prefix a commit's scratch tree is named with,
    ///  which a sweep reads to tell such a tree from the place's other entries.
    pub commit_tree_prefix: &'a str,
}

/// What:
///  Puts the file in append mode:
/// every write goes to the end of the file,
/// whatever offset the writer last left.
/// Why:
///   The callers give clones of the file to a child as its standard error,
/// and the child and any helper it starts share one offset:
/// a write at a position another process has moved past overwrites that process's line (measured:
/// a leader's line was lost in 5 of 150 runs of a leader and a helper writing to one shared file at a 20% CPU quota,
/// and in none of 300 runs in append mode,
/// `process/output_capture.rs`).
/// The mode belongs to the open file,
/// so every clone has it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fcntl(fd, F_SETFL, fcntl(fd, F_GETFL) | O_APPEND);
/// ```
pub(super) fn append_only(file: &std::fs::File) -> std::io::Result<()> {
    use std::os::unix::io::AsRawFd;
    // SAFETY: the descriptor belongs to `file`, which outlives both calls; `F_GETFL` and `F_SETFL` take no pointers.
    let flags: libc::c_int = unsafe { libc::fcntl(file.as_raw_fd(), libc::F_GETFL) };
    if flags < 0 {
        return Err(std::io::Error::last_os_error());
    }
    // SAFETY: as above.
    if unsafe { libc::fcntl(file.as_raw_fd(), libc::F_SETFL, flags | libc::O_APPEND) } < 0 {
        return Err(std::io::Error::last_os_error());
    }
    return Ok(());
}

/// How many commit scratch trees one command makes before it stops,
/// and why.
/// Why this figure:
///  A tree is refused only when a sweep had already taken the claim on that very name,
///  and a sweep is what removes a tree of a command that is gone:
///  three attempts meet three sweeps on names this command alone makes,
///  and a fourth would mean sweeps are removing this command's trees as fast as it makes them,
///  where the honest answer is to say so rather than keep making trees nobody can keep.
pub(crate) const THE_TREES_A_COMMAND_MAKES_AT_MOST: usize = 3;

/// What:
///  The path the next attempt of one command may build in,
///  emptied for it.
/// Why:
///  A rebuild needs the first attempt's shadow and conclusion copies gone before it writes into those names,
///  and a removal of them that has not finished keeps its thread and its claim
///  (`scratch_entry_removal.rs`,
///  `remove_within`;
///  `tree_held_by_a_live_process.rs`).
///  The old tree is moved aside,
///  and the aside is removed bounded;
///  the answer is the path only when the next attempt may write there,
///  and nothing when it may not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const path = thePathTheNextAttemptMayUse(tree, ceiling); // the path, or undefined
/// ```
pub(crate) fn the_path_the_next_attempt_may_use(
    tree: PathBuf,
    ceiling: Duration,
) -> Option<PathBuf> {
    // What: The old tree is moved aside in one step, and only the aside is removed.
    // Why:  A removal that has not finished keeps its thread and its claim, so the name it was given is not free until it
    //       ends; a rename is one step that cannot be half done, so the name the next attempt writes is free the moment
    //       this returns, whatever the old removal goes on doing at the aside's name
    //       (the same rule the leftover handling above follows).
    let parent: &Path = tree.parent()?;
    let name: String = match tree.file_name() {
        Some(name) => name.to_string_lossy().into_owned(),
        None => String::new(),
    };
    let aside: PathBuf = parent.join(format!(
        "{name}.going-{}",
        crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::random_names::random_uuid()
            .unwrap_or_default()
    ));
    match std::fs::rename(tree.as_path(), aside.as_path()) {
        Ok(()) => {
            match remove_within(aside.as_path(), ceiling) {
                Removal::Finished => {}
                Removal::Unfinished => debug(
                    TAG,
                    format!(
                        "the next attempt's tree is free; what was at {} is still being removed after {ceiling:?}",
                        aside.display()
                    )
                    .as_str(),
                ),
                Removal::Failed(error) => debug(
                    TAG,
                    format!(
                        "what was at {} is left to a later sweep: {error}",
                        aside.display()
                    )
                    .as_str(),
                ),
            }
            return Some(tree);
        }
        // Nothing is at the name, so nothing is removing anything there and the next attempt may have it.
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Some(tree),
        // The name cannot be moved aside, so the removal is asked for where it is and the path is handed on only when it ended.
        Err(error) => {
            debug(
                TAG,
                format!(
                    "{} cannot be moved aside ({error}), so its removal is asked for where it is",
                    tree.display()
                )
                .as_str(),
            );
            return match remove_within(tree.as_path(), ceiling) {
                Removal::Unfinished => None,
                _ended => Some(tree),
            };
        }
    }
}

/// What:
///  Create the repository scratch directory beside the common Git directory's other private storage,
///  check that it is private,
///  sweep its stale entries,
///  and return it.
/// Why:
///   Git input for a commit transaction is written there:
///  it is on the repository's own device,
///  needs no environment variable,
///  and is collected with the repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function prepareRepositoryScratch(commonDir: string): Promise<string>;
/// ```
pub fn prepare_repository_scratch(
    common_dir: &Path,
    names: ScratchPlaceNames<'_>,
) -> std::io::Result<PathBuf> {
    let directory: PathBuf = prepare_repository_scratch_for_a_commit(common_dir, names)?;
    sweep_repository_scratch(common_dir, names);
    return Ok(directory);
}

/// What:
///  Create the repository scratch directory beside the common Git directory's other private storage,
///  check that it is private,
///  and return it,
///  collecting nothing.
/// Why:
///   A commit makes its own tree and never reads what a collection answered,
///  so the listing and the question to the file system per entry are free work on its path:
///  they were 13,482 ms of the 48 wrapped commits of 2026-11-11T12:33:40Z to 13:15:27Z,
///  4,775 ms in one
///  (`doc/planning/cli-git-commit-latency-under-many-agents.md`,
///  "The causes,
/// ranked by the time they cost").
///  The resident service collects beside its landing loop
///  (`service_repository_scratch_sweep.rs`),
///  so nothing a command killed at any instruction left is lost,
///  and no commit waits for the collection.
///  Every other caller keeps the collecting form above.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function prepareRepositoryScratchForACommit(commonDir: string): Promise<string>; // no sweep
/// ```
pub fn prepare_repository_scratch_for_a_commit(
    common_dir: &Path,
    names: ScratchPlaceNames<'_>,
) -> std::io::Result<PathBuf> {
    let directory: PathBuf = common_dir.join(names.repository_folder);
    proved_or_made_private(directory.as_path())?;
    return Ok(directory);
}

/// What:
///  Prove `directory` is this account's private directory,
///  making it first when it is not there,
///  in the fewest round trips to the device that hold the proof.
/// Why:
///  A commit writes the private index and the conclusion copies inside this directory,
///  so it must be this account's and closed to other accounts before anything of the commit is written there,
///  and a directory that was there already may be another account's or carry a loosened mode.
///  A directory this call makes needs no proof after it:
///  `mkdir` gives the new directory to this account with mode `0700` less the umask,
///  so the proof would be a round trip the device answers with what the call already did.
///  The proof comes first and the creation only when there is nothing to prove,
///  because a proof of the directory found there is what a commit waits for when it exists,
///  which is every commit but the first.
///  The audit of 2026-11-12 charged 8,594 ms of one 9,892 ms commit to this preparation,
///  and each metadata call is a round trip a stalled device can hold for seconds
///  (`doc/planning/cli-git-commit-latency-under-many-agents.md`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// proveOrMakePrivate(directory); // throws when another account owns it
/// ```
fn proved_or_made_private(directory: &Path) -> std::io::Result<()> {
    match assert_private_directory(directory) {
        Ok(()) => return Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }
    match create_private_directory(directory) {
        Ok(()) => return Ok(()),
        // Another process made it between the proof and this creation, so it is proved as any directory found there is.
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
            return assert_private_directory(directory);
        }
        Err(error) => return Err(error),
    }
}

/// What:
///  Collect what earlier commands left in the repository scratch directory,
///  and in the folder an earlier release made under its own name,
///  and answer how many entries went.
/// Why:
///   A process killed between making a scratch file and removing it leaves the file behind,
///  and nothing else would ever collect it.
///  The work is housekeeping no command reads,
/// so it is a job of its own that a command may run off its own path
///  (`service_repository_scratch_sweep.rs`).
///  A directory that is not there collects nothing and is no failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const removed = sweepRepositoryScratch(commonDir);
/// ```
pub fn sweep_repository_scratch(
    common_dir: &Path,
    names: ScratchPlaceNames<'_>,
) -> usize {
    let directory: PathBuf = common_dir.join(names.repository_folder);
    let removed: usize = sweep_stale(
        directory.as_path(),
        SystemTime::now(),
        SCRATCH_STALE_AFTER,
        SCRATCH_REMOVAL_CEILING,
        names.commit_tree_prefix,
    );
    sweep_earlier_repository_scratch(common_dir, names);
    return removed;
}

/// What:
///  Sweep the repository scratch folder an earlier release made,
///  whose name the caller passes in,
///  by the rules of this release's own:
/// it must be a real directory of this user (a looser mode is tightened),
/// entries older than `SCRATCH_STALE_AFTER` go,
/// and everything else stays,
/// including entries dated in the future and the folder itself.
/// Nothing is made under the earlier name,
/// and a folder
///  that fails the check is left alone and logged,
/// because the command that asked for scratch must not fail over a folder it does not use.
/// Why:
///   The folder is in the Git directory the repository scratch is in,
/// the earlier release's commands wrote there and nothing else would ever collect what a killed one left (owner,
/// 2026-11-07,
/// "Pair the names":
/// one set of rules,
/// and nothing deleted that those rules would keep).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await sweepStale(await privateDirectoryOrNothing(join(commonDir, names.earlierRepositoryFolder)), STALE_AFTER)
/// ```
fn sweep_earlier_repository_scratch(
    common_dir: &Path,
    names: ScratchPlaceNames<'_>,
) {
    let earlier: PathBuf = common_dir.join(names.earlier_repository_folder);
    match std::fs::symlink_metadata(&earlier) {
        Ok(_) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return,
        Err(error) => {
            debug(
                TAG,
                format!("could not inspect {}: {error}", earlier.display()).as_str(),
            );
            return;
        }
    }
    if let Err(error) = assert_private_directory(earlier.as_path()) {
        debug(
            TAG,
            format!("will not sweep {}: {error}", earlier.display()).as_str(),
        );
        return;
    }
    sweep_stale(
        earlier.as_path(),
        SystemTime::now(),
        SCRATCH_STALE_AFTER,
        SCRATCH_REMOVAL_CEILING,
        names.commit_tree_prefix,
    );
}
