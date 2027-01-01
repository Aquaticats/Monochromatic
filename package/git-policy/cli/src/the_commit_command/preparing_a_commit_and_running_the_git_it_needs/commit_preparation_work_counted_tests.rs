//! What:
//!  The work the preparation's whole-pathset questions do,
//!  counted:
//!  the Git starts the two questions about the real index make over named paths,
//!  the words the staging of a named selection puts on Git's command line,
//!  the Git start the ignored-path question makes over the same paths,
//!  the bytes a second policy pass reads again,
//!  and the turns of request lines one pass over many candidates takes to the object reader.
//! Why:
//!  A mend that is said to remove work is only proven by a control that counts that work before it and after it:
//! the same fixture,
//!  the same named paths,
//!  and a recorder that answers what really started.
//!  Each count is the smallest shape that shows the thing,
//! and the figures are this file's own:
//! what the issue's page measures at 20,000 paths is the same count at a size one control can hold.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(starts.filter((start) => start.startsWith('diff-index'))).toEqual([]);
//! ```
#![cfg(unix)]

use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::candidates_that_need_a_private_index::CandidateRequest;
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::one_long_lived_cat_file_process as candidate_reader;
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_index_checks::carry_selected_staged_additions;
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_index_selection::IndexSelection;
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_named_ignored_files::named_ignored_files;
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_selection_staging::add_selected_paths;
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_staged_deletions::staged_deletions_present_on_disk;
use crate::reading_what_a_commit_would_save::building_the_private_index_keeping_the_timing_figures_and_making_the_message::private_index_request::CaptureIndexes;
use crate::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::content_offered_to_policies::{
    ContentState,
    LifecycleContent,
};
use crate::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::running_policies_in_order::PolicyOutcome;
use crate::running_every_check_in_order::the_built_in_policies::policy_final_newline::check_final_newline;
use crate::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::policy_test_support::{
    ScriptedFacts,
    scripted_facts,
};
use crate::waits_logs_names_and_checksums_used_everywhere::why_the_engine_failed_and_where_a_policy_runs::points_at_which_policies_run::Trigger;
use crate::the_real_git_and_the_stand_ins_a_control_starts::recording_git::{
    recorded_starts,
    recording_context,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::git_text;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::fixture_environment_naming_a_cache_place::isolated_overlay;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::reading_what_git_saved_on_disk::what_preparing_and_landing_a_commit_agree_on_and_when_it_was_captured::transaction_journal::TransactionMode;
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};

/// How many files one counted fixture holds.
///  It is more than one command line of a handful of paths and small enough that the whole file is quick;
/// the count a mend removes grows with the paths,
/// and this control holds the count rather than the size.
const COUNTED_FILES: usize = 40;

/// How many directories those files are spread over.
const COUNTED_DIRECTORIES: usize = 4;

/// What:
///  How many turns of the object reader a pass spends before it asks for one candidate's bytes.
/// Why:
///  The staged listing compares the index against the commit `HEAD` names,
///  and that name travels to the same reader as one request of its own;
///  the control counts the candidate turns beside it rather than folding the two figures into one number.
const TURNS_BEFORE_THE_CANDIDATES: usize = 1;

/// The repository-relative path of counted file `number`.
fn counted_path(number: usize) -> String {
    return format!("d{:02}/f{:03}.txt", number % COUNTED_DIRECTORIES, number);
}

/// The repository-relative paths of every counted file,
/// in the order a commit names them.
fn counted_paths() -> Vec<String> {
    let mut paths: Vec<String> = Vec::new();
    for number in 0..COUNTED_FILES {
        paths.push(counted_path(number));
    }
    return paths;
}

/// The same paths as the operating-system text a command line carries.
fn counted_elements() -> Vec<OsString> {
    return counted_paths()
        .iter()
        .map(|path| {
            return OsString::from(path.as_str());
        })
        .collect();
}

/// What:
///  A fixture repository holding every counted file,
///  committed once,
/// and the commit the files were committed in.
/// Why:
///  The questions count what they start over a named selection of files the index holds,
///  which is the state of a repository a commit names unchanged paths in.
fn committed_files(root: &Path) -> (PathBuf, String) {
    let repo: PathBuf = repository(root, "repo");
    for path in counted_paths() {
        let file: PathBuf = repo.join(path.as_str());
        std::fs::create_dir_all(file.parent().expect("a parent directory")).expect("directories");
        std::fs::write(file, format!("base {path}\n")).expect("file");
    }
    git(repo.as_path(), &["add", "--all"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=base"]);
    let base: String = git_text(repo.as_path(), &["rev-parse", "HEAD"]);
    return (repo, base);
}

/// The selection an explicit-path commit of `elements` makes.
fn named_selection<'selection>(
    elements: &'selection [OsString],
    base: &'selection str,
) -> IndexSelection<'selection> {
    return IndexSelection {
        mode: TransactionMode::ExplicitPath,
        pathspecs: elements,
        pathspec_file: None,
        pathspec_file_nul: false,
        stage_into_index: false,
        stage_tracked_changes: false,
        base_revision: base,
    };
}

/// What:
///  The recorder with the in-process readers left on,
///  and the repository whose Git directory holds the input of a start that carries one.
/// Why:
///  The shared recording context switches the readers off,
///  which sends every question to Git by design;
///  a control that counts the starts a reader saves needs them on,
///  and a start that carries standard input writes it under the repository's own scratch directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { context, log } = recordingContext(root); return { context: { ...context, overlay: isolatedOverlay(), commonDir: join(repo, '.git') }, log };
/// ```
fn recording_context_with_readers_on(
    root: &Path,
    repo: &Path,
) -> (GitContext, PathBuf) {
    let (recorded, log): (GitContext, PathBuf) = recording_context(root);
    let context: GitContext = GitContext {
        overlay: isolated_overlay(),
        common_dir: Some(repo.join(".git")),
        ..recorded
    };
    return (context, log);
}

/// Every start the recorder logged whose command is `command`.
fn starts_of(
    log: &Path,
    command: &str,
) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for start in recorded_starts(log) {
        if start.starts_with(command) {
            found.push(start);
        }
    }
    return found;
}

/// The words one recorded start carried,
/// which is what the operating system had to receive.
fn words_of(start: &str) -> Vec<&str> {
    return start.split(' ').collect();
}

/// What:
///  The staged-deletion question and the additions question,
///  both asked about named paths the real index holds,
///  start no Git at all.
/// Why:
///  Both answers are in the real index and the base index this command already holds:
///  a path the real index holds cannot carry a staged deletion,
///  and a path both indexes hold is no addition.
///  A start here is the whole cost of a question over 20,000 named paths.
#[test]
fn the_two_questions_about_the_real_index_start_no_git_for_named_paths() {
    let root: PathBuf = fixture("counted-questions-named");
    let (repo, base): (PathBuf, String) = committed_files(root.as_path());
    let (context, log): (GitContext, PathBuf) =
        recording_context_with_readers_on(root.as_path(), repo.as_path());
    let elements: Vec<OsString> = counted_elements();
    let selection: IndexSelection<'_> = named_selection(elements.as_slice(), base.as_str());
    let real_index: PathBuf = repo.join(".git").join("index");
    // The base index is the real index here: nothing is staged, so the private index holds exactly the base's entries,
    //  which is the state the commit's own private index is in when the additions question is asked.
    let indexes: CaptureIndexes = CaptureIndexes {
        captured_index: repo.join(".git").join("captured.index"),
        commit_index: repo.join(".git").join("base.index"),
        object_directory: repo.join(".git").join("objects"),
    };
    std::fs::copy(real_index.as_path(), indexes.captured_index.as_path())
        .expect("a copy of the real index");
    std::fs::copy(real_index.as_path(), indexes.commit_index.as_path())
        .expect("a copy of the index reset to the base");
    let present: Vec<Vec<u8>> = staged_deletions_present_on_disk(
        &context,
        repo.as_path(),
        repo.as_path(),
        real_index.as_path(),
        base.as_str(),
        elements.as_slice(),
    )
    .expect("the staged-deletion question is answered");
    assert_eq!(
        present,
        Vec::<Vec<u8>>::new(),
        "no named path carries a staged deletion"
    );
    carry_selected_staged_additions(&context, repo.as_path(), &indexes, &selection)
        .expect("the additions question is answered");
    // The carry writes no entry, because no named path is an addition, and the two questions leave no `diff-index` start.
    let staged: Vec<String> = starts_of(log.as_path(), "update-index");
    assert_eq!(
        staged,
        Vec::<String>::new(),
        "no addition was carried over paths both indexes hold"
    );
    let starts: Vec<String> = starts_of(log.as_path(), "diff-index");
    assert_eq!(
        starts,
        Vec::<String>::new(),
        "the two questions start no Git over paths the indexes already answer for"
    );
    remove(root.as_path());
}

/// What:
///  The staging of a named selection carries no path on Git's command line.
/// Why:
///  20,000 names on one command line are 20,000 words the operating system carries,
///  and the selection can reach Git as one standard input stream instead.
///  The count is the words of the `add` start,
///  and the fixture is the same named selection.
#[test]
fn the_staging_of_a_named_selection_carries_no_path_in_its_arguments() {
    let root: PathBuf = fixture("counted-staging-words");
    let (repo, base): (PathBuf, String) = committed_files(root.as_path());
    let (context, log): (GitContext, PathBuf) =
        recording_context_with_readers_on(root.as_path(), repo.as_path());
    let elements: Vec<OsString> = counted_elements();
    let selection: IndexSelection<'_> = named_selection(elements.as_slice(), base.as_str());
    for path in counted_paths() {
        std::fs::write(repo.join(path.as_str()), format!("edit {path}\n")).expect("edit");
    }
    let indexes: CaptureIndexes = CaptureIndexes {
        captured_index: repo.join(".git").join("captured.index"),
        commit_index: repo.join(".git").join("staging.index"),
        object_directory: repo.join(".git").join("objects"),
    };
    std::fs::copy(
        repo.join(".git").join("index").as_path(),
        indexes.commit_index.as_path(),
    )
    .expect("a private index to stage into");
    std::fs::copy(
        repo.join(".git").join("index").as_path(),
        indexes.captured_index.as_path(),
    )
    .expect("the captured index");
    add_selected_paths(
        &context,
        repo.as_path(),
        repo.as_path(),
        &indexes,
        &selection,
    )
    .expect("the selection is staged");
    let staged: Vec<String> = starts_of(log.as_path(), "add");
    assert_eq!(
        staged.len(),
        1,
        "the selection is staged in one start: {staged:?}"
    );
    // `add` and its three options are the whole command line; a path in it would be one word more per file.
    let words: Vec<&str> = words_of(staged[0].as_str());
    assert!(
        words.len() <= 8,
        "the start carries the selection on its input and no path in its arguments: {staged:?}"
    );
    remove(root.as_path());
}

/// What:
///  The ignored-path question over named paths the real index holds starts no Git,
///  even where a pathspec mode in the environment made the layout reader decline.
/// Why:
///  A path the index holds is tracked,
///  and `git add` never asks an ignore rule about a tracked path;
///  the layout the reader needed is the one the command already stands in,
///  so a pathspec mode cannot take the answer away.
#[test]
fn the_ignored_path_question_starts_no_git_for_named_paths_the_index_holds() {
    let root: PathBuf = fixture("counted-ignored-question");
    let (repo, base): (PathBuf, String) = committed_files(root.as_path());
    let (recorded, log): (GitContext, PathBuf) =
        recording_context_with_readers_on(root.as_path(), repo.as_path());
    // The readers stay on, and the environment carries a pathspec mode, which is what a person's shell often does.
    let mut overlay: Vec<(OsString, OsString)> = recorded.overlay.clone();
    overlay.push((OsString::from("GIT_LITERAL_PATHSPECS"), OsString::from("1")));
    let context: GitContext = GitContext {
        overlay,
        ..recorded
    };
    let elements: Vec<OsString> = counted_elements();
    let selection: IndexSelection<'_> = named_selection(elements.as_slice(), base.as_str());
    let refused: Vec<Vec<u8>> = named_ignored_files(
        &context,
        repo.as_path(),
        repo.as_path(),
        repo.join(".git").join("index").as_path(),
        &selection,
    )
    .expect("the ignored-path question is answered");
    assert_eq!(refused, Vec::<Vec<u8>>::new(), "no named path is ignored");
    let starts: Vec<String> = starts_of(log.as_path(), "check-ignore");
    assert_eq!(
        starts,
        Vec::<String>::new(),
        "the question starts no Git about paths the index holds"
    );
    remove(root.as_path());
}

/// A second policy pass over the same objects reads none of their bytes again.
#[test]
fn a_second_pass_over_the_same_objects_reads_no_bytes_again() {
    let root: PathBuf = fixture("counted-second-pass-reads");
    let (repo, _base): (PathBuf, String) = committed_files(root.as_path());
    for path in counted_paths() {
        std::fs::write(repo.join(path.as_str()), format!("edit {path}\n")).expect("edit");
    }
    git(repo.as_path(), &["add", "--all"]);
    let mut facts: ScriptedFacts = scripted_facts();
    facts.candidates_repository = Some(repo.clone());
    let mut specs: Vec<OsString> = Vec::new();
    for path in counted_paths() {
        specs.push(OsString::from(path.as_str()));
    }
    let lifecycle: LifecycleContent = LifecycleContent::Requested(CandidateRequest::Staged(specs));
    crate::running_every_check_in_order::the_built_in_policies::policy_final_newline_canonical_objects::forget_every_judged_object();
    candidate_reader::reset_blobs_read();
    let first: PolicyOutcome = check_final_newline(
        &mut ContentState::new(),
        &lifecycle,
        &mut facts,
        Trigger::PreForward,
        false,
    );
    let read_by_the_first: usize = candidate_reader::blobs_read();
    let second: PolicyOutcome = check_final_newline(
        &mut ContentState::new(),
        &lifecycle,
        &mut facts,
        Trigger::PostCommit,
        false,
    );
    let read_by_both: usize = candidate_reader::blobs_read();
    assert!(
        matches!(&first, PolicyOutcome::Findings(found) if found.is_empty()),
        "the first pass finds nothing in canonical bytes"
    );
    assert!(
        matches!(&second, PolicyOutcome::Findings(found) if found.is_empty()),
        "the second pass finds the same"
    );
    assert_eq!(
        read_by_the_first, COUNTED_FILES,
        "the first pass reads each candidate's bytes once"
    );
    assert_eq!(
        read_by_both, COUNTED_FILES,
        "the second pass over the same objects reads no bytes again"
    );
    remove(root.as_path());
}

/// What:
///  One pass over the counted candidates sends their request lines in runs,
///  so the reader takes fewer turns of request lines and replies than it makes object reads.
/// Why:
///  The pass that reads every candidate's bytes before a commit lands costs 49.4 microseconds per candidate at 20,000
///  files,
///  and 47.3 of those microseconds are the round trip to the object reader:
///  one write of one request line,
///  one wake of `git cat-file --batch`,
///  and one read of its reply.
///  A run of request lines costs one round trip whatever number of names it carries,
///  so the turns a pass takes are the work a read-ahead removes.
#[test]
fn a_pass_over_many_candidates_sends_their_request_lines_in_runs() {
    let root: PathBuf = fixture("counted-read-ahead-turns");
    let (repo, _base): (PathBuf, String) = committed_files(root.as_path());
    for path in counted_paths() {
        std::fs::write(repo.join(path.as_str()), format!("edit {path}\n")).expect("edit");
    }
    git(repo.as_path(), &["add", "--all"]);
    let mut facts: ScriptedFacts = scripted_facts();
    facts.candidates_repository = Some(repo.clone());
    let mut specs: Vec<OsString> = Vec::new();
    for path in counted_paths() {
        specs.push(OsString::from(path.as_str()));
    }
    let lifecycle: LifecycleContent = LifecycleContent::Requested(CandidateRequest::Staged(specs));
    crate::running_every_check_in_order::the_built_in_policies::policy_final_newline_canonical_objects::forget_every_judged_object();
    candidate_reader::reset_blobs_read();
    candidate_reader::reset_turns();
    let outcome: PolicyOutcome = check_final_newline(
        &mut ContentState::new(),
        &lifecycle,
        &mut facts,
        Trigger::PreForward,
        false,
    );
    let reads: usize = candidate_reader::blobs_read();
    let turns: usize = candidate_reader::turns();
    assert!(
        matches!(&outcome, PolicyOutcome::Findings(found) if found.is_empty()),
        "the pass finds nothing in canonical bytes"
    );
    assert_eq!(
        reads, COUNTED_FILES,
        "the pass reads each candidate's object once"
    );
    // A window of request lines is one turn, and the counted fixture is smaller than one window, so one turn serves it.
    assert_eq!(
        turns,
        TURNS_BEFORE_THE_CANDIDATES + COUNTED_FILES.div_ceil(candidate_reader::READ_AHEAD_WINDOW),
        "the request lines travel in runs of a window, so one round trip serves a whole window of objects"
    );
    remove(root.as_path());
}

/// What:
///  The carry of a named selection of staged additions starts no `update-index` at all.
/// Why:
///  The carry used to hand Git one `--cacheinfo` per entry,
///  in starts of 200 entries,
///  and every one of those starts wrote entries with no stat data,
///  which made the staging that followed hash every carried file again.
///  The entries are written into the private index in process now,
///  so the only start left over the same fixture is the one this control's own listing makes.
#[test]
fn the_carry_of_named_additions_starts_no_update_index() {
    let root: PathBuf = fixture("counted-carry-of-additions");
    let repo: PathBuf = repository(root.as_path(), "repo");
    std::fs::write(repo.join("base.txt"), "base\n").expect("base");
    git(repo.as_path(), &["add", "--", "base.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=base"]);
    let base: String = git_text(repo.as_path(), &["rev-parse", "HEAD"]);
    // Every counted path is a file the base commit does not hold, and the real index stages each one as an addition.
    for path in counted_paths() {
        let file: PathBuf = repo.join(path.as_str());
        std::fs::create_dir_all(file.parent().expect("a parent directory")).expect("directories");
        std::fs::write(file, format!("addition {path}\n")).expect("the addition's bytes");
    }
    let mut added: Vec<String> = vec![String::from("add"), String::from("--")];
    added.extend(counted_paths());
    git(repo.as_path(), added.as_slice());
    let (context, log): (GitContext, PathBuf) =
        recording_context_with_readers_on(root.as_path(), repo.as_path());
    let elements: Vec<OsString> = counted_elements();
    let selection: IndexSelection<'_> = named_selection(elements.as_slice(), base.as_str());
    let real_index: PathBuf = repo.join(".git").join("index");
    let indexes: CaptureIndexes = CaptureIndexes {
        captured_index: repo.join(".git").join("captured.index"),
        commit_index: repo.join(".git").join("carried.index"),
        object_directory: repo.join(".git").join("objects"),
    };
    crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_index_bytes::copy_index_with_timestamps(
        real_index.as_path(),
        indexes.captured_index.as_path(),
    )
    .expect("a copy of the real index");
    crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_index_bytes::copy_index_with_timestamps(
        real_index.as_path(),
        indexes.commit_index.as_path(),
    )
    .expect("the private copy the reset follows from");
    // The private index is reset to the base first, as `stage_into_the_private_index` resets it: every addition is then a
    // path only the real index holds, which is the state the carry writes into.
    crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git_checked(
        &context,
        &crate::reading_what_a_commit_would_save::building_the_private_index_keeping_the_timing_figures_and_making_the_message::private_index_request::indexed_request(
            &context,
            repo.as_path(),
            &["read-tree", "--reset", base.as_str()],
            Some(indexes.commit_index.as_path()),
            Some(indexes.object_directory.as_path()),
        ),
    )
    .expect("the reset to the base");
    carry_selected_staged_additions(&context, repo.as_path(), &indexes, &selection)
        .expect("the carry is written");
    assert_eq!(
        starts_of(log.as_path(), "update-index"),
        Vec::<String>::new(),
        "the carry of the staged additions must start no update-index"
    );
    let changed: Vec<Vec<u8>> = crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::commit_index_listings::list_changed_index_paths(
        &context,
        repo.as_path(),
        indexes.commit_index.as_path(),
        base.as_str(),
        indexes.object_directory.as_path(),
    )
    .expect("the private index lists its changes");
    assert_eq!(
        changed.len(),
        counted_paths().len(),
        "every staged addition must be in the private index"
    );
    remove(root.as_path());
}
