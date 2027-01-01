//! What:
//!  Every command form that can discard uncommitted state,
//! through the built executable:
//! rejected in the main worktree,
//! rejected in a dirty linked worktree,
//! allowed in a clean one,
//! and allowed anywhere with the hatch.
//! Why:
//!  The policy exists because such a command once removed staged renames without any record.
//! The controls also prove that each documented way forward (the hatch,
//! a clean linked worktree) really runs the command.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // spawnSync(wrapper, ['restore', '--', 'tracked.txt'], { cwd: repo }).status === 1
//! ```

use super::commit::run_commit;
use super::support::{
    stub_manual_viewer,
    wrapped,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable;
use crate::support_fixture_directories::in_a_fixture_root_taking_any_name;
use crate::support_fixture_directories::{
    fixture,
    remove,
    set_chromapm_cache_folders,
};
use crate::support_fixture_service::Fixture;
use crate::support_observation::{
    Observed,
    observe,
    observe_raw,
};
use crate::support_program_names_and_time_bound::REAL_GIT;
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    porcelain,
    repository,
    run_direct,
    run_wrapped,
    stderr_of,
};
use git_policy_cli::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::the_guarded_commands::GuardedCommand;
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::an_engine_failure_exit_code::ENGINE_FAILURE_EXIT_CODE;
use git_policy_cli::understanding_the_git_command_you_typed::spellings_that_switch_the_wrapper_off::escape_hatch_spellings::WORKTREE_ENFORCEMENT_ESCAPE_HATCH;
use std::ffi::OsStr;
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};
use std::process::Output;

/// A repository with one tracked file edited,
/// and a second branch `topic`.
fn dirty_repository(fixture: &Fixture) -> PathBuf {
    let repo: PathBuf = repository(fixture, OsStr::new("repo"));
    std::fs::write(repo.join("tracked.txt"), b"one\n").expect("tracked file");
    git(fixture, repo.as_path(), &["add", "--", "tracked.txt"]);
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=tracked"],
    );
    git(fixture, repo.as_path(), &["branch", "topic"]);
    std::fs::write(repo.join("tracked.txt"), b"two\n").expect("edit");
    return repo;
}

/// Whether the wrapper itself rejected the command.
fn rejected_by_policy(observed: &Observed) -> bool {
    return observed.code == Some(1)
        && stderr_of(observed).contains("\"policyId\":\"linked-worktree-only\"");
}

/// Every form that overwrites or deletes is rejected in the main worktree and changes nothing.
///  This fixture's main worktree holds a tracked edit,
///  so the widest status of a form lists something;
///  a `git checkout` that overwrites runs in a main worktree whose status lists nothing
///  (`a_checkout_that_overwrites_runs_in_a_main_worktree_that_lists_nothing`).
///  The abort and skip forms are not among them:
///  the owner decided on 2026-11-13 ("Same rule everywhere") that they are judged by the work they would
///  discard in the main worktree as in a linked one,
/// and the two outcomes have their own controls in
///  `abort_during_an_operation` (`an_abort_in_the_main_worktree_runs_when_it_discards_nothing`,
///  `an_abort_in_the_main_worktree_refuses_a_hand_resolution`).
#[test]
fn every_discarding_form_is_rejected_in_the_main_worktree() {
    let fixture: Fixture = fixture("discard-main");
    let repo: PathBuf = dirty_repository(&fixture);
    let before: String = porcelain(&fixture, repo.as_path());
    for arguments in [
        vec!["restore", "--", "tracked.txt"],
        vec!["restore", "--staged", "tracked.txt"],
        vec!["checkout", "--", "tracked.txt"],
        vec!["checkout", "-f"],
        vec!["checkout", "topic"],
        vec!["switch", "--discard-changes", "topic"],
        vec!["switch", "topic"],
        vec!["reset"],
        vec!["reset", "--mixed", "HEAD"],
        vec!["rm", "-f", "tracked.txt"],
        vec!["mv", "--force", "tracked.txt", "moved.txt"],
        vec!["checkout-index", "-f", "-a"],
        vec!["read-tree", "--reset", "HEAD"],
        vec!["read-tree", "-m", "-u", "HEAD"],
        vec!["read-tree", "HEAD"],
        vec!["read-tree", "--empty"],
    ] {
        let observed: Observed = run_wrapped(&fixture, repo.as_path(), arguments.as_slice());
        assert!(
            rejected_by_policy(&observed),
            "{arguments:?}: {}",
            stderr_of(&observed)
        );
    }
    assert_eq!(porcelain(&fixture, repo.as_path()), before);
    assert_eq!(
        std::fs::read(repo.join("tracked.txt")).expect("tracked file"),
        b"two\n"
    );
    remove(&fixture);
}

/// A repository whose status lists nothing:
///  an ignore rule and one tracked file,
///  committed,
///  and a second branch `topic` to move to.
fn clean_repository(fixture: &Fixture) -> PathBuf {
    let repo: PathBuf = repository(fixture, OsStr::new("repo"));
    std::fs::write(repo.join(".gitignore"), b".env\n").expect("ignore rule");
    std::fs::write(repo.join("tracked.txt"), b"one\n").expect("tracked file");
    git(
        fixture,
        repo.as_path(),
        &["add", "--", ".gitignore", "tracked.txt"],
    );
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=tracked"],
    );
    git(fixture, repo.as_path(), &["branch", "topic"]);
    return repo;
}

/// The two forms a forced or path checkout is typed as,
///  refused in the state the caller built,
///  with nothing changed.
fn both_checkout_forms_are_refused(
    fixture: &Fixture,
    repo: &std::path::Path,
    state: &str,
) {
    let before: String = porcelain(fixture, repo);
    for arguments in [
        vec!["checkout", "--force", "--quiet", "topic"],
        vec!["checkout", "--quiet", "--", "tracked.txt"],
    ] {
        let observed: Observed = run_wrapped(fixture, repo, arguments.as_slice());
        assert_eq!(
            observed.code,
            Some(1),
            "{arguments:?} with {state}: {}",
            stderr_of(&observed)
        );
        assert!(
            rejected_by_policy(&observed),
            "{arguments:?} with {state}: {}",
            stderr_of(&observed)
        );
        assert!(
            stderr_of(&observed).contains("is rejected in the main git worktree"),
            "{arguments:?} with {state}: {}",
            stderr_of(&observed)
        );
    }
    assert_eq!(
        porcelain(fixture, repo),
        before,
        "nothing changed with {state}"
    );
}

/// What:
///  A `git checkout` that overwrites runs in a main worktree whose status lists nothing,
///  and the refusal stands there the moment that status lists anything,
///  whether that is a tracked edit,
///  an untracked file or an ignored file.
/// Why:
///  The refusal protects a person's edits,
/// and a tree that lists nothing holds none;
///  the ignored file is the one only the widest status asks about,
///  and the owner decided on 2026-12-02 that the tree's status is read with untracked and ignored files listed;
///  issue 6790 reports the refusal this ends.
#[test]
fn a_checkout_that_overwrites_runs_in_a_main_worktree_that_lists_nothing() {
    let fixture: Fixture = fixture("discard-empty-main");
    let repo: PathBuf = clean_repository(&fixture);
    for arguments in [
        vec!["checkout", "--force", "--quiet", "topic"],
        vec!["checkout", "--quiet", "--", "tracked.txt"],
    ] {
        let observed: Observed = run_wrapped(&fixture, repo.as_path(), arguments.as_slice());
        assert_eq!(
            observed.code,
            Some(0),
            "{arguments:?} in a main worktree that lists nothing: {}",
            stderr_of(&observed)
        );
    }
    assert_eq!(porcelain(&fixture, repo.as_path()), "");
    // A tracked edit is work this form would overwrite.
    std::fs::write(repo.join("tracked.txt"), b"two\n").expect("edit");
    both_checkout_forms_are_refused(&fixture, repo.as_path(), "a tracked edit");
    git(
        &fixture,
        repo.as_path(),
        &["checkout", "--quiet", "--", "tracked.txt"],
    );
    assert_eq!(porcelain(&fixture, repo.as_path()), "");
    // An untracked file is work no form of this policy would replace, and it still stands the refusal.
    std::fs::write(repo.join("untracked.txt"), b"mine\n").expect("untracked file");
    both_checkout_forms_are_refused(&fixture, repo.as_path(), "an untracked file");
    std::fs::remove_file(repo.join("untracked.txt")).expect("drop the untracked file");
    // An ignored file is the entry only the widest status lists, and the refusal stands on it too.
    std::fs::write(repo.join(".env"), b"SECRET=1\n").expect("ignored file");
    assert_eq!(
        porcelain(&fixture, repo.as_path()),
        "",
        "an ignored file is not in the porcelain status"
    );
    both_checkout_forms_are_refused(&fixture, repo.as_path(), "only an ignored file");
    remove(&fixture);
}

/// What:
///  The shape issue 6790 reports,
///  with real Git:
///  a source repository is cloned,
///  and the forced checkout of a commit in that fresh clone runs.
/// Why:
///  `makepkg` clones its source and forces the pinned commit out in that clone,
///  which is a main worktree of its own and holds none of the person's work;
///  the refusal ended the build with `Failure while creating working copy of opensnitch git repo`
///  (issue 6790).
#[test]
fn a_forced_checkout_of_a_commit_in_a_fresh_clone_runs() {
    let fixture: Fixture = fixture("discard-fresh-clone");
    let source: PathBuf = repository(&fixture, OsStr::new("source"));
    std::fs::write(source.join("tracked.txt"), b"one\n").expect("tracked file");
    git(&fixture, source.as_path(), &["add", "--", "tracked.txt"]);
    git(
        &fixture,
        source.as_path(),
        &["commit", "--quiet", "--message=one"],
    );
    let pinned: String =
        String::from_utf8_lossy(&git(&fixture, source.as_path(), &["rev-parse", "HEAD"]).stdout)
            .trim()
            .to_string();
    std::fs::write(source.join("tracked.txt"), b"two\n").expect("later content");
    git(
        &fixture,
        source.as_path(),
        &["commit", "--quiet", "--all", "--message=two"],
    );
    // The build tool's own source folder, and the clone it makes there seconds before its checkout.
    let sources: PathBuf = fixture.root.join("src");
    std::fs::create_dir(&sources).expect("the build tool's source folder");
    let source_text: &str = source.to_str().expect("fixture paths are UTF-8");
    git(
        &fixture,
        sources.as_path(),
        &["clone", "--quiet", source_text, "opensnitch"],
    );
    let clone: PathBuf = sources.join("opensnitch");
    let observed: Observed = run_wrapped(
        &fixture,
        clone.as_path(),
        &["checkout", "--force", "--quiet", pinned.as_str()],
    );
    assert_eq!(
        observed.code,
        Some(0),
        "the forced checkout of a commit in a fresh clone: {}",
        stderr_of(&observed)
    );
    let head: Output = git(&fixture, clone.as_path(), &["rev-parse", "HEAD"]);
    assert_eq!(String::from_utf8_lossy(&head.stdout).trim(), pinned);
    assert_eq!(
        std::fs::read(clone.join("tracked.txt")).expect("tracked file"),
        b"one\n"
    );
    remove(&fixture);
}

/// The invocations that carry the hatch for one guarded form,
/// each written as the caller types it after `git`.
/// A `match` must name every variant,
/// so a new form stops compilation here until it has a hatch invocation.
fn hatch_invocations(command: GuardedCommand) -> Vec<Vec<&'static str>> {
    return match command {
        GuardedCommand::Stash => vec![vec!["stash", WORKTREE_ENFORCEMENT_ESCAPE_HATCH]],
        GuardedCommand::StashDrop => vec![vec!["stash", WORKTREE_ENFORCEMENT_ESCAPE_HATCH, "drop"]],
        GuardedCommand::Clean => vec![vec!["clean", WORKTREE_ENFORCEMENT_ESCAPE_HATCH, "-f", "-d"]],
        GuardedCommand::CleanIgnored => vec![vec![
            "clean",
            WORKTREE_ENFORCEMENT_ESCAPE_HATCH,
            "-f",
            "-d",
            "-x",
        ]],
        GuardedCommand::CleanIgnoredOnly => {
            vec![vec!["clean", WORKTREE_ENFORCEMENT_ESCAPE_HATCH, "-f", "-X"]]
        }
        GuardedCommand::ResetHard => {
            vec![vec!["reset", WORKTREE_ENFORCEMENT_ESCAPE_HATCH, "--hard"]]
        }
        GuardedCommand::ResetMixed => {
            vec![vec!["reset", WORKTREE_ENFORCEMENT_ESCAPE_HATCH, "--quiet"]]
        }
        GuardedCommand::RestoreStaged => vec![vec![
            "restore",
            WORKTREE_ENFORCEMENT_ESCAPE_HATCH,
            "--staged",
            "tracked.txt",
        ]],
        GuardedCommand::RestoreWorktree => vec![vec![
            "restore",
            WORKTREE_ENFORCEMENT_ESCAPE_HATCH,
            "--",
            "tracked.txt",
        ]],
        GuardedCommand::CheckoutPaths => vec![vec![
            "checkout",
            WORKTREE_ENFORCEMENT_ESCAPE_HATCH,
            "--",
            "tracked.txt",
        ]],
        GuardedCommand::CheckoutMove => {
            vec![vec!["checkout", WORKTREE_ENFORCEMENT_ESCAPE_HATCH, "topic"]]
        }
        GuardedCommand::SwitchForce => vec![vec![
            "switch",
            WORKTREE_ENFORCEMENT_ESCAPE_HATCH,
            "--discard-changes",
            "topic",
        ]],
        GuardedCommand::SwitchMove => {
            vec![vec!["switch", WORKTREE_ENFORCEMENT_ESCAPE_HATCH, "topic"]]
        }
        GuardedCommand::Remove => vec![vec![
            "rm",
            WORKTREE_ENFORCEMENT_ESCAPE_HATCH,
            "-f",
            "--quiet",
            "tracked.txt",
        ]],
        GuardedCommand::Move => vec![vec![
            "mv",
            WORKTREE_ENFORCEMENT_ESCAPE_HATCH,
            "-f",
            "missing.txt",
            "other.txt",
        ]],
        GuardedCommand::CheckoutIndex => vec![vec![
            "checkout-index",
            WORKTREE_ENFORCEMENT_ESCAPE_HATCH,
            "-f",
            "-a",
        ]],
        GuardedCommand::ReadTree => vec![
            vec![
                "read-tree",
                WORKTREE_ENFORCEMENT_ESCAPE_HATCH,
                "--reset",
                "HEAD",
            ],
            vec![
                "read-tree",
                WORKTREE_ENFORCEMENT_ESCAPE_HATCH,
                "-m",
                "-u",
                "HEAD",
            ],
        ],
        GuardedCommand::AbortMerge => {
            vec![vec!["merge", WORKTREE_ENFORCEMENT_ESCAPE_HATCH, "--abort"]]
        }
        GuardedCommand::AbortRebase => {
            vec![vec!["rebase", WORKTREE_ENFORCEMENT_ESCAPE_HATCH, "--abort"]]
        }
        GuardedCommand::AbortPick => vec![
            vec!["cherry-pick", WORKTREE_ENFORCEMENT_ESCAPE_HATCH, "--abort"],
            vec!["revert", WORKTREE_ENFORCEMENT_ESCAPE_HATCH, "--abort"],
        ],
        GuardedCommand::AbortAm => vec![vec!["am", WORKTREE_ENFORCEMENT_ESCAPE_HATCH, "--abort"]],
        GuardedCommand::SkipRebase => {
            vec![vec!["rebase", WORKTREE_ENFORCEMENT_ESCAPE_HATCH, "--skip"]]
        }
        GuardedCommand::SkipPick => vec![
            vec!["cherry-pick", WORKTREE_ENFORCEMENT_ESCAPE_HATCH, "--skip"],
            vec!["revert", WORKTREE_ENFORCEMENT_ESCAPE_HATCH, "--skip"],
        ],
        GuardedCommand::SkipAm => vec![vec!["am", WORKTREE_ENFORCEMENT_ESCAPE_HATCH, "--skip"]],
    };
}

/// The hatch directly after the subcommand runs every guarded form the policy knows:
/// the wrapper's own rejection is what each of them loses,
/// and no form's hatch token reaches Git,
/// which then answers for itself.
#[test]
fn the_hatch_after_the_subcommand_runs_each_form() {
    let fixture: Fixture = fixture("discard-hatch");
    let repo: PathBuf = dirty_repository(&fixture);
    for &command in GuardedCommand::ALL {
        for arguments in hatch_invocations(command) {
            let observed: Observed = run_wrapped(&fixture, repo.as_path(), arguments.as_slice());
            assert!(
                !rejected_by_policy(&observed),
                "{command:?} {arguments:?}: {}",
                stderr_of(&observed)
            );
            assert!(
                !stderr_of(&observed).contains(WORKTREE_ENFORCEMENT_ESCAPE_HATCH),
                "{command:?} {arguments:?} leaked the hatch to Git: {}",
                stderr_of(&observed)
            );
        }
    }
    remove(&fixture);
}

/// A clean linked worktree runs the forms;
/// a dirty one rejects them;
/// a lone branch switch needs a clean tree.
#[test]
fn a_linked_worktree_runs_the_forms_only_while_clean() {
    let fixture: Fixture = fixture("discard-linked");
    let repo: PathBuf = dirty_repository(&fixture);
    git(&fixture, repo.as_path(), &["checkout", "--", "tracked.txt"]);
    let linked: PathBuf = fixture.root.join("linked");
    git(
        &fixture,
        repo.as_path(),
        &["worktree", "add", "--quiet", "-b", "side", "../linked"],
    );
    for arguments in [
        vec!["restore", "--staged", "tracked.txt"],
        vec!["switch", "topic"],
        vec!["stash"],
        vec!["reset"],
    ] {
        let observed: Observed = run_wrapped(&fixture, linked.as_path(), arguments.as_slice());
        assert!(
            !rejected_by_policy(&observed),
            "{arguments:?} in a clean linked worktree: {}",
            stderr_of(&observed)
        );
    }
    std::fs::write(linked.join("tracked.txt"), b"three\n").expect("edit in the linked worktree");
    for arguments in [
        vec!["restore", "--", "tracked.txt"],
        vec!["checkout", "--", "tracked.txt"],
        vec!["switch", "side"],
        vec!["checkout", "side"],
        vec!["stash"],
        vec!["reset", "--hard"],
    ] {
        let observed: Observed = run_wrapped(&fixture, linked.as_path(), arguments.as_slice());
        assert!(
            rejected_by_policy(&observed),
            "{arguments:?} in a dirty linked worktree: {}",
            stderr_of(&observed)
        );
    }
    assert_eq!(
        std::fs::read(linked.join("tracked.txt")).expect("tracked file"),
        b"three\n"
    );
    // The documented way forward: commit the work with explicit paths, after which the worktree is clean again.
    // A commit is the one command here that is not a single Git command: the wrapper lands it through its
    // transaction (40 Git process starts and 36 sync calls, 0.15 to 0.45 s with no extra load, against 4 ms for
    // direct Git), so it runs under the commit bound; the other 11 wrapped commands of this test took at most
    // 0.05 s each.
    let committed: Observed = run_commit(
        &fixture,
        linked.as_path(),
        &["commit", "--quiet", "--message=work", "--", "tracked.txt"],
    );
    assert_eq!(committed.code, Some(0), "{}", stderr_of(&committed));
    assert_eq!(porcelain(&fixture, linked.as_path()), "");
    let switched: Observed = run_wrapped(&fixture, linked.as_path(), &["switch", "topic"]);
    assert!(!rejected_by_policy(&switched), "{}", stderr_of(&switched));
    remove(&fixture);
}

/// Reading forms stay available everywhere.
#[test]
fn reading_forms_are_never_rejected() {
    let fixture: Fixture = fixture("discard-reading");
    stub_manual_viewer(&fixture);
    let repo: PathBuf = dirty_repository(&fixture);
    // The manual page is Git's work, not the wrapper's, so a stub stands in for `man`; the marker proves Git
    // received the `--help` the wrapper forwarded and took its manual-page path.
    let help: Observed = run_wrapped(&fixture, repo.as_path(), &["restore", "--help"]);
    assert!(!rejected_by_policy(&help), "{}", stderr_of(&help));
    assert_eq!(help.code, Some(0), "{}", stderr_of(&help));
    assert_eq!(
        String::from_utf8_lossy(&help.stdout),
        "manual page requested: git-restore\n"
    );
    for arguments in [
        vec!["stash", "list"],
        vec!["status"],
        vec!["diff"],
        vec!["reset", "--soft", "HEAD"],
        vec!["checkout"],
        vec!["clean", "-n"],
        vec!["read-tree", "-n", "-m", "-u", "HEAD"],
    ] {
        let observed: Observed = run_wrapped(&fixture, repo.as_path(), arguments.as_slice());
        assert!(
            !rejected_by_policy(&observed),
            "{arguments:?}: {}",
            stderr_of(&observed)
        );
    }
    remove(&fixture);
}

/// Run one wrapped command in the main worktree and require that it succeeded.
fn runs(
    fixture: &Fixture,
    repo: &std::path::Path,
    arguments: &[&str],
) -> Observed {
    let observed: Observed = run_wrapped(fixture, repo, arguments);
    assert_eq!(
        observed.code,
        Some(0),
        "{arguments:?}: {}",
        stderr_of(&observed)
    );
    return observed;
}

/// Run one wrapped commit in the main worktree under the commit bound and require that it succeeded.
fn runs_commit(
    fixture: &Fixture,
    repo: &std::path::Path,
    arguments: &[&str],
) -> Observed {
    let observed: Observed = run_commit(fixture, repo, arguments);
    assert_eq!(
        observed.code,
        Some(0),
        "{arguments:?}: {}",
        stderr_of(&observed)
    );
    return observed;
}

/// Every alternative a rejection text names runs in the main worktree,
/// so no normal workflow lacks a way forward.
#[test]
fn every_named_alternative_runs_in_the_main_worktree() {
    let fixture: Fixture = fixture("discard-alternatives");
    let repo: PathBuf = dirty_repository(&fixture);
    // Looking instead of reverting.
    assert_eq!(
        runs(&fixture, repo.as_path(), &["show", "HEAD:tracked.txt"]).stdout,
        b"one\n"
    );
    let patch: Observed = runs(&fixture, repo.as_path(), &["diff", "--", "tracked.txt"]);
    assert!(String::from_utf8_lossy(&patch.stdout).contains("+two"));
    runs(
        &fixture,
        repo.as_path(),
        &["diff", "--cached", "--name-only"],
    );
    runs(&fixture, repo.as_path(), &["stash", "list"]);
    runs(&fixture, repo.as_path(), &["clean", "-n"]);
    // Moving the branch pointer without touching files.
    runs(&fixture, repo.as_path(), &["reset", "--soft", "HEAD"]);
    // Copies of staged files elsewhere, instead of overwriting the worktree.
    git(&fixture, repo.as_path(), &["add", "--", "tracked.txt"]);
    runs(
        &fixture,
        repo.as_path(),
        &["checkout-index", "--prefix=copy/", "--all"],
    );
    assert_eq!(
        std::fs::read(repo.join("copy/tracked.txt")).expect("copied staged file"),
        b"two\n"
    );
    // Stopping an operation while keeping the work: these have no operation to stop, and none is rejected.
    for arguments in [
        vec!["merge", "--quit"],
        vec!["rebase", "--quit"],
        vec!["cherry-pick", "--quit"],
        vec!["revert", "--quit"],
        vec!["am", "--quit"],
    ] {
        let observed: Observed = run_wrapped(&fixture, repo.as_path(), arguments.as_slice());
        assert!(
            !rejected_by_policy(&observed),
            "{arguments:?}: {}",
            stderr_of(&observed)
        );
    }
    std::fs::remove_dir_all(repo.join("copy")).expect("remove the copied files");
    // Unstage-by-commit: only the named path lands, the other staged entry stays staged. This is the one
    // transaction commit of this test (40 Git process starts and 36 sync calls, 0.17 to 0.35 s with no extra
    // load); the other 14 wrapped commands took at most 0.12 s each, so only the commit runs under the commit bound.
    std::fs::write(repo.join("other.txt"), b"other\n").expect("other file");
    git(&fixture, repo.as_path(), &["add", "--", "other.txt"]);
    runs_commit(
        &fixture,
        repo.as_path(),
        &[
            "commit",
            "--quiet",
            "--message=only tracked",
            "--",
            "tracked.txt",
        ],
    );
    assert_eq!(porcelain(&fixture, repo.as_path()), "A  other.txt\n");
    // A clean linked worktree for anything else.
    runs(
        &fixture,
        repo.as_path(),
        &["worktree", "add", "--quiet", "-b", "wip", "../wip"],
    );
    // Stop tracking a file and keep it on disk.
    runs(
        &fixture,
        repo.as_path(),
        &["rm", "--cached", "--quiet", "other.txt"],
    );
    assert!(repo.join("other.txt").exists());
    remove(&fixture);
}

/// Saving a patch and then using the hatch reverts a file,
/// and the patch brings the edits back.
#[test]
fn a_saved_patch_makes_the_hatch_revert_reversible() {
    let fixture: Fixture = fixture("discard-patch");
    let repo: PathBuf = dirty_repository(&fixture);
    let patch: Observed = runs(&fixture, repo.as_path(), &["diff", "--", "tracked.txt"]);
    let patch_file: PathBuf = fixture.root.join("backup.patch");
    std::fs::write(patch_file.as_path(), patch.stdout.as_slice()).expect("backup patch");
    runs(
        &fixture,
        repo.as_path(),
        &["restore", "--no-enforce-worktree", "--", "tracked.txt"],
    );
    assert_eq!(
        std::fs::read(repo.join("tracked.txt")).expect("tracked file"),
        b"one\n"
    );
    runs(
        &fixture,
        repo.as_path(),
        &["apply", patch_file.to_str().expect("utf-8 path")],
    );
    assert_eq!(
        std::fs::read(repo.join("tracked.txt")).expect("tracked file"),
        b"two\n"
    );
    remove(&fixture);
}

/// Every decision about a discarding form leaves one line in the audit file of the common Git directory:
/// the rejection in the main worktree,
/// the run in a clean linked worktree,
/// and the run under the hatch.
#[test]
fn each_decision_leaves_one_line_in_the_audit_file() {
    let fixture: Fixture = fixture("discard-audit");
    let repo: PathBuf = dirty_repository(&fixture);
    let audit: PathBuf = repo.join(".git/monochromatic-git-policy-cli-audit.jsonl");
    let rejected: Observed =
        run_wrapped(&fixture, repo.as_path(), &["restore", "--", "tracked.txt"]);
    assert!(rejected_by_policy(&rejected), "{}", stderr_of(&rejected));
    let text: String = std::fs::read_to_string(&audit).expect("audit file after a rejection");
    assert_eq!(text.lines().count(), 1, "{text}");
    for field in [
        "\"worktree\":\"main\"",
        "\"form\":\"RestoreWorktree\"",
        "\"outcome\":\"rejected\"",
        "\"arguments\":[\"restore\",\"--\",\"tracked.txt\"]",
    ] {
        assert!(text.contains(field), "{field} missing from {text}");
    }
    let hatch: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &["stash", "--no-enforce-worktree", "--include-untracked"],
    );
    assert_eq!(hatch.code, Some(0), "{}", stderr_of(&hatch));
    let after_hatch: String = std::fs::read_to_string(&audit).expect("audit file after the hatch");
    assert_eq!(after_hatch.lines().count(), 2, "{after_hatch}");
    assert!(
        after_hatch.lines().nth(1).is_some_and(|line| {
            return line.contains("\"outcome\":\"hatch\"");
        }),
        "{after_hatch}"
    );
    let linked: PathBuf = fixture.root.join("linked");
    git(
        &fixture,
        repo.as_path(),
        &["worktree", "add", "--quiet", "-b", "side", "../linked"],
    );
    let allowed: Observed = run_wrapped(&fixture, linked.as_path(), &["switch", "topic"]);
    assert_eq!(allowed.code, Some(0), "{}", stderr_of(&allowed));
    let after_clean: String =
        std::fs::read_to_string(&audit).expect("audit file after a clean run");
    let last: &str = after_clean.lines().last().expect("a last line");
    for field in [
        "\"worktree\":\"linked\"",
        "\"form\":\"SwitchMove\"",
        "\"outcome\":\"allowed\"",
        "\"dirty\":false",
    ] {
        assert!(last.contains(field), "{field} missing from {last}");
    }
    let read_only: Observed = run_wrapped(&fixture, repo.as_path(), &["status", "--short"]);
    assert_eq!(read_only.code, Some(0), "{}", stderr_of(&read_only));
    assert_eq!(
        std::fs::read_to_string(&audit)
            .expect("audit file")
            .lines()
            .count(),
        after_clean.lines().count()
    );
    remove(&fixture);
}

/// A finding reaches the caller with its hint as a separate field,
/// and the message stays the incumbent's text.
#[test]
fn a_finding_carries_its_hint_beside_an_unchanged_message() {
    let fixture: Fixture = fixture("hint-field");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    std::fs::write(repo.join("a.txt"), b"no final newline").expect("file");
    let raw: Observed = observe_raw(
        wrapped(&fixture).current_dir(repo.as_path()).args([
            "monochromatic-git-policy-cli",
            "check",
            "--all",
        ]),
        b"",
    );
    let text: String = String::from_utf8_lossy(raw.stdout.as_slice()).into_owned();
    assert!(
        text.contains("\"message\":\"Non-empty text file must end with exactly one LF byte.\",\"hint\":\"Hint: "),
        "the hint is a field of its own, straight after the incumbent's message: {text}"
    );
    assert!(
        text.contains("run `git monochromatic-git-policy-cli fix -- <path>`"),
        "the hint names the command that corrects the ending: {text}"
    );
    remove(&fixture);
}

/// What:
///  A repository whose `.gitignore` names the environment file and a directory,
/// with both present and nothing tracked changed.
/// Why:
///  The ignored files are exactly what a `clean -x` deletes and the wrapper's own
///  `--untracked-files=no` measurement cannot see.
fn repository_with_ignored_work(
    fixture: &Fixture,
    name: &OsStr,
) -> PathBuf {
    let repo: PathBuf = repository(fixture, name);
    std::fs::write(repo.join(".gitignore"), b".env\nignored/\n").expect("ignore file");
    std::fs::write(repo.join("tracked.txt"), b"one\n").expect("tracked file");
    git(
        fixture,
        repo.as_path(),
        &["add", "--", ".gitignore", "tracked.txt"],
    );
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=files"],
    );
    keep_ignored_work(repo.as_path());
    return repo;
}

/// Write the ignored environment file and the ignored directory again.
fn keep_ignored_work(repo: &std::path::Path) {
    std::fs::write(repo.join(".env"), b"SECRET=the person value\n").expect("ignored file");
    std::fs::create_dir_all(repo.join("ignored")).expect("ignored directory");
    std::fs::write(repo.join("ignored/data.bin"), b"ignored work\n").expect("ignored work");
}

/// Whether the ignored work is still on disk.
fn ignored_work_survives(repo: &std::path::Path) -> bool {
    return repo.join(".env").exists() && repo.join("ignored/data.bin").exists();
}

/// What:
///  The audit lines a clean leaves after the ones already in the file,
/// with the last one last.
/// Why:
///   A clean that runs must leave exactly one line naming it and the worktree it ran in,
///  and nothing else about the repository changes the count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [line] = auditLinesSince(repo, before)
/// ```
fn audit_lines_since(
    repo: &std::path::Path,
    before: usize,
) -> Vec<String> {
    return audit_lines_of(repo).split_off(before);
}

/// A `clean` that deletes ignored files runs in a linked worktree,
/// exits with Git's own status,
/// and leaves one audit line naming the command and the worktree,
/// because the owner answered the question about it on 2026-11-10 with "All four are deleted,
///  exit 0,
///  and the audit log records the command."
#[test]
fn a_clean_that_deletes_ignored_files_runs_and_is_logged_in_a_linked_worktree() {
    let fixture: Fixture = fixture("discard-clean-ignored");
    let repo: PathBuf = repository_with_ignored_work(&fixture, OsStr::new("repo"));
    let linked: PathBuf = fixture.root.join("linked");
    git(
        &fixture,
        repo.as_path(),
        &["worktree", "add", "--quiet", "-b", "side", "../linked"],
    );
    // `-x` is measured over tracked and untracked work; `-X` deletes ignored files only, so the line says the
    //  policy asked no question.
    for (arguments, form, dirty) in [
        (vec!["clean", "-fdx"], "CleanIgnored", "\"dirty\":false"),
        (vec!["clean", "-fdX"], "CleanIgnoredOnly", "\"dirty\":null"),
        (
            vec!["clean", "--force", "-d", "-x"],
            "CleanIgnored",
            "\"dirty\":false",
        ),
    ] {
        keep_ignored_work(linked.as_path());
        let before: usize = audit_lines_of(repo.as_path()).len();
        let observed: Observed = run_wrapped(&fixture, linked.as_path(), arguments.as_slice());
        assert!(
            !rejected_by_policy(&observed),
            "{arguments:?}: {}",
            stderr_of(&observed)
        );
        assert_eq!(
            observed.code,
            Some(0),
            "{arguments:?}: {}",
            stderr_of(&observed)
        );
        assert!(
            !ignored_work_survives(linked.as_path()),
            "{arguments:?} kept the ignored work"
        );
        let lines: Vec<String> = audit_lines_since(repo.as_path(), before);
        assert_eq!(lines.len(), 1, "{arguments:?} left {lines:?}");
        let last: &str = lines.first().expect("one line");
        for field in [
            format!("\"form\":\"{form}\""),
            String::from("\"outcome\":\"allowed\""),
            String::from("\"worktree\":\"linked\""),
            String::from(dirty),
        ] {
            assert!(last.contains(field.as_str()), "{field} missing from {last}");
        }
        // The line names the command the person typed.
        for word in &arguments {
            assert!(
                last.contains(format!("\"{word}\"").as_str()),
                "{word} missing from {last}"
            );
        }
    }
    // The main worktree still refuses, and nothing of it is measured or deleted.
    keep_ignored_work(repo.as_path());
    let main: Observed = run_wrapped(&fixture, repo.as_path(), &["clean", "-fdx"]);
    assert!(rejected_by_policy(&main), "{}", stderr_of(&main));
    assert!(
        ignored_work_survives(repo.as_path()),
        "the main worktree lost its ignored work"
    );
    // An untracked file is still a reason to refuse the same clean in the linked worktree.
    keep_ignored_work(linked.as_path());
    std::fs::write(linked.join("new.txt"), b"the person wrote this\n").expect("untracked file");
    let untracked: Observed = run_wrapped(&fixture, linked.as_path(), &["clean", "-fdx"]);
    assert!(rejected_by_policy(&untracked), "{}", stderr_of(&untracked));
    assert!(
        ignored_work_survives(linked.as_path()),
        "the refused clean deleted the ignored work"
    );
    assert!(
        linked.join("new.txt").exists(),
        "the refused clean deleted the untracked file"
    );
    std::fs::remove_file(linked.join("new.txt")).expect("drop the untracked file");
    // The dry runs list what each would delete, in every worktree.
    let dry: Observed = run_wrapped(&fixture, linked.as_path(), &["clean", "-ndx"]);
    assert!(!rejected_by_policy(&dry), "{}", stderr_of(&dry));
    assert_eq!(dry.code, Some(0), "{}", stderr_of(&dry));
    assert!(
        String::from_utf8_lossy(dry.stdout.as_slice()).contains(".env"),
        "{}",
        String::from_utf8_lossy(dry.stdout.as_slice())
    );
    assert!(
        ignored_work_survives(linked.as_path()),
        "a dry run deleted the ignored work"
    );
    // A plain clean, which keeps the ignored files, is unaffected.
    let without_ignored: Observed = run_wrapped(&fixture, linked.as_path(), &["clean", "-fd"]);
    assert!(
        !rejected_by_policy(&without_ignored),
        "{}",
        stderr_of(&without_ignored)
    );
    assert!(
        ignored_work_survives(linked.as_path()),
        "a plain clean deleted ignored work"
    );
    remove(&fixture);
}

/// What:
///  A repository with two ignored directories and one linked worktree,
///  where one ignored directory is a Git repository of its own that holds both kinds of uncommitted work.
/// Why:
///   The outer worktree reports that repository as the one ignored entry `!! nested/`,
///  and Git's own clean removes it whole only with a second `-f`,
///  so nothing the outer status or a single force says can see the work inside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { repo, linked, nested } = repositoryWithANestedRepository(fixture);
/// ```
struct NestedRepository {
    /// The main checkout,
    /// which holds the audit file every worktree writes to.
    repo: PathBuf,
    /// The linked worktree each clean runs in.
    linked: PathBuf,
    /// The nested repository inside the linked worktree's ignored directory.
    nested: PathBuf,
}

fn repository_with_a_nested_repository(fixture: &Fixture) -> NestedRepository {
    let repo: PathBuf = repository(fixture, OsStr::new("repo"));
    std::fs::write(repo.join(".gitignore"), b"nested/\ncache/\n").expect("ignore file");
    std::fs::write(repo.join("tracked.txt"), b"one\n").expect("tracked file");
    git(
        fixture,
        repo.as_path(),
        &["add", "--", ".gitignore", "tracked.txt"],
    );
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=files"],
    );
    let linked: PathBuf = fixture.root.join("linked");
    git(
        fixture,
        repo.as_path(),
        &["worktree", "add", "--quiet", "-b", "side", "../linked"],
    );
    let nested: PathBuf = linked.join("nested");
    std::fs::create_dir(nested.as_path()).expect("nested repository directory");
    git(
        fixture,
        nested.as_path(),
        &["init", "--quiet", "--initial-branch=inner"],
    );
    std::fs::write(nested.join("tracked.txt"), b"committed\n").expect("nested tracked file");
    git(fixture, nested.as_path(), &["add", "--", "tracked.txt"]);
    git(
        fixture,
        nested.as_path(),
        &["commit", "--quiet", "--message=inner"],
    );
    std::fs::write(nested.join("tracked.txt"), b"modified user data\n").expect("nested edit");
    std::fs::write(nested.join("untracked.txt"), b"untracked user data\n")
        .expect("nested untracked file");
    std::fs::create_dir(linked.join("cache")).expect("cache directory");
    std::fs::write(linked.join("cache/data.bin"), b"ignored work\n").expect("cache file");
    return NestedRepository {
        repo,
        linked,
        nested,
    };
}

/// The commit a nested repository's `inner` branch points at.
fn nested_repository_tip(
    fixture: &Fixture,
    nested: &Path,
) -> String {
    let output: Output = git(fixture, nested, &["rev-parse", "refs/heads/inner"]);
    return String::from_utf8_lossy(output.stdout.as_slice())
        .trim()
        .to_owned();
}

/// The one plain line a person reads for a nested repository the clean deletes.
fn deleted_nested_repository_notice(path: &str) -> String {
    return format!(
        "monochromatic-git-policy-cli: this clean deletes the Git repository {path} and everything in it."
    );
}

/// The one audit line a clean that deleted a nested repository leaves.
fn clean_allowed_audit_line(lines: &[String]) -> String {
    let matching: Vec<&String> = lines
        .iter()
        .filter(|line| {
            return line.contains("\"outcome\":\"allowed\"");
        })
        .collect();
    assert_eq!(matching.len(), 1, "one allowed line among {lines:?}");
    return matching.first().expect("the allowed line").to_string();
}

/// The nested repositories an audit line names,
/// each with its path and branch tips.
fn nested_repositories_of(line: &str) -> Vec<serde_json::Value> {
    let record: serde_json::Value = serde_json::from_str(line).expect("a JSON audit line");
    return record["facts"]["nestedRepositories"]
        .as_array()
        .unwrap_or_else(|| panic!("no nestedRepositories in {line}"))
        .clone();
}

/// The tip of `reference` in the one nested repository named `path` of an audit line.
fn nested_repository_tip_of(
    line: &str,
    path: &str,
    reference: &str,
) -> String {
    for repository in nested_repositories_of(line) {
        if repository["path"].as_str() != Some(path) {
            continue;
        }
        let refs: &Vec<serde_json::Value> = repository["refs"]
            .as_array()
            .unwrap_or_else(|| panic!("no refs in {repository}"));
        for each in refs {
            if each["ref"].as_str() == Some(reference) {
                return each["object"]
                    .as_str()
                    .unwrap_or_else(|| panic!("no object in {each}"))
                    .to_owned();
            }
        }
    }
    panic!("{path} {reference} missing from {line}");
}

/// What:
///  A clean with a second force deletes a nested repository whole,
///  as real Git does,
///  and the wrapper names it and logs what it took.
/// Why:
///  The owner answered on 2026-11-15 "Delete and log (Recommended)":
///  the clean deletes the nested repository as Git does,
///  the wrapper logs the command and what went with its path and branch tips,
///  and no saved copy is kept.
#[test]
fn a_clean_that_would_delete_a_nested_repository_deletes_it_and_names_it() {
    let fixture: Fixture = fixture("discard-clean-nested-repository");
    let found: NestedRepository = repository_with_a_nested_repository(&fixture);
    let tip: String = nested_repository_tip(&fixture, found.nested.as_path());
    // Real Git's own reading: the second force is what removes the nested repository, not the first.
    let dry: Output = git(
        &fixture,
        found.linked.as_path(),
        &["clean", "-n", "-f", "-f", "-d", "-X"],
    );
    assert!(
        String::from_utf8_lossy(dry.stdout.as_slice()).contains("Would remove nested/"),
        "{}",
        String::from_utf8_lossy(dry.stdout.as_slice())
    );
    let before: usize = audit_lines_of(found.repo.as_path()).len();
    let observed: Observed = run_wrapped(
        &fixture,
        found.linked.as_path(),
        &["clean", "-f", "-f", "-d", "-X"],
    );
    assert_eq!(observed.code, Some(0), "{}", stderr_of(&observed));
    assert!(!rejected_by_policy(&observed), "{}", stderr_of(&observed));
    // Everything the person asked to delete is gone, the nested repository with it.
    assert!(
        !found.linked.join("cache").exists(),
        "the clean left ignored work it deletes"
    );
    assert!(
        !found.nested.exists(),
        "the clean left the nested repository where Git deletes it"
    );
    assert!(
        !found
            .repo
            .join(".git/monochromatic-git-policy-cli/discarded")
            .exists(),
        "the wrapper kept a copy where the owner decided it keeps none"
    );
    let lines: Vec<String> = audit_lines_since(found.repo.as_path(), before);
    assert!(
        lines.iter().all(|line| {
            return !line.contains("saved-nested-repository");
        }),
        "the clean still recorded a saved copy: {lines:?}"
    );
    let line: String = clean_allowed_audit_line(lines.as_slice());
    for field in ["\"form\":\"CleanIgnoredOnly\"", "\"worktree\":\"linked\""] {
        assert!(line.contains(field), "{field} missing from {line}");
    }
    assert_eq!(
        nested_repository_tip_of(line.as_str(), "nested", "refs/heads/inner"),
        tip
    );
    // The one plain line names the repository before Git runs.
    let said: String = stderr_of(&observed);
    let expected: String = deleted_nested_repository_notice("nested");
    assert!(
        said.lines().any(|each_line| return each_line == expected),
        "{expected} missing from {said}"
    );
    remove(&fixture);
}

/// What:
///  The same nested repository through a clean that also deletes untracked files is named and logged too.
/// Why:
///   `-x` asks the outer status,
///  which reports the ignored nested repository as nothing at all,
///  so the same repository goes at a second force and the line names it either way.
#[test]
fn a_clean_that_deletes_untracked_files_names_the_nested_repository_too() {
    let fixture: Fixture = fixture("discard-clean-nested-repository-x");
    let found: NestedRepository = repository_with_a_nested_repository(&fixture);
    let tip: String = nested_repository_tip(&fixture, found.nested.as_path());
    let before: usize = audit_lines_of(found.repo.as_path()).len();
    let observed: Observed = run_wrapped(
        &fixture,
        found.linked.as_path(),
        &["clean", "-f", "-f", "-d", "-x"],
    );
    assert_eq!(observed.code, Some(0), "{}", stderr_of(&observed));
    assert!(!rejected_by_policy(&observed), "{}", stderr_of(&observed));
    assert!(
        !found.nested.exists(),
        "the clean left the nested repository where Git deletes it"
    );
    let lines: Vec<String> = audit_lines_since(found.repo.as_path(), before);
    let line: String = clean_allowed_audit_line(lines.as_slice());
    assert!(line.contains("\"form\":\"CleanIgnored\""), "{line}");
    assert_eq!(
        nested_repository_tip_of(line.as_str(), "nested", "refs/heads/inner"),
        tip
    );
    let said: String = stderr_of(&observed);
    let expected: String = deleted_nested_repository_notice("nested");
    assert!(
        said.lines().any(|each_line| return each_line == expected),
        "{expected} missing from {said}"
    );
    remove(&fixture);
}

/// What:
///  One force keeps the nested repository where it is,
/// which is Git's own answer,
///  so the wrapper moves nothing and records the clean it always recorded.
/// Why:
///   A single `-f` is Git's own protection of a nested repository;
///  a control that saved a copy here would prove the wrapper moved a repository Git keeps,
///  and the person's clean would not have deleted anything of it.
#[test]
fn a_clean_with_one_force_keeps_a_nested_repository_without_a_copy() {
    let fixture: Fixture = fixture("discard-clean-nested-repository-one-force");
    let found: NestedRepository = repository_with_a_nested_repository(&fixture);
    let before: usize = audit_lines_of(found.repo.as_path()).len();
    let observed: Observed = run_wrapped(
        &fixture,
        found.linked.as_path(),
        &["clean", "-f", "-d", "-X"],
    );
    assert_eq!(observed.code, Some(0), "{}", stderr_of(&observed));
    assert!(!rejected_by_policy(&observed), "{}", stderr_of(&observed));
    assert!(
        found.nested.join("untracked.txt").exists(),
        "one force must leave the nested repository alone"
    );
    assert!(
        !found.linked.join("cache").exists(),
        "the ignored work beside it is deleted"
    );
    let lines: Vec<String> = audit_lines_since(found.repo.as_path(), before);
    assert_eq!(lines.len(), 1, "{lines:?}");
    let line: &String = lines.first().expect("one line");
    assert!(line.contains("\"outcome\":\"allowed\""), "{line}");
    assert!(!line.contains("saved-nested-repository"), "{line}");
    remove(&fixture);
}

/// What:
///  The escape hatch still deletes a nested repository,
/// so the person has a way to say they mean it.
/// Why:
///   Keeping a repository is worthless if nothing lets the person remove it later;
///  the hatch is the documented way past every linked-worktree rule.
#[test]
fn the_escape_hatch_still_deletes_a_nested_repository() {
    let fixture: Fixture = fixture("discard-clean-nested-repository-hatch");
    let found: NestedRepository = repository_with_a_nested_repository(&fixture);
    let before: usize = audit_lines_of(found.repo.as_path()).len();
    let observed: Observed = run_wrapped(
        &fixture,
        found.linked.as_path(),
        &[
            "clean",
            WORKTREE_ENFORCEMENT_ESCAPE_HATCH,
            "-f",
            "-f",
            "-d",
            "-X",
        ],
    );
    assert_eq!(observed.code, Some(0), "{}", stderr_of(&observed));
    assert!(
        !found.nested.exists(),
        "the hatch must let the clean delete the nested repository"
    );
    let lines: Vec<String> = audit_lines_since(found.repo.as_path(), before);
    assert!(
        lines.iter().all(|line| {
            return !line.contains("saved-nested-repository");
        }),
        "the hatch saved a copy nothing asked it to save: {lines:?}"
    );
    remove(&fixture);
}

/// What:
///  A clone whose `topic` branch exists as the remote-tracking ref alone,
///  and a linked worktree of that clone.
/// Why:
///  `git checkout -f topic` there runs:
///  Git's own branch guess forks a local `topic` from the remote's tracking ref,
///  and the tree it writes is that ref's,
///  which no local ref holds,
///  so only a reading of the name the way Git reads it sees the ignored file that tree tracks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { clone, linked } = repositoryWithABranchOnlyARemoteTrackingRefHolds(fixture);
/// ```
struct RemoteTrackingBranch {
    /// The clone,
    /// whose remote is the repository the branch was made in.
    clone: PathBuf,
    /// The linked worktree the forced form runs in.
    linked: PathBuf,
}

fn repository_with_a_branch_only_a_remote_tracking_ref_holds(
    fixture: &Fixture
) -> RemoteTrackingBranch {
    let upstream: PathBuf = repository(fixture, OsStr::new("upstream"));
    // The branch's tree holds an ignored file, which is where a person keeps their environment.
    std::fs::write(upstream.join(".gitignore"), b"local.env\n").expect("ignore file");
    std::fs::write(upstream.join("on-main.txt"), b"main\n").expect("main's file");
    git(
        fixture,
        upstream.as_path(),
        &["add", "--", ".gitignore", "on-main.txt"],
    );
    git(
        fixture,
        upstream.as_path(),
        &["commit", "--quiet", "--message=main"],
    );
    git(
        fixture,
        upstream.as_path(),
        &["switch", "--quiet", "--create", "topic"],
    );
    std::fs::write(upstream.join("local.env"), b"SECRET=from-the-topic-tree\n")
        .expect("the branch's ignored file");
    std::fs::write(upstream.join("on-topic.txt"), b"topic\n").expect("the branch's file");
    git(
        fixture,
        upstream.as_path(),
        &["add", "--force", "--", "local.env", "on-topic.txt"],
    );
    git(
        fixture,
        upstream.as_path(),
        &["commit", "--quiet", "--message=topic"],
    );
    git(fixture, upstream.as_path(), &["switch", "--quiet", "main"]);
    // A clone makes a local branch of the remote's default branch alone; `topic` stays remote-only.
    let clones: PathBuf = fixture.root.join("clones");
    std::fs::create_dir(&clones).expect("the folder the clones are made in");
    let source: &str = upstream.to_str().expect("fixture paths are UTF-8");
    git(
        fixture,
        clones.as_path(),
        &["clone", "--quiet", source, "clone"],
    );
    let clone: PathBuf = clones.join("clone");
    let linked: PathBuf = clone.join("linked");
    let linked_text: &str = linked.to_str().expect("fixture paths are UTF-8");
    git(
        fixture,
        clone.as_path(),
        &["worktree", "add", "--quiet", "-b", "side", linked_text],
    );
    return RemoteTrackingBranch {
        clone,
        linked,
    };
}

/// What:
///  A forced checkout of a name only a remote-tracking ref holds keeps the ignored file that tree tracks,
///  and the opt-out the refusal prints runs the form as Git runs it.
/// Why:
///  Git's own branch guess writes the remote branch's tree while `git ls-tree <name>` refuses that name,
///  so a guard that read every refused name as no tree,
///  and asked `HEAD`'s instead,
///  measured the wrong tree,
///  and let the write replace a person's environment file with no copy anywhere.
///  Measured with Git 2.56.1 in a clone whose `topic` was `refs/remotes/origin/topic` alone:
///  the listing printed `fatal: Not a valid object name topic` and exited 128,
///  and `git checkout -f topic` printed `Switched to a new branch 'topic'` and wrote that file.
#[test]
fn a_forced_form_of_a_name_a_remote_tracking_ref_holds_keeps_the_ignored_file_its_tree_tracks() {
    let fixture: Fixture = fixture("discard-remote-tracking-tree");
    let found: RemoteTrackingBranch =
        repository_with_a_branch_only_a_remote_tracking_ref_holds(&fixture);
    let person: &[u8] = b"SECRET=the-person-local-value\n";
    std::fs::write(found.linked.join("local.env"), person).expect("the person's ignored file");
    // `HEAD`'s tree carries no `local.env`, so only the tree Git's guess writes can lose the person's file.
    let head_tree: Output = git(
        &fixture,
        found.linked.as_path(),
        &["ls-tree", "-r", "--name-only", "HEAD"],
    );
    assert!(
        !String::from_utf8_lossy(head_tree.stdout.as_slice()).contains("local.env"),
        "this fixture's HEAD already tracks the ignored file"
    );
    // The branch stands nowhere yet: only the remote's tracking ref holds it.
    let before: Output = git(
        &fixture,
        found.clone.as_path(),
        &["for-each-ref", "--format=%(refname)", "refs/heads/topic"],
    );
    assert!(
        String::from_utf8_lossy(before.stdout.as_slice())
            .trim()
            .is_empty(),
        "the fixture's clone already holds a local branch of that name"
    );
    // The branch-creation policy's own printed opt-out is how a person reaches the form Git's guess runs.
    let observed: Observed = run_wrapped(
        &fixture,
        found.linked.as_path(),
        &[
            "checkout",
            "--no-enforce-worktree-branch",
            "--force",
            "topic",
        ],
    );
    // The guard reads the tree the branch guess writes, finds the ignored file its tree tracks, and
    //  refuses naming that file, never reading `HEAD`'s tree in its place.
    assert!(
        rejected_by_policy(&observed),
        "{} was not refused by the policy: {}",
        observed.code.unwrap_or_default(),
        stderr_of(&observed)
    );
    let said: String = stderr_of(&observed);
    for named in ["local.env", "--no-enforce-worktree"] {
        assert!(said.contains(named), "{named} missing from {said}");
    }
    assert_eq!(
        std::fs::read(found.linked.join("local.env")).expect("the person's ignored file"),
        person,
        "the refused checkout wrote over the ignored file"
    );
    // The opt-out runs the form as real Git runs it, and that leaves the tree's own bytes in the ignored file.
    let opted_out: Observed = run_wrapped(
        &fixture,
        found.linked.as_path(),
        &[
            "checkout",
            WORKTREE_ENFORCEMENT_ESCAPE_HATCH,
            "--no-enforce-worktree-branch",
            "--force",
            "topic",
        ],
    );
    assert_eq!(opted_out.code, Some(0), "{}", stderr_of(&opted_out));
    assert_eq!(
        std::fs::read(found.linked.join("local.env")).expect("the file Git wrote"),
        b"SECRET=from-the-topic-tree\n".to_vec(),
        "the opted-out checkout did not write the tree Git writes"
    );
    remove(&fixture);
}

/// What:
///  A clean at two forces typed below the worktree top finds the nested repository Git deletes there,
///  and names it in its plain line and its audit line.
/// Why:
///  Git prints the names it removes from the directory the clean runs in,
///  and the wrapper read every name from the worktree top,
///  where `./inner` names nothing:
///  no repository was found,
///  and Git deleted it at the second force with no line at all.
///  Measured with Git 2.56.1:
///  `git clean -nffdX` typed in `sub` printed `Would remove ./inner`,
///  and the same clean at two forces deleted the repository inside it.
#[test]
fn a_clean_typed_below_the_top_finds_the_nested_repository_it_deletes() {
    let fixture: Fixture = fixture("discard-clean-below-the-top");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    // `require-root` at `off` is what leaves a command typed below the top unrefused
    // (`SPEC.md`, "What never discarding a person's data means").
    std::fs::write(
        repo.join("monochromatic-git-policy-cli.config.jsonc"),
        b"{ \"policies\": { \"require-root\": \"off\" } }\n",
    )
    .expect("settings");
    std::fs::write(repo.join(".gitignore"), b"sub/\n").expect("ignore file");
    std::fs::write(repo.join("tracked.txt"), b"tracked\n").expect("tracked file");
    git(
        &fixture,
        repo.as_path(),
        &[
            "add",
            "--",
            ".gitignore",
            "tracked.txt",
            "monochromatic-git-policy-cli.config.jsonc",
        ],
    );
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=files"],
    );
    let linked: PathBuf = fixture.root.join("linked");
    git(
        &fixture,
        repo.as_path(),
        &["worktree", "add", "--quiet", "-b", "side", "../linked"],
    );
    // The ignored directory the clean descends into, and the repository inside it.
    let inner: PathBuf = linked.join("sub/inner");
    std::fs::create_dir_all(inner.as_path()).expect("the nested repository's directory");
    git(
        &fixture,
        inner.as_path(),
        &["init", "--quiet", "--initial-branch=inner"],
    );
    std::fs::write(inner.join("inner.txt"), b"the inner work\n").expect("inner file");
    git(&fixture, inner.as_path(), &["add", "--", "inner.txt"]);
    git(
        &fixture,
        inner.as_path(),
        &["commit", "--quiet", "--message=inner"],
    );
    let tip: String = String::from_utf8_lossy(
        git(
            &fixture,
            inner.as_path(),
            &["rev-parse", "refs/heads/inner"],
        )
        .stdout
        .as_slice(),
    )
    .trim()
    .to_owned();
    let before: usize = audit_lines_of(repo.as_path()).len();
    let observed: Observed = run_wrapped(
        &fixture,
        linked.join("sub").as_path(),
        &["clean", "-f", "-f", "-d", "-X"],
    );
    assert_eq!(observed.code, Some(0), "{}", stderr_of(&observed));
    assert!(!rejected_by_policy(&observed), "{}", stderr_of(&observed));
    let lines: Vec<String> = audit_lines_since(repo.as_path(), before);
    let line: String = clean_allowed_audit_line(lines.as_slice());
    assert_eq!(
        nested_repository_tip_of(line.as_str(), "sub/inner", "refs/heads/inner"),
        tip
    );
    let said: String = stderr_of(&observed);
    let expected: String = deleted_nested_repository_notice("sub/inner");
    assert!(
        said.lines().any(|each_line| return each_line == expected),
        "{expected} missing from {said}"
    );
    assert!(
        !inner.exists(),
        "the clean left the repository where Git deletes it"
    );
    remove(&fixture);
}

/// What:
///  A `git checkout <path>` in a clean linked worktree still runs,
///  and the file beside it is untouched.
/// Why:
///  Git reads that word as a path of the worktree and writes the index's entry at it,
///  so the guard keeps reading `HEAD`'s tree for it as it always did;
///  a reading that refused every word `git ls-tree` does not list would refuse this common command.
///  The path case is why the guard asks Git whether the word names a path of the worktree.
#[test]
fn a_checkout_of_a_path_still_runs_where_the_guard_reads_head_s_tree_for_it() {
    let fixture: Fixture = fixture("discard-checkout-of-a-path");
    let repo: PathBuf = repository_with_ignored_work(&fixture, OsStr::new("repo"));
    let linked: PathBuf = fixture.root.join("linked");
    git(
        &fixture,
        repo.as_path(),
        &["worktree", "add", "--quiet", "-b", "side", "../linked"],
    );
    keep_ignored_work(linked.as_path());
    let observed: Observed = run_wrapped(&fixture, linked.as_path(), &["checkout", "tracked.txt"]);
    assert_eq!(observed.code, Some(0), "{}", stderr_of(&observed));
    assert!(!rejected_by_policy(&observed), "{}", stderr_of(&observed));
    assert_eq!(
        std::fs::read_to_string(linked.join("tracked.txt")).expect("the tracked file"),
        "one\n"
    );
    assert!(ignored_work_survives(linked.as_path()));
    remove(&fixture);
}

//region The shapes Git hides from the wrapper's two dry-run answers (2026-11-11 review findings)

/// A repository and one linked worktree,
/// both ignoring the entries `ignore` names.
struct LinkedWorktree {
    /// The main checkout,
    ///  which holds the audit file every worktree writes to.
    repo: PathBuf,
    /// The linked worktree each clean runs in.
    linked: PathBuf,
}

fn repository_with_a_linked_worktree(
    fixture: &Fixture,
    name: &str,
    ignore: &[u8],
) -> LinkedWorktree {
    let repo: PathBuf = repository(fixture, OsStr::new(name));
    std::fs::write(repo.join(".gitignore"), ignore).expect("ignore file");
    std::fs::write(repo.join("tracked.txt"), b"one\n").expect("tracked file");
    git(
        fixture,
        repo.as_path(),
        &["add", "--", ".gitignore", "tracked.txt"],
    );
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=files"],
    );
    let linked: PathBuf = fixture.root.join("linked");
    git(
        fixture,
        repo.as_path(),
        &["worktree", "add", "--quiet", "-b", "side", "../linked"],
    );
    return LinkedWorktree {
        repo,
        linked,
    };
}

/// One nested repository at `relative` below the linked worktree,
///  with a commit,
///  a modified tracked file and an untracked file.
fn nested_repository_at(
    fixture: &Fixture,
    linked: &std::path::Path,
    relative: &str,
) -> PathBuf {
    let nested: PathBuf = linked.join(relative);
    std::fs::create_dir_all(nested.as_path()).expect("nested repository directory");
    git(
        fixture,
        nested.as_path(),
        &["init", "--quiet", "--initial-branch=inner"],
    );
    std::fs::write(nested.join("tracked.txt"), b"committed\n").expect("nested tracked file");
    git(fixture, nested.as_path(), &["add", "--", "tracked.txt"]);
    git(
        fixture,
        nested.as_path(),
        &["commit", "--quiet", "--message=inner"],
    );
    std::fs::write(nested.join("tracked.txt"), b"modified user data\n").expect("nested edit");
    std::fs::write(nested.join("untracked.txt"), b"untracked user data\n")
        .expect("nested untracked file");
    return nested;
}

/// What:
///  A clean whose typed dry run prints the parent directory of a nested repository names that repository.
/// Why:
///  Git names the removed path,
///  and the repository sits below it rather than being it,
///  so nothing but a look inside that path finds what Git is about to delete.
#[test]
fn a_clean_names_a_nested_repository_below_an_untracked_directory() {
    let fixture: Fixture = fixture("discard-clean-nested-below-untracked");
    let work: LinkedWorktree = repository_with_a_linked_worktree(&fixture, "repo", b"nested/\n");
    let nested: PathBuf = nested_repository_at(&fixture, work.linked.as_path(), "container/nested");
    let tip: String = nested_repository_tip(&fixture, nested.as_path());
    // Real Git's own reading: the second force removes it, and the path Git names is the directory that holds it.
    let dry: Output = git(
        &fixture,
        work.linked.as_path(),
        &["clean", "-n", "-f", "-f", "-d", "-X"],
    );
    assert!(
        String::from_utf8_lossy(dry.stdout.as_slice()).contains("Would remove container/"),
        "{}",
        String::from_utf8_lossy(dry.stdout.as_slice())
    );
    let before: usize = audit_lines_of(work.repo.as_path()).len();
    let observed: Observed = run_wrapped(
        &fixture,
        work.linked.as_path(),
        &["clean", "-f", "-f", "-d", "-X"],
    );
    assert_eq!(observed.code, Some(0), "{}", stderr_of(&observed));
    assert!(
        !nested.exists(),
        "the clean left the nested repository where Git deletes it"
    );
    let line: String =
        clean_allowed_audit_line(audit_lines_since(work.repo.as_path(), before).as_slice());
    assert_eq!(
        nested_repository_tip_of(line.as_str(), "container/nested", "refs/heads/inner"),
        tip
    );
    let said: String = stderr_of(&observed);
    let expected: String = deleted_nested_repository_notice("container/nested");
    assert!(
        said.lines().any(|each_line| return each_line == expected),
        "{expected} missing from {said}"
    );
    remove(&fixture);
}

/// What:
///  A clean reads a nested repository whose directory name is not UTF-8 by its bytes
///  and logs its branch tips,
///  and a nested repository whose references cannot be read says so instead of an empty list.
/// Why:
///  A repository path decoded to replacement characters names no `.git` entry,
///  so the reader found nothing and wrote `"refs":[]` although nothing was read.
#[cfg(unix)]
#[test]
fn a_clean_reads_a_nested_repository_whose_name_is_not_utf8_and_says_when_refs_cannot_be_read() {
    if !in_a_fixture_root_taking_any_name(
        "discard::a_clean_reads_a_nested_repository_whose_name_is_not_utf8_and_says_when_refs_cannot_be_read",
    ) {
        return;
    }
    use std::ffi::OsString;
    use std::os::unix::ffi::OsStringExt;
    let non_utf8_fixture: Fixture = fixture("discard-clean-nested-non-utf8");
    let work: LinkedWorktree =
        repository_with_a_linked_worktree(&non_utf8_fixture, "repo", b"nested/\n");
    let name: OsString = OsString::from_vec(b"bad-\xff".to_vec());
    let nested: PathBuf = work.linked.join("nested").join(&name);
    std::fs::create_dir_all(nested.as_path()).expect("the nested repository's directory");
    git(
        &non_utf8_fixture,
        nested.as_path(),
        &["init", "--quiet", "--initial-branch=inner"],
    );
    std::fs::write(nested.join("tracked.txt"), b"committed\n").expect("nested tracked file");
    git(
        &non_utf8_fixture,
        nested.as_path(),
        &["add", "--", "tracked.txt"],
    );
    git(
        &non_utf8_fixture,
        nested.as_path(),
        &["commit", "--quiet", "--message=inner"],
    );
    let tip: String = nested_repository_tip(&non_utf8_fixture, nested.as_path());
    let before: usize = audit_lines_of(work.repo.as_path()).len();
    let observed: Observed = run_wrapped(
        &non_utf8_fixture,
        work.linked.as_path(),
        &["clean", "-f", "-f", "-d", "-X"],
    );
    assert_eq!(observed.code, Some(0), "{}", stderr_of(&observed));
    assert!(
        !nested.exists(),
        "the clean left the nested repository where Git deletes it"
    );
    let line: String =
        clean_allowed_audit_line(audit_lines_since(work.repo.as_path(), before).as_slice());
    let mut path_bytes: Vec<u8> = b"nested/".to_vec();
    path_bytes.extend_from_slice(name.as_encoded_bytes());
    let shown: String = String::from_utf8_lossy(path_bytes.as_slice()).into_owned();
    assert_eq!(
        nested_repository_tip_of(line.as_str(), shown.as_str(), "refs/heads/inner"),
        tip,
        "the audit line names the tip of a repository whose directory name is not UTF-8: {line}"
    );
    remove(&non_utf8_fixture);

    let bare_fixture: Fixture = fixture("discard-clean-nested-bare-refs");
    let bare_work: LinkedWorktree =
        repository_with_a_linked_worktree(&bare_fixture, "repo", b"nested/\n");
    let bare: PathBuf = bare_work.linked.join("nested/bare.git");
    std::fs::create_dir_all(bare.as_path()).expect("the bare repository's directory");
    git(
        &bare_fixture,
        bare.as_path(),
        &["init", "--bare", "--quiet", "--initial-branch=inner"],
    );
    let bare_before: usize = audit_lines_of(bare_work.repo.as_path()).len();
    let bare_observed: Observed = run_wrapped(
        &bare_fixture,
        bare_work.linked.as_path(),
        &["clean", "-f", "-f", "-d", "-X"],
    );
    assert_eq!(bare_observed.code, Some(0), "{}", stderr_of(&bare_observed));
    assert!(
        !bare.exists(),
        "the clean left the bare nested repository where Git deletes it"
    );
    let bare_line: String = clean_allowed_audit_line(
        audit_lines_since(bare_work.repo.as_path(), bare_before).as_slice(),
    );
    let entry: serde_json::Value = nested_repositories_of(bare_line.as_str())
        .into_iter()
        .find(|repository| return repository["path"].as_str() == Some("nested/bare.git"))
        .unwrap_or_else(|| panic!("nested/bare.git missing from {bare_line}"));
    assert_eq!(
        entry["refs"].as_str(),
        Some("cannot be read"),
        "a repository whose references cannot be read says so: {bare_line}"
    );
    assert!(
        entry["why"]
            .as_str()
            .is_some_and(|why| return !why.is_empty()),
        "the unreadable repository carries a reason: {bare_line}"
    );
    remove(&bare_fixture);
}

/// What:
///  A clean whose typed dry run never answered stops and keeps the nested repository where it is.
/// Why:
///  A read that ended without an exit status says nothing about what Git would delete,
///  so it is never Git's own refusal of the clean,
///  and a clean that ran on that assumption deleted a repository no copy held.
#[test]
fn a_clean_whose_dry_run_never_answered_keeps_the_nested_repository() {
    let fixture: Fixture = fixture("discard-clean-dry-run-never-answered");
    let work: LinkedWorktree = repository_with_a_linked_worktree(&fixture, "repo", b"nested/\n");
    let nested: PathBuf = nested_repository_at(&fixture, work.linked.as_path(), "nested");
    let shim: PathBuf = fixture.root.join("shim");
    std::fs::create_dir(shim.as_path()).expect("shim directory");
    let reached: PathBuf = fixture.root.join("dry-run-reached");
    // A real Git that dies of SIGKILL for the clean's typed dry run and answers every other call itself.
    executable(
        shim.join("git").as_path(),
        format!(
            "#!/bin/sh\ncase \" $* \" in\n  *\" clean \"*\" -f -f \"*)\n    : > '{}'\n    /usr/bin/kill -9 $$\n    ;;\nesac\nexec {REAL_GIT} \"$@\"\n",
            reached.display()
        )
        .as_bytes(),
    );
    // `/usr/bin` stays off `PATH`: the wrapper tries the conventional Git locations ahead of the rest of `PATH`.
    let path: String = format!("{}:{}", fixture.root.join("bin").display(), shim.display());
    let mut command: std::process::Command = wrapped(&fixture);
    command
        .current_dir(work.linked.as_path())
        .args(["clean", "-f", "-f", "-d", "-X"])
        .env("PATH", path.as_str());
    let observed: Observed = observe(&mut command, b"");
    assert!(
        reached.exists(),
        "the typed dry run must have been reached and killed"
    );
    assert_eq!(observed.code, Some(1), "{}", stderr_of(&observed));
    assert!(
        stderr_of(&observed).contains("never answered"),
        "{}",
        stderr_of(&observed)
    );
    assert_eq!(
        std::fs::read_to_string(nested.join("tracked.txt")).expect("kept tracked file"),
        "modified user data\n"
    );
    assert_eq!(
        std::fs::read_to_string(nested.join("untracked.txt")).expect("kept untracked file"),
        "untracked user data\n"
    );
    remove(&fixture);
}

/// What:
///  A clean Git refuses moves no nested repository.
/// Why:
///  `-x` and `-X` together are Git's own refusal,
///  and a command that never deleted anything must not have moved a repository first;
///  the rebuilt dry run has to carry both flags so it meets the same refusal.
#[test]
fn a_clean_git_refuses_moves_no_nested_repository() {
    let fixture: Fixture = fixture("discard-clean-git-refuses");
    let work: LinkedWorktree = repository_with_a_linked_worktree(&fixture, "repo", b"nested/\n");
    let nested: PathBuf = nested_repository_at(&fixture, work.linked.as_path(), "nested");
    // Real Git refuses the region, so it deletes nothing.
    let refused: Observed = run_direct(
        &fixture,
        work.linked.as_path(),
        &["clean", "-n", "-f", "-f", "-d", "-x", "-X"],
    );
    assert_ne!(
        refused.code,
        Some(0),
        "Git must refuse both ignored modes together"
    );
    let before: usize = audit_lines_of(work.repo.as_path()).len();
    let observed: Observed = run_wrapped(
        &fixture,
        work.linked.as_path(),
        &["clean", "-f", "-f", "-d", "-x", "-X"],
    );
    assert_eq!(observed.code, Some(128), "{}", stderr_of(&observed));
    assert!(
        stderr_of(&observed).contains("cannot be used together"),
        "{}",
        stderr_of(&observed)
    );
    assert!(
        nested.join(".git").exists(),
        "a clean Git refused moved the repository out of the worktree"
    );
    assert_eq!(
        std::fs::read_to_string(nested.join("tracked.txt")).expect("kept tracked file"),
        "modified user data\n"
    );
    let lines: Vec<String> = audit_lines_since(work.repo.as_path(), before);
    assert!(
        lines.iter().all(|line| {
            return !line.contains("saved-nested-repository");
        }),
        "a clean Git refused recorded a saved repository: {lines:?}"
    );
    remove(&fixture);
}

/// What:
///  An interactive clean keeps a nested repository by one force,
/// so the menu offers only what it deletes and quitting moves nothing.
/// Why:
///  A menu is answered after Git starts,
///  so a repository moved before it is one the person never chose to delete,
///  and quitting used to leave it under the saved copies all the same.
#[test]
fn an_interactive_clean_keeps_a_nested_repository_by_one_force() {
    let fixture: Fixture = fixture("discard-clean-interactive-nested");
    let work: LinkedWorktree =
        repository_with_a_linked_worktree(&fixture, "repo", b"nested/\ncache/\n");
    let nested: PathBuf = nested_repository_at(&fixture, work.linked.as_path(), "nested");
    std::fs::create_dir(work.linked.join("cache")).expect("cache directory");
    std::fs::write(work.linked.join("cache/data.txt"), b"ignored data\n").expect("cache file");
    let mut quitting: std::process::Command = wrapped(&fixture);
    quitting
        .current_dir(work.linked.as_path())
        .args(["clean", "-i", "-f", "-f", "-d", "-X"]);
    let quit: Observed = observe(&mut quitting, b"q\n");
    assert_eq!(quit.code, Some(0), "{}", stderr_of(&quit));
    assert!(
        String::from_utf8_lossy(quit.stdout.as_slice()).contains("Bye."),
        "{}",
        String::from_utf8_lossy(quit.stdout.as_slice())
    );
    assert!(
        work.linked.join("cache/data.txt").exists(),
        "quitting deletes nothing"
    );
    assert_eq!(
        std::fs::read_to_string(nested.join("untracked.txt"))
            .expect("the repository is where it was"),
        "untracked user data\n"
    );
    assert!(
        !String::from_utf8_lossy(quit.stdout.as_slice()).contains("nested"),
        "the menu offers only what it deletes: {}",
        String::from_utf8_lossy(quit.stdout.as_slice())
    );
    let interactive_said: String = stderr_of(&quit);
    assert!(
        interactive_said.contains("nested"),
        "the notice names the repository the clean keeps: {interactive_said}"
    );
    for expected in ["Git deletes it", "logs its path and branch tips"] {
        assert!(
            interactive_said.contains(expected),
            "the notice says what the non-interactive clean does ({expected} missing): {interactive_said}"
        );
    }
    // Choosing to clean deletes the rest and leaves the repository alone too.
    let mut cleaning: std::process::Command = wrapped(&fixture);
    cleaning
        .current_dir(work.linked.as_path())
        .args(["clean", "-i", "-f", "-f", "-d", "-X"]);
    let cleaned: Observed = observe(&mut cleaning, b"1\n");
    assert_eq!(cleaned.code, Some(0), "{}", stderr_of(&cleaned));
    assert!(
        !work.linked.join("cache").exists(),
        "the menu's own choice runs: {}",
        stderr_of(&cleaned)
    );
    assert_eq!(
        std::fs::read_to_string(nested.join("untracked.txt"))
            .expect("the repository is where it was"),
        "untracked user data\n"
    );
    remove(&fixture);
}

/// What:
///  An interactive clean in a repository the worktree policy does not guard does not promise
///  the naming and log its non-interactive clean leaves out there.
/// Why:
///  The notice must say what the same clean without `-i` does:
///  a repository whose settings turn `linked-worktree-only` off,
///  or that is exempt,
///  is deleted
///  with no line naming it and no audit entry for its branch tips.
#[test]
fn an_interactive_clean_without_the_worktree_policy_does_not_promise_naming_or_logging() {
    for (name, exempt) in [
        ("discard-clean-interactive-policy-off", false),
        ("discard-clean-interactive-exempt", true),
    ] {
        let fixture: Fixture = fixture(name);
        let work: LinkedWorktree =
            repository_with_a_linked_worktree(&fixture, "repo", b"nested/\ncache/\n");
        let nested: PathBuf = nested_repository_at(&fixture, work.linked.as_path(), "nested");
        if !exempt {
            std::fs::write(
                work.linked
                    .join("monochromatic-git-policy-cli.config.jsonc"),
                b"{ \"policies\": { \"linked-worktree-only\": \"off\" } }\n",
            )
            .expect("settings that turn the policy off");
        }
        let mut quitting: std::process::Command = wrapped(&fixture);
        quitting
            .current_dir(work.linked.as_path())
            .args(["clean", "-i", "-f", "-f", "-d", "-X"]);
        if exempt {
            set_chromapm_cache_folders(
                &fixture,
                &[("fixture-tool", "cache", fixture.root.as_path())],
            );
        }
        let quit: Observed = observe(&mut quitting, b"q\n");
        assert_eq!(quit.code, Some(0), "{name}: {}", stderr_of(&quit));
        let said: String = stderr_of(&quit);
        assert!(
            said.contains("nested"),
            "{name}: the notice names the repository the clean keeps: {said}"
        );
        assert!(
            said.contains("Git deletes it"),
            "{name}: the notice says the non-interactive clean deletes it: {said}"
        );
        assert!(
            !said.contains("logs its path and branch tips"),
            "{name}: the notice promised a log the policy does not write: {said}"
        );
        assert!(
            !said.contains("names it on standard error"),
            "{name}: the notice promised a name the policy does not print: {said}"
        );
        assert!(
            said.contains("names nothing on standard error"),
            "{name}: the notice says the wrapper names nothing there: {said}"
        );
        assert!(
            nested.join("untracked.txt").exists(),
            "{name}: quitting deletes nothing"
        );
        // The non-interactive clean this notice speaks of deletes the repository with no name and no nested log.
        let before: usize = audit_lines_of(work.repo.as_path()).len();
        let mut deleting: std::process::Command = wrapped(&fixture);
        deleting
            .current_dir(work.linked.as_path())
            .args(["clean", "-f", "-f", "-d", "-X"]);
        if exempt {
            set_chromapm_cache_folders(
                &fixture,
                &[("fixture-tool", "cache", fixture.root.as_path())],
            );
        }
        let deleted: Observed = observe(&mut deleting, b"");
        assert_eq!(deleted.code, Some(0), "{name}: {}", stderr_of(&deleted));
        assert!(
            !nested.exists(),
            "{name}: the non-interactive clean deletes the nested repository"
        );
        assert!(
            !stderr_of(&deleted).contains(&deleted_nested_repository_notice("nested")),
            "{name}: the non-interactive clean names the repository: {}",
            stderr_of(&deleted)
        );
        let lines: Vec<String> = audit_lines_since(work.repo.as_path(), before);
        assert!(
            lines.iter().all(|line| {
                return !line.contains("nestedRepositories");
            }),
            "{name}: the non-interactive clean logged nested repositories: {lines:?}"
        );
        remove(&fixture);
    }
}

//endregion

/// Current branch name of a fixture repository.
fn branch_of(
    fixture: &Fixture,
    repo: &std::path::Path,
) -> String {
    let output: std::process::Output = git(fixture, repo, &["rev-parse", "--abbrev-ref", "HEAD"]);
    return String::from_utf8_lossy(output.stdout.as_slice())
        .trim()
        .to_owned();
}

/// A `HEAD` move no longer replaces an ignored file that the branch it moves to tracks.
/// Git refuses the switch itself,
/// so nothing is replaced and nothing has to be measured.
#[test]
fn a_head_move_keeps_an_ignored_file_the_target_branch_tracks() {
    let fixture: Fixture = fixture("discard-ignored-head-move");
    let repo: PathBuf = repository_with_ignored_work(&fixture, OsStr::new("repo"));
    // A branch that tracks the environment file the person keeps locally.
    git(
        &fixture,
        repo.as_path(),
        &["checkout", "--quiet", "-b", "tracks"],
    );
    std::fs::write(repo.join(".env"), b"the tracked version\n").expect("tracked environment file");
    git(&fixture, repo.as_path(), &["add", "--force", "--", ".env"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=tracks"],
    );
    git(&fixture, repo.as_path(), &["checkout", "--quiet", "main"]);
    keep_ignored_work(repo.as_path());
    let person_value: &[u8] = b"SECRET=the person value\n";
    for arguments in [
        vec!["checkout", "tracks"],
        vec!["switch", "tracks"],
        vec!["checkout", "--no-overwrite-ignore", "tracks"],
    ] {
        let observed: Observed = run_wrapped(&fixture, repo.as_path(), arguments.as_slice());
        assert!(
            !rejected_by_policy(&observed),
            "{arguments:?} was rejected by the policy instead of by Git: {}",
            stderr_of(&observed)
        );
        assert_ne!(
            observed.code,
            Some(0),
            "{arguments:?} replaced the ignored file"
        );
        assert_eq!(
            std::fs::read(repo.join(".env")).expect("ignored file"),
            person_value,
            "{arguments:?} replaced the ignored file"
        );
        assert_eq!(
            branch_of(&fixture, repo.as_path()),
            "main",
            "{arguments:?} switched anyway"
        );
        assert!(
            stderr_of(&observed).contains(".env"),
            "{arguments:?}: {}",
            stderr_of(&observed)
        );
    }
    // A branch that does not track the ignored file switches as it always did.
    git(&fixture, repo.as_path(), &["branch", "free"]);
    let free: Observed = run_wrapped(&fixture, repo.as_path(), &["checkout", "free"]);
    assert_eq!(free.code, Some(0), "{}", stderr_of(&free));
    assert_eq!(branch_of(&fixture, repo.as_path()), "free");
    assert_eq!(
        std::fs::read(repo.join(".env")).expect("ignored file"),
        person_value
    );
    git(&fixture, repo.as_path(), &["checkout", "--quiet", "main"]);
    // Nothing would be lost, so the person's own spelling keeps working.
    std::fs::remove_file(repo.join(".env")).expect("drop the ignored file");
    for arguments in [vec!["checkout", "tracks"], vec!["switch", "tracks"]] {
        let observed: Observed = run_wrapped(&fixture, repo.as_path(), arguments.as_slice());
        assert_eq!(
            observed.code,
            Some(0),
            "{arguments:?}: {}",
            stderr_of(&observed)
        );
        assert_eq!(
            branch_of(&fixture, repo.as_path()),
            "tracks",
            "{arguments:?}"
        );
        git(&fixture, repo.as_path(), &["checkout", "--quiet", "main"]);
    }
    // A person who says out loud that the ignored file may be replaced still replaces it.
    keep_ignored_work(repo.as_path());
    let explicit: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &["checkout", "--overwrite-ignore", "tracks"],
    );
    assert_eq!(explicit.code, Some(0), "{}", stderr_of(&explicit));
    assert_eq!(branch_of(&fixture, repo.as_path()), "tracks");
    assert_eq!(
        std::fs::read(repo.join(".env")).expect("ignored file"),
        b"the tracked version\n"
    );
    remove(&fixture);
}

/// A repository whose `tracks` branch holds the environment file the person also keeps locally,
/// with a linked worktree on its own branch,
/// where the local content is written again.
fn repository_that_tracks_an_ignored_file(fixture: &Fixture) -> (PathBuf, PathBuf) {
    let repo: PathBuf = repository_with_ignored_work(fixture, OsStr::new("repo"));
    git(
        fixture,
        repo.as_path(),
        &["checkout", "--quiet", "-b", "tracks"],
    );
    std::fs::write(repo.join(".env"), b"the tracked version\n").expect("tracked environment file");
    git(fixture, repo.as_path(), &["add", "--force", "--", ".env"]);
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=tracks"],
    );
    git(fixture, repo.as_path(), &["checkout", "--quiet", "main"]);
    let linked: PathBuf = fixture.root.join("linked");
    git(
        fixture,
        repo.as_path(),
        &["worktree", "add", "--quiet", "-b", "side", "../linked"],
    );
    keep_ignored_work(linked.as_path());
    return (repo, linked);
}

/// A forced `checkout`,
/// a forced `switch` and a hard `reset` replace an ignored file the target tree tracks,
/// and the ignored file is where a person keeps their environment and their local secrets,
/// so the guard reads the target tree and the ignored paths and refuses while they share a path.
#[test]
fn a_forced_head_move_keeps_an_ignored_file_the_target_branch_tracks() {
    let fixture: Fixture = fixture("discard-forced-ignored");
    let (repo, linked): (PathBuf, PathBuf) = repository_that_tracks_an_ignored_file(&fixture);
    let person_value: &[u8] = b"SECRET=the person value\n";
    // What real Git does with the same command, so the loss the guard prevents is measured and not presumed.
    let replaced: Observed = run_direct(
        &fixture,
        linked.as_path(),
        &["checkout", "--force", "tracks"],
    );
    assert_eq!(replaced.code, Some(0), "{}", stderr_of(&replaced));
    assert_eq!(
        std::fs::read(linked.join(".env")).expect("ignored file"),
        b"the tracked version\n",
        "real Git kept the ignored file, so this control proves nothing"
    );
    git(&fixture, linked.as_path(), &["checkout", "--force", "side"]);
    keep_ignored_work(linked.as_path());
    for arguments in [
        vec!["checkout", "--force", "tracks"],
        vec!["switch", "--force", "tracks"],
        vec!["reset", "--hard", "tracks"],
    ] {
        let observed: Observed = run_wrapped(&fixture, linked.as_path(), arguments.as_slice());
        assert!(
            rejected_by_policy(&observed),
            "{arguments:?} replaced the ignored file: {}",
            stderr_of(&observed)
        );
        assert_eq!(
            std::fs::read(linked.join(".env")).expect("ignored file"),
            person_value,
            "{arguments:?} replaced the ignored file"
        );
        assert!(
            stderr_of(&observed).contains(".env"),
            "{arguments:?}: {}",
            stderr_of(&observed)
        );
    }
    // The line names what the refusal saw, so a reader knows which paths were at stake.
    let audit: PathBuf = repo.join(".git/monochromatic-git-policy-cli-audit.jsonl");
    let text: String = std::fs::read_to_string(&audit).expect("audit file");
    let last: &str = text.lines().last().expect("a last line");
    assert!(last.contains("\"form\":\"ResetHard\""), "{last}");
    assert!(last.contains("\"ignoredAndTracked\":\".env\""), "{last}");
    // A target tree that tracks no ignored path leaves the worktree nothing to lose, so the form runs.
    std::fs::remove_file(linked.join(".env")).expect("drop the ignored file");
    for arguments in [
        vec!["reset", "--hard", "side"],
        vec!["checkout", "--force", "tracks"],
    ] {
        let observed: Observed = run_wrapped(&fixture, linked.as_path(), arguments.as_slice());
        assert_eq!(
            observed.code,
            Some(0),
            "{arguments:?}: {}",
            stderr_of(&observed)
        );
    }
    remove(&fixture);
}

/// A stash entry the repository holds,
/// as the person reads it.
fn stash_entries(
    fixture: &Fixture,
    repo: &std::path::Path,
) -> String {
    let output: std::process::Output = git(fixture, repo, &["stash", "list"]);
    return String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
}

/// What:
///  A repository whose base commit tracks `.env`,
///  while both tips of `work` and `other` remove it,
///  and a linked worktree on `work` where `.env` is an ignored file of the person's.
/// Why:
///  `git checkout -f work...other` and `git switch -f --detach work...other` write the merge base's tree,
///  which tracks `.env`,
///  while `git ls-tree work...other` refuses the range;
///  the person's ignored file stands where the merge base writes its own.
fn repository_whose_merge_base_tracks_an_ignored_file(fixture: &Fixture) -> (PathBuf, PathBuf) {
    let repo: PathBuf = repository(fixture, OsStr::new("repo"));
    std::fs::write(repo.join(".gitignore"), b".env\n").expect("ignore file");
    std::fs::write(repo.join("tracked.txt"), b"tracked\n").expect("tracked file");
    std::fs::write(repo.join(".env"), b"the merge base value\n").expect("the ignored file");
    git(
        fixture,
        repo.as_path(),
        &["add", "--", ".gitignore", "tracked.txt"],
    );
    git(fixture, repo.as_path(), &["add", "--force", "--", ".env"]);
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    git(fixture, repo.as_path(), &["branch", "work"]);
    git(fixture, repo.as_path(), &["checkout", "--quiet", "work"]);
    git(fixture, repo.as_path(), &["rm", "--quiet", "--", ".env"]);
    std::fs::write(repo.join("work.txt"), b"work\n").expect("the work tip's file");
    git(fixture, repo.as_path(), &["add", "--", "work.txt"]);
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=work"],
    );
    git(fixture, repo.as_path(), &["checkout", "--quiet", "main"]);
    git(
        fixture,
        repo.as_path(),
        &["checkout", "--quiet", "-b", "other"],
    );
    git(fixture, repo.as_path(), &["rm", "--quiet", "--", ".env"]);
    std::fs::write(repo.join("other.txt"), b"other\n").expect("the other tip's file");
    git(fixture, repo.as_path(), &["add", "--", "other.txt"]);
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=other"],
    );
    let linked: PathBuf = fixture.root.join("linked");
    git(
        fixture,
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "side",
            "../linked",
            "work",
        ],
    );
    return (repo, linked);
}

/// What:
///  A forced `checkout` or `switch` of a name that is both a branch and a tag keeps the ignored file
///  the branch's tree tracks,
///  while a reset of that name reads the tag's tree.
/// Why:
///  `git checkout -f tracks` and `git switch -f tracks` write the branch's tree while `git ls-tree tracks`
///  takes the tag's;
///  a guard that listed the literal word asks about the tag's paths and lets the person's ignored file be
///  replaced with no copy.
///  `git reset --hard tracks` writes the tag's tree,
///  the same tree the listing names,
///  so it stays allowed.
#[test]
fn a_forced_checkout_of_a_name_both_a_branch_and_a_tag_keeps_the_ignored_file_the_branch_tracks() {
    let fixture: Fixture = fixture("discard-branch-and-tag");
    let (repo, linked): (PathBuf, PathBuf) = repository_that_tracks_an_ignored_file(&fixture);
    git(&fixture, repo.as_path(), &["tag", "tracks", "main"]);
    let person: &[u8] = b"SECRET=the person value\n";
    let replaced: Observed = run_direct(
        &fixture,
        linked.as_path(),
        &["checkout", "--force", "tracks"],
    );
    assert_eq!(replaced.code, Some(0), "{}", stderr_of(&replaced));
    assert_eq!(
        std::fs::read(linked.join(".env")).expect("ignored file"),
        b"the tracked version\n",
        "real Git kept the ignored file, so this control proves nothing"
    );
    git(&fixture, linked.as_path(), &["checkout", "--force", "side"]);
    keep_ignored_work(linked.as_path());
    for arguments in [
        vec!["checkout", "--force", "tracks"],
        vec!["switch", "--force", "tracks"],
    ] {
        let observed: Observed = run_wrapped(&fixture, linked.as_path(), arguments.as_slice());
        assert!(
            rejected_by_policy(&observed),
            "{arguments:?} replaced the ignored file: {}",
            stderr_of(&observed)
        );
        assert_eq!(
            std::fs::read(linked.join(".env")).expect("ignored file"),
            person,
            "{arguments:?} replaced the ignored file"
        );
        assert!(
            stderr_of(&observed).contains(".env"),
            "{arguments:?}: {}",
            stderr_of(&observed)
        );
    }
    let reset: Observed = run_wrapped(&fixture, linked.as_path(), &["reset", "--hard", "tracks"]);
    assert_eq!(reset.code, Some(0), "{}", stderr_of(&reset));
    assert!(!rejected_by_policy(&reset), "{}", stderr_of(&reset));
    assert_eq!(
        std::fs::read(linked.join(".env")).expect("ignored file"),
        person
    );
    remove(&fixture);
}

/// What:
///  A forced `checkout` or `switch` of a symmetric range keeps the ignored file the merge base's tree tracks,
///  and runs where no entry stands at a path that tree writes.
/// Why:
///  `git checkout -f work...other` and `git switch -f --detach work...other` write the merge base's tree
///  while `git ls-tree work...other` refuses the range;
///  a guard that refuses the listing refuses even a clean worktree,
///  and reads no path a person's file stands at.
#[test]
fn a_forced_form_of_a_symmetric_range_reads_the_merge_base_tree() {
    let fixture: Fixture = fixture("discard-range-tree");
    let (_repo, linked): (PathBuf, PathBuf) =
        repository_whose_merge_base_tracks_an_ignored_file(&fixture);
    let person: &[u8] = b"SECRET=the person value\n";
    std::fs::write(linked.join(".env"), person).expect("the person's ignored file");
    let replaced: Observed = run_direct(
        &fixture,
        linked.as_path(),
        &["checkout", "--force", "work...other"],
    );
    assert_eq!(replaced.code, Some(0), "{}", stderr_of(&replaced));
    assert_eq!(
        std::fs::read(linked.join(".env")).expect("ignored file"),
        b"the merge base value\n",
        "real Git kept the ignored file, so this control proves nothing"
    );
    for arguments in [
        vec!["checkout", "--force", "work...other"],
        vec!["switch", "--force", "--detach", "work...other"],
    ] {
        git(&fixture, linked.as_path(), &["checkout", "--force", "side"]);
        std::fs::write(linked.join(".env"), person).expect("the person's ignored file");
        let observed: Observed = run_wrapped(&fixture, linked.as_path(), arguments.as_slice());
        assert!(
            rejected_by_policy(&observed),
            "{arguments:?} did not refuse the ignored file: {}",
            stderr_of(&observed)
        );
        assert_eq!(
            std::fs::read(linked.join(".env")).expect("ignored file"),
            person,
            "{arguments:?} replaced the ignored file"
        );
        assert!(
            stderr_of(&observed).contains(".env"),
            "{arguments:?}: {}",
            stderr_of(&observed)
        );
    }
    git(&fixture, linked.as_path(), &["checkout", "--force", "side"]);
    std::fs::remove_file(linked.join(".env")).expect("drop the ignored file");
    let clean: Observed = run_wrapped(
        &fixture,
        linked.as_path(),
        &["checkout", "--force", "work...other"],
    );
    assert_eq!(clean.code, Some(0), "{}", stderr_of(&clean));
    assert!(!rejected_by_policy(&clean), "{}", stderr_of(&clean));
    remove(&fixture);
}

/// What:
///  A word that names a tree in front of a whole-tree form is left for Git's own refusal,
///  which writes nothing,
///  so the person's ignored file is not the guard's to keep.
/// Why:
///  `git checkout -f tracks^{tree}`,
///  `git switch -f --detach tracks:` and `git reset --hard tracks^{tree}` name a tree object,
///  not a commit,
///  and Git refuses each before writing;
///  a guard that listed the tree refused a command Git would not have run.
#[test]
fn a_whole_tree_form_given_a_tree_object_is_left_to_gits_refusal() {
    let fixture: Fixture = fixture("discard-tree-not-commit");
    let (_repo, linked): (PathBuf, PathBuf) = repository_that_tracks_an_ignored_file(&fixture);
    let person: &[u8] = b"SECRET=the person value\n";
    keep_ignored_work(linked.as_path());
    for word in ["tracks^{tree}", "tracks:"] {
        for before in [
            vec!["checkout", "--force"],
            vec!["switch", "--force", "--detach"],
            vec!["reset", "--hard"],
        ] {
            let mut arguments: Vec<&str> = before.clone();
            arguments.push(word);
            let observed: Observed = run_wrapped(&fixture, linked.as_path(), arguments.as_slice());
            assert!(
                !rejected_by_policy(&observed),
                "{arguments:?} was refused by the guard where Git writes nothing: {}",
                stderr_of(&observed)
            );
            assert_ne!(
                observed.code,
                Some(0),
                "{arguments:?} ran where Git refuses it"
            );
            let said: String = stderr_of(&observed);
            assert!(
                said.contains("non-commit") || said.contains("not a commit"),
                "{arguments:?}: Git's own refusal did not reach the person: {said}"
            );
            assert_eq!(
                std::fs::read(linked.join(".env")).expect("ignored file"),
                person
            );
        }
    }
    remove(&fixture);
}

/// What:
///  A forced `checkout` of a branch only a remote-tracking ref holds runs where nothing stands in its way.
/// Why:
///  Git's branch guess writes that branch's tree,
///  and a guard that refuses every word `git ls-tree` does not list refuses a command Git runs with nothing to lose;
///  the tree the guess writes still holds the ignored file,
///  so a person's file there is refused by entries.
#[test]
fn a_forced_checkout_of_a_remote_tracking_branch_runs_when_nothing_is_in_the_way() {
    let fixture: Fixture = fixture("discard-remote-tracking-clean");
    let found: RemoteTrackingBranch =
        repository_with_a_branch_only_a_remote_tracking_ref_holds(&fixture);
    let observed: Observed = run_wrapped(
        &fixture,
        found.linked.as_path(),
        &[
            "checkout",
            "--no-enforce-worktree-branch",
            "--force",
            "topic",
        ],
    );
    assert_eq!(observed.code, Some(0), "{}", stderr_of(&observed));
    assert!(!rejected_by_policy(&observed), "{}", stderr_of(&observed));
    assert_eq!(
        std::fs::read(found.linked.join("local.env")).expect("the branch's ignored file"),
        b"SECRET=from-the-topic-tree\n"
    );
    remove(&fixture);
}

/// `stash drop` and `stash clear` from a clean linked worktree discard a stash the whole repository shares,
/// so they are rejected while the repository holds one,
/// and run when it holds none.
#[test]
fn a_stash_drop_that_would_discard_the_repository_stash_is_rejected() {
    let fixture: Fixture = fixture("discard-stash-drop");
    let repo: PathBuf = repository_with_ignored_work(&fixture, OsStr::new("repo"));
    let linked: PathBuf = fixture.root.join("linked");
    git(
        &fixture,
        repo.as_path(),
        &["worktree", "add", "--quiet", "-b", "side", "../linked"],
    );
    // The person parks work in progress in the main worktree; the entry belongs to the repository.
    std::fs::write(repo.join("tracked.txt"), b"the person wrote this\n").expect("edit");
    git(
        &fixture,
        repo.as_path(),
        &["stash", "push", "--quiet", "--message", "the person work"],
    );
    assert_eq!(stash_entries(&fixture, repo.as_path()).lines().count(), 1);
    for arguments in [vec!["stash", "drop"], vec!["stash", "clear"]] {
        let observed: Observed = run_wrapped(&fixture, linked.as_path(), arguments.as_slice());
        assert!(
            rejected_by_policy(&observed),
            "{arguments:?} in a clean linked worktree: {}",
            stderr_of(&observed)
        );
        assert_eq!(
            stash_entries(&fixture, repo.as_path()).lines().count(),
            1,
            "{arguments:?} emptied the repository stash anyway"
        );
    }
    // The deliberate override still drops it.
    let hatch: Observed = run_wrapped(
        &fixture,
        linked.as_path(),
        &["stash", "--no-enforce-worktree", "drop"],
    );
    assert_eq!(hatch.code, Some(0), "{}", stderr_of(&hatch));
    assert_eq!(stash_entries(&fixture, repo.as_path()), "");
    // With no entry left, the same command runs: there is nothing to lose.
    let empty: Observed = run_wrapped(&fixture, linked.as_path(), &["stash", "drop"]);
    assert!(!rejected_by_policy(&empty), "{}", stderr_of(&empty));
    // Reading the stash stays available everywhere.
    for arguments in [vec!["stash", "list"], vec!["stash", "show"]] {
        let read: Observed = run_wrapped(&fixture, linked.as_path(), arguments.as_slice());
        assert!(
            !rejected_by_policy(&read),
            "{arguments:?}: {}",
            stderr_of(&read)
        );
    }
    remove(&fixture);
}

/// An alias reaches the guard of the command it expands to,
/// so the word on the command line cannot hide a form the guard rejects.
#[test]
fn an_alias_reaches_the_guard_of_the_command_it_expands_to() {
    let fixture: Fixture = fixture("discard-alias");
    let repo: PathBuf = repository_with_ignored_work(&fixture, OsStr::new("repo"));
    std::fs::write(repo.join("tracked.txt"), b"the person wrote this\n").expect("edit");
    // An alias given on this command line, and one the repository configures.
    for arguments in [
        vec!["-c", "alias.wipe=reset --hard", "wipe"],
        vec!["-c", "alias.sweep=clean -fdx", "sweep"],
    ] {
        let observed: Observed = run_wrapped(&fixture, repo.as_path(), arguments.as_slice());
        assert!(
            rejected_by_policy(&observed),
            "{arguments:?} reached no guard: {}",
            stderr_of(&observed)
        );
        assert_eq!(
            std::fs::read(repo.join("tracked.txt")).expect("tracked file"),
            b"the person wrote this\n",
            "{arguments:?} discarded the edit"
        );
        assert!(
            ignored_work_survives(repo.as_path()),
            "{arguments:?} deleted the ignored work"
        );
    }
    git(
        &fixture,
        repo.as_path(),
        &["config", "alias.wipe", "reset --hard"],
    );
    let configured: Observed = run_wrapped(&fixture, repo.as_path(), &["wipe"]);
    assert!(
        rejected_by_policy(&configured),
        "{}",
        stderr_of(&configured)
    );
    assert_eq!(
        std::fs::read(repo.join("tracked.txt")).expect("tracked file"),
        b"the person wrote this\n"
    );
    // The audit line names what Git will run, not the alias the person typed.
    let audit: PathBuf = repo.join(".git/monochromatic-git-policy-cli-audit.jsonl");
    let text: String = std::fs::read_to_string(&audit).expect("audit file");
    let last: &str = text.lines().last().expect("a last line");
    assert!(
        last.contains("\"arguments\":[\"reset\",\"--hard\"]"),
        "{last}"
    );
    // An alias to a command the guard allows still runs, and an unknown name is still Git's own error.
    git(
        &fixture,
        repo.as_path(),
        &["config", "alias.short", "status --short"],
    );
    let harmless: Observed = run_wrapped(&fixture, repo.as_path(), &["short"]);
    assert_eq!(harmless.code, Some(0), "{}", stderr_of(&harmless));
    assert!(String::from_utf8_lossy(harmless.stdout.as_slice()).contains("tracked.txt"));
    let unknown: Observed = run_wrapped(&fixture, repo.as_path(), &["no-such-subcommand"]);
    assert_ne!(unknown.code, Some(0));
    assert!(!rejected_by_policy(&unknown), "{}", stderr_of(&unknown));
    // A shell alias holds a shell command, which no reading of its text can judge. Git runs it with its own
    //  directory first on `PATH`, so the `git` inside it is real Git and not this wrapper: the guard cannot see it,
    //  and the wrapper forwards the alias as it always did. The control proves which `git` the shell finds, so the
    //  limit is measured and not guessed.
    git(
        &fixture,
        repo.as_path(),
        &["config", "alias.fixup", "!command -v git"],
    );
    let shell: Observed = run_wrapped(&fixture, repo.as_path(), &["fixup"]);
    assert_eq!(shell.code, Some(0), "{}", stderr_of(&shell));
    assert!(!rejected_by_policy(&shell), "{}", stderr_of(&shell));
    let found: String = String::from_utf8_lossy(shell.stdout.as_slice())
        .trim()
        .to_owned();
    assert!(
        found.ends_with("/git-core/git"),
        "the shell found {found}, not Git's own directory"
    );
    assert!(
        found != fixture.root.join("bin/git").display().to_string(),
        "the shell found this wrapper"
    );
    remove(&fixture);
}

/// The tool-cache exemption is chosen by chromapm's answer,
/// so a person sees the sentence that names the chromapm folder that exempted the repository.
#[test]
fn an_exempted_repository_says_which_chromapm_folder_exempted_it() {
    let fixture: Fixture = fixture("discard-exemption-notice");
    let cache: PathBuf = fixture.root.join("tool-cache");
    std::fs::create_dir_all(cache.as_path()).expect("cache folder");
    let repo: PathBuf = repository_with_ignored_work(&fixture, OsStr::new("tool-cache/repo"));
    std::fs::write(repo.join("tracked.txt"), b"the person wrote this\n").expect("edit");
    // The same command without a chromapm answer naming the folder is rejected and changes nothing.
    let guarded: Observed = run_wrapped(&fixture, repo.as_path(), &["reset", "--hard"]);
    assert!(rejected_by_policy(&guarded), "{}", stderr_of(&guarded));
    assert_eq!(
        std::fs::read(repo.join("tracked.txt")).expect("tracked file"),
        b"the person wrote this\n"
    );
    // An answer that names the folder exempts the repository, and the wrapper says so before Git runs.
    set_chromapm_cache_folders(&fixture, &[("fixture-tool", "cache", cache.as_path())]);
    let exempt: Observed = observe(
        wrapped(&fixture)
            .current_dir(repo.as_path())
            .args(["reset", "--hard"]),
        b"",
    );
    assert_eq!(exempt.code, Some(0), "{}", stderr_of(&exempt));
    let notice: String = stderr_of(&exempt);
    assert!(
        notice.contains("exempt from the worktree guard"),
        "{notice}"
    );
    assert!(notice.contains("fixture-tool cache"), "{notice}");
    assert!(
        notice.contains(cache.to_str().expect("utf-8 fixture path")),
        "{notice}"
    );
    assert!(notice.contains("Hint: "), "{notice}");
    assert_eq!(
        std::fs::read(repo.join("tracked.txt")).expect("tracked file"),
        b"one\n",
        "the exemption still lets the command run"
    );
    // The audit line names why as well.
    let audit: PathBuf = repo.join(".git/monochromatic-git-policy-cli-audit.jsonl");
    let text: String = std::fs::read_to_string(&audit).expect("audit file");
    let last: &str = text.lines().last().expect("a last line");
    assert!(last.contains("\"outcome\":\"exempt\""), "{last}");
    assert!(
        last.contains("\"exemptedBy\":\"fixture-tool cache\""),
        "{last}"
    );
    remove(&fixture);
}

/// The audit lines of a repository's common Git directory,
/// newest last.
fn audit_lines_of(repo: &std::path::Path) -> Vec<String> {
    let text: String =
        std::fs::read_to_string(repo.join(".git/monochromatic-git-policy-cli-audit.jsonl"))
            .unwrap_or_default();
    return text.lines().map(str::to_owned).collect();
}

/// `git worktree remove` runs as it always did,
/// and one audit line says what the removal took.
#[test]
fn a_worktree_removal_records_the_worktree_force_and_what_it_took() {
    let fixture: Fixture = fixture("audit-worktree-remove");
    let repo: PathBuf = repository_with_ignored_work(&fixture, OsStr::new("repo"));
    let linked: PathBuf = fixture.root.join("linked");
    git(
        &fixture,
        repo.as_path(),
        &["worktree", "add", "--quiet", "-b", "side", "../linked"],
    );
    std::fs::write(linked.join("tracked.txt"), b"the person wrote this\n").expect("edit");
    keep_ignored_work(linked.as_path());
    let removal: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &[
            "worktree",
            "remove",
            "--force",
            linked.to_str().expect("utf-8 fixture path"),
        ],
    );
    assert_eq!(removal.code, Some(0), "{}", stderr_of(&removal));
    assert!(!linked.exists(), "Git removed the worktree");
    let lines: Vec<String> = audit_lines_of(repo.as_path());
    let last: &str = lines.last().expect("one audit line for the removal");
    for field in [
        "\"form\":\"WorktreeRemove\"",
        "\"outcome\":\"logged\"",
        "\"worktree\":\"<the path>\"",
        "\"force\":true",
        // The whole ref, so the branch is restored by name without a second lookup.
        "\"head\":\"refs/heads/side\"",
        // A count is text, like every fact, so a reader never has to guess a JSON type per field.
        "\"changed\":\"1\"",
        "\"counted\":\"tracked changes only\"",
    ] {
        let rendered: String =
            field.replace("<the path>", linked.to_str().expect("utf-8 fixture path"));
        assert!(
            last.contains(rendered.as_str()),
            "{rendered} missing from {last}"
        );
    }
    remove(&fixture);
}

/// `git branch -D` runs as it always did,
/// and one audit line names the branch,
/// its commit and whether it was merged.
#[test]
fn a_branch_deletion_records_the_branch_its_commit_and_whether_it_was_merged() {
    let fixture: Fixture = fixture("audit-branch-delete");
    let repo: PathBuf = repository_with_ignored_work(&fixture, OsStr::new("repo"));
    // One branch whose commit nothing else reaches, and one already merged into `main`.
    git(
        &fixture,
        repo.as_path(),
        &["checkout", "--quiet", "-b", "gone"],
    );
    std::fs::write(repo.join("tracked.txt"), b"the lost commit\n").expect("edit");
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=gone", "--", "tracked.txt"],
    );
    let commit: String = String::from_utf8_lossy(
        git(&fixture, repo.as_path(), &["rev-parse", "gone"])
            .stdout
            .as_slice(),
    )
    .trim()
    .to_owned();
    git(&fixture, repo.as_path(), &["checkout", "--quiet", "main"]);
    git(&fixture, repo.as_path(), &["branch", "kept"]);
    let deletion: Observed = run_wrapped(&fixture, repo.as_path(), &["branch", "-D", "gone"]);
    assert_eq!(deletion.code, Some(0), "{}", stderr_of(&deletion));
    let last: String = audit_lines_of(repo.as_path())
        .last()
        .cloned()
        .expect("one audit line");
    for field in [
        "\"form\":\"BranchDelete\"",
        "\"outcome\":\"logged\"",
        "\"branch\":\"gone\"",
        format!("\"commit\":\"{commit}\"").as_str(),
        "\"merged\":false",
    ] {
        assert!(last.contains(field), "{field} missing from {last}");
    }
    // A branch that `main` already contains says so, so a reader can tell the two apart.
    let merged: Observed = run_wrapped(&fixture, repo.as_path(), &["branch", "-D", "kept"]);
    assert_eq!(merged.code, Some(0), "{}", stderr_of(&merged));
    let merged_line: String = audit_lines_of(repo.as_path())
        .last()
        .cloned()
        .expect("a second audit line");
    assert!(merged_line.contains("\"branch\":\"kept\""), "{merged_line}");
    assert!(merged_line.contains("\"merged\":true"), "{merged_line}");
    // Deleting nothing (a name that does not exist) writes no line and stays Git's own error.
    let before: usize = audit_lines_of(repo.as_path()).len();
    let missing: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &["branch", "-D", "no-such-branch"],
    );
    assert_ne!(missing.code, Some(0));
    assert_eq!(audit_lines_of(repo.as_path()).len(), before);
    remove(&fixture);
}

/// An alias is forwarded as the command it expands to,
/// so the transform that keeps an ignored file sees the same command the guard decided on.
#[test]
fn an_alias_reaches_the_transform_that_keeps_ignored_files() {
    let fixture: Fixture = fixture("discard-alias-transform");
    let repo: PathBuf = repository_with_ignored_work(&fixture, OsStr::new("repo"));
    git(
        &fixture,
        repo.as_path(),
        &["checkout", "--quiet", "-b", "tracks"],
    );
    std::fs::write(repo.join(".env"), b"the tracked version\n").expect("tracked environment file");
    git(&fixture, repo.as_path(), &["add", "--force", "--", ".env"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=tracks"],
    );
    git(&fixture, repo.as_path(), &["checkout", "--quiet", "main"]);
    keep_ignored_work(repo.as_path());
    let person_value: &[u8] = b"SECRET=the person value\n";
    // The same command by name, and through an alias configured in the repository.
    for arguments in [vec!["checkout", "tracks"], vec!["go"]] {
        if arguments[0] == "go" {
            git(
                &fixture,
                repo.as_path(),
                &["config", "alias.go", "checkout tracks"],
            );
        }
        let observed: Observed = run_wrapped(&fixture, repo.as_path(), arguments.as_slice());
        assert!(
            !rejected_by_policy(&observed),
            "{arguments:?} was rejected by the policy: {}",
            stderr_of(&observed)
        );
        assert_ne!(
            observed.code,
            Some(0),
            "{arguments:?} replaced the ignored file"
        );
        assert_eq!(
            std::fs::read(repo.join(".env")).expect("ignored file"),
            person_value,
            "{arguments:?} replaced the ignored file"
        );
        assert_eq!(
            branch_of(&fixture, repo.as_path()),
            "main",
            "{arguments:?} switched anyway"
        );
        assert!(
            stderr_of(&observed).contains(".env"),
            "{arguments:?}: {}",
            stderr_of(&observed)
        );
    }
    // The alias reaches the guard too, so a form the guard rejects is rejected through it.
    git(
        &fixture,
        repo.as_path(),
        &["config", "alias.wipe", "reset --hard"],
    );
    std::fs::write(repo.join("tracked.txt"), b"the person wrote this\n").expect("edit");
    let wiped: Observed = run_wrapped(&fixture, repo.as_path(), &["wipe"]);
    assert!(rejected_by_policy(&wiped), "{}", stderr_of(&wiped));
    assert_eq!(
        std::fs::read(repo.join("tracked.txt")).expect("tracked file"),
        b"the person wrote this\n"
    );
    remove(&fixture);
}

/// A clean that deletes ignored files and carries its own exclusion patterns is measured with those patterns,
/// because Git applies them to the set it deletes.
#[test]
fn a_clean_with_an_exclusion_is_measured_with_that_exclusion() {
    let fixture: Fixture = fixture("discard-clean-exclude");
    let repo: PathBuf = repository_with_ignored_work(&fixture, OsStr::new("repo"));
    let linked: PathBuf = fixture.root.join("linked");
    git(
        &fixture,
        repo.as_path(),
        &["worktree", "add", "--quiet", "-b", "side", "../linked"],
    );
    std::fs::write(linked.join("notes.txt"), b"the person notes\n").expect("untracked file");
    // What real Git does with the same command, so the deletion the guard prevents is measured and not presumed.
    let deleted: Observed = run_direct(
        &fixture,
        linked.as_path(),
        &["clean", "--force", "-X", "--exclude=notes.txt"],
    );
    assert_eq!(deleted.code, Some(0), "{}", stderr_of(&deleted));
    assert!(
        !linked.join("notes.txt").exists(),
        "real Git kept the file, so this control proves nothing"
    );
    for exclusion in [
        vec!["--exclude=notes.txt"],
        vec!["--exclude", "notes.txt"],
        vec!["-e", "notes.txt"],
        vec!["-enotes.txt"],
    ] {
        std::fs::write(linked.join("notes.txt"), b"the person notes\n").expect("untracked file");
        let mut arguments: Vec<&str> = vec!["clean", "--force", "-X"];
        arguments.extend(exclusion.iter().copied());
        let observed: Observed = run_wrapped(&fixture, linked.as_path(), arguments.as_slice());
        assert!(
            rejected_by_policy(&observed),
            "{arguments:?} deleted the file: {}",
            stderr_of(&observed)
        );
        assert!(
            linked.join("notes.txt").exists(),
            "{arguments:?} deleted the excluded file anyway"
        );
    }
    // Nothing to delete is nothing to refuse: the same spelling runs where the excluded path is absent.
    std::fs::remove_file(linked.join("notes.txt")).expect("drop the untracked file");
    let empty: Observed = run_wrapped(
        &fixture,
        linked.as_path(),
        &["clean", "--force", "-X", "--exclude=notes.txt"],
    );
    assert_eq!(empty.code, Some(0), "{}", stderr_of(&empty));
    // The ignored work the same spelling deletes is no longer a reason to refuse it, so it runs and goes.
    keep_ignored_work(linked.as_path());
    let deleting: Observed = run_wrapped(
        &fixture,
        linked.as_path(),
        &["clean", "--force", "-X", "--exclude=notes.txt"],
    );
    assert!(!rejected_by_policy(&deleting), "{}", stderr_of(&deleting));
    assert_eq!(deleting.code, Some(0), "{}", stderr_of(&deleting));
    assert!(
        !ignored_work_survives(linked.as_path()),
        "the ignored work stayed"
    );
    remove(&fixture);
}

/// The escape keeps the audit line of a form that is only recorded:
/// the owner asked for the line,
///  and the hatch skips the policy that would otherwise write it.
#[test]
fn an_escaped_recorded_form_still_leaves_its_audit_line() {
    let fixture: Fixture = fixture("audit-escaped-recorded");
    let repo: PathBuf = repository_with_ignored_work(&fixture, OsStr::new("repo"));
    // A branch whose commit nothing else reaches, deleted under the hatch.
    git(
        &fixture,
        repo.as_path(),
        &["checkout", "--quiet", "-b", "gone"],
    );
    std::fs::write(repo.join("tracked.txt"), b"the lost commit\n").expect("edit");
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=gone", "--", "tracked.txt"],
    );
    let commit: String = String::from_utf8_lossy(
        git(&fixture, repo.as_path(), &["rev-parse", "gone"])
            .stdout
            .as_slice(),
    )
    .trim()
    .to_owned();
    git(&fixture, repo.as_path(), &["checkout", "--quiet", "main"]);
    let deletion: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &["branch", "--no-enforce-worktree", "-D", "gone"],
    );
    assert_eq!(deletion.code, Some(0), "{}", stderr_of(&deletion));
    let lines: Vec<String> = audit_lines_of(repo.as_path());
    let last: &str = lines.last().expect("the deletion left a line");
    for field in [
        "\"form\":\"BranchDelete\"",
        "\"outcome\":\"logged\"",
        "\"branch\":\"gone\"",
        format!("\"commit\":\"{commit}\"").as_str(),
    ] {
        assert!(last.contains(field), "{field} missing from {last}");
    }
    // The same for a removal under the hatch, which would otherwise leave nothing either.
    let linked: PathBuf = fixture.root.join("linked");
    git(
        &fixture,
        repo.as_path(),
        &["worktree", "add", "--quiet", "-b", "side", "../linked"],
    );
    let removal: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &[
            "worktree",
            "--no-enforce-worktree",
            "remove",
            "--force",
            linked.to_str().expect("utf-8 fixture path"),
        ],
    );
    assert_eq!(removal.code, Some(0), "{}", stderr_of(&removal));
    assert!(!linked.exists(), "Git removed the worktree");
    let after: Vec<String> = audit_lines_of(repo.as_path());
    assert_eq!(after.len(), lines.len() + 1, "{after:?}");
    let removal_line: &str = after.last().expect("the removal left a line");
    for field in [
        "\"form\":\"WorktreeRemove\"",
        "\"outcome\":\"logged\"",
        "\"head\":\"refs/heads/side\"",
    ] {
        assert!(
            removal_line.contains(field),
            "{field} missing from {removal_line}"
        );
    }
    remove(&fixture);
}

/// A record of a recorded form is written before Git runs,
/// so it says that,
///  and a reader cannot take it for the result:
/// a deletion Git refused leaves the same line as one it ran.
#[test]
fn a_recorded_form_says_its_line_was_written_before_git_ran() {
    let fixture: Fixture = fixture("audit-before-git");
    let repo: PathBuf = repository_with_ignored_work(&fixture, OsStr::new("repo"));
    // A branch whose commit nothing else reaches and that no upstream has: `-d` refuses to delete it.
    git(
        &fixture,
        repo.as_path(),
        &["checkout", "--quiet", "-b", "gone"],
    );
    std::fs::write(repo.join("tracked.txt"), b"the lost commit\n").expect("edit");
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=gone", "--", "tracked.txt"],
    );
    git(&fixture, repo.as_path(), &["checkout", "--quiet", "main"]);
    let refused: Observed = run_wrapped(&fixture, repo.as_path(), &["branch", "-d", "gone"]);
    assert_ne!(refused.code, Some(0), "Git refuses an unmerged branch");
    assert_eq!(
        String::from_utf8_lossy(
            git(&fixture, repo.as_path(), &["branch", "--list", "gone"])
                .stdout
                .as_slice()
        ),
        "  gone\n",
        "the branch is still there"
    );
    let refused_line: String = audit_lines_of(repo.as_path())
        .last()
        .cloned()
        .expect("the line of a refused deletion");
    for field in [
        "\"form\":\"BranchDelete\"",
        "\"outcome\":\"logged\"",
        "\"branch\":\"gone\"",
        "\"writtenBeforeGitRuns\":true",
    ] {
        assert!(
            refused_line.contains(field),
            "{field} missing from {refused_line}"
        );
    }
    // A deletion Git runs leaves the same statement, because the line still cannot know what Git did.
    let deleted: Observed = run_wrapped(&fixture, repo.as_path(), &["branch", "-D", "gone"]);
    assert_eq!(deleted.code, Some(0), "{}", stderr_of(&deleted));
    let deleted_line: String = audit_lines_of(repo.as_path())
        .last()
        .cloned()
        .expect("the line of a run deletion");
    assert!(
        deleted_line.contains("\"writtenBeforeGitRuns\":true"),
        "{deleted_line}"
    );
    // A removal Git refuses keeps the worktree and says the same about its line.
    let linked: PathBuf = fixture.root.join("linked");
    git(
        &fixture,
        repo.as_path(),
        &["worktree", "add", "--quiet", "-b", "side", "../linked"],
    );
    std::fs::write(linked.join("tracked.txt"), b"the person wrote this\n").expect("edit");
    let kept: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &[
            "worktree",
            "remove",
            linked.to_str().expect("utf-8 fixture path"),
        ],
    );
    assert_ne!(
        kept.code,
        Some(0),
        "Git refuses a dirty worktree without --force"
    );
    assert!(linked.exists(), "the worktree is still there");
    let kept_line: String = audit_lines_of(repo.as_path())
        .last()
        .cloned()
        .expect("the line of a refused removal");
    for field in [
        "\"form\":\"WorktreeRemove\"",
        "\"writtenBeforeGitRuns\":true",
        "\"head\":\"refs/heads/side\"",
    ] {
        assert!(
            kept_line.contains(field),
            "{field} missing from {kept_line}"
        );
    }
    // A decision the policy makes carries no such field: it says what the wrapper did, before Git was asked to run.
    git(
        &fixture,
        linked.as_path(),
        &["checkout", "--quiet", "--", "tracked.txt"],
    );
    let allowed: Observed = run_wrapped(
        &fixture,
        linked.as_path(),
        &["restore", "--staged", "tracked.txt"],
    );
    assert_eq!(allowed.code, Some(0), "{}", stderr_of(&allowed));
    let allowed_line: String = audit_lines_of(repo.as_path())
        .last()
        .cloned()
        .expect("the line of a decision");
    assert!(
        allowed_line.contains("\"outcome\":\"allowed\""),
        "{allowed_line}"
    );
    assert!(
        !allowed_line.contains("writtenBeforeGitRuns"),
        "{allowed_line}"
    );
    remove(&fixture);
}

/// A deletion of a remote-tracking branch records that reference and its own commit,
/// not the local branch of the same name.
#[test]
fn a_remote_tracking_deletion_records_the_reference_it_deleted() {
    let fixture: Fixture = fixture("audit-branch-delete-remotes");
    let repo: PathBuf = repository_with_ignored_work(&fixture, OsStr::new("repo"));
    // A local branch named like the remote-tracking one, and a remote-tracking ref on another commit.
    git(&fixture, repo.as_path(), &["branch", "origin/gone"]);
    let local: String = String::from_utf8_lossy(
        git(&fixture, repo.as_path(), &["rev-parse", "origin/gone"])
            .stdout
            .as_slice(),
    )
    .trim()
    .to_owned();
    std::fs::write(repo.join("tracked.txt"), b"the remote commit\n").expect("edit");
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=remote", "--", "tracked.txt"],
    );
    let remote: String = String::from_utf8_lossy(
        git(&fixture, repo.as_path(), &["rev-parse", "HEAD"])
            .stdout
            .as_slice(),
    )
    .trim()
    .to_owned();
    assert_ne!(local, remote, "the control needs two different commits");
    git(
        &fixture,
        repo.as_path(),
        &["update-ref", "refs/remotes/origin/gone", remote.as_str()],
    );
    for spelling in [
        vec!["branch", "--remotes", "-D", "origin/gone"],
        vec!["branch", "--remote", "-D", "origin/gone"],
        vec!["branch", "-rD", "origin/gone"],
    ] {
        // The remote-tracking ref is there again before each spelling, and the local branch never moves.
        git(
            &fixture,
            repo.as_path(),
            &["update-ref", "refs/remotes/origin/gone", remote.as_str()],
        );
        let deletion: Observed = run_wrapped(&fixture, repo.as_path(), spelling.as_slice());
        assert_eq!(
            deletion.code,
            Some(0),
            "{spelling:?}: {}",
            stderr_of(&deletion)
        );
        let line: String = audit_lines_of(repo.as_path())
            .last()
            .cloned()
            .expect("one audit line");
        for field in [
            "\"branch\":\"origin/gone\"",
            "\"reference\":\"refs/remotes/origin/gone\"",
            format!("\"commit\":\"{remote}\"").as_str(),
        ] {
            assert!(
                line.contains(field),
                "{spelling:?}: {field} missing from {line}"
            );
        }
        assert!(
            !line.contains(local.as_str()),
            "{spelling:?}: the local commit is in {line}"
        );
        // Git deleted the remote-tracking ref and left the local branch where it was.
        let listed: String = String::from_utf8_lossy(
            git(
                &fixture,
                repo.as_path(),
                &["for-each-ref", "--format=%(refname)", "refs/remotes"],
            )
            .stdout
            .as_slice(),
        )
        .trim()
        .to_owned();
        assert_eq!(listed, "", "{spelling:?} left a remote-tracking ref");
        assert_eq!(
            String::from_utf8_lossy(
                git(
                    &fixture,
                    repo.as_path(),
                    &["rev-parse", "refs/heads/origin/gone"]
                )
                .stdout
                .as_slice()
            )
            .trim()
            .to_owned(),
            local,
            "{spelling:?} moved the local branch"
        );
    }
    // A remote-tracking name the local branch does not have still records the reference it deleted.
    git(
        &fixture,
        repo.as_path(),
        &["update-ref", "refs/remotes/origin/other", remote.as_str()],
    );
    let other: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &["branch", "-r", "-D", "origin/other"],
    );
    assert_eq!(other.code, Some(0), "{}", stderr_of(&other));
    let other_line: String = audit_lines_of(repo.as_path())
        .last()
        .cloned()
        .expect("one audit line");
    assert!(
        other_line.contains("\"reference\":\"refs/remotes/origin/other\""),
        "{other_line}"
    );
    assert!(other_line.contains(remote.as_str()), "{other_line}");
    remove(&fixture);
}

/// A remote-tracking deletion of the upstream mark records the reference Git expanded it to,
/// and a fully qualified operand,
///  which Git refuses,
///  leaves no line.
#[test]
fn a_remote_tracking_deletion_of_the_upstream_mark_records_what_git_deleted() {
    let fixture: Fixture = fixture("audit-branch-delete-upstream");
    let repo: PathBuf = repository_with_ignored_work(&fixture, OsStr::new("repo"));
    let commit: String = String::from_utf8_lossy(
        git(&fixture, repo.as_path(), &["rev-parse", "main"])
            .stdout
            .as_slice(),
    )
    .trim()
    .to_owned();
    // An upstream stored as a remote-tracking reference, which is what a remote-tracking deletion expands `@{u}` to.
    let place: String = repo.display().to_string();
    git(
        &fixture,
        repo.as_path(),
        &["config", "remote.origin.url", place.as_str()],
    );
    git(
        &fixture,
        repo.as_path(),
        &[
            "config",
            "remote.origin.fetch",
            "+refs/heads/*:refs/remotes/origin/*",
        ],
    );
    git(
        &fixture,
        repo.as_path(),
        &["config", "branch.main.remote", "origin"],
    );
    git(
        &fixture,
        repo.as_path(),
        &["config", "branch.main.merge", "refs/heads/main"],
    );
    git(
        &fixture,
        repo.as_path(),
        &["update-ref", "refs/remotes/origin/main", commit.as_str()],
    );
    // The control: Git itself expands the mark to the reference the line must name.
    assert_eq!(
        String::from_utf8_lossy(
            git(
                &fixture,
                repo.as_path(),
                &["rev-parse", "--symbolic-full-name", "@{u}"]
            )
            .stdout
            .as_slice()
        )
        .trim(),
        "refs/remotes/origin/main",
        "the control needs @{{u}} to name the remote-tracking ref"
    );
    let deletion: Observed = run_wrapped(&fixture, repo.as_path(), &["branch", "-r", "-D", "@{u}"]);
    assert_eq!(deletion.code, Some(0), "{}", stderr_of(&deletion));
    let line: String = audit_lines_of(repo.as_path())
        .last()
        .cloned()
        .expect("one audit line");
    for field in [
        "\"branch\":\"origin/main\"",
        "\"reference\":\"refs/remotes/origin/main\"",
        format!("\"commit\":\"{commit}\"").as_str(),
    ] {
        assert!(line.contains(field), "{field} missing from {line}");
    }
    assert_eq!(
        String::from_utf8_lossy(
            git(
                &fixture,
                repo.as_path(),
                &["for-each-ref", "--format=%(refname)", "refs/remotes"]
            )
            .stdout
            .as_slice()
        )
        .trim(),
        "",
        "Git deleted the remote-tracking ref"
    );
    // A fully qualified operand is no mark: Git prefixes it again, deletes nothing, and no line is written.
    git(
        &fixture,
        repo.as_path(),
        &["update-ref", "refs/remotes/origin/other", commit.as_str()],
    );
    let before: usize = audit_lines_of(repo.as_path()).len();
    let refused: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &["branch", "-r", "-D", "refs/remotes/origin/other"],
    );
    assert_ne!(
        refused.code,
        Some(0),
        "Git refuses a fully qualified remote-tracking operand"
    );
    assert_eq!(
        String::from_utf8_lossy(
            git(
                &fixture,
                repo.as_path(),
                &["for-each-ref", "--format=%(refname)", "refs/remotes"]
            )
            .stdout
            .as_slice()
        )
        .trim(),
        "refs/remotes/origin/other",
        "the control needs the reference to survive"
    );
    assert_eq!(
        audit_lines_of(repo.as_path()).len(),
        before,
        "a deletion that deleted nothing wrote {:?}",
        audit_lines_of(repo.as_path())
    );
    remove(&fixture);
}

/// A repository whose `tracks` branch holds a file under a directory the ignore rules hide,
/// and a linked worktree that holds the person's file where that directory must go.
fn repository_whose_target_needs_a_directory(fixture: &Fixture) -> (PathBuf, PathBuf) {
    let repo: PathBuf = repository(fixture, OsStr::new("repo"));
    std::fs::write(repo.join(".gitignore"), b"private\n").expect("ignore file");
    std::fs::write(repo.join("tracked.txt"), b"one\n").expect("tracked file");
    git(
        fixture,
        repo.as_path(),
        &["add", "--", ".gitignore", "tracked.txt"],
    );
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=files"],
    );
    git(
        fixture,
        repo.as_path(),
        &["checkout", "--quiet", "-b", "tracks"],
    );
    std::fs::create_dir(repo.join("private")).expect("directory");
    std::fs::write(repo.join("private/config.txt"), b"the tracked version\n")
        .expect("tracked file");
    git(
        fixture,
        repo.as_path(),
        &["add", "--force", "--", "private/config.txt"],
    );
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=tracks"],
    );
    git(fixture, repo.as_path(), &["checkout", "--quiet", "main"]);
    let linked: PathBuf = fixture.root.join("linked");
    git(
        fixture,
        repo.as_path(),
        &["worktree", "add", "--quiet", "-b", "side", "../linked"],
    );
    std::fs::write(linked.join("private"), b"the person file\n").expect("ignored file");
    return (repo, linked);
}

/// A forced form whose target needs a directory where the worktree has an ignored file removes that file,
/// so the guard refuses and names it.
#[test]
fn a_forced_form_keeps_an_ignored_file_where_the_target_needs_a_directory() {
    let fixture: Fixture = fixture("discard-ignored-ancestor");
    let (repo, linked): (PathBuf, PathBuf) = repository_whose_target_needs_a_directory(&fixture);
    for arguments in [
        vec!["reset", "--hard", "tracks"],
        vec!["checkout", "--force", "tracks"],
        vec!["switch", "--force", "tracks"],
    ] {
        let observed: Observed = run_wrapped(&fixture, linked.as_path(), arguments.as_slice());
        assert!(
            rejected_by_policy(&observed),
            "{arguments:?} removed the ignored file: {}",
            stderr_of(&observed)
        );
        assert_eq!(
            std::fs::read(linked.join("private")).expect("ignored file"),
            b"the person file\n",
            "{arguments:?} removed the ignored file"
        );
        assert!(
            stderr_of(&observed).contains("private"),
            "{arguments:?}: {}",
            stderr_of(&observed)
        );
    }
    // The line names the path the refusal saw.
    let text: String =
        std::fs::read_to_string(repo.join(".git/monochromatic-git-policy-cli-audit.jsonl"))
            .expect("the audit file of the repository");
    let last: &str = text.lines().last().expect("a last line");
    assert!(last.contains("\"ignoredAndTracked\":\"private\""), "{last}");
    // Real Git removes the file to make the directory, so the loss the guard prevents is measured.
    let removed: Observed = run_direct(&fixture, linked.as_path(), &["reset", "--hard", "tracks"]);
    assert_eq!(removed.code, Some(0), "{}", stderr_of(&removed));
    assert!(
        !linked.join("private").is_file(),
        "real Git kept the ignored file, so this control proves nothing"
    );
    assert_eq!(
        std::fs::read(linked.join("private/config.txt")).expect("tracked file"),
        b"the tracked version\n"
    );
    remove(&fixture);
}

/// A forced switch to the previous branch keeps an ignored file that branch tracks,
/// in both shorthands Git reads for it.
#[test]
fn a_forced_switch_to_the_previous_branch_keeps_an_ignored_file() {
    let fixture: Fixture = fixture("discard-previous-branch");
    let repo: PathBuf = repository_with_ignored_work(&fixture, OsStr::new("repo"));
    git(
        &fixture,
        repo.as_path(),
        &["checkout", "--quiet", "-b", "tracks"],
    );
    std::fs::write(repo.join(".env"), b"the tracked version\n").expect("tracked environment file");
    git(&fixture, repo.as_path(), &["add", "--force", "--", ".env"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=tracks"],
    );
    git(&fixture, repo.as_path(), &["checkout", "--quiet", "main"]);
    let linked: PathBuf = fixture.root.join("linked");
    git(
        &fixture,
        repo.as_path(),
        &["worktree", "add", "--quiet", "-b", "side", "../linked"],
    );
    // The worktree visited `tracks` last, so both `-` and `@{-1}` name it.
    git(&fixture, linked.as_path(), &["switch", "--quiet", "tracks"]);
    git(&fixture, linked.as_path(), &["switch", "--quiet", "side"]);
    std::fs::write(linked.join(".env"), b"SECRET=the person value\n").expect("ignored file");
    // The named expression is the previous branch, and `-` is Git's own shorthand for it in a switch.
    let resolved: Output = git(
        &fixture,
        linked.as_path(),
        &["rev-parse", "--symbolic-full-name", "@{-1}"],
    );
    assert_eq!(
        String::from_utf8_lossy(resolved.stdout.as_slice()).trim(),
        "refs/heads/tracks",
        "the control needs the previous-branch expression to name the branch"
    );
    let replaced: Observed = run_direct(&fixture, linked.as_path(), &["switch", "--force", "-"]);
    assert_eq!(replaced.code, Some(0), "{}", stderr_of(&replaced));
    assert_eq!(
        branch_of(&fixture, linked.as_path()),
        "tracks",
        "Git reads - as the previous branch"
    );
    assert_eq!(
        std::fs::read(linked.join(".env")).expect("ignored file"),
        b"the tracked version\n",
        "real Git kept the ignored file, so this control proves nothing"
    );
    // Back to where the person was, with the person's content again.
    git(&fixture, linked.as_path(), &["switch", "--force", "side"]);
    std::fs::write(linked.join(".env"), b"SECRET=the person value\n").expect("ignored file");
    for expression in ["-", "@{-1}"] {
        let observed: Observed = run_wrapped(
            &fixture,
            linked.as_path(),
            &["switch", "--force", expression],
        );
        assert!(
            rejected_by_policy(&observed),
            "switch --force {expression} replaced the ignored file: {}",
            stderr_of(&observed)
        );
        assert_eq!(
            std::fs::read(linked.join(".env")).expect("ignored file"),
            b"SECRET=the person value\n",
            "switch --force {expression} replaced the ignored file"
        );
        assert!(
            stderr_of(&observed).contains(".env"),
            "{expression}: {}",
            stderr_of(&observed)
        );
        assert_eq!(
            branch_of(&fixture, linked.as_path()),
            "side",
            "switch --force {expression} moved HEAD"
        );
    }
    // A branch that tracks nothing the worktree ignores still switches, in the same shorthand.
    git(&fixture, linked.as_path(), &["switch", "--quiet", "tracks"]);
    git(&fixture, linked.as_path(), &["switch", "--quiet", "side"]);
    std::fs::write(linked.join(".env"), b"SECRET=the person value\n").expect("ignored file");
    git(&fixture, repo.as_path(), &["branch", "free"]);
    git(&fixture, linked.as_path(), &["switch", "--quiet", "free"]);
    git(&fixture, linked.as_path(), &["switch", "--quiet", "side"]);
    let free: Observed = run_wrapped(&fixture, linked.as_path(), &["switch", "--force", "-"]);
    assert_eq!(free.code, Some(0), "{}", stderr_of(&free));
    assert_eq!(branch_of(&fixture, linked.as_path()), "free");
    remove(&fixture);
}

/// A deletion that names the previous branch resolves the name Git resolves,
/// so the line names the branch and the commit it took.
#[test]
fn a_deletion_of_the_previous_branch_records_the_branch_it_named() {
    let fixture: Fixture = fixture("audit-previous-branch");
    let repo: PathBuf = repository_with_ignored_work(&fixture, OsStr::new("repo"));
    git(
        &fixture,
        repo.as_path(),
        &["checkout", "--quiet", "-b", "lost"],
    );
    std::fs::write(repo.join("tracked.txt"), b"the lost commit\n").expect("edit");
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=lost", "--", "tracked.txt"],
    );
    let commit: String = String::from_utf8_lossy(
        git(&fixture, repo.as_path(), &["rev-parse", "lost"])
            .stdout
            .as_slice(),
    )
    .trim()
    .to_owned();
    git(&fixture, repo.as_path(), &["checkout", "--quiet", "main"]);
    // Git reads `@{-1}` as the branch the worktree visited before `main`, which is `lost`.
    let resolved: String = String::from_utf8_lossy(
        git(
            &fixture,
            repo.as_path(),
            &["rev-parse", "--symbolic-full-name", "@{-1}"],
        )
        .stdout
        .as_slice(),
    )
    .trim()
    .to_owned();
    assert_eq!(
        resolved, "refs/heads/lost",
        "the control needs the previous-branch expression to name lost"
    );
    let deletion: Observed = run_wrapped(&fixture, repo.as_path(), &["branch", "-D", "@{-1}"]);
    assert_eq!(deletion.code, Some(0), "{}", stderr_of(&deletion));
    assert_eq!(
        String::from_utf8_lossy(
            git(&fixture, repo.as_path(), &["branch", "--list", "lost"])
                .stdout
                .as_slice()
        ),
        "",
        "Git deleted the branch"
    );
    let line: String = audit_lines_of(repo.as_path())
        .last()
        .cloned()
        .expect("one audit line for the deletion");
    for field in [
        "\"form\":\"BranchDelete\"",
        "\"branch\":\"lost\"",
        "\"reference\":\"refs/heads/lost\"",
        format!("\"commit\":\"{commit}\"").as_str(),
    ] {
        assert!(line.contains(field), "{field} missing from {line}");
    }
    remove(&fixture);
}

/// A removal that names a worktree by its unique suffix counts that worktree,
/// not a directory of the same name beside the command.
#[test]
fn a_removal_by_suffix_counts_the_worktree_git_resolves() {
    let fixture: Fixture = fixture("audit-worktree-suffix");
    let repo: PathBuf = repository_with_ignored_work(&fixture, OsStr::new("repo"));
    let worktrees: PathBuf = fixture.root.join("worktrees");
    std::fs::create_dir(&worktrees).expect("worktrees directory");
    let linked: PathBuf = worktrees.join("topic");
    git(
        &fixture,
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "side",
            "../worktrees/topic",
        ],
    );
    std::fs::write(linked.join("tracked.txt"), b"the person wrote this\n").expect("edit");
    // A directory of the same name beside the command, which is not a worktree at all.
    std::fs::create_dir(repo.join("topic")).expect("a directory of the same name");
    let removal: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &["worktree", "remove", "--force", "topic"],
    );
    assert_eq!(removal.code, Some(0), "{}", stderr_of(&removal));
    assert!(
        !linked.exists(),
        "Git removed the worktree the suffix names"
    );
    let line: String = audit_lines_of(repo.as_path())
        .last()
        .cloned()
        .expect("one audit line");
    for field in [
        "\"form\":\"WorktreeRemove\"",
        "\"worktree\":\"topic\"",
        "\"head\":\"refs/heads/side\"",
        "\"changed\":\"1\"",
    ] {
        assert!(line.contains(field), "{field} missing from {line}");
    }
    remove(&fixture);
}

/// A repository whose `tracks` branch holds a regular file where the ignore rules hide a directory,
/// and a linked worktree that keeps the person's files inside that directory.
fn repository_whose_target_replaces_a_directory(fixture: &Fixture) -> (PathBuf, PathBuf) {
    let repo: PathBuf = repository(fixture, OsStr::new("repo"));
    std::fs::write(repo.join(".gitignore"), b"private\n").expect("ignore file");
    std::fs::write(repo.join("tracked.txt"), b"one\n").expect("tracked file");
    git(
        fixture,
        repo.as_path(),
        &["add", "--", ".gitignore", "tracked.txt"],
    );
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=files"],
    );
    git(
        fixture,
        repo.as_path(),
        &["checkout", "--quiet", "-b", "tracks"],
    );
    std::fs::write(repo.join("private"), b"the tracked version\n").expect("tracked file");
    git(
        fixture,
        repo.as_path(),
        &["add", "--force", "--", "private"],
    );
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=tracks"],
    );
    git(fixture, repo.as_path(), &["checkout", "--quiet", "main"]);
    let linked: PathBuf = fixture.root.join("linked");
    git(
        fixture,
        repo.as_path(),
        &["worktree", "add", "--quiet", "-b", "side", "../linked"],
    );
    std::fs::create_dir(linked.join("private")).expect("ignored directory");
    std::fs::write(linked.join("private/secret.txt"), b"the person secret\n")
        .expect("ignored file");
    return (repo, linked);
}

/// A forced form whose target holds a regular file where the worktree keeps an ignored directory deletes the
/// files inside it,
/// so the guard refuses and names the file.
#[test]
fn a_forced_form_keeps_an_ignored_directory_the_target_replaces_with_a_file() {
    let fixture: Fixture = fixture("discard-ignored-inside-replaced");
    let (repo, linked): (PathBuf, PathBuf) = repository_whose_target_replaces_a_directory(&fixture);
    for arguments in [
        vec!["reset", "--hard", "tracks"],
        vec!["checkout", "--force", "tracks"],
        vec!["switch", "--force", "tracks"],
    ] {
        let observed: Observed = run_wrapped(&fixture, linked.as_path(), arguments.as_slice());
        assert!(
            rejected_by_policy(&observed),
            "{arguments:?} deleted the ignored file: {}",
            stderr_of(&observed)
        );
        assert_eq!(
            std::fs::read(linked.join("private/secret.txt")).expect("ignored file"),
            b"the person secret\n",
            "{arguments:?} deleted the ignored file"
        );
        assert!(
            stderr_of(&observed).contains("private/secret.txt"),
            "{arguments:?}: {}",
            stderr_of(&observed)
        );
    }
    // The line names the file the refusal saw.
    let text: String =
        std::fs::read_to_string(repo.join(".git/monochromatic-git-policy-cli-audit.jsonl"))
            .expect("the audit file of the repository");
    let last: &str = text.lines().last().expect("a last line");
    assert!(
        last.contains("\"ignoredAndTracked\":\"private/secret.txt\""),
        "{last}"
    );
    // Real Git replaces the directory with the tracked file, so the loss the guard prevents is measured.
    let removed: Observed = run_direct(&fixture, linked.as_path(), &["reset", "--hard", "tracks"]);
    assert_eq!(removed.code, Some(0), "{}", stderr_of(&removed));
    assert!(
        !linked.join("private/secret.txt").exists(),
        "real Git kept the ignored file, so this control proves nothing"
    );
    assert_eq!(
        std::fs::read(linked.join("private")).expect("tracked file"),
        b"the tracked version\n"
    );
    remove(&fixture);
}

/// A branch whose name holds bytes that are not UTF-8 keeps its deletion line,
/// with the reference and the commit a reader restores from.
#[cfg(unix)]
#[test]
fn a_deletion_of_a_branch_name_that_is_not_utf8_records_its_commit() {
    if !in_a_fixture_root_taking_any_name(
        "discard::a_deletion_of_a_branch_name_that_is_not_utf8_records_its_commit",
    ) {
        return;
    }
    use std::os::unix::ffi::OsStringExt;
    let fixture: Fixture = fixture("audit-non-utf8-branch");
    let repo: PathBuf = repository_with_ignored_work(&fixture, OsStr::new("repo"));
    // A branch name Git accepts and no text decoding can hold: `lost-` and the byte 0xff.
    let name: std::ffi::OsString = std::ffi::OsString::from_vec(b"lost-\xff".to_vec());
    git(
        &fixture,
        repo.as_path(),
        &[
            OsStr::new("checkout"),
            OsStr::new("--quiet"),
            OsStr::new("-b"),
            name.as_os_str(),
        ],
    );
    std::fs::write(repo.join("tracked.txt"), b"the lost commit\n").expect("edit");
    git(
        &fixture,
        repo.as_path(),
        &[
            OsStr::new("commit"),
            OsStr::new("--quiet"),
            OsStr::new("--message=lost"),
            OsStr::new("--"),
            OsStr::new("tracked.txt"),
        ],
    );
    let commit: String = String::from_utf8_lossy(
        git(
            &fixture,
            repo.as_path(),
            &[OsStr::new("rev-parse"), name.as_os_str()],
        )
        .stdout
        .as_slice(),
    )
    .trim()
    .to_owned();
    git(
        &fixture,
        repo.as_path(),
        &[
            OsStr::new("checkout"),
            OsStr::new("--quiet"),
            OsStr::new("main"),
        ],
    );
    // The wrapper deletes it under its own spelling.
    let observed: Observed = observe(
        wrapped(&fixture).current_dir(repo.as_path()).args([
            std::ffi::OsString::from("branch"),
            std::ffi::OsString::from("-D"),
            std::ffi::OsString::from("--"),
            name.clone(),
        ]),
        b"",
    );
    assert_eq!(observed.code, Some(0), "{}", stderr_of(&observed));
    let listed: String = String::from_utf8_lossy(
        git(
            &fixture,
            repo.as_path(),
            &[
                OsStr::new("for-each-ref"),
                OsStr::new("--format=%(refname)"),
                OsStr::new("refs/heads"),
            ],
        )
        .stdout
        .as_slice(),
    )
    .trim()
    .to_owned();
    assert!(
        !listed.contains("lost-"),
        "Git deleted the branch: {listed}"
    );
    let line: String = audit_lines_of(repo.as_path())
        .last()
        .cloned()
        .expect("one audit line for the deletion");
    assert!(line.contains("\"form\":\"BranchDelete\""), "{line}");
    assert!(
        line.contains(format!("\"commit\":\"{commit}\"").as_str()),
        "{line}"
    );
    // The line names the whole reference it deleted, byte for byte, so `git update-ref` restores that branch
    //  and not a second one spelled with replacement characters.
    let mut reference_bytes: Vec<u8> = b"refs/heads/".to_vec();
    reference_bytes.extend_from_slice(name.as_encoded_bytes());
    let exact: String = format!(
        "\"referenceHex\":\"{}\"",
        git_policy_cli::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records::hex_of_bytes(reference_bytes.as_slice())
    );
    assert!(line.contains(exact.as_str()), "{exact} missing from {line}");
    // The text field beside it is the display name, which holds replacement characters and restores nothing.
    assert!(
        line.contains("\"reference\":\"refs/heads/lost-\u{fffd}\""),
        "{line}"
    );
    remove(&fixture);
}

/// A worktree path holding a line break is read whole,
/// so a removal by its unique suffix counts that worktree and not a directory beside the command.
#[test]
fn a_removal_counts_the_worktree_whose_path_holds_a_line_break() {
    let fixture: Fixture = fixture("audit-worktree-line-break");
    let repo: PathBuf = repository_with_ignored_work(&fixture, OsStr::new("repo"));
    let worktrees: PathBuf = fixture.root.join("worktrees");
    std::fs::create_dir(&worktrees).expect("worktrees directory");
    let linked: PathBuf = worktrees.join("line\nbreak/topic");
    git(
        &fixture,
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "side",
            "../worktrees/line\nbreak/topic",
        ],
    );
    assert!(
        linked.is_dir(),
        "the fixture needs a worktree whose path holds a line break"
    );
    std::fs::write(linked.join("tracked.txt"), b"the person wrote this\n").expect("edit");
    // A directory of the same name beside the command, which is not a worktree at all.
    std::fs::create_dir(repo.join("topic")).expect("a directory of the same name");
    let removal: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &["worktree", "remove", "--force", "topic"],
    );
    assert_eq!(removal.code, Some(0), "{}", stderr_of(&removal));
    assert!(
        !linked.exists(),
        "Git removed the worktree the suffix names"
    );
    let line: String = audit_lines_of(repo.as_path())
        .last()
        .cloned()
        .expect("one audit line");
    for field in [
        "\"form\":\"WorktreeRemove\"",
        "\"worktree\":\"topic\"",
        "\"head\":\"refs/heads/side\"",
        "\"changed\":\"1\"",
    ] {
        assert!(line.contains(field), "{field} missing from {line}");
    }
    remove(&fixture);
}

/// A deletion whose name is no branch writes no line:
/// `HEAD` is not a branch name to Git,
///  so the record must not name the branch it resolves to.
#[test]
fn a_deletion_of_a_revision_that_is_no_branch_leaves_no_line() {
    let fixture: Fixture = fixture("audit-branch-delete-head");
    let repo: PathBuf = repository_with_ignored_work(&fixture, OsStr::new("repo"));
    let before: usize = audit_lines_of(repo.as_path()).len();
    // Git refuses this deletion: `HEAD` names no branch, so nothing is deleted.
    let refused: Observed = run_wrapped(&fixture, repo.as_path(), &["branch", "-D", "HEAD"]);
    assert_ne!(refused.code, Some(0), "Git refuses branch -D HEAD");
    assert!(
        String::from_utf8_lossy(
            git(&fixture, repo.as_path(), &["branch", "--list", "main"])
                .stdout
                .as_slice()
        )
        .contains("main"),
        "the control needs main to survive"
    );
    assert_eq!(
        audit_lines_of(repo.as_path()).len(),
        before,
        "a deletion that deleted nothing wrote {:?}",
        audit_lines_of(repo.as_path())
    );
    // A reference literally named `refs/heads/HEAD` is a branch of its own, and Git deletes that one.
    // `git branch` cannot create the name, so the reference is written by `update-ref`.
    git(
        &fixture,
        repo.as_path(),
        &["update-ref", "refs/heads/HEAD", "main"],
    );
    let deleted: Observed = run_wrapped(&fixture, repo.as_path(), &["branch", "-D", "HEAD"]);
    assert_eq!(deleted.code, Some(0), "{}", stderr_of(&deleted));
    assert_eq!(
        String::from_utf8_lossy(
            git(&fixture, repo.as_path(), &["branch", "--list", "HEAD"])
                .stdout
                .as_slice()
        ),
        "",
        "Git deleted the branch named HEAD"
    );
    let line: String = audit_lines_of(repo.as_path())
        .last()
        .cloned()
        .expect("one audit line");
    // `refs/heads/HEAD` in bytes: the identity of the branch Git deleted.
    assert!(line.contains("\"reference\":\"refs/heads/HEAD\""), "{line}");
    assert!(
        line.contains("\"referenceHex\":\"726566732f68656164732f48454144\""),
        "{line}"
    );
    remove(&fixture);
}

/// What:
///  A repository whose `main` tracks `a.txt` and `seed.txt`,
///  whose branch `topic` also tracks `b.txt` and `nested`,
///  and one linked worktree of it on a branch of its own.
/// Why:
///   A forced form writes the tree it names into the worktree,
///  and the paths where the worktree holds an entry Git did not put there are exactly the ones
///  the tracked-only status cannot see:
///  an untracked file at a path `topic` tracks,
///  and a nested repository at a path `topic` holds as a file.
fn repository_with_entries_git_did_not_put_there(
    fixture: &Fixture,
    name: &OsStr,
) -> (PathBuf, PathBuf) {
    let repo: PathBuf = repository(fixture, name);
    std::fs::write(repo.join("a.txt"), b"tracked\n").expect("tracked file");
    std::fs::write(repo.join("seed.txt"), b"seed\n").expect("seed file");
    git(fixture, repo.as_path(), &["add", "--", "a.txt", "seed.txt"]);
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=files"],
    );
    git(
        fixture,
        repo.as_path(),
        &["switch", "--quiet", "--create", "topic"],
    );
    std::fs::write(repo.join("b.txt"), b"from-topic\n").expect("topic file");
    std::fs::write(repo.join("nested"), b"a plain file in topic\n").expect("topic file");
    git(fixture, repo.as_path(), &["add", "--", "b.txt", "nested"]);
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=topic"],
    );
    git(fixture, repo.as_path(), &["switch", "--quiet", "main"]);
    let linked: PathBuf = fixture.root.join("linked");
    git(
        fixture,
        repo.as_path(),
        &["worktree", "add", "--quiet", "-b", "side", "../linked"],
    );
    return (repo, linked);
}

/// What:
///  A forced form over an untracked file,
///  an ignored file and a nested repository is refused in a clean linked worktree,
///  and every one of those entries keeps its bytes.
/// Why:
///  The status the guard reads asks for tracked changes only,
///  so a file Git did not put there is invisible to it,
///  and `git restore --source`,
///  a forced checkout,
///  a forced switch,
///  a `read-tree -u`,
///  a forced `mv` and a `checkout-index` all write that path from another tree.
///  Real Git's own answers here are measured,
///  in throwaway repositories,
///  with Git 2.56.1:
///  `restore --source=topic -- b.txt` and `checkout -f topic` replace the untracked file,
///  `mv -f a.txt b.txt` replaces the untracked destination,
///  and `checkout-index -f --prefix=out/ --all` replaces `out/a.txt`.
#[test]
fn a_forced_form_never_writes_over_an_entry_git_did_not_put_there() {
    let fixture: Fixture = fixture("discard-entries-in-the-way");
    let (_repo, linked): (PathBuf, PathBuf) =
        repository_with_entries_git_did_not_put_there(&fixture, OsStr::new("repo"));
    let person: &[u8] = b"the person wrote this\n";
    for arguments in [
        vec!["restore", "--source=topic", "--", "b.txt"],
        vec!["checkout", "--force", "topic"],
        vec!["switch", "--force", "topic"],
        vec!["read-tree", "--reset", "-u", "topic"],
        vec!["reset", "--hard", "topic"],
    ] {
        std::fs::write(linked.join("b.txt"), person).expect("the person's file");
        let observed: Observed = run_wrapped(&fixture, linked.as_path(), arguments.as_slice());
        assert!(
            rejected_by_policy(&observed),
            "{arguments:?}: {}",
            stderr_of(&observed)
        );
        assert_eq!(
            std::fs::read(linked.join("b.txt")).expect("the person's file"),
            person,
            "{arguments:?} wrote over the untracked file"
        );
        std::fs::remove_file(linked.join("b.txt")).expect("drop the untracked file");
    }
    // A nested repository at a path the named tree holds as a file: its history and its uncommitted work go with it.
    git(&fixture, linked.as_path(), &["init", "--quiet", "nested"]);
    std::fs::write(linked.join("nested/inside.txt"), b"work only here\n").expect("nested work");
    let observed: Observed = run_wrapped(
        &fixture,
        linked.as_path(),
        &["checkout", "--force", "topic"],
    );
    assert!(rejected_by_policy(&observed), "{}", stderr_of(&observed));
    assert!(
        linked.join("nested/.git").is_dir() && linked.join("nested/inside.txt").is_file(),
        "the refused checkout deleted the nested repository"
    );
    // A forced `mv` writes the destination its own command line names.
    std::fs::write(linked.join("b.txt"), person).expect("the person's file");
    let moved: Observed = run_wrapped(
        &fixture,
        linked.as_path(),
        &["mv", "--force", "a.txt", "b.txt"],
    );
    assert!(rejected_by_policy(&moved), "{}", stderr_of(&moved));
    assert_eq!(
        std::fs::read(linked.join("b.txt")).expect("the person's file"),
        person,
        "the refused mv wrote over the untracked file"
    );
    assert!(
        linked.join("a.txt").is_file(),
        "the refused mv moved the tracked file"
    );
    std::fs::remove_file(linked.join("b.txt")).expect("drop the untracked file");
    // `checkout-index` writes its index under the prefix it carries, beside the checkout.
    std::fs::create_dir_all(linked.join("out")).expect("the prefix folder");
    std::fs::write(linked.join("out/a.txt"), person).expect("the person's file");
    let checked: Observed = run_wrapped(
        &fixture,
        linked.as_path(),
        &["checkout-index", "-f", "--prefix=out/", "--all"],
    );
    assert!(rejected_by_policy(&checked), "{}", stderr_of(&checked));
    assert_eq!(
        std::fs::read(linked.join("out/a.txt")).expect("the person's file"),
        person,
        "the refused checkout-index wrote over the untracked file"
    );
    // The opt-out runs the form, and it leaves what real Git leaves: the person's file is replaced.
    std::fs::write(linked.join("b.txt"), person).expect("the person's file");
    let opted_out: Observed = run_wrapped(
        &fixture,
        linked.as_path(),
        &[
            "restore",
            WORKTREE_ENFORCEMENT_ESCAPE_HATCH,
            "--source=topic",
            "--",
            "b.txt",
        ],
    );
    assert!(!rejected_by_policy(&opted_out), "{}", stderr_of(&opted_out));
    assert_eq!(opted_out.code, Some(0), "{}", stderr_of(&opted_out));
    assert_eq!(
        std::fs::read(linked.join("b.txt")).expect("the restored file"),
        b"from-topic\n",
        "the opt-out did not run the form as Git runs it"
    );
    remove(&fixture);
}

/// What:
///  A repository whose inside holds a tracked file,
///  ignore rules for `out/`,
///  and a tracked link to a directory outside it,
///  with one linked worktree on a branch of its own.
/// Why:
///  Every shape the two controls below type names a place outside that worktree,
///  and the link reaches one through a path inside it.
fn repository_with_a_link_to_an_outside_folder(fixture: &Fixture) -> (PathBuf, PathBuf, PathBuf) {
    let repo: PathBuf = repository(fixture, OsStr::new("repo"));
    std::fs::write(repo.join("a.txt"), b"from-the-index\n").expect("tracked file");
    std::fs::write(repo.join(".gitignore"), b"out/\n").expect("ignore rules");
    let outside_folder: PathBuf = fixture.root.join("outside");
    std::fs::create_dir_all(outside_folder.as_path()).expect("outside folder");
    std::os::unix::fs::symlink("../outside", repo.join("link-out")).expect("link outside");
    git(
        fixture,
        repo.as_path(),
        &["add", "--", "a.txt", ".gitignore", "link-out"],
    );
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=files"],
    );
    let linked: PathBuf = fixture.root.join("linked");
    git(
        fixture,
        repo.as_path(),
        &["worktree", "add", "--quiet", "-b", "side", "../linked"],
    );
    return (repo, linked, outside_folder);
}

/// What:
///  Empty the outside folder of everything an earlier arm wrote there.
/// Why:
///  Each arm starts with only the person's file or nothing at all,
///  and a file left by another arm would be named as overwritten.
fn empty_the_outside_folder(outside_folder: &Path) {
    if outside_folder.exists() {
        std::fs::remove_dir_all(outside_folder).expect("clear the outside folder");
    }
    std::fs::create_dir_all(outside_folder).expect("outside folder");
}

/// What:
///  A place outside the worktree,
///  or one reached through a tracked link to an outside folder,
///  never stops `git checkout-index --prefix`:
///  the command runs with Git's status,
///  overwrites the person's file,
///  and the wrapper names the overwritten file in one notice that says it kept no copy.
///  A free path gives no notice,
///  a failed command gives none,
///  and `--quiet` keeps it quiet.
/// Why:
///  The owner's answer of 2026-12-17 for a file outside the worktree is "Only warn":
///  the command runs and the wrapper names the overwritten file afterwards.
///  Real Git 2.56.1 in a throwaway repository overwrote the person's file in both shapes,
///  and the guard used to refuse the command instead.
#[test]
fn a_written_path_outside_the_worktree_is_named_after_git_runs() {
    let fixture: Fixture = fixture("discard-written-path-outside");
    let (_repo, linked, outside_folder): (PathBuf, PathBuf, PathBuf) =
        repository_with_a_link_to_an_outside_folder(&fixture);
    let person: &[u8] = b"the person wrote this outside\n";
    let outside: PathBuf = outside_folder.join("a.txt");
    // A prefix that climbs out of the worktree writes beside it, where no status looks.
    std::fs::write(outside.as_path(), person).expect("person file outside");
    let checked: Observed = run_wrapped(
        &fixture,
        linked.as_path(),
        &["checkout-index", "-f", "--prefix=../outside/", "-a"],
    );
    assert!(!rejected_by_policy(&checked), "{}", stderr_of(&checked));
    assert_eq!(checked.code, Some(0), "{}", stderr_of(&checked));
    assert_eq!(
        std::fs::read(outside.as_path()).expect("person file outside"),
        b"from-the-index\n",
        "the checkout-index did not overwrite the file outside the worktree"
    );
    let said: String = stderr_of(&checked);
    assert!(
        said.contains("overwrote") && said.contains("no copy"),
        "the notice says the file was overwritten and no copy was kept: {said}"
    );
    assert!(
        said.contains("outside/a.txt"),
        "the notice names the overwritten file: {said}"
    );
    assert!(
        !said.contains(".gitignore") && !said.contains("link-out"),
        "the notice names no file that did not stand there: {said}"
    );
    // With nothing standing outside, the same command runs and says nothing.
    empty_the_outside_folder(outside_folder.as_path());
    let free: Observed = run_wrapped(
        &fixture,
        linked.as_path(),
        &["checkout-index", "-f", "--prefix=../outside/", "-a"],
    );
    assert!(!rejected_by_policy(&free), "{}", stderr_of(&free));
    assert_eq!(free.code, Some(0), "{}", stderr_of(&free));
    assert_eq!(
        std::fs::read(outside.as_path()).expect("written file outside"),
        b"from-the-index\n",
        "the checkout-index did not write outside"
    );
    assert!(
        !stderr_of(&free).contains("overwrote") && !stderr_of(&free).contains("no copy"),
        "a free path gave a notice: {}",
        stderr_of(&free)
    );
    // A command that failed before it wrote gives no notice.
    empty_the_outside_folder(outside_folder.as_path());
    std::fs::write(outside.as_path(), person).expect("person file outside");
    let failed: Observed = run_wrapped(
        &fixture,
        linked.as_path(),
        &[
            "checkout-index",
            "-f",
            "--prefix=../outside/",
            "--",
            "missing.txt",
        ],
    );
    assert!(!rejected_by_policy(&failed), "{}", stderr_of(&failed));
    assert_eq!(failed.code, Some(1), "{}", stderr_of(&failed));
    assert_eq!(
        std::fs::read(outside.as_path()).expect("person file outside"),
        person,
        "the failed checkout-index changed the file outside the worktree"
    );
    assert!(
        !stderr_of(&failed).contains("overwrote") && !stderr_of(&failed).contains("no copy"),
        "a failed command gave a notice: {}",
        stderr_of(&failed)
    );
    // A prefix through a tracked link to a directory outside writes at the link's target,
    //  and the notice names the file where it lies.
    empty_the_outside_folder(outside_folder.as_path());
    std::fs::write(outside.as_path(), person).expect("person file outside");
    let through_link: Observed = run_wrapped(
        &fixture,
        linked.as_path(),
        &["checkout-index", "-f", "--prefix=link-out/", "-a"],
    );
    assert!(
        !rejected_by_policy(&through_link),
        "{}",
        stderr_of(&through_link)
    );
    assert_eq!(through_link.code, Some(0), "{}", stderr_of(&through_link));
    assert_eq!(
        std::fs::read(outside.as_path()).expect("person file outside"),
        b"from-the-index\n",
        "the checkout-index did not write through the link over the file outside"
    );
    let link_said: String = stderr_of(&through_link);
    assert!(
        link_said.contains("overwrote")
            && link_said.contains("no copy")
            && link_said.contains("outside/a.txt"),
        "the notice names the file the link reached: {link_said}"
    );
    // And with nothing standing at the link's target, the same command runs and says nothing.
    empty_the_outside_folder(outside_folder.as_path());
    let free_link: Observed = run_wrapped(
        &fixture,
        linked.as_path(),
        &["checkout-index", "-f", "--prefix=link-out/", "-a"],
    );
    assert!(!rejected_by_policy(&free_link), "{}", stderr_of(&free_link));
    assert_eq!(free_link.code, Some(0), "{}", stderr_of(&free_link));
    assert_eq!(
        std::fs::read(outside.as_path()).expect("written file outside"),
        b"from-the-index\n",
        "the checkout-index did not write at the link's target"
    );
    assert!(
        !stderr_of(&free_link).contains("overwrote") && !stderr_of(&free_link).contains("no copy"),
        "a free path through a link gave a notice: {}",
        stderr_of(&free_link)
    );
    // `--quiet` and `-q` follow the wrapper's other notices and print none of this one.
    empty_the_outside_folder(outside_folder.as_path());
    std::fs::write(outside.as_path(), person).expect("person file outside");
    let quiet_short: Observed = run_wrapped(
        &fixture,
        linked.as_path(),
        &["checkout-index", "-q", "-f", "--prefix=../outside/", "-a"],
    );
    assert!(
        !rejected_by_policy(&quiet_short),
        "{}",
        stderr_of(&quiet_short)
    );
    assert_eq!(quiet_short.code, Some(0), "{}", stderr_of(&quiet_short));
    assert_eq!(
        std::fs::read(outside.as_path()).expect("person file outside"),
        b"from-the-index\n",
        "the quiet checkout-index did not overwrite the file outside"
    );
    assert!(
        !stderr_of(&quiet_short).contains("overwrote")
            && !stderr_of(&quiet_short).contains("no copy"),
        "a quiet command gave a notice: {}",
        stderr_of(&quiet_short)
    );
    std::fs::write(outside.as_path(), person).expect("person file outside");
    let quiet_long: Observed = run_wrapped(
        &fixture,
        linked.as_path(),
        &[
            "checkout-index",
            "--quiet",
            "-f",
            "--prefix=../outside/",
            "-a",
        ],
    );
    assert!(
        !rejected_by_policy(&quiet_long),
        "{}",
        stderr_of(&quiet_long)
    );
    assert_eq!(quiet_long.code, Some(0), "{}", stderr_of(&quiet_long));
    assert!(
        !stderr_of(&quiet_long).contains("overwrote")
            && !stderr_of(&quiet_long).contains("no copy"),
        "a --quiet command gave a notice: {}",
        stderr_of(&quiet_long)
    );
    remove(&fixture);
}

/// What:
///  A place outside the worktree at a `git read-tree -u --prefix` never stops the command either:
///  Git's own refusal of the prefix is its exit status and the wrapper adds nothing.
/// Why:
///  The guard used to refuse an outside prefix itself,
///  while Git 2.56.1 refuses `../outside/` with `invalid path` and a tracked link with its untracked-file error,
///  writing nothing;
///  the command's own answer is the one a person must read.
#[test]
fn a_read_tree_prefix_outside_the_worktree_is_left_to_git() {
    let fixture: Fixture = fixture("discard-read-tree-prefix-outside");
    let (_repo, linked, outside_folder): (PathBuf, PathBuf, PathBuf) =
        repository_with_a_link_to_an_outside_folder(&fixture);
    let person: &[u8] = b"the person wrote this outside\n";
    let outside: PathBuf = outside_folder.join("a.txt");
    for arguments in [
        vec!["read-tree", "-u", "--prefix=../outside/", "HEAD"],
        vec!["read-tree", "-u", "--prefix=link-out/", "HEAD"],
    ] {
        empty_the_outside_folder(outside_folder.as_path());
        std::fs::write(outside.as_path(), person).expect("person file outside");
        let direct: Observed = run_direct(&fixture, linked.as_path(), arguments.as_slice());
        let read: Observed = run_wrapped(&fixture, linked.as_path(), arguments.as_slice());
        assert!(
            !rejected_by_policy(&read),
            "{arguments:?}: {}",
            stderr_of(&read)
        );
        assert_eq!(
            read.code,
            direct.code,
            "{arguments:?}: {}",
            stderr_of(&read)
        );
        assert_eq!(
            std::fs::read(outside.as_path()).expect("person file outside"),
            person,
            "{arguments:?} changed the file outside the worktree"
        );
        assert!(
            !stderr_of(&read).contains("overwrote") && !stderr_of(&read).contains("no copy"),
            "{arguments:?} gave a notice though nothing was overwritten: {}",
            stderr_of(&read)
        );
    }
    remove(&fixture);
}

/// What:
///  A `git read-tree -u --prefix` that writes inside the worktree is still refused
///  while an ignored file stands at a path it writes,
///  and `-q` does not silence the refusal.
/// Why:
///  The owner's "Only warn" answer covers files outside the worktree;
///  inside it the refusal and its opt-out stay as they are for the other commands that discard.
#[test]
fn a_read_tree_prefix_writing_inside_the_worktree_is_still_refused() {
    let fixture: Fixture = fixture("discard-read-tree-prefix-inside");
    let (_repo, linked, _outside_folder): (PathBuf, PathBuf, PathBuf) =
        repository_with_a_link_to_an_outside_folder(&fixture);
    let person: &[u8] = b"the person wrote this inside the ignored folder\n";
    std::fs::create_dir_all(linked.join("out")).expect("ignored prefix folder");
    std::fs::write(linked.join("out/a.txt"), person).expect("person file in ignored folder");
    for arguments in [
        vec!["read-tree", "-u", "--prefix=out/", "HEAD"],
        vec!["read-tree", "-q", "-u", "--prefix=out/", "HEAD"],
    ] {
        let read_tree: Observed = run_wrapped(&fixture, linked.as_path(), arguments.as_slice());
        assert!(
            rejected_by_policy(&read_tree),
            "{arguments:?} was not refused: {}",
            stderr_of(&read_tree)
        );
        assert!(
            stderr_of(&read_tree).contains("out/a.txt"),
            "{arguments:?} names the file under the prefix: {}",
            stderr_of(&read_tree)
        );
        assert_eq!(
            std::fs::read(linked.join("out/a.txt")).expect("person file in ignored folder"),
            person,
            "{arguments:?} wrote over the ignored file under its prefix"
        );
    }
    remove(&fixture);
}

/// What:
///  A repository whose `main` tracks `a.txt`,
///  `marked.txt` and `sub/tracked.txt`,
///  whose branch `topic` adds `outside.txt` at the top and `sub/inside.txt`,
///  and one linked worktree of it on a branch of its own.
/// Why:
///   Every form the control below types in `sub/` writes a path outside that directory:
///  the tree of `topic` holds `outside.txt`,
///  which `main`'s does not,
///  a forced `mv` sends `sub/tracked.txt` out to `../outside.txt`,
///  a `checkout-index` writes `out/a.txt` under the prefix it carries,
///  and `marked.txt` is the entry an index mark hides.
///  Each of those paths is where a person's bytes stand,
///  and where the status the guard reads names nothing.
fn repository_with_paths_outside_one_directory(
    fixture: &Fixture,
    name: &OsStr,
) -> (PathBuf, PathBuf) {
    let repo: PathBuf = repository(fixture, name);
    // `require-root` at `off` is what leaves a command typed below the top unrefused
    // (`SPEC.md`, "What never discarding a person's data means").
    std::fs::write(
        repo.join("monochromatic-git-policy-cli.config.jsonc"),
        b"{ \"policies\": { \"require-root\": \"off\" } }\n",
    )
    .expect("settings");
    std::fs::write(repo.join("a.txt"), b"tracked at the top\n").expect("tracked file");
    std::fs::write(repo.join("marked.txt"), b"the index's bytes\n").expect("tracked file");
    std::fs::create_dir(repo.join("sub")).expect("the directory the forms are typed in");
    std::fs::write(repo.join("sub/tracked.txt"), b"tracked in sub\n").expect("tracked file");
    git(
        fixture,
        repo.as_path(),
        &[
            "add",
            "--",
            "monochromatic-git-policy-cli.config.jsonc",
            "a.txt",
            "marked.txt",
            "sub/tracked.txt",
        ],
    );
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=files"],
    );
    git(
        fixture,
        repo.as_path(),
        &["switch", "--quiet", "--create", "topic"],
    );
    std::fs::write(repo.join("outside.txt"), b"from-topic\n").expect("topic file");
    std::fs::write(repo.join("sub/inside.txt"), b"from-topic\n").expect("topic file");
    git(
        fixture,
        repo.as_path(),
        &["add", "--", "outside.txt", "sub/inside.txt"],
    );
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=topic"],
    );
    git(fixture, repo.as_path(), &["switch", "--quiet", "main"]);
    let linked: PathBuf = fixture.root.join("linked");
    git(
        fixture,
        repo.as_path(),
        &["worktree", "add", "--quiet", "-b", "side", "../linked"],
    );
    return (repo, linked);
}

/// What:
///  Each forced form typed in a subdirectory of the worktree,
///  over a path outside that directory,
///  is refused,
///  and the bytes standing there are kept:
///  an untracked file the four tree writes would replace,
///  a forced `mv`'s destination,
///  a `checkout-index` written path,
///  and an edit behind `skip-worktree`.
/// Why:
///  The three reads this control is about ran in the caller's directory,
///  while every check built on them is anchored at the worktree's top:
///  `git ls-tree -r -z --name-only` lists the caller's subtree,
///  named relative to it,
///  `git ls-files --cached --stage -v -z --full-name` lists the caller's subtree,
///  and the words of `mv` and `checkout-index` are read from the caller's directory,
///  so no path outside `sub/` was ever asked.
///  Measured with Git 2.56.1 in throwaway repositories on 2026-12-06:
///  `--full-tree` lists the tree from the top,
///  `-C <top>` lists the whole index,
///  and `checkout --force topic`,
///  `switch --force topic`,
///  `reset --hard topic`,
///  `read-tree --reset -u topic`,
///  `mv --force tracked.txt ../outside.txt`,
///  `checkout-index -f --prefix=out/ -- ../a.txt`
///  and `checkout --ignore-skip-worktree-bits -- ../marked.txt`
///  each wrote over a path outside the directory they were typed in.
#[test]
fn a_forced_form_typed_below_the_top_judges_the_paths_outside_that_directory() {
    let fixture: Fixture = fixture("discard-forms-below-the-top");
    let (_repo, linked): (PathBuf, PathBuf) =
        repository_with_paths_outside_one_directory(&fixture, OsStr::new("repo"));
    let below: PathBuf = linked.join("sub");
    let person: &[u8] = b"the person wrote this\n";
    // The marks listing: an edit at the top behind `skip-worktree`, which no status names.
    std::fs::write(linked.join("marked.txt"), person).expect("the person's bytes");
    git(
        &fixture,
        linked.as_path(),
        &["update-index", "--skip-worktree", "--", "marked.txt"],
    );
    assert!(
        porcelain(&fixture, linked.as_path()).is_empty(),
        "the index mark hides the edit from the status: {}",
        porcelain(&fixture, linked.as_path())
    );
    let marked: Observed = run_wrapped(
        &fixture,
        below.as_path(),
        &[
            "checkout",
            "--ignore-skip-worktree-bits",
            "--",
            "../marked.txt",
        ],
    );
    assert!(
        rejected_by_policy(&marked),
        "a checkout typed in sub ran over the edit behind skip-worktree at the top: {}",
        stderr_of(&marked)
    );
    assert!(
        stderr_of(&marked).contains("skip-worktree") && stderr_of(&marked).contains("marked.txt"),
        "the refusal names the mark and the path: {}",
        stderr_of(&marked)
    );
    assert_eq!(
        std::fs::read(linked.join("marked.txt")).expect("the person's bytes"),
        person,
        "the refused checkout wrote over the edit behind the mark at the worktree's top"
    );
    for arguments in [
        vec!["checkout", "--force", "topic"],
        vec!["switch", "--force", "topic"],
        vec!["reset", "--hard", "topic"],
        vec!["read-tree", "--reset", "-u", "topic"],
    ] {
        std::fs::write(linked.join("outside.txt"), person).expect("the person's file");
        let observed: Observed = run_wrapped(&fixture, below.as_path(), arguments.as_slice());
        assert!(
            rejected_by_policy(&observed),
            "{arguments:?} typed in sub ran over the untracked file at the top: {}",
            stderr_of(&observed)
        );
        assert_eq!(
            std::fs::read(linked.join("outside.txt")).expect("the person's file"),
            person,
            "{arguments:?} typed in sub wrote over the untracked file at the worktree's top"
        );
    }
    // A forced `mv` names its destination from the caller's directory, so `../outside.txt` is the top's.
    std::fs::write(linked.join("outside.txt"), person).expect("the person's file");
    let moved: Observed = run_wrapped(
        &fixture,
        below.as_path(),
        &["mv", "--force", "tracked.txt", "../outside.txt"],
    );
    assert!(
        rejected_by_policy(&moved),
        "a forced mv typed in sub ran over the untracked file outside it: {}",
        stderr_of(&moved)
    );
    assert_eq!(
        std::fs::read(linked.join("outside.txt")).expect("the person's file"),
        person,
        "the refused mv wrote over the untracked file outside sub"
    );
    assert!(
        below.join("tracked.txt").is_file(),
        "the refused mv moved the tracked file out of sub"
    );
    // `checkout-index` writes the path its positional word names, under the prefix it carries.
    std::fs::create_dir_all(linked.join("out")).expect("the prefix folder");
    std::fs::write(linked.join("out/a.txt"), person).expect("the person's file");
    let checked: Observed = run_wrapped(
        &fixture,
        below.as_path(),
        &["checkout-index", "-f", "--prefix=out/", "--", "../a.txt"],
    );
    assert!(
        rejected_by_policy(&checked),
        "a checkout-index typed in sub ran over the untracked file outside it: {}",
        stderr_of(&checked)
    );
    assert_eq!(
        std::fs::read(linked.join("out/a.txt")).expect("the person's file"),
        person,
        "the refused checkout-index wrote over the untracked file outside sub"
    );
    remove(&fixture);
}

/// What:
///  A repository whose `main` tracks `a.txt` and `b.txt`,
///  and one linked worktree of it on a branch of its own.
/// Why:
///   Every forced form is refused in the main worktree whatever it would write,
///  so a control about the entries a form would write over needs a linked worktree.
///  These two files are the words an absolute path can name from outside a command's directory:
///  `a.txt` is the word a `--prefix` is applied to,
///  and `b.txt` is the word with nothing in the way,
///  where `destination.txt` is left untracked for the forced `mv`.
fn repository_with_the_files_an_absolute_word_names(
    fixture: &Fixture,
    name: &OsStr,
) -> (PathBuf, PathBuf) {
    let repo: PathBuf = repository(fixture, name);
    std::fs::write(repo.join("a.txt"), b"the index holds this\n").expect("tracked file");
    std::fs::write(repo.join("b.txt"), b"the index holds this too\n").expect("tracked file");
    git(fixture, repo.as_path(), &["add", "--", "a.txt", "b.txt"]);
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=files"],
    );
    let linked: PathBuf = fixture.root.join("linked");
    git(
        fixture,
        repo.as_path(),
        &["worktree", "add", "--quiet", "-b", "side", "../linked"],
    );
    return (repo, linked);
}

/// What:
///  A forced `checkout-index` and a forced `mv` given an absolute path inside the worktree are judged by the path
///  they write,
///  as a word spelled from the top is,
///  and an absolute path outside the worktree is refused by a sentence naming its word.
/// Why:
///  A word beginning with `/` was kept exactly as Git typed it,
///  so no question anchored at the worktree's top ever asked about the path Git writes:
///  `checkout-index --force --prefix=out/ -- <the absolute path of a.txt>` wrote `out/a.txt`,
///  where the person's untracked file stood,
///  and a forced `mv` into an absolute destination replaced the untracked file standing there.
///  Measured with Git 2.56.1 in a throwaway repository on 2026-12-06
///  (the commands and their answers are in
///  `doc/the-word-of-a-forced-form-is-read-from-the-worktree-s-top-2026-12-06.md`):
///  the absolute word wrote the index's bytes over the file at that path at exit 0,
///  the same word with `--prefix=out/` wrote `out/<the path from the top>`,
///  a forced `mv` into an absolute destination wrote it at exit 0,
///  and a word outside the worktree wrote nothing and ended with Git's own message:
///  `fatal: '<word>' is outside repository at '<top>'`.
#[test]
fn a_forced_form_given_an_absolute_path_judges_the_path_it_writes() {
    let fixture: Fixture = fixture("discard-absolute-words");
    let (_repo, linked): (PathBuf, PathBuf) =
        repository_with_the_files_an_absolute_word_names(&fixture, OsStr::new("repo"));
    let person: &[u8] = b"the person wrote this\n";
    let named: String = linked.join("a.txt").display().to_string();
    // `checkout-index` applies its prefix to the path the word names from the top, so it writes `out/a.txt`.
    std::fs::create_dir_all(linked.join("out")).expect("the prefix folder");
    std::fs::write(linked.join("out/a.txt"), person).expect("the person's file");
    let checked: Observed = run_wrapped(
        &fixture,
        linked.as_path(),
        &[
            "checkout-index",
            "--force",
            "--prefix=out/",
            "--",
            named.as_str(),
        ],
    );
    // The bytes come first: without the guard this is the loss the control exists to show.
    assert_eq!(
        std::fs::read(linked.join("out/a.txt")).expect("the person's file"),
        person,
        "the forced checkout-index wrote over the untracked file at the path its word names"
    );
    assert!(
        rejected_by_policy(&checked),
        "a checkout-index given an absolute path was not judged by the path it writes: {}",
        stderr_of(&checked)
    );
    assert!(
        stderr_of(&checked).contains("out/a.txt"),
        "the refusal names the path Git would write: {}",
        stderr_of(&checked)
    );
    // A forced `mv` names its destination as a path from the top, so an absolute destination at the top lands there.
    std::fs::write(linked.join("destination.txt"), person).expect("the person's file");
    let destination: String = linked.join("destination.txt").display().to_string();
    let moved: Observed = run_wrapped(
        &fixture,
        linked.as_path(),
        &["mv", "--force", "--", "b.txt", destination.as_str()],
    );
    assert_eq!(
        std::fs::read(linked.join("destination.txt")).expect("the person's file"),
        person,
        "the forced mv wrote over the untracked file at the destination its word names"
    );
    assert!(
        rejected_by_policy(&moved),
        "a forced mv given an absolute destination was not judged by the path it writes: {}",
        stderr_of(&moved)
    );
    assert!(
        linked.join("b.txt").is_file(),
        "the refused mv moved the tracked file"
    );
    // A word outside the worktree writes nothing in Git's own reading either, and the refusal names that word.
    let outside: PathBuf = fixture.root.join("outside.txt");
    std::fs::write(outside.as_path(), person).expect("the person's file");
    let outside_word: String = outside.display().to_string();
    let refused: Observed = run_wrapped(
        &fixture,
        linked.as_path(),
        &["checkout-index", "--force", "--", outside_word.as_str()],
    );
    assert_eq!(
        std::fs::read(outside.as_path()).expect("the person's file"),
        person,
        "the refused checkout-index wrote outside the worktree"
    );
    assert_eq!(
        refused.code,
        Some(ENGINE_FAILURE_EXIT_CODE),
        "{}",
        stderr_of(&refused)
    );
    let said: String = stderr_of(&refused);
    assert!(
        said.contains(outside_word.as_str()),
        "the refusal names the word it read: {said}"
    );
    assert!(
        said.contains("names no path below the worktree"),
        "the refusal says what the word named instead: {said}"
    );
    // A word below the top with nothing in the way runs, so the guard is not refusing every absolute path.
    let nothing_in_the_way: String = linked.join("b.txt").display().to_string();
    let ran: Observed = run_wrapped(
        &fixture,
        linked.as_path(),
        &[
            "checkout-index",
            "--force",
            "--",
            nothing_in_the_way.as_str(),
        ],
    );
    assert!(
        !rejected_by_policy(&ran),
        "an absolute word below the top with nothing in the way was refused: {}",
        stderr_of(&ran)
    );
    assert_eq!(ran.code, Some(0), "{}", stderr_of(&ran));
    remove(&fixture);
}

/// What:
///  A repository whose branch `topic` changes `f.txt`,
///  and a linked worktree of it on a branch of its own,
///  where `f.txt` holds a same-length edit whose modification time was put back behind an index mark.
///  `&str` is the mark's `git update-index` spelling.
/// Why:
///   `git status` does not compare the worktree copy of an entry the index marks assume-unchanged or skip-worktree,
///  so the guard measured a clean worktree while the person's bytes stood at a tracked path,
///  and the run of 2026-11-15 had a wrapped `git reset --hard` replace exactly that edit.
///  The same-length edit with its time put back is that run's state,
///  and it is what makes a reading of times pass and a reading of bytes refuse.
fn a_linked_worktree_with_an_edit_the_index_mark_hides(
    fixture: &Fixture,
    mark: &str,
) -> (PathBuf, PathBuf) {
    let repo: PathBuf = repository(fixture, OsStr::new("repo"));
    std::fs::write(repo.join("f.txt"), b"base\n").expect("tracked file");
    git(fixture, repo.as_path(), &["add", "--", "f.txt"]);
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    git(
        fixture,
        repo.as_path(),
        &["switch", "--quiet", "--create", "topic"],
    );
    // The topic changes a file of its own, so `f.txt` is the same in both trees and a form over `topic`
    //  really writes it: measured with Git 2.56.1, `git reset --hard topic` wrote a marked `f.txt` at exit 0
    //  when `topic` changed only another path, and refused with `Entry 'f.txt' not uptodate` when it changed
    //  `f.txt` itself.
    std::fs::write(repo.join("topic.txt"), b"two\n").expect("the topic's file");
    git(fixture, repo.as_path(), &["add", "--", "topic.txt"]);
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=topic"],
    );
    git(fixture, repo.as_path(), &["switch", "--quiet", "main"]);
    let linked: PathBuf = fixture.root.join("linked");
    git(
        fixture,
        repo.as_path(),
        &["worktree", "add", "--quiet", "-b", "side", "../linked"],
    );
    git(
        fixture,
        linked.as_path(),
        &["update-index", mark, "--", "f.txt"],
    );
    let path: PathBuf = linked.join("f.txt");
    let before: std::fs::Metadata = std::fs::metadata(path.as_path()).expect("the tracked file");
    let saved: std::time::SystemTime = before.modified().expect("its modification time");
    // What: the edit is written to a new file and renamed over the tracked one, so its inode differs from the index
    //  entry's while its length and modification time are the ones the mark hides.
    // Why: overwriting the same inode leaves an index entry whose stored inode matches the file; whether Git
    //  compares the bytes or trusts the stat then depends on the second the index file was last written in (the
    //  racy rule), so a whole run that crossed that boundary left the opt-out checkout skipping the path.
    let edited: PathBuf = linked.join("f.txt.edited");
    std::fs::write(edited.as_path(), b"evil\n").expect("the person's edit");
    let file: std::fs::File = std::fs::File::options()
        .write(true)
        .open(edited.as_path())
        .expect("the edited file");
    file.set_times(std::fs::FileTimes::new().set_modified(saved))
        .expect("the time put back");
    drop(file);
    std::fs::rename(edited.as_path(), path.as_path()).expect("the edit replaces the tracked file");
    return (repo, linked);
}

/// What:
///  A linked worktree whose `f.txt` is recorded executable in the index,
///  whose only change is that the person removed the executable bit,
///  and whose index entry carries the mark.
///  The repository and linked worktree come back.
/// Why:
///  `git status` does not compare the mode of a marked entry,
///  and a forced checkout restores the index's mode without saying anything.
fn a_linked_worktree_with_an_executable_bit_the_index_mark_hides(
    fixture: &Fixture,
    mark: &str,
) -> (PathBuf, PathBuf) {
    let repo: PathBuf = repository(fixture, OsStr::new("repo"));
    git(
        fixture,
        repo.as_path(),
        &["config", "core.filemode", "true"],
    );
    std::fs::write(repo.join("f.txt"), b"base\n").expect("tracked file");
    std::fs::set_permissions(
        repo.join("f.txt"),
        std::os::unix::fs::PermissionsExt::from_mode(0o755),
    )
    .expect("tracked file's mode");
    git(fixture, repo.as_path(), &["add", "--", "f.txt"]);
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    git(
        fixture,
        repo.as_path(),
        &["switch", "--quiet", "--create", "topic"],
    );
    std::fs::write(repo.join("topic.txt"), b"two\n").expect("the topic's file");
    git(fixture, repo.as_path(), &["add", "--", "topic.txt"]);
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=topic"],
    );
    git(fixture, repo.as_path(), &["switch", "--quiet", "main"]);
    let linked: PathBuf = fixture.root.join("linked");
    git(
        fixture,
        repo.as_path(),
        &["worktree", "add", "--quiet", "-b", "side", "../linked"],
    );
    git(
        fixture,
        linked.as_path(),
        &["update-index", mark, "--", "f.txt"],
    );
    let path: PathBuf = linked.join("f.txt");
    std::fs::set_permissions(
        path.as_path(),
        std::os::unix::fs::PermissionsExt::from_mode(0o644),
    )
    .expect("the person's mode");
    return (repo, linked);
}

/// What:
///  A change of the executable bit alone behind either index mark is kept,
///  and a forced checkout or restore is refused with the path named;
///  the opt-out runs the form and loses the bit as Git does.
/// Why:
///  Without the mode comparison the guard reads a clean worktree and a forced form
///  sets the bit back to the index's mode with no copy kept anywhere.
#[test]
fn a_changed_executable_bit_the_index_mark_hides_is_kept() {
    let fixture: Fixture = fixture("discard-mode-behind-a-mark");
    let (repo, linked): (PathBuf, PathBuf) =
        a_linked_worktree_with_an_executable_bit_the_index_mark_hides(
            &fixture,
            "--assume-unchanged",
        );
    let path: PathBuf = linked.join("f.txt");
    let mode_of = || -> u32 {
        return std::fs::metadata(path.as_path())
            .expect("the tracked file")
            .permissions()
            .mode()
            & 0o7777;
    };
    assert_eq!(
        porcelain(&fixture, linked.as_path()),
        String::new(),
        "the mark hides the mode change from every status"
    );
    assert_eq!(mode_of(), 0o644, "the person removed the executable bit");
    for arguments in [
        vec!["checkout", "--", "f.txt"],
        vec!["restore", "--", "f.txt"],
    ] {
        let observed: Observed = run_wrapped(&fixture, linked.as_path(), arguments.as_slice());
        assert_eq!(
            mode_of(),
            0o644,
            "{arguments:?} set the executable bit back: {}",
            stderr_of(&observed)
        );
        assert!(
            rejected_by_policy(&observed),
            "{arguments:?}: {}",
            stderr_of(&observed)
        );
        assert!(
            stderr_of(&observed).contains("f.txt"),
            "{arguments:?} names the path: {}",
            stderr_of(&observed)
        );
    }
    // A skip-worktree entry is written only by the spellings that name it.
    git(
        &fixture,
        linked.as_path(),
        &["update-index", "--no-assume-unchanged", "--", "f.txt"],
    );
    git(
        &fixture,
        linked.as_path(),
        &["update-index", "--skip-worktree", "--", "f.txt"],
    );
    for arguments in [
        vec!["checkout", "--ignore-skip-worktree-bits", "--", "f.txt"],
        vec!["restore", "--ignore-skip-worktree-bits", "--", "f.txt"],
    ] {
        let observed: Observed = run_wrapped(&fixture, linked.as_path(), arguments.as_slice());
        assert_eq!(
            mode_of(),
            0o644,
            "{arguments:?} set the executable bit back: {}",
            stderr_of(&observed)
        );
        assert!(
            rejected_by_policy(&observed),
            "{arguments:?}: {}",
            stderr_of(&observed)
        );
    }
    // The opt-out runs the form as Git runs it: the bit goes back to the index's mode.
    git(
        &fixture,
        linked.as_path(),
        &["update-index", "--no-skip-worktree", "--", "f.txt"],
    );
    git(
        &fixture,
        linked.as_path(),
        &["update-index", "--assume-unchanged", "--", "f.txt"],
    );
    let opted_out: Observed = run_wrapped(
        &fixture,
        linked.as_path(),
        &["checkout", WORKTREE_ENFORCEMENT_ESCAPE_HATCH, "--", "f.txt"],
    );
    assert!(!rejected_by_policy(&opted_out), "{}", stderr_of(&opted_out));
    assert_eq!(opted_out.code, Some(0), "{}", stderr_of(&opted_out));
    assert_eq!(
        mode_of(),
        0o755,
        "the opt-out did not run the form as Git runs it"
    );
    assert!(
        repo.join("f.txt").is_file(),
        "the main worktree is untouched"
    );
    remove(&fixture);
}

/// What:
///  Every form that writes worktree files over a tracked path is refused while an edit stands behind an index mark,
///  the edit keeps its bytes,
///  the spelling that names skip-worktree entries is refused for those entries alone,
///  and the printed opt-out runs the form as Git runs it.
/// Why:
///  The status the guard reads lists nothing in this state,
///  so without the reading this control holds the form would run and the person's bytes would be gone.
///  Real Git's own answers here are measured with Git 2.56.1 in throwaway repositories:
///  `reset --hard`,
///  `checkout --force`,
///  `switch --discard-changes`,
///  `restore -- <path>`,
///  `checkout -- <path>`,
///  `read-tree --reset -u`,
///  `checkout-index --force --all` and `rm --force` all replace or delete an assume-unchanged entry's file,
///  `checkout-index --force --all` leaves a skip-worktree entry's file alone while the same form with
///  `--ignore-skip-worktree-bits` replaces it,
///  and `reset --keep` leaves the edit.
#[test]
fn a_form_never_writes_over_an_edit_the_index_mark_hides() {
    let fixture: Fixture = fixture("discard-edit-behind-a-mark");
    let (repo, linked): (PathBuf, PathBuf) =
        a_linked_worktree_with_an_edit_the_index_mark_hides(&fixture, "--assume-unchanged");
    let person: &[u8] = b"evil\n";
    assert_eq!(
        porcelain(&fixture, linked.as_path()),
        String::new(),
        "the mark hides the edit from every status"
    );
    for arguments in [
        vec!["reset", "--hard", "topic"],
        vec!["checkout", "--force", "topic"],
        vec!["switch", "--discard-changes", "topic"],
        vec!["restore", "--", "f.txt"],
        vec!["checkout", "--", "f.txt"],
        vec!["read-tree", "--reset", "-u", "topic"],
        vec!["checkout-index", "--force", "--all"],
        vec!["rm", "--force", "--", "f.txt"],
    ] {
        let observed: Observed = run_wrapped(&fixture, linked.as_path(), arguments.as_slice());
        // The bytes come first: without the guard this is the loss the control exists to show.
        let kept: Vec<u8> = std::fs::read(linked.join("f.txt")).unwrap_or_default();
        assert!(
            kept == person,
            "{arguments:?} wrote over the edit the mark hides: {kept:?}"
        );
        assert!(
            rejected_by_policy(&observed),
            "{arguments:?}: {}",
            stderr_of(&observed)
        );
        assert!(
            stderr_of(&observed).contains(WORKTREE_ENFORCEMENT_ESCAPE_HATCH),
            "{arguments:?} names the opt-out: {}",
            stderr_of(&observed)
        );
        assert!(
            stderr_of(&observed).contains("f.txt"),
            "{arguments:?} names the path: {}",
            stderr_of(&observed)
        );
    }
    // A mode that leaves the marked file alone is let through, and the edit is still there afterwards.
    let kept: Observed = run_wrapped(&fixture, linked.as_path(), &["reset", "--keep", "topic"]);
    assert!(!rejected_by_policy(&kept), "{}", stderr_of(&kept));
    assert_eq!(
        std::fs::read(linked.join("f.txt")).expect("the person's file"),
        person,
        "a reset --keep leaves the marked file where it is"
    );
    // A skip-worktree entry is written only by the spellings that name it.
    git(
        &fixture,
        linked.as_path(),
        &["update-index", "--no-assume-unchanged", "--", "f.txt"],
    );
    git(
        &fixture,
        linked.as_path(),
        &["update-index", "--skip-worktree", "--", "f.txt"],
    );
    for arguments in [
        vec![
            "checkout-index",
            "--force",
            "--all",
            "--ignore-skip-worktree-bits",
        ],
        vec!["checkout", "--ignore-skip-worktree-bits", "--", "f.txt"],
        vec!["restore", "--ignore-skip-worktree-bits", "--", "f.txt"],
    ] {
        let observed: Observed = run_wrapped(&fixture, linked.as_path(), arguments.as_slice());
        assert!(
            rejected_by_policy(&observed),
            "{arguments:?}: {}",
            stderr_of(&observed)
        );
        assert_eq!(
            std::fs::read(linked.join("f.txt")).expect("the person's file"),
            person,
            "{arguments:?} wrote over the skip-worktree entry"
        );
    }
    let unnamed: Observed = run_wrapped(
        &fixture,
        linked.as_path(),
        &["checkout-index", "--force", "--all"],
    );
    assert!(!rejected_by_policy(&unnamed), "{}", stderr_of(&unnamed));
    assert_eq!(
        std::fs::read(linked.join("f.txt")).expect("the person's file"),
        person,
        "the spelling without the flag leaves a skip-worktree entry alone"
    );
    // The opt-out runs the form, and it leaves what real Git leaves: the edit is replaced.
    git(
        &fixture,
        linked.as_path(),
        &["update-index", "--no-skip-worktree", "--", "f.txt"],
    );
    git(
        &fixture,
        linked.as_path(),
        &["update-index", "--assume-unchanged", "--", "f.txt"],
    );
    // A path checkout writes the entry's own bytes whatever the mark says, so the opt-out's effect is
    //  the loss the refusal kept back: `git checkout -- f.txt` replaced the marked edit (Git 2.56.1).
    let opted_out: Observed = run_wrapped(
        &fixture,
        linked.as_path(),
        &["checkout", WORKTREE_ENFORCEMENT_ESCAPE_HATCH, "--", "f.txt"],
    );
    assert!(!rejected_by_policy(&opted_out), "{}", stderr_of(&opted_out));
    assert_eq!(opted_out.code, Some(0), "{}", stderr_of(&opted_out));
    assert_eq!(
        std::fs::read(linked.join("f.txt")).expect("the checked-out file"),
        b"base\n",
        "the opt-out did not run the form as Git runs it"
    );
    assert!(
        repo.join("f.txt").is_file(),
        "the main worktree is untouched"
    );
    remove(&fixture);
}

/// What:
///  A repository that records one submodule,
///  a linked worktree of it on a branch of its own,
///  `submodule.sub.ignore=all` in the repository's settings,
///  and a tracked edit inside the submodule's own worktree.
/// Why:
///   The setting is what a person uses to keep an outer status quiet,
///  and it is what hid a submodule's edit from the guard:
///  a run recorded `submodule.sub.ignore=all` hiding an edit that
///  `git checkout -f --recurse-submodules other` then replaced.
fn a_linked_worktree_with_a_submodules_own_edit(fixture: &Fixture) -> (PathBuf, PathBuf) {
    let library: PathBuf = repository(fixture, OsStr::new("library"));
    std::fs::write(library.join("s.txt"), b"one\n").expect("the library's file");
    git(fixture, library.as_path(), &["add", "--", "s.txt"]);
    git(
        fixture,
        library.as_path(),
        &["commit", "--quiet", "--message=one"],
    );
    std::fs::write(library.join("s.txt"), b"two\n").expect("the library's second file");
    git(
        fixture,
        library.as_path(),
        &["commit", "--quiet", "--all", "--message=two"],
    );
    let repo: PathBuf = repository(fixture, OsStr::new("repo"));
    std::fs::write(repo.join("outer.txt"), b"outer\n").expect("the outer file");
    git(fixture, repo.as_path(), &["add", "--", "outer.txt"]);
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=outer"],
    );
    git(
        fixture,
        repo.as_path(),
        &[
            "-c",
            "protocol.file.allow=always",
            "submodule",
            "add",
            "--quiet",
            library.to_str().expect("a text path"),
            "sub",
        ],
    );
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=submodule"],
    );
    git(
        fixture,
        repo.as_path(),
        &["switch", "--quiet", "--create", "topic"],
    );
    std::fs::write(repo.join("topic.txt"), b"the topic's file\n").expect("the topic's file");
    git(fixture, repo.as_path(), &["add", "--", "topic.txt"]);
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=topic"],
    );
    git(fixture, repo.as_path(), &["switch", "--quiet", "main"]);
    let linked: PathBuf = fixture.root.join("linked");
    git(
        fixture,
        repo.as_path(),
        &["worktree", "add", "--quiet", "-b", "side", "../linked"],
    );
    git(
        fixture,
        linked.as_path(),
        &[
            "-c",
            "protocol.file.allow=always",
            "submodule",
            "update",
            "--quiet",
            "--init",
            "--recursive",
        ],
    );
    git(
        fixture,
        linked.as_path(),
        &["config", "submodule.sub.ignore", "all"],
    );
    std::fs::write(linked.join("sub/s.txt"), b"the person's edit\n").expect("the edit");
    return (repo, linked);
}

/// What:
///  A recursive form is refused while a submodule's own worktree holds a tracked edit,
///  the edit keeps its bytes,
///  and the refusal names the submodule and the path inside it.
/// Why:
///  The outer status lists nothing while `submodule.sub.ignore=all` stands,
///  so the guard measured a clean worktree and the form wrote the submodule to the commit the target tree records.
///  Real Git's own answers here are measured with Git 2.56.1 in throwaway repositories of this shape:
///  `checkout --force --recurse-submodules`,
///  `switch --discard-changes --recurse-submodules`,
///  `reset --hard --recurse-submodules`,
///  `read-tree --reset -u --recurse-submodules`,
///  `restore --recurse-submodules -- sub` and every one of those with `submodule.recurse=true` and no option
///  replace the submodule's tracked edit,
///  and leave its untracked and ignored files where they are,
///  which is why only tracked changes are asked about.
#[test]
fn a_recursive_form_never_replaces_a_submodules_own_tracked_edit() {
    let fixture: Fixture = fixture("discard-submodule-work");
    let (_repo, linked): (PathBuf, PathBuf) =
        a_linked_worktree_with_a_submodules_own_edit(&fixture);
    let person: &[u8] = b"the person's edit\n";
    assert_eq!(
        porcelain(&fixture, linked.as_path()),
        String::new(),
        "the setting hides the submodule's edit from the outer status"
    );
    for arguments in [
        vec!["checkout", "--force", "--recurse-submodules", "topic"],
        vec![
            "switch",
            "--discard-changes",
            "--recurse-submodules",
            "topic",
        ],
        vec!["reset", "--hard", "--recurse-submodules", "topic"],
        vec![
            "read-tree",
            "--reset",
            "-u",
            "--recurse-submodules",
            "topic",
        ],
        vec!["restore", "--recurse-submodules", "--", "sub"],
        vec!["-c", "submodule.recurse=true", "reset", "--hard", "topic"],
    ] {
        let observed: Observed = run_wrapped(&fixture, linked.as_path(), arguments.as_slice());
        // The bytes come first: without the guard this is the loss the control exists to show.
        let kept: Vec<u8> = std::fs::read(linked.join("sub/s.txt")).unwrap_or_default();
        assert!(
            kept == person,
            "{arguments:?} replaced the submodule's tracked edit: {kept:?}"
        );
        assert!(
            rejected_by_policy(&observed),
            "{arguments:?}: {}",
            stderr_of(&observed)
        );
        assert!(
            stderr_of(&observed).contains("sub"),
            "{arguments:?} names the submodule: {}",
            stderr_of(&observed)
        );
        assert!(
            stderr_of(&observed).contains("s.txt"),
            "{arguments:?} names the path inside it: {}",
            stderr_of(&observed)
        );
    }
    // A form that does not recurse leaves the submodule's worktree alone, and is let through.
    let single: Observed = run_wrapped(&fixture, linked.as_path(), &["reset", "--hard", "topic"]);
    assert!(!rejected_by_policy(&single), "{}", stderr_of(&single));
    assert_eq!(
        std::fs::read(linked.join("sub/s.txt")).expect("the submodule's file"),
        person,
        "a form that does not recurse writes no submodule's worktree"
    );
    remove(&fixture);
}

/// What:
///  Issue 6979's commands over an edit behind skip-worktree:
///  `git rm -f --sparse s.txt` is refused with the mark and path named,
///  and the edit stands.
/// Why:
///  The status lists nothing about the edit,
///  so the guard used to let the command delete the only copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const observed = wrapped(['rm', '-f', '--sparse', 's.txt']);
/// expect(observed.stderr).toContain('skip-worktree');
/// expect(readFileSync(linked + '/s.txt')).toBe('MY EDIT\n');
/// ```
#[test]
fn a_sparse_removal_of_an_edit_behind_skip_worktree_is_refused() {
    let fixture: Fixture = fixture("sparse-rm-skip-worktree");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    std::fs::write(repo.join("s.txt"), b"committed content\n").expect("s.txt");
    git(&fixture, repo.as_path(), &["add", "--", "s.txt"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    let linked: PathBuf = fixture.root.join("linked");
    git(
        &fixture,
        repo.as_path(),
        &["worktree", "add", "--quiet", "-b", "side", "../linked"],
    );
    git(
        &fixture,
        linked.as_path(),
        &["update-index", "--skip-worktree", "--", "s.txt"],
    );
    std::fs::write(linked.join("s.txt"), b"MY EDIT\n").expect("the hidden edit");
    assert_eq!(
        porcelain(&fixture, linked.as_path()),
        String::new(),
        "the skip-worktree mark hides the edit from the status"
    );
    let observed: Observed = run_wrapped(
        &fixture,
        linked.as_path(),
        &["rm", "-f", "--sparse", "s.txt"],
    );
    // The bytes come first: without the fix this is the loss the control exists to show.
    let kept: Vec<u8> = std::fs::read(linked.join("s.txt")).unwrap_or_default();
    assert!(
        kept == b"MY EDIT\n",
        "the removal deleted the edit behind skip-worktree: {kept:?} ({})",
        stderr_of(&observed)
    );
    assert!(
        rejected_by_policy(&observed),
        "the removal over the hidden edit was let through: {}",
        stderr_of(&observed)
    );
    let said: String = stderr_of(&observed);
    assert!(
        said.contains("skip-worktree") && said.contains("s.txt"),
        "the refusal names the mark and the path: {said}"
    );
    remove(&fixture);
}
