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
//! which the next command finishes from (`finish_a_stopped_merge`).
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
/// The fields of a `-z` listing are cut at this byte.
use crate::waits_logs_names_and_checksums_used_everywhere::answering_the_byte_questions_a_scan_of_git_output_asks::the_bytes_that_separate_lines_paths_and_words::is_nul_byte;
/// Who made the private directory,
/// and whether that process still runs.
use crate::waits_logs_names_and_checksums_used_everywhere::who_owns_a_transaction_folder::owner_record_of_a_folder::{
    OwnerLiveness,
    classify_transaction_owner_record,
    current_transaction_owner,
    encode_transaction_owner,
    parse_transaction_owner,
};
/// The clock the owner record is stamped with.
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::now_iso;
/// A name no other run's record has.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::random_names::random_uuid;
/// A file read without waiting on a pipe,
/// and to a bound.
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::{
    SMALL_FILE_LIMIT,
    read_plain_file,
};
/// The flush of a new index before it takes the old one's place.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_made_durable_with_a_sync::flush_file_when_faithful;
/// The wait for a lock another program holds,
/// which names its holder.
use crate::waiting_your_turn_to_change_git_files::looking_at_the_index_lock_another_program_holds_and_waiting_for_it_to_go::index_holder_wait::wait_for_index_release_here;
/// The stop a test places between two steps.
use crate::waits_logs_names_and_checksums_used_everywhere::stopping_the_program_at_a_named_step_for_tests::phase_markers_for_crash_tests::{
    Phase,
    reach_transaction_phase,
};
/// A path as a shell reads it back.
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote;
/// The lines a person reads.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
/// Owned and borrowed operating-system text.
use std::ffi::{
    OsStr,
    OsString,
};
/// A path's own bytes.
use std::os::unix::ffi::OsStrExt;
/// The messages recovery prints.
use std::io::Write;
/// Owned and borrowed filesystem paths.
use std::path::{
    Path,
    PathBuf,
};

/// The private directory of the one stopped merge of a worktree,
/// inside that worktree's Git directory.
/// The index lock is held for as long as it is being made,
/// so there is never a second one.
const PRIVATE_DIRECTORY: &str = "cli-git-stopped-merge";

/// The files Git writes about a stopped merge,
/// in the order they are put into the real Git directory.
/// `MERGE_HEAD` is last:
/// its presence says the whole merge is in place.
const STATE_FILES: &[&str] = &[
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
const LOCK_NAMES: &[&str] = &["lock", "next-lock"];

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

/// What an install or a recovery needs to know of the worktree.
struct Place {
    context: GitContext,
    git_dir: PathBuf,
    root: PathBuf,
}

impl Place {
    /// Run real Git on the worktree with the private or the real Git directory,
    /// from the top folder,
    /// so every listed path is relative to it.
    fn run(
        &self,
        git_dir: &Path,
        index: Option<&Path>,
        arguments: &[&str],
        input: Option<Vec<u8>>,
    ) -> Result<GitOutput, String> {
        let mut named: OsString = OsString::from("--git-dir=");
        named.push(git_dir);
        let mut tree: OsString = OsString::from("--work-tree=");
        tree.push(&self.root);
        let mut request: GitRequest = GitRequest::new(self.root.as_path(), arguments);
        request.repository_selection = vec![named, tree];
        request.index = index.map(Path::to_path_buf);
        request.input = input;
        return run_git(&self.context, &request)
            .map_err(|error| return format!("git {} could not start: {error}", arguments.join(" ")));
    }

    /// The same,
    /// where a failure of Git is a failure of the step.
    fn output(
        &self,
        git_dir: &Path,
        index: Option<&Path>,
        arguments: &[&str],
        input: Option<Vec<u8>>,
    ) -> Result<Vec<u8>, String> {
        let output: GitOutput = self.run(git_dir, index, arguments, input)?;
        if !output.succeeded() {
            return Err(format!(
                "git {} failed: {}",
                arguments.join(" "),
                output.error_text()
            ));
        }
        return Ok(output.stdout);
    }

    /// The paths an index holds differently from `commit`,
    /// unmerged ones included,
    /// and files only announced with `git add --intent-to-add`.
    fn differing(
        &self,
        index: &Path,
        commit: &str,
    ) -> Result<Vec<Vec<u8>>, String> {
        let listed: Vec<u8> = self.output(
            self.git_dir.as_path(),
            Some(index),
            &[
                "diff-index",
                "--cached",
                "--name-only",
                "-z",
                "--no-renames",
                "--ita-visible-in-index",
                commit,
            ],
            None,
        )?;
        return Ok(fields(listed.as_slice()));
    }

    /// Set the entries of `paths` in `index` to those `records` name:
    /// each path is removed first,
    /// then every record of it is added.
    fn set_entries(
        &self,
        index: &Path,
        zero: &str,
        paths: &[Vec<u8>],
        records: &[(Vec<u8>, Vec<u8>)],
    ) -> Result<(), String> {
        let mut input: Vec<u8> = Vec::new();
        for path in paths {
            input.extend_from_slice(format!("0 {zero}\t").as_bytes());
            input.extend_from_slice(path.as_slice());
            input.push(0);
        }
        for (path, entry) in records {
            if paths.contains(path) {
                input.extend_from_slice(entry.as_slice());
                input.push(b'\t');
                input.extend_from_slice(path.as_slice());
                input.push(0);
            }
        }
        self.output(
            self.git_dir.as_path(),
            Some(index),
            &["update-index", "-z", "--index-info"],
            Some(input),
        )?;
        return Ok(());
    }
}

/// The non-empty fields of a `-z` listing.
fn fields(listed: &[u8]) -> Vec<Vec<u8>> {
    let mut found: Vec<Vec<u8>> = Vec::new();
    for field in listed.split(is_nul_byte) {
        if !field.is_empty() {
            found.push(field.to_vec());
        }
    }
    return found;
}

/// Every record of `git ls-files --stage -z` or `git ls-tree -r -z`,
/// as the path and what stands before its tab.
fn records(listed: &[u8]) -> Vec<(Vec<u8>, Vec<u8>)> {
    let mut found: Vec<(Vec<u8>, Vec<u8>)> = Vec::new();
    for field in fields(listed) {
        if let Some(tab) = field.iter().position(|byte| return *byte == b'\t') {
            found.push((field[tab + 1..].to_vec(), field[..tab].to_vec()));
        }
    }
    return found;
}

/// The object id of all zeros,
/// which `update-index --index-info` reads as "remove this path".
fn zero_of(head: &str) -> String {
    return "0".repeat(head.len());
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
    // The directory takes its name only once it says who made it, so no other command reads it half written.
    let id: String = random_uuid().map_err(|error| return error.0)?;
    let preparing: PathBuf = merge.git_dir.join(format!("{PRIVATE_DIRECTORY}.{id}"));
    prepare(merge, preparing.as_path(), id.as_str())?;
    // The lock is a second name of a file in the private directory, so a later command can tell this merge's lock from
    //  another program's, and the open file is the proof a stale-lock pass looks for that its holder still runs.
    let held: std::fs::File = match take_the_lock(index.as_path(), lock.as_path(), preparing.as_path()) {
        Ok(found) => found,
        Err(reason) => {
            remove_private(preparing.as_path());
            return Ok(StoppedMerge::NotMade(reason));
        }
    };
    if let Err(error) = std::fs::rename(preparing.as_path(), private.as_path()) {
        release_the_lock(lock.as_path(), preparing.as_path());
        remove_private(preparing.as_path());
        return Ok(StoppedMerge::NotMade(format!(
            "an earlier stopped merge is still being finished ({error}); run the merge again"
        )));
    }
    let made: Result<StoppedMerge, String> = make_and_install(merge, &place, private.as_path(), lock.as_path());
    drop(held);
    release_the_lock(lock.as_path(), private.as_path());
    // A failure after Git wrote the merge keeps the private directory, which the next command finishes from.
    if made.is_ok() || !private.join("MERGE_HEAD").exists() {
        remove_private(private.as_path());
    }
    return made;
}

/// Write the private Git directory.
/// Its index is made later,
/// under the real index's lock.
fn prepare(
    merge: &TheMergeToStop<'_>,
    private: &Path,
    id: &str,
) -> Result<(), String> {
    let said = |error: std::io::Error| {
        return format!("{} could not be written: {error}", private.display());
    };
    std::fs::create_dir(private).map_err(said)?;
    let owner = current_transaction_owner(id, now_iso().as_str())
        .map_err(|error| return error.to_string())?;
    std::fs::write(private.join("owner.json"), encode_transaction_owner(&owner)).map_err(said)?;
    std::fs::write(private.join("reference"), merge.reference).map_err(said)?;
    std::fs::write(private.join("head"), merge.head).map_err(said)?;
    std::fs::write(private.join("target"), merge.target).map_err(said)?;
    std::fs::write(private.join("root"), merge.root.as_os_str().as_bytes()).map_err(said)?;
    let mut common: Vec<u8> = merge.common_dir.as_os_str().as_bytes().to_vec();
    common.push(b'\n');
    std::fs::write(private.join("commondir"), common).map_err(said)?;
    std::fs::create_dir(private.join("info")).map_err(said)?;
    for name in FILES_GIT_READS {
        match std::fs::copy(merge.git_dir.join(name), private.join(name)) {
            Ok(_) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(said(error)),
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
    let file: std::fs::File = std::fs::File::create(ours.as_path())
        .map_err(|error| return format!("{} could not be made: {error}", ours.display()))?;
    let mut taken: std::io::Result<()> = Ok(());
    for _ in 0..LOCK_ATTEMPTS {
        // The wait blocks while a holder lives, so another attempt follows only a lock that was free and taken again.
        wait_for_index_release_here(index, "merge");
        taken = std::fs::hard_link(ours.as_path(), lock);
        match &taken {
            Ok(()) => return Ok(file),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(_) => break,
        }
    }
    return Err(format!(
        "the index lock {} could not be taken: {}",
        lock.display(),
        taken.err().map(|error| return error.to_string()).unwrap_or_default()
    ));
}

/// Whether the lock in place is this merge's own.
fn is_our_lock(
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
fn release_the_lock(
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

/// Remove the private directory once nothing needs it.
fn remove_private(private: &Path) {
    if let Err(error) = std::fs::remove_dir_all(private) {
        debug(
            "stoppedMerge",
            format!("{} could not be removed: {error}", private.display()).as_str(),
        );
    }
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
    std::fs::write(private.join("HEAD"), head)
        .map_err(|error| return format!("the private HEAD could not be written: {error}"))?;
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
    arguments.extend(merge.region.iter().skip(1).cloned());
    let mut named: OsString = OsString::from("--git-dir=");
    named.push(private);
    let mut tree: OsString = OsString::from("--work-tree=");
    tree.push(merge.root);
    let mut request: GitRequest = GitRequest::new(merge.root, arguments.as_slice())
        .ends_with_the_starting_thread();
    request.repository_selection = vec![named, tree];
    request.index = Some(index.clone());
    let ran: GitOutput = run_git(&place.context, &request)
        .map_err(|error| return format!("git merge could not start: {error}"))?;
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
    if let Installed::BranchMovedOverIt = install(place, private, lock)? {
        // Nothing of this merge is to be finished later.
        remove_private(private);
        return Ok(StoppedMerge::NotMade(String::from(MOVED_OVER)));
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

/// Copy the worktree's index to `to` as one self-contained file.
fn copy_the_index(
    place: &Place,
    to: &Path,
) -> Result<(), String> {
    std::fs::copy(place.git_dir.join("index"), to)
        .map_err(|error| return format!("the index could not be copied: {error}"))?;
    // A split index names a shared file that only its own Git directory holds.
    place.output(
        place.git_dir.as_path(),
        Some(to),
        &["update-index", "--no-split-index"],
        None,
    )?;
    return Ok(());
}

/// A stop a test placed here.
fn reach(phase: Phase) -> Result<(), String> {
    return reach_transaction_phase(phase, None).map_err(|error| return error.to_string());
}

/// What:
///  Put the merge the private Git directory holds into the real one,
/// with the lock held.
/// Why:
///  The index goes first,
/// so a `MERGE_HEAD` never stands beside an index without the merge,
/// and every step can be run again after a kill.
fn install(
    place: &Place,
    private: &Path,
    lock: &Path,
) -> Result<Installed, String> {
    let head: String = read_line(private, "head")?;
    let theirs: PathBuf = private.join("index");
    let changed: Vec<Vec<u8>> = place.differing(theirs.as_path(), head.as_str())?;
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
        if fields(moved.as_slice()).iter().any(|path| return changed.contains(path)) {
            return Ok(Installed::BranchMovedOverIt);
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
    place.set_entries(
        next.as_path(),
        zero_of(head.as_str()).as_str(),
        changed.as_slice(),
        records(stages.as_slice()).as_slice(),
    )?;
    reach(Phase::MergeStopBeforeIndex)?;
    let said = |error: std::io::Error| return format!("the new index could not be written: {error}");
    if let Ok(found) = std::fs::metadata(place.git_dir.join("index")) {
        std::fs::set_permissions(next.as_path(), found.permissions()).map_err(said)?;
    }
    std::fs::File::open(next.as_path())
        .and_then(|file| return flush_file_when_faithful(&file, next.as_path()))
        .map_err(said)?;
    // The new index takes the lock's place under a second name the private directory keeps, so the lock stays known as
    //  this merge's at every instant, and becomes the index in one rename.
    let marked: PathBuf = private.join("next-lock");
    let staged: PathBuf = private.join("next-lock.part");
    for old in [marked.as_path(), staged.as_path()] {
        match std::fs::remove_file(old) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(said(error)),
        }
    }
    std::fs::hard_link(next.as_path(), marked.as_path()).map_err(said)?;
    std::fs::hard_link(next.as_path(), staged.as_path()).map_err(said)?;
    std::fs::rename(staged.as_path(), lock).map_err(said)?;
    std::fs::rename(lock, place.git_dir.join("index"))
        .map_err(|error| return format!("the new index could not be put in place: {error}"))?;
    reach(Phase::MergeStopAfterIndex)?;
    for name in STATE_FILES {
        let from: PathBuf = private.join(name);
        let part: PathBuf = private.join(format!("{name}.part"));
        match std::fs::copy(from.as_path(), part.as_path()) {
            Ok(_) => std::fs::rename(part.as_path(), place.git_dir.join(name))
                .map_err(|error| return format!("{name} could not be put in place: {error}"))?,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(format!("{name} could not be copied: {error}")),
        }
    }
    return Ok(Installed::InPlace);
}

/// How an install ended.
enum Installed {
    /// The index and the state files hold the merge.
    InPlace,
    /// A commit landed on files of this merge meanwhile,
    /// so none of it was put into the index.
    BranchMovedOverIt,
}

/// What a person reads when a commit landed on files of the merge while it was made.
const MOVED_OVER: &str = "a commit landed on files of this merge while it was made, so no merge is open and the index is as that commit left it; files Git wrote may hold part of the merge: compare them with `git status`";

/// One value the private directory records.
fn read_line(
    private: &Path,
    name: &str,
) -> Result<String, String> {
    let path: PathBuf = private.join(name);
    let bytes: Vec<u8> = read_plain_file(path.as_path(), SMALL_FILE_LIMIT)
        .map_err(|error| return format!("{} could not be read: {error}", path.display()))?;
    return Ok(String::from_utf8_lossy(bytes.as_slice()).into_owned());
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
    let recorded = read_plain_file(record.as_path(), SMALL_FILE_LIMIT)
        .ok()
        .and_then(|bytes| return parse_transaction_owner(bytes.as_slice()));
    let lock: PathBuf = git_dir.join("index.lock");
    let Some(owner) = recorded else {
        return Err(format!("{} does not say which process made it", record.display()));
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
    let reference: String = read_line(private.as_path(), "reference")?;
    let target: String = read_line(private.as_path(), "target")?;
    let root: PathBuf = PathBuf::from(OsStr::from_bytes(
        read_plain_file(private.join("root").as_path(), SMALL_FILE_LIMIT)
            .map_err(|error| return format!("the merge's record could not be read: {error}"))?
            .as_slice(),
    ));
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
    if !is_our_lock(lock.as_path(), private.as_path()) && std::fs::symlink_metadata(lock.as_path()).is_ok() {
        // Another program holds the index; a later command finishes the merge.
        return Ok(());
    }
    // `MERGE_MODE` is the last file Git writes of a stopped merge's own state.
    let made: bool = private.join("MERGE_HEAD").exists() && private.join("MERGE_MODE").exists();
    if !made {
        release_the_lock(lock.as_path(), private.as_path());
        remove_private(private.as_path());
        let _noted = writeln!(
            out,
            "monochromatic-git-policy-cli: git merge {reference} was stopped while Git was writing it. No merge is open and the index is as it was, but files of that merge may hold part of it: compare them with `git status`."
        );
        return Ok(());
    }
    if !is_our_lock(lock.as_path(), private.as_path()) {
        std::fs::hard_link(private.join("lock"), lock.as_path())
            .map_err(|error| return format!("the index lock could not be taken: {error}"))?;
    }
    let installed: Installed = install(&place, private.as_path(), lock.as_path())?;
    release_the_lock(lock.as_path(), private.as_path());
    remove_private(private.as_path());
    let sentence: &str = match installed {
        Installed::InPlace => {
            "was stopped before its conflict was recorded; it is recorded now, with the staged files as they were"
        }
        Installed::BranchMovedOverIt => MOVED_OVER,
    };
    let _noted = writeln!(
        out,
        "monochromatic-git-policy-cli: git merge {reference}: {sentence}."
    );
    return Ok(());
}
