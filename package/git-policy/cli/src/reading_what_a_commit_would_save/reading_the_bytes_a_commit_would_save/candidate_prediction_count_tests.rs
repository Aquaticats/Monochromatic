//! What:
//!  Count the Git processes both private-index sources start,
//!  by a mechanism outside them.
//! Why:
//!  Predicting `git add` and projecting a direct scope must not start a process per file.
//!  A counting stand-in that every Git start passes through records each start,
//!      and a deliberately per-file reader through the same stand-in shows it sees growth.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // prepare(200 files); readAll(); expect(lines('/fixture/count')).toBe(6);
//! ```
#![cfg(unix)]

/// Import the module under test.
use super::{
    CandidateRequest,
    PreparedCandidates,
    prepare_candidates,
};
/// Import the object name a recorded base is handed to the store as,
///  and its parser.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::object_names_and_modes::{
    ObjectId,
    parse_object_id,
};
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::paths_per_git_command::PATHSPEC_CHUNK_SIZE;
/// Import the candidate a version holds,
///  whose bytes the reader answers.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::one_candidate_version::{
    Candidate,
    CandidateVersion,
};
/// Import the request the commit transaction asks its candidates with.
use crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::commit_transaction::staged_at_base;
/// What:
///  `output_of_within_bound` runs a command this control built and answers its output,
///  waiting on this thread for no longer than the ceiling it is given;
///  at that ceiling it ends the child and answers an error saying how long it waited.
/// Why:
///  A control that ran the fixture Git with no ceiling held the whole suite when that program never answered
///  (issue 6436),
///  and the ceiling it is given here is the crate's own instead of a number typed at the call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const output = outputOfWithinBound(command, ceiling); // throws when the ceiling is reached
/// ```
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
/// Import the conversion of a repository path to the operating system's own text.
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::paths_as_exact_bytes::os_from_path_bytes;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::REAL_GIT;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::query_bounds::FIXTURE_GIT_BOUND;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};
use std::process::Command;
use std::rc::Rc;

/// What:
///  The Git processes predicting one `git add` may start,
///  however many files it stages:
///  the index path query,
///  the listing before and after the replay,
///  the replay,
///  one baseline listing and the long-lived object reader.
/// Why:
///   The bound is a constant;
///  anything per file would make it grow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ADD_PROCESS_BOUND = 6;
/// ```
const ADD_PROCESS_BOUND: usize = 6;

/// What:
///  The Git processes projecting one direct scope may start:
///  the index path query,
///       the private `git add --all`,
///  the scope listing,
///  one baseline listing and the object reader.
/// Why:
///   As for `git add`,
///  a constant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DIRECT_PROCESS_BOUND = 5;
/// ```
const DIRECT_PROCESS_BOUND: usize = 5;

/// What:
///  The Git processes one changed-path listing costs.
///  The store runs one command for each listing.
///  Its sibling is the one staging start a `git add` replay costs.
/// Why:
///   The count of a `StagedAtBase` prediction is built from it.
///  A listing that named each changed path on its command line,
///  and a reader that started Git for each path,
///  would both show against that count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ONE_LISTING = 1;
/// ```
const ONE_LISTING: usize = 1;

/// What:
///  The Git processes the long-lived object reader costs:
///  one,
///  started on the first read of a candidate's bytes.
/// Why:
///   Reading many candidates through one reader is what keeps the count flat.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ONE_OBJECT_READER = 1;
/// ```
const ONE_OBJECT_READER: usize = 1;

/// What:
///  The Git processes asking for the real index path costs in a fixture:
///  one,
///  the answer `git rev-parse --git-path index` gives.
/// Why:
///   `real_index_path` asks Git whenever the in-process layout names no index,
///  as it does not below a `-C` directory here,
///  and the commit path pays that question before any listing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ONE_INDEX_PATH_QUERY = 1;
/// ```
const ONE_INDEX_PATH_QUERY: usize = 1;

/// What:
///  The Git processes one `StagedAtBase` prediction may start,
///  however many paths the commit changes:
///  the index path query,
///  one changed-path listing,
///  and the object reader.
/// Why:
///   The commit path's prediction used to pay two listings,
///  each naming every changed path.
///  One listing of the whole index,
///  filtered here,
///  costs this and nothing per path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STAGED_AT_BASE_PROCESS_BOUND = 2;
/// ```
const STAGED_AT_BASE_PROCESS_BOUND: usize = ONE_INDEX_PATH_QUERY + ONE_LISTING + ONE_OBJECT_READER;

/// A counting `git` that appends one line per start,
///  then becomes real Git.
fn counting_git(root: &Path) -> (PathBuf, PathBuf) {
    let directory: PathBuf = root.join("counting-bin");
    std::fs::create_dir(&directory).expect("counting directory");
    let program: PathBuf = directory.join("git");
    let count: PathBuf = root.join("count");
    executable(
        program.as_path(),
        format!(
            "#!/bin/sh\nprintf 'start\\n' >> '{}'\nexec {REAL_GIT} \"$@\"\n",
            count.display()
        )
        .as_bytes(),
    );
    return (program, count);
}

/// The number of Git starts recorded so far.
fn starts(count: &Path) -> usize {
    match std::fs::read_to_string(count) {
        Ok(text) => return text.lines().count(),
        Err(error) => {
            assert_eq!(error.kind(), std::io::ErrorKind::NotFound, "{error}");
            return 0;
        }
    }
}

/// What:
///  The pathspec naming one repository path literally,
///  from any directory.
/// Why:
///   The staged request over the same paths is this control's two-listing reference.
///  It takes the names the commit used to hand Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const literalPathspec = (path: Buffer) => Buffer.concat([Buffer.from(':(top,literal)'), path]);
/// ```
fn literal_pathspec(path: &[u8]) -> OsString {
    let mut pathspec: OsString = OsString::from(":(top,literal)");
    pathspec.push(os_from_path_bytes(path));
    return pathspec;
}

/// A committed repository with `files` new worktree files of distinct content.
fn repository_with_new_files(
    root: &Path,
    name: &str,
    files: usize,
) -> PathBuf {
    let repo: PathBuf = repository(root, name);
    std::fs::write(repo.join("base.txt"), b"base\n").expect("base");
    git(repo.as_path(), &["add", "base.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=base"]);
    std::fs::create_dir(repo.join("new")).expect("new directory");
    for index in 0..files {
        std::fs::write(
            repo.join(format!("new/file-{index}.txt")),
            format!("content {index}\n"),
        )
        .expect("new file");
    }
    return repo;
}

/// Prepare through `program` and read every candidate's bytes twice.
fn prepare_and_read(
    program: &Path,
    repo: &Path,
    request: &CandidateRequest,
    files: usize,
) {
    let mut prepared: PreparedCandidates = prepare_candidates(
        program,
        &[OsString::from("-C"), repo.as_os_str().to_os_string()],
        &crate::reading_what_git_saved_on_disk::finding_the_git_folders::the_switch_that_turns_the_answers_off::switch_off(),
        request,
    )
    .expect("candidates");
    // A direct scope of `:/` also selects the committed base file.
    assert!(prepared.version.candidates().len() >= files);
    for _round in 0..2 {
        let version: Rc<CandidateVersion> = Rc::clone(&prepared.version);
        for candidate in version.candidates() {
            let bytes: Rc<[u8]> = prepared.store.bytes(candidate).expect("bytes");
            assert!(bytes.ends_with(b"\n"));
        }
    }
}

/// What:
///  A committed repository with `files` tracked files,
///  each edited and staged after that commit.
/// Why:
///   The commit path's prediction lists changed paths,
///  so the fixture holds exactly `files` of them.
///  It answers with the base and the paths in index order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const edition = (root, name, files) => ({ repo, base, paths });
/// ```
fn repository_with_edited_files(
    root: &Path,
    name: &str,
    files: usize,
) -> (PathBuf, ObjectId, Vec<Vec<u8>>) {
    let repo: PathBuf = repository(root, name);
    // Six digits keep the name order the index's own, so the listing order is the fixture's order.
    let mut paths: Vec<Vec<u8>> = Vec::new();
    for index in 0..files {
        let file: String = format!("file-{index:06}.txt");
        std::fs::write(repo.join(file.as_str()), format!("content {index}\n")).expect("file");
        paths.push(file.into_bytes());
    }
    git(repo.as_path(), &["add", "--all"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=base"]);
    let recorded: String = String::from_utf8(git(repo.as_path(), &["rev-parse", "HEAD"]).stdout)
        .expect("object name text");
    let base: ObjectId = parse_object_id(recorded.trim().as_bytes()).expect("object name");
    for index in 0..files {
        let file: String = format!("file-{index:06}.txt");
        std::fs::write(repo.join(file.as_str()), format!("edited {index}\n")).expect("edit");
    }
    // The edits are staged, so the listings read the index and never the worktree.
    git(repo.as_path(), &["add", "--all"]);
    return (repo, base, paths);
}

/// Prepare through `program`,
///  require exactly `files` candidates,
///  and read every one's bytes.
fn read_every_candidate(
    program: &Path,
    repo: &Path,
    request: &CandidateRequest,
    files: usize,
) {
    let mut prepared: PreparedCandidates = prepare_candidates(
        program,
        &[OsString::from("-C"), repo.as_os_str().to_os_string()],
        &crate::reading_what_git_saved_on_disk::finding_the_git_folders::the_switch_that_turns_the_answers_off::switch_off(),
        request,
    )
    .expect("candidates");
    let candidates: Vec<Candidate> = prepared.version.candidates().to_vec();
    assert_eq!(
        candidates.len(),
        files,
        "one candidate for each changed path"
    );
    for candidate in &candidates {
        let bytes: Rc<[u8]> = prepared.store.bytes(candidate).expect("bytes");
        assert!(bytes.ends_with(b"\n"), "every candidate holds its bytes");
    }
}

/// One `StagedAtBase` prediction starts one changed-path listing and one object reader,
///  not the two listings the staged request over the same paths starts.
#[test]
fn a_staged_at_base_prediction_starts_one_listing_and_one_object_reader() {
    let root: PathBuf = fixture("prediction-count-staged-at-base");
    let (program, count) = counting_git(root.as_path());
    let mut at_base_counts: Vec<usize> = Vec::new();
    let mut staged_counts: Vec<usize> = Vec::new();
    // One path, twenty, and more than one pathspec chunk: the bound holds whatever the count, which is the point.
    for files in [1_usize, 20, PATHSPEC_CHUNK_SIZE + 1] {
        let (repo, base, paths) =
            repository_with_edited_files(root.as_path(), format!("repo-{files}").as_str(), files);
        let before_at_base: usize = starts(count.as_path());
        read_every_candidate(
            program.as_path(),
            repo.as_path(),
            &staged_at_base(Some(base.clone()), paths.as_slice()),
            files,
        );
        at_base_counts.push(starts(count.as_path()) - before_at_base);
        let mut pathspecs: Vec<OsString> = Vec::with_capacity(paths.len());
        for path in &paths {
            pathspecs.push(literal_pathspec(path.as_slice()));
        }
        let before_staged: usize = starts(count.as_path());
        read_every_candidate(
            program.as_path(),
            repo.as_path(),
            &CandidateRequest::Staged(pathspecs),
            files,
        );
        staged_counts.push(starts(count.as_path()) - before_staged);
    }
    assert_eq!(
        at_base_counts, [STAGED_AT_BASE_PROCESS_BOUND; 3],
        "one listing and one object reader, whatever the changed-path count"
    );
    for pair in at_base_counts.iter().zip(staged_counts.iter()) {
        let (at_base, staged) = pair;
        assert_eq!(
            *at_base + ONE_LISTING,
            *staged,
            "the staged request over the same paths starts exactly one listing more"
        );
    }
    remove(root.as_path());
}

/// One,
///  twenty and two hundred files are predicted and read with the same number of processes.
#[test]
fn both_sources_start_a_fixed_number_of_processes() {
    let root: PathBuf = fixture("prediction-count");
    let (program, count) = counting_git(root.as_path());
    let mut add_counts: Vec<usize> = Vec::new();
    let mut direct_counts: Vec<usize> = Vec::new();
    for files in [1_usize, 20, 200] {
        let repo: PathBuf =
            repository_with_new_files(root.as_path(), format!("repo-{files}").as_str(), files);
        let before_add: usize = starts(count.as_path());
        prepare_and_read(
            program.as_path(),
            repo.as_path(),
            &CandidateRequest::Add(vec![OsString::from("new")]),
            files,
        );
        add_counts.push(starts(count.as_path()) - before_add);
        let before_direct: usize = starts(count.as_path());
        prepare_and_read(
            program.as_path(),
            repo.as_path(),
            &CandidateRequest::Direct(vec![OsString::from(":/")]),
            files,
        );
        direct_counts.push(starts(count.as_path()) - before_direct);
    }
    assert_eq!(add_counts, [ADD_PROCESS_BOUND; 3]);
    assert_eq!(direct_counts, [DIRECT_PROCESS_BOUND; 3]);
    remove(root.as_path());
}

/// More changed paths than one baseline listing takes cost exactly one more listing,
///  and every path is still classified.
#[test]
fn a_second_baseline_listing_starts_after_two_thousand_and_forty_eight_paths() {
    let root: PathBuf = fixture("prediction-count-chunks");
    let (program, count) = counting_git(root.as_path());
    let files: usize = PATHSPEC_CHUNK_SIZE + 1;
    let repo: PathBuf = repository_with_new_files(root.as_path(), "repo", files);
    let prepared: PreparedCandidates = prepare_candidates(
        program.as_path(),
        &[OsString::from("-C"), repo.as_os_str().to_os_string()],
        &crate::reading_what_git_saved_on_disk::finding_the_git_folders::the_switch_that_turns_the_answers_off::switch_off(),
        &CandidateRequest::Add(vec![OsString::from("new")]),
    )
    .expect("candidates");
    assert_eq!(prepared.version.candidates().len(), files);
    for candidate in prepared.version.candidates() {
        assert_eq!(
            candidate.change,
            crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::reading_diff_records::CandidateChange::Added,
            "every path of both listings is classified"
        );
    }
    drop(prepared);
    // No bytes were read, so no object reader beyond the one the baseline needs started.
    assert_eq!(starts(count.as_path()), ADD_PROCESS_BOUND + 1);
    remove(root.as_path());
}

/// Positive control:
///  reading the same candidates one `git cat-file` per file through the same stand-in is counted once per file.
#[test]
fn a_per_file_reader_through_the_stand_in_grows_with_the_files() {
    let root: PathBuf = fixture("prediction-count-control");
    let (program, count) = counting_git(root.as_path());
    let mut observed: Vec<usize> = Vec::new();
    for files in [1_usize, 20, 200] {
        let repo: PathBuf =
            repository_with_new_files(root.as_path(), format!("repo-{files}").as_str(), files);
        // The prediction itself runs on real Git directly, outside the count.
        let prepared: PreparedCandidates = prepare_candidates(
            Path::new(REAL_GIT),
            &[OsString::from("-C"), repo.as_os_str().to_os_string()],
            &crate::reading_what_git_saved_on_disk::finding_the_git_folders::the_switch_that_turns_the_answers_off::switch_off(),
            &CandidateRequest::Add(vec![OsString::from("new")]),
        )
        .expect("candidates");
        let before: usize = starts(count.as_path());
        for candidate in prepared.version.candidates() {
            // What: the per-file read is one command of this control, built here so the wait can bound it.
            let mut command: std::process::Command = Command::new(program.as_path());
            command.current_dir(&repo).args([
                "cat-file",
                "blob",
                candidate.object.as_ref().expect("object").as_str(),
            ]);
            // What: each per-file read runs under `FIXTURE_GIT_BOUND`, so a stand-in that never answers fails here.
            let output: std::process::Output =
                output_of_within_bound(&mut command, FIXTURE_GIT_BOUND).expect("per-file read");
            assert!(output.status.success());
            assert!(output.stdout.starts_with(b"content "));
        }
        observed.push(starts(count.as_path()) - before);
    }
    assert_eq!(observed, [1, 20, 200]);
    remove(root.as_path());
}
