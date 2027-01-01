//! What:
//!  The private Git directory of a merge stopped beside staged files,
//!  and the steps that put what it holds into the worktree's own.
//! Why:
//!  A kill between two steps leaves a state the same steps finish.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const installed = install(place, privateDirectory, lock);
//! ```

/// A file read without waiting on a pipe,
/// and to a bound.
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::{
    SMALL_FILE_LIMIT,
    read_plain_file,
};
/// The flush of a new index before it takes the old one's place.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_made_durable_with_a_sync::flush_file_when_faithful;
/// The stop a test places between two steps.
use crate::waits_logs_names_and_checksums_used_everywhere::stopping_the_program_at_a_named_step_for_tests::phase_markers_for_crash_tests::{
    Phase,
};
/// The lines a person reads.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
/// Owned and borrowed filesystem paths.
/// The paths of a merge,
/// looked up without a walk of the list.
use std::collections::{
    HashMap,
    HashSet,
};
/// A file name,
/// compared with the claimed one.
use std::ffi::OsStr;
/// A name no other run's directory has.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::random_names::random_uuid;
use std::path::{
    Path,
    PathBuf,
};
/// Git run on the worktree with the private or the real Git directory,
/// and the listings read from it.
use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::stopped_merge_git_runs::{
    Place,
    told,
    fields,
    records,
    zero_of,
    copy_the_index,
    reach,
};

/// The private directory of the one stopped merge of a worktree,
/// inside that worktree's Git directory.
/// The index lock is held for as long as it is being made,
/// so there is never a second one.
pub(crate) const PRIVATE_DIRECTORY: &str = "cli-git-stopped-merge";

/// The files Git writes about a stopped merge,
/// in the order they are put into the real Git directory.
/// `MERGE_HEAD` is last:
/// its presence says the whole merge is in place.
pub(crate) const STATE_FILES: &[&str] = &[
    "AUTO_MERGE",
    "ORIG_HEAD",
    "MERGE_RR",
    "MERGE_MSG",
    "MERGE_MODE",
    "MERGE_HEAD",
];

/// The files of the private directory that `index.lock` is ever a second name of:
/// the empty one the lock is taken with,
/// and the one holding the new index.
pub(crate) const LOCK_NAMES: &[&str] = &["lock", "next-lock"];

/// Whether the lock in place is this merge's own.
pub(crate) fn is_our_lock(
    lock: &Path,
    private: &Path,
) -> bool {
    use std::os::unix::fs::MetadataExt;
    let Ok(there) = std::fs::symlink_metadata(lock) else {
        return false;
    };
    for name in LOCK_NAMES {
        if let Ok(ours) = std::fs::symlink_metadata(private.join(name))
            && there.dev() == ours.dev()
            && there.ino() == ours.ino()
        {
            return true;
        }
    }
    return false;
}

/// Give the lock back,
/// only while it is still this merge's.
pub(crate) fn release_the_lock(
    lock: &Path,
    private: &Path,
) {
    if is_our_lock(lock, private)
        && let Err(error) = std::fs::remove_file(lock)
    {
        debug(
            "stoppedMerge",
            format!("{} could not be removed: {error}", lock.display()).as_str(),
        );
    }
}

/// Remove a private directory once nothing needs it.
/// The claimed name is given up in one rename first,
/// so a kill part way through the removal leaves no half-removed directory under that name.
pub(crate) fn remove_private(private: &Path) {
    let mut doomed: PathBuf = private.to_path_buf();
    if private.file_name() == Some(OsStr::new(PRIVATE_DIRECTORY)) {
        let renamed: PathBuf = private.with_file_name(unclaimed_name(PRIVATE_DIRECTORY));
        match std::fs::rename(private, renamed.as_path()) {
            Ok(()) => doomed = renamed,
            Err(error) => {
                debug(
                    "stoppedMerge",
                    format!("{} could not be renamed: {error}", private.display()).as_str(),
                );
                return;
            }
        }
    }
    if let Err(error) = std::fs::remove_dir_all(doomed.as_path()) {
        debug(
            "stoppedMerge",
            format!("{} could not be removed: {error}", doomed.display()).as_str(),
        );
    }
}

/// A name no other private directory has,
/// which starts with the number of the process that made it.
pub(crate) fn unclaimed_name(claimed: &str) -> String {
    let id: String = match random_uuid() {
        Ok(found) => found,
        Err(_) => String::from("unnamed"),
    };
    return format!("{claimed}.{}-{id}", std::process::id());
}

/// One value the private directory records.
pub(crate) fn read_line(
    private: &Path,
    name: &str,
) -> Result<String, String> {
    let path: PathBuf = private.join(name);
    let bytes: Vec<u8> = told(
        read_plain_file(path.as_path(), SMALL_FILE_LIMIT),
        "the stopped merge's record could not be read",
    )?;
    return Ok(String::from_utf8_lossy(bytes.as_slice()).into_owned());
}

/// How an install ended.
pub(crate) enum Installed {
    /// A file of this merge holds a staged change that is not the merge's,
    /// so none of it was put into the index.
    StagedInItsWay,
    /// The index and the state files hold the merge.
    InPlace,
    /// A commit landed on files of this merge meanwhile,
    /// so none of it was put into the index.
    BranchMovedOverIt,
}

/// The entries of a listing under the path each names,
/// in the listing's order.
fn by_path(listed: &[(Vec<u8>, Vec<u8>)]) -> HashMap<&[u8], Vec<&[u8]>> {
    let mut found: HashMap<&[u8], Vec<&[u8]>> = HashMap::new();
    for (path, entry) in listed {
        found
            .entry(path.as_slice())
            .or_default()
            .push(entry.as_slice());
    }
    return found;
}

/// What a person reads when a file of the merge holds a staged change of its own.
pub(crate) const STAGED_IN_ITS_WAY: &str = "a file of this merge holds a staged change that is not the merge's, so no merge is open and the index is as it was; files Git wrote may hold part of the merge: compare them with `git status`";

/// What a person reads when a commit landed on files of the merge while it was made.
pub(crate) const MOVED_OVER: &str = "a commit landed on files of this merge while it was made, so no merge is open and the index is as that commit left it; files Git wrote may hold part of the merge: compare them with `git status`";

/// What:
///  Put the merge the private Git directory holds into the real one,
/// with the lock held.
/// Why:
///  The index goes first,
/// so a `MERGE_HEAD` never stands beside an index without the merge,
/// and every step can be run again after a kill.
pub(crate) fn install(
    place: &Place,
    private: &Path,
    lock: &Path,
) -> Result<Installed, String> {
    let head: String = read_line(private, "head")?;
    let theirs: PathBuf = private.join("index");
    let changed: Vec<Vec<u8>> = place.differing(theirs.as_path(), head.as_str())?;
    let mut written_by_the_merge: HashSet<&[u8]> = HashSet::new();
    for path in &changed {
        written_by_the_merge.insert(path.as_slice());
    }
    let now: String = String::from_utf8_lossy(
        place
            .output(place.git_dir.as_path(), None, &["rev-parse", "HEAD"], None)?
            .trim_ascii(),
    )
    .into_owned();
    if now != head {
        let moved: Vec<u8> = place.output(
            place.git_dir.as_path(),
            None,
            &[
                "diff-tree",
                "-r",
                "--name-only",
                "-z",
                "--no-renames",
                head.as_str(),
                now.as_str(),
            ],
            None,
        )?;
        for path in fields(moved.as_slice()) {
            if written_by_the_merge.contains(path.as_slice()) {
                return Ok(Installed::BranchMovedOverIt);
            }
        }
    }
    let next: PathBuf = private.join("next-index");
    // After a kill `next-index` can be a second name of the live index, which copying onto it would empty.
    match std::fs::remove_file(next.as_path()) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(format!("{} could not be removed: {error}", next.display())),
    }
    copy_the_index(place, next.as_path())?;
    let stages: Vec<u8> = place.output(
        place.git_dir.as_path(),
        Some(theirs.as_path()),
        &["ls-files", "--stage", "-z"],
        None,
    )?;
    // A path of the merge whose entry is neither `HEAD`'s nor the merge's was staged by someone, after a kill or at a
    //  path a folder rename of the merge reaches: replacing it could drop the only copy of those bytes.
    let held: Vec<u8> = place.output(
        place.git_dir.as_path(),
        Some(next.as_path()),
        &["ls-files", "--stage", "-z"],
        None,
    )?;
    let mine: Vec<(Vec<u8>, Vec<u8>)> = records(held.as_slice());
    let merged: Vec<(Vec<u8>, Vec<u8>)> = records(stages.as_slice());
    let mine_by_path: HashMap<&[u8], Vec<&[u8]>> = by_path(mine.as_slice());
    let merged_by_path: HashMap<&[u8], Vec<&[u8]>> = by_path(merged.as_slice());
    for path in place.differing(next.as_path(), head.as_str())? {
        if written_by_the_merge.contains(path.as_slice())
            && mine_by_path.get(path.as_slice()) != merged_by_path.get(path.as_slice())
        {
            return Ok(Installed::StagedInItsWay);
        }
    }
    place.set_entries(
        next.as_path(),
        zero_of(head.as_str()).as_str(),
        changed.as_slice(),
        records(stages.as_slice()).as_slice(),
    )?;
    reach(Phase::MergeStopBeforeIndex)?;
    let what: &str = "the new index could not be written";
    if let Ok(found) = std::fs::metadata(place.git_dir.join("index")) {
        told(
            std::fs::set_permissions(next.as_path(), found.permissions()),
            what,
        )?;
    }
    let written: std::fs::File = told(std::fs::File::open(next.as_path()), what)?;
    told(flush_file_when_faithful(&written, next.as_path()), what)?;
    // The new index takes the lock's place under a second name the private directory keeps, so the lock stays known as
    //  this merge's at every instant, and becomes the index in one rename.
    let marked: PathBuf = private.join("next-lock");
    let staged: PathBuf = private.join("next-lock.part");
    for old in [marked.as_path(), staged.as_path()] {
        match std::fs::remove_file(old) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(format!("{what}: {error}")),
        }
    }
    told(std::fs::hard_link(next.as_path(), marked.as_path()), what)?;
    told(std::fs::hard_link(next.as_path(), staged.as_path()), what)?;
    told(std::fs::rename(staged.as_path(), lock), what)?;
    told(
        std::fs::rename(lock, place.git_dir.join("index")),
        "the new index could not be put in place",
    )?;
    reach(Phase::MergeStopAfterIndex)?;
    for name in STATE_FILES {
        let from: PathBuf = private.join(name);
        let part: PathBuf = private.join(format!("{name}.part"));
        match crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::copy_file_bytes_by_reading_and_writing(
            from.as_path(),
            part.as_path(),
        ) {
            Ok(_) => told(
                std::fs::rename(part.as_path(), place.git_dir.join(name)),
                "a file of the merge could not be put in place",
            )?,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(format!("{name} could not be copied: {error}")),
        }
    }
    return Ok(Installed::InPlace);
}
