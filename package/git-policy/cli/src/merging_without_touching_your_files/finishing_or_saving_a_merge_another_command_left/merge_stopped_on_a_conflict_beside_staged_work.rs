//! What:
//!  A merge that conflicts in a linked worktree whose index holds staged files the merge does not write:
//! Git makes the stopped merge against a private index and a private Git directory,
//! and the result is then put into the worktree's own,
//! with every staged entry as it was.
//! Why:
//!  Git refuses such a merge because the index differs from `HEAD`,
//! and nobody should have to wait for another file's commit before they merge (`SPEC.md`,
//! "A conflict beside staged files").
//!  The worktree files are written by Git itself,
//! so markers,
//! labels,
//! the message and the rerere record are what Git leaves.
//!  `MERGE_HEAD` never stands beside an index that lacks the merge:
//! Git writes it into the private Git directory,
//! and it reaches the real one only after the real index holds the merge.
//!  A process killed between those steps leaves the private Git directory,
//! which the next command finishes from (`stopped_merge_left_by_a_dead_process.rs`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const outcome = await stopBesideStagedWork({ place, head, reference, region });
//! ```

/// The commands an index is read and written with.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitOutput,
    GitRequest,
};
/// One run of real Git.
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git;
/// Records of the commands this run makes for Git's own hooks and filters.
use crate::waits_logs_names_and_checksums_used_everywhere::recording_the_write_the_program_is_stuck_in::current_step_record::CurrentStepRecord;
/// Who made the private directory,
/// and whether that process still runs.
use crate::waits_logs_names_and_checksums_used_everywhere::who_owns_a_transaction_folder::owner_record_of_a_folder::{
    current_transaction_owner,
    encode_transaction_owner,
};
/// The clock the owner record is stamped with.
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::now_iso;
/// A name no other run's record has.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::random_names::random_uuid;
/// The wait for a lock another program holds,
/// which names its holder.
use crate::waiting_your_turn_to_change_git_files::looking_at_the_index_lock_another_program_holds_and_waiting_for_it_to_go::index_holder_wait::wait_for_index_release_here;
/// The stop a test places between two steps.
use crate::waits_logs_names_and_checksums_used_everywhere::stopping_the_program_at_a_named_step_for_tests::phase_markers_for_crash_tests::{
    Phase,
};
/// Whether the process that made a leftover directory still runs.
use crate::waits_logs_names_and_checksums_used_everywhere::who_owns_a_transaction_folder::owner_record_of_a_folder::{
    OwnerLiveness,
    classify_transaction_owner_record,
    parse_transaction_owner,
};
/// A record read without waiting on a pipe.
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::{
    SMALL_FILE_LIMIT,
    read_plain_file,
};
/// The wait for another merge to give up the claimed name.
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::watching_the_lock_folder::{
    POLL_PAUSE,
    Watch,
};
/// The longest a merge waits for another one.
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::MERGE_LOCK_CEILING;
/// What a dead process left of a stopped merge.
use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::stopped_merge_left_by_a_dead_process::finish_a_stopped_merge;
/// A path as a shell reads it back.
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote;
/// Owned and borrowed operating-system text.
use std::ffi::{
    OsStr,
    OsString,
};
/// A path's own bytes.
use std::os::unix::ffi::OsStrExt;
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
    fields,
    records,
    zero_of,
    copy_the_index,
    reach,
};
/// The steps that put a stopped merge in place,
/// and the lock and private directory they work with.
use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::stopped_merge_put_in_place::{
    PRIVATE_DIRECTORY,
    MOVED_OVER,
    STAGED_IN_ITS_WAY,
    Installed,
    install,
    release_the_lock,
    remove_private,
    unclaimed_name,
};

/// Files of the worktree's Git directory that Git reads while it merges.
const FILES_GIT_READS: &[&str] = &["config.worktree", "FETCH_HEAD", "info/sparse-checkout"];

/// How often the index lock is asked for again after another program took it first,
/// each time after the wait for its holder.
const LOCK_ATTEMPTS: usize = 20;

/// What a stopped merge is made from.
pub(crate) struct TheMergeToStop<'a> {
    /// The real Git,
    /// its environment and the options the person typed before the subcommand.
    pub context: &'a GitContext,
    /// The worktree's own Git directory.
    pub git_dir: &'a Path,
    /// The Git directory all worktrees share.
    pub common_dir: &'a Path,
    /// The top folder of the worktree.
    pub root: &'a Path,
    /// The commit `HEAD` named when the merge was computed.
    pub head: &'a str,
    /// The commit being merged.
    pub target: &'a str,
    /// The branch or commit word the person typed.
    pub reference: &'a str,
    /// The person's own words from `merge` on.
    pub region: &'a [OsString],
}

/// How the attempt to stop the merge ended.
pub(crate) enum StoppedMerge {
    /// The worktree holds the stopped merge,
    /// and these are Git's own status and output.
    Stopped {
        code: i32,
        stdout: String,
        stderr: String,
    },
    /// The branch moved under the merge,
    /// so it is computed again.
    BranchMoved,
    /// Nothing was changed,
    /// for the reason given.
    NotMade(String),
}

/// What:
///  Make the stopped merge and put it into the worktree.
/// Why:
///  The index lock is held from before Git starts until the merge is in place,
/// as Git holds it through its own merge,
/// so no other command stages into the index this one replaces.
/// A commit still lands meanwhile:
/// the commit service moves the branch and brings the index up to date once the lock is free.
pub(crate) fn stop_beside_staged_work(merge: &TheMergeToStop<'_>) -> Result<StoppedMerge, String> {
    let place: Place = Place {
        context: GitContext {
            real_git: merge.context.real_git.clone(),
            overlay: merge.context.overlay.clone(),
            global_prefix: crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::global_arguments::configuration_for_another_worktree(
                merge.context.global_prefix.as_slice(),
            ),
            common_dir: merge.context.common_dir.clone(),
            step_record: CurrentStepRecord::nothing(),
        },
        git_dir: merge.git_dir.to_path_buf(),
        root: merge.root.to_path_buf(),
    };
    let storage: GitOutput = place.run(
        merge.git_dir,
        None,
        &["config", "--get", "extensions.refstorage"],
        None,
    )?;
    let format: &[u8] = storage.stdout.trim_ascii();
    if !format.is_empty() && format != b"files" {
        return Ok(StoppedMerge::NotMade(String::from(
            "this repository keeps its references in a format the wrapper cannot prepare a merge beside",
        )));
    }
    let index: PathBuf = merge.git_dir.join("index");
    let lock: PathBuf = merge.git_dir.join("index.lock");
    let private: PathBuf = merge.git_dir.join(PRIVATE_DIRECTORY);
    remove_unclaimed_leftovers(merge.git_dir);
    // The directory is claimed under its one name only once it says who made it, and the index lock is taken only
    //  after the claim: whoever finds a lock this merge left also finds whose it is.
    let id: String = match random_uuid() {
        Ok(found) => found,
        Err(error) => return Err(error.0),
    };
    let preparing: PathBuf = merge.git_dir.join(unclaimed_name(PRIVATE_DIRECTORY));
    prepare(merge, preparing.as_path(), id.as_str())?;
    reach(Phase::MergeStopPrepared)?;
    if let Err(reason) = claim(&place, preparing.as_path(), private.as_path()) {
        remove_private(preparing.as_path());
        return Ok(StoppedMerge::NotMade(reason));
    }
    reach(Phase::MergeStopClaimed)?;
    // The lock is a second name of a file in the private directory, so a later command can tell this merge's lock from
    //  another program's, and the open file is the proof a stale-lock pass looks for that its holder still runs.
    let held: std::fs::File = match take_the_lock(index.as_path(), lock.as_path(), private.as_path()) {
        Ok(found) => found,
        Err(reason) => {
            remove_private(private.as_path());
            return Ok(StoppedMerge::NotMade(reason));
        }
    };
    reach(Phase::MergeStopLocked)?;
    let made: Result<StoppedMerge, String> = make_and_install(merge, &place, private.as_path(), lock.as_path());
    drop(held);
    release_the_lock(lock.as_path(), private.as_path());
    // A failure after Git wrote the merge keeps the private directory, which the next command finishes from.
    if made.is_ok() || !private.join("MERGE_HEAD").exists() {
        remove_private(private.as_path());
    }
    return made;
}

/// What:
///  Give the prepared directory the one name a worktree has for a merge being stopped,
/// waiting while another merge of this worktree has it.
/// Why:
///  A rename onto a directory that holds files fails,
/// so the rename is the claim and needs no lock of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function claim(place, preparing, claimed): Promise<void>; // throws the reason
/// ```
fn claim(
    place: &Place,
    preparing: &Path,
    claimed: &Path,
) -> Result<(), String> {
    let watch: Option<Watch> = Watch::on(place.git_dir.as_path());
    let began: std::time::Instant = std::time::Instant::now();
    loop {
        let Err(error) = std::fs::rename(preparing, claimed) else {
            return Ok(());
        };
        if !claimed.is_dir() {
            return Err(format!("{} could not be claimed: {error}", claimed.display()));
        }
        // A claim a dead process left is finished or discarded here.
        finish_a_stopped_merge(&place.context, place.git_dir.as_path(), &mut std::io::stderr())?;
        let Some(active) = watch.as_ref() else {
            break;
        };
        if began.elapsed() >= MERGE_LOCK_CEILING {
            break;
        }
        let _woken: bool = active.wait(POLL_PAUSE, OsStr::new(PRIVATE_DIRECTORY));
    }
    return Err(String::from(
        "another merge is still being made in this worktree; run this merge again once it has stopped",
    ));
}

/// What:
///  Remove the prepared directories dead processes left without claiming the name.
/// Why:
///  A kill before the claim leaves one,
/// which holds no lock and stops nothing,
/// and the next stopped merge is when anyone looks.
fn remove_unclaimed_leftovers(git_dir: &Path) {
    let prefix: String = format!("{PRIVATE_DIRECTORY}.");
    let Ok(listed) = std::fs::read_dir(git_dir) else {
        return;
    };
    for found in listed.flatten() {
        let name: OsString = found.file_name();
        let Some(rest) = name.to_str().and_then(|text| return text.strip_prefix(prefix.as_str())) else {
            continue;
        };
        if is_left_by_a_dead_process(found.path().as_path(), rest) {
            remove_private(found.path().as_path());
        }
    }
}

/// Whether the process that made a prepared directory is gone:
/// its record says,
/// or,
/// where it was killed before the record was written,
/// no process has the number the name starts with.
fn is_left_by_a_dead_process(
    directory: &Path,
    rest: &str,
) -> bool {
    let record: PathBuf = directory.join("owner.json");
    let recorded = match read_plain_file(record.as_path(), SMALL_FILE_LIMIT) {
        Ok(bytes) => parse_transaction_owner(bytes.as_slice()),
        Err(_) => None,
    };
    if let Some(owner) = recorded {
        let judged = classify_transaction_owner_record(&owner, record.as_path());
        return matches!(judged, Ok(OwnerLiveness::Dead));
    }
    let number: &str = rest.split('-').next().unwrap_or_default();
    return number.parse::<u32>().is_ok() && !Path::new("/proc").join(number).exists();
}

/// Write the private Git directory.
/// Its index is made later,
/// under the real index's lock.
fn prepare(
    merge: &TheMergeToStop<'_>,
    private: &Path,
    id: &str,
) -> Result<(), String> {
    let what: String = format!("{} could not be written", private.display());
    told(std::fs::create_dir(private), what.as_str())?;
    let owner = told(current_transaction_owner(id, now_iso().as_str()), what.as_str())?;
    told(std::fs::write(private.join("owner.json"), encode_transaction_owner(&owner)), what.as_str())?;
    told(std::fs::write(private.join("reference"), merge.reference), what.as_str())?;
    told(std::fs::write(private.join("head"), merge.head), what.as_str())?;
    told(std::fs::write(private.join("target"), merge.target), what.as_str())?;
    told(std::fs::write(private.join("root"), merge.root.as_os_str().as_bytes()), what.as_str())?;
    let mut common: Vec<u8> = merge.common_dir.as_os_str().as_bytes().to_vec();
    common.push(b'\n');
    told(std::fs::write(private.join("commondir"), common), what.as_str())?;
    told(std::fs::create_dir(private.join("info")), what.as_str())?;
    for name in FILES_GIT_READS {
        match std::fs::copy(merge.git_dir.join(name), private.join(name)) {
            Ok(_) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(format!("{what}: {error}")),
        }
    }
    return Ok(());
}

/// Take the worktree's index lock,
/// waiting for a holder as long as a merge waits.
fn take_the_lock(
    index: &Path,
    lock: &Path,
    private: &Path,
) -> Result<std::fs::File, String> {
    let ours: PathBuf = private.join("lock");
    let file: std::fs::File = told(
        std::fs::File::create(ours.as_path()),
        "the file the index lock is taken with could not be made",
    )?;
    let mut refused: String = String::new();
    for _ in 0..LOCK_ATTEMPTS {
        // The wait blocks while a holder lives, so another attempt follows only a lock that was free and taken again.
        wait_for_index_release_here(index, "merge");
        match std::fs::hard_link(ours.as_path(), lock) {
            Ok(()) => return Ok(file),
            Err(error) => {
                refused = error.to_string();
                if error.kind() != std::io::ErrorKind::AlreadyExists {
                    break;
                }
            }
        }
    }
    return Err(format!(
        "the index lock {} could not be taken: {refused}",
        lock.display()
    ));
}

/// Under the lock:
/// the private index,
/// Git's own merge against it,
/// and the install.
fn make_and_install(
    merge: &TheMergeToStop<'_>,
    place: &Place,
    private: &Path,
    lock: &Path,
) -> Result<StoppedMerge, String> {
    let index: PathBuf = private.join("index");
    let now = place.output(merge.git_dir, None, &["rev-parse", "HEAD"], None)?;
    if now.trim_ascii() != merge.head.as_bytes() {
        return Ok(StoppedMerge::BranchMoved);
    }
    // A merge that concluded or opened while the lock was waited for is read by the next round, which waits for it.
    let unmerged: Vec<u8> = place.output(merge.git_dir, None, &["ls-files", "--unmerged", "-z"], None)?;
    if merge.git_dir.join("MERGE_HEAD").exists() || !unmerged.is_empty() {
        return Ok(StoppedMerge::BranchMoved);
    }
    // A detached `HEAD` stays detached; a branch keeps its name, which Git writes into the message and the markers.
    let branch: GitOutput = place.run(merge.git_dir, None, &["symbolic-ref", "--quiet", "HEAD"], None)?;
    let head: String = if branch.succeeded() {
        format!("ref: {}\n", String::from_utf8_lossy(branch.stdout.trim_ascii()))
    } else {
        format!("{}\n", merge.head)
    };
    told(std::fs::write(private.join("HEAD"), head), "the private HEAD could not be written")?;
    copy_the_index(place, index.as_path())?;
    // The private index is the real one with every staged entry put back to `HEAD`'s, so Git sees an index it can
    //  merge into, and the files it does not merge keep what their entries know of the worktree.
    let staged: Vec<Vec<u8>> = place.differing(index.as_path(), merge.head)?;
    if !staged.is_empty() {
        let tree: Vec<u8> = place.output(
            merge.git_dir,
            None,
            &["ls-tree", "-r", "-z", "--full-tree", merge.head],
            None,
        )?;
        // `ls-tree` prints `mode type id`; `--index-info` reads that form too.
        place.set_entries(
            index.as_path(),
            zero_of(merge.head).as_str(),
            staged.as_slice(),
            records(tree.as_slice()).as_slice(),
        )?;
    }
    let mut arguments: Vec<OsString> = vec![OsString::from("merge"), OsString::from("--no-commit")];
    arguments.extend(merge.region.iter().cloned());
    let mut named: OsString = OsString::from("--git-dir=");
    named.push(private);
    let mut tree: OsString = OsString::from("--work-tree=");
    tree.push(merge.root);
    let mut request: GitRequest = GitRequest::new(merge.root, arguments.as_slice())
        .ends_with_the_starting_thread();
    request.repository_selection = vec![named, tree];
    request.index = Some(index.clone());
    // What a later command finds beside a merge Git did not finish: whether Git had begun to write it.
    told(std::fs::write(private.join("started"), ""), "the start of Git could not be noted")?;
    let ran: GitOutput = told(run_git(&place.context, &request), "git merge could not start")?;
    let stderr: String = String::from_utf8_lossy(ran.stderr.as_slice()).into_owned();
    if !private.join("MERGE_HEAD").exists() {
        return Ok(StoppedMerge::NotMade(format!(
            "Git did not make it: {}",
            stderr.trim()
        )));
    }
    // Listed before the install, while the real index holds these entries and none of the merge's.
    let kept: Vec<u8> = place.output(
        merge.git_dir,
        None,
        &["diff-index", "--cached", "--name-only", "-z", "--no-renames", merge.head],
        None,
    )?;
    reach(Phase::MergeStopMade)?;
    let refused: Option<&str> = match install(place, private, lock)? {
        Installed::InPlace => None,
        Installed::BranchMovedOverIt => Some(MOVED_OVER),
        Installed::StagedInItsWay => Some(STAGED_IN_ITS_WAY),
    };
    if let Some(reason) = refused {
        // Nothing of this merge is to be finished later.
        remove_private(private);
        return Ok(StoppedMerge::NotMade(String::from(reason)));
    }
    return Ok(StoppedMerge::Stopped {
        code: ran.code.unwrap_or(1),
        stdout: String::from_utf8_lossy(ran.stdout.as_slice()).into_owned(),
        stderr: stderr + staged_note(fields(kept.as_slice()).as_slice()).as_str(),
    });
}

/// What:
///  The line that says which staged files a commit without paths would take along.
/// Why:
///  Git never leaves a stopped merge beside staged files,
/// so nobody expects the commit that ends one to hold anything but the merge.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stagedNote(paths: Uint8Array[]): string;
/// ```
fn staged_note(paths: &[Vec<u8>]) -> String {
    if paths.is_empty() {
        return String::new();
    }
    let mut named: Vec<String> = Vec::new();
    for path in paths {
        named.push(shell_quote(path.as_slice()));
    }
    let listed: String = named.join(" ");
    return format!(
        "monochromatic-git-policy-cli: these files were staged before this merge and are not part of it: {listed}. `git commit` without paths and `git merge --continue` would put them into the merge commit; to keep them out, commit them first: `git commit --message <message> -- {listed}`.\n"
    );

}
