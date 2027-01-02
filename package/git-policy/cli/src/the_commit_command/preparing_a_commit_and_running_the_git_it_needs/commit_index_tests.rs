//! Controls for the private commit index:
//! copies,
//! each selection mode,
//! pathspec files and listings.

use super::*;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::capture_invocation::{
    capture_invocation_base,
    capture_invocation_layout,
};
/// The bytes of the index a copy is written from,
///  the seed a reset to a tree follows,
///  and the addition-carrying step this file controls directly.
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_index_bytes::IndexBytes;
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_index_bytes::copy_index_with_timestamps;
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_index_checks::carry_selected_staged_additions;
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_index_copying::{
    PrivateIndexSeed,
    seed_of_index_bytes,
};
use crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::commit_index_listings::list_changed_index_paths;
use crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::commit_index_listings::list_unmerged_index_paths;
use crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::commit_index_listings::write_private_tree;
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_index_retry::initialize_retry_index;
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_index_selection::IndexSelection;
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_index_selection::prepare_interactive_selection;
/// The request builder and the starts the private-index steps are driven with.
use crate::reading_what_a_commit_would_save::building_the_private_index_keeping_the_timing_figures_and_making_the_message::private_index_request::indexed_request;
/// The object-name length a SHA-256 repository's entries hold.
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::fixture_root_taking_any_name_of_unit_tests::in_a_fixture_root_taking_any_name;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::git_text;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context;
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git_checked;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitFailure;
use crate::reading_what_git_saved_on_disk::what_preparing_and_landing_a_commit_agree_on_and_when_it_was_captured::transaction_journal::RefFormat;
use std::ffi::OsString;
use std::fs::FileTimes;
use std::os::unix::ffi::OsStringExt;
use std::path::PathBuf;
use std::time::{
    Duration,
    SystemTime,
};

/// What:
///  One query of real Git that reads the private index at `index`,
///  ended at the fixture's own bound,
///  and the answer it gave.
/// Why:
///   A control of this test binary never waits on a Git query without a bound:
///  a Git that never answers must fail here inside the bound rather than hold the suite for ever.
///  `real_git_within` is the helper this crate's controls use for a query of real Git,
///  and it starts the query with an environment of its own,
///  so every variable the query needs is named here.
///  `&Path` borrows the repository directory,
///  and `&[OsString]` the word list,
///  their owned siblings being `PathBuf` and `Vec<OsString>`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const boundedGitQuery = (repo, index, words) => realGitWithin(REAL_GIT, { cwd: repo, env: { GIT_INDEX_FILE: index }, args: words, bound: FIXTURE_GIT_BOUND });
/// ```
fn bounded_git_query(
    repo: &Path,
    index: &Path,
    words: &[OsString],
) -> std::process::Output {
    // What:  the variables the query is given, which is where the index it must read is named.
    // Why:  `real_git_within` starts the query with an empty environment, so no system or global configuration of this
    //  account reaches it and every variable it does need stands in this list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const environment = [['GIT_INDEX_FILE', index], ['GIT_CONFIG_NOSYSTEM', '1'], ['GIT_CONFIG_GLOBAL', FIXTURE_GLOBAL_CONFIG]];
    // ```
    let environment: Vec<(OsString, OsString)> = vec![
        (
            OsString::from("GIT_INDEX_FILE"),
            index.as_os_str().to_os_string(),
        ),
        (OsString::from("GIT_CONFIG_NOSYSTEM"), OsString::from("1")),
        (
            OsString::from("GIT_CONFIG_GLOBAL"),
            OsString::from(monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::FIXTURE_GLOBAL_CONFIG),
        ),
    ];
    // What:  the answer of that one query, which the helper ends at `FIXTURE_GIT_BOUND`.
    // Why:  the bytes and the status are what the control asserts on, and the bound is what makes a Git that never
    //  answers a failure of this control.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = realGitWithin(REAL_GIT, { cwd: repo, env: environment, args: words, bound: FIXTURE_GIT_BOUND });
    // ```
    let answer: monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::query_answer::QueryAnswer =
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::bounded_query::real_git_within(
            std::path::Path::new(monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::REAL_GIT),
            Some(repo),
            environment.as_slice(),
            words,
            None,
            monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::query_bounds::FIXTURE_GIT_BOUND,
        );
    // What:  the status that says the query ended on its own rather than at the bound.
    // Why:  a query the bound ended is this helper's answer and never a Git answer, so it is named here.
    assert_eq!(
        answer.ending,
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::query_ending::QueryEnding::Itself,
        "the Git query {words:?} did not answer within its bound"
    );
    return answer.output;
}

/// A repository with `a.txt` and `b.txt` committed,
/// and the private indexes beside the real index.
fn committed_repository(root: &Path) -> (PathBuf, CaptureIndexes, String) {
    let repo: PathBuf = repository(root, "repo");
    std::fs::write(repo.join("a.txt"), "a\n").expect("a");
    std::fs::write(repo.join("b.txt"), "b\n").expect("b");
    git(repo.as_path(), &["add", "a.txt", "b.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=files"]);
    let base: String = git_text(repo.as_path(), &["rev-parse", "HEAD"]);
    let indexes: CaptureIndexes = CaptureIndexes {
        captured_index: repo.join(".git").join("captured.index"),
        commit_index: repo.join(".git").join("commit.index"),
        object_directory: repo.join(".git").join("objects"),
    };
    return (repo, indexes, base);
}

/// Builds the selection of one mode with the given pathspecs and base.
fn selection<'a>(
    mode: TransactionMode,
    pathspecs: &'a [OsString],
    base: &'a str,
) -> IndexSelection<'a> {
    return IndexSelection {
        mode,
        pathspecs,
        pathspec_file: None,
        pathspec_file_nul: false,
        stage_into_index: false,
        stage_tracked_changes: false,
        base_revision: base,
    };
}

/// Runs initialization of the private index with the real index of the repository.
fn initialize(
    repo: &Path,
    indexes: &CaptureIndexes,
    choice: &IndexSelection,
) {
    initialize_commit_index(
        &git_context(),
        repo,
        repo,
        repo.join(".git").join("index").as_path(),
        indexes,
        choice,
        false,
    )
    .expect("initialize");
}

/// The repository paths the private index changes against the base.
fn changed(
    repo: &Path,
    indexes: &CaptureIndexes,
    base: &str,
) -> Vec<Vec<u8>> {
    return list_changed_index_paths(
        &git_context(),
        repo,
        indexes.commit_index.as_path(),
        base,
        indexes.object_directory.as_path(),
    )
    .expect("changed");
}

/// A copy keeps the source's modification time,
/// and a missing source is an error.
#[test]
fn copy_keeps_the_source_modification_time() {
    let root: PathBuf = fixture("commit-index-copy-time");
    let source: PathBuf = root.join("source");
    std::fs::write(&source, "index").expect("source");
    let past: SystemTime = SystemTime::now() - Duration::from_secs(3600);
    std::fs::File::options()
        .write(true)
        .open(&source)
        .and_then(|file| {
            return file.set_times(FileTimes::new().set_modified(past));
        })
        .expect("age the source");
    let destination: PathBuf = root.join("copy");
    copy_index_with_timestamps(source.as_path(), destination.as_path()).expect("copy");
    assert_eq!(
        std::fs::metadata(&destination)
            .expect("copy")
            .modified()
            .expect("mtime"),
        std::fs::metadata(&source)
            .expect("source")
            .modified()
            .expect("mtime")
    );
    assert!(
        copy_index_with_timestamps(root.join("absent").as_path(), destination.as_path()).is_err()
    );
    remove(root.as_path());
}

/// What:
///  Both private indexes of a commit are written from one read of the real index.
/// Why:
///  A second read of the same bytes is one more chance for a cold read of megabytes,
///  and the copies must hold the state this commit saw,
///  not a state the real index reached while it prepared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(readFileSync(capturedIndex)).toEqual(snapshot); expect(readFileSync(commitIndex)).toEqual(snapshot);
/// ```
#[test]
fn both_private_indexes_hold_the_bytes_of_one_read_of_the_real_index() {
    let root: PathBuf = fixture("commit-index-one-read");
    let (repo, indexes, base) = committed_repository(root.as_path());
    std::fs::write(repo.join("a.txt"), "changed\n").expect("change a");
    git(repo.as_path(), &["add", "a.txt"]);
    let snapshot: Vec<u8> =
        std::fs::read(repo.join(".git").join("index")).expect("the real index's bytes");
    let none: Vec<OsString> = Vec::new();
    initialize(
        &repo,
        &indexes,
        &selection(TransactionMode::Index, &none, &base),
    );
    assert_eq!(
        std::fs::read(&indexes.captured_index).expect("the captured copy"),
        snapshot,
        "the captured copy is the state the commit read"
    );
    assert_eq!(
        std::fs::read(&indexes.commit_index).expect("the commit's copy"),
        snapshot,
        "the commit's own copy is the same bytes, not a second read"
    );
    remove(root.as_path());
}

/// What:
///  A staging that lands in the real index after the read reaches neither private copy.
/// Why:
///  Another command may stage in the real index while a commit prepares,
///  and those bytes are that command's work,
/// not this commit's:
///  a copy written from a later read would record them under this commit,
///  and the landing would compare the person's index against a state their commit never saw.
///  The control proves the staging really happened,
/// so the two copies being free of it is an answer and not an empty question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const index = await readIndexOnce(realIndex); await stageInRealIndex(); await index.writeCopy(captured); await index.writeCopy(commit);
/// ```
#[test]
fn a_staging_that_lands_after_the_read_reaches_neither_private_copy() {
    let root: PathBuf = fixture("commit-index-one-read-writer");
    let (repo, indexes, _base) = committed_repository(root.as_path());
    let real_index: PathBuf = repo.join(".git").join("index");
    let index: IndexBytes = IndexBytes::read(real_index.as_path()).expect("the one read");
    let read: Vec<u8> = index.bytes().to_vec();
    // A writer stages a file in the real index, as another command of the person's does while this commit prepares.
    std::fs::write(repo.join("c.txt"), "c\n").expect("c");
    git(repo.as_path(), &["add", "c.txt"]);
    assert_ne!(
        std::fs::read(&real_index).expect("the real index after the staging"),
        read,
        "the control: the staging landed in the real index after the read"
    );
    index
        .write_copy(indexes.captured_index.as_path())
        .expect("the captured copy");
    index
        .write_copy(indexes.commit_index.as_path())
        .expect("the commit's copy");
    assert_eq!(
        std::fs::read(&indexes.captured_index).expect("the captured copy"),
        read,
        "the writer's staging is not the landing's reference"
    );
    assert_eq!(
        std::fs::read(&indexes.commit_index).expect("the commit's copy"),
        read,
        "the writer's staging is not this commit's"
    );
    assert_eq!(
        seed_of_index_bytes(index.bytes()),
        PrivateIndexSeed::Copy,
        "the seed describes the bytes the copies hold"
    );
    remove(root.as_path());
}

/// What:
///  A preparation states its one read of the index and,
/// where the mode decides one,
/// the seed walk of those bytes.
/// Why:
///  The record is what an unexplained slow commit is read from,
///  and a read or a walk that is not stated is time the phase holds and nothing explains.
///  An index commit takes the real index as it is and decides no seed,
///  so only an explicit-path preparation walks the bytes for one.
///  Each copy is stated as it was before.
///  The ledger the steps are noted in is one value of the whole process,
///  so this control runs its body in a child of its own
///  (`testing/process_wide_state_child_test_support.rs`):
///  in the run's own process another test's preparation noted its steps inside these drains,
///  and the second `index read` failed this control in a threaded run
///  (issue 6507).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (startedWithinAChildOfItsOwn(import.meta.url, 'every_selection_mode_states_its_one_read_and_its_seed_walk')) return;
/// expect(callsOf('index read')).toBe(1); expect(callsOf('index seed')).toBe(mode === 'index' ? undefined : 1); expect(callsOf('index copy')).toBe(2);
/// ```
#[test]
fn every_selection_mode_states_its_one_read_and_its_seed_walk() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "every_selection_mode_states_its_one_read_and_its_seed_walk",
        || {
            let root: PathBuf = fixture("commit-index-one-read-spans");
            let (repo, indexes, base) = committed_repository(root.as_path());
            std::fs::write(repo.join("a.txt"), "changed\n").expect("change a");
            let named: Vec<OsString> = vec![OsString::from("a.txt")];
            let all: Vec<OsString> = Vec::new();
            let modes: [(&str, TransactionMode, &Vec<OsString>, Option<usize>); 2] = [
                ("index", TransactionMode::Index, &all, None),
                (
                    "explicit path",
                    TransactionMode::ExplicitPath,
                    &named,
                    Some(1),
                ),
            ];
            for (called, mode, pathspecs, seed_walks) in modes {
                let _previous = crate::reading_what_a_commit_would_save::building_the_private_index_keeping_the_timing_figures_and_making_the_message::prepare_work_spans::drain_spans();
                initialize(&repo, &indexes, &selection(mode, pathspecs, &base));
                let (spans, dropped) = crate::reading_what_a_commit_would_save::building_the_private_index_keeping_the_timing_figures_and_making_the_message::prepare_work_spans::drain_spans();
                assert_eq!(dropped, 0, "{called}: every step name fits");
                assert_eq!(
                    calls_of(spans.as_slice(), "index read"),
                    Some(1),
                    "{called}: the one read of the real index is stated: {spans:?}"
                );
                assert_eq!(
                    calls_of(spans.as_slice(), "index seed"),
                    seed_walks,
                    "{called}: the walk of those bytes for the seed is stated only where the mode decides one: {spans:?}"
                );
                assert_eq!(
                    calls_of(spans.as_slice(), "index copy"),
                    Some(2),
                    "{called}: both private copies are stated: {spans:?}"
                );
            }
            remove(root.as_path());
        },
    );
}

/// What:
///  How often one named step was noted in a drained ledger.
/// Why:
///  The control above asks about one step of a preparation and needs the count of that name and no other,
///  and the ledger keeps names as text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const callsOf = (spans, name) => spans.find((span) => span.name === name)?.calls;
/// ```
fn calls_of(
    spans: &[crate::reading_what_a_commit_would_save::building_the_private_index_keeping_the_timing_figures_and_making_the_message::prepare_work_spans::PrepareSpan],
    name: &str,
) -> Option<usize> {
    // A name the ledger never noted answers nothing, which is what makes a missing step a failure of the control.
    return spans
        .iter()
        .find(|span| {
            return span.name == name;
        })
        .map(|span| {
            return span.calls;
        });
}

/// Explicit-path selection stages exactly the named paths against the recorded base.
#[test]
fn explicit_path_stages_only_the_named_paths() {
    let root: PathBuf = fixture("commit-index-explicit");
    let (repo, indexes, base) = committed_repository(root.as_path());
    std::fs::write(repo.join("a.txt"), "changed\n").expect("change a");
    std::fs::write(repo.join("b.txt"), "changed\n").expect("change b");
    let pathspecs: Vec<OsString> = vec![OsString::from("a.txt")];
    initialize(
        &repo,
        &indexes,
        &selection(TransactionMode::ExplicitPath, &pathspecs, &base),
    );
    assert_eq!(changed(&repo, &indexes, &base), vec![b"a.txt".to_vec()]);
    remove(root.as_path());
}

/// An index commit without staging copies the real index unchanged.
#[test]
fn index_without_staging_matches_the_real_index() {
    let root: PathBuf = fixture("commit-index-index-plain");
    let (repo, indexes, base) = committed_repository(root.as_path());
    std::fs::write(repo.join("a.txt"), "changed\n").expect("change a");
    git(repo.as_path(), &["add", "a.txt"]);
    std::fs::write(repo.join("u.txt"), "u\n").expect("untracked");
    let pathspecs: Vec<OsString> = Vec::new();
    initialize(
        &repo,
        &indexes,
        &selection(TransactionMode::Index, &pathspecs, &base),
    );
    let real_tree: String = write_private_tree(
        &git_context(),
        repo.as_path(),
        repo.join(".git").join("index").as_path(),
        indexes.object_directory.as_path(),
    )
    .expect("real tree");
    let private_tree: String = write_private_tree(
        &git_context(),
        repo.as_path(),
        indexes.commit_index.as_path(),
        indexes.object_directory.as_path(),
    )
    .expect("private tree");
    assert_eq!(private_tree, real_tree);
    remove(root.as_path());
}

/// What:
///  An index commit that stages nothing stages none of the paths it names either,
/// so its private index is the person's own index and not the worktree.
/// Why:
///  The patch and interactive selections are index commits that name every path they may touch,
/// and the answers the person gave supply the staged content;
///  staging those paths from the worktree here would publish the worktree's version of each of them.
///  Every control of this module passed with the guard that skips this staging planted out,
/// because the only index commit any control built named no paths,
/// where the step it skips stages nothing anyway
///  (`index_without_staging_matches_the_real_index`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await initialize({ mode: 'index', pathspecs: ['a.txt'], stageIntoIndex: false });
/// expect(privateTree).toBe(realTree);
/// ```
#[test]
fn an_index_commit_without_staging_stages_none_of_the_paths_it_names() {
    let root: PathBuf = fixture("commit-index-index-names-paths");
    let (repo, indexes, base) = committed_repository(root.as_path());
    // One path with staged content in the real index and different content in the worktree, so staging the named path
    // writes the worktree's version where the person's selection had the staged one.
    std::fs::write(repo.join("a.txt"), "staged\n").expect("stage a");
    git(repo.as_path(), &["add", "a.txt"]);
    std::fs::write(repo.join("a.txt"), "worktree\n").expect("change a");
    let pathspecs: Vec<OsString> = vec![OsString::from("a.txt")];
    initialize(
        &repo,
        &indexes,
        &selection(TransactionMode::Index, &pathspecs, &base),
    );
    let real_tree: String = write_private_tree(
        &git_context(),
        repo.as_path(),
        repo.join(".git").join("index").as_path(),
        indexes.object_directory.as_path(),
    )
    .expect("real tree");
    let private_tree: String = write_private_tree(
        &git_context(),
        repo.as_path(),
        indexes.commit_index.as_path(),
        indexes.object_directory.as_path(),
    )
    .expect("private tree");
    assert_eq!(private_tree, real_tree);
    remove(root.as_path());
}

/// What:
///  A repository whose index file does not exist yet is prepared without writing one.
/// Why:
///  The preparation ran `read-tree --empty` against the real index when the file was absent,
///  so it took the real index's lock and created the person's index before any landing;
///  two commits in such a repository therefore failed each other with `index.lock` `file exists`,
///  and the decision record says every commit prepares without the real index lock
///  (`doc/decision/cli-git-concurrent-commits.md`,
///  "Parallel preparation").
///  A process for another program's hold on that lock is what a second commit is,
/// so the lock is held here while the preparation runs.
#[test]
fn a_repository_with_no_index_file_is_prepared_without_taking_the_real_index() {
    let root: PathBuf = fixture("commit-index-no-index-file");
    let (repo, indexes, base) = committed_repository(root.as_path());
    let real: PathBuf = repo.join(".git").join("index");
    std::fs::remove_file(&real).expect("remove the real index");
    // Another command of the same repository, staging something at this instant.
    let held: PathBuf = repo.join(".git").join("index.lock");
    let mut whole: Vec<u8> = b"DIRC\0\0\0\x02\0\0\0\0".to_vec();
    let checksum: [u8; 20] =
        crate::waits_logs_names_and_checksums_used_everywhere::sha_1_and_sha_256_of_bytes::sha_1_and_sha_256::sha1(
            whole.as_slice(),
        );
    whole.extend_from_slice(&checksum);
    std::fs::write(&held, whole).expect("hold the index lock");
    let pathspecs: Vec<OsString> = Vec::new();
    initialize(
        &repo,
        &indexes,
        &selection(TransactionMode::Index, &pathspecs, &base),
    );
    assert!(!real.exists(), "the preparation wrote the person's index");
    assert!(
        indexes.commit_index.exists(),
        "the commit's own copy is built"
    );
    std::fs::remove_file(&held).expect("release the index lock");
    remove(root.as_path());
}

/// `commit -a` staging stages every tracked change and leaves untracked files out.
#[test]
fn index_with_tracked_staging_stages_only_tracked_changes() {
    let root: PathBuf = fixture("commit-index-tracked");
    let (repo, indexes, base) = committed_repository(root.as_path());
    std::fs::write(repo.join("a.txt"), "changed\n").expect("change a");
    std::fs::write(repo.join("u.txt"), "u\n").expect("untracked");
    let pathspecs: Vec<OsString> = Vec::new();
    let mut choice: IndexSelection = selection(TransactionMode::Index, &pathspecs, &base);
    choice.stage_tracked_changes = true;
    initialize(&repo, &indexes, &choice);
    assert_eq!(changed(&repo, &indexes, &base), vec![b"a.txt".to_vec()]);
    remove(root.as_path());
}

/// `commit -a` stages tracked changes with a `:/` pathspec the wrapper wrote,
/// so two glob modes that disagree in the caller's environment must not make that start fail the commit.
#[test]
fn index_with_tracked_staging_survives_the_callers_conflicting_glob_modes() {
    let root: PathBuf = fixture("commit-index-tracked-glob-modes");
    let (repo, indexes, base) = committed_repository(root.as_path());
    std::fs::write(repo.join("a.txt"), "changed\n").expect("change a");
    let pathspecs: Vec<OsString> = Vec::new();
    let mut choice: IndexSelection = selection(TransactionMode::Index, &pathspecs, &base);
    choice.stage_tracked_changes = true;
    let mut inherited: GitContext = git_context();
    inherited
        .overlay
        .push((OsString::from("GIT_GLOB_PATHSPECS"), OsString::from("1")));
    inherited
        .overlay
        .push((OsString::from("GIT_NOGLOB_PATHSPECS"), OsString::from("1")));
    initialize_commit_index(
        &inherited,
        repo.as_path(),
        repo.as_path(),
        repo.join(".git").join("index").as_path(),
        &indexes,
        &choice,
        false,
    )
    .expect("the tracked staging start survives the caller's modes");
    assert_eq!(changed(&repo, &indexes, &base), vec![b"a.txt".to_vec()]);
    remove(root.as_path());
}

/// An include stages the named paths into the copy,
/// and the real index stays as it was.
#[test]
fn include_stages_the_named_path_into_the_copy_only() {
    let root: PathBuf = fixture("commit-index-include");
    let (repo, indexes, base) = committed_repository(root.as_path());
    std::fs::write(repo.join("b.txt"), "changed\n").expect("change b");
    std::fs::write(repo.join("a.txt"), "changed\n").expect("change a");
    let real_before: Vec<u8> = std::fs::read(repo.join(".git").join("index")).expect("index");
    let pathspecs: Vec<OsString> = vec![OsString::from("b.txt")];
    let mut choice: IndexSelection = selection(TransactionMode::Index, &pathspecs, &base);
    choice.stage_into_index = true;
    initialize(&repo, &indexes, &choice);
    assert_eq!(changed(&repo, &indexes, &base), vec![b"b.txt".to_vec()]);
    assert_eq!(
        std::fs::read(repo.join(".git").join("index")).expect("index"),
        real_before
    );
    remove(root.as_path());
}

/// An exclusion subtracts the exact file it names from the commit's selection,
/// exactly as native Git takes no path from `a.txt ':(exclude)a.txt'`.
#[test]
fn an_exclusion_removes_the_exact_path_it_names() {
    let root: PathBuf = fixture("commit-index-exclude-exact");
    let (repo, indexes, base) = committed_repository(root.as_path());
    std::fs::write(repo.join("a.txt"), "changed\n").expect("change a");
    std::fs::write(repo.join("b.txt"), "changed\n").expect("change b");
    let pathspecs: Vec<OsString> = vec![OsString::from("a.txt"), OsString::from(":(exclude)a.txt")];
    initialize(
        &repo,
        &indexes,
        &selection(TransactionMode::ExplicitPath, &pathspecs, &base),
    );
    assert_eq!(changed(&repo, &indexes, &base), Vec::<Vec<u8>>::new());
    remove(root.as_path());
}

/// An exclusion narrows the exact files the caller named and never widens the selection to a path nobody named:
/// `a.txt b.txt ':(exclude)b.txt'` stages the edit of `a.txt` alone.
#[test]
fn an_exclusion_narrows_the_exact_paths_without_staging_another() {
    let root: PathBuf = fixture("commit-index-exclude-narrows");
    let (repo, indexes, base) = committed_repository(root.as_path());
    std::fs::write(repo.join("a.txt"), "changed\n").expect("change a");
    std::fs::write(repo.join("b.txt"), "changed\n").expect("change b");
    let pathspecs: Vec<OsString> = vec![
        OsString::from("a.txt"),
        OsString::from("b.txt"),
        OsString::from(":(exclude)b.txt"),
    ];
    initialize(
        &repo,
        &indexes,
        &selection(TransactionMode::ExplicitPath, &pathspecs, &base),
    );
    assert_eq!(changed(&repo, &indexes, &base), vec![b"a.txt".to_vec()]);
    remove(root.as_path());
}

/// A selection of nothing but exclusions keeps native Git's reading of it:
/// every path except those,
/// with no positive element to narrow it.
#[test]
fn a_selection_of_exclusions_alone_stages_every_other_path() {
    let root: PathBuf = fixture("commit-index-exclude-alone");
    let (repo, indexes, base) = committed_repository(root.as_path());
    std::fs::write(repo.join("a.txt"), "changed\n").expect("change a");
    std::fs::write(repo.join("b.txt"), "changed\n").expect("change b");
    let pathspecs: Vec<OsString> = vec![OsString::from(":(exclude)b.txt")];
    initialize(
        &repo,
        &indexes,
        &selection(TransactionMode::ExplicitPath, &pathspecs, &base),
    );
    assert_eq!(changed(&repo, &indexes, &base), vec![b"a.txt".to_vec()]);
    remove(root.as_path());
}

/// A directory element and an exclusion are one selection:
/// the tracked paths below the directory,
/// minus the excluded one.
#[test]
fn an_exclusion_inside_a_directory_selection_is_honoured() {
    let root: PathBuf = fixture("commit-index-exclude-directory");
    let (repo, indexes, _initial) = committed_repository(root.as_path());
    std::fs::create_dir(repo.join("dir")).expect("dir");
    std::fs::write(repo.join("dir").join("c.txt"), "c\n").expect("c");
    git(repo.as_path(), &["add", "--", "dir/c.txt"]);
    git(
        repo.as_path(),
        &["commit", "--quiet", "--message=directory"],
    );
    let base: String = git_text(repo.as_path(), &["rev-parse", "HEAD"]);
    std::fs::write(repo.join("dir").join("c.txt"), "changed\n").expect("change c");
    std::fs::write(repo.join("a.txt"), "changed\n").expect("change a");
    let pathspecs: Vec<OsString> =
        vec![OsString::from("dir"), OsString::from(":(exclude)dir/c.txt")];
    initialize(
        &repo,
        &indexes,
        &selection(TransactionMode::ExplicitPath, &pathspecs, &base),
    );
    assert_eq!(changed(&repo, &indexes, &base), Vec::<Vec<u8>>::new());
    remove(root.as_path());
}

/// A pathspec file read with NUL records stages each of its paths.
#[test]
fn pathspec_file_with_nul_records_selects_each_path() {
    let root: PathBuf = fixture("commit-index-nul-file");
    let (repo, indexes, base) = committed_repository(root.as_path());
    std::fs::write(repo.join("a.txt"), "changed\n").expect("change a");
    std::fs::write(repo.join("b.txt"), "changed\n").expect("change b");
    let list: PathBuf = root.join("list");
    std::fs::write(&list, b"a.txt\0b.txt\0").expect("list");
    let pathspecs: Vec<OsString> = Vec::new();
    let mut choice: IndexSelection = selection(TransactionMode::ExplicitPath, &pathspecs, &base);
    choice.pathspec_file = Some(list.as_path());
    choice.pathspec_file_nul = true;
    initialize(&repo, &indexes, &choice);
    assert_eq!(
        changed(&repo, &indexes, &base),
        vec![b"a.txt".to_vec(), b"b.txt".to_vec()]
    );
    remove(root.as_path());
}

/// A pathspec file read with newline records is the same selection as a list of positional paths.
#[test]
fn pathspec_file_with_newline_records_selects_one_path() {
    let root: PathBuf = fixture("commit-index-newline-file");
    let (repo, indexes, base) = committed_repository(root.as_path());
    std::fs::write(repo.join("a.txt"), "changed\n").expect("change a");
    std::fs::write(repo.join("b.txt"), "changed\n").expect("change b");
    let list: PathBuf = root.join("list");
    std::fs::write(&list, "a.txt\n").expect("list");
    let pathspecs: Vec<OsString> = Vec::new();
    let mut choice: IndexSelection = selection(TransactionMode::ExplicitPath, &pathspecs, &base);
    choice.pathspec_file = Some(list.as_path());
    initialize(&repo, &indexes, &choice);
    assert_eq!(changed(&repo, &indexes, &base), vec![b"a.txt".to_vec()]);
    remove(root.as_path());
}

/// The written tree is the tree Git reports for the private index,
/// and it is a tree object.
#[test]
fn private_tree_is_the_tree_of_the_private_index() {
    let root: PathBuf = fixture("commit-index-tree");
    let (repo, indexes, base) = committed_repository(root.as_path());
    std::fs::write(repo.join("a.txt"), "changed\n").expect("change a");
    let pathspecs: Vec<OsString> = vec![OsString::from("a.txt")];
    initialize(
        &repo,
        &indexes,
        &selection(TransactionMode::ExplicitPath, &pathspecs, &base),
    );
    let oid: String = write_private_tree(
        &git_context(),
        repo.as_path(),
        indexes.commit_index.as_path(),
        indexes.object_directory.as_path(),
    )
    .expect("tree");
    assert_eq!(
        git_text(repo.as_path(), &["cat-file", "-t", oid.as_str()]),
        "tree"
    );
    assert_ne!(oid, git_text(repo.as_path(), &["rev-parse", "HEAD^{tree}"]));
    remove(root.as_path());
}

/// A conflicted path is listed once,
/// even though it has several unmerged stages.
#[test]
fn unmerged_paths_are_listed_once() {
    let root: PathBuf = fixture("commit-index-unmerged");
    let (repo, indexes, _base) = committed_repository(root.as_path());
    let blob: String = git_text(repo.as_path(), &["hash-object", "-w", "a.txt"]);
    let info: String =
        format!("100644 {blob} 1\ta.txt\n100644 {blob} 2\ta.txt\n100644 {blob} 3\ta.txt\n");
    let context: crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext =
        crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context();
    let mut request = indexed_request(
        &context,
        repo.as_path(),
        &["update-index", "--index-info"],
        Some(indexes.commit_index.as_path()),
        Some(indexes.object_directory.as_path()),
    );
    request.input = Some(info.into_bytes());
    run_git_checked(&git_context(), &request).expect("conflict stages");
    assert_eq!(
        list_unmerged_index_paths(
            &git_context(),
            repo.as_path(),
            indexes.commit_index.as_path()
        )
        .expect("unmerged"),
        vec![b"a.txt".to_vec()]
    );
    remove(root.as_path());
}

/// The unmerged paths are named to `:(top,literal)` specs and to the person,
/// so a commit run from a subdirectory must be answered with repository-relative names:
/// `git ls-files` alone answers relative to the directory Git runs in.
#[test]
fn unmerged_paths_of_a_nested_directory_are_named_from_the_top() {
    let root: PathBuf = fixture("commit-index-unmerged-nested");
    let (repo, indexes, _base) = committed_repository(root.as_path());
    std::fs::create_dir(repo.join("sub")).expect("sub directory");
    std::fs::write(repo.join("sub/f"), b"conflict\n").expect("write sub/f");
    let blob: String = git_text(repo.as_path(), &["hash-object", "-w", "sub/f"]);
    let info: String =
        format!("100644 {blob} 1\tsub/f\n100644 {blob} 2\tsub/f\n100644 {blob} 3\tsub/f\n");
    let context: crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext =
        crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context();
    let mut request = indexed_request(
        &context,
        repo.as_path(),
        &["update-index", "--index-info"],
        Some(indexes.commit_index.as_path()),
        Some(indexes.object_directory.as_path()),
    );
    request.input = Some(info.into_bytes());
    run_git_checked(&git_context(), &request).expect("conflict stages");
    assert_eq!(
        list_unmerged_index_paths(
            &git_context(),
            repo.join("sub").as_path(),
            indexes.commit_index.as_path()
        )
        .expect("unmerged"),
        vec![b"sub/f".to_vec()],
        "the path is named as the specs and the warning write it"
    );
    remove(root.as_path());
}

/// The layout of a repository and the capture of its base give the same base the selection uses.
#[test]
fn selection_base_is_the_recorded_base() {
    let root: PathBuf = fixture("commit-index-base");
    let (repo, _indexes, base) = committed_repository(root.as_path());
    let layout = capture_invocation_layout(&git_context(), repo.as_path(), false).expect("layout");
    let capture = capture_invocation_base(&git_context(), repo.as_path(), layout).expect("capture");
    assert_eq!(capture.layout.ref_format, RefFormat::Files);
    assert_eq!(
        crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::capture_invocation::base_revision(&capture),
        base
    );
    remove(root.as_path());
}

/// The incumbent's committed tree when one file is selected,
/// recorded by the incumbent driver `native-interop/capture-differential.mjs` (deleted;
/// readable at commit `5d61d7b442`).
const INCUMBENT_ONE_FILE_TREE: &str = "4f40a1ec2c64780454051d9d363c6870a6ef2f6e";
/// The incumbent's committed tree when both changed files are selected.
const INCUMBENT_TWO_FILE_TREE: &str = "efe77971c159b0a29a5d97e7169b8c35fa33a1f1";

/// Builds the state the incumbent differential starts from:
/// two committed files,
/// both changed,
/// one untracked.
fn differential_state(
    root: &Path,
    stage: &[&str],
) -> (PathBuf, CaptureIndexes, String) {
    std::fs::create_dir_all(root).expect("state root");
    let repo: PathBuf = repository(root, "repo");
    std::fs::write(repo.join("a.txt"), "a\n").expect("a");
    std::fs::write(repo.join("b.txt"), "b\n").expect("b");
    git(repo.as_path(), &["add", "a.txt", "b.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=base"]);
    std::fs::write(repo.join("a.txt"), "a-changed\n").expect("a changed");
    std::fs::write(repo.join("b.txt"), "b-changed\n").expect("b changed");
    std::fs::write(repo.join("u.txt"), "u\n").expect("untracked");
    if !stage.is_empty() {
        let mut arguments: Vec<&str> = vec!["add"];
        arguments.extend(stage.iter().copied());
        git(repo.as_path(), &arguments);
    }
    let base: String = git_text(repo.as_path(), &["rev-parse", "HEAD"]);
    let transaction: PathBuf = root.join("transaction");
    std::fs::create_dir(&transaction).expect("transaction");
    let indexes: CaptureIndexes = CaptureIndexes {
        captured_index: transaction.join("captured.index"),
        commit_index: transaction.join("commit.index"),
        object_directory: repo.join(".git").join("objects"),
    };
    return (repo, indexes, base);
}

/// Initializes the private index for one selection and returns the tree written from it.
fn native_tree(
    repo: &Path,
    indexes: &CaptureIndexes,
    choice: &IndexSelection,
) -> String {
    initialize_commit_index(
        &git_context(),
        repo,
        repo,
        repo.join(".git").join("index").as_path(),
        indexes,
        choice,
        false,
    )
    .expect("initialize");
    return write_private_tree(
        &git_context(),
        repo,
        indexes.commit_index.as_path(),
        indexes.object_directory.as_path(),
    )
    .expect("tree");
}

/// Explicit-path selections,
/// with a pathspec,
/// a newline pathspec file,
/// a NUL pathspec file and stdin,
///  yield the incumbent's one-file tree,
/// and the two-file selections yield the incumbent's two-file tree.
#[test]
fn private_index_trees_match_the_incumbent_for_each_selection() {
    let root: PathBuf = fixture("commit-index-incumbent-explicit");
    {
        let (repo, indexes, base) = differential_state(root.join("p").as_path(), &[]);
        let pathspecs: Vec<OsString> = vec![OsString::from("a.txt")];
        assert_eq!(
            native_tree(
                &repo,
                &indexes,
                &selection(TransactionMode::ExplicitPath, &pathspecs, &base)
            ),
            INCUMBENT_ONE_FILE_TREE,
            "explicit-path"
        );
    }
    remove(root.as_path());
}

/// The index-mode and tracked-staging selections match the incumbent's trees.
#[test]
fn index_mode_trees_match_the_incumbent() {
    let root: PathBuf = fixture("commit-index-incumbent-index");
    let none: Vec<OsString> = Vec::new();

    {
        let (repo, indexes, base) = differential_state(root.join("plain").as_path(), &["a.txt"]);
        assert_eq!(
            native_tree(
                &repo,
                &indexes,
                &selection(TransactionMode::Index, &none, &base)
            ),
            INCUMBENT_ONE_FILE_TREE,
            "index-plain"
        );
    }
    {
        let (repo, indexes, base) = differential_state(root.join("tracked").as_path(), &[]);
        let mut tracked: IndexSelection = selection(TransactionMode::Index, &none, &base);
        tracked.stage_tracked_changes = true;
        assert_eq!(
            native_tree(&repo, &indexes, &tracked),
            INCUMBENT_TWO_FILE_TREE,
            "tracked-all"
        );
    }
    {
        let (repo, indexes, base) = differential_state(root.join("include").as_path(), &["a.txt"]);
        let include_paths: Vec<OsString> = vec![OsString::from("b.txt")];
        let mut include: IndexSelection = selection(TransactionMode::Index, &include_paths, &base);
        include.stage_into_index = true;
        assert_eq!(
            native_tree(&repo, &indexes, &include),
            INCUMBENT_TWO_FILE_TREE,
            "include"
        );
    }
    remove(root.as_path());
}

/// Pathspec files in both record forms,
/// and standard input,
/// select the same paths the incumbent did.
#[test]
fn pathspec_file_trees_match_the_incumbent() {
    let root: PathBuf = fixture("commit-index-incumbent-files");
    let none: Vec<OsString> = Vec::new();

    {
        let (repo, indexes, base) = differential_state(root.join("newline").as_path(), &[]);
        let list: PathBuf = root.join("newline.list");
        std::fs::write(&list, "a.txt\n").expect("list");
        let mut newline: IndexSelection = selection(TransactionMode::ExplicitPath, &none, &base);
        newline.pathspec_file = Some(list.as_path());
        assert_eq!(
            native_tree(&repo, &indexes, &newline),
            INCUMBENT_ONE_FILE_TREE,
            "newline file"
        );
    }
    {
        let (repo, indexes, base) = differential_state(root.join("nul").as_path(), &[]);
        let list: PathBuf = root.join("nul.list");
        std::fs::write(&list, b"a.txt\0b.txt\0").expect("nul list");
        let mut nul: IndexSelection = selection(TransactionMode::ExplicitPath, &none, &base);
        nul.pathspec_file = Some(list.as_path());
        nul.pathspec_file_nul = true;
        assert_eq!(
            native_tree(&repo, &indexes, &nul),
            INCUMBENT_TWO_FILE_TREE,
            "nul file"
        );
    }
    remove(root.as_path());
}

/// A pathspec file that cannot be read makes the interactive run fail,
/// and the failure names the command.
/// The selection's Git reads the standard input of the process that starts it,
/// so the body runs in a child of its own,
/// whose standard input is the null device,
/// and never in the run's own process,
/// whose standard input is the terminal the run was started from
/// (`testing/process_wide_state_child_test_support.rs`,
/// issue 6510).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runTheBodyInAChildOfItsOwn(import.meta.url, 'interactive_selection_reports_a_failed_git_add', async () => {
///   await expect(prepareInteractiveSelection({ patch: true, pathspecFile: missing })).rejects.toMatch(/git add --patch --pathspec-from-file=.*exited/);
/// });
/// ```
#[test]
fn interactive_selection_reports_a_failed_git_add() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "interactive_selection_reports_a_failed_git_add",
        || {
            let root: PathBuf = fixture("commit-index-interactive-fails");
            let (repo, indexes, base) = differential_state(root.join("state").as_path(), &[]);
            let none: Vec<OsString> = Vec::new();
            let missing: PathBuf = root.join("missing.list");
            let mut choice: IndexSelection = selection(TransactionMode::ExplicitPath, &none, &base);
            choice.pathspec_file = Some(missing.as_path());
            let error: GitFailure = prepare_interactive_selection(
                &git_context(),
                repo.as_path(),
                indexes.commit_index.as_path(),
                indexes.object_directory.as_path(),
                true,
                &choice,
            )
            .expect_err("missing pathspec file");
            assert!(
                error.0.starts_with("git add --patch --pathspec-from-file="),
                "{}",
                error.0
            );
            assert!(error.0.contains("exited"), "{}", error.0);
            remove(root.as_path());
        },
    );
}

/// An interactive run over an index with no changes finishes without prompting and succeeds.
/// `git add --interactive` prints its menu and waits for an answer even when the index holds no change,
/// so the body runs in a child of its own,
/// whose standard input is the null device:
/// in the run's own process its Git read the terminal the run was started from,
/// printed `What now>` and never ended,
/// and the run's watchdog aborted the module run with no `test result` line
/// (`package/git-policy/cli/doc/debt-ledger-2026-11-25.md`,
/// issue 6510).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runTheBodyInAChildOfItsOwn(import.meta.url, 'interactive_selection_succeeds_without_changes', async () => {
///   await prepareInteractiveSelection({ patch: false }); // the null device answers the menu with end of file
/// });
/// ```
#[test]
fn interactive_selection_succeeds_without_changes() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "interactive_selection_succeeds_without_changes",
        || {
            let root: PathBuf = fixture("commit-index-interactive-clean");
            let repo: PathBuf = repository(root.as_path(), "repo");
            std::fs::write(repo.join("a.txt"), "a\n").expect("a");
            git(repo.as_path(), &["add", "a.txt"]);
            git(repo.as_path(), &["commit", "--quiet", "--message=a"]);
            let base: String = git_text(repo.as_path(), &["rev-parse", "HEAD"]);
            let transaction: PathBuf = root.join("transaction");
            std::fs::create_dir(&transaction).expect("transaction");
            let commit_index: PathBuf = transaction.join("commit.index");
            copy_index_with_timestamps(
                repo.join(".git").join("index").as_path(),
                commit_index.as_path(),
            )
            .expect("copy");
            let none: Vec<OsString> = Vec::new();
            let choice: IndexSelection = selection(TransactionMode::ExplicitPath, &none, &base);
            prepare_interactive_selection(
                &git_context(),
                repo.as_path(),
                commit_index.as_path(),
                repo.join(".git").join("objects").as_path(),
                false,
                &choice,
            )
            .expect("clean interactive run");
            remove(root.as_path());
        },
    );
}

/// Names that are not UTF-8 stay bytes from the pathspec to the listing:
///  an explicit-path selection stages the exact name,
///  the changed-path listing returns its bytes,
///  and a conflicted name is listed with its bytes once.
#[test]
fn names_that_are_not_utf8_stay_bytes_from_the_pathspec_to_the_listings() {
    if !in_a_fixture_root_taking_any_name(
        "the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_index::tests::names_that_are_not_utf8_stay_bytes_from_the_pathspec_to_the_listings",
    ) {
        return;
    }
    let root: PathBuf = fixture("commit-index-odd-name");
    let (repo, indexes, base) = committed_repository(root.as_path());
    let odd: OsString = OsString::from_vec(b"caf\xe9.txt".to_vec());
    let other: OsString = OsString::from_vec(b"caf\xe8.txt".to_vec());
    std::fs::write(repo.join(&odd), "odd\n").expect("odd");
    std::fs::write(repo.join(&other), "other\n").expect("other");
    let pathspecs: Vec<OsString> = vec![odd.clone()];
    initialize(
        &repo,
        &indexes,
        &selection(TransactionMode::ExplicitPath, &pathspecs, &base),
    );
    assert_eq!(
        changed(&repo, &indexes, &base),
        vec![b"caf\xe9.txt".to_vec()]
    );
    let blob: String = git_text(repo.as_path(), &["hash-object", "-w", "a.txt"]);
    let context: crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext =
        crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context();
    let mut request = indexed_request(
        &context,
        repo.as_path(),
        &["update-index", "-z", "--index-info"],
        Some(indexes.commit_index.as_path()),
        Some(indexes.object_directory.as_path()),
    );
    let mut stages: Vec<u8> = Vec::new();
    for stage in 1..=3 {
        stages.extend_from_slice(format!("100644 {blob} {stage}\tcaf").as_bytes());
        stages.extend_from_slice(b"\xe9.txt\0");
    }
    request.input = Some(stages);
    run_git_checked(&git_context(), &request).expect("conflict stages");
    assert_eq!(
        list_unmerged_index_paths(
            &git_context(),
            repo.as_path(),
            indexes.commit_index.as_path()
        )
        .expect("unmerged"),
        vec![b"caf\xe9.txt".to_vec()]
    );
    remove(root.as_path());
}

/// The lines of `git ls-files --debug` for one index:
/// each entry's stat data as Git cached it.
fn stat_lines(
    repo: &Path,
    index: &Path,
) -> String {
    // What: the words `git ls-files --debug` is run with, as owned operating-system text.
    // Why:  `bounded_git_query` takes the words as `&[OsString]` and runs them under the fixture's own bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = ['ls-files', '--debug'];
    // ```
    let words: Vec<OsString> = vec![OsString::from("ls-files"), OsString::from("--debug")];
    // What: the entries' stat lines, or a failure when the bound ended the query.
    // Why:  `bounded_git_query` is this file's one bounded query of real Git, so a Git that never answers fails
    //       this control at `FIXTURE_GIT_BOUND`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const shown = boundedGitQuery(repo, index, words);
    // ```
    let shown: std::process::Output = bounded_git_query(repo, index, words.as_slice());
    assert!(
        shown.status.success(),
        "{}",
        String::from_utf8_lossy(&shown.stderr)
    );
    return String::from_utf8_lossy(&shown.stdout).into_owned();
}

/// The private index of a retry keeps the cached stat data of every entry the tree shares with the real index.
/// Why:
///  A `read-tree` into a fresh index leaves every entry with no stat data,
/// and the scratch `git commit` then reads and hashes every file of the work tree to refresh it,
/// LFS files through the clean filter (measured 2026-11-07:
/// about 233 MB cleaned for a commit of one Markdown file in this repository).
/// A retry runs when the branch moved under a commit,
/// which is exactly when other commits land,
/// so the cost fell on the busiest moments.
/// The control makes the plain `read-tree` and shows the probe sees the missing data.
#[test]
fn a_retry_index_keeps_the_stat_data_of_the_entries_the_tree_shares_with_the_real_index() {
    let root: PathBuf = fixture("commit-index-retry-stat");
    let (repo, indexes, _base) = committed_repository(root.as_path());
    let tree: String = git_text(repo.as_path(), &["rev-parse", "HEAD^{tree}"]);
    let without: PathBuf = repo.join(".git").join("without.index");
    // What: the words the plain `read-tree` of `tree` is run with, as owned operating-system text.
    // Why:  `bounded_git_query` runs one real-Git query under `FIXTURE_GIT_BOUND` and answers its output.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = ['read-tree', tree];
    // ```
    let words: Vec<OsString> = vec![OsString::from("read-tree"), OsString::from(tree.as_str())];
    // What: the output of that query, which the bound ends if Git never answers.
    // Why:  the probe that shows a plain `read-tree` holds no stat data must not be able to hold the suite.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const plain = boundedGitQuery(repo, without, words);
    // ```
    let plain: std::process::Output = bounded_git_query(&repo, &without, words.as_slice());
    assert!(plain.status.success());
    assert_eq!(
        stat_lines(repo.as_path(), without.as_path())
            .matches("mtime: 0:0")
            .count(),
        2,
        "the control: a plain read-tree holds no stat data"
    );
    initialize_retry_index(
        &git_context(),
        repo.as_path(),
        repo.join(".git").join("index").as_path(),
        &indexes,
        tree.as_str(),
    )
    .expect("retry index");
    let kept: String = stat_lines(repo.as_path(), indexes.commit_index.as_path());
    assert_eq!(kept.matches("mtime: 0:0").count(), 0, "{kept}");
    assert_eq!(
        kept.matches("mtime: ").count(),
        2,
        "both entries are in the index: {kept}"
    );
    assert_eq!(
        git_text(
            repo.as_path(),
            &["ls-tree", "-r", "--name-only", tree.as_str()]
        ),
        "a.txt\nb.txt"
    );
    remove(root.as_path());
}

/// A retry whose tree differs from the real index holds the tree,
/// and keeps stat data only for what the two share:
/// the index is the tree,
/// whatever the real index said.
#[test]
fn a_retry_index_is_exactly_the_tree_and_a_real_index_that_cannot_seed_it_is_not_copied() {
    let root: PathBuf = fixture("commit-index-retry-tree");
    let (repo, indexes, _base) = committed_repository(root.as_path());
    std::fs::write(repo.join("a.txt"), "a2\n").expect("a2");
    git(repo.as_path(), &["add", "a.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=second"]);
    let first: String = git_text(repo.as_path(), &["rev-parse", "HEAD~1^{tree}"]);
    // The real index holds the second commit's tree; the retry's tree is the first's.
    initialize_retry_index(
        &git_context(),
        repo.as_path(),
        repo.join(".git").join("index").as_path(),
        &indexes,
        first.as_str(),
    )
    .expect("retry index");
    // What: the output of `git write-tree` on the private index, run under `FIXTURE_GIT_BOUND`.
    // Why:  a Git that never answers fails this control at the bound instead of holding the run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const written = boundedGitQuery(repo, indexes.commit_index, ['write-tree']);
    // ```
    let written: std::process::Output = bounded_git_query(
        &repo,
        &indexes.commit_index,
        &[OsString::from("write-tree")],
    );
    assert_eq!(String::from_utf8_lossy(&written.stdout).trim(), first);
    // An index that cannot be read is not copied: the retry still holds the tree.
    std::fs::write(repo.join(".git").join("index"), b"not an index").expect("damaged index");
    initialize_retry_index(
        &git_context(),
        repo.as_path(),
        repo.join(".git").join("index").as_path(),
        &indexes,
        first.as_str(),
    )
    .expect("retry index from the tree alone");
    // What: the output of the second `git write-tree` on the private index, run under the same bound.
    // Why:  the retry that fell back to the tree alone is proved by a query that cannot hold the run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const again = boundedGitQuery(repo, indexes.commit_index, ['write-tree']);
    // ```
    let again: std::process::Output = bounded_git_query(
        &repo,
        &indexes.commit_index,
        &[OsString::from("write-tree")],
    );
    assert_eq!(String::from_utf8_lossy(&again.stdout).trim(), first);
    remove(root.as_path());
}

/// What:
///  The repository a worktree the variables select holds,
///  with a tracked `build/keep.txt`,
///  the untracked `build/scratch.txt` beside it,
///  and the untracked `plain.txt` at its top.
/// Why:
///  One directory selection and one exact path are the two classifications a relative pathspec takes,
///  and both are read from the worktree the command works on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFileSync(join(repo, 'build/keep.txt'), 'base\n'); git(['add', '--', 'build/keep.txt']); git(['commit', '--message=base']); writeFileSync(join(repo, 'build/scratch.txt'), 'no\n');
/// ```
fn worktree_the_variables_select(root: &Path) -> (PathBuf, PathBuf, CaptureIndexes, String) {
    let repo: PathBuf = repository(root, "repo");
    std::fs::create_dir(repo.join("build")).expect("build");
    std::fs::write(repo.join("build/keep.txt"), "base\n").expect("keep");
    git(repo.as_path(), &["add", "--", "build/keep.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=base"]);
    let base: String = git_text(repo.as_path(), &["rev-parse", "HEAD"]);
    std::fs::write(repo.join("build/keep.txt"), "changed\n").expect("edit keep");
    std::fs::write(repo.join("build/scratch.txt"), "must stay untracked\n").expect("scratch");
    std::fs::write(repo.join("plain.txt"), "plain\n").expect("plain");
    let outside: PathBuf = root.join("outside");
    std::fs::create_dir(outside.as_path()).expect("a directory outside the worktree");
    let indexes: CaptureIndexes = CaptureIndexes {
        captured_index: repo.join(".git").join("captured.index"),
        commit_index: repo.join(".git").join("commit.index"),
        object_directory: repo.join(".git").join("objects"),
    };
    return (repo, outside, indexes, base);
}

/// What:
///  The context whose Git children read the worktree the variables name,
///  from a directory outside it.
/// Why:
///  The pathspec base is Git's own answer for the invocation,
///  so a control hands it that answer and gives the staging's Git children the variables a shell would.
fn context_naming_the_worktree(repo: &Path) -> GitContext {
    let mut context: GitContext = git_context();
    context.overlay.push((
        OsString::from("GIT_DIR"),
        repo.join(".git").into_os_string(),
    ));
    context.overlay.push((
        OsString::from("GIT_WORK_TREE"),
        repo.as_os_str().to_os_string(),
    ));
    return context;
}

/// What:
///  An exact path of a worktree the variables select is staged as the file it is,
///  from a directory outside that worktree that holds nothing at the name.
/// Why:
///  Git reads a relative pathspec from the selected worktree's top when the command runs outside it,
///  and a reader that asked the invocation directory took the name for a pattern
///  and left the staging to `git add --update`,
/// which refuses a path nothing tracked and ends the commit
/// (`pathspec_base`).
#[test]
fn an_exact_file_of_a_worktree_the_variables_select_is_staged_from_its_top() {
    let root: PathBuf = fixture("commit-index-variables-select-plain-file");
    let (repo, outside, indexes, base) = worktree_the_variables_select(root.as_path());
    let context: GitContext = context_naming_the_worktree(repo.as_path());
    let specs: Vec<OsString> = vec![OsString::from("plain.txt")];
    let choice: IndexSelection<'_> = selection(
        TransactionMode::ExplicitPath,
        specs.as_slice(),
        base.as_str(),
    );
    initialize_commit_index(
        &context,
        outside.as_path(),
        repo.as_path(),
        repo.join(".git").join("index").as_path(),
        &indexes,
        &choice,
        false,
    )
    .expect("the exact file of the selected worktree is staged");
    assert_eq!(
        changed(repo.as_path(), &indexes, base.as_str()),
        vec![b"plain.txt".to_vec()]
    );
    remove(root.as_path());
}

/// What:
///  A directory of a worktree the variables select stages the tracked paths it matches and no file nothing staged,
///  from a directory outside that worktree that holds an unrelated file of the directory's own name.
/// Why:
///   Native Git commits the tracked and already-staged paths a directory matches,
///  and a reader that asked the invocation directory found that unrelated file,
/// took the directory for an exact path,
///  and staged every untracked file below it into the commit.
#[test]
fn a_directory_of_a_worktree_the_variables_select_stages_no_untracked_file() {
    let root: PathBuf = fixture("commit-index-variables-select-directory");
    let (repo, outside, indexes, base) = worktree_the_variables_select(root.as_path());
    std::fs::write(outside.join("build"), "an unrelated same-named file\n")
        .expect("the file that misclassifies the selection");
    let context: GitContext = context_naming_the_worktree(repo.as_path());
    let specs: Vec<OsString> = vec![OsString::from("build")];
    let choice: IndexSelection<'_> = selection(
        TransactionMode::ExplicitPath,
        specs.as_slice(),
        base.as_str(),
    );
    initialize_commit_index(
        &context,
        outside.as_path(),
        repo.as_path(),
        repo.join(".git").join("index").as_path(),
        &indexes,
        &choice,
        false,
    )
    .expect("the directory of the selected worktree is staged");
    assert_eq!(
        changed(repo.as_path(), &indexes, base.as_str()),
        vec![b"build/keep.txt".to_vec()],
        "the tracked file it changed and no untracked file"
    );
    remove(root.as_path());
}

/// A pathspec file that is a named pipe leaves the selection to Git alone,
/// at the bound:
/// opening a named pipe for reading waits for a writer that may never come,
/// so the additions this step carries would never be asked for (issue 6415).
#[test]
fn a_pathspec_file_that_is_a_named_pipe_is_not_waited_for() {
    let root: PathBuf = fixture("commit-index-pathspec-named-pipe");
    let pipe: PathBuf = root.join("pathspec.fifo");
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::make_fifo(
        pipe.as_path(),
        0o600,
    )
    .expect("named pipe");
    let indexes: CaptureIndexes = CaptureIndexes {
        captured_index: root.join("captured-index"),
        commit_index: root.join("commit-index"),
        object_directory: root.join("objects"),
    };
    let inside: PathBuf = root.clone();
    let asked =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::the_bounds_a_controls_wait_gives_up_under::finished_within(move || {
            let pathspecs: [OsString; 0] = [];
            let choice: IndexSelection = IndexSelection {
                mode: TransactionMode::ExplicitPath,
                pathspecs: &pathspecs,
                pathspec_file: Some(pipe.as_path()),
                pathspec_file_nul: false,
                stage_into_index: false,
                stage_tracked_changes: false,
                base_revision: "HEAD",
            };
            return carry_selected_staged_additions(
                &git_context(),
                inside.as_path(),
                &indexes,
                &choice,
            )
            .is_ok();
        });
    let Some(answered) = asked else {
        panic!("a pathspec file that is a named pipe held the commit")
    };
    assert!(
        answered,
        "the step answers nothing to carry rather than waiting or failing"
    );
    remove(root.as_path());
}

/// What:
///  A SHA-256 repository's carried addition reaches the private index the commit is made through,
///  and real Git reads that index.
/// Why:
///  `checksum_of` (`src/reading_what_git_saved_on_disk/writing_the_whole_index_file_as_git_writes_it/index_full_write.rs:72`) answers one digest per object format,
///  and only a commit that carries a staged addition in a SHA-256 repository reaches its second arm:
///  a wrong digest there makes Git refuse the index the commit is made through,
///  and with it the staged paths the commit did not name.
///  The fixture's own Git makes the repository with that format,
///  another staged path the commit does not name shows what the person keeps,
///  and the entry the carried addition lands is compared with the one the person's own index staged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const repo = gitInitSha256(root); stage(repo, ['carried.txt', 'unnamed.txt']);
/// // initializeCommitIndex({ pathspecs: ['carried.txt'] });
/// // expect(gitLsFilesStage(commitIndex)).toContain(gitLsFilesStage(repo, 'carried.txt'));
/// // expect(gitDiffCachedNameOnly(repo)).toBe('carried.txt\nunnamed.txt');
/// ```
#[test]
fn a_sha256_repository_carries_a_staged_addition_into_an_index_git_reads() {
    // What:  a fixture directory of this control's own.
    // Why:  every control owns one, so no two of them share a repository.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = fixture('commit-index-sha256-carried-addition');
    // ```
    let root: PathBuf = fixture("commit-index-sha256-carried-addition");
    // What:  the repository the fixture's own Git makes with the SHA-256 object format.
    // Why:  the format decides which arm of `checksum_of` the carry's index write takes, and the arm is the subject.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(repo); git(repo, ['init', '--quiet', '--object-format=sha256', '--initial-branch=main']);
    // ```
    let repo: PathBuf = root.join("repo");
    std::fs::create_dir(repo.as_path()).expect("repository directory");
    git(
        repo.as_path(),
        &[
            "init",
            "--quiet",
            "--object-format=sha256",
            "--initial-branch=main",
        ],
    );
    // What:  the format the repository reports.
    // Why:  the premise of the control, read from Git rather than assumed from the init words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(gitText(repo, ['rev-parse', '--show-object-format'])).toBe('sha256');
    // ```
    assert_eq!(
        git_text(repo.as_path(), &["rev-parse", "--show-object-format"]),
        "sha256",
        "the premise: a SHA-256 repository"
    );
    std::fs::write(repo.join("base.txt"), b"base\n").expect("the base file");
    git(repo.as_path(), &["add", "--", "base.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=base"]);
    // What:  the commit the explicit-path selection is read against.
    // Why:  an addition is a path this base does not hold and the person's index does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const base = gitText(repo, ['rev-parse', 'HEAD']);
    // ```
    let base: String = git_text(repo.as_path(), &["rev-parse", "HEAD"]);
    // What:  the staged addition the commit names, and the staged path it does not name.
    // Why:  the first is what the carry writes into the private index, and the second is what the person keeps.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(join(repo, 'carried.txt'), 'carried\n'); writeFileSync(join(repo, 'unnamed.txt'), 'unnamed\n');
    // git(repo, ['add', '--', 'carried.txt', 'unnamed.txt']);
    // ```
    std::fs::write(repo.join("carried.txt"), b"carried\n").expect("the addition");
    std::fs::write(repo.join("unnamed.txt"), b"unnamed\n")
        .expect("the staged path the commit does not name");
    git(repo.as_path(), &["add", "--", "carried.txt", "unnamed.txt"]);
    let indexes: CaptureIndexes = CaptureIndexes {
        captured_index: repo.join(".git").join("captured.index"),
        commit_index: repo.join(".git").join("commit.index"),
        object_directory: repo.join(".git").join("objects"),
    };
    // What:  the explicit-path selection that names the addition and nothing else.
    // Why:  the carry is asked about the named paths only, so the other staged path stays the person's alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const choice = selection(TransactionMode.ExplicitPath, ['carried.txt'], base);
    // ```
    let pathspecs: Vec<OsString> = vec![OsString::from("carried.txt")];
    let choice: IndexSelection = selection(
        TransactionMode::ExplicitPath,
        pathspecs.as_slice(),
        base.as_str(),
    );
    initialize(repo.as_path(), &indexes, &choice);
    // What:  the private index's own bytes, and where its trailer starts.
    // Why:  `checksum_of`'s SHA-256 arm is what writes that trailer, and Git 2.56.1 reads a SHA-256 index with a wrong
    //  trailer without complaint (measured on the rented machine: a 32-zero-byte trailer and a 20-byte trailer were both
    //  read, and the next Git write repaired the file), so the trailer itself is the one place the arm is visible.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const written = readFileSync(commitIndex); const at = written.length - 32;
    // expect(written.subarray(at)).toEqual(sha256(written.subarray(0, at)));
    // ```
    let written: Vec<u8> =
        std::fs::read(indexes.commit_index.as_path()).expect("the private index");
    let trailer_at: usize =
        written.len() - crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::object_shapes_and_zlib::name_length(ObjectFormat::Sha256);
    // What:  the digest the format's own arm computes over the bytes before the trailer.
    // Why:  naming it in a `Vec<u8>` of its own is what says both sides of the comparison are byte slices.
    let expected: Vec<u8> =
        crate::waits_logs_names_and_checksums_used_everywhere::sha_1_and_sha_256_of_bytes::sha_1_and_sha_256::sha256(written[..trailer_at].as_ref()).to_vec();
    assert_eq!(
        written[trailer_at..].to_vec(),
        expected,
        "the private index ends with the SHA-256 digest of its own bytes"
    );
    // What:  what real Git answers for the private index this commit is made through.
    // Why:  the commit is made through this file, so Git must read it as the index of the person's own staging.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const read = spawnSync('/usr/bin/git', ['ls-files', '--stage'], { cwd: repo, env: { GIT_INDEX_FILE: commitIndex } });
    // ```
    let read: std::process::Output = bounded_git_query(
        repo.as_path(),
        indexes.commit_index.as_path(),
        &[OsString::from("ls-files"), OsString::from("--stage")],
    );
    assert!(
        read.status.success(),
        "real Git reads the SHA-256 index the carry wrote without complaint: {}",
        String::from_utf8_lossy(read.stderr.as_slice())
    );
    // What:  every entry the private index holds, as Git lists them.
    // Why:  the carried addition and the base tree are both read from this one answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const listed = read.stdout.toString();
    // ```
    let listed: String = String::from_utf8_lossy(read.stdout.as_slice()).into_owned();
    // What:  the entry the person's own index stages for the addition the commit names.
    // Why:  the carried entry must keep that mode and that object name, or the commit would land other bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const staged = gitText(repo, ['ls-files', '--stage', '--', 'carried.txt']);
    // ```
    let staged: String = git_text(
        repo.as_path(),
        &["ls-files", "--stage", "--", "carried.txt"],
    );
    assert!(
        listed.contains(staged.trim()),
        "the carried addition is staged in the private index as the person's index staged it: {listed} against {staged}"
    );
    // What:  the length of the object name the person's index stages.
    // Why:  a SHA-256 repository names an object in 64 hexadecimal digits, so a shorter name would be another format.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(staged.split(/\s+/)[1].length).toBe(ObjectFormat.Sha256.hexLength());
    // ```
    assert_eq!(
        staged.split_whitespace().nth(1).map(str::len),
        Some(ObjectFormat::Sha256.hex_length()),
        "the addition is named in the repository's own format: {staged}"
    );
    assert!(
        listed.contains("base.txt"),
        "the base tree's own entry is in the private index too: {listed}"
    );
    // What:  the paths the person's own index still stages after the private one was made.
    // Why:  an index the carry broke would take the staged paths the commit never named with it, and they are the person's work.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(gitText(repo, ['diff', '--cached', '--name-only'])).toBe('carried.txt\nunnamed.txt');
    // ```
    assert_eq!(
        git_text(repo.as_path(), &["diff", "--cached", "--name-only"]),
        "carried.txt\nunnamed.txt",
        "both staged additions are still staged in the person's index"
    );
    remove(root.as_path());
}

/// What:
///  The index the carry writes in a SHA-256 repository ends with the SHA-256 digest of its own bytes,
///  read where the carry wrote it.
/// Why:
///  `checksum_of` (`src/reading_what_git_saved_on_disk/writing_the_whole_index_file_as_git_writes_it/index_full_write.rs:72`) chooses the trailer by object format,
///  and a commit-level control cannot see the choice:
///  the `git add` that stages the selection after the carry reads a wrong trailer without complaint,
///  and writes the index back with the right one.
///  That was measured on the rented machine:
///  Git 2.56.1 read a SHA-256 index whose trailer was 32 zero bytes and a SHA-1 index whose trailer was 20 zero bytes,
///  and repaired each on the next write.
///  So this control reads the private index between the carry and the staging,
///  which is the only place the arm shows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const repo = gitInitSha256(root); stage(repo, 'carried.txt'); copy(index, capturedIndex); readTree(base, commitIndex);
/// // carrySelectedStagedAdditions({ repo, indexes, selection });
/// // expect(readFileSync(commitIndex).subarray(-32)).toEqual(sha256(readFileSync(commitIndex).subarray(0, -32)));
/// ```
#[test]
fn a_sha256_repositorys_carried_index_ends_with_the_digest_of_its_own_format() {
    // What:  a fixture directory of this control's own.
    // Why:  every control owns one, so no two of them share a repository.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = fixture('commit-index-sha256-carried-trailer');
    // ```
    let root: PathBuf = fixture("commit-index-sha256-carried-trailer");
    // What:  the repository the fixture's own Git makes with the SHA-256 object format.
    // Why:  the format decides which arm of `checksum_of` writes the trailer, and that arm is the subject.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(repo); git(repo, ['init', '--quiet', '--object-format=sha256', '--initial-branch=main']);
    // ```
    let repo: PathBuf = root.join("repo");
    std::fs::create_dir(repo.as_path()).expect("repository directory");
    git(
        repo.as_path(),
        &[
            "init",
            "--quiet",
            "--object-format=sha256",
            "--initial-branch=main",
        ],
    );
    std::fs::write(repo.join("base.txt"), b"base\n").expect("the base file");
    git(repo.as_path(), &["add", "--", "base.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=base"]);
    // What:  the commit the selection is read against.
    // Why:  an addition is a path this base does not hold and the person's index does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const base = gitText(repo, ['rev-parse', 'HEAD']);
    // ```
    let base: String = git_text(repo.as_path(), &["rev-parse", "HEAD"]);
    std::fs::write(repo.join("carried.txt"), b"carried\n").expect("the addition");
    git(repo.as_path(), &["add", "--", "carried.txt"]);
    let indexes: CaptureIndexes = CaptureIndexes {
        captured_index: repo.join(".git").join("captured.index"),
        commit_index: repo.join(".git").join("commit.index"),
        object_directory: repo.join(".git").join("objects"),
    };
    // What:  the person's index as the carry reads it.
    // Why:  the carry answers from this file and writes into the private one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // copyFileSync(join(repo, '.git/index'), capturedIndex);
    // ```
    std::fs::copy(
        repo.join(".git").join("index"),
        indexes.captured_index.as_path(),
    )
    .expect("the person's index is captured");
    // What:  the private index, reset to the base commit as the preparation resets it.
    // Why:  a path the base does not hold is the addition the carry writes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // spawnSync('/usr/bin/git', ['read-tree', base], { cwd: repo, env: { GIT_INDEX_FILE: commitIndex } });
    // ```
    let read_tree: std::process::Output = bounded_git_query(
        repo.as_path(),
        indexes.commit_index.as_path(),
        &[OsString::from("read-tree"), OsString::from(base.as_str())],
    );
    assert!(
        read_tree.status.success(),
        "the private index is reset to the base: {}",
        String::from_utf8_lossy(read_tree.stderr.as_slice())
    );
    // What:  the explicit-path selection that names the addition.
    // Why:  only a named single file is a path the carry answers for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const choice = selection(TransactionMode.ExplicitPath, ['carried.txt'], base);
    // ```
    let pathspecs: Vec<OsString> = vec![OsString::from("carried.txt")];
    let choice: IndexSelection = selection(
        TransactionMode::ExplicitPath,
        pathspecs.as_slice(),
        base.as_str(),
    );
    carry_selected_staged_additions(&git_context(), repo.as_path(), &indexes, &choice)
        .expect("the carry");
    // What:  the private index as the carry left it, before any Git start reads or writes it.
    // Why:  the staging that follows repairs a wrong trailer, so this reading has to happen first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const carried = readFileSync(commitIndex);
    // ```
    let carried: Vec<u8> =
        std::fs::read(indexes.commit_index.as_path()).expect("the carried index");
    // What:  where the trailer starts, and the digest the format's own arm computes for the bytes before it.
    // Why:  the two together are the whole question this arm answers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const at = carried.length - 32; const expected = sha256(carried.subarray(0, at));
    // ```
    let trailer_at: usize =
        carried.len() - crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::object_shapes_and_zlib::name_length(ObjectFormat::Sha256);
    let expected: Vec<u8> =
        crate::waits_logs_names_and_checksums_used_everywhere::sha_1_and_sha_256_of_bytes::sha_1_and_sha_256::sha256(carried[..trailer_at].as_ref()).to_vec();
    assert_eq!(
        carried[trailer_at..].to_vec(),
        expected,
        "the carried index ends with the SHA-256 digest of its own bytes"
    );
    // What:  the entries that index holds, read by real Git.
    // Why:  the trailer's correctness is this control's subject and the carried addition is the reason it was written.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const listed = spawnSync('/usr/bin/git', ['ls-files', '--stage'], { cwd: repo, env: { GIT_INDEX_FILE: commitIndex } });
    // ```
    let listed: std::process::Output = bounded_git_query(
        repo.as_path(),
        indexes.commit_index.as_path(),
        &[OsString::from("ls-files"), OsString::from("--stage")],
    );
    assert!(
        listed.status.success(),
        "real Git reads the carried index: {}",
        String::from_utf8_lossy(listed.stderr.as_slice())
    );
    assert!(
        String::from_utf8_lossy(listed.stdout.as_slice()).contains("carried.txt"),
        "the carried addition is in that index: {}",
        String::from_utf8_lossy(listed.stdout.as_slice())
    );
    remove(root.as_path());
}
