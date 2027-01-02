//! What:
//!  The notes of how each build of a private commit index was made:
//! their order,
//! what the timing record writes,
//! and that the word every build reports is true of the index it built.
//! Why:
//!   A record that says "kept" of a build that left every entry without stat data would send the next slow commit
//!  after the wrong cause,
//! so each way of building the index is run here and the built index is asked for its stat data.
//!  The list of builds is one for the whole process,
//!  which every build notes into and every timing record takes,
//!  so each control that counts the builds of its own command runs its body in a child of its own
//!  (`monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support`),
//!  as issue 6509 found.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // noteIndexBuild('first', true); expect(drainIndexBuilds()).toEqual([{ kind: 'first', statDataKept: true }]);
//! ```

use super::*;
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_index::initialize_commit_index;
use crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::commit_index_listings::write_private_tree;
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_index_retry::initialize_retry_index;
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_index_selection::IndexSelection;
/// The build ledger as the timing record states it,
/// which the control that reads one line of it asks.
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_timing_record_line::index_builds_json;
use crate::reading_what_a_commit_would_save::building_the_private_index_keeping_the_timing_figures_and_making_the_message::private_index_request::CaptureIndexes;
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::query_bounds::FIXTURE_GIT_BOUND;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::{
    REAL_GIT,
    git_text,
};
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context;
use crate::reading_what_git_saved_on_disk::what_preparing_and_landing_a_commit_agree_on_and_when_it_was_captured::transaction_journal::TransactionMode;
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};
use std::process::Command;
/// `Duration` is a length of time (siblings:
/// `Instant`,
/// a point on the clock;
/// `SystemTime`,
/// a point a file records).
use std::time::Duration;

/// The line `git ls-files --debug` prints for the modification time of an entry that was never refreshed.
const UNSET_MODIFICATION_TIME: &str = "mtime: 0:0";

/// The bound every query of real Git in this file's controls runs under.
/// Why `FIXTURE_GIT_BOUND`:
///  it is this crate's own bound for one real-Git query of a control,
///  sixty seconds sized from the longest `fsync` stall a trivial command showed on this host (4.74 s,
///  `doc/troubleshooting/native-binary-tests-hit-the-shared-bound-under-host-load.md`),
///  so this file names the crate's own constant rather than a number of its own.
const REAL_GIT_BOUND: Duration = FIXTURE_GIT_BOUND;

/// Builds are kept in the order they were noted,
/// and taking them empties the list,
/// so one record describes one command.
#[test]
fn each_build_is_noted_in_the_order_built_and_taken_once() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "each_build_is_noted_in_the_order_built_and_taken_once",
        || {
            assert_eq!(
                drain_index_builds(),
                Vec::new(),
                "a control starts with no build"
            );
            note_index_build(IndexBuildKind::First, true);
            note_index_build(IndexBuildKind::Retry, false);
            note_index_build(IndexBuildKind::Retry, true);
            let taken: Vec<IndexBuild> = drain_index_builds();
            assert_eq!(
                taken,
                vec![
                    IndexBuild {
                        kind: IndexBuildKind::First,
                        stat_data_kept: true
                    },
                    IndexBuild {
                        kind: IndexBuildKind::Retry,
                        stat_data_kept: false
                    },
                    IndexBuild {
                        kind: IndexBuildKind::Retry,
                        stat_data_kept: true
                    },
                ]
            );
            assert_eq!(
                drain_index_builds(),
                Vec::new(),
                "the record takes the builds of its own command"
            );
        },
    );
}

/// A build states its kind as the word the record carries,
/// and an empty list is the empty array,
/// so a reader never has to tell a missing field from a commit that built no index.
#[test]
fn the_record_states_the_kind_and_an_empty_list_for_no_build() {
    assert_eq!(IndexBuildKind::First.word(), "first");
    assert_eq!(IndexBuildKind::Retry.word(), "retry");
    assert_eq!(index_builds_json(&[]), "[]");
    let builds: Vec<IndexBuild> = vec![
        IndexBuild {
            kind: IndexBuildKind::Retry,
            stat_data_kept: false,
        },
        IndexBuild {
            kind: IndexBuildKind::First,
            stat_data_kept: true,
        },
    ];
    assert_eq!(
        index_builds_json(builds.as_slice()),
        "[{\"kind\":\"retry\",\"statDataKept\":false},{\"kind\":\"first\",\"statDataKept\":true}]"
    );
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

/// What `git ls-files --debug` prints for `path` in the private index.
fn debug_listing(
    repo: &Path,
    index: &Path,
    path: &str,
) -> String {
    // What: the fixture Git that prints the private index's entry for `path`, built before it is run.
    // Why:  `output_of_within_bound` takes the built command and starts the child itself, so a Git that never
    //       answers is ended at `REAL_GIT_BOUND` rather than holding the run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = commandOf(REAL_GIT).cwd(repo).env('GIT_INDEX_FILE', index).env('GIT_CONFIG_NOSYSTEM', '1').env('GIT_CONFIG_GLOBAL', FIXTURE_GLOBAL_CONFIG).args(['ls-files', '--debug', '--', path]);
    // ```
    let mut command: Command = Command::new(REAL_GIT);
    command
        .current_dir(repo)
        .env("GIT_INDEX_FILE", index)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::FIXTURE_GLOBAL_CONFIG)
        .args(["ls-files", "--debug", "--", path]);
    // What: the output of that one query, or a failure when the ceiling ended it.
    // Why:  `&mut command` lends the built command to the helper, which starts the child and reaps it; the command
    //       is not moved, and a Git that never answers fails this control at the bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = outputOfWithinBound(command, REAL_GIT_BOUND).expect('ls-files');
    // ```
    let output = output_of_within_bound(&mut command, REAL_GIT_BOUND).expect("ls-files");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    return String::from_utf8(output.stdout).expect("UTF-8");
}

/// The selection an explicit-path commit of `paths` makes,
/// borrowing `paths` and `base` for as long as it lives.
fn explicit_path<'selection>(
    paths: &'selection [OsString],
    base: &'selection str,
) -> IndexSelection<'selection> {
    return IndexSelection {
        mode: TransactionMode::ExplicitPath,
        pathspecs: paths,
        pathspec_file: None,
        pathspec_file_nul: false,
        stage_into_index: false,
        stage_tracked_changes: false,
        base_revision: base,
    };
}

/// A build that starts from a copy of the real index is noted as keeping its stat data,
/// and the built index does hold the cached entry.
#[test]
fn a_build_from_the_real_index_is_noted_as_keeping_the_stat_data() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_build_from_the_real_index_is_noted_as_keeping_the_stat_data",
        || {
            let root: PathBuf = fixture("index-builds-kept");
            let (repo, indexes, base) = committed_repository(root.as_path());
            std::fs::write(repo.join("b.txt"), "changed\n").expect("change b");
            let named: [OsString; 1] = [OsString::from("b.txt")];
            let selection: IndexSelection<'_> = explicit_path(&named, base.as_str());
            initialize_commit_index(
                &git_context(),
                repo.as_path(),
                repo.as_path(),
                repo.join(".git").join("index").as_path(),
                &indexes,
                &selection,
                false,
            )
            .expect("initialize");
            assert_eq!(
                drain_index_builds(),
                vec![IndexBuild {
                    kind: IndexBuildKind::First,
                    stat_data_kept: true
                }]
            );
            let listing: String =
                debug_listing(repo.as_path(), indexes.commit_index.as_path(), "a.txt");
            assert!(
                !listing.contains(UNSET_MODIFICATION_TIME),
                "the build kept the stat data it reported: {listing}"
            );
            remove(root.as_path());
        },
    );
}

/// A build from the tree alone is noted as not keeping the stat data,
/// and the refresh that follows it is what records every entry's:
/// the word the record carries says where the time of the refresh went,
/// which is the whole worktree rather than the entries that moved.
#[test]
fn a_build_from_the_tree_alone_is_noted_as_not_keeping_the_stat_data() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_build_from_the_tree_alone_is_noted_as_not_keeping_the_stat_data",
        || {
            let root: PathBuf = fixture("index-builds-tree-alone");
            let (repo, indexes, base) = committed_repository(root.as_path());
            // A mark the copy cannot carry makes the retry build the index from the tree alone (`seed_of_index_bytes`).
            git(
                repo.as_path(),
                &["update-index", "--assume-unchanged", "--", "a.txt"],
            );
            let tree: String = git_text(
                repo.as_path(),
                &["rev-parse", format!("{base}^{{tree}}").as_str()],
            );
            initialize_retry_index(
                &git_context(),
                repo.as_path(),
                repo.join(".git").join("index").as_path(),
                &indexes,
                tree.as_str(),
            )
            .expect("retry index");
            assert_eq!(
                drain_index_builds(),
                vec![IndexBuild {
                    kind: IndexBuildKind::Retry,
                    stat_data_kept: false
                }]
            );
            let listing: String =
                debug_listing(repo.as_path(), indexes.commit_index.as_path(), "a.txt");
            assert!(
                !listing.contains(UNSET_MODIFICATION_TIME),
                "the refresh after the build records the stat data: {listing}"
            );
            remove(root.as_path());
        },
    );
}

/// The same retry with an index it can copy is noted as keeping the stat data,
/// so the two ways of building a retry index are told apart in the record.
#[test]
fn a_retry_from_a_copy_of_the_real_index_is_noted_as_keeping_the_stat_data() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_retry_from_a_copy_of_the_real_index_is_noted_as_keeping_the_stat_data",
        || {
            let root: PathBuf = fixture("index-builds-retry-kept");
            let (repo, indexes, base) = committed_repository(root.as_path());
            let tree: String = git_text(
                repo.as_path(),
                &["rev-parse", format!("{base}^{{tree}}").as_str()],
            );
            initialize_retry_index(
                &git_context(),
                repo.as_path(),
                repo.join(".git").join("index").as_path(),
                &indexes,
                tree.as_str(),
            )
            .expect("retry index");
            assert_eq!(
                drain_index_builds(),
                vec![IndexBuild {
                    kind: IndexBuildKind::Retry,
                    stat_data_kept: true
                }]
            );
            let listing: String =
                debug_listing(repo.as_path(), indexes.commit_index.as_path(), "a.txt");
            assert!(
                !listing.contains(UNSET_MODIFICATION_TIME),
                "a copy of the real index keeps its stat data: {listing}"
            );
            remove(root.as_path());
        },
    );
}

/// Run real Git against `index`,
/// as a scratch-commit hook does,
/// requiring success.
fn git_on_private(
    repo: &Path,
    index: &Path,
    arguments: &[&str],
) {
    // What: the fixture Git run with the private index, built before it is run.
    // Why:  the command is handed to `output_of_within_bound`, which ends a Git that never answers at
    //       `REAL_GIT_BOUND`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = commandOf(REAL_GIT).cwd(repo).envClear().env('PATH', '/usr/bin:/bin').env('GIT_INDEX_FILE', index).args(arguments);
    // ```
    let mut command: Command = Command::new(REAL_GIT);
    command
        .current_dir(repo)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::FIXTURE_GLOBAL_CONFIG)
        .env("GIT_INDEX_FILE", index)
        .args(arguments);
    // What: the output of that one query, or a failure when the ceiling ended it.
    // Why:  `&mut command` lends the built command to the helper, so no child is left for this control to hold.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = outputOfWithinBound(command, REAL_GIT_BOUND).expect('real Git on the private index');
    // ```
    let output: std::process::Output = output_of_within_bound(&mut command, REAL_GIT_BOUND)
        .expect("real Git on the private index");
    assert!(
        output.status.success(),
        "git {arguments:?} failed: {}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
}

/// A rebuild holds exactly the requested tree,
/// so a tracked file nobody named stays in it:
/// an intent-to-add entry whose mode and object name equal the tree's is restaged as the tree's own entry,
///  and a scratch-commit hook that restages a selected file cannot turn the other path into a deletion.
/// Why this matters:
///  the hook invalidates the cached tree,
/// and a mark left in the index would leave that path out of the tree the commit writes.
#[test]
fn a_retry_keeps_a_tracked_file_whose_mark_equals_the_tree_when_a_hook_restages_another_path() {
    let root: PathBuf = fixture("index-builds-intent-retry-hook");
    let (repo, indexes, _base) = committed_repository(root.as_path());
    std::fs::write(repo.join("empty"), "").expect("empty file");
    git(repo.as_path(), &["add", "empty"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=empty"]);
    let base: String = git_text(repo.as_path(), &["rev-parse", "HEAD"]);
    git(repo.as_path(), &["rm", "--cached", "--quiet", "empty"]);
    git(repo.as_path(), &["add", "--intent-to-add", "empty"]);
    let tree: String = git_text(
        repo.as_path(),
        &["rev-parse", format!("{base}^{{tree}}").as_str()],
    );
    initialize_retry_index(
        &git_context(),
        repo.as_path(),
        repo.join(".git").join("index").as_path(),
        &indexes,
        tree.as_str(),
    )
    .expect("retry index");
    // What a scratch-commit hook does: restage a selected file the commit names, without changing its content.
    git_on_private(
        repo.as_path(),
        indexes.commit_index.as_path(),
        &["update-index", "--force-remove", "--", "a.txt"],
    );
    git_on_private(
        repo.as_path(),
        indexes.commit_index.as_path(),
        &["update-index", "--add", "--", "a.txt"],
    );
    let written: String = write_private_tree(
        &git_context(),
        repo.as_path(),
        indexes.commit_index.as_path(),
        indexes.object_directory.as_path(),
    )
    .expect("tree");
    assert_eq!(
        git_text(repo.as_path(), &["ls-tree", "-r", written.as_str()]),
        git_text(repo.as_path(), &["ls-tree", "-r", tree.as_str()]),
        "the rebuilt index writes the requested tree, marks or no marks"
    );
    remove(root.as_path());
}

/// A first build writes the base's own entry over an intent-to-add mark whose mode and object name equal it,
/// so a tracked file nobody named stays in the tree that index writes.
/// Why this matters:
///  staging the selected path invalidates the cached tree,
///  and a commit native Git builds from the index,
///  which a detached HEAD or a signing configuration asks for,
///  then writes a tree that leaves that file out:
///  a deletion the person did not make.
#[test]
fn a_first_build_keeps_a_tracked_file_whose_mark_equals_the_base() {
    let root: PathBuf = fixture("index-builds-intent-first");
    let (repo, indexes, _base) = committed_repository(root.as_path());
    std::fs::write(repo.join("empty"), "").expect("empty file");
    git(repo.as_path(), &["add", "empty"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=empty"]);
    let base: String = git_text(repo.as_path(), &["rev-parse", "HEAD"]);
    let base_tree: String = git_text(repo.as_path(), &["rev-parse", "HEAD^{tree}"]);
    git(repo.as_path(), &["rm", "--cached", "--quiet", "empty"]);
    git(repo.as_path(), &["add", "--intent-to-add", "empty"]);
    std::fs::write(repo.join("a.txt"), "a changed\n").expect("change a");
    let named: [OsString; 1] = [OsString::from("a.txt")];
    let selection: IndexSelection<'_> = explicit_path(&named, base.as_str());
    initialize_commit_index(
        &git_context(),
        repo.as_path(),
        repo.as_path(),
        repo.join(".git").join("index").as_path(),
        &indexes,
        &selection,
        false,
    )
    .expect("initialize");
    let written: String = write_private_tree(
        &git_context(),
        repo.as_path(),
        indexes.commit_index.as_path(),
        indexes.object_directory.as_path(),
    )
    .expect("tree");
    assert_eq!(
        git_text(
            repo.as_path(),
            &["ls-tree", "-r", written.as_str(), "--", "b.txt", "empty"]
        ),
        git_text(
            repo.as_path(),
            &["ls-tree", "-r", base_tree.as_str(), "--", "b.txt", "empty"]
        ),
        "the first build writes the base's own entry at every path the selection did not name"
    );
    assert_eq!(
        git_text(
            repo.as_path(),
            &["show", format!("{written}:a.txt").as_str()]
        ),
        "a changed",
        "the named path carries the worktree content"
    );
    remove(root.as_path());
}

/// The selection an index commit makes:
/// the whole index,
/// nothing named.
fn whole_index(base: &str) -> IndexSelection<'_> {
    return IndexSelection {
        mode: TransactionMode::Index,
        pathspecs: &[],
        pathspec_file: None,
        pathspec_file_nul: false,
        stage_into_index: true,
        stage_tracked_changes: false,
        base_revision: base,
    };
}

/// An index commit copies the real index into its own,
/// so it is noted as keeping the stat data the real index holds.
#[test]
fn an_index_commit_is_noted_as_keeping_the_stat_data_of_the_index_it_copied() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "an_index_commit_is_noted_as_keeping_the_stat_data_of_the_index_it_copied",
        || {
            let root: PathBuf = fixture("index-builds-index-mode");
            let (repo, indexes, base) = committed_repository(root.as_path());
            std::fs::write(repo.join("b.txt"), "changed\n").expect("change b");
            initialize_commit_index(
                &git_context(),
                repo.as_path(),
                repo.as_path(),
                repo.join(".git").join("index").as_path(),
                &indexes,
                &whole_index(base.as_str()),
                false,
            )
            .expect("initialize");
            assert_eq!(
                drain_index_builds(),
                vec![IndexBuild {
                    kind: IndexBuildKind::First,
                    stat_data_kept: true
                }]
            );
            let listing: String =
                debug_listing(repo.as_path(), indexes.commit_index.as_path(), "a.txt");
            assert!(
                !listing.contains(UNSET_MODIFICATION_TIME),
                "the copy holds the real index's stat data: {listing}"
            );
            remove(root.as_path());
        },
    );
}

/// A repository nothing was ever staged in has no index to copy,
/// and the index commit's own index is empty:
/// the record states that no stat data was there to keep,
/// so a reader is never told a build kept what never existed.
#[test]
fn an_index_commit_in_a_repository_with_no_index_is_noted_as_keeping_none() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "an_index_commit_in_a_repository_with_no_index_is_noted_as_keeping_none",
        || {
            let root: PathBuf = fixture("index-builds-no-index");
            let repo: PathBuf = root.join("repo");
            std::fs::create_dir(repo.as_path()).expect("repository directory");
            git(
                repo.as_path(),
                &["init", "--quiet", "--initial-branch=main"],
            );
            let indexes: CaptureIndexes = CaptureIndexes {
                captured_index: repo.join(".git").join("captured.index"),
                commit_index: repo.join(".git").join("commit.index"),
                object_directory: repo.join(".git").join("objects"),
            };
            assert!(
                !repo.join(".git").join("index").exists(),
                "a repository nothing was staged in holds no index"
            );
            initialize_commit_index(
                &git_context(),
                repo.as_path(),
                repo.as_path(),
                repo.join(".git").join("index").as_path(),
                &indexes,
                &whole_index("HEAD"),
                false,
            )
            .expect("initialize");
            assert_eq!(
                drain_index_builds(),
                vec![IndexBuild {
                    kind: IndexBuildKind::First,
                    stat_data_kept: false
                }]
            );
            remove(root.as_path());
        },
    );
}

/// An index whose only marks are intent-to-add entries seeds a copy too,
/// so the record says the stat data was kept,
/// and the reset drops the mark whose path the base does not hold.
#[test]
fn an_intent_to_add_entry_is_noted_as_a_build_that_kept_the_stat_data() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "an_intent_to_add_entry_is_noted_as_a_build_that_kept_the_stat_data",
        || {
            let root: PathBuf = fixture("index-builds-intent");
            let (repo, indexes, base) = committed_repository(root.as_path());
            std::fs::write(repo.join("added.txt"), "new\n")
                .expect("the file the person added with intent");
            git(
                repo.as_path(),
                &["add", "--intent-to-add", "--", "added.txt"],
            );
            std::fs::write(repo.join("b.txt"), "changed\n").expect("change b");
            let named: [OsString; 1] = [OsString::from("b.txt")];
            let selection: IndexSelection<'_> = explicit_path(&named, base.as_str());
            initialize_commit_index(
                &git_context(),
                repo.as_path(),
                repo.as_path(),
                repo.join(".git").join("index").as_path(),
                &indexes,
                &selection,
                false,
            )
            .expect("initialize");
            assert_eq!(
                drain_index_builds(),
                vec![IndexBuild {
                    kind: IndexBuildKind::First,
                    stat_data_kept: true
                }]
            );
            let listing: String =
                debug_listing(repo.as_path(), indexes.commit_index.as_path(), "a.txt");
            assert!(
                !listing.contains(UNSET_MODIFICATION_TIME),
                "the copy holds the real index's stat data: {listing}"
            );
            assert_eq!(
                debug_listing(repo.as_path(), indexes.commit_index.as_path(), "added.txt"),
                String::new(),
                "the reset drops the mark the base does not hold"
            );
            remove(root.as_path());
        },
    );
}

/// A rebuild from an index that holds an intent-to-add entry is noted as keeping the stat data as well,
/// which is the build a moved branch pays several times.
#[test]
fn a_retry_from_an_index_that_holds_an_intent_to_add_entry_is_noted_as_keeping_the_stat_data() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_retry_from_an_index_that_holds_an_intent_to_add_entry_is_noted_as_keeping_the_stat_data",
        || {
            let root: PathBuf = fixture("index-builds-intent-retry");
            let (repo, indexes, base) = committed_repository(root.as_path());
            std::fs::write(repo.join("added.txt"), "new\n")
                .expect("the file the person added with intent");
            git(
                repo.as_path(),
                &["add", "--intent-to-add", "--", "added.txt"],
            );
            let tree: String = git_text(
                repo.as_path(),
                &["rev-parse", format!("{base}^{{tree}}").as_str()],
            );
            initialize_retry_index(
                &git_context(),
                repo.as_path(),
                repo.join(".git").join("index").as_path(),
                &indexes,
                tree.as_str(),
            )
            .expect("retry index");
            assert_eq!(
                drain_index_builds(),
                vec![IndexBuild {
                    kind: IndexBuildKind::Retry,
                    stat_data_kept: true
                }]
            );
            let listing: String =
                debug_listing(repo.as_path(), indexes.commit_index.as_path(), "a.txt");
            assert!(
                !listing.contains(UNSET_MODIFICATION_TIME),
                "the copy holds the real index's stat data: {listing}"
            );
            assert_eq!(
                debug_listing(repo.as_path(), indexes.commit_index.as_path(), "added.txt"),
                String::new(),
                "the reset drops the mark the base does not hold"
            );
            remove(root.as_path());
        },
    );
}
