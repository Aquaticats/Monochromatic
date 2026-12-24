//! What:
//!  Finishes or discards a stopped merge beside staged files whose process died.
//! Why:
//!  Every command runs this before it reads the index.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! if (aStoppedMergeWaits(gitDir)) finishAStoppedMerge(context, gitDir, stderr);
//! ```

/// The commands an index is read and written with.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
};
/// Who made the private directory,
/// and whether that process still runs.
use crate::waits_logs_names_and_checksums_used_everywhere::who_owns_a_transaction_folder::owner_record_of_a_folder::{
    OwnerLiveness,
    classify_transaction_owner_record,
    parse_transaction_owner,
};
/// A file read without waiting on a pipe,
/// and to a bound.
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::{
    SMALL_FILE_LIMIT,
    read_plain_file,
};
/// Owned and borrowed operating-system text.
use std::ffi::{
    OsStr,
};
/// A path's own bytes.
use std::os::unix::ffi::OsStrExt;
/// The device and number that tell one file from another.
use std::os::unix::fs::MetadataExt;
/// The messages recovery prints.
use std::io::Write;
/// Owned and borrowed filesystem paths.
use std::path::{
    Path,
    PathBuf,
};
/// Git run on the worktree with the private or the real Git directory,
/// and the listings read from it.
use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::stopped_merge_git_runs::{
    Place,
    told,
};
/// The steps that put a stopped merge in place,
/// and the lock and private directory they work with.
use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::stopped_merge_put_in_place::{
    PRIVATE_DIRECTORY,
    MOVED_OVER,
    STAGED_IN_ITS_WAY,
    Installed,
    install,
    is_our_lock,
    release_the_lock,
    remove_private,
    read_line,
};

/// Whether the open file is still the one its path names.
fn is_the_same_file(
    open: &std::fs::File,
    path: &Path,
) -> bool {
    let (Ok(held), Ok(there)) = (open.metadata(), std::fs::metadata(path)) else {
        return false;
    };
    return held.dev() == there.dev() && held.ino() == there.ino();
}

/// Whether a stopped merge was left half put in place in this worktree.
pub(crate) fn a_stopped_merge_waits(git_dir: &Path) -> bool {
    return git_dir.join(PRIVATE_DIRECTORY).is_dir();
}

/// What:
///  Finish or discard what a dead process left of a stopped merge.
/// Why:
///  Git's merge ran to its end if the private directory holds its last file,
/// so the install is run again;
/// otherwise nothing of the merge reached the index,
/// and the person is told which files Git may have written.
pub(crate) fn finish_a_stopped_merge(
    context: &GitContext,
    git_dir: &Path,
    out: &mut dyn Write,
) -> Result<(), String> {
    let private: PathBuf = git_dir.join(PRIVATE_DIRECTORY);
    let record: PathBuf = private.join("owner.json");
    let recorded = match read_plain_file(record.as_path(), SMALL_FILE_LIMIT) {
        Ok(bytes) => parse_transaction_owner(bytes.as_slice()),
        Err(_) => None,
    };
    let lock: PathBuf = git_dir.join("index.lock");
    let Some(owner) = recorded else {
        // Another command finished the merge and gave the name up while this one looked.
        if !private.is_dir() {
            return Ok(());
        }
        return Err(format!(
            "{} does not say which process made it",
            record.display()
        ));
    };
    let Ok(liveness) = classify_transaction_owner_record(&owner, record.as_path()) else {
        return Err(format!(
            "whether the process {} names still runs cannot be told",
            record.display()
        ));
    };
    if liveness == OwnerLiveness::Alive {
        return Ok(());
    }
    // One command at a time finishes it: two that install together would write one new index from both.
    //  The lock ends with the process that holds it, so a finisher that is killed holds nobody up.
    let Ok(finishing) = std::fs::File::open(record.as_path()) else {
        return Ok(());
    };
    if finishing.try_lock().is_err() || !is_the_same_file(&finishing, record.as_path()) {
        return Ok(());
    }
    let reference: String = read_line(private.as_path(), "reference")?;
    let target: String = read_line(private.as_path(), "target")?;
    let top: Vec<u8> = told(
        read_plain_file(private.join("root").as_path(), SMALL_FILE_LIMIT),
        "the stopped merge's record could not be read",
    )?;
    let root: PathBuf = PathBuf::from(OsStr::from_bytes(top.as_slice()));
    let place: Place = Place {
        context: GitContext {
            global_prefix: Vec::new(),
            ..context.clone()
        },
        git_dir: git_dir.to_path_buf(),
        root,
    };
    let landed: bool = place
        .run(
            git_dir,
            None,
            &["merge-base", "--is-ancestor", target.as_str(), "HEAD"],
            None,
        )?
        .succeeded();
    if git_dir.join("MERGE_HEAD").exists() || landed {
        release_the_lock(lock.as_path(), private.as_path());
        remove_private(private.as_path());
        return Ok(());
    }
    // `MERGE_MODE` is the last file Git writes of a stopped merge's own state.
    let made: bool = private.join("MERGE_HEAD").exists() && private.join("MERGE_MODE").exists();
    if !made {
        // Nothing of it is in the index, so another program's lock is no reason to keep the name claimed.
        let sentence: &str = if private.join("started").exists() {
            "was stopped while Git was writing it. No merge is open and the index is as it was, but files of that merge may hold part of it: compare them with `git status`"
        } else {
            "was stopped before Git began it; nothing was changed"
        };
        release_the_lock(lock.as_path(), private.as_path());
        remove_private(private.as_path());
        let _noted = writeln!(
            out,
            "monochromatic-git-policy-cli: git merge {reference}: it {sentence}."
        );
        return Ok(());
    }
    if !is_our_lock(lock.as_path(), private.as_path())
        && std::fs::symlink_metadata(lock.as_path()).is_ok()
    {
        // Another program holds the index; a later command finishes the merge.
        return Ok(());
    }
    if !is_our_lock(lock.as_path(), private.as_path()) {
        told(
            std::fs::hard_link(private.join("lock"), lock.as_path()),
            "the index lock could not be taken",
        )?;
    }
    let installed: Installed = install(&place, private.as_path(), lock.as_path())?;
    release_the_lock(lock.as_path(), private.as_path());
    remove_private(private.as_path());
    let sentence: &str = match installed {
        Installed::InPlace => {
            "was stopped before its conflict was recorded; it is recorded now, with the staged files as they were"
        }
        Installed::BranchMovedOverIt => MOVED_OVER,
        Installed::StagedInItsWay => STAGED_IN_ITS_WAY,
    };
    let _noted = writeln!(
        out,
        "monochromatic-git-policy-cli: git merge {reference}: {sentence}."
    );
    return Ok(());
}
