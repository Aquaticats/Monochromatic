//! What:
//!  Controls for both private-index candidate sources against real Git 2.56.0.
//! Why:
//!  `git add` candidates must be exactly what that command would stage,
//!  and a direct command's candidates exactly the selected worktree files,
//!  for every kind of entry,
//!      while the real index stays byte for byte as it was.
//!  Staged and worktree bytes are swapped between the two sides so a source that read the wrong side would fail.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const prepared = await prepareCandidates(git, ['-C', repo], [], { kind: 'add', region: ['--', 'a.txt'] });
//! // expect(await prepared.store.bytes(prepared.version.candidates[0])).toEqual(worktreeBytes);
//! ```
#![cfg(unix)]

// Whether one byte is NUL,
//  the terminator Git writes after each field of a `-z` listing.
// The answer is the shared one: `is_nul_byte`.
use crate::waits_logs_names_and_checksums_used_everywhere::answering_the_byte_questions_a_scan_of_git_output_asks::the_bytes_that_separate_lines_paths_and_words::is_nul_byte;

/// Import the module under test.
use super::{
    CandidateRequest,
    PreparedCandidates,
    prepare_candidates,
};
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::failures_of_reading_candidates::{
    CandidateError,
    CandidateFailure,
};
/// Import the candidate modes,
///  the validated object name and its parser.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::object_names_and_modes::{
    CandidateMode,
    ObjectId,
    parse_object_id,
};
/// Import the literal top-level pathspec the wrapper writes for one path.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::candidate_prediction_listings::literal_pathspec;
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::private_copy_of_the_index::PRIVATE_INDEX_PREFIX;
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::reading_diff_records::CandidateChange;
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::one_candidate_version::Candidate;
/// Import the request the commit transaction asks its candidates with.
use crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::commit_transaction::staged_at_base;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::fixture_root_taking_any_name_of_unit_tests::in_a_fixture_root_taking_any_name;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::{
    git,
    git_output,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::{
    REAL_GIT,
    git_text,
};
use std::ffi::{
    OsStr,
    OsString,
};
use std::os::unix::ffi::OsStrExt;
use std::path::{
    Path,
    PathBuf,
};
use std::rc::Rc;

/// The arguments of a request,
///  written as text.
fn arguments(values: &[&str]) -> Vec<OsString> {
    let mut list: Vec<OsString> = Vec::new();
    for value in values {
        list.push(OsString::from(value));
    }
    return list;
}

/// Prepare through real Git with an explicit argument prefix and an extra environment.
fn prepare_with_prefix(
    prefix: &[OsString],
    overlay: &[(OsString, OsString)],
    request: &CandidateRequest,
) -> Result<PreparedCandidates, CandidateError> {
    return prepare_candidates(Path::new(REAL_GIT), prefix, overlay, request);
}

/// Prepare through real Git with `-C directory` and an extra environment.
fn prepare_with(
    directory: &Path,
    overlay: &[(OsString, OsString)],
    request: &CandidateRequest,
) -> Result<PreparedCandidates, CandidateError> {
    return prepare_with_prefix(
        &[OsString::from("-C"), directory.as_os_str().to_os_string()],
        overlay,
        request,
    );
}

/// The prediction of `git add` with these arguments,
///  which the control requires to succeed.
fn add(
    directory: &Path,
    values: &[&str],
) -> PreparedCandidates {
    return prepare_with(directory, &[], &CandidateRequest::Add(arguments(values)))
        .expect("prediction");
}

/// The projection of these pathspecs,
///  which the control requires to succeed.
fn direct(
    directory: &Path,
    values: &[&str],
) -> PreparedCandidates {
    return prepare_with(directory, &[], &CandidateRequest::Direct(arguments(values)))
        .expect("projection");
}

/// The failure of a preparation,
///  which the control requires.
fn refused(
    directory: &Path,
    request: &CandidateRequest,
) -> CandidateError {
    match prepare_with(directory, &[], request) {
        Ok(prepared) => panic!(
            "expected a failure, got {} candidates",
            prepared.version.candidates().len()
        ),
        Err(error) => return error,
    }
}

/// Each candidate's pathname,
///  as text,
///  with its change.
fn listed(prepared: &PreparedCandidates) -> Vec<(String, CandidateChange)> {
    let mut found: Vec<(String, CandidateChange)> = Vec::new();
    for candidate in prepared.version.candidates() {
        found.push((
            String::from_utf8_lossy(candidate.path.as_slice()).into_owned(),
            candidate.change,
        ));
    }
    return found;
}

/// The bytes of the candidate at `path`.
fn bytes(
    prepared: &mut PreparedCandidates,
    path: &[u8],
) -> Vec<u8> {
    let candidate: Candidate = prepared
        .version
        .candidate_at_path(path)
        .expect("candidate")
        .clone();
    let read: Rc<[u8]> = prepared.store.bytes(&candidate).expect("bytes");
    return read.to_vec();
}

/// The real index file's bytes.
fn index_bytes(repo: &Path) -> Vec<u8> {
    return std::fs::read(repo.join(".git/index")).expect("real index");
}

/// The entries of the Git directory left by a private index,
///  which must be none.
fn private_leftovers(git_dir: &Path) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for entry in std::fs::read_dir(git_dir).expect("Git directory") {
        let name: String = entry
            .expect("entry")
            .file_name()
            .to_string_lossy()
            .into_owned();
        if name.starts_with(PRIVATE_INDEX_PREFIX) {
            found.push(name);
        }
    }
    return found;
}

/// A committed base:
///  `tracked.txt`,
///  `remove.txt`,
///  `link` and `keep.txt`.
fn base(
    root: &Path,
    name: &str,
) -> PathBuf {
    let repo: PathBuf = repository(root, name);
    std::fs::write(repo.join("tracked.txt"), b"tracked\n").expect("tracked");
    std::fs::write(repo.join("remove.txt"), b"to remove\n").expect("remove");
    std::fs::write(repo.join("keep.txt"), b"kept\n").expect("keep");
    std::os::unix::fs::symlink("keep.txt", repo.join("link")).expect("link");
    git(repo.as_path(), &["add", "--all"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=base"]);
    return repo;
}

/// `git add` candidates are the staged changes it would make,
///  with worktree bytes,
///  and the real index is untouched.
#[test]
fn add_candidates_are_what_the_add_would_stage() {
    let root: PathBuf = fixture("predict-add");
    let repo: PathBuf = base(root.as_path(), "repo");
    std::fs::write(repo.join("tracked.txt"), b"tracked, edited\n").expect("edit");
    std::fs::write(repo.join("new.txt"), b"new\n").expect("new");
    std::fs::remove_file(repo.join("remove.txt")).expect("remove");
    std::fs::remove_file(repo.join("link")).expect("relink");
    std::os::unix::fs::symlink("new.txt", repo.join("link")).expect("link target");
    std::fs::write(repo.join("untouched.txt"), b"not named\n").expect("untouched");
    let before: Vec<u8> = index_bytes(repo.as_path());
    let mut prepared: PreparedCandidates = add(
        repo.as_path(),
        &[
            "--",
            "tracked.txt",
            "new.txt",
            "remove.txt",
            "link",
            "keep.txt",
        ],
    );
    // Paths the index held come first, in index order; the new path follows.
    assert_eq!(
        listed(&prepared),
        vec![
            (String::from("link"), CandidateChange::Modified),
            (String::from("remove.txt"), CandidateChange::Deleted),
            (String::from("tracked.txt"), CandidateChange::Modified),
            (String::from("new.txt"), CandidateChange::Added),
        ]
    );
    assert_eq!(bytes(&mut prepared, b"tracked.txt"), b"tracked, edited\n");
    assert_eq!(bytes(&mut prepared, b"new.txt"), b"new\n");
    assert_eq!(bytes(&mut prepared, b"link"), b"new.txt");
    assert_eq!(bytes(&mut prepared, b"remove.txt"), b"");
    let link: Candidate = prepared
        .version
        .candidate_at_path(b"link")
        .expect("link")
        .clone();
    assert_eq!(link.mode, CandidateMode::Symlink);
    let deleted: Candidate = prepared
        .version
        .candidate_at_path(b"remove.txt")
        .expect("deletion")
        .clone();
    assert_eq!(deleted.object, None);
    assert_eq!(deleted.mode, CandidateMode::Regular);
    assert_eq!(
        index_bytes(repo.as_path()),
        before,
        "the real index is unchanged"
    );
    assert_eq!(private_leftovers(repo.join(".git").as_path()).len(), 1);
    drop(prepared);
    assert_eq!(
        private_leftovers(repo.join(".git").as_path()),
        Vec::<String>::new()
    );
    assert_eq!(index_bytes(repo.as_path()), before);
    remove(root.as_path());
}

/// The add's candidate holds the worktree bytes it would stage,
///  never what is already staged,
///  in both directions.
#[test]
fn add_candidates_read_the_worktree_not_the_staged_copy() {
    let root: PathBuf = fixture("predict-add-swap");
    let repo: PathBuf = base(root.as_path(), "repo");
    // Staged dirty, worktree clean: `git add` would stage the clean bytes.
    std::fs::write(repo.join("tracked.txt"), b"STAGED DIRTY\n").expect("dirty");
    git(repo.as_path(), &["add", "tracked.txt"]);
    std::fs::write(repo.join("tracked.txt"), b"worktree clean\n").expect("clean");
    // A second file staged dirty that this add does not name is not a candidate.
    std::fs::write(repo.join("keep.txt"), b"STAGED DIRTY ELSEWHERE\n").expect("other");
    git(repo.as_path(), &["add", "keep.txt"]);
    let mut clean: PreparedCandidates = add(repo.as_path(), &["--", "tracked.txt"]);
    assert_eq!(
        listed(&clean),
        vec![(String::from("tracked.txt"), CandidateChange::Modified)]
    );
    assert_eq!(bytes(&mut clean, b"tracked.txt"), b"worktree clean\n");
    drop(clean);
    // Staged clean, worktree dirty: `git add` would stage the dirty bytes.
    std::fs::write(repo.join("tracked.txt"), b"staged clean\n").expect("clean");
    git(repo.as_path(), &["add", "tracked.txt"]);
    std::fs::write(repo.join("tracked.txt"), b"WORKTREE DIRTY\n").expect("dirty");
    let mut dirty: PreparedCandidates = add(repo.as_path(), &["--", "tracked.txt"]);
    assert_eq!(bytes(&mut dirty, b"tracked.txt"), b"WORKTREE DIRTY\n");
    drop(dirty);
    remove(root.as_path());
}

/// Additions without content,
///  a reverted file,
///  a dry run and a never-committed removal follow the installed wrapper.
#[test]
fn intent_to_add_reverts_dry_runs_and_uncommitted_removals() {
    let root: PathBuf = fixture("predict-add-kinds");
    let repo: PathBuf = base(root.as_path(), "repo");
    std::fs::write(repo.join("intent.txt"), b"intended content\n").expect("intent");
    let mut intent: PreparedCandidates = add(repo.as_path(), &["--intent-to-add", "intent.txt"]);
    assert_eq!(
        listed(&intent),
        vec![(String::from("intent.txt"), CandidateChange::Added)]
    );
    assert_eq!(
        bytes(&mut intent, b"intent.txt"),
        b"",
        "an intent records no content"
    );
    drop(intent);
    git(repo.as_path(), &["add", "--intent-to-add", "intent.txt"]);
    let mut realized: PreparedCandidates = add(repo.as_path(), &["intent.txt"]);
    assert_eq!(
        listed(&realized),
        vec![(String::from("intent.txt"), CandidateChange::Added)]
    );
    assert_eq!(bytes(&mut realized, b"intent.txt"), b"intended content\n");
    drop(realized);
    // Staged away from HEAD, then reverted in the worktree: re-adding restores HEAD's entry, still a candidate.
    std::fs::write(repo.join("tracked.txt"), b"changed\n").expect("change");
    git(repo.as_path(), &["add", "tracked.txt"]);
    std::fs::write(repo.join("tracked.txt"), b"tracked\n").expect("revert");
    let mut reverted: PreparedCandidates = add(repo.as_path(), &["tracked.txt"]);
    assert_eq!(
        listed(&reverted),
        vec![(String::from("tracked.txt"), CandidateChange::Modified)]
    );
    assert_eq!(bytes(&mut reverted, b"tracked.txt"), b"tracked\n");
    drop(reverted);
    // A dry run stages nothing.
    std::fs::write(repo.join("dry.txt"), b"dry\n").expect("dry");
    let dry: PreparedCandidates = add(repo.as_path(), &["--dry-run", "dry.txt"]);
    assert_eq!(listed(&dry), Vec::new());
    drop(dry);
    // A staged file that was never committed and is then deleted leaves nothing to check.
    git(repo.as_path(), &["add", "dry.txt"]);
    std::fs::remove_file(repo.join("dry.txt")).expect("delete");
    let gone: PreparedCandidates = add(repo.as_path(), &["dry.txt"]);
    assert_eq!(listed(&gone), Vec::new());
    drop(gone);
    remove(root.as_path());
}

/// During a merge conflict,
///  adding another path ignores the conflict,
///  and adding the conflicted path resolves it.
#[test]
fn a_conflict_elsewhere_does_not_stop_the_prediction() {
    let root: PathBuf = fixture("predict-add-conflict");
    let repo: PathBuf = base(root.as_path(), "repo");
    git(repo.as_path(), &["switch", "--quiet", "--create", "side"]);
    std::fs::write(repo.join("tracked.txt"), b"side\n").expect("side");
    git(
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=side"],
    );
    git(repo.as_path(), &["switch", "--quiet", "main"]);
    std::fs::write(repo.join("tracked.txt"), b"main\n").expect("main");
    git(
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=main"],
    );
    let merge: std::process::Output = git_output(repo.as_path(), &["merge", "--quiet", "side"]);
    assert!(!merge.status.success(), "the merge conflicts");
    std::fs::write(repo.join("other.txt"), b"other\n").expect("other");
    let mut other: PreparedCandidates = add(repo.as_path(), &["other.txt"]);
    assert_eq!(
        listed(&other),
        vec![(String::from("other.txt"), CandidateChange::Added)]
    );
    assert_eq!(bytes(&mut other, b"other.txt"), b"other\n");
    drop(other);
    std::fs::write(repo.join("tracked.txt"), b"resolved\n").expect("resolve");
    let mut resolved: PreparedCandidates = add(repo.as_path(), &["tracked.txt"]);
    assert_eq!(
        listed(&resolved),
        vec![(String::from("tracked.txt"), CandidateChange::Modified)]
    );
    assert_eq!(bytes(&mut resolved, b"tracked.txt"), b"resolved\n");
    drop(resolved);
    remove(root.as_path());
}

/// Names that are not UTF-8,
///  a subdirectory,
///  a repository without commits and a linked worktree all work.
#[test]
fn names_directories_unborn_heads_and_linked_worktrees() {
    if !in_a_fixture_root_taking_any_name(
        "reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::candidates_that_need_a_private_index::tests::names_directories_unborn_heads_and_linked_worktrees",
    ) {
        return;
    }
    let root: PathBuf = fixture("predict-add-places");
    let repo: PathBuf = base(root.as_path(), "repo");
    let name: &[u8] = b"n\xffme \x01.txt";
    std::fs::write(repo.join(OsStr::from_bytes(name)), b"bytes\n").expect("odd name");
    let mut odd: PreparedCandidates = add(repo.as_path(), &["--all"]);
    assert_eq!(odd.version.candidates().len(), 1);
    assert_eq!(odd.version.candidates()[0].path, name.to_vec());
    assert_eq!(bytes(&mut odd, name), b"bytes\n");
    drop(odd);
    // From a subdirectory, staging a path above it is still found, named from the top level.
    std::fs::create_dir(repo.join("sub")).expect("sub");
    std::fs::write(repo.join("sub/inner.txt"), b"inner\n").expect("inner");
    let below: PreparedCandidates = add(repo.join("sub").as_path(), &["inner.txt", "../keep.txt"]);
    assert_eq!(
        listed(&below),
        vec![(String::from("sub/inner.txt"), CandidateChange::Added)]
    );
    drop(below);
    std::fs::write(repo.join("keep.txt"), b"kept, edited\n").expect("edit");
    let above: PreparedCandidates = add(repo.join("sub").as_path(), &["../keep.txt"]);
    assert_eq!(
        listed(&above),
        vec![(String::from("keep.txt"), CandidateChange::Modified)]
    );
    drop(above);
    // Without any commit, every entry is an addition.
    let unborn: PathBuf = root.join("unborn");
    std::fs::create_dir(&unborn).expect("unborn");
    git(
        unborn.as_path(),
        &["init", "--quiet", "--initial-branch=main"],
    );
    std::fs::write(unborn.join("first.txt"), b"first\n").expect("first");
    let mut first: PreparedCandidates = add(unborn.as_path(), &["first.txt"]);
    assert_eq!(
        listed(&first),
        vec![(String::from("first.txt"), CandidateChange::Added)]
    );
    assert_eq!(bytes(&mut first, b"first.txt"), b"first\n");
    drop(first);
    // A linked worktree has its own index, and the private copy is made beside it.
    let linked: PathBuf = root.join("linked");
    git(
        repo.as_path(),
        &[
            OsStr::new("worktree"),
            OsStr::new("add"),
            OsStr::new("--quiet"),
            linked.as_os_str(),
        ],
    );
    std::fs::write(linked.join("tracked.txt"), b"linked edit\n").expect("linked edit");
    let worktree_index: PathBuf = repo.join(".git/worktrees/linked/index");
    let index_before: Vec<u8> = std::fs::read(&worktree_index).expect("linked index");
    let mut in_linked: PreparedCandidates = add(linked.as_path(), &["tracked.txt"]);
    assert_eq!(
        private_leftovers(repo.join(".git/worktrees/linked").as_path()).len(),
        1
    );
    assert_eq!(bytes(&mut in_linked, b"tracked.txt"), b"linked edit\n");
    drop(in_linked);
    assert_eq!(
        std::fs::read(&worktree_index).expect("linked index"),
        index_before
    );
    remove(root.as_path());
}

/// Literal pathspec mode from the environment or the prefix leaves the prediction complete.
#[test]
fn literal_pathspec_mode_cannot_empty_the_prediction() {
    let root: PathBuf = fixture("predict-add-literal");
    let repo: PathBuf = base(root.as_path(), "repo");
    std::fs::write(repo.join("tracked.txt"), b"edited\n").expect("edit");
    let literal_environment: Vec<(OsString, OsString)> =
        vec![(OsString::from("GIT_LITERAL_PATHSPECS"), OsString::from("1"))];
    let from_environment: PreparedCandidates = prepare_with(
        repo.as_path(),
        literal_environment.as_slice(),
        &CandidateRequest::Add(arguments(&["tracked.txt"])),
    )
    .expect("prediction");
    assert_eq!(
        listed(&from_environment),
        vec![(String::from("tracked.txt"), CandidateChange::Modified)]
    );
    drop(from_environment);
    let from_prefix: PreparedCandidates = prepare_candidates(
        Path::new(REAL_GIT),
        &[
            OsString::from("-C"),
            repo.as_os_str().to_os_string(),
            OsString::from("--literal-pathspecs"),
        ],
        &[],
        &CandidateRequest::Add(arguments(&["tracked.txt"])),
    )
    .expect("prediction");
    assert_eq!(
        listed(&from_prefix),
        vec![(String::from("tracked.txt"), CandidateChange::Modified)]
    );
    drop(from_prefix);
    remove(root.as_path());
}

/// A replay Git refuses,
///  or a Git that cannot start,
///  is a failure that names Git's reason and leaves nothing behind.
#[test]
fn failures_report_git_and_leave_the_index_alone() {
    let root: PathBuf = fixture("predict-failures");
    let repo: PathBuf = base(root.as_path(), "repo");
    let before: Vec<u8> = index_bytes(repo.as_path());
    let missing: CandidateError = refused(
        repo.as_path(),
        &CandidateRequest::Add(arguments(&["no-such-file.txt"])),
    );
    assert_eq!(missing.failure, CandidateFailure::GitFailed);
    assert!(
        missing.message.starts_with(
            "monochromatic-git-policy-cli could not predict what git add stages: git add failed: fatal: pathspec"
        ),
        "{}",
        missing.message
    );
    let direct_missing: CandidateError = refused(
        repo.as_path(),
        &CandidateRequest::Direct(arguments(&["no-such-file.txt"])),
    );
    assert_eq!(direct_missing.failure, CandidateFailure::GitFailed);
    assert!(
        direct_missing
            .message
            .starts_with("monochromatic-git-policy-cli could not read the selected worktree files: git add failed:"),
        "{}",
        direct_missing.message
    );
    assert_eq!(index_bytes(repo.as_path()), before);
    assert_eq!(
        private_leftovers(repo.join(".git").as_path()),
        Vec::<String>::new()
    );
    // Outside a repository Git cannot name an index.
    let outside: CandidateError = refused(
        root.as_path(),
        &CandidateRequest::Add(arguments(&["file.txt"])),
    );
    assert_eq!(outside.failure, CandidateFailure::GitFailed);
    assert!(
        outside
            .message
            .starts_with("monochromatic-git-policy-cli could not predict what git add stages: git rev-parse failed:"),
        "{}",
        outside.message
    );
    let not_started: Result<PreparedCandidates, CandidateError> = prepare_candidates(
        root.join("no-git").as_path(),
        &[],
        &[],
        &CandidateRequest::Direct(arguments(&[":/"])),
    );
    let Err(start) = not_started else {
        panic!("a missing Git cannot prepare anything");
    };
    assert_eq!(start.failure, CandidateFailure::GitNotStarted);
    assert!(
        start
            .message
            .starts_with("monochromatic-git-policy-cli could not read the selected worktree files: git rev-parse could not be started:"),
        "{}",
        start.message
    );
    remove(root.as_path());
}

/// A direct scope holds every selected worktree file with worktree bytes,
///  tracked and new,
///  never ignored ones.
#[test]
fn direct_candidates_are_every_selected_worktree_file() {
    let root: PathBuf = fixture("project-direct");
    let repo: PathBuf = base(root.as_path(), "repo");
    std::fs::write(repo.join(".gitignore"), b"ignored.txt\n").expect("ignore");
    std::fs::write(repo.join("ignored.txt"), b"ignored\n").expect("ignored");
    std::fs::write(repo.join("new.txt"), b"new\n").expect("new");
    std::fs::remove_file(repo.join("remove.txt")).expect("remove");
    // Staged dirty, worktree clean, and the reverse.
    std::fs::write(repo.join("tracked.txt"), b"STAGED DIRTY\n").expect("dirty");
    git(repo.as_path(), &["add", "tracked.txt"]);
    std::fs::write(repo.join("tracked.txt"), b"worktree clean\n").expect("clean");
    std::fs::write(repo.join("keep.txt"), b"staged clean\n").expect("clean");
    git(repo.as_path(), &["add", "keep.txt"]);
    std::fs::write(repo.join("keep.txt"), b"WORKTREE DIRTY\n").expect("dirty");
    let before: Vec<u8> = index_bytes(repo.as_path());
    let mut everything: PreparedCandidates = direct(repo.as_path(), &[":/"]);
    assert_eq!(
        listed(&everything),
        vec![
            (String::from(".gitignore"), CandidateChange::Added),
            (String::from("keep.txt"), CandidateChange::Modified),
            (String::from("link"), CandidateChange::Modified),
            (String::from("new.txt"), CandidateChange::Added),
            (String::from("tracked.txt"), CandidateChange::Modified),
        ]
    );
    assert_eq!(bytes(&mut everything, b"tracked.txt"), b"worktree clean\n");
    assert_eq!(bytes(&mut everything, b"keep.txt"), b"WORKTREE DIRTY\n");
    assert_eq!(bytes(&mut everything, b"link"), b"keep.txt");
    drop(everything);
    let one: PreparedCandidates = direct(repo.as_path(), &["new.txt"]);
    assert_eq!(
        listed(&one),
        vec![(String::from("new.txt"), CandidateChange::Added)]
    );
    drop(one);
    // A scope that only removes a file selects nothing.
    let removed: PreparedCandidates = direct(repo.as_path(), &["remove.txt"]);
    assert_eq!(listed(&removed), Vec::new());
    drop(removed);
    assert_eq!(
        index_bytes(repo.as_path()),
        before,
        "the real index is unchanged"
    );
    assert_eq!(
        private_leftovers(repo.join(".git").as_path()),
        Vec::<String>::new()
    );
    remove(root.as_path());
}

/// `StagedAtBase` marks additions against the recorded base,
/// not against a `HEAD` another landing moved;
///  an unborn base marks every entry added,
/// and no pathspec means no candidate.
#[test]
fn staged_at_base_compares_with_the_recorded_base_and_not_the_moved_head() {
    let root: PathBuf = fixture("predict-staged-at-base");
    let repo: PathBuf = base(root.as_path(), "repo");
    let recorded: String = String::from_utf8_lossy(
        git(repo.as_path(), &["rev-parse", "HEAD"])
            .stdout
            .as_slice(),
    )
    .trim()
    .to_string();
    std::fs::write(repo.join("fresh.txt"), b"fresh\n").expect("fresh");
    git(repo.as_path(), &["add", "--", "fresh.txt"]);
    // Another landing moves HEAD by committing the same path.
    git(
        repo.as_path(),
        &[
            "commit",
            "--quiet",
            "--message=moved",
            "--only",
            "--",
            "fresh.txt",
        ],
    );
    let scope: Vec<OsString> = vec![OsString::from(":(top,literal)fresh.txt")];
    let live: Vec<(String, CandidateChange)> = listed(
        &prepare_with(
            repo.as_path(),
            &[],
            &CandidateRequest::Staged(scope.clone()),
        )
        .expect("staged"),
    );
    assert_eq!(
        live,
        vec![(String::from("fresh.txt"), CandidateChange::Modified)]
    );
    let object = crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::object_names_and_modes::parse_object_id(recorded.as_bytes())
        .expect("object name");
    let at_base: Vec<(String, CandidateChange)> = listed(
        &prepare_with(
            repo.as_path(),
            &[],
            &CandidateRequest::StagedAtBase {
                base: Some(object),
                paths: vec![b"fresh.txt".to_vec()],
            },
        )
        .expect("at base"),
    );
    assert_eq!(
        at_base,
        vec![(String::from("fresh.txt"), CandidateChange::Added)]
    );
    let unborn: Vec<(String, CandidateChange)> = listed(
        &prepare_with(
            repo.as_path(),
            &[],
            &CandidateRequest::StagedAtBase {
                base: None,
                paths: vec![b"tracked.txt".to_vec()],
            },
        )
        .expect("unborn"),
    );
    assert_eq!(
        unborn,
        vec![(String::from("tracked.txt"), CandidateChange::Added)]
    );
    let nothing = prepare_with(
        repo.as_path(),
        &[],
        &CandidateRequest::StagedAtBase {
            base: None,
            paths: Vec::new(),
        },
    )
    .expect("empty scope");
    assert!(nothing.version.candidates().is_empty());
    remove(root.as_path());
}

/// Both staged arms name the paths their own pathspecs name under literal pathspec mode,
/// from the variable and from the global option:
/// the listing must read the same pathspec mode the request writes.
#[test]
fn staged_arms_name_their_paths_under_literal_pathspec_mode() {
    let root: PathBuf = fixture("predict-staged-literal");
    let repo: PathBuf = base(root.as_path(), "repo");
    std::fs::write(repo.join("tracked.txt"), b"tracked, edited\n").expect("edit");
    git(repo.as_path(), &["add", "--", "tracked.txt"]);
    let before: Vec<u8> = index_bytes(repo.as_path());
    let scope: Vec<OsString> = vec![OsString::from(":(top,literal)tracked.txt")];
    let modes: [(&str, Vec<OsString>, Vec<(OsString, OsString)>); 2] = [
        (
            "the variable",
            vec![OsString::from("-C"), repo.as_os_str().to_os_string()],
            vec![(OsString::from("GIT_LITERAL_PATHSPECS"), OsString::from("1"))],
        ),
        (
            "the global option",
            vec![
                OsString::from("--literal-pathspecs"),
                OsString::from("-C"),
                repo.as_os_str().to_os_string(),
            ],
            Vec::new(),
        ),
    ];
    for (name, prefix, overlay) in modes {
        let staged: Vec<(String, CandidateChange)> = listed(
            &prepare_with_prefix(
                prefix.as_slice(),
                overlay.as_slice(),
                &CandidateRequest::Staged(scope.clone()),
            )
            .expect("staged"),
        );
        assert_eq!(
            staged,
            vec![(String::from("tracked.txt"), CandidateChange::Modified)],
            "{name}"
        );
        let at_base: Vec<(String, CandidateChange)> = listed(
            &prepare_with_prefix(
                prefix.as_slice(),
                overlay.as_slice(),
                &CandidateRequest::StagedAtBase {
                    base: None,
                    paths: vec![b"tracked.txt".to_vec()],
                },
            )
            .expect("at base"),
        );
        assert_eq!(
            at_base,
            vec![(String::from("tracked.txt"), CandidateChange::Added)],
            "{name}"
        );
        assert_eq!(
            index_bytes(repo.as_path()),
            before,
            "{name}: the real index is unchanged"
        );
    }
    remove(root.as_path());
}

/// A chunk of paths,
/// and a chunk of object names of the longest hash,
/// stay under half of the operating system's argument limit,
///  so the chunk size is far from the limit it exists to avoid.
#[test]
fn a_chunk_of_arguments_stays_under_half_the_argument_limit() {
    // The longest object name is a SHA-256 name in hexadecimal; each argument also costs its terminating NUL byte.
    const LONGEST_OBJECT_NAME_CHARACTERS: usize = 64;
    // SAFETY: `sysconf` reads a system constant and touches no memory of this process.
    let limit: libc::c_long = unsafe { libc::sysconf(libc::_SC_ARG_MAX) };
    assert!(limit > 0, "the argument limit is known");
    let half: usize = usize::try_from(limit).expect("a positive limit") / 2;
    let paths: usize = crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::paths_per_git_command::PATHSPEC_CHUNK_SIZE
        * (crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::P99_CHANGED_PATH_CHARACTERS
            + 1);
    let names: usize = crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::paths_per_git_command::PATHSPEC_CHUNK_SIZE
        * (LONGEST_OBJECT_NAME_CHARACTERS + 1);
    assert!(
        paths <= half,
        "{paths} bytes of paths must fit under {half}"
    );
    assert!(
        names <= half,
        "{names} bytes of names must fit under {half}"
    );
}

/// The three chunk sizes that split argument lists are one value,
/// so a change is made once.
#[test]
fn the_argument_chunk_sizes_are_one_value() {
    assert_eq!(
        crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::files_marked_not_text::ATTRIBUTE_CHUNK_SIZE,
        crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::paths_per_git_command::PATHSPEC_CHUNK_SIZE
    );
}

/// A request that only lists the index prepares its candidates with the Git directory closed to writing,
/// which a copy into that directory could not do,
/// and the index it read in place is byte for byte as it was.
/// Why this is the control:
/// the private copy of a three-megabyte index is what a commit waited 2,288 ms and 4,813 ms on in two traced commits,
/// and a request that never writes the index has nothing to protect by copying it.
#[test]
fn a_listing_request_prepares_without_a_private_copy_of_the_index() {
    use std::os::unix::fs::PermissionsExt;
    let root: PathBuf = fixture("predict-no-copy");
    let repo: PathBuf = base(root.as_path(), "repo");
    std::fs::write(repo.join("tracked.txt"), b"tracked, edited\n").expect("edit");
    git(repo.as_path(), &["add", "--", "tracked.txt"]);
    let before: Vec<u8> = index_bytes(repo.as_path());
    let scope: Vec<OsString> = vec![OsString::from(":(top,literal)tracked.txt")];
    let git_dir: PathBuf = repo.join(".git");
    let writable: std::fs::Permissions = std::fs::metadata(git_dir.as_path())
        .expect("Git directory")
        .permissions();
    std::fs::set_permissions(git_dir.as_path(), std::fs::Permissions::from_mode(0o555))
        .expect("closed for writing");
    let listed_without_a_copy: Result<PreparedCandidates, CandidateError> =
        prepare_with(repo.as_path(), &[], &CandidateRequest::Staged(scope));
    std::fs::set_permissions(git_dir.as_path(), writable).expect("writable again");
    let prepared: PreparedCandidates = listed_without_a_copy
        .expect("a request that only lists the index needs no private copy of it");
    assert_eq!(
        listed(&prepared),
        vec![(String::from("tracked.txt"), CandidateChange::Modified)]
    );
    assert_eq!(
        index_bytes(repo.as_path()),
        before,
        "the index it listed in place is byte for byte as it was"
    );
    assert_eq!(private_leftovers(git_dir.as_path()), Vec::<String>::new());
    remove(root.as_path());
}

/// What:
///  One candidate as this control compares two listings:
///  its pathname,
///  mode,
///  object name,
///  and change kind,
///  in the order the listing gave them.
/// Why:
///   A difference in any of the four is a different candidate.
///  A comparison of pathnames alone would miss a mode,
///  or an object name,
///  that a listing answered wrongly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Listed = { path: Buffer; mode: CandidateMode; object?: string; change: CandidateChange };
/// ```
#[derive(Debug, Eq, PartialEq)]
struct Listed {
    path: Vec<u8>,
    mode: CandidateMode,
    object: Option<String>,
    change: CandidateChange,
}

/// Every candidate of `prepared`,
///  in the order the listing gave them,
///  as `Listed` reads one.
fn everything(prepared: &PreparedCandidates) -> Vec<Listed> {
    let mut found: Vec<Listed> = Vec::new();
    for candidate in prepared.version.candidates() {
        // `Option<String>` is "an object name as text or nothing": a deleted path names none.
        let mut object: Option<String> = None;
        if let Some(name) = candidate.object.as_ref() {
            object = Some(String::from(name.as_str()));
        }
        found.push(Listed {
            path: candidate.path.clone(),
            mode: candidate.mode,
            object,
            change: candidate.change,
        });
    }
    return found;
}

/// What:
///  A committed base and the staged state this control's six entry shapes name:
///  an edit,
///  a new file,
///  a staged deletion,
///  a staged addition whose name holds `*`,
///  one whose name begins with `:`,
///  one holding a newline and a quote,
///  and an edit below the subdirectory the invocation runs from.
/// Why:
///   Each shape is one question a listing must answer byte for byte.
///  The case twin `Tracked.txt` is a name only a case-insensitive mode could widen `tracked.txt` to,
///  so the mode control can see such a leak.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sixShapes = (root) => ({ base, changedPaths, subdirectory });
/// ```
fn the_six_entry_shapes(root: &Path) -> (ObjectId, Vec<Vec<u8>>, PathBuf) {
    let repo: PathBuf = repository(root, "repo");
    std::fs::write(repo.join("tracked.txt"), b"tracked\n").expect("tracked");
    std::fs::write(repo.join("Tracked.txt"), b"case twin\n").expect("case twin");
    std::fs::write(repo.join("removed.txt"), b"removed\n").expect("removed");
    std::fs::create_dir(repo.join("sub")).expect("subdirectory");
    std::fs::write(repo.join("sub/edited.txt"), b"below\n").expect("below");
    git(repo.as_path(), &["add", "--all"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=base"]);
    let base: ObjectId =
        parse_object_id(git_text(repo.as_path(), &["rev-parse", "HEAD"]).as_bytes())
            .expect("object name");
    std::fs::write(repo.join("tracked.txt"), b"tracked, edited\n").expect("edit");
    std::fs::remove_file(repo.join("removed.txt")).expect("deletion");
    std::fs::write(repo.join("new.txt"), b"new\n").expect("new");
    std::fs::write(repo.join("star*files.txt"), b"star\n").expect("star");
    std::fs::write(repo.join(":colon.txt"), b"colon\n").expect("colon");
    std::fs::write(repo.join("quoted\nline\".txt"), b"quoted\n").expect("quoted");
    std::fs::write(repo.join("sub/edited.txt"), b"below, edited\n").expect("below edit");
    git(repo.as_path(), &["add", "--all"]);
    // The changed paths are the ones `list_changed_index_paths` asks for, by the same command.
    let listed: Vec<u8> = git_output(
        repo.as_path(),
        &["diff", "--cached", "--name-only", "-z", "HEAD"],
    )
    .stdout;
    let mut paths: Vec<Vec<u8>> = Vec::new();
    for path in listed.split(is_nul_byte) {
        if !path.is_empty() {
            paths.push(path.to_vec());
        }
    }
    let sub: PathBuf = repo.join("sub");
    return (base, paths, sub);
}

/// The literal pathspecs naming `paths`,
///  which is the form the staged request over them takes.
fn the_pathspecs_of(paths: &[Vec<u8>]) -> Vec<OsString> {
    let mut pathspecs: Vec<OsString> = Vec::with_capacity(paths.len());
    for path in paths {
        let one: OsString = literal_pathspec(path.as_slice()).expect("a path on this platform");
        pathspecs.push(one);
    }
    return pathspecs;
}

/// The prefix of a command that runs in `directory` under one global pathspec mode option.
fn with_global_option(
    option: &str,
    directory: &Path,
) -> Vec<OsString> {
    return vec![
        OsString::from(option),
        OsString::from("-C"),
        directory.as_os_str().to_os_string(),
    ];
}

/// One listing of the whole index names the same candidates as the two staged listings over the same paths,
///  path,
///  mode,
///  object name,
///  change kind,
///  and order included.
///  It keeps exactly the paths the request names.
#[test]
fn one_changed_path_listing_names_the_same_candidates_as_the_two_staged_listings() {
    let root: PathBuf = fixture("predict-staged-at-base-same");
    let (base, paths, sub) = the_six_entry_shapes(root.as_path());
    let from_below: Vec<OsString> = vec![OsString::from("-C"), sub.as_os_str().to_os_string()];
    let two: PreparedCandidates = prepare_with_prefix(
        from_below.as_slice(),
        &[],
        &CandidateRequest::Staged(the_pathspecs_of(paths.as_slice())),
    )
    .expect("the two staged listings");
    let one: PreparedCandidates = prepare_with_prefix(
        from_below.as_slice(),
        &[],
        &staged_at_base(Some(base.clone()), paths.as_slice()),
    )
    .expect("the one changed-path listing");
    assert_eq!(everything(&one), everything(&two));
    // A staged deletion leaves no index entry to judge, so every other changed path is one candidate.
    const STAGED_DELETIONS: usize = 1;
    assert_eq!(
        one.version.candidates().len(),
        paths.len() - STAGED_DELETIONS,
        "every changed path but the deletion is judged"
    );
    assert_eq!(
        one.version
            .candidate_at_path(b"new.txt")
            .expect("new file")
            .change,
        CandidateChange::Added
    );
    assert_eq!(
        one.version
            .candidate_at_path(b"tracked.txt")
            .expect("edit")
            .change,
        CandidateChange::Modified
    );
    assert!(
        one.version.candidate_at_path(b"removed.txt").is_none(),
        "a staged deletion has no entry to judge"
    );
    // The filter keeps the paths the request names and nothing else: `star*files.txt` is left out here.
    let mut named: Vec<Vec<u8>> = Vec::new();
    for path in &paths {
        if path.as_slice() != b"star*files.txt" {
            named.push(path.clone());
        }
    }
    let filtered: PreparedCandidates = prepare_with_prefix(
        from_below.as_slice(),
        &[],
        &staged_at_base(Some(base), named.as_slice()),
    )
    .expect("the changed-path listing without one path");
    assert!(
        filtered
            .version
            .candidate_at_path(b"star*files.txt")
            .is_none(),
        "a path the request does not name is not judged"
    );
    assert_eq!(
        filtered.version.candidates().len(),
        named.len() - STAGED_DELETIONS,
        "the rest are still judged"
    );
    drop(filtered);
    drop(one);
    drop(two);
    remove(root.as_path());
}

/// A global pathspec mode still lists the same staged-at-base candidates,
///  from the variable and from the global option,
///  literal and case-insensitive alike.
#[test]
fn a_global_pathspec_mode_lists_the_same_staged_at_base_candidates() {
    let root: PathBuf = fixture("predict-staged-at-base-modes");
    let (base, paths, sub) = the_six_entry_shapes(root.as_path());
    let plain: Vec<OsString> = vec![OsString::from("-C"), sub.as_os_str().to_os_string()];
    let unmoded: PreparedCandidates = prepare_with_prefix(
        plain.as_slice(),
        &[],
        &staged_at_base(Some(base.clone()), paths.as_slice()),
    )
    .expect("no pathspec mode");
    let expected: Vec<Listed> = everything(&unmoded);
    drop(unmoded);
    let modes: [(&str, Vec<OsString>, Vec<(OsString, OsString)>); 4] = [
        (
            "GIT_LITERAL_PATHSPECS",
            plain.clone(),
            vec![(OsString::from("GIT_LITERAL_PATHSPECS"), OsString::from("1"))],
        ),
        (
            "GIT_ICASE_PATHSPECS",
            plain.clone(),
            vec![(OsString::from("GIT_ICASE_PATHSPECS"), OsString::from("1"))],
        ),
        (
            "--literal-pathspecs",
            with_global_option("--literal-pathspecs", sub.as_path()),
            Vec::new(),
        ),
        (
            "--icase-pathspecs",
            with_global_option("--icase-pathspecs", sub.as_path()),
            Vec::new(),
        ),
    ];
    for (name, prefix, overlay) in modes {
        let arm: PreparedCandidates = prepare_with_prefix(
            prefix.as_slice(),
            overlay.as_slice(),
            &staged_at_base(Some(base.clone()), paths.as_slice()),
        )
        .expect(name);
        assert_eq!(everything(&arm), expected, "{name}");
        drop(arm);
    }
    remove(root.as_path());
}

/// An unmerged path the commit names refuses the changed-path listing,
///  with the class and the sentence the staged listing refuses it with.
#[test]
fn an_unmerged_path_refuses_the_staged_at_base_prediction() {
    let root: PathBuf = fixture("predict-staged-at-base-unmerged");
    let repo: PathBuf = repository(root.as_path(), "repo");
    std::fs::write(repo.join("f.txt"), b"base\n").expect("base");
    git(repo.as_path(), &["add", "--all"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=base"]);
    git(repo.as_path(), &["checkout", "--quiet", "-b", "side"]);
    std::fs::write(repo.join("f.txt"), b"side\n").expect("side");
    git(
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=side"],
    );
    git(repo.as_path(), &["checkout", "--quiet", "main"]);
    std::fs::write(repo.join("f.txt"), b"main\n").expect("main");
    git(
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=main"],
    );
    let base: ObjectId =
        parse_object_id(git_text(repo.as_path(), &["rev-parse", "HEAD"]).as_bytes())
            .expect("object name");
    let merge: std::process::Output = git_output(repo.as_path(), &["merge", "--quiet", "side"]);
    assert!(!merge.status.success(), "the merge must conflict");
    let error: CandidateError = refused(
        repo.as_path(),
        &staged_at_base(Some(base), &[b"f.txt".to_vec()]),
    );
    assert_eq!(error.failure, CandidateFailure::UnmergedPath);
    assert!(
        error.message.contains(
            "is an unmerged (conflicted) index entry; resolve the conflict and stage the result"
        ),
        "{error}"
    );
    remove(root.as_path());
}

/// An unborn branch makes every staged entry an addition,
///  through the empty tree the store compares with when there is no commit.
#[test]
fn an_unborn_base_makes_every_staged_entry_an_addition() {
    let root: PathBuf = fixture("predict-staged-at-base-unborn");
    let repo: PathBuf = root.join("repo");
    std::fs::create_dir(&repo).expect("repository directory");
    git(
        repo.as_path(),
        &["init", "--quiet", "--initial-branch=main"],
    );
    std::fs::write(repo.join("first.txt"), b"first\n").expect("first");
    std::fs::create_dir(repo.join("sub")).expect("subdirectory");
    std::fs::write(repo.join("sub/second.txt"), b"second\n").expect("second");
    git(repo.as_path(), &["add", "--all"]);
    let paths: Vec<Vec<u8>> = vec![b"first.txt".to_vec(), b"sub/second.txt".to_vec()];
    let mut prepared: PreparedCandidates =
        prepare_with(repo.as_path(), &[], &staged_at_base(None, paths.as_slice()))
            .expect("unborn base");
    assert_eq!(
        listed(&prepared),
        vec![
            (String::from("first.txt"), CandidateChange::Added),
            (String::from("sub/second.txt"), CandidateChange::Added),
        ]
    );
    assert_eq!(bytes(&mut prepared, b"first.txt"), b"first\n");
    drop(prepared);
    remove(root.as_path());
}
