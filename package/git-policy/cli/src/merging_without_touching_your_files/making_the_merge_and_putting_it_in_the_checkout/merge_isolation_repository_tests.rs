//! Controls for the decisions of the isolated merge that read a repository:
//! the settings,
//! the staged-work check,
//! and the first decisions of an attempt.
//! Each runs real Git in a disposable repository.

use super::*;
use crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::environment_with_overlay;
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::forwarded_command::{
    ResolvedCommand,
    Route,
};
use crate::running_the_real_git_program::clearing_leftover_reference_locks::stale_ref_lock_killed_git::Helper;
/// The entry an isolated merge comes through,
/// which lives in the file that loops over rounds.
use crate::merging_without_touching_your_files::making_the_merge_and_putting_it_in_the_checkout::merge_isolation::run_isolated_merge;
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_git_reads::{
    read_config,
    unsaved_paths,
};
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::{
    MergeIntent,
    write_merge_intent,
};

/// The history that stops a merge on one word-resolvable conflict,
/// and the file it is written to.
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::word_level_second_pass::tests::{
    ADJACENT,
    a_word_conflict_between_main_and_topic,
    corpus,
    tracked,
};
/// What:
///  `output_of_within_bound` runs a command this control built and answers its output,
///  waiting on this thread for no longer than the ceiling it is given;
///  at that ceiling it ends the child and answers an error saying how long it waited.
/// Why:
///  A control that ran `mkfifo` with no ceiling held the whole suite when that program never answered
///  (issue 6436),
///  and the ceiling it is given here is the crate's own instead of a number typed at the call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const output = outputOfWithinBound(command, ceiling); // throws when the ceiling is reached
/// ```
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
/// What:
///  `wait_within` waits for a child this control started itself,
///  for no longer than the ceiling it is given,
///  and at that ceiling kills the child and answers an error naming what was left running.
/// Why:
///  A control that waited on Git with no ceiling held the whole suite when Git never ended
///  (issue 6436),
///  and the ceiling this helper is given is the crate's own instead of a number typed at the call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const status = waitWithin(child, ceiling); // throws when the ceiling is reached
/// ```
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::fixture_environment_naming_a_cache_place::isolated_overlay;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::query_bounds::FIXTURE_GIT_BOUND;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::{
    REAL_GIT,
    git_text,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::{
    git_context,
};
use crate::waits_logs_names_and_checksums_used_everywhere::who_owns_a_transaction_folder::owner_record_of_a_folder::current_transaction_owner;
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::resolve_worktree_identity;
use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_isolation_handing_over_finished_merges::owe_the_push_of_a_merge;
use std::ffi::OsString;
/// `PathBuf` is an owned filesystem path.
use std::path::PathBuf;
/// Shared byte handles the correction records hold.
use std::rc::Rc;
/// The candidate modes the private-index writer takes.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::object_names_and_modes::CandidateMode;
/// The whole-content correction record the private-index writer takes.
use crate::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::content_offered_to_policies::Correction;
/// The commit command's private-index staging,
/// which the test input hands the merge's corrections to.
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::private_index_stage::{
    PrivateStage,
    stage_corrections,
};

/// What:
///  How long one command of this control may run before the wait ends it.
/// Why:
///  The crate gives one command of a control sixty seconds
///  (`FIXTURE_GIT_BOUND`,
///  `the_real_git_and_the_stand_ins_a_control_starts/fixture_git_query_bounds.rs`),
///  sized from the longest disk stall one `fsync` of a trivial command showed on this host,
///  4.74 s;
///  `mkfifo` writes one directory entry and answers in milliseconds,
///  and a program that has not answered in this long is a child the control would otherwise hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_COMMAND_OF_THIS_CONTROL_IS_GIVEN = FIXTURE_GIT_BOUND; // 60 s
/// ```
const A_COMMAND_OF_THIS_CONTROL_IS_GIVEN: std::time::Duration = FIXTURE_GIT_BOUND;

/// A session over the repository at `repo`,
/// the way `attempt` makes one.
fn session_in(repo: &Path) -> Session {
    let mut context: GitContext = git_context();
    context.global_prefix = vec![OsString::from("-C"), repo.as_os_str().to_owned()];
    return Session {
        context,
    };
}

/// The settings read from a repository that holds the given `git config` entries,
/// in the order given.
fn config_with(
    name: &str,
    entries: &[(&str, &str)],
) -> MergeConfig {
    let parent: PathBuf = fixture(name);
    let repo: PathBuf = repository(parent.as_path(), "repo");
    for (key, value) in entries {
        git(repo.as_path(), &["config", "--add", key, value]);
    }
    let config: MergeConfig =
        read_config(&session_in(repo.as_path())).expect("the settings are read");
    remove(parent.as_path());
    return config;
}

/// A setting that changes the merge in a way this path does not reproduce defers the whole command to native Git,
/// whichever setting it is and wherever it falls among the others;
/// a setting that is off,
/// or none,
/// defers nothing.
#[test]
fn only_the_settings_the_path_cannot_reproduce_defer_the_merge() {
    let deferring: [(&str, &[(&str, &str)]); 5] = [
        ("autostash", &[("merge.autostash", "true")]),
        ("verifysignatures", &[("merge.verifysignatures", "yes")]),
        ("branch-options", &[("branch.main.mergeoptions", "--no-ff")]),
        (
            "deferring-then-off",
            &[
                ("merge.verifysignatures", "true"),
                ("merge.autostash", "false"),
            ],
        ),
        (
            "off-then-deferring",
            &[
                ("merge.verifysignatures", "false"),
                ("merge.autostash", "true"),
            ],
        ),
    ];
    for (name, entries) in deferring {
        assert!(
            config_with(format!("merge-config-{name}").as_str(), entries).deferred,
            "{name}"
        );
    }
    let quiet: [(&str, &[(&str, &str)]); 3] = [
        ("none", &[]),
        (
            "both-off",
            &[
                ("merge.verifysignatures", "false"),
                ("merge.autostash", "no"),
            ],
        ),
        (
            "honored",
            &[
                ("merge.ff", "false"),
                ("merge.stat", "false"),
                ("commit.gpgsign", "true"),
            ],
        ),
    ];
    for (name, entries) in quiet {
        assert!(
            !config_with(format!("merge-config-{name}").as_str(), entries).deferred,
            "{name}"
        );
    }
}

/// The settings the path honors are read as Git reads them.
#[test]
fn the_honored_settings_are_read_from_the_repository() {
    let unset: MergeConfig = config_with("merge-config-honored-unset", &[]);
    assert_eq!(
        (
            unset.stat,
            unset.fast_forward,
            unset.fast_forward_only,
            unset.sign_commits
        ),
        (true, None, false, false)
    );
    let set: MergeConfig = config_with(
        "merge-config-honored-set",
        &[
            ("merge.ff", "false"),
            ("merge.stat", "false"),
            ("commit.gpgsign", "true"),
        ],
    );
    assert_eq!(
        (
            set.stat,
            set.fast_forward,
            set.fast_forward_only,
            set.sign_commits
        ),
        (false, Some(false), false, true)
    );
    let only: MergeConfig = config_with("merge-config-honored-only", &[("merge.ff", "only")]);
    assert!(only.fast_forward_only && only.fast_forward.is_none());
}

/// Index entries of one path at the given stages,
/// written with `update-index --index-info`:
/// what a conflict leaves.
fn unmerge(
    repo: &Path,
    path: &str,
    stages: &[u8],
) {
    let mut lines: String = String::new();
    for stage in stages {
        std::fs::write(repo.join(path), format!("{path} at stage {stage}\n")).expect("file");
        let blob: String = git_text(repo, &["hash-object", "-w", "--", path]);
        lines.push_str(format!("100644 {blob} {stage}\t{path}\n").as_str());
    }
    git(
        repo,
        &[
            "rm",
            "--quiet",
            "--cached",
            "--force",
            "--ignore-unmatch",
            "--",
            path,
        ],
    );
    let mut command: std::process::Command = std::process::Command::new(REAL_GIT);
    command
        .current_dir(repo)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::FIXTURE_GLOBAL_CONFIG)
        .args(["update-index", "--index-info"])
        .stdin(std::process::Stdio::piped());
    let mut child =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(&mut command).expect("git starts");
    std::io::Write::write_all(
        &mut child.stdin.take().expect("piped input"),
        lines.as_bytes(),
    )
    .expect("entries written");
    assert!(
        // What: `wait_within` reaps this Git under `FIXTURE_GIT_BOUND`, so a Git that never ends fails this control
        //       instead of holding the run.
        wait_within(child, FIXTURE_GIT_BOUND)
            .expect("git finishes")
            .success(),
        "the entries of {path} were written"
    );
}

/// An unmerged path means a conflict is in progress,
/// which native Git reports itself,
/// so the command is forwarded;
/// each way Git names an unmerged state is one of them.
#[test]
fn every_unmerged_state_is_forwarded() {
    let states: [(&str, &[u8]); 7] = [
        ("UU", &[1, 2, 3]),
        ("AA", &[2, 3]),
        ("DD", &[1]),
        ("DU", &[1, 3]),
        ("UD", &[1, 2]),
        ("AU", &[2]),
        ("UA", &[3]),
    ];
    for (code, stages) in states {
        let parent: PathBuf = fixture(format!("merge-unsaved-{code}").as_str());
        let repo: PathBuf = repository(parent.as_path(), "repo");
        std::fs::write(repo.join("c.txt"), b"base\n").expect("file");
        git(repo.as_path(), &["add", "--", "c.txt"]);
        git(repo.as_path(), &["commit", "--quiet", "--message=base"]);
        unmerge(repo.as_path(), "c.txt", stages);
        let status: String = git_text(
            repo.as_path(),
            &["status", "--porcelain=v1", "--untracked-files=no"],
        );
        assert_eq!(
            status,
            format!("{code} c.txt"),
            "the index holds the state under test"
        );
        assert!(
            matches!(
                unsaved_paths(&session_in(repo.as_path())),
                Err(Bail::Forward(None))
            ),
            "{code}"
        );
        remove(parent.as_path());
    }
}

/// Ordinary staged and unstaged work is not a conflict:
/// its paths are returned,
/// one per entry.
#[test]
fn staged_and_unstaged_work_is_listed_by_path() {
    let parent: PathBuf = fixture("merge-unsaved-listed");
    let repo: PathBuf = repository(parent.as_path(), "repo");
    for file in ["a.txt", "b.txt", "c.txt", "d.txt"] {
        std::fs::write(repo.join(file), format!("{file} base\n")).expect("file");
    }
    git(
        repo.as_path(),
        &["add", "--", "a.txt", "b.txt", "c.txt", "d.txt"],
    );
    git(repo.as_path(), &["commit", "--quiet", "--message=base"]);
    std::fs::write(repo.join("a.txt"), b"a staged\n").expect("file");
    std::fs::write(repo.join("n.txt"), b"added\n").expect("file");
    git(repo.as_path(), &["add", "--", "a.txt", "n.txt"]);
    git(repo.as_path(), &["rm", "--quiet", "--", "b.txt"]);
    std::fs::write(repo.join("c.txt"), b"c edited, not staged\n").expect("file");
    let Ok(mut paths) = unsaved_paths(&session_in(repo.as_path())) else {
        panic!("staged and unstaged work is no reason to forward");
    };
    paths.sort();
    let expected: Vec<Vec<u8>> = ["a.txt", "b.txt", "c.txt", "n.txt"]
        .iter()
        .map(|name| {
            return name.as_bytes().to_vec();
        })
        .collect();
    assert_eq!(paths, expected);
    remove(parent.as_path());
}

/// A repository where `feature` and `main` have diverged and another session staged `u.txt`.
fn diverged_with_staged_work(name: &str) -> (PathBuf, PathBuf) {
    return diverged_with_files(name, &[]);
}

/// A repository where `feature` and `main` have diverged and another session staged `u.txt`,
/// whose base commit also holds the `extra` files,
/// which the merge does not touch.
fn diverged_with_files(
    name: &str,
    extra: &[&str],
) -> (PathBuf, PathBuf) {
    let parent: PathBuf = fixture(name);
    let repo: PathBuf = repository(parent.as_path(), "repo");
    for file in ["u.txt", "f.txt", "h.txt"].iter().chain(extra.iter()) {
        std::fs::write(
            repo.join(file),
            format!("{file} base\nwith enough lines\nfor a rename to be found\n"),
        )
        .expect("file");
        git(repo.as_path(), &["add", "--", file]);
    }
    git(repo.as_path(), &["commit", "--quiet", "--message=base"]);
    git(
        repo.as_path(),
        &["switch", "--quiet", "--create", "feature"],
    );
    std::fs::write(repo.join("f.txt"), b"f.txt feature\n").expect("file");
    std::fs::create_dir(repo.join("dir")).expect("directory");
    std::fs::write(repo.join("dir/new.txt"), b"new\n").expect("file");
    git(repo.as_path(), &["add", "--", "dir/new.txt"]);
    git(
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=feature work"],
    );
    git(repo.as_path(), &["switch", "--quiet", "main"]);
    std::fs::write(repo.join("h.txt"), b"h.txt main\n").expect("file");
    git(
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=main work"],
    );
    std::fs::write(repo.join("u.txt"), b"u.txt staged by another session\n").expect("file");
    git(repo.as_path(), &["add", "--", "u.txt"]);
    return (parent, repo);
}

/// What `run_isolated_merge` makes of `arguments`,
/// run as a command of the given route in `repo`.
fn attempted(
    repo: &Path,
    route: Route,
    arguments: &[&str],
    environment: &[(OsString, OsString)],
) -> IsolatedMerge {
    return attempted_with(Path::new(REAL_GIT), repo, route, arguments, environment);
}

/// `attempted` with the Git executable given,
/// so a control can stand in for it.
fn attempted_with(
    real_git: &Path,
    repo: &Path,
    route: Route,
    arguments: &[&str],
    environment: &[(OsString, OsString)],
) -> IsolatedMerge {
    let prefix: Vec<OsString> = vec![OsString::from("-C"), repo.as_os_str().to_owned()];
    return attempted_behind_(real_git, prefix, route, arguments, environment);
}

/// What:
///  `attempted_with` for a command line that names its repository itself,
///  whose global options are given whole.
/// Why:
///   A person's line may name the repository with `--git-dir` and `--work-tree`,
/// and the identity the wrapper locates is the answer to that line,
///  so a control of such a line hands the attempt those options and nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function attemptedBehind(prefix, route, arguments, environment): IsolatedMerge;
/// ```
fn attempted_behind(
    prefix: Vec<OsString>,
    route: Route,
    arguments: &[&str],
    environment: &[(OsString, OsString)],
) -> IsolatedMerge {
    return attempted_behind_(Path::new(REAL_GIT), prefix, route, arguments, environment);
}

/// What:
///  Writes each correction's bytes and index entry into the private index at the given path,
///  through the commit command's own staging.
/// Why:
///  The isolated merge's input names a staging callback,
///  and these controls exercise the real one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stageCorrectionsInThePrivateIndex(context, cwd, index, corrections) { stageCorrections({ context, cwd, index }, corrections); }
/// ```
fn stage_corrections_in_the_private_index(
    context: &GitContext,
    cwd: &Path,
    index: &Path,
    corrections: &[(Vec<u8>, u32, Vec<u8>, Vec<u8>)],
) -> Result<(), String> {
    let mut written: Vec<Correction> = Vec::with_capacity(corrections.len());
    for (path, mode, before, after) in corrections {
        let candidate_mode: CandidateMode = match *mode {
            0o100644 => CandidateMode::Regular,
            0o100755 => CandidateMode::Executable,
            0o120000 => CandidateMode::Symlink,
            0o160000 => CandidateMode::Gitlink,
            other => {
                return Err(format!(
                    "a correction names file mode {other:o}, which is no Git mode"
                ));
            }
        };
        written.push(Correction {
            path: path.clone(),
            mode: candidate_mode,
            before: Rc::from(before.as_slice()),
            after: Rc::from(after.as_slice()),
        });
    }
    let stage: PrivateStage<'_> = PrivateStage {
        context,
        cwd,
        index,
        object_directory: None,
    };
    return stage_corrections(&stage, written.as_slice());
}

/// The one body both faces of `attempted` run.
fn attempted_behind_(
    real_git: &Path,
    prefix: Vec<OsString>,
    route: Route,
    arguments: &[&str],
    environment: &[(OsString, OsString)],
) -> IsolatedMerge {
    let identity: WorktreeIdentity = resolve_worktree_identity(
        Path::new(REAL_GIT),
        prefix.as_slice(),
        isolated_overlay().as_slice(),
    )
    .expect("identity");
    // The subcommand starts where the global options end.
    let subcommand_index: usize = prefix.len();
    let mut words: Vec<OsString> = prefix;
    words.extend(arguments.iter().map(OsString::from));
    let command: ResolvedCommand = ResolvedCommand {
        arguments: words,
        subcommand_index,
        subcommand: Some(OsString::from(arguments[0])),
        route,
        // A merge reached here runs no shell alias.
        shell_command: None,
        missing_word: false,
    };
    // The variables of the command reach its Git children as the person's own environment does,
    // so a control that names an editor
    //  names the editor the merge resolves.
    let overlay: Vec<(OsString, OsString)> =
        environment_with_overlay(environment, isolated_overlay().as_slice());
    return run_isolated_merge(&IsolatedMergeInput {
        real_git,
        overlay: overlay.as_slice(),
        identity: &identity,
        command: &command,
        environment,
        write_corrections: &stage_corrections_in_the_private_index,
    });
}

/// Whether the wrapper completed the merge with status 0.
fn is_completed(outcome: &IsolatedMerge) -> bool {
    return matches!(
        outcome,
        IsolatedMerge::Finished {
            code: 0,
            ..
        }
    );
}

/// Only a built-in `merge` is completed:
/// the same words under another command,
/// or under a name that is not a built-in,
/// are native Git's,
/// whatever the staged work,
/// and nothing is written.
#[test]
fn only_a_builtin_merge_is_completed() {
    let (parent, repo): (PathBuf, PathBuf) = diverged_with_staged_work("merge-attempt-only-merges");
    let head: String = git_text(repo.as_path(), &["rev-parse", "HEAD"]);
    let forwarded: IsolatedMerge = IsolatedMerge::Forward {
        notice: None,
    };
    assert_eq!(
        attempted(
            repo.as_path(),
            Route::Direct,
            &["status", "--no-edit", "feature"],
            &[]
        ),
        forwarded
    );
    assert_eq!(
        attempted(
            repo.as_path(),
            Route::Unresolved,
            &["merge", "--no-edit", "feature"],
            &[]
        ),
        forwarded
    );
    assert_eq!(
        attempted(
            repo.as_path(),
            Route::ShellAlias,
            &["merge", "--no-edit", "feature"],
            &[]
        ),
        forwarded
    );
    assert_eq!(
        git_text(repo.as_path(), &["rev-parse", "HEAD"]),
        head,
        "nothing was merged"
    );
    assert!(
        !repo
            .join(".git/monochromatic-git-policy-cli-merges")
            .exists(),
        "no record was written"
    );
    let direct: IsolatedMerge = attempted(
        repo.as_path(),
        Route::Direct,
        &["merge", "--no-edit", "feature"],
        &[],
    );
    assert!(
        is_completed(&direct),
        "the same fixture is completed as a built-in merge: {direct:?}"
    );
    assert_ne!(git_text(repo.as_path(), &["rev-parse", "HEAD"]), head);
    remove(parent.as_path());
}

/// A name that is a range,
/// not one commit,
/// resolves to more than the two commits the merge needs;
/// the command is native Git's,
/// which refuses it,
/// and nothing is written.
#[test]
fn a_range_in_place_of_a_commit_is_native_gits() {
    let (parent, repo): (PathBuf, PathBuf) = diverged_with_staged_work("merge-attempt-range");
    let head: String = git_text(repo.as_path(), &["rev-parse", "HEAD"]);
    for range in ["main..feature", "main...feature"] {
        let outcome: IsolatedMerge = attempted(
            repo.as_path(),
            Route::Direct,
            &["merge", "--no-edit", "--message=range", range],
            &[],
        );
        assert_eq!(
            outcome,
            IsolatedMerge::Forward {
                notice: None
            },
            "{range}"
        );
    }
    assert_eq!(
        git_text(repo.as_path(), &["rev-parse", "HEAD"]),
        head,
        "nothing was merged"
    );
    remove(parent.as_path());
}

/// A staged rename lists its original path as a field of its own,
/// with no status letters,
/// and a path may begin with the letters of an unmerged state;
/// such a rename is other work to keep,
/// not a conflict,
/// and the merge is completed.
#[test]
fn a_staged_rename_is_no_conflict_whatever_its_source_is_called() {
    for source in [
        "Uold.txt",
        "xUold.txt",
        "AAold.txt",
        "DDold.txt",
        "UUold.txt",
    ] {
        let (parent, repo): (PathBuf, PathBuf) =
            diverged_with_files(format!("merge-unsaved-rename-{source}").as_str(), &[source]);
        git(repo.as_path(), &["mv", "--", source, "moved.txt"]);
        let status: String = git_text(
            repo.as_path(),
            &["status", "--porcelain=v1", "--untracked-files=no"],
        );
        assert!(
            status.contains(format!("R  {source} -> moved.txt").as_str()),
            "{source}: {status}"
        );
        let Ok(mut paths) = unsaved_paths(&session_in(repo.as_path())) else {
            panic!("{source}: a staged rename is no reason to forward");
        };
        paths.sort();
        let mut expected: Vec<Vec<u8>> = [source, "moved.txt", "u.txt"]
            .iter()
            .map(|name| {
                return name.as_bytes().to_vec();
            })
            .collect();
        expected.sort();
        assert_eq!(paths, expected, "{source}");
        let head: String = git_text(repo.as_path(), &["rev-parse", "HEAD"]);
        let outcome: IsolatedMerge = attempted(
            repo.as_path(),
            Route::Direct,
            &["merge", "--no-edit", "feature"],
            &[],
        );
        assert!(is_completed(&outcome), "{source}: {outcome:?}");
        assert_ne!(
            git_text(repo.as_path(), &["rev-parse", "HEAD"]),
            head,
            "{source}: merged"
        );
        assert!(
            git_text(repo.as_path(), &["status", "--porcelain=v1"]).contains("moved.txt"),
            "{source}: rename kept"
        );
        remove(parent.as_path());
    }
}

/// A conflict is still forwarded when it sits after a staged rename in the same status.
#[test]
fn a_conflict_after_a_staged_rename_is_still_forwarded() {
    let (parent, repo): (PathBuf, PathBuf) =
        diverged_with_files("merge-unsaved-rename-conflict", &["old.txt", "z.txt"]);
    git(repo.as_path(), &["mv", "--", "old.txt", "moved.txt"]);
    unmerge(repo.as_path(), "z.txt", &[1, 2, 3]);
    let status: String = git_text(
        repo.as_path(),
        &["status", "--porcelain=v1", "--untracked-files=no"],
    );
    assert!(
        status.contains("R  old.txt -> moved.txt") && status.contains("UU z.txt"),
        "{status}"
    );
    assert!(matches!(
        unsaved_paths(&session_in(repo.as_path())),
        Err(Bail::Forward(None))
    ));
    remove(parent.as_path());
}

/// A branch with no history in common is merged only when `--allow-unrelated-histories` says so;
/// without it the command is native Git's,
/// which refuses with its own words.
#[test]
fn unrelated_histories_are_merged_only_when_allowed() {
    let parent: PathBuf = fixture("merge-attempt-unrelated");
    let repo: PathBuf = repository(parent.as_path(), "repo");
    std::fs::write(repo.join("u.txt"), b"u.txt base\n").expect("file");
    git(repo.as_path(), &["add", "--", "u.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=base"]);
    git(repo.as_path(), &["switch", "--quiet", "--orphan", "other"]);
    std::fs::write(repo.join("o.txt"), b"o.txt other\n").expect("file");
    git(repo.as_path(), &["add", "--", "o.txt"]);
    git(
        repo.as_path(),
        &["commit", "--quiet", "--message=other root"],
    );
    git(repo.as_path(), &["switch", "--quiet", "main"]);
    std::fs::write(repo.join("u.txt"), b"u.txt staged by another session\n").expect("file");
    git(repo.as_path(), &["add", "--", "u.txt"]);
    let head: String = git_text(repo.as_path(), &["rev-parse", "HEAD"]);
    let refused: IsolatedMerge = attempted(
        repo.as_path(),
        Route::Direct,
        &["merge", "--no-edit", "other"],
        &[],
    );
    assert_eq!(
        refused,
        IsolatedMerge::Forward {
            notice: None
        }
    );
    assert_eq!(
        git_text(repo.as_path(), &["rev-parse", "HEAD"]),
        head,
        "nothing was merged"
    );
    let allowed: IsolatedMerge = attempted(
        repo.as_path(),
        Route::Direct,
        &["merge", "--no-edit", "--allow-unrelated-histories", "other"],
        &[],
    );
    assert!(is_completed(&allowed), "{allowed:?}");
    assert_eq!(git_text(repo.as_path(), &["rev-parse", "HEAD^1"]), head);
    assert_eq!(
        git_text(repo.as_path(), &["rev-parse", "HEAD^2"]),
        git_text(repo.as_path(), &["rev-parse", "other"])
    );
    assert_eq!(
        std::fs::read(repo.join("o.txt")).expect("the other branch's file"),
        b"o.txt other\n"
    );
    assert_eq!(
        git_text(repo.as_path(), &["status", "--porcelain=v1"]),
        "M  u.txt",
        "the staged work stayed staged"
    );
    remove(parent.as_path());
}

/// An attempt recovers a dead merge's record first,
/// before it reads the index:
/// the checkout the dead merge left half
/// applied would otherwise read as another session's staged paths and refuse the merge.
#[test]
fn an_attempt_recovers_a_dead_merge_before_it_checks_the_staged_work() {
    let (parent, repo): (PathBuf, PathBuf) = diverged_with_staged_work("merge-attempt-recovers");
    let old_oid: String = git_text(repo.as_path(), &["rev-parse", "HEAD"]);
    let feature: String = git_text(repo.as_path(), &["rev-parse", "feature"]);
    let tree: String = git_text(
        repo.as_path(),
        &[
            "merge-tree",
            "--write-tree",
            old_oid.as_str(),
            feature.as_str(),
        ],
    );
    let new_oid: String = git_text(
        repo.as_path(),
        &[
            "commit-tree",
            tree.as_str(),
            "-p",
            old_oid.as_str(),
            "-p",
            feature.as_str(),
            "-m",
            "merge",
        ],
    );
    let mut owner = current_transaction_owner(
        "44444444-0000-4000-8000-000000000004",
        "2026-10-29T00:00:00.000Z",
    )
    .expect("owner");
    owner.owner_identity = String::from("linux:1");
    let intent: MergeIntent = MergeIntent {
        owner,
        repository_root: repo.to_path_buf(),
        target_ref: Some(String::from("refs/heads/main")),
        old_oid: old_oid.clone(),
        new_oid: new_oid.clone(),
        side_ref: None,
        carried: None,
        typed_ref: None,
        saved_behind_index_lock: false,
        conflict_paths: None,
    };
    let record: PathBuf =
        write_merge_intent(repo.join(".git").as_path(), &intent).expect("the record");
    git(
        repo.as_path(),
        &["read-tree", "-m", "-u", old_oid.as_str(), new_oid.as_str()],
    );
    let outcome: IsolatedMerge = attempted(
        repo.as_path(),
        Route::Direct,
        &["merge", "--no-edit", "feature"],
        &[],
    );
    assert_eq!(
        outcome,
        IsolatedMerge::Forward {
            notice: None
        },
        "the branch is merged once the dead merge is finished"
    );
    assert_eq!(
        git_text(repo.as_path(), &["rev-parse", "HEAD"]),
        new_oid,
        "the dead merge was finished"
    );
    assert!(!record.exists(), "its record is gone");
    remove(parent.as_path());
}

/// What:
///  A merge that opens an editor takes its message from the person's editor,
/// and every option that settles the question keeps the merge away from it.
/// Why:
///   `--no-edit` declines the editor and `-m` gives the message (`prepare_to_commit`,
/// `builtin/merge.c`);
/// without either,
/// `GIT_MERGE_AUTOEDIT` or a terminal decides.
/// The staged work is carried in every case,
/// which is what native Git cannot do.
#[test]
fn the_editor_decision_follows_no_edit_then_the_environment() {
    let variable = |value: &str, editor: &Path| -> Vec<(OsString, OsString)> {
        return vec![
            (OsString::from("GIT_MERGE_AUTOEDIT"), OsString::from(value)),
            (OsString::from("GIT_EDITOR"), editor.as_os_str().to_owned()),
        ];
    };
    for (name, arguments, value, writes) in [
        (
            "no-edit-over-yes",
            ["merge", "--no-edit", "feature"],
            "yes",
            false,
        ),
        (
            "no-edit-over-no",
            ["merge", "--no-edit", "feature"],
            "no",
            false,
        ),
        (
            "message-over-yes",
            ["merge", "--message=given by -m", "feature"],
            "yes",
            false,
        ),
        ("yes", ["merge", "--verbose", "feature"], "yes", true),
        ("no", ["merge", "--verbose", "feature"], "no", false),
    ] {
        let (parent, repo): (PathBuf, PathBuf) =
            diverged_with_staged_work(format!("merge-attempt-edit-{name}").as_str());
        let head: String = git_text(repo.as_path(), &["rev-parse", "HEAD"]);
        let editor: PathBuf = parent.join("editor");
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable(
            editor.as_path(),
            b"#!/bin/sh\nprintf 'written in the editor\\n' >> \"$1\"\n",
        );
        let outcome: IsolatedMerge = attempted(
            repo.as_path(),
            Route::Direct,
            &arguments,
            variable(value, editor.as_path()).as_slice(),
        );
        assert!(
            is_completed(&outcome),
            "{name}: the staged work is carried: {outcome:?}"
        );
        assert_ne!(
            git_text(repo.as_path(), &["rev-parse", "HEAD"]),
            head,
            "{name}: merged"
        );
        let message: String = git_text(repo.as_path(), &["log", "-1", "--format=%B"]);
        assert_eq!(
            message.contains("written in the editor"),
            writes,
            "{name}: the message the merge carries: {message:?}"
        );
        assert_eq!(
            git_text(repo.as_path(), &["status", "--porcelain=v1", "--", "u.txt"]),
            "M  u.txt",
            "{name}: the work the index held is still staged"
        );
        remove(parent.as_path());
    }
}

/// The branch moves inside Git's own fast-forward,
/// after it installed the merge's paths and before its ref update,
/// which
/// then fails (`cannot lock ref 'HEAD': is at <winner> but expected <old>`):
/// the stand-in for Git plays the winner's commit
/// and the loser's install once,
/// then reports Git's failure.
/// The paths go back to the winner's content and the merge is made again on the winner,
/// so it lands with the winner as its first parent and nothing half applied.
#[test]
fn a_ref_update_that_loses_the_race_inside_gits_fast_forward_is_made_again_on_the_new_head() {
    let (parent, repo): (PathBuf, PathBuf) = diverged_with_staged_work("merge-attempt-inside-race");
    let shim: PathBuf = parent.join("racing-git");
    let marker: PathBuf = parent.join("raced");
    let script: String = format!(
        "#!/bin/sh\nfor argument in \"$@\"; do\n  if [ \"$argument\" = --ff-only ] && [ ! -e '{marker}' ]; then\n    : > '{marker}'\n    for merged; do :; done\n    cd '{repo}' || exit 1\n    old=$({real} rev-parse HEAD)\n    echo 'committed meanwhile' > z.txt\n    {real} add -- z.txt\n    {real} -c user.name=Racer -c user.email=racer@example.invalid commit --quiet --message=meanwhile -- z.txt\n    winner=$({real} rev-parse HEAD)\n    {real} read-tree -m -u \"$old\" \"$merged\"\n    echo \"fatal: update_ref failed for ref 'HEAD': cannot lock ref 'HEAD': is at $winner but expected $old\" >&2\n    exit 128\n  fi\ndone\nexec {real} \"$@\"\n",
        marker = marker.display(),
        repo = repo.display(),
        real = REAL_GIT
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable(shim.as_path(), script.as_bytes());
    let outcome: IsolatedMerge = attempted_with(
        shim.as_path(),
        repo.as_path(),
        Route::Direct,
        &["merge", "--no-edit", "feature"],
        &[],
    );
    assert!(marker.exists(), "the race was played");
    assert!(is_completed(&outcome), "{outcome:?}");
    let winner: String = git_text(repo.as_path(), &["rev-parse", "HEAD^1"]);
    assert_eq!(
        git_text(repo.as_path(), &["log", "-1", "--format=%s", winner.trim()]).trim(),
        "meanwhile",
        "the merge sits on the winner"
    );
    assert_eq!(
        git_text(repo.as_path(), &["rev-parse", "HEAD^2"]),
        git_text(repo.as_path(), &["rev-parse", "feature"])
    );
    assert_eq!(
        git_text(repo.as_path(), &["status", "--porcelain=v1"]),
        "M  u.txt",
        "only the other session's work differs from the head"
    );
    assert!(
        repo.join("z.txt").exists() && repo.join("dir/new.txt").exists(),
        "both sides are in the checkout"
    );
    assert!(!repo.join(".git/MERGE_HEAD").exists());
    assert_eq!(
        std::fs::read_dir(repo.join(".git/monochromatic-git-policy-cli-merges"))
            .map_or(0, Iterator::count),
        0,
        "no record is left"
    );
    remove(parent.as_path());
}

/// What:
///  A named pipe where the merge writes or deletes a path,
///  and the sentence that stops the merge there.
/// Why:
///  A pipe holds no bytes,
/// so no layer of the carry can hold it,
/// and opening one for reading waits for a writer that nothing promises:
/// the merge would wait without an end while it holds the checkout,
/// and Git's own update of the checkout would remove the pipe without a copy (owner's rules
/// "nothing should ever wait forever or indefinitely",
///  "never discard user data").
/// The deadline is what turns the wait this control forbids into a failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answered = finishedWithinAt(PATIENCE, () => attempted(repo, ['merge', '--no-ff', '--no-edit', 'feature'])); expect(answered?.code).toBe(1);
/// ```
#[cfg(unix)]
#[test]
fn a_named_pipe_where_the_merge_changes_a_path_stops_the_merge_without_waiting() {
    /// `is_fifo` reads the type of the entry a named pipe is.
    use std::os::unix::fs::FileTypeExt;
    let shapes: [(&str, fn(&str) -> (PathBuf, PathBuf), &str); 2] = [
        ("added", an_untracked_pipe_the_merge_adds, "pipe"),
        (
            "tracked",
            a_pipe_over_a_tracked_path_the_merge_changes,
            "tracked.txt",
        ),
    ];
    for (label, build, path) in shapes {
        let (parent, repo): (PathBuf, PathBuf) = build(label);
        let head: String = git_text(repo.as_path(), &["rev-parse", "HEAD"]);
        let wanted: PathBuf = repo.clone();
        let answered: Option<IsolatedMerge> =
            monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::parallel_test_support::finished_within_at(
                monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::parallel_test_support::PATIENCE,
                move || {
                    return attempted(
                        wanted.as_path(),
                        Route::Direct,
                        &["merge", "--no-ff", "--no-edit", "feature"],
                        &[],
                    );
                },
            );
        let Some(outcome) = answered else {
            panic!(
                "{label}: the merge waited for a writer of the named pipe at {path} that never came"
            );
        };
        let (code, stdout, stderr): (i32, String, String) = match outcome {
            IsolatedMerge::Finished {
                code,
                stdout,
                stderr,
            } => (code, stdout, stderr),
            other => panic!(
                "{label}: the merge is the wrapper's to stop, and it was forwarded: {other:?}"
            ),
        };
        assert_eq!(code, 1, "{label}: {stderr}");
        assert!(
            stdout.is_empty(),
            "{label}: nothing is printed about a merge that was not made: {stdout}"
        );
        assert!(
            stderr.contains(path),
            "{label}: the path is named: {stderr}"
        );
        assert!(
            stderr.contains("a named pipe, a socket or a device"),
            "{label}: {stderr}"
        );
        assert!(
            stderr.contains("nothing in the worktree, the index or the branch changed"),
            "{label}: {stderr}"
        );
        let kind: std::fs::FileType = std::fs::symlink_metadata(repo.join(path))
            .expect("the pipe is still in the checkout")
            .file_type();
        assert!(kind.is_fifo(), "{label}: the pipe is untouched");
        assert_eq!(
            git_text(repo.as_path(), &["rev-parse", "HEAD"]),
            head,
            "{label}: nothing was merged"
        );
        assert!(
            git_text(
                repo.as_path(),
                &["for-each-ref", "--format=%(refname)", "refs/cli-git/"]
            )
            .is_empty(),
            "{label}: no ref keeps anything"
        );
        remove(parent.as_path());
    }
}

/// A repository where `feature` adds `pipe` and `main` holds an untracked named pipe where it would be written.
#[cfg(unix)]
fn an_untracked_pipe_the_merge_adds(name: &str) -> (PathBuf, PathBuf) {
    let parent: PathBuf = fixture(format!("merge-special-pipe-{name}").as_str());
    let repo: PathBuf = repository(parent.as_path(), "repo");
    std::fs::write(repo.join("base.txt"), b"base\n").expect("file");
    git(repo.as_path(), &["add", "--", "base.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=base"]);
    git(
        repo.as_path(),
        &["switch", "--quiet", "--create", "feature"],
    );
    std::fs::write(repo.join("pipe"), b"the branch's bytes\n").expect("file");
    git(repo.as_path(), &["add", "--", "pipe"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=add-pipe"]);
    git(repo.as_path(), &["switch", "--quiet", "main"]);
    a_named_pipe(repo.join("pipe").as_path());
    return (parent, repo);
}

/// A repository where `feature` changes `tracked.txt`,
/// whose worktree copy on `main` is a named pipe.
#[cfg(unix)]
fn a_pipe_over_a_tracked_path_the_merge_changes(name: &str) -> (PathBuf, PathBuf) {
    let parent: PathBuf = fixture(format!("merge-special-tracked-{name}").as_str());
    let repo: PathBuf = repository(parent.as_path(), "repo");
    std::fs::write(repo.join("tracked.txt"), b"base\n").expect("file");
    git(repo.as_path(), &["add", "--", "tracked.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=base"]);
    git(
        repo.as_path(),
        &["switch", "--quiet", "--create", "feature"],
    );
    std::fs::write(repo.join("tracked.txt"), b"the branch's bytes\n").expect("file");
    git(
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=feature"],
    );
    git(repo.as_path(), &["switch", "--quiet", "main"]);
    std::fs::remove_file(repo.join("tracked.txt"))
        .expect("the tracked copy makes way for the pipe");
    a_named_pipe(repo.join("tracked.txt").as_path());
    let status: String = git_text(
        repo.as_path(),
        &["status", "--porcelain=v1", "--untracked-files=all"],
    );
    assert_eq!(
        status, " M tracked.txt",
        "the pipe over a tracked path is what Git's status reports, which is how the capture met it: {status}"
    );
    return (parent, repo);
}

/// Put a named pipe at `path`,
/// which stands for the entry a program left where a file was,
/// and holds no bytes for a merge to carry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// execFileSync('mkfifo', [path]);
/// ```
#[cfg(unix)]
fn a_named_pipe(path: &Path) {
    let mut mkfifo: std::process::Command = std::process::Command::new("mkfifo");
    mkfifo.arg(path);
    // What: the pipe is made under this control's own ceiling, so an `mkfifo` that never answers fails here.
    let made: std::process::ExitStatus =
        output_of_within_bound(&mut mkfifo, A_COMMAND_OF_THIS_CONTROL_IS_GIVEN)
            .expect("mkfifo")
            .status;
    assert!(made.success(), "mkfifo must create {}", path.display());
}

/// What:
///  An edit at a path whose index entry carries `assume-unchanged` or `skip-worktree` is carried,
///  and the merge is made.
/// Why:
///  Git's status reads both marks as "do not compare the worktree copy",
/// so the edit entered no capture and Git's own
///  update of the checkout refused the merge with `merge-isolation/not-applied`
/// (a cross-vendor audit of 0.6.1-alpha.10).
/// The merge is work the wrapper completes over unsaved work,
/// and the person's bytes are theirs
///  (`SPEC.md`,
/// "Merges and commits never fail",
/// "Carry edits forward").
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const mark of ['--assume-unchanged', '--skip-worktree']) expect(attempted(repo, ['merge', '--no-ff', '--no-edit', 'feature'])).toHaveCode(0);
/// ```
#[test]
fn an_edit_an_index_mark_hides_is_carried_and_the_merge_is_made() {
    for mark in ["--assume-unchanged", "--skip-worktree"] {
        let (parent, repo): (PathBuf, PathBuf) = diverged_with_a_hidden_edit(mark, mark);
        let status: String = git_text(
            repo.as_path(),
            &["status", "--porcelain=v1", "--untracked-files=all"],
        );
        assert_eq!(
            status, "",
            "{mark}: Git's own status hides the edit, which is the premise of this control: {status}"
        );
        let head: String = git_text(repo.as_path(), &["rev-parse", "HEAD"]);
        let outcome: IsolatedMerge = attempted(
            repo.as_path(),
            Route::Direct,
            &["merge", "--no-ff", "--no-edit", "feature"],
            &[],
        );
        assert!(
            is_completed(&outcome),
            "{mark}: the merge is completed over the hidden edit: {outcome:?}"
        );
        assert_ne!(
            git_text(repo.as_path(), &["rev-parse", "HEAD"]),
            head,
            "{mark}: the merge commit landed"
        );
        let content: String = std::fs::read_to_string(repo.join("a.txt")).expect("a.txt");
        assert!(
            content.contains("the person's own line"),
            "{mark}: the hidden edit is carried: {content}"
        );
        assert!(
            content.contains("the other branch's line"),
            "{mark}: the merge's own line is there: {content}"
        );
        assert!(
            git_text(
                repo.as_path(),
                &["for-each-ref", "--format=%(refname)", "refs/cli-git/"]
            )
            .is_empty(),
            "{mark}: the capture's ref went with the merge"
        );
        remove(parent.as_path());
    }
}

/// A repository where `feature` changes `a.txt`
/// and `main` holds a person's edit at that path whose bytes the given index mark hides.
fn diverged_with_a_hidden_edit(
    name: &str,
    mark: &str,
) -> (PathBuf, PathBuf) {
    let parent: PathBuf = fixture(format!("merge-hidden-{name}").as_str());
    let repo: PathBuf = repository(parent.as_path(), "repo");
    std::fs::write(repo.join("a.txt"), b"base\n").expect("file");
    git(repo.as_path(), &["add", "--", "a.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=base"]);
    git(
        repo.as_path(),
        &["switch", "--quiet", "--create", "feature"],
    );
    std::fs::write(repo.join("a.txt"), b"base\nthe other branch's line\n").expect("file");
    git(
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=feature"],
    );
    git(repo.as_path(), &["switch", "--quiet", "main"]);
    git(repo.as_path(), &["update-index", mark, "--", "a.txt"]);
    std::fs::write(repo.join("a.txt"), b"base\nthe person's own line\n").expect("file");
    return (parent, repo);
}

/// What:
///  A named pipe or a socket at a path whose index entry carries `assume-unchanged` or `skip-worktree`,
///  where the merge changes or deletes that path,
///  stops the merge and stays in the checkout.
/// Why:
///  The marks hide the path from `git status`,
/// so it reaches the merge through the read of the marks instead of the paths Git's status lists.
///  Neither entry holds bytes,
/// so no layer of the carry can hold it,
/// and the gate
///  that stops the merge for such an entry must run whatever mark the entry carries and whatever kind it is
/// (owner's rules "never discard user data",
/// "nothing should ever wait forever or indefinitely").
///  Git's own aborted merge restores such a path to the branch's content,
/// which replaced the pipe with a plain file and reported a clean status (a cross-vendor review of 0.6.1-alpha.11,
/// its first finding).
///  A device is the third such entry and needs a privileged call to stand at a path,
/// so it is the one kind no control here plants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const mark of ['--assume-unchanged', '--skip-worktree']) for (const shape of ['change', 'delete']) expect(finishedWithinAt(PATIENCE, () => attempted(repo, ['merge', ...]))?.code).toBe(1);
/// ```
#[cfg(unix)]
#[test]
fn a_special_file_at_a_marked_path_where_the_merge_changes_a_path_stops_the_merge_and_keeps_it() {
    let mut entries: Vec<HoldsNoBytes> = vec![HoldsNoBytes::Pipe];
    // A socket's own name is bounded by the address a program binds, and a fixture's path is longer than that, so no
    //  socket can stand at a fixture path on the systems this runs on.
    #[cfg(target_os = "linux")]
    entries.push(HoldsNoBytes::Socket);
    for entry in entries {
        for mark in ["assume-unchanged", "skip-worktree"] {
            for the_merge_deletes in [false, true] {
                let (parent, repo): (PathBuf, PathBuf) =
                    with_a_marked_special_file_the_merge_changes(entry, mark, the_merge_deletes);
                let head: String = git_text(repo.as_path(), &["rev-parse", "HEAD"]);
                let wanted: PathBuf = repo.clone();
                let answered: Option<IsolatedMerge> =
                    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::parallel_test_support::finished_within_at(
                        monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::parallel_test_support::PATIENCE,
                        move || {
                            return attempted(
                                wanted.as_path(),
                                Route::Direct,
                                &["merge", "--no-ff", "--no-edit", "feature"],
                                &[],
                            );
                        },
                    );
                let label: String =
                    format!("{:?}, {mark}, merge deletes: {the_merge_deletes}", entry);
                let Some(outcome) = answered else {
                    panic!("{label}: the merge waited on the entry at a.txt, which holds no bytes");
                };
                let (code, stderr): (i32, String) = match outcome {
                    IsolatedMerge::Finished {
                        code,
                        stderr,
                        ..
                    } => (code, stderr),
                    other => panic!(
                        "{label}: the merge is the wrapper's to stop, and it was forwarded: {other:?}"
                    ),
                };
                assert_eq!(code, 1, "{label}: {stderr}");
                assert!(
                    stderr.contains("a.txt")
                        && stderr.contains("a named pipe, a socket or a device"),
                    "{label}: {stderr}"
                );
                assert!(
                    entry.stands_at(repo.join("a.txt").as_path()),
                    "{label}: the entry is untouched"
                );
                assert_eq!(
                    git_text(repo.as_path(), &["rev-parse", "HEAD"]),
                    head,
                    "{label}: nothing was merged"
                );
                assert!(
                    git_text(
                        repo.as_path(),
                        &["for-each-ref", "--format=%(refname)", "refs/cli-git/"]
                    )
                    .is_empty(),
                    "{label}: no ref keeps anything"
                );
                remove(parent.as_path());
            }
        }
    }
}

/// The entries a merge can meet that hold no bytes,
/// neither of which a capture can carry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HoldsNoBytes = 'pipe' | 'socket';
/// ```
#[cfg(unix)]
#[derive(Clone, Copy, Debug)]
enum HoldsNoBytes {
    /// A named pipe,
    /// which a program streams bytes through rather than holding them in.
    Pipe,
    /// A socket,
    /// which a running program answers on.
    #[cfg(target_os = "linux")]
    Socket,
}

#[cfg(unix)]
impl HoldsNoBytes {
    /// What:
    ///  Put this entry at `path`,
    ///  where a tracked file's worktree copy stood.
    /// Why:
    ///   The kind is what the person's program left there,
    /// and the merge must meet the real one.
    ///  A socket is bound through a handle of the directory it stands in:
    /// the name a program binds is bounded by the address's own limit,
    /// and a fixture's path is longer than that.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const standAt = (kind, path) => kind === 'pipe' ? execFileSync('mkfifo', [path]) : listen(`/proc/self/fd/${dirFd}/${name}`);
    /// ```
    fn stand_at(
        &self,
        path: &Path,
    ) {
        match self {
            HoldsNoBytes::Pipe => a_named_pipe(path),
            #[cfg(target_os = "linux")]
            // The listener makes the socket's node and goes; the node stays a socket, which is all the merge reads.
            HoldsNoBytes::Socket => {
                use std::os::unix::io::AsRawFd;
                let directory: std::fs::File =
                    std::fs::File::open(path.parent().expect("a socket stands inside a directory"))
                        .expect("the directory the socket stands in");
                let name: &std::ffi::OsStr = path.file_name().expect("the socket's own name");
                let mut through: std::path::PathBuf =
                    std::path::PathBuf::from(format!("/proc/self/fd/{}", directory.as_raw_fd()));
                through.push(name);
                std::os::unix::net::UnixListener::bind(through.as_path())
                    .expect("a socket at the path");
            }
        }
    }

    /// What:
    ///  Whether this entry is still what stands at `path`.
    /// Why:
    ///   A merge that wrote the path would leave a file there instead.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const standsAt = (kind, path) => symlinkMetadataSync(path)[kind === 'pipe' ? 'isFIFO' : 'isSocket']();
    /// ```
    fn stands_at(
        &self,
        path: &Path,
    ) -> bool {
        /// `is_fifo` and `is_socket` read the two entry types.
        use std::os::unix::fs::FileTypeExt;
        let Ok(found) = std::fs::symlink_metadata(path) else {
            return false;
        };
        let kind: std::fs::FileType = found.file_type();
        return match self {
            HoldsNoBytes::Pipe => kind.is_fifo(),
            #[cfg(target_os = "linux")]
            HoldsNoBytes::Socket => kind.is_socket(),
        };
    }
}

/// A repository whose `a.txt` holds `entry` at a path carrying `mark`,
/// and whose `feature` changes or deletes that path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const repo = base('a.txt'); onBranch('feature', () => writeOrDelete('a.txt')); onMain(() => { mark; standAt(entry, 'a.txt'); });
/// ```
#[cfg(unix)]
fn with_a_marked_special_file_the_merge_changes(
    entry: HoldsNoBytes,
    mark: &str,
    the_merge_deletes: bool,
) -> (PathBuf, PathBuf) {
    let parent: PathBuf =
        fixture(format!("merge-marked-{entry:?}-{mark}-{the_merge_deletes}").as_str());
    let repo: PathBuf = repository(parent.as_path(), "repo");
    std::fs::write(repo.join("a.txt"), b"base\n").expect("file");
    git(repo.as_path(), &["add", "--", "a.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=base"]);
    git(
        repo.as_path(),
        &["switch", "--quiet", "--create", "feature"],
    );
    if the_merge_deletes {
        git(repo.as_path(), &["rm", "--quiet", "--", "a.txt"]);
        git(
            repo.as_path(),
            &["commit", "--quiet", "--message=feature-deletes"],
        );
    } else {
        std::fs::write(repo.join("a.txt"), b"base\nthe other branch's line\n").expect("file");
        git(
            repo.as_path(),
            &["commit", "--quiet", "--all", "--message=feature"],
        );
    }
    git(repo.as_path(), &["switch", "--quiet", "main"]);
    git(
        repo.as_path(),
        &["update-index", format!("--{mark}").as_str(), "--", "a.txt"],
    );
    std::fs::remove_file(repo.join("a.txt")).expect("the tracked copy makes way for the entry");
    entry.stand_at(repo.join("a.txt").as_path());
    let status: String = git_text(
        repo.as_path(),
        &["status", "--porcelain=v1", "--untracked-files=all"],
    );
    assert_eq!(
        status, "",
        "the mark hides the entry from Git's own status, which is the premise of this control: {status}"
    );
    return (parent, repo);
}

/// What:
///  A named pipe at a marked path the merge writes nothing to,
///  beside an ordinary edit at a path it does write,
///  stops nothing:
///  the merge lands and the person's edit is carried.
/// Why:
///  The marks are read over every path the two branches differ in,
/// which is a wider set than the paths the merge writes,
/// so a marked entry the merge never meets must not decide anything about the merge.
///  A forward here ran native Git,
/// which refused the merge for the ordinary edit and restored the marked path to the branch's content,
/// replacing the pipe and reporting a clean status (a cross-vendor review of 0.6.1-alpha.11,
///  its first finding,
/// measured).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(attempted(repo, ['merge', '--no-ff', '--no-edit', 'feature'])).toHaveCode(0); expect(isFifo('a.txt')).toBe(true);
/// ```
#[cfg(unix)]
#[test]
fn a_named_pipe_at_a_marked_path_the_merge_does_not_write_stops_nothing() {
    /// `is_fifo` reads the type of the entry a named pipe is.
    use std::os::unix::fs::FileTypeExt;
    let parent: PathBuf = fixture("merge-marked-pipe-beside-an-edit");
    let repo: PathBuf = repository(parent.as_path(), "repo");
    std::fs::write(repo.join("a.txt"), b"base\n").expect("file");
    std::fs::write(repo.join("other.txt"), b"base\n").expect("file");
    git(repo.as_path(), &["add", "--", "a.txt", "other.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=base"]);
    git(
        repo.as_path(),
        &["switch", "--quiet", "--create", "feature"],
    );
    std::fs::write(repo.join("other.txt"), b"base\nthe other branch's line\n").expect("file");
    git(
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=feature"],
    );
    git(repo.as_path(), &["switch", "--quiet", "main"]);
    // The merge keeps `a.txt` as this branch has it, so it writes nothing there.
    std::fs::write(repo.join("a.txt"), b"base\nmain's own line\n").expect("file");
    git(
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=main"],
    );
    git(
        repo.as_path(),
        &["update-index", "--assume-unchanged", "--", "a.txt"],
    );
    std::fs::remove_file(repo.join("a.txt")).expect("the tracked copy makes way for the pipe");
    a_named_pipe(repo.join("a.txt").as_path());
    std::fs::write(repo.join("other.txt"), b"base\nthe person's own line\n")
        .expect("the person's edit where the merge writes");
    let outcome: IsolatedMerge = attempted(
        repo.as_path(),
        Route::Direct,
        &["merge", "--no-ff", "--no-edit", "feature"],
        &[],
    );
    assert!(
        is_completed(&outcome),
        "the merge is completed: {outcome:?}"
    );
    let kind: std::fs::FileType = std::fs::symlink_metadata(repo.join("a.txt"))
        .expect("the pipe is still in the checkout")
        .file_type();
    assert!(kind.is_fifo(), "the pipe is untouched");
    let content: String = std::fs::read_to_string(repo.join("other.txt")).expect("other.txt");
    assert!(
        content.contains("the person's own line"),
        "the person's edit is carried: {content}"
    );
    assert!(
        git_text(
            repo.as_path(),
            &["for-each-ref", "--format=%(refname)", "refs/cli-git/"]
        )
        .is_empty(),
        "the capture's ref went with the merge"
    );
    remove(parent.as_path());
}

/// What:
///  A file the person deleted at an `assume-unchanged` path,
///  where the merge changes that path,
///  stays deleted,
///  as it does at a path no mark hides.
/// Why:
///  Git's status hides the deletion,
/// so the read of the marks is the only place it is seen,
/// and Git's own update of the checkout writes the branch's file back,
/// which undoes the deletion with no word and a clean status (a cross-vendor review of 0.6.1-alpha.11,
/// its first finding).
///  An `assume-unchanged` entry has no sparse-checkout reading of a missing file,
/// so the absence is the person's own work to carry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(attempted(repo, ['merge', '--no-ff', '--no-edit', 'feature'])).toHaveCode(0); expect(existsSync('a.txt')).toBe(false); expect(status()).toBe(' D a.txt');
/// ```
#[test]
fn a_deletion_an_assume_unchanged_mark_hides_stays_a_deletion() {
    let (parent, repo): (PathBuf, PathBuf) =
        diverged_with_a_deleted_marked_path("assume-unchanged");
    let outcome: IsolatedMerge = attempted(
        repo.as_path(),
        Route::Direct,
        &["merge", "--no-ff", "--no-edit", "feature"],
        &[],
    );
    let (code, stderr): (i32, String) = match outcome {
        IsolatedMerge::Finished {
            code,
            stderr,
            ..
        } => (code, stderr),
        other => panic!("the merge is completed: {other:?}"),
    };
    assert_eq!(code, 0, "{stderr}");
    assert!(
        !repo.join("a.txt").exists(),
        "the person's deletion stands: {stderr}"
    );
    assert_eq!(
        git_text(
            repo.as_path(),
            &["status", "--porcelain=v1", "--untracked-files=all"]
        ),
        " D a.txt",
        "the deletion is named again"
    );
    assert!(
        stderr.contains("a deletion of yours stands"),
        "the line says the deletion stayed: {stderr}"
    );
    remove(parent.as_path());
}

/// What:
///  A file missing at a `skip-worktree` path is a sparse checkout's own state,
///  so the merge writes the branch's file there and nothing is carried.
/// Why:
///  `skip-worktree` is the bit a sparse checkout sets for a path it leaves out of the worktree,
/// so a missing file there is not a deletion of the person's,
/// and Git's own update of the checkout writes the file back
///  (`SPEC.md`,
/// "A merge whose paths hold the person's own work carries it forward").
///  This is the control for [`a_deletion_an_assume_unchanged_mark_hides_stays_a_deletion`]:
/// both marks hide the path from status and only one of them is a deletion.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(attempted(repo, ['merge', ...])).toHaveCode(0); expect(readFileSync('a.txt', 'utf8')).toContain("the other branch's line"); expect(status()).toBe('');
/// ```
#[test]
fn a_deletion_a_skip_worktree_mark_hides_is_the_sparse_checkouts_own_state() {
    let (parent, repo): (PathBuf, PathBuf) = diverged_with_a_deleted_marked_path("skip-worktree");
    let outcome: IsolatedMerge = attempted(
        repo.as_path(),
        Route::Direct,
        &["merge", "--no-ff", "--no-edit", "feature"],
        &[],
    );
    let (code, stderr): (i32, String) = match outcome {
        IsolatedMerge::Finished {
            code,
            stderr,
            ..
        } => (code, stderr),
        other => panic!("the merge is completed: {other:?}"),
    };
    assert_eq!(code, 0, "{stderr}");
    let content: String = std::fs::read_to_string(repo.join("a.txt"))
        .expect("the merge writes the file a sparse checkout left out");
    assert!(content.contains("the other branch's line"), "{content}");
    assert_eq!(
        git_text(
            repo.as_path(),
            &["status", "--porcelain=v1", "--untracked-files=all"]
        ),
        "",
        "the write is the branch's own"
    );
    remove(parent.as_path());
}

/// A repository where `feature` changes `a.txt`
/// and `main` deleted it,
/// with the given mark hiding the deletion from status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const repo = base('a.txt'); onBranch('feature', () => write('a.txt')); onMain(() => { mark; rm('a.txt'); });
/// ```
fn diverged_with_a_deleted_marked_path(mark: &str) -> (PathBuf, PathBuf) {
    let parent: PathBuf = fixture(format!("merge-deleted-{mark}").as_str());
    let repo: PathBuf = repository(parent.as_path(), "repo");
    std::fs::write(repo.join("a.txt"), b"base\n").expect("file");
    git(repo.as_path(), &["add", "--", "a.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=base"]);
    git(
        repo.as_path(),
        &["switch", "--quiet", "--create", "feature"],
    );
    std::fs::write(repo.join("a.txt"), b"base\nthe other branch's line\n").expect("file");
    git(
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=feature"],
    );
    git(repo.as_path(), &["switch", "--quiet", "main"]);
    git(
        repo.as_path(),
        &["update-index", format!("--{mark}").as_str(), "--", "a.txt"],
    );
    std::fs::remove_file(repo.join("a.txt")).expect("the person's deletion");
    let status: String = git_text(
        repo.as_path(),
        &["status", "--porcelain=v1", "--untracked-files=all"],
    );
    assert_eq!(
        status, "",
        "the mark hides the deletion from Git's own status, which is the premise of this control: {status}"
    );
    return (parent, repo);
}

/// A stand-in for real Git that refuses the first deletion of a capture ref,
/// as another command's lock on that ref makes Git refuse it,
/// and answers everything else itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const shim = (parent) => executable('locked-capture-deletion-git', `#!/bin/sh ... : > .git/$4.lock; realGit "$@"; rm -f .git/$4.lock ...`);
/// ```
fn git_that_locks_the_first_capture_deletion(parent: &Path) -> PathBuf {
    let shim: PathBuf = parent.join("locked-capture-deletion-git");
    let marker: PathBuf = parent.join("the-deletion-was-locked");
    let log: PathBuf = parent.join("shim-invocations.txt");
    let script: String = format!(
        "#!/bin/sh\necho \"$*\" >> '{log}'\ndeletes=no\nref=\nlast=\nfor argument in \"$@\"; do\n  if [ \"$argument\" = update-ref ]; then deletes=yes; fi\n  if [ \"$last\" = -d ]; then ref=\"$argument\"; fi\n  last=\"$argument\"\ndone\nif [ \"$deletes\" = yes ] && [ -n \"$ref\" ]; then\n  case \"$ref\" in\n    refs/cli-git/carried/*)\n      if [ ! -e '{marker}' ]; then\n        : > '{marker}'\n        lock=\"$({real} rev-parse --absolute-git-dir)/$ref.lock\"\n        : > \"$lock\"\n        {real} \"$@\"\n        status=$?\n        rm -f \"$lock\"\n        exit $status\n      fi\n      ;;\n  esac\nfi\nexec {real} \"$@\"\n",
        marker = marker.display(),
        log = log.display(),
        real = REAL_GIT
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable(shim.as_path(), script.as_bytes());
    return shim;
}

/// What:
///  A merge that finished keeps the record that names its capture when the ref's deletion met another command's lock,
///  and says that the next command finishes the cleanup.
/// Why:
///  Removing the record first left a capture ref nothing ever retried,
/// and a person had to clean it up by hand
///  (a cross-vendor audit of alpha.12,
/// "Capture-ref cleanup is never retried after a transient failure").
///  The record is what the next command's recovery reads,
/// so the name is removed once the lock is gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(attemptedWith(shim, repo, ['merge', ...])).toHaveCode(0); expect(listMergeIntents(gitDir)).toHaveLength(1); expect(refs()).not.toBe('');
/// ```
#[test]
fn a_capture_ref_a_lock_blocked_leaves_the_record_that_retries_it() {
    let (parent, repo): (PathBuf, PathBuf) =
        diverged_with_a_hidden_edit("blocked-cleanup", "--assume-unchanged");
    let shim: PathBuf = git_that_locks_the_first_capture_deletion(parent.as_path());
    let outcome: IsolatedMerge = attempted_with(
        shim.as_path(),
        repo.as_path(),
        Route::Direct,
        &["merge", "--no-ff", "--no-edit", "feature"],
        &[],
    );
    let (code, stderr): (i32, String) = match outcome {
        IsolatedMerge::Finished {
            code,
            stderr,
            ..
        } => (code, stderr),
        other => panic!("the merge is completed beside the blocked cleanup: {other:?}"),
    };
    assert_eq!(code, 0, "{stderr}");
    assert!(
        parent.join("the-deletion-was-locked").exists(),
        "the lock was met"
    );
    let git_dir: PathBuf = repo.join(".git");
    let records: Vec<PathBuf> =
        crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::list_merge_intents(git_dir.as_path())
            .expect("the records are listed");
    assert_eq!(
        records.len(),
        1,
        "the record is kept, and it is what names the ref: {records:?}"
    );
    let reference: String = git_text(
        repo.as_path(),
        &[
            "for-each-ref",
            "--format=%(refname)",
            "refs/cli-git/carried",
        ],
    );
    assert!(
        !reference.trim().is_empty(),
        "the ref the lock blocked is still there, and the record names it"
    );
    assert!(
        stderr.contains("was kept and the next git command in this worktree tries again"),
        "the line says what happens next: {stderr}"
    );
    assert!(
        stderr.contains("a ref its record keeps could not be removed yet"),
        "{stderr}"
    );
    remove(parent.as_path());
}

/// What:
///  A merge that meets another program's live hold on the index saves itself at once,
///  names the holder and the ref that keeps it,
///  and leaves the checkout to the next command.
/// Why:
///  The owner's rule is that no command waits on another agent's command,
/// and a merge has an answer that needs no wait:
///  its commit is made before the lock is needed,
/// so it is saved on a side ref and exits 0
/// (owner's answer for a live foreign `index.lock`,
/// `SPEC.md`,
/// "Merges and commits never fail";
/// a cross-vendor audit of alpha.12,
/// "A merge waits for another agent's live index holder").
///  The holder is a process of this account holding the file open,
///  which is the proof the scan makes;
///  a PID file naming this process,
///  which holds no descriptor on the lock,
///  proves nothing
///  (`a_program_that_is_not_named_like_git_is_no_holder_whatever_its_start`),
///  so it cannot stand for the holder here.
///  The bound is read around the merge,
/// so a merge
///  that waited the old ceiling is the control's failure rather than a slow host's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// holdTheIndexOpen()
/// const began = performance.now()
/// expect(attempted(repo, ['merge', ...])).toHaveCode(0)
/// expect(performance.now() - began).toBeLessThan(30000)
/// expect(stderr).toContain('does not wait for it')
/// ```
#[test]
fn a_merge_that_meets_a_live_index_holder_saves_itself_without_waiting() {
    let (parent, repo): (PathBuf, PathBuf) = diverged_with_staged_work("merge-held-index-live");
    let lock: PathBuf = repo.join(".git/index.lock");
    std::fs::write(lock.as_path(), b"").expect("the other program's lock");
    let holder: Helper = hold_the_index_open_until_the_scan_sees_it(lock.as_path());
    let head: String = git_text(repo.as_path(), &["rev-parse", "HEAD"]);
    let outcome: IsolatedMerge = attempted(
        repo.as_path(),
        Route::Direct,
        &["merge", "--no-ff", "--no-edit", "feature"],
        &[],
    );
    let (code, stderr): (i32, String) = match outcome {
        IsolatedMerge::Finished {
            code,
            stderr,
            ..
        } => (code, stderr),
        other => panic!("the merge is saved, not forwarded: {other:?}"),
    };
    assert_eq!(code, 0, "{stderr}");
    // The wait's own notices are what a merge that waited writes, and no clock read decides this: a loaded host makes every step
    //  slow, while the notices appear only when the command waits on the holder.
    assert!(
        !stderr.contains("waits for the index lock"),
        "the merge does not wait for another program's command: {stderr}"
    );
    assert!(
        stderr.contains("does not wait for it"),
        "the line says the merge did not wait: {stderr}"
    );
    assert!(
        stderr.contains(format!("PID {}", holder.pid()).as_str()),
        "the holder is named: {stderr}"
    );
    assert!(
        stderr.contains("proven by an open descriptor"),
        "the proof is named: {stderr}"
    );
    assert!(
        stderr.contains("saved on refs/cli-git/kept/"),
        "the ref that keeps the merge is named: {stderr}"
    );
    assert_eq!(
        git_text(repo.as_path(), &["rev-parse", "HEAD"]),
        head,
        "nothing of the merge is in the branch yet"
    );
    assert!(
        lock.exists(),
        "the merge removes no lock another program holds"
    );
    let records: Vec<PathBuf> =
        crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::list_merge_intents(repo.join(".git").as_path())
            .expect("the records are listed");
    // The saved merge writes its own record beside the first, and that one names the side ref and the merge the next command
    //  finishes.
    let saved: usize = records
        .iter()
        .filter(|record| {
            let bytes: Vec<u8> = std::fs::read(record.as_path()).expect("a record");
            return crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::parse_merge_intent(bytes.as_slice())
                .is_some_and(|saved| {
                    return saved.side_ref.is_some();
                });
        })
        .count();
    assert_eq!(
        saved, 1,
        "one record names the side ref the next command finishes: {records:?}"
    );
    remove(parent.as_path());
}

/// How long a holder this control starts may take to appear in the scan,
/// so a broken start fails the control instead of holding it.
const HOW_LONG_A_HOLDER_MAY_TAKE_TO_APPEAR: std::time::Duration =
    std::time::Duration::from_secs(20);

/// What:
///  Start a process of this account that holds `lock` open on descriptor 3,
///  and wait for the scan the wrapper makes to see it,
///  bounded,
///  so the look it tests meets a holder that is there.
/// Why:
///   A control about a holder proven alive needs the proof in place before the merge it tests looks,
/// and a shell that has not reached its redirect yet is a process holding nothing.
///  The control waits on the same scan the wrapper reads,
/// so it waits on the fact the wrapper will find.
fn hold_the_index_open_until_the_scan_sees_it(lock: &Path) -> Helper {
    let mut command: std::process::Command = std::process::Command::new("sh");
    command
        .args([
            "-c",
            "exec 3<>\"$0\"; exec sleep 30",
            lock.to_str().expect("a UTF-8 lock path"),
        ])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    let holder: Helper = Helper(
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(&mut command).expect("a holder starts"),
    );
    let began: std::time::Instant = std::time::Instant::now();
    while !the_scan_sees(lock, holder.pid()) {
        assert!(
            began.elapsed() < HOW_LONG_A_HOLDER_MAY_TAKE_TO_APPEAR,
            "the scan never saw the holder {}",
            holder.pid()
        );
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    return holder;
}

/// Whether the host's bounded scan for open holders sees `pid` holding `lock` open.
fn the_scan_sees(
    lock: &Path,
    pid: i64,
) -> bool {
    let Ok(Some(metadata)) = crate::waiting_your_turn_to_change_git_files::gathering_the_evidence_about_a_foreign_index_lock::index_lock_evidence::read_lock_metadata(lock) else {
        return false;
    };
    let seen = crate::waiting_your_turn_to_change_git_files::gathering_the_evidence_about_a_foreign_index_lock::index_lock_evidence_holder_scans::the_bounded_holder_scan_where_only_a_writer_counts(
        lock,
        metadata.device,
        metadata.inode,
    );
    return seen.holders.iter().any(|holder| {
        return holder.pid == pid;
    });
}

/// What:
///  The history of a repository whose Git directory sits outside its work tree,
///  which a merge of `topic` into `main` stops on one word-resolvable conflict,
///  with another session's `staged.txt` staged,
///  and the two options that name it.
/// Why:
///   That staged index is what makes the wrapper merge from objects,
/// and the pair of options is the one way of naming a repository whose work tree holds no `.git`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { gitDir, workTree, options } = aGitDirectoryBesideItsWorkTree(parent, 'cfg');
/// ```
fn a_git_directory_beside_its_work_tree(
    parent: &Path,
    name: &str,
) -> (PathBuf, PathBuf, Vec<OsString>) {
    let git_dir: PathBuf = parent.join(format!("{name}.git"));
    let work_tree: PathBuf = parent.join(format!("{name}-worktree"));
    std::fs::create_dir_all(work_tree.as_path()).expect("the work tree");
    git(
        parent,
        &[
            "init",
            "--quiet",
            "--bare",
            "--initial-branch=main",
            git_dir.to_str().expect("a text path"),
        ],
    );
    let options: Vec<OsString> = vec![
        OsString::from(format!("--git-dir={}", git_dir.display())),
        OsString::from(format!("--work-tree={}", work_tree.display())),
    ];
    let named = |arguments: &[&str]| {
        let mut words: Vec<OsString> = options.clone();
        words.extend(arguments.iter().map(OsString::from));
        git(work_tree.as_path(), words.as_slice());
    };
    a_word_conflict_between_main_and_topic(work_tree.as_path(), &named);
    std::fs::write(work_tree.join("staged.txt"), b"another session's work\n").expect("staged file");
    named(&["add", "--", "staged.txt"]);
    return (git_dir, work_tree, options);
}

/// What:
///  The checks a completed isolated merge of one word-resolvable conflict owes a person,
///  in the work tree the merge ran in.
/// Why:
///   A merge the pass settled ends in a merge commit,
/// the file holds the word-level merge,
///  the part is listed,
/// and the staged work of another session stays staged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(outcome.code).toBe(0); expect(readFile('md1b.md')).toEqual(corpus('md1b', 'word.out'));
/// expect(outcome.stderr).toContain('word-level merge'); expect(status).toContain('A  staged.txt');
/// ```
fn the_isolated_merge_was_completed(
    outcome: &IsolatedMerge,
    work_tree: &Path,
    behind: &[OsString],
) {
    let IsolatedMerge::Finished {
        code,
        stderr,
        ..
    } = outcome
    else {
        panic!("the merge was completed by the wrapper: {outcome:?}");
    };
    assert_eq!(*code, 0, "{stderr}");
    assert!(
        stderr.contains("word-level merge") && stderr.contains(tracked(ADJACENT).as_str()),
        "the pass listed the part it merged: {stderr}"
    );
    assert_eq!(
        std::fs::read(work_tree.join(tracked(ADJACENT))).expect("the merged file"),
        corpus(ADJACENT, "word.out"),
        "the file holds the word-level merge"
    );
    // What: read the repository the way the command line names it, from the top of the work tree.
    // Why:  a work tree whose Git directory sits beside it is found only when it is named.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const read = (...words) => gitText(workTree, [...behind, ...words]);
    // ```
    let read = |arguments: &[&str]| -> String {
        let mut words: Vec<OsString> = behind.to_vec();
        words.extend(arguments.iter().map(OsString::from));
        return git_text(work_tree, words.as_slice());
    };
    assert_eq!(
        read(&["rev-list", "--parents", "--max-count=1", "HEAD"])
            .split_whitespace()
            .count(),
        3,
        "a merge commit with two parents"
    );
    assert!(
        read(&["status", "--porcelain=v1"]).contains("A  staged.txt"),
        "the staged work stays staged"
    );
}

/// What:
///  A merge the wrapper completes from objects in a repository its command line names with `--git-dir` and
///  `--work-tree` gets the word pass,
///  and its conflict is resolved into a merge commit.
/// Why:
///   The pass runs at the top of the work tree,
/// where the invocation's own `--git-dir` does not reach and the tree holds no `.git`,
///  so without the repository the pass's own Git starts find nothing and the merge is refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = attemptedBehind(options, Route.Direct, ['merge', '--no-edit', 'topic'], []);
/// expect(outcome).toEqual({ kind: 'finished', code: 0 });
/// ```
#[test]
fn an_isolated_merge_in_a_repository_the_command_line_names_is_completed() {
    let parent: PathBuf = fixture("isolated-merge-named-repository");
    let (_, work_tree, options): (PathBuf, PathBuf, Vec<OsString>) =
        a_git_directory_beside_its_work_tree(parent.as_path(), "cfg");
    let outcome: IsolatedMerge = attempted_behind(
        options.clone(),
        Route::Direct,
        &["merge", "--no-edit", "topic"],
        &[],
    );
    the_isolated_merge_was_completed(&outcome, work_tree.as_path(), options.as_slice());
    remove(parent.as_path());
}

/// What:
///  The same merge in a linked worktree gets the word pass,
///  and the repository the pass names is that worktree's own Git directory rather than the common one.
/// Why:
///   A linked worktree keeps its own Git directory inside the common one (`<common>/worktrees/<name>`),
/// and a selection that named the common directory would pair this worktree with the main worktree's HEAD and index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const linked = aLinkedWorktreeWithAWordConflict(parent); const outcome = attempted(linked, Route.Direct, ['merge', '--no-edit', 'topic'], []);
/// expect(outcome.code).toBe(0);
/// ```
#[test]
fn an_isolated_merge_in_a_linked_worktree_is_completed() {
    let parent: PathBuf = fixture("isolated-merge-linked-worktree");
    let repo: PathBuf = repository(parent.as_path(), "repo");
    a_word_conflict_between_main_and_topic(repo.as_path(), &|arguments: &[&str]| {
        git(repo.as_path(), arguments);
    });
    let linked: PathBuf = parent.join("linked");
    git(
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "in-the-linked-worktree",
            linked.to_str().expect("a text path"),
            "main",
        ],
    );
    std::fs::write(linked.join("staged.txt"), b"another session's work\n").expect("staged file");
    git(linked.as_path(), &["add", "--", "staged.txt"]);
    let outcome: IsolatedMerge = attempted(
        linked.as_path(),
        Route::Direct,
        &["merge", "--no-edit", "topic"],
        &[],
    );
    the_isolated_merge_was_completed(&outcome, linked.as_path(), &[]);
    remove(parent.as_path());
}

/// A repository on `main` with registry packages `@s/a` and its dependent `@s/b`,
/// and the repository configuration enabling both version-bump policies.
fn version_rise_repository(name: &str) -> (PathBuf, PathBuf) {
    let parent: PathBuf = fixture(name);
    let repo: PathBuf = repository(parent.as_path(), "repo");
    std::fs::write(
        repo.join("monochromatic-git-policy-cli.config.jsonc"),
        b"{ \"policies\": { \"mono/changed-package-version-bump\": \"error\", \"mono/dependent-version-bump\": \"error\" } }\n",
    )
    .expect("config");
    let package_a: PathBuf = repo.join("package/module/a");
    std::fs::create_dir_all(package_a.join("src")).expect("a dirs");
    std::fs::write(
        package_a.join("package.json"),
        b"{\n  \"name\": \"@s/a\",\n  \"version\": \"1.0.0\",\n  \"files\": [\"src\"]\n}\n",
    )
    .expect("a manifest");
    std::fs::write(package_a.join("src/index.ts"), b"export const value = 1;\n").expect("a source");
    let package_b: PathBuf = repo.join("package/module/b");
    std::fs::create_dir_all(package_b.join("src")).expect("b dirs");
    std::fs::write(
        package_b.join("package.json"),
        b"{\n  \"name\": \"@s/b\",\n  \"version\": \"2.0.0\",\n  \"files\": [\"src\"],\n  \"dependencies\": { \"@s/a\": \"workspace:*\" }\n}\n",
    )
    .expect("b manifest");
    std::fs::write(package_b.join("src/index.ts"), b"export const b = 1;\n").expect("b source");
    std::fs::create_dir_all(repo.join("package/config/pnpr")).expect("config dir");
    std::fs::write(
        repo.join("package/config/pnpr/config.yaml"),
        concat!(
            "auth:\n  oidc:\n    - name: github\n      workloads:\n        - identity:\n            subject: 'repo:example/main'\n",
            "          registry: r\n          packages:\n            - '@s/a'\n            - '@s/b'\n\nweb:\n  enable: false\n"
        ),
    )
    .expect("registry config");
    git(repo.as_path(), &["add", "--all"]);
    git(
        repo.as_path(),
        &["commit", "--quiet", "--message=workspace"],
    );
    return (parent, repo);
}

/// A merge on `main` raises a changed package and its dependent,
/// and the merge commit and the worktree both carry the raised versions.
#[test]
fn a_merge_on_main_raises_a_changed_package_and_its_dependent() {
    let (parent, repo): (PathBuf, PathBuf) = version_rise_repository("version-rise-merge-main");
    git(repo.as_path(), &["checkout", "--quiet", "-b", "topic"]);
    std::fs::write(
        repo.join("package/module/a/src/index.ts"),
        b"export const value = 2;\n",
    )
    .expect("topic source");
    git(
        repo.as_path(),
        &["add", "--", "package/module/a/src/index.ts"],
    );
    git(repo.as_path(), &["commit", "--quiet", "--message=topic"]);
    git(repo.as_path(), &["checkout", "--quiet", "main"]);
    std::fs::write(repo.join("main.txt"), b"main\n").expect("main file");
    git(repo.as_path(), &["add", "--", "main.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=main"]);
    let outcome: IsolatedMerge = attempted(
        repo.as_path(),
        Route::Direct,
        &["merge", "--no-edit", "topic"],
        &[],
    );
    assert!(
        is_completed(&outcome),
        "the merge on main completes: {outcome:?}"
    );
    assert_eq!(
        git_text(
            repo.as_path(),
            &["show", "HEAD:package/module/a/package.json"]
        ),
        "{\n  \"name\": \"@s/a\",\n  \"version\": \"1.0.1\",\n  \"files\": [\"src\"]\n}"
    );
    assert_eq!(
        git_text(
            repo.as_path(),
            &["show", "HEAD:package/module/b/package.json"]
        ),
        "{\n  \"name\": \"@s/b\",\n  \"version\": \"2.0.1\",\n  \"files\": [\"src\"],\n  \"dependencies\": { \"@s/a\": \"workspace:*\" }\n}"
    );
    assert_eq!(
        std::fs::read_to_string(repo.join("package/module/a/package.json")).expect("worktree a"),
        "{\n  \"name\": \"@s/a\",\n  \"version\": \"1.0.1\",\n  \"files\": [\"src\"]\n}\n"
    );
    remove(parent.as_path());
}

/// A package `main` changed and raised after the branch point stays at its raised version when a branch that did not touch it merges into `main`.
/// The merge changes nothing of that package against its first parent,
/// so no version rises again.
#[test]
fn a_package_changed_on_main_does_not_rise_again_in_a_merge() {
    let (parent, repo): (PathBuf, PathBuf) =
        version_rise_repository("version-rise-merge-main-package");
    git(repo.as_path(), &["checkout", "--quiet", "-b", "topic"]);
    std::fs::write(repo.join("topic.txt"), b"topic\n").expect("topic file");
    git(repo.as_path(), &["add", "--", "topic.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=topic"]);
    git(repo.as_path(), &["checkout", "--quiet", "main"]);
    std::fs::write(
        repo.join("package/module/a/src/index.ts"),
        b"export const value = 2;\n",
    )
    .expect("main source");
    std::fs::write(
        repo.join("package/module/a/package.json"),
        b"{\n  \"name\": \"@s/a\",\n  \"version\": \"1.0.1\",\n  \"files\": [\"src\"]\n}\n",
    )
    .expect("main manifest");
    git(
        repo.as_path(),
        &[
            "add",
            "--",
            "package/module/a/src/index.ts",
            "package/module/a/package.json",
        ],
    );
    git(
        repo.as_path(),
        &["commit", "--quiet", "--message=main-package"],
    );
    let outcome: IsolatedMerge = attempted(
        repo.as_path(),
        Route::Direct,
        &["merge", "--no-edit", "topic"],
        &[],
    );
    assert!(
        is_completed(&outcome),
        "the merge on main completes: {outcome:?}"
    );
    assert_eq!(
        git_text(
            repo.as_path(),
            &["show", "HEAD:package/module/a/package.json"]
        ),
        "{\n  \"name\": \"@s/a\",\n  \"version\": \"1.0.1\",\n  \"files\": [\"src\"]\n}"
    );
    assert_eq!(
        git_text(
            repo.as_path(),
            &["show", "HEAD:package/module/b/package.json"]
        ),
        "{\n  \"name\": \"@s/b\",\n  \"version\": \"2.0.0\",\n  \"files\": [\"src\"],\n  \"dependencies\": { \"@s/a\": \"workspace:*\" }\n}"
    );
    remove(parent.as_path());
}

/// A merge off `main` leaves every version unchanged.
#[test]
fn a_merge_off_main_leaves_versions_unchanged() {
    let (parent, repo): (PathBuf, PathBuf) = version_rise_repository("version-rise-merge-feature");
    git(repo.as_path(), &["checkout", "--quiet", "-b", "topic"]);
    std::fs::write(
        repo.join("package/module/a/src/index.ts"),
        b"export const value = 2;\n",
    )
    .expect("topic source");
    git(
        repo.as_path(),
        &["add", "--", "package/module/a/src/index.ts"],
    );
    git(repo.as_path(), &["commit", "--quiet", "--message=topic"]);
    git(
        repo.as_path(),
        &["checkout", "--quiet", "-b", "feature", "main"],
    );
    std::fs::write(repo.join("feature.txt"), b"feature\n").expect("feature file");
    git(repo.as_path(), &["add", "--", "feature.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=feature"]);
    let outcome: IsolatedMerge = attempted(
        repo.as_path(),
        Route::Direct,
        &["merge", "--no-edit", "topic"],
        &[],
    );
    assert!(
        is_completed(&outcome),
        "the merge on feature completes: {outcome:?}"
    );
    assert_eq!(
        git_text(
            repo.as_path(),
            &["show", "HEAD:package/module/a/package.json"]
        ),
        "{\n  \"name\": \"@s/a\",\n  \"version\": \"1.0.0\",\n  \"files\": [\"src\"]\n}"
    );
    remove(parent.as_path());
}

/// A merge another command left half made,
/// which the next merge settles before it reads the checkout,
/// hands its push over there,
/// whatever becomes of the merge that settled it.
#[test]
fn a_dead_merge_settled_before_another_merge_has_its_push_handed_over() {
    let parent: PathBuf = fixture("merge-settled-before-another");
    let repo: PathBuf = repository(parent.as_path(), "repo");
    let remote: PathBuf = parent.join("remote.git");
    git(
        parent.as_path(),
        &["init", "--quiet", "--bare", remote.to_str().expect("UTF-8")],
    );
    git(
        repo.as_path(),
        &["remote", "add", "origin", remote.to_str().expect("UTF-8")],
    );
    let branch: String = git_text(repo.as_path(), &["symbolic-ref", "HEAD"]);
    git(
        repo.as_path(),
        &["push", "--quiet", "--set-upstream", "origin", "HEAD"],
    );
    let old_oid: String = git_text(repo.as_path(), &["rev-parse", "HEAD"]);
    let tree: String = git_text(repo.as_path(), &["rev-parse", "HEAD^{tree}"]);
    let new_oid: String = git_text(
        repo.as_path(),
        &[
            "commit-tree",
            tree.as_str(),
            "-p",
            old_oid.as_str(),
            "-m",
            "merged",
        ],
    );
    // A record whose owner has died, of a merge whose commit the branch already names.
    git(
        repo.as_path(),
        &["update-ref", branch.as_str(), new_oid.as_str()],
    );
    let mut owner = current_transaction_owner(
        "33333333-0000-4000-8000-000000000003",
        "2026-12-24T00:00:00.000Z",
    )
    .expect("owner");
    owner.owner_identity = String::from("linux:1");
    let git_dir: PathBuf = repo.join(".git");
    write_merge_intent(
        git_dir.as_path(),
        &MergeIntent {
            owner,
            repository_root: repo.clone(),
            target_ref: Some(branch.clone()),
            old_oid,
            new_oid: new_oid.clone(),
            side_ref: None,
            carried: None,
            typed_ref: None,
            saved_behind_index_lock: false,
            conflict_paths: None,
        },
    )
    .expect("the record");
    let prefix: Vec<OsString> = vec![OsString::from("-C"), repo.as_os_str().to_owned()];
    let _second: IsolatedMerge = attempted_behind_(
        Path::new(REAL_GIT),
        prefix,
        Route::Direct,
        &["merge", "--no-edit", "no-such-branch"],
        &[],
    );
    let pending: PathBuf = git_dir.join("monochromatic-git-policy-cli/work/pending");
    let queued: Vec<String> = std::fs::read_dir(pending).map_or_else(
        |_unmade| return Vec::new(),
        |listing| {
            return listing
                .flatten()
                .map(|entry| return entry.file_name().to_string_lossy().into_owned())
                .collect();
        },
    );
    assert!(
        queued
            .iter()
            .any(|name| return name.starts_with(&format!("push-{new_oid}"))),
        "the settled merge's push is queued: {queued:?}"
    );
    remove(parent.as_path());
}

/// The push a merge's branch owes is written although the worktree has another branch checked out,
/// which the hand-over that follows would decline.
#[test]
fn a_push_is_owed_for_a_branch_the_worktree_no_longer_has_checked_out() {
    let parent: PathBuf = fixture("merge-owed-branch-elsewhere");
    let repo: PathBuf = repository(parent.as_path(), "repo");
    let remote: PathBuf = parent.join("remote.git");
    git(
        parent.as_path(),
        &["init", "--quiet", "--bare", remote.to_str().expect("UTF-8")],
    );
    git(
        repo.as_path(),
        &["remote", "add", "origin", remote.to_str().expect("UTF-8")],
    );
    let branch: String = git_text(repo.as_path(), &["symbolic-ref", "HEAD"]);
    git(
        repo.as_path(),
        &["push", "--quiet", "--set-upstream", "origin", "HEAD"],
    );
    let old_oid: String = git_text(repo.as_path(), &["rev-parse", "HEAD"]);
    git(
        repo.as_path(),
        &["commit", "--quiet", "--allow-empty", "--message=merged"],
    );
    let new_oid: String = git_text(repo.as_path(), &["rev-parse", "HEAD"]);
    git(
        repo.as_path(),
        &["switch", "--quiet", "--create", "elsewhere"],
    );
    let git_dir: PathBuf = repo.join(".git");
    let intent: MergeIntent = MergeIntent {
        owner: current_transaction_owner(
            "44444444-0000-4000-8000-000000000004",
            "2026-12-24T00:00:00.000Z",
        )
        .expect("owner"),
        repository_root: repo.clone(),
        target_ref: Some(branch),
        old_oid,
        new_oid: new_oid.clone(),
        side_ref: None,
        carried: None,
        typed_ref: None,
        saved_behind_index_lock: false,
        conflict_paths: None,
    };
    owe_the_push_of_a_merge(&git_context(), git_dir.as_path(), &intent, new_oid.as_str())
        .expect("the push is queued");
    let queued: Vec<String> =
        std::fs::read_dir(git_dir.join("monochromatic-git-policy-cli/work/pending"))
            .expect("the queue")
            .flatten()
            .map(|entry| return entry.file_name().to_string_lossy().into_owned())
            .collect();
    assert!(
        queued
            .iter()
            .any(|name| return name.starts_with(&format!("push-{new_oid}"))),
        "{queued:?}"
    );
    remove(parent.as_path());
}

/// A repository where `main` raised `a.txt`'s first line and `topic`,
/// branched from the base,
/// raised its last line,
/// so a merge touches `a.txt` cleanly.
fn stale_landed_file_fixture(name: &str) -> (PathBuf, PathBuf, String, String) {
    let parent: PathBuf = fixture(name);
    let repo: PathBuf = repository(parent.as_path(), "repo");
    std::fs::write(repo.join("a.txt"), b"one\ntwo\nthree\n").expect("base file");
    git(repo.as_path(), &["add", "--", "a.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=base"]);
    let base: String = git_text(repo.as_path(), &["rev-parse", "HEAD"]);
    std::fs::write(repo.join("a.txt"), b"MAIN\ntwo\nthree\n").expect("main file");
    git(
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=main work"],
    );
    let main: String = git_text(repo.as_path(), &["rev-parse", "HEAD"]);
    git(
        repo.as_path(),
        &["switch", "--quiet", "--create", "topic", base.as_str()],
    );
    std::fs::write(repo.join("a.txt"), b"one\ntwo\nTOPIC\n").expect("topic file");
    git(
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=topic work"],
    );
    git(repo.as_path(), &["switch", "--quiet", "main"]);
    return (parent, repo, base, main);
}

/// Puts the checkout of `a.txt` back to the base bytes it held before the landed commit,
/// in both the worktree and the index,
/// while the branch stays at the landed commit.
fn leave_a_txt_at_the_base_bytes(
    repo: &Path,
    base: &str,
    base_bytes: &[u8],
) {
    let base_blob: String = git_text(repo, &["rev-parse", format!("{base}:a.txt").as_str()]);
    git(
        repo,
        &[
            "update-index",
            "--cacheinfo",
            format!("100644,{base_blob},a.txt").as_str(),
        ],
    );
    std::fs::write(repo.join("a.txt"), base_bytes).expect("base bytes in the worktree");
}

/// What:
///  A commit whose index update after it landed was cut off,
///  followed by a merge that touches the same path,
///  leaves no markers and puts the merge's content in the file and index.
/// Why:
///  The landed commit's old bytes are not a person's uncommitted edit,
///  and the merge must settle or ignore them rather than carry them into conflict markers.
#[test]
fn a_merge_after_a_cut_off_landing_settles_the_old_bytes_without_markers() {
    let (parent, repo, base, main): (PathBuf, PathBuf, String, String) =
        stale_landed_file_fixture("merge-after-cut-off-landing");
    leave_a_txt_at_the_base_bytes(repo.as_path(), base.as_str(), b"one\ntwo\nthree\n");
    let before_oid: String = git_text(
        repo.as_path(),
        &["rev-parse", format!("{base}:a.txt").as_str()],
    );
    let after_oid: String = git_text(
        repo.as_path(),
        &["rev-parse", format!("{main}:a.txt").as_str()],
    );
    let owed = crate::what_a_landed_commit_owes_the_index::the_record_of_an_owed_index_update::Owed {
        seq: 1,
        repository: repo.clone(),
        git_dir: repo.join(".git"),
        index: repo.join(".git/index"),
        reference: String::from("refs/heads/main"),
        old: base,
        new: main,
        paths: vec![b"a.txt".to_vec()],
        derived: false,
        corrections: vec![crate::reading_what_git_saved_on_disk::what_preparing_and_landing_a_commit_agree_on_and_when_it_was_captured::transaction_journal::CorrectionDebt {
            path: b"a.txt".to_vec(),
            git_mode: String::from("100644"),
            before_oid,
            after_oid,
        }],
    };
    assert!(
        crate::what_a_landed_commit_owes_the_index::owed_index_update::write(&owed).is_some(),
        "the owed record stands before the merge reads the checkout"
    );
    let outcome: IsolatedMerge = attempted(
        repo.as_path(),
        Route::Direct,
        &["merge", "--no-edit", "topic"],
        &[],
    );
    assert!(is_completed(&outcome), "the merge completed: {outcome:?}");
    let content: String = std::fs::read_to_string(repo.join("a.txt")).expect("the merged file");
    assert_eq!(
        content, "MAIN\ntwo\nTOPIC\n",
        "the merge's content, no markers"
    );
    assert!(
        !content.contains("<<<<<<<"),
        "no conflict markers: {content}"
    );
    let index: String = git_text(repo.as_path(), &["show", ":a.txt"]);
    assert_eq!(
        index, "MAIN\ntwo\nTOPIC",
        "the index holds the merge's content"
    );
    assert_eq!(
        git_text(repo.as_path(), &["status", "--porcelain=v1"]),
        "",
        "the checkout is clean"
    );
    remove(parent.as_path());
}

/// What:
///  A file set back to an earlier commit's bytes keeps them whole,
///  staged or not,
///  is named with that commit and both ways on,
///  and the merge lands with exit status 0:
///  when the branches went apart,
///  and when `--no-ff` asks for a merge commit Git would not need.
/// Why:
///  Conflict markers in a file nobody edited in this merge look like somebody's work.
#[test]
fn a_file_set_back_on_purpose_is_kept_whole_and_named() {
    let apart: (&str, bool, &[&str]) = ("apart", true, &["merge", "--no-edit", "topic"]);
    let no_ff: (&str, bool, &[&str]) =
        ("no-ff", false, &["merge", "--no-edit", "--no-ff", "topic"]);
    for (name, main_moves, words) in [apart, no_ff] {
        for staged in [true, false] {
            let parent: PathBuf = fixture(format!("merge-set-back-{name}-{staged}").as_str());
            let repo: PathBuf = repository(parent.as_path(), "repo");
            std::fs::write(repo.join("a.txt"), b"one\nD\nthree\n").expect("earlier");
            git(repo.as_path(), &["add", "--", "a.txt"]);
            git(repo.as_path(), &["commit", "--quiet", "--message=earlier"]);
            let earlier: String = git_text(repo.as_path(), &["rev-parse", "--short", "HEAD"]);
            std::fs::write(repo.join("a.txt"), b"one\nB\nthree\n").expect("head");
            git(
                repo.as_path(),
                &["commit", "--quiet", "--all", "--message=head"],
            );
            git(repo.as_path(), &["switch", "--quiet", "--create", "topic"]);
            std::fs::write(repo.join("a.txt"), b"one\nT\nthree\n").expect("topic");
            git(
                repo.as_path(),
                &["commit", "--quiet", "--all", "--message=topic"],
            );
            git(repo.as_path(), &["switch", "--quiet", "main"]);
            if main_moves {
                std::fs::write(repo.join("b.txt"), b"beside\n").expect("beside");
                git(repo.as_path(), &["add", "--", "b.txt"]);
                git(repo.as_path(), &["commit", "--quiet", "--message=beside"]);
            }
            std::fs::write(repo.join("a.txt"), b"one\nD\nthree\n").expect("set back");
            if staged {
                git(repo.as_path(), &["add", "--", "a.txt"]);
            }
            let outcome: IsolatedMerge = attempted(repo.as_path(), Route::Direct, words, &[]);
            let IsolatedMerge::Finished {
                code,
                stderr,
                ..
            } = &outcome
            else {
                panic!("{name}, staged {staged}: the merge was not completed: {outcome:?}");
            };
            assert_eq!(*code, 0, "{name}, staged {staged}: {stderr}");
            assert!(
                stderr.contains("a.txt") && stderr.contains(earlier.as_str()),
                "{name}, staged {staged}: names the file and the commit: {stderr}"
            );
            assert!(
                stderr.contains("takes the merged content") && stderr.contains("keeps this one"),
                "{name}, staged {staged}: names both ways: {stderr}"
            );
            assert_eq!(
                std::fs::read(repo.join("a.txt")).expect("the file"),
                b"one\nD\nthree\n",
                "{name}, staged {staged}: every byte is kept"
            );
            assert_eq!(
                git_text(repo.as_path(), &["show", "HEAD:a.txt"]),
                "one\nT\nthree",
                "{name}, staged {staged}: the merge's version is in the branch"
            );
            remove(parent.as_path());
        }
    }
}

/// What:
///  A real edit of a person on the path the merge touches still gets its conflict markers.
/// Why:
///  The stale-branch guard must not swallow an edit whose bytes are not an earlier commit's content.
#[test]
fn a_real_person_edit_still_gets_its_conflict_markers() {
    let (parent, repo, _base, _main): (PathBuf, PathBuf, String, String) =
        stale_landed_file_fixture("merge-person-edit-markers");
    std::fs::write(repo.join("a.txt"), b"one\ntwo\nPERSON\n").expect("person edit");
    let outcome: IsolatedMerge = attempted(
        repo.as_path(),
        Route::Direct,
        &["merge", "--no-edit", "topic"],
        &[],
    );
    assert!(is_completed(&outcome), "the merge completed: {outcome:?}");
    let content: String = std::fs::read_to_string(repo.join("a.txt")).expect("the merged file");
    assert!(
        content.contains("<<<<<<<")
            && content.contains("your changes")
            && content.contains("the merge"),
        "the person's edit keeps both sides between markers: {content}"
    );
    assert!(
        content.contains("PERSON"),
        "the person's bytes are kept: {content}"
    );
    remove(parent.as_path());
}

/// A merge with no path whose bytes are an earlier commit's runs no trial merge first:
/// one `merge-tree` start,
/// as before.
#[test]
fn a_merge_without_a_stale_path_starts_merge_tree_once() {
    let (parent, repo): (PathBuf, PathBuf) = diverged_with_staged_work("merge-no-stale-trial");
    let log: PathBuf = parent.join("starts.log");
    let shim: PathBuf = parent.join("recording-git");
    let script: String = format!(
        "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{}'\nexec /usr/bin/git \"$@\"\n",
        log.display()
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable(shim.as_path(), script.as_bytes());
    let outcome: IsolatedMerge = attempted_with(
        shim.as_path(),
        repo.as_path(),
        Route::Direct,
        &["merge", "--no-edit", "feature"],
        &[],
    );
    assert!(is_completed(&outcome), "the merge completed: {outcome:?}");
    let starts: Vec<String> =
        crate::the_real_git_and_the_stand_ins_a_control_starts::recording_git::recorded_starts(
            log.as_path(),
        );
    let trees: Vec<&String> = starts
        .iter()
        .filter(|start| return start.contains("merge-tree"))
        .collect();
    assert_eq!(trees.len(), 1, "one merge-tree start: {trees:?}");
    remove(parent.as_path());
}

/// The paths in which two commits differ,
/// sorted.
fn paths_between(
    repo: &std::path::Path,
    from: &str,
    to: &str,
) -> Vec<String> {
    let listed: std::process::Output = git(
        repo,
        &[
            "diff-tree",
            "-r",
            "--name-only",
            "-z",
            "--no-renames",
            from,
            to,
        ],
    );
    let mut paths: Vec<String> = listed
        .stdout
        .split(|byte| return *byte == 0)
        .filter(|path| return !path.is_empty())
        .map(|path| return String::from_utf8(path.to_vec()).expect("text path"))
        .collect();
    paths.sort();
    return paths;
}

/// What:
///  A merge beside many files outside it asks every status and ignored-path question
///  only about the merge's own paths,
///  once before the merge tree and once after it.
/// Why:
///  A merge in a worktree of tens of thousands of files spent minutes in a whole-worktree status,
///  and a narrowed question must still ask both readings about the paths it writes.
#[test]
fn a_merge_asks_git_only_about_the_paths_it_writes_before_and_after() {
    let parent: PathBuf = fixture("merge-asks-only-merge-paths");
    let repo: PathBuf = repository(parent.as_path(), "repo");
    let mut outside: Vec<String> = Vec::new();
    for index in 0..200 {
        outside.push(format!("outside-{index:03}.txt"));
    }
    for name in &outside {
        std::fs::write(repo.join(name), b"outside the merge\n").expect("outside file");
    }
    std::fs::write(repo.join("touched.txt"), b"base\n").expect("touched file");
    std::fs::write(repo.join("other.txt"), b"other base\n").expect("other file");
    let mut base_add: Vec<String> = vec![String::from("add"), String::from("--")];
    base_add.extend(outside.iter().cloned());
    base_add.push(String::from("touched.txt"));
    base_add.push(String::from("other.txt"));
    git(repo.as_path(), base_add.as_slice());
    git(repo.as_path(), &["commit", "--quiet", "--message=base"]);
    git(
        repo.as_path(),
        &["switch", "--quiet", "--create", "feature"],
    );
    std::fs::write(repo.join("touched.txt"), b"feature\n").expect("feature edit");
    std::fs::write(repo.join("new-file.txt"), b"new by feature\n").expect("feature file");
    git(
        repo.as_path(),
        &["add", "--", "touched.txt", "new-file.txt"],
    );
    git(repo.as_path(), &["commit", "--quiet", "--message=feature"]);
    git(repo.as_path(), &["switch", "--quiet", "main"]);
    std::fs::write(repo.join("other.txt"), b"main edit\n").expect("main edit");
    git(repo.as_path(), &["add", "--", "other.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=main"]);
    // Before the merge is worked out its paths are every difference of the two branches, after it only what it changes here.
    let expected: [Vec<String>; 2] = [
        paths_between(repo.as_path(), "HEAD", "feature"),
        paths_between(repo.as_path(), "feature~1", "feature"),
    ];
    let (recording, log): (
        crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext,
        PathBuf,
    ) = crate::the_real_git_and_the_stand_ins_a_control_starts::recording_git::recording_context(parent.as_path());
    let environment = crate::reading_what_git_saved_on_disk::finding_the_git_folders::the_switch_that_turns_the_answers_off::switch_off();
    let outcome: IsolatedMerge = attempted_with(
        recording.real_git.as_path(),
        repo.as_path(),
        Route::Direct,
        &["merge", "--no-ff", "--no-edit", "feature"],
        environment.as_slice(),
    );
    assert!(is_completed(&outcome), "the merge completed: {outcome:?}");
    let starts: Vec<String> =
        crate::the_real_git_and_the_stand_ins_a_control_starts::recording_git::recorded_starts(
            log.as_path(),
        );
    let mut status: Vec<String> = Vec::new();
    let mut ignored: Vec<String> = Vec::new();
    for start in &starts {
        let words: Vec<&str> = start.split_whitespace().collect();
        if words.contains(&"status") && words.contains(&"--porcelain=v1") {
            status.push(start.clone());
            continue;
        }
        if words.contains(&"ls-files") && words.contains(&"--ignored") {
            ignored.push(start.clone());
        }
    }
    assert_eq!(
        status.len(),
        2,
        "one status reading before the merge tree and one after: {status:?}"
    );
    for (start, paths) in status.iter().zip(&expected) {
        let words: Vec<&str> = start.split_whitespace().collect();
        assert!(
            words.contains(&"--literal-pathspecs"),
            "the status reading names literal pathspecs: {start}"
        );
        let Some(at) = words.iter().position(|word| return *word == "--") else {
            panic!("the status reading names its paths after `--`: {start}");
        };
        let mut asked: Vec<String> = words[at + 1..]
            .iter()
            .map(|word| return (*word).to_owned())
            .collect();
        asked.sort();
        assert_eq!(
            &asked, paths,
            "the status reading named only the merge's paths: {start}"
        );
        assert!(
            !asked.iter().any(|path| return path.starts_with("outside-")),
            "no file outside the merge was named: {asked:?}"
        );
    }
    assert_eq!(
        ignored.len(),
        2,
        "one ignored-files reading before the merge tree and one after: {ignored:?}"
    );
    for (start, paths) in ignored.iter().zip(&expected) {
        let words: Vec<&str> = start.split_whitespace().collect();
        let Some(at) = words.iter().position(|word| return *word == "--") else {
            panic!("the ignored reading names its paths after `--`: {start}");
        };
        let mut asked: Vec<String> = words[at + 1..]
            .iter()
            .map(|word| {
                return word
                    .strip_prefix(":(top,literal)")
                    .unwrap_or(word)
                    .to_owned();
            })
            .collect();
        asked.sort();
        assert_eq!(
            &asked, paths,
            "the ignored reading named only the merge's paths: {start}"
        );
    }
    remove(parent.as_path());
}

/// A repository where the merge adds `newdir/child.txt` while the person has a file at `newdir`,
/// ignored or untracked.
fn a_merge_over_a_file_where_it_needs_a_directory(
    name: &str,
    ignored: bool,
) -> (PathBuf, PathBuf) {
    let parent: PathBuf = fixture(name);
    let repo: PathBuf = repository(parent.as_path(), "repo");
    if ignored {
        std::fs::write(repo.join(".gitignore"), b"newdir\n").expect("ignore rule");
        git(repo.as_path(), &["add", "--", ".gitignore"]);
    }
    std::fs::write(repo.join("base.txt"), b"base\n").expect("base file");
    git(repo.as_path(), &["add", "--", "base.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=base"]);
    git(
        repo.as_path(),
        &["switch", "--quiet", "--create", "feature"],
    );
    std::fs::create_dir(repo.join("newdir")).expect("newdir folder");
    std::fs::write(repo.join("newdir/child.txt"), b"feature child\n").expect("child file");
    git(
        repo.as_path(),
        &["add", "--force", "--", "newdir/child.txt"],
    );
    git(repo.as_path(), &["commit", "--quiet", "--message=feature"]);
    git(repo.as_path(), &["switch", "--quiet", "main"]);
    std::fs::write(repo.join("base.txt"), b"main\n").expect("main edit");
    git(repo.as_path(), &["add", "--", "base.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=main"]);
    std::fs::write(repo.join("newdir"), b"person file\n").expect("person file");
    return (parent, repo);
}

/// What:
///  A file standing where the merge needs a parent folder stops the merge,
///  kept byte for byte whether the ignore rules cover it or not.
/// Why:
///   Git replaces a file standing at a parent path with the directory it writes,
/// and the merge's diff names only the path below it,
/// so a lookup that asked only for the merge's own paths would lose the file.
#[test]
fn a_file_where_the_merge_needs_a_parent_folder_stops_the_merge_and_is_kept() {
    for ignored in [false, true] {
        let name: &str = if ignored {
            "merge-parent-file-ignored"
        } else {
            "merge-parent-file-untracked"
        };
        let (parent, repo): (PathBuf, PathBuf) =
            a_merge_over_a_file_where_it_needs_a_directory(name, ignored);
        let outcome: IsolatedMerge = attempted(
            repo.as_path(),
            Route::Direct,
            &["merge", "--no-edit", "feature"],
            &[],
        );
        assert!(
            !is_completed(&outcome),
            "ignored={ignored}: the merge is stopped: {outcome:?}"
        );
        assert_eq!(
            std::fs::read(repo.join("newdir")).expect("person file kept"),
            b"person file\n",
            "ignored={ignored}: the person's file is byte for byte"
        );
        assert!(
            !repo.join("newdir/child.txt").exists(),
            "ignored={ignored}: nothing of the merge was written"
        );
        remove(parent.as_path());
    }
}
