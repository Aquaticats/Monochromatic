//! What:
//!  The abort and skip forms (`git merge --abort`,
//!  `git rebase --abort`,
//!  `git cherry-pick --abort`,
//!  `git revert --abort`,
//!  `git am --abort` and the `--skip` forms of the same operations) through the built executable,
//!  while the operation they undo is in progress.
//! Why:
//!  The owner's rule is that a command which would discard work standing nowhere else is refused,
//!  and that the person who means it runs it with the guard's opt-out
//!  (`doc/handover/cli-git-rust-implementation.md`,
//! the answers of 2026-11-12T10:35:07).
//!  An operation that stops with conflicts makes `git status` unclean by itself,
//!  so a guard that read only that status refused every abort form for as long as the operation waited,
//! which is exactly when a person reaches for one.
//!  Here the abort runs when the only changes are the operation's own,
//!  it is refused before anything is changed when the person's own work would go,
//!  the refusal names that work,
//! the quit form that keeps it and the opt-out,
//!  the opt-out leaves the same state real Git leaves,
//!  and nothing is ever copied.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const merge = await wrapped(['merge', 'topic']);           // CONFLICT
//! expect(await wrapped(['merge', '--abort'])).toExit(1);      // refused, merged state intact
//! expect(await wrapped(['merge', '--no-enforce-worktree', '--abort'])).toExit(0);
//! ```

/// Owned and borrowed operating-system text for the fixture paths.
/// What:
///     `OsStr` borrows raw path text and `PathBuf`/`Path` hold paths.
/// Why:
///     Fixture repositories are opened by the borrowed name `repo`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OsStr } from 'node:os';
/// ```
use std::ffi::OsStr;
use super::support::{
    bounded,
    bounded_for,
};
/// What:
///  The corpus and fixtures of the word-level second merge pass.
/// Why:
///  The abort controls need a conflict the pass resolves and one it leaves,
///  and those inputs are defined once in the pass's own controls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ADJACENT, STOPS, Stop, arguments_of, corpus, expected_after, prepared, tracked, unmerged } from './binary_word_merge_tests';
/// ```
use super::word_merge::{
    ADJACENT,
    STOPS,
    Stop,
    arguments_of,
    corpus,
    expected_after,
    prepared,
    tracked,
    unmerged,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable;
use crate::support_fixture_directories::{
    fixture,
    remove,
};
use crate::support_fixture_service::Fixture;
use crate::support_native_git_command::direct;
use crate::support_observation::{
    Observed,
    observe,
};
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    repository,
    run_direct,
    run_wrapped,
    stderr_of,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
/// The crate's command wait that keeps a ceiling.
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Child,
    Command,
    Output,
};
/// A span of time,
/// which is what bounds every wait of this file.
use std::time::{
    Duration,
    Instant,
};

/// How long one real-Git command this file starts may run before the control ends it.
/// Why this value:
///  `PLUMBING_STEP_CEILING` is the crate's own ceiling for one quick Git command
///  (`git_policy_cli::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits`),
///  measured at twelve times the slowest read step of the service's 1,651 landings (9,663 ms),
///  and every command below is one such step:
/// `init`,
/// `add`,
/// `commit`,
/// `switch` and one `mkfifo`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_QUERY_CEILING: Duration = PLUMBING_STEP_CEILING;
/// ```
const A_QUERY_CEILING: Duration = git_policy_cli::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::PLUMBING_STEP_CEILING;

/// What:
///  The bound one command this file starts through the wrapper runs under,
///  read as a span from the text the command line states.
/// Why:
///  `bounded_for` gives every command it builds the crate's own `timeout`,
///  `TIME_BOUND_SECONDS`,
///  and the pause controls below give theirs `PAUSED_COMMAND_SECONDS`;
///  a wait on such a command must name the same bound the line carries,
///  and the line is text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aBoundFrom(stated: string): number { return Number(stated) * 1000; }   // throws when it is no number
/// ```
fn a_bound_from(stated: &str) -> Duration {
    // What: the bound as a count of seconds, parsed from the text the command line takes.
    // Why:  a text and a span are not one type, and this is the one place the conversion happens.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const seconds = Number(stated);
    // ```
    let seconds: u64 = stated.parse().expect("a bound is a count of seconds");
    // What: the span those seconds name.
    // Why:  the waits below take a span.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return seconds * 1000;
    // ```
    return Duration::from_secs(seconds);
}

/// Runs real Git and accepts any status,
///  because an operation that stops with a conflict exits nonzero.
fn attempt(
    fixture: &Fixture,
    directory: &Path,
    arguments: &[&str],
) {
    let mut command: Command = direct(fixture);
    command
        .current_dir(directory)
        .args(arguments)
        .env("GIT_EDITOR", "true")
        .env("GIT_PAGER", "cat");
    let _output: Output = output_of_within_bound(&mut command, A_QUERY_CEILING)
        .expect("native Git answers within the crate's ceiling for one command");
}

/// The fixture's `bin/git` link,
///  for the few queries the controls make themselves.
fn plain(
    fixture: &Fixture,
    directory: &Path,
    arguments: &[&str],
) -> String {
    let mut command: Command = direct(fixture);
    command.current_dir(directory).args(arguments);
    let output: Output = output_of_within_bound(&mut command, A_QUERY_CEILING)
        .expect("native Git answers within the crate's ceiling for one command");
    return String::from_utf8_lossy(output.stdout.as_slice()).into_owned()
        + &String::from_utf8_lossy(output.stderr.as_slice());
}

/// The common Git directory of the repository a directory belongs to.
fn common_dir(
    fixture: &Fixture,
    directory: &Path,
) -> PathBuf {
    let text: String = plain(
        fixture,
        directory,
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
    );
    return PathBuf::from(text.trim());
}

/// Every file the wrapper's copy folder holds,
/// by its path below that folder.
/// Why:
///   Nothing is copied any more,
///  so every control that could have earned a copy asserts this list is empty.
fn saved_copy_names(common_dir: &Path) -> Vec<String> {
    let mut found: Vec<String> = Vec::<String>::new();
    let root: PathBuf = common_dir.join("monochromatic-git-policy-cli/discarded");
    let mut pending: Vec<PathBuf> = vec![root];
    while let Some(directory) = pending.pop() {
        let Ok(entries) = std::fs::read_dir(directory.as_path()) else {
            continue;
        };
        for entry in entries.flatten() {
            let path: PathBuf = entry.path();
            if path.is_dir() {
                pending.push(path);
                continue;
            }
            found.push(path.display().to_string());
        }
    }
    found.sort();
    return found;
}

/// The audit lines of a common Git directory,
///  newest last.
fn audit_lines(common_dir: &Path) -> Vec<String> {
    let text: String =
        std::fs::read_to_string(common_dir.join("monochromatic-git-policy-cli-audit.jsonl"))
            .unwrap_or_default();
    return text.lines().map(str::to_owned).collect();
}

/// A repository whose `side` branch and `main` branch both changed `a.txt`,
///  with a linked worktree on a new branch `work` checked out at `../work`,
///  which holds both edits and no merge yet.
fn linked_worktree_with_a_diverged_side(fixture: &Fixture) -> PathBuf {
    let repo: PathBuf = repository(fixture, std::ffi::OsStr::new("repo"));
    std::fs::write(repo.join("a.txt"), b"base\n").expect("tracked file");
    std::fs::write(repo.join("b.txt"), b"base b\n").expect("tracked file");
    std::fs::write(repo.join("victim.txt"), b"HEAD holds this\n").expect("tracked file");
    git(
        fixture,
        repo.as_path(),
        &["add", "--", "a.txt", "b.txt", "victim.txt"],
    );
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    git(
        fixture,
        repo.as_path(),
        &["checkout", "--quiet", "-b", "side"],
    );
    std::fs::write(repo.join("a.txt"), b"side\n").expect("side edit");
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=side"],
    );
    git(fixture, repo.as_path(), &["checkout", "--quiet", "main"]);
    std::fs::write(repo.join("a.txt"), b"main\n").expect("main edit");
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=main"],
    );
    let linked: PathBuf = fixture.root.join("work");
    git(
        fixture,
        repo.as_path(),
        &[
            "worktree", "add", "--quiet", "-b", "work", "../work", "main",
        ],
    );
    return linked;
}

/// Whether the policy rejected the command.
fn rejected(observed: &Observed) -> bool {
    return observed.code == Some(1)
        && stderr_of(observed).contains("\"policyId\":\"linked-worktree-only\"");
}

/// What a directory holds,
/// as a person reads it:
///  the porcelain status,
///  the tree `HEAD` names,
///  and the bytes of the files the caller names.
///  `&[&str]` borrows those file names.
/// Why:
///   A refusal's opt-out has to leave the state real Git leaves,
///  and comparing a status against a status misses the bytes Git replaced.
fn state_after(
    fixture: &Fixture,
    directory: &Path,
    paths: &[&str],
) -> String {
    let mut text: String = plain(fixture, directory, &["status", "--porcelain=v1"]);
    // The tree is content-addressed, so two fixtures built the same way have the same tree and not the same commit
    //  (a commit also holds its time), which is what a comparison of two states can use.
    text.push_str(plain(fixture, directory, &["rev-parse", "HEAD^{tree}"]).as_str());
    for path in paths {
        let bytes: Vec<u8> = std::fs::read(directory.join(path)).unwrap_or_default();
        text.push_str(
            format!(
                "\n{path} holds {}",
                String::from_utf8_lossy(bytes.as_slice())
            )
            .as_str(),
        );
    }
    return text;
}

/// A merge of `side` that stopped at a conflict,
///  whose hand resolution is the person's own work.
///  `Option<&str>` names the merge strategy,
/// and nothing uses the one Git picks.
fn linked_worktree_at_a_conflicted_merge_with(
    fixture: &Fixture,
    strategy: Option<&str>,
) -> PathBuf {
    let linked: PathBuf = linked_worktree_with_a_diverged_side(fixture);
    let arguments: Vec<&str> = match strategy {
        Some(named) => vec!["merge", "--no-ff", "-s", named, "side"],
        None => vec!["merge", "side"],
    };
    attempt(fixture, linked.as_path(), arguments.as_slice());
    let during: String = plain(fixture, linked.as_path(), &["status", "--porcelain=v1"]);
    assert!(
        during.contains("UU a.txt"),
        "a conflicted merge is in progress: {during}"
    );
    return linked;
}

/// The same,
/// with the strategy Git picks.
fn linked_worktree_at_a_conflicted_merge(fixture: &Fixture) -> PathBuf {
    return linked_worktree_at_a_conflicted_merge_with(fixture, None);
}

/// What:
///  A repository whose `a.txt` `side` and `main` both changed,
///  with the merge of `side` stopped at a conflict in the main worktree itself.
///  `Option<&str>` names the merge strategy.
/// Why:
///  The owner decided on 2026-11-13 that an abort is judged by the work it would discard
///  in the main worktree as in a linked one,
///  which ends the older rule that every abort there is refused;
///  both outcomes need a control in the main worktree itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const repo = mainWorktreeAtAConflictedMerge(fixture, undefined);
/// ```
fn main_worktree_at_a_conflicted_merge(
    fixture: &Fixture,
    strategy: Option<&str>,
) -> PathBuf {
    let repo: PathBuf = repository(fixture, std::ffi::OsStr::new("repo"));
    std::fs::write(repo.join("a.txt"), b"base\n").expect("tracked file");
    git(fixture, repo.as_path(), &["add", "--", "a.txt"]);
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    git(
        fixture,
        repo.as_path(),
        &["checkout", "--quiet", "-b", "side"],
    );
    std::fs::write(repo.join("a.txt"), b"side\n").expect("side edit");
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=side"],
    );
    git(fixture, repo.as_path(), &["checkout", "--quiet", "main"]);
    std::fs::write(repo.join("a.txt"), b"main\n").expect("main edit");
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=main"],
    );
    let arguments: Vec<&str> = match strategy {
        Some(named) => vec!["merge", "--no-ff", "-s", named, "side"],
        None => vec!["merge", "side"],
    };
    attempt(fixture, repo.as_path(), arguments.as_slice());
    let during: String = plain(fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    assert!(
        during.contains("UU a.txt"),
        "a conflicted merge is in progress in the main worktree: {during}"
    );
    return repo;
}

/// The merge's own state is the only thing there is,
///  and the abort runs exactly as real Git runs it,
///  saves nothing and adds no line.
#[test]
fn a_merge_abort_runs_when_the_merge_s_own_changes_are_all_there_is() {
    let fixture: Fixture = fixture("abort-merge-own");
    let linked: PathBuf = linked_worktree_at_a_conflicted_merge(&fixture);
    let observed: Observed = run_wrapped(&fixture, linked.as_path(), &["merge", "--abort"]);
    let said: String = stderr_of(&observed);
    let after: String = plain(&fixture, linked.as_path(), &["status", "--porcelain=v1"]);
    let copies: Vec<String> = saved_copy_names(common_dir(&fixture, linked.as_path()).as_path());
    let contents: String = std::fs::read_to_string(linked.join("a.txt")).unwrap_or_default();
    assert_eq!(observed.code, Some(0), "{said}");
    assert!(!rejected(&observed), "{said}");
    assert_eq!(
        after.trim(),
        "",
        "the worktree is back to the state before the merge: {said}"
    );
    assert_eq!(
        contents, "main\n",
        "the file holds the branch's own content again: {said}"
    );
    assert!(
        copies.is_empty(),
        "the merge's own state needs no copy: {copies:?}"
    );
    assert!(
        !git_path_is_there(&fixture, linked.as_path(), "MERGE_HEAD"),
        "the merge state is gone: {said}"
    );
    let common: PathBuf = common_dir(&fixture, linked.as_path());
    let audit: Vec<String> = audit_lines(common.as_path());
    let last: &String = audit.last().expect("one audit line");
    assert!(last.contains("\"outcome\":\"allowed\""), "{last}");
    assert!(last.contains("\"form\":\"AbortMerge\""), "{last}");
    assert!(
        last.contains("\"dirty\":null"),
        "no status was read: {last}"
    );
    remove(&fixture);
}

/// A conflict resolved by hand is the person's work,
///  so the abort is refused before anything is changed,
///  and the refusal names the file,
/// the kind of work,
/// the quit form and the opt-out.
#[test]
fn a_merge_abort_refuses_a_hand_resolution_and_names_it() {
    let fixture: Fixture = fixture("abort-merge-hand");
    let linked: PathBuf = linked_worktree_at_a_conflicted_merge(&fixture);
    std::fs::write(linked.join("a.txt"), b"resolved by hand\n").expect("the resolution");
    let before: String = state_after(&fixture, linked.as_path(), &["a.txt"]);
    let observed: Observed = run_wrapped(&fixture, linked.as_path(), &["merge", "--abort"]);
    let said: String = stderr_of(&observed);
    assert!(
        rejected(&observed),
        "the abort would discard the resolution: {said}"
    );
    assert!(said.contains("git merge --abort is refused"), "{said}");
    assert!(
        said.contains("a.txt (a resolution or edit you made since Git stopped at the conflict)"),
        "{said}"
    );
    assert!(
        said.contains("Nothing was changed, and nothing was copied."),
        "{said}"
    );
    assert!(
        said.contains("git merge --quit"),
        "the way out that keeps the work: {said}"
    );
    assert!(
        said.contains("git merge --no-enforce-worktree --abort"),
        "the opt-out: {said}"
    );
    assert_eq!(
        state_after(&fixture, linked.as_path(), &["a.txt"]),
        before,
        "nothing was changed: {said}"
    );
    assert!(
        git_path_is_there(&fixture, linked.as_path(), "MERGE_HEAD"),
        "the merge still waits: {said}"
    );
    let copies: Vec<String> = saved_copy_names(common_dir(&fixture, linked.as_path()).as_path());
    assert!(copies.is_empty(), "nothing was copied: {copies:?}");
    let audit: Vec<String> = audit_lines(common_dir(&fixture, linked.as_path()).as_path());
    let last: &String = audit.last().expect("one audit line");
    assert!(last.contains("\"outcome\":\"rejected\""), "{last}");
    assert!(last.contains("\"form\":\"AbortMerge\""), "{last}");
    assert!(!last.contains("saved-"), "no record claims a copy: {last}");
    remove(&fixture);
}

/// The opt-out runs the abort,
/// and the state it leaves is the state real Git leaves in a repository built the same way.
#[test]
fn the_opt_out_leaves_the_state_real_git_leaves() {
    let hatched: Fixture = fixture("abort-merge-hatch");
    let linked: PathBuf = linked_worktree_at_a_conflicted_merge(&hatched);
    std::fs::write(linked.join("a.txt"), b"resolved by hand\n").expect("the resolution");
    let observed: Observed = run_wrapped(
        &hatched,
        linked.as_path(),
        &["merge", "--no-enforce-worktree", "--abort"],
    );
    let said: String = stderr_of(&observed);
    assert_eq!(observed.code, Some(0), "{said}");
    assert!(
        !git_path_is_there(&hatched, linked.as_path(), "MERGE_HEAD"),
        "the merge is gone: {said}"
    );
    // The same state, built the same way, where real Git runs the abort itself.
    let oracle: Fixture = fixture("abort-merge-hatch-oracle");
    let oracle_linked: PathBuf = linked_worktree_at_a_conflicted_merge(&oracle);
    std::fs::write(oracle_linked.join("a.txt"), b"resolved by hand\n").expect("the resolution");
    let direct: Observed = run_direct(&oracle, oracle_linked.as_path(), &["merge", "--abort"]);
    assert_eq!(
        direct.code,
        Some(0),
        "real Git runs the abort in the same state: {}",
        stderr_of(&direct)
    );
    assert_eq!(
        state_after(&hatched, linked.as_path(), &["a.txt", "victim.txt"]),
        state_after(&oracle, oracle_linked.as_path(), &["a.txt", "victim.txt"]),
        "the opt-out leaves what real Git leaves"
    );
    let audit: Vec<String> = audit_lines(common_dir(&hatched, linked.as_path()).as_path());
    let last: &String = audit.last().expect("one audit line");
    assert!(
        last.contains("\"outcome\":\"hatch\""),
        "the record says the guard stepped aside: {last}"
    );
    remove(&hatched);
    remove(&oracle);
}

/// The advice to stop the operation and keep the work gets the person out:
///  the quit form is allowed,
/// and it keeps the resolution and the files.
#[test]
fn the_advice_to_quit_keeps_the_work_and_ends_the_operation() {
    let fixture: Fixture = fixture("abort-merge-quit");
    let linked: PathBuf = linked_worktree_at_a_conflicted_merge(&fixture);
    std::fs::write(linked.join("a.txt"), b"resolved by hand\n").expect("the resolution");
    let refused: Observed = run_wrapped(&fixture, linked.as_path(), &["merge", "--abort"]);
    assert!(
        rejected(&refused),
        "the abort is refused first: {}",
        stderr_of(&refused)
    );
    assert!(
        stderr_of(&refused).contains("git merge --quit"),
        "the refusal names the quit form"
    );
    let observed: Observed = run_wrapped(&fixture, linked.as_path(), &["merge", "--quit"]);
    let said: String = stderr_of(&observed);
    assert_eq!(observed.code, Some(0), "{said}");
    assert!(
        !git_path_is_there(&fixture, linked.as_path(), "MERGE_HEAD"),
        "the merge is over: {said}"
    );
    assert_eq!(
        std::fs::read(linked.join("a.txt")).expect("the file"),
        b"resolved by hand\n",
        "the resolution is kept: {said}"
    );
    let staged: String = plain(
        &fixture,
        linked.as_path(),
        &["diff", "--cached", "--name-only"],
    );
    assert!(
        staged.contains("a.txt") || staged.contains("something"),
        "the index keeps what the quit left: {staged}"
    );
    remove(&fixture);
}

/// Content that stands only in the index is refused as such,
///  and the opt-out runs the abort as real Git does.
#[test]
fn a_merge_abort_refuses_content_only_the_index_holds() {
    let fixture: Fixture = fixture("abort-merge-index-only");
    let linked: PathBuf = linked_worktree_at_a_conflicted_merge(&fixture);
    std::fs::write(
        linked.join("new.txt"),
        b"content that stands only in the index\n",
    )
    .expect("the staged file");
    git(&fixture, linked.as_path(), &["add", "--", "new.txt"]);
    std::fs::remove_file(linked.join("new.txt")).expect("the worktree file goes");
    let observed: Observed = run_wrapped(&fixture, linked.as_path(), &["merge", "--abort"]);
    let said: String = stderr_of(&observed);
    assert!(
        rejected(&observed),
        "the abort would discard the staged content: {said}"
    );
    assert!(
        said.contains("new.txt (content only the index holds)"),
        "{said}"
    );
    assert!(said.contains("git merge --quit"), "{said}");
    let copies: Vec<String> = saved_copy_names(common_dir(&fixture, linked.as_path()).as_path());
    assert!(copies.is_empty(), "nothing was copied: {copies:?}");
    let hatched: Observed = run_wrapped(
        &fixture,
        linked.as_path(),
        &["merge", "--no-enforce-worktree", "--abort"],
    );
    assert_eq!(
        hatched.code,
        Some(0),
        "the opt-out runs the abort: {}",
        stderr_of(&hatched)
    );
    assert!(
        !git_path_is_there(&fixture, linked.as_path(), "MERGE_HEAD"),
        "the merge is gone"
    );
    remove(&fixture);
}

/// Every abort form is left to Git where no operation of its kind waits,
///  and Git's own refusal is what the caller sees,
///  because such a command discards nothing.
#[test]
fn every_abort_form_is_left_to_git_where_nothing_is_in_progress() {
    let fixture: Fixture = fixture("abort-nothing");
    let linked: PathBuf = linked_worktree_with_a_diverged_side(&fixture);
    std::fs::write(linked.join("a.txt"), b"the person's own work\n").expect("edit");
    let before: String = plain(&fixture, linked.as_path(), &["status", "--porcelain=v1"]);
    for arguments in [
        vec!["merge", "--abort"],
        vec!["rebase", "--abort"],
        vec!["cherry-pick", "--abort"],
        vec!["revert", "--abort"],
        vec!["am", "--abort"],
    ] {
        let observed: Observed = run_wrapped(&fixture, linked.as_path(), arguments.as_slice());
        let said: String = stderr_of(&observed);
        let lowered: String = said.to_lowercase();
        assert!(!rejected(&observed), "{arguments:?} is left to Git: {said}");
        assert_ne!(
            observed.code,
            Some(0),
            "{arguments:?} with nothing in progress exits nonzero: {said}"
        );
        assert!(
            lowered.contains("no merge to abort")
                || lowered.contains("no rebase in progress")
                || lowered.contains("no cherry-pick or revert in progress")
                || lowered.contains("not in progress"),
            "{arguments:?} carries Git's own words: {said}"
        );
    }
    assert_eq!(
        plain(&fixture, linked.as_path(), &["status", "--porcelain=v1"]),
        before,
        "nothing changed"
    );
    assert_eq!(
        std::fs::read(linked.join("a.txt")).expect("tracked file"),
        b"the person's own work\n"
    );
    assert!(
        saved_copy_names(common_dir(&fixture, linked.as_path()).as_path()).is_empty(),
        "nothing to save"
    );
    let audit: Vec<String> = audit_lines(common_dir(&fixture, linked.as_path()).as_path());
    let left: Vec<&String> = audit.iter().rev().take(5).collect();
    let forms: Vec<String> = [
        "AbortAm",
        "AbortPick",
        "AbortPick",
        "AbortRebase",
        "AbortMerge",
    ]
    .iter()
    .map(|form| {
        return format!("\"form\":\"{form}\"");
    })
    .collect();
    for (line, form) in left.iter().zip(forms.iter()) {
        assert!(line.contains("\"outcome\":\"allowed\""), "{line}");
        assert!(
            line.contains(form.as_str()),
            "the record names {form}: {line}"
        );
        assert!(
            line.contains("\"dirty\":null"),
            "no status was read: {line}"
        );
    }
    remove(&fixture);
}

/// A rebase that stopped at a conflict is undone by its own abort,
///  and the hand edit it would discard is refused.
#[test]
fn a_rebase_abort_refuses_the_person_s_edit() {
    let fixture: Fixture = fixture("abort-rebase");
    let linked: PathBuf = linked_worktree_with_a_diverged_side(&fixture);
    attempt(&fixture, linked.as_path(), &["rebase", "side"]);
    let during: String = plain(&fixture, linked.as_path(), &["status", "--porcelain=v1"]);
    assert!(!during.trim().is_empty(), "the rebase stopped: {during}");
    std::fs::write(linked.join("a.txt"), b"resolved by hand\n").expect("the resolution");
    let observed: Observed = run_wrapped(&fixture, linked.as_path(), &["rebase", "--abort"]);
    let said: String = stderr_of(&observed);
    assert!(
        rejected(&observed),
        "the rebase abort would discard the edit: {said}"
    );
    assert!(
        said.contains("a.txt (a resolution or edit you made since Git stopped at the conflict)"),
        "{said}"
    );
    assert!(said.contains("git rebase --quit"), "{said}");
    assert!(
        said.contains("git rebase --no-enforce-worktree --abort"),
        "{said}"
    );
    assert!(
        git_path_is_there(&fixture, linked.as_path(), "rebase-merge"),
        "the rebase still waits: {said}"
    );
    assert_eq!(
        std::fs::read(linked.join("a.txt")).expect("the file"),
        b"resolved by hand\n",
        "nothing was changed: {said}"
    );
    remove(&fixture);
}

/// A cherry-pick that stopped at a conflict refuses the hand resolution,
///  and its own quit form keeps the work.
#[test]
fn a_cherry_pick_abort_refuses_the_hand_resolution() {
    let fixture: Fixture = fixture("abort-pick");
    let linked: PathBuf = linked_worktree_with_a_diverged_side(&fixture);
    let side: String = plain(&fixture, linked.as_path(), &["rev-parse", "side"])
        .trim()
        .to_string();
    attempt(&fixture, linked.as_path(), &["cherry-pick", side.as_str()]);
    let during: String = plain(&fixture, linked.as_path(), &["status", "--porcelain=v1"]);
    assert!(during.contains("UU a.txt"), "the pick stopped: {during}");
    std::fs::write(linked.join("a.txt"), b"resolved by hand\n").expect("the resolution");
    let observed: Observed = run_wrapped(&fixture, linked.as_path(), &["cherry-pick", "--abort"]);
    let said: String = stderr_of(&observed);
    assert!(
        rejected(&observed),
        "the pick abort would discard the resolution: {said}"
    );
    assert!(
        said.contains("a.txt (a resolution or edit you made since Git stopped at the conflict)"),
        "{said}"
    );
    assert!(
        said.contains("git cherry-pick --quit or git revert --quit"),
        "{said}"
    );
    assert!(
        git_path_is_there(&fixture, linked.as_path(), "CHERRY_PICK_HEAD"),
        "the pick still waits: {said}"
    );
    let quit: Observed = run_wrapped(&fixture, linked.as_path(), &["cherry-pick", "--quit"]);
    assert_eq!(
        quit.code,
        Some(0),
        "the quit form is allowed: {}",
        stderr_of(&quit)
    );
    assert!(
        !git_path_is_there(&fixture, linked.as_path(), "CHERRY_PICK_HEAD"),
        "the pick is over"
    );
    assert_eq!(
        std::fs::read(linked.join("a.txt")).expect("the file"),
        b"resolved by hand\n",
        "the quit keeps the resolution"
    );
    remove(&fixture);
}

/// An `am` that stopped at a conflicting patch refuses the resolution,
///  and the opt-out aborts it exactly as real Git does.
#[test]
fn an_am_abort_refuses_the_hand_resolution() {
    let fixture: Fixture = fixture("abort-am");
    let linked: PathBuf = linked_worktree_with_a_diverged_side(&fixture);
    let patches: PathBuf = fixture.root.join("patches");
    std::fs::create_dir_all(patches.as_path()).expect("patch directory");
    git(
        &fixture,
        linked.as_path(),
        &[
            "format-patch",
            "--full-index",
            "--output-directory",
            patches.to_str().expect("UTF-8 path"),
            "side",
            "--max-count=1",
        ],
    );
    let patch: PathBuf = std::fs::read_dir(patches.as_path())
        .expect("patch directory")
        .flatten()
        .map(|entry| {
            return entry.path();
        })
        .next()
        .expect("one patch");
    let before: Vec<u8> = std::fs::read(linked.join("a.txt")).expect("the file before the am");
    // `--3way` is what makes the patch conflict in the index;
    //  without it Git refuses the patch and changes neither the index nor the file.
    attempt(
        &fixture,
        linked.as_path(),
        &["am", "--3way", patch.to_str().expect("UTF-8 path")],
    );
    let applying: String = plain(
        &fixture,
        linked.as_path(),
        &[
            "rev-parse",
            "--path-format=absolute",
            "--git-path",
            "rebase-apply/applying",
        ],
    );
    assert!(
        Path::new(applying.trim()).exists(),
        "the am stopped and waits: {applying}"
    );
    let during: String = plain(&fixture, linked.as_path(), &["status", "--porcelain=v1"]);
    assert!(
        during.contains("UU a.txt"),
        "the patch conflicted: {during}"
    );
    std::fs::write(linked.join("a.txt"), b"resolved by hand\n").expect("the resolution");
    let observed: Observed = run_wrapped(&fixture, linked.as_path(), &["am", "--abort"]);
    let said: String = stderr_of(&observed);
    assert!(
        rejected(&observed),
        "the am abort would discard the resolution: {said}"
    );
    assert!(said.contains("git am --abort is refused"), "{said}");
    assert!(said.contains("git am --quit"), "{said}");
    assert!(
        said.contains("git am --no-enforce-worktree --abort"),
        "{said}"
    );
    let hatched: Observed = run_wrapped(
        &fixture,
        linked.as_path(),
        &["am", "--no-enforce-worktree", "--abort"],
    );
    assert_eq!(
        hatched.code,
        Some(0),
        "the opt-out aborts the am: {}",
        stderr_of(&hatched)
    );
    assert_eq!(
        std::fs::read(linked.join("a.txt")).expect("the file after the abort"),
        before,
        "the file holds what stood before the am"
    );
    assert_eq!(
        plain(&fixture, linked.as_path(), &["status", "--porcelain=v1"]).trim(),
        "",
        "the am is undone"
    );
    remove(&fixture);
}

/// A linked worktree whose branch holds a merge of `feature`,
///  with `main` moved on,
///  so `git rebase --rebase-merges main` replays the merge and stops at it.
///  `local_env` adds a commit after the merge that tracks `local.env`,
///  which the replayed merge step is reached before.
fn linked_worktree_whose_rebase_recreates_a_merge(
    fixture: &Fixture,
    local_env: bool,
) -> PathBuf {
    let repo: PathBuf = repository(fixture, std::ffi::OsStr::new("repo"));
    std::fs::write(repo.join("a.txt"), b"base\n").expect("tracked file");
    git(fixture, repo.as_path(), &["add", "--", "a.txt"]);
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=c0"],
    );
    git(
        fixture,
        repo.as_path(),
        &["checkout", "--quiet", "-b", "feature"],
    );
    std::fs::write(repo.join("a.txt"), b"feature\n").expect("feature edit");
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=c1"],
    );
    git(fixture, repo.as_path(), &["checkout", "--quiet", "main"]);
    std::fs::write(repo.join("a.txt"), b"mainline\n").expect("mainline edit");
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=c2"],
    );
    git(
        fixture,
        repo.as_path(),
        &["checkout", "--quiet", "-b", "integration"],
    );
    attempt(fixture, repo.as_path(), &["merge", "feature"]);
    std::fs::write(repo.join("a.txt"), b"merged\n").expect("the merge's resolution");
    git(fixture, repo.as_path(), &["add", "--", "a.txt"]);
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=c3-merge"],
    );
    if local_env {
        std::fs::write(repo.join("local.env"), b"tracked\n").expect("the tracked local.env");
        git(fixture, repo.as_path(), &["add", "--", "local.env"]);
        git(
            fixture,
            repo.as_path(),
            &["commit", "--quiet", "--message=c5-adds-local.env"],
        );
    }
    git(fixture, repo.as_path(), &["checkout", "--quiet", "main"]);
    std::fs::write(repo.join("a.txt"), b"newmain\n").expect("newmain edit");
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=c4"],
    );
    let linked: PathBuf = fixture.root.join("work");
    git(
        fixture,
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "work",
            "../work",
            "integration",
        ],
    );
    return linked;
}

/// Whether a path inside a worktree's Git directory is there.
fn git_path_is_there(
    fixture: &Fixture,
    directory: &Path,
    name: &str,
) -> bool {
    return Path::new(
        plain(
            fixture,
            directory,
            &["rev-parse", "--path-format=absolute", "--git-path", name],
        )
        .trim(),
    )
    .exists();
}

/// A rebase that replays a merge is still the operation `git rebase --abort` ends,
///  even beside the `MERGE_HEAD` of the merge step it stopped at,
///  so the hand resolution is refused and the rebase is what is named.
#[test]
fn a_rebase_abort_at_a_rebase_merges_merge_step_refuses_the_hand_resolution() {
    let fixture: Fixture = fixture("abort-rebase-merges-step");
    let linked: PathBuf = linked_worktree_whose_rebase_recreates_a_merge(&fixture, false);
    attempt(
        &fixture,
        linked.as_path(),
        &["rebase", "--rebase-merges", "main"],
    );
    assert!(
        git_path_is_there(&fixture, linked.as_path(), "MERGE_HEAD"),
        "the merge step waits"
    );
    assert!(
        git_path_is_there(&fixture, linked.as_path(), "rebase-merge"),
        "the rebase waits"
    );
    std::fs::write(linked.join("a.txt"), b"resolved by hand\n").expect("the resolution");
    let observed: Observed = run_wrapped(&fixture, linked.as_path(), &["rebase", "--abort"]);
    let said: String = stderr_of(&observed);
    assert!(
        rejected(&observed),
        "the hand resolution is refused before the rebase goes: {said}"
    );
    assert!(said.contains("a.txt"), "the refusal names the file: {said}");
    assert!(
        said.contains("the rebase in progress still waits"),
        "{said}"
    );
    assert!(
        git_path_is_there(&fixture, linked.as_path(), "rebase-merge"),
        "the rebase still waits: {said}"
    );
    assert!(
        saved_copy_names(common_dir(&fixture, linked.as_path()).as_path()).is_empty(),
        "nothing was copied"
    );
    let audit: Vec<String> = audit_lines(common_dir(&fixture, linked.as_path()).as_path());
    let last: &String = audit.last().expect("one audit line");
    assert!(last.contains("\"form\":\"AbortRebase\""), "{last}");
    assert!(last.contains("\"outcome\":\"rejected\""), "{last}");
    remove(&fixture);
}

/// `git am --abort` ends a rebase that applies patches,
///  so the refusal names the rebase it ends and the command as typed.
#[test]
fn an_am_abort_during_an_apply_backend_rebase_refuses_the_hand_resolution() {
    let fixture: Fixture = fixture("abort-am-ends-rebase");
    let linked: PathBuf = linked_worktree_with_a_diverged_side(&fixture);
    attempt(&fixture, linked.as_path(), &["rebase", "--apply", "side"]);
    assert!(
        git_path_is_there(&fixture, linked.as_path(), "rebase-apply/rebasing"),
        "the rebase waits"
    );
    std::fs::write(linked.join("a.txt"), b"resolved by hand\n").expect("the resolution");
    let observed: Observed = run_wrapped(&fixture, linked.as_path(), &["am", "--abort"]);
    let said: String = stderr_of(&observed);
    assert!(
        rejected(&observed),
        "the hand resolution is refused: {said}"
    );
    assert!(
        said.contains("git am --abort is refused"),
        "the command is named as typed: {said}"
    );
    assert!(
        said.contains("rebase in progress still waits"),
        "the operation it ends is named: {said}"
    );
    assert!(
        !said.contains("the am in progress"),
        "no sentence calls the rebase an am: {said}"
    );
    let hatched: Observed = run_wrapped(
        &fixture,
        linked.as_path(),
        &["am", "--no-enforce-worktree", "--abort"],
    );
    assert_eq!(
        hatched.code,
        Some(0),
        "the opt-out aborts the rebase: {}",
        stderr_of(&hatched)
    );
    assert!(
        !git_path_is_there(&fixture, linked.as_path(), "rebase-apply/rebasing"),
        "the rebase is gone"
    );
    remove(&fixture);
}

/// The tree a pick sequence restores is the one its own sequencer recorded,
///  not whatever `ORIG_HEAD` last held:
///  an ignored file the restored tree tracks is refused and its content kept.
#[test]
fn a_pick_abort_checks_the_ignored_files_of_the_tree_the_sequence_restores() {
    let fixture: Fixture = fixture("abort-pick-sequence-ignored");
    let repo: PathBuf = repository(&fixture, std::ffi::OsStr::new("repo"));
    std::fs::write(repo.join("a.txt"), b"base\n").expect("tracked file");
    git(&fixture, repo.as_path(), &["add", "--", "a.txt"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=c0"],
    );
    let linked: PathBuf = fixture.root.join("work");
    git(
        &fixture,
        repo.as_path(),
        &[
            "worktree", "add", "--quiet", "-b", "work", "../work", "main",
        ],
    );
    // The worktree's own commits track `local.env`, while `ORIG_HEAD` still names the worktree's creation commit.
    std::fs::write(linked.join("local.env"), b"tracked\n").expect("the tracked local.env");
    git(&fixture, linked.as_path(), &["add", "--", "local.env"]);
    git(
        &fixture,
        linked.as_path(),
        &["commit", "--quiet", "--message=w1-adds-local.env"],
    );
    std::fs::write(linked.join("a.txt"), b"work\n").expect("the worktree's edit");
    git(
        &fixture,
        linked.as_path(),
        &["commit", "--quiet", "--all", "--message=w2"],
    );
    let tracks_local_env: String = plain(
        &fixture,
        linked.as_path(),
        &["ls-tree", "HEAD", "local.env"],
    );
    assert!(
        tracks_local_env.contains("local.env"),
        "the worktree's HEAD tracks local.env: {tracks_local_env}"
    );
    // A branch from the commit that added `local.env`: one pick deletes it, the next conflicts on `a.txt`.
    git(
        &fixture,
        linked.as_path(),
        &["checkout", "--quiet", "-b", "removal", "work~1"],
    );
    git(&fixture, linked.as_path(), &["rm", "--quiet", "local.env"]);
    git(
        &fixture,
        linked.as_path(),
        &["commit", "--quiet", "--message=r1-deletes-local.env"],
    );
    std::fs::write(linked.join("a.txt"), b"removal\n").expect("the removal's edit");
    git(
        &fixture,
        linked.as_path(),
        &["commit", "--quiet", "--all", "--message=r2"],
    );
    git(&fixture, linked.as_path(), &["checkout", "--quiet", "work"]);
    std::fs::write(repo.join(".git/info/exclude"), b"local.env\n").expect("the exclude pattern");
    attempt(
        &fixture,
        linked.as_path(),
        &["cherry-pick", "removal~1", "removal"],
    );
    let during: String = plain(&fixture, linked.as_path(), &["status", "--porcelain=v1"]);
    assert!(
        during.contains("UU a.txt"),
        "the second pick stopped: {during}"
    );
    let orig_head: String = plain(
        &fixture,
        linked.as_path(),
        &["ls-tree", "ORIG_HEAD", "local.env"],
    );
    assert!(
        !orig_head.contains("local.env"),
        "ORIG_HEAD does not track local.env, so reading it is what loses the file: {orig_head}"
    );
    // The person's own content, in a file the exclude pattern makes ignored.
    std::fs::write(linked.join("local.env"), b"my secret\n").expect("the person's file");
    let observed: Observed = run_wrapped(&fixture, linked.as_path(), &["cherry-pick", "--abort"]);
    let said: String = stderr_of(&observed);
    assert!(
        rejected(&observed),
        "the ignored file at a path the sequence's tree tracks keeps the refusal: {said}"
    );
    assert!(
        said.contains("local.env"),
        "the refusal names the file: {said}"
    );
    assert_eq!(
        std::fs::read(linked.join("local.env")).expect("the person's file"),
        b"my secret\n",
        "nothing was written over the ignored file: {said}"
    );
    assert!(
        saved_copy_names(common_dir(&fixture, linked.as_path()).as_path()).is_empty(),
        "nothing was copied because nothing ran"
    );
    remove(&fixture);
}

/// The tree a rebase restores is the one its own backend recorded,
///  not whatever `ORIG_HEAD` last held:
///  a wrapped `git merge --abort` rewrites `ORIG_HEAD` between the rebase steps,
///  and the ignored file the rebase's own record tracks keeps the refusal.
#[test]
fn a_rebase_abort_checks_the_ignored_files_of_the_original_head_it_restores() {
    let fixture: Fixture = fixture("abort-rebase-orig-head-ignored");
    let linked: PathBuf = linked_worktree_whose_rebase_recreates_a_merge(&fixture, true);
    std::fs::write(
        common_dir(&fixture, linked.as_path()).join("info/exclude"),
        b"local.env\n",
    )
    .expect("the exclude pattern");
    attempt(
        &fixture,
        linked.as_path(),
        &["rebase", "--rebase-merges", "main"],
    );
    assert!(
        git_path_is_there(&fixture, linked.as_path(), "rebase-merge"),
        "the rebase waits"
    );
    assert!(
        git_path_is_there(&fixture, linked.as_path(), "MERGE_HEAD"),
        "at its merge step"
    );
    let merge_abort: Observed = run_wrapped(&fixture, linked.as_path(), &["merge", "--abort"]);
    let merge_said: String = stderr_of(&merge_abort);
    assert_eq!(merge_abort.code, Some(0), "{merge_said}");
    let rewritten: String = plain(
        &fixture,
        linked.as_path(),
        &["ls-tree", "ORIG_HEAD", "local.env"],
    );
    assert!(
        !rewritten.contains("local.env"),
        "the merge abort rewrote ORIG_HEAD to a tree that does not track local.env: {rewritten}"
    );
    std::fs::write(linked.join("local.env"), b"my secret\n").expect("the person's file");
    let observed: Observed = run_wrapped(&fixture, linked.as_path(), &["rebase", "--abort"]);
    let said: String = stderr_of(&observed);
    assert!(
        rejected(&observed),
        "the ignored file at a path the rebase's record tracks keeps the refusal: {said}"
    );
    assert!(
        said.contains("local.env"),
        "the refusal names the file: {said}"
    );
    assert_eq!(
        std::fs::read(linked.join("local.env")).expect("the person's file"),
        b"my secret\n",
        "nothing was written over the ignored file: {said}"
    );
    remove(&fixture);
}

/// A skip drops the hand resolution of the conflict it stops at,
///  so it is refused,
/// and the opt-out runs the skip as real Git runs it.
#[test]
fn a_rebase_skip_refuses_the_hand_resolution() {
    let fixture: Fixture = fixture("skip-rebase");
    let linked: PathBuf = linked_worktree_with_a_diverged_side(&fixture);
    attempt(&fixture, linked.as_path(), &["rebase", "side"]);
    let during: String = plain(&fixture, linked.as_path(), &["status", "--porcelain=v1"]);
    assert!(during.contains("UU a.txt"), "the rebase stopped: {during}");
    std::fs::write(linked.join("a.txt"), b"resolved by hand\n").expect("the resolution");
    let observed: Observed = run_wrapped(&fixture, linked.as_path(), &["rebase", "--skip"]);
    let said: String = stderr_of(&observed);
    assert!(
        rejected(&observed),
        "the skip would discard the resolution: {said}"
    );
    assert!(said.contains("git rebase --skip is refused"), "{said}");
    assert!(
        said.contains("a.txt (a resolution or edit you made since Git stopped at the conflict)"),
        "{said}"
    );
    assert!(said.contains("git rebase --quit"), "{said}");
    assert!(
        said.contains("git rebase --no-enforce-worktree --skip"),
        "{said}"
    );
    assert!(
        git_path_is_there(&fixture, linked.as_path(), "rebase-merge"),
        "the rebase still waits: {said}"
    );
    assert_eq!(
        std::fs::read(linked.join("a.txt")).expect("the file"),
        b"resolved by hand\n",
        "nothing was changed: {said}"
    );
    let hatched: Observed = run_wrapped(
        &fixture,
        linked.as_path(),
        &["rebase", "--no-enforce-worktree", "--skip"],
    );
    let hatched_said: String = stderr_of(&hatched);
    assert_ne!(
        hatched.code,
        Some(1),
        "the opt-out does not refuse: {hatched_said}"
    );
    assert!(!hatched_said.contains("is refused:"), "{hatched_said}");
    remove(&fixture);
}

/// A skip that discards nothing a person made runs,
/// in the main worktree as in a linked one:
///  the operation's own state is all there is.
#[test]
fn a_skip_that_discards_nothing_runs_in_the_main_worktree() {
    let fixture: Fixture = fixture("skip-main-worktree");
    let repo: PathBuf = repository(&fixture, std::ffi::OsStr::new("repo"));
    std::fs::write(repo.join("a.txt"), b"base\n").expect("tracked file");
    git(&fixture, repo.as_path(), &["add", "--", "a.txt"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    git(
        &fixture,
        repo.as_path(),
        &["checkout", "--quiet", "-b", "side"],
    );
    std::fs::write(repo.join("a.txt"), b"side\n").expect("side edit");
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=side"],
    );
    git(&fixture, repo.as_path(), &["checkout", "--quiet", "main"]);
    std::fs::write(repo.join("a.txt"), b"main\n").expect("main edit");
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=main"],
    );
    attempt(&fixture, repo.as_path(), &["rebase", "side"]);
    let during: String = plain(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    assert!(during.contains("UU a.txt"), "the rebase stopped: {during}");
    let observed: Observed = run_wrapped(&fixture, repo.as_path(), &["rebase", "--skip"]);
    let said: String = stderr_of(&observed);
    assert_eq!(
        observed.code,
        Some(0),
        "the skip discards nothing the person made: {said}"
    );
    assert!(!rejected(&observed), "{said}");
    assert!(
        saved_copy_names(common_dir(&fixture, repo.as_path()).as_path()).is_empty(),
        "nothing was copied"
    );
    remove(&fixture);
}

/// What:
///  A stand-in for real Git that pauses on the first start made after a marker file appears,
///  so a control can write to a file inside the window between the wrapper's measurement and Git.
/// Why:
///   The window is what the second measurement exists for,
///  and nothing else makes it deterministically reachable:
///  the marker is the audit line the policy pass writes once it has decided the command may run,
///  so the paused start is the first one of the second measurement itself.
///  Every other invocation is real Git,
/// unchanged.
fn pausing_real_git(
    fixture: &Fixture,
    marker: &Path,
    paused: &Path,
    release: &Path,
) -> PathBuf {
    let directory: PathBuf = fixture.root.join("shim");
    std::fs::create_dir(directory.as_path()).expect("shim directory");
    let shim: PathBuf = directory.join("git");
    executable(
        shim.as_path(),
        format!(
            "#!/bin/sh\n\
             if [ ! -f '{done}' ] && [ -f '{marker}' ]; then\n\
             \t: > '{done}'\n\
             \t: > '{paused}'\n\
             \twaited=0\n\
             \twhile [ ! -f '{release}' ] && [ \"$waited\" -lt 400 ]; do\n\
             \t\tsleep 0.01\n\
             \t\twaited=$((waited + 1))\n\
             \tdone\n\
             fi\n\
             exec /usr/bin/git \"$@\"\n",
            done = fixture.root.join("shim-paused.once").display(),
            marker = marker.display(),
            paused = paused.display(),
            release = release.display()
        )
        .as_bytes(),
    );
    return shim;
}

/// The bound the control that pauses a forwarded command gives it:
///  the command waits for the control's own release,
/// so the shared five-second bound is not a limit on it.
const PAUSED_COMMAND_SECONDS: &str = "60";

/// The wrapper of `fixture`,
/// with the pausing stand-in for real Git and no `/usr/bin` before it.
fn wrapper_paused_at_real_git(
    fixture: &Fixture,
    shim: &Path,
) -> Command {
    let mut path: std::ffi::OsString = fixture.root.join("bin").into_os_string();
    path.push(":");
    path.push(shim.parent().expect("the shim's directory").as_os_str());
    path.push(":/bin");
    return bounded_for(
        fixture,
        fixture.root.join("bin/git").as_path(),
        path.as_os_str(),
        PAUSED_COMMAND_SECONDS,
    );
}

/// What:
///  Wait for a paused wrapper this file started to end within `bound`,
///  and answer what it left:
///  its status and the bytes its two pipes held.
/// Why:
///  `Child::wait_with_output` waits with no end,
///  and the two controls of the pause release a command that a stand-in Git and the wrapper both hold,
///  so a release that never reaches it would hold the whole suite;
///  the bound ends the child and fails the control with what it said.
///  The child is looked at under the bound,
///  and its pipes are read once it has ended,
///  which is when nothing of its own can still arrive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function finishedWithin(child: Child, bound: number): Output;   // throws when the child outlives the bound
/// ```
fn finished_within(
    mut child: Child,
    bound: Duration,
) -> Output {
    // What: the instant this wait began, so the bound counts from the wait.
    // Why:  what this bound measures is the wait's own patience and not the command's start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const began = Date.now();
    // ```
    let began: Instant = Instant::now();
    loop {
        if let Some(status) = child.try_wait().expect("the wrapper's state") {
            // What: the two pipes' bytes, read without blocking because the child has ended.
            // Why:  the control asserts on what the wrapper said, and the pipes are where it said it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { status, stdout: whatThePipeHolds(child.stdout), stderr: whatThePipeHolds(child.stderr) };
            // ```
            return Output {
                status,
                stdout: monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::what_the_pipe_holds(child.stdout.take()),
                stderr: monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::what_the_pipe_holds(child.stderr.take()),
            };
        }
        // What: the bound is spent, so the child is ended and the control fails with what it said.
        // Why:  a wrapper that never answers must fail this control by name instead of holding the run.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (Date.now() - began >= bound) { child.kill(); throw new Error('the wrapper did not end'); }
        // ```
        if began.elapsed() >= bound {
            let _killed: std::io::Result<()> = child.kill();
            let said: Vec<u8> = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::what_the_pipe_holds(child.stderr.take());
            panic!(
                "the wrapper did not end within {bound:?} and was killed; it said: {}",
                String::from_utf8_lossy(said.as_slice())
            );
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// Starts the paused wrapper for `arguments` in `linked`
///  and hands back the child once its stand-in for real Git has paused.
///  `&Path` borrows the marker,
/// the pause file and the release file.
/// Why:
///   Every control of the window needs the same steps,
///  and a control that waited differently could reach the pause after it had released it.
fn start_at_the_pause(
    fixture: &Fixture,
    linked: &Path,
    marker: &Path,
    paused: &Path,
    release: &Path,
    arguments: &[&str],
) -> std::process::Child {
    let shim: PathBuf = pausing_real_git(fixture, marker, paused, release);
    let mut command: Command = wrapper_paused_at_real_git(fixture, shim.as_path());
    command
        .current_dir(linked)
        .args(arguments)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    let mut child: std::process::Child = spawn_owned(&mut command).expect("the wrapper starts");
    // A bounded wait for the second measurement's own Git start, so nothing here waits forever.
    let mut waited: std::time::Duration = std::time::Duration::ZERO;
    while !paused.exists() && waited < std::time::Duration::from_secs(45) {
        if child.try_wait().expect("the wrapper's state").is_some() {
            let told: Output = finished_within(child, a_bound_from(PAUSED_COMMAND_SECONDS));
            panic!(
                "the wrapper ended before the pause (exit {:?}); said: {}",
                told.status.code(),
                String::from_utf8_lossy(told.stderr.as_slice())
            );
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
        waited += std::time::Duration::from_millis(10);
    }
    if !paused.exists() {
        let _killed = child.kill();
        let told: Output = finished_within(child, a_bound_from(PAUSED_COMMAND_SECONDS));
        panic!(
            "the wrapper reached no second measurement (exit {:?}); said: {}",
            told.status.code(),
            String::from_utf8_lossy(told.stderr.as_slice())
        );
    }
    return child;
}

/// An edit written between the wrapper's measurement and Git's start is seen by the second measurement,
///  and the command is refused with that work named.
#[test]
fn an_edit_written_between_the_measurement_and_git_s_start_is_refused() {
    let fixture: Fixture = fixture("abort-edit-after-measurement");
    let linked: PathBuf = linked_worktree_at_a_conflicted_merge(&fixture);
    let common: PathBuf = common_dir(&fixture, linked.as_path());
    let marker: PathBuf = common.join("monochromatic-git-policy-cli-audit.jsonl");
    let paused: PathBuf = fixture.root.join("shim-paused");
    let release: PathBuf = fixture.root.join("shim-release");
    let child: std::process::Child = start_at_the_pause(
        &fixture,
        linked.as_path(),
        marker.as_path(),
        paused.as_path(),
        release.as_path(),
        &["merge", "--abort"],
    );
    // The edit the first measurement could not see, written while the second one waits.
    std::fs::write(
        linked.join("a.txt"),
        b"resolution written after the measurement\n",
    )
    .expect("the later resolution");
    std::fs::write(release.as_path(), b"go").expect("the release");
    let output: Output = finished_within(child, a_bound_from(PAUSED_COMMAND_SECONDS));
    let said: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert_eq!(
        output.status.code(),
        Some(1),
        "the second measurement refuses the command: {said}"
    );
    assert!(said.contains("git merge --abort is refused"), "{said}");
    assert!(
        said.contains("a.txt (a resolution or edit you made since Git stopped at the conflict)"),
        "{said}"
    );
    assert!(
        said.contains("This work appeared between the wrapper's measurement and Git's start."),
        "{said}"
    );
    assert!(
        git_path_is_there(&fixture, linked.as_path(), "MERGE_HEAD"),
        "nothing was changed: {said}"
    );
    assert_eq!(
        std::fs::read(linked.join("a.txt")).expect("the file"),
        b"resolution written after the measurement\n",
        "the edit is still there: {said}"
    );
    assert!(
        saved_copy_names(common.as_path()).is_empty(),
        "nothing was copied"
    );
    let audit: Vec<String> = audit_lines(common.as_path());
    assert!(
        audit.iter().any(|line| {
            return line.contains("\"outcome\":\"rejected\"");
        }),
        "{audit:?}"
    );
    remove(&fixture);
}

/// The same pause with nothing written during it lets the command run:
///  the control above can only prove what it claims if this one runs.
#[test]
fn the_same_pause_with_no_edit_lets_the_abort_run() {
    let fixture: Fixture = fixture("abort-edit-after-measurement-control");
    let linked: PathBuf = linked_worktree_at_a_conflicted_merge(&fixture);
    let common: PathBuf = common_dir(&fixture, linked.as_path());
    let marker: PathBuf = common.join("monochromatic-git-policy-cli-audit.jsonl");
    let paused: PathBuf = fixture.root.join("shim-paused");
    let release: PathBuf = fixture.root.join("shim-release");
    let child: std::process::Child = start_at_the_pause(
        &fixture,
        linked.as_path(),
        marker.as_path(),
        paused.as_path(),
        release.as_path(),
        &["merge", "--abort"],
    );
    std::fs::write(release.as_path(), b"go").expect("the release");
    let output: Output = finished_within(child, a_bound_from(PAUSED_COMMAND_SECONDS));
    let said: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert_eq!(output.status.code(), Some(0), "the abort ran: {said}");
    assert!(
        !git_path_is_there(&fixture, linked.as_path(), "MERGE_HEAD"),
        "the merge is gone: {said}"
    );
    remove(&fixture);
}

/// An edit written between the conflict-side reading and Git's start is seen by the second measurement,
///  and the command is refused with that work named.
#[test]
fn an_edit_written_between_the_conflict_side_reading_and_git_s_start_is_refused() {
    let fixture: Fixture = fixture("conflict-side-edit-after-measurement");
    let linked: PathBuf = linked_worktree_at_a_conflicted_merge(&fixture);
    let common: PathBuf = common_dir(&fixture, linked.as_path());
    let marker: PathBuf = common.join("monochromatic-git-policy-cli-audit.jsonl");
    let paused: PathBuf = fixture.root.join("shim-paused");
    let release: PathBuf = fixture.root.join("shim-release");
    let child: std::process::Child = start_at_the_pause(
        &fixture,
        linked.as_path(),
        marker.as_path(),
        paused.as_path(),
        release.as_path(),
        &["checkout", "--theirs", "--", "a.txt"],
    );
    std::fs::write(
        linked.join("a.txt"),
        b"resolution written after the measurement\n",
    )
    .expect("the later resolution");
    std::fs::write(release.as_path(), b"go").expect("the release");
    let output: Output = finished_within(child, a_bound_from(PAUSED_COMMAND_SECONDS));
    let said: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert_eq!(
        output.status.code(),
        Some(1),
        "the second measurement refuses the command: {said}"
    );
    assert!(said.contains("`a.txt`"), "{said}");
    assert!(
        said.contains("This work appeared between the wrapper's measurement and Git's start."),
        "{said}"
    );
    assert!(
        git_path_is_there(&fixture, linked.as_path(), "MERGE_HEAD"),
        "nothing was changed: {said}"
    );
    assert_eq!(
        std::fs::read(linked.join("a.txt")).expect("the file"),
        b"resolution written after the measurement\n",
        "the edit is still there: {said}"
    );
    remove(&fixture);
}

/// The same pause with nothing written during it lets the conflict side run.
#[test]
fn the_same_pause_with_no_edit_lets_the_conflict_side_run() {
    let fixture: Fixture = fixture("conflict-side-edit-after-measurement-control");
    let linked: PathBuf = linked_worktree_at_a_conflicted_merge(&fixture);
    let common: PathBuf = common_dir(&fixture, linked.as_path());
    let marker: PathBuf = common.join("monochromatic-git-policy-cli-audit.jsonl");
    let paused: PathBuf = fixture.root.join("shim-paused");
    let release: PathBuf = fixture.root.join("shim-release");
    let before: Vec<u8> = std::fs::read(linked.join("a.txt")).expect("the file");
    let child: std::process::Child = start_at_the_pause(
        &fixture,
        linked.as_path(),
        marker.as_path(),
        paused.as_path(),
        release.as_path(),
        &["checkout", "--theirs", "--", "a.txt"],
    );
    std::fs::write(release.as_path(), b"go").expect("the release");
    let output: Output = finished_within(child, a_bound_from(PAUSED_COMMAND_SECONDS));
    let said: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert_eq!(output.status.code(), Some(0), "the side ran: {said}");
    assert_ne!(
        std::fs::read(linked.join("a.txt")).expect("the file"),
        before,
        "the untouched conflict was replaced: {said}"
    );
    remove(&fixture);
}

/// What:
///  A repository whose linked worktree stops an interactive rebase at an `edit` step,
///  with a commit the next steps would apply still ahead of it.
///  `local_env` adds an earlier commit that tracks `local.env`,
///  which the stop's own `reset` can move out of the way.
/// Why:
///   An edit stop is where a person splits or amends a commit,
///  and a second operation started there writes beside the rebase's own state:
///  the combination the wrapper's per-command reading has to get right.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const work = stopAtAnEditStep(fixture, false);
/// ```
fn worktree_stopped_at_an_edit_step(
    fixture: &Fixture,
    local_env: bool,
) -> PathBuf {
    let editor: PathBuf = fixture.root.join("todo-editor.sh");
    executable(
        editor.as_path(),
        b"#!/bin/sh\nsed -i -e 's/^pick /edit /' -- \"$1\"\n",
    );
    let repo: PathBuf = repository(fixture, std::ffi::OsStr::new("repo"));
    std::fs::write(repo.join("a.txt"), b"base\n").expect("tracked file");
    std::fs::write(repo.join("other.txt"), b"other\n").expect("tracked file");
    git(
        fixture,
        repo.as_path(),
        &["add", "--", "a.txt", "other.txt"],
    );
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    let linked: PathBuf = fixture.root.join("work");
    git(
        fixture,
        repo.as_path(),
        &[
            "worktree", "add", "--quiet", "-b", "work", "../work", "main",
        ],
    );
    let mut first: Command = direct(fixture);
    first.current_dir(linked.as_path()).args([
        "commit",
        "--quiet",
        "--allow-empty",
        "--message=T0",
    ]);
    let _made: Output = output_of_within_bound(&mut first, A_QUERY_CEILING)
        .expect("native Git answers within the crate's ceiling for one command");
    // A commit the stop never applies: its tree is the one `rebase-merge/orig-head` records.
    if local_env {
        std::fs::write(linked.join("local.env"), b"tracked\n").expect("the tracked local.env");
        git(fixture, linked.as_path(), &["add", "--", "local.env"]);
        git(
            fixture,
            linked.as_path(),
            &["commit", "--quiet", "--message=adds-local.env"],
        );
    }
    git(fixture, linked.as_path(), &["branch", "side", "main"]);
    let mut side: Command = direct(fixture);
    side.current_dir(repo.as_path())
        .args(["switch", "--quiet", "side"]);
    let _switched: Output = output_of_within_bound(&mut side, A_QUERY_CEILING)
        .expect("native Git answers within the crate's ceiling for one command");
    std::fs::write(repo.join("a.txt"), b"side change\n").expect("side edit");
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=side changes a"],
    );
    let mut back: Command = direct(fixture);
    back.current_dir(repo.as_path())
        .args(["switch", "--quiet", "main"]);
    let _back: Output = output_of_within_bound(&mut back, A_QUERY_CEILING)
        .expect("native Git answers within the crate's ceiling for one command");
    let mut stopped: Command = direct(fixture);
    stopped
        .current_dir(linked.as_path())
        .args(["rebase", "--interactive", "main"])
        .env("GIT_SEQUENCE_EDITOR", editor.as_os_str())
        .env("GIT_EDITOR", "true");
    let _ran: Output = output_of_within_bound(&mut stopped, A_QUERY_CEILING)
        .expect("native Git answers within the crate's ceiling for one command");
    return linked;
}

/// A merge that stops inside an edit step of an interactive rebase leaves two operations' state at once,
///  and `git rebase --abort` is a word Git acts on:
/// the hand resolution and the unstaged edit are both refused.
#[test]
fn a_rebase_abort_inside_an_edit_step_refuses_the_hand_resolution_and_the_unstaged_edit() {
    let fixture: Fixture = fixture("abort-rebase-edit-step-merge");
    let linked: PathBuf = worktree_stopped_at_an_edit_step(&fixture, false);
    assert!(
        git_path_is_there(&fixture, linked.as_path(), "rebase-merge"),
        "the edit step waits"
    );
    // A commit made at the stop, which the merge then conflicts with.
    std::fs::write(linked.join("a.txt"), b"edited where the stop landed\n")
        .expect("the stop's own change");
    git(
        &fixture,
        linked.as_path(),
        &["commit", "--quiet", "--all", "--message=the stop changes a"],
    );
    attempt(&fixture, linked.as_path(), &["merge", "side"]);
    assert!(
        git_path_is_there(&fixture, linked.as_path(), "MERGE_HEAD"),
        "the merge waits beside the rebase"
    );
    assert!(
        git_path_is_there(&fixture, linked.as_path(), "rebase-merge"),
        "and the rebase still waits"
    );
    std::fs::write(linked.join("a.txt"), b"hand resolution of the merge\n")
        .expect("the resolution");
    std::fs::write(linked.join("other.txt"), b"an edit outside the merge\n")
        .expect("the unstaged edit");
    let observed: Observed = run_wrapped(&fixture, linked.as_path(), &["rebase", "--abort"]);
    let said: String = stderr_of(&observed);
    assert!(rejected(&observed), "the abort would discard both: {said}");
    assert!(
        said.contains("a.txt"),
        "the hand resolution is named: {said}"
    );
    assert!(
        said.contains("other.txt"),
        "the unstaged edit is named: {said}"
    );
    assert!(
        git_path_is_there(&fixture, linked.as_path(), "rebase-merge"),
        "the rebase still waits: {said}"
    );
    assert_eq!(
        std::fs::read(linked.join("other.txt")).expect("the file"),
        b"an edit outside the merge\n",
        "nothing was changed: {said}"
    );
    remove(&fixture);
}

/// `git cherry-pick --abort` is live while a cherry-pick waits inside a rebase's edit step,
///  and the work it would discard is refused.
#[test]
fn a_cherry_pick_abort_inside_an_edit_step_refuses_the_hand_resolution() {
    let fixture: Fixture = fixture("abort-pick-inside-edit-step");
    let linked: PathBuf = worktree_stopped_at_an_edit_step(&fixture, false);
    assert!(
        git_path_is_there(&fixture, linked.as_path(), "rebase-merge"),
        "the edit step waits"
    );
    std::fs::write(linked.join("a.txt"), b"edited where the stop landed\n")
        .expect("the stop's own change");
    git(
        &fixture,
        linked.as_path(),
        &["commit", "--quiet", "--all", "--message=the stop changes a"],
    );
    attempt(&fixture, linked.as_path(), &["cherry-pick", "side"]);
    assert!(
        git_path_is_there(&fixture, linked.as_path(), "CHERRY_PICK_HEAD"),
        "the pick waits beside the rebase"
    );
    assert!(
        git_path_is_there(&fixture, linked.as_path(), "rebase-merge"),
        "and the rebase still waits"
    );
    std::fs::write(linked.join("a.txt"), b"hand resolution of the pick\n").expect("the resolution");
    let observed: Observed = run_wrapped(&fixture, linked.as_path(), &["cherry-pick", "--abort"]);
    let said: String = stderr_of(&observed);
    assert!(
        rejected(&observed),
        "the pick abort would discard the resolution: {said}"
    );
    assert!(said.contains("a.txt"), "the refusal names the file: {said}");
    assert!(
        git_path_is_there(&fixture, linked.as_path(), "CHERRY_PICK_HEAD"),
        "the pick still waits: {said}"
    );
    remove(&fixture);
}

/// The ordinary split-commit step at an edit stop (`git reset HEAD^`) moves `ORIG_HEAD`,
///  and the rebase's own record is what its abort restores:
///  an ignored file the original tip tracks keeps the refusal and its content.
#[test]
fn a_rebase_abort_after_a_reset_at_an_edit_step_reads_the_rebases_own_record() {
    let fixture: Fixture = fixture("abort-rebase-orig-head-moved");
    let linked: PathBuf = worktree_stopped_at_an_edit_step(&fixture, true);
    assert!(
        git_path_is_there(&fixture, linked.as_path(), "rebase-merge"),
        "the edit step waits"
    );
    let record: String = std::fs::read_to_string(Path::new(
        plain(
            &fixture,
            linked.as_path(),
            &[
                "rev-parse",
                "--path-format=absolute",
                "--git-path",
                "rebase-merge/orig-head",
            ],
        )
        .trim(),
    ))
    .expect("the rebase's own record");
    let recorded: &str = record.trim();
    let tracks: String = plain(
        &fixture,
        linked.as_path(),
        &["ls-tree", recorded, "local.env"],
    );
    assert!(
        tracks.contains("local.env"),
        "the rebase's record tracks local.env: {tracks}"
    );
    // The split-commit step a person takes at an edit stop.
    attempt(&fixture, linked.as_path(), &["reset", "--quiet", "HEAD^"]);
    let moved: String = plain(
        &fixture,
        linked.as_path(),
        &["ls-tree", "ORIG_HEAD", "local.env"],
    );
    assert!(
        !moved.contains("local.env"),
        "the reset moved ORIG_HEAD to a tree that does not track it: {moved}"
    );
    std::fs::write(
        common_dir(&fixture, linked.as_path()).join("info/exclude"),
        b"local.env\n",
    )
    .expect("the exclude pattern");
    std::fs::write(linked.join("local.env"), b"my secret\n").expect("the person's ignored file");
    let observed: Observed = run_wrapped(&fixture, linked.as_path(), &["rebase", "--abort"]);
    let said: String = stderr_of(&observed);
    assert!(
        rejected(&observed),
        "the ignored file the record tracks keeps the refusal: {said}"
    );
    assert!(
        said.contains("local.env"),
        "the refusal names the file: {said}"
    );
    assert_eq!(
        std::fs::read(linked.join("local.env")).expect("the person's ignored file"),
        b"my secret\n",
        "nothing was written over the ignored file: {said}"
    );
    remove(&fixture);
}

/// An untracked file at a path the restored tree tracks is where Git itself refuses the abort,
///  so the wrapper's words say that Git refuses and name the file,
///  and the opt-out gets Git's own refusal in Git's own words.
#[test]
fn an_untracked_file_in_the_way_is_named_as_gits_own_refusal() {
    let fixture: Fixture = fixture("abort-untracked-in-the-way");
    let linked: PathBuf = linked_worktree_at_a_conflicted_merge(&fixture);
    // The path stays on disk and leaves the index, so the worktree holds it as an untracked file
    //  while the tree the abort restores still tracks it.
    git(
        &fixture,
        linked.as_path(),
        &["rm", "--cached", "--quiet", "--", "victim.txt"],
    );
    std::fs::write(linked.join("victim.txt"), b"the person's own file\n")
        .expect("the untracked file");
    let observed: Observed = run_wrapped(&fixture, linked.as_path(), &["merge", "--abort"]);
    let said: String = stderr_of(&observed);
    assert!(rejected(&observed), "Git would refuse this abort: {said}");
    assert!(
        said.contains("Git itself refuses it here"),
        "the words say it is Git that refuses: {said}"
    );
    assert!(
        said.contains("victim.txt"),
        "the refusal names the file: {said}"
    );
    assert!(
        git_path_is_there(&fixture, linked.as_path(), "MERGE_HEAD"),
        "the merge still waits: {said}"
    );
    assert_eq!(
        std::fs::read(linked.join("victim.txt")).expect("the person's file"),
        b"the person's own file\n",
        "nothing was written over it: {said}"
    );
    // With the guard's opt-out the command reaches Git, which refuses it in its own words.
    let hatched: Observed = run_wrapped(
        &fixture,
        linked.as_path(),
        &["merge", "--no-enforce-worktree", "--abort"],
    );
    let hatched_said: String = stderr_of(&hatched);
    assert_ne!(
        hatched.code,
        Some(0),
        "Git refuses the abort itself: {hatched_said}"
    );
    assert!(
        hatched_said.to_lowercase().contains("would be overwritten"),
        "Git's own words name the file it will not overwrite: {hatched_said}"
    );
    assert!(hatched_said.contains("victim.txt"), "{hatched_said}");
    remove(&fixture);
}

/// A skip's reset refuses an untracked file at a path the tree it writes tracks,
///  as the abort's does (measured with Git 2.56.0 for every skip form),
///  so the words say that Git refuses and the file is kept.
#[test]
fn a_skip_is_refused_for_an_untracked_file_gits_own_reset_will_not_write_over() {
    let fixture: Fixture = fixture("skip-untracked-in-the-way");
    let linked: PathBuf = linked_worktree_with_a_diverged_side(&fixture);
    attempt(&fixture, linked.as_path(), &["rebase", "side"]);
    let during: String = plain(&fixture, linked.as_path(), &["status", "--porcelain=v1"]);
    assert!(during.contains("UU a.txt"), "the rebase stopped: {during}");
    git(
        &fixture,
        linked.as_path(),
        &["rm", "--cached", "--quiet", "--", "victim.txt"],
    );
    std::fs::write(linked.join("victim.txt"), b"the person's own file\n")
        .expect("the untracked file");
    let observed: Observed = run_wrapped(&fixture, linked.as_path(), &["rebase", "--skip"]);
    let said: String = stderr_of(&observed);
    assert!(rejected(&observed), "Git refuses this skip itself: {said}");
    assert!(
        said.contains("git rebase --skip is refused because Git itself refuses it here"),
        "{said}"
    );
    assert!(
        said.contains("victim.txt"),
        "the refusal names the file: {said}"
    );
    assert_eq!(
        std::fs::read(linked.join("victim.txt")).expect("the person's file"),
        b"the person's own file\n",
        "nothing was written over it: {said}"
    );
    assert!(
        git_path_is_there(&fixture, linked.as_path(), "rebase-merge"),
        "the rebase still waits: {said}"
    );
    // The same command with the guard's opt-out reaches Git, which refuses it in its own words.
    let hatched: Observed = run_wrapped(
        &fixture,
        linked.as_path(),
        &["rebase", "--no-enforce-worktree", "--skip"],
    );
    let hatched_said: String = stderr_of(&hatched);
    assert_ne!(
        hatched.code,
        Some(0),
        "Git refuses the skip itself: {hatched_said}"
    );
    assert!(
        hatched_said.to_lowercase().contains("would be overwritten"),
        "Git's own words name the file it will not overwrite: {hatched_said}"
    );
    assert!(hatched_said.contains("victim.txt"), "{hatched_said}");
    assert_eq!(
        std::fs::read(linked.join("victim.txt")).expect("the person's file"),
        b"the person's own file\n",
        "Git's own refusal lost nothing either: {hatched_said}"
    );
    remove(&fixture);
}

/// The `--quit` a rebase's refusal names ends that rebase and keeps the hand resolution.
/// Why:
///  A refusal's advice is a promise,
/// and this is the one the refusal gives first.
#[test]
fn the_advice_to_quit_ends_a_rebase_and_keeps_the_work() {
    let fixture: Fixture = fixture("abort-rebase-quit");
    let linked: PathBuf = linked_worktree_with_a_diverged_side(&fixture);
    attempt(&fixture, linked.as_path(), &["rebase", "side"]);
    let during: String = plain(&fixture, linked.as_path(), &["status", "--porcelain=v1"]);
    assert!(during.contains("UU a.txt"), "the rebase stopped: {during}");
    std::fs::write(linked.join("a.txt"), b"resolved by hand\n").expect("the resolution");
    let refused: Observed = run_wrapped(&fixture, linked.as_path(), &["rebase", "--abort"]);
    let said: String = stderr_of(&refused);
    assert!(rejected(&refused), "{said}");
    assert!(
        said.contains("git rebase --quit"),
        "the refusal names the quit form: {said}"
    );
    let quit: Observed = run_wrapped(&fixture, linked.as_path(), &["rebase", "--quit"]);
    let quit_said: String = stderr_of(&quit);
    assert_eq!(
        quit.code,
        Some(0),
        "the quit form the refusal named is allowed: {quit_said}"
    );
    assert!(
        !git_path_is_there(&fixture, linked.as_path(), "rebase-merge"),
        "the rebase is over: {quit_said}"
    );
    assert_eq!(
        std::fs::read(linked.join("a.txt")).expect("the file"),
        b"resolved by hand\n",
        "the quit keeps the resolution: {quit_said}"
    );
    remove(&fixture);
}

/// The `--quit` an `am` abort's refusal names ends that `am` and keeps the hand resolution.
#[test]
fn the_advice_to_quit_ends_an_am_and_keeps_the_work() {
    let fixture: Fixture = fixture("abort-am-quit");
    let linked: PathBuf = linked_worktree_with_a_diverged_side(&fixture);
    let patches: PathBuf = fixture.root.join("patches");
    std::fs::create_dir_all(patches.as_path()).expect("patch directory");
    git(
        &fixture,
        linked.as_path(),
        &[
            "format-patch",
            "--full-index",
            "--output-directory",
            patches.to_str().expect("UTF-8 path"),
            "side",
            "--max-count=1",
        ],
    );
    let patch: PathBuf = std::fs::read_dir(patches.as_path())
        .expect("patch directory")
        .flatten()
        .map(|entry| {
            return entry.path();
        })
        .next()
        .expect("one patch");
    attempt(
        &fixture,
        linked.as_path(),
        &["am", "--3way", patch.to_str().expect("UTF-8 path")],
    );
    assert!(
        git_path_is_there(&fixture, linked.as_path(), "rebase-apply/applying"),
        "the am waits"
    );
    std::fs::write(linked.join("a.txt"), b"resolved by hand\n").expect("the resolution");
    let refused: Observed = run_wrapped(&fixture, linked.as_path(), &["am", "--abort"]);
    let said: String = stderr_of(&refused);
    assert!(rejected(&refused), "{said}");
    assert!(
        said.contains("git am --quit"),
        "the refusal names the quit form: {said}"
    );
    let quit: Observed = run_wrapped(&fixture, linked.as_path(), &["am", "--quit"]);
    let quit_said: String = stderr_of(&quit);
    assert_eq!(
        quit.code,
        Some(0),
        "the quit form the refusal named is allowed: {quit_said}"
    );
    assert!(
        !git_path_is_there(&fixture, linked.as_path(), "rebase-apply/applying"),
        "the am is over: {quit_said}"
    );
    assert_eq!(
        std::fs::read(linked.join("a.txt")).expect("the file"),
        b"resolved by hand\n",
        "the quit keeps the resolution: {quit_said}"
    );
    remove(&fixture);
}

/// The advice to move the untracked file out of the way gets the person out:
///  the command the refusal named then goes through.
#[test]
fn the_advice_to_move_the_untracked_file_away_gets_the_person_out() {
    let fixture: Fixture = fixture("abort-untracked-moved-away");
    let linked: PathBuf = linked_worktree_at_a_conflicted_merge(&fixture);
    git(
        &fixture,
        linked.as_path(),
        &["rm", "--cached", "--quiet", "--", "victim.txt"],
    );
    std::fs::write(linked.join("victim.txt"), b"the person's own file\n")
        .expect("the untracked file");
    let refused: Observed = run_wrapped(&fixture, linked.as_path(), &["merge", "--abort"]);
    let said: String = stderr_of(&refused);
    assert!(rejected(&refused), "{said}");
    assert!(
        said.contains("victim.txt"),
        "the refusal names the file: {said}"
    );
    assert!(
        said.contains("mv <path> <somewhere else>"),
        "the refusal gives the move as the way out: {said}"
    );
    // The advice, run as printed: the file leaves the worktree and keeps its content.
    let elsewhere: PathBuf = fixture.root.join("victim.moved-away");
    std::fs::rename(linked.join("victim.txt"), elsewhere.as_path())
        .expect("the file moves out of the worktree");
    let observed: Observed = run_wrapped(&fixture, linked.as_path(), &["merge", "--abort"]);
    let after: String = stderr_of(&observed);
    assert_eq!(
        observed.code,
        Some(0),
        "the abort goes through once the file is out of the way: {after}"
    );
    assert!(
        !git_path_is_there(&fixture, linked.as_path(), "MERGE_HEAD"),
        "the merge is gone: {after}"
    );
    assert_eq!(
        std::fs::read(elsewhere.as_path()).expect("the moved file"),
        b"the person's own file\n",
        "the content the person kept: {after}"
    );
    remove(&fixture);
}

/// The advice a skip's refusal gives about the untracked file works as printed:
///  with the file out of the way the skip goes on.
#[test]
fn the_advice_to_move_the_untracked_file_away_lets_a_skip_go_on() {
    let fixture: Fixture = fixture("skip-untracked-moved-away");
    let linked: PathBuf = linked_worktree_with_a_diverged_side(&fixture);
    attempt(&fixture, linked.as_path(), &["rebase", "side"]);
    git(
        &fixture,
        linked.as_path(),
        &["rm", "--cached", "--quiet", "--", "victim.txt"],
    );
    std::fs::write(linked.join("victim.txt"), b"the person's own file\n")
        .expect("the untracked file");
    let refused: Observed = run_wrapped(&fixture, linked.as_path(), &["rebase", "--skip"]);
    let said: String = stderr_of(&refused);
    assert!(rejected(&refused), "{said}");
    assert!(
        said.contains("mv <path> <somewhere else>"),
        "the refusal gives the move as the way out: {said}"
    );
    let elsewhere: PathBuf = fixture.root.join("victim.moved-away");
    std::fs::rename(linked.join("victim.txt"), elsewhere.as_path())
        .expect("the file moves out of the worktree");
    let observed: Observed = run_wrapped(&fixture, linked.as_path(), &["rebase", "--skip"]);
    let after: String = stderr_of(&observed);
    assert_eq!(
        observed.code,
        Some(0),
        "the skip goes on once the file is out of the way: {after}"
    );
    assert!(
        !git_path_is_there(&fixture, linked.as_path(), "rebase-merge"),
        "the rebase is over: {after}"
    );
    assert_eq!(
        std::fs::read(elsewhere.as_path()).expect("the moved file"),
        b"the person's own file\n",
        "the content the person kept: {after}"
    );
    remove(&fixture);
}

/// A record of the commit an abort restores that is a pipe is not read:
///  the command answers instead of waiting for a writer that never comes,
///  and the advice it prints ends the operation.
/// Why:
///   `git rebase --abort` read `rebase-merge/orig-head` until end of file,
///  and a `mkfifo` at that path held the command for good with nothing able to end it.
#[test]
fn a_rebase_abort_whose_record_is_a_pipe_answers_and_the_advice_ends_it() {
    let fixture: Fixture = fixture("abort-record-is-a-pipe");
    let linked: PathBuf = linked_worktree_with_a_diverged_side(&fixture);
    attempt(&fixture, linked.as_path(), &["rebase", "side"]);
    assert!(
        git_path_is_there(&fixture, linked.as_path(), "rebase-merge"),
        "the rebase waits"
    );
    let record: PathBuf = PathBuf::from(
        plain(
            &fixture,
            linked.as_path(),
            &[
                "rev-parse",
                "--path-format=absolute",
                "--git-path",
                "rebase-merge/orig-head",
            ],
        )
        .trim(),
    );
    std::fs::remove_file(record.as_path()).expect("the record goes");
    let mut mkfifo: Command = Command::new("mkfifo");
    mkfifo.arg(record.as_path());
    // What: `output_of_within_bound` waits for `mkfifo` and ends it at `A_QUERY_CEILING`.
    // Why:  `.status()` waits with no end, and a control of a hang may not hang itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const made = outputOfWithinBound(mkfifo, A_QUERY_CEILING).status;
    // ```
    let made: std::process::ExitStatus = output_of_within_bound(&mut mkfifo, A_QUERY_CEILING)
        .expect("mkfifo runs and ends within the crate's ceiling for one command")
        .status;
    assert!(made.success(), "mkfifo must create {}", record.display());
    // The shared bound of every fixture command ends a command that waits, so an answer is the only way to pass.
    let observed: Observed = run_wrapped(&fixture, linked.as_path(), &["rebase", "--abort"]);
    let said: String = stderr_of(&observed);
    assert!(
        rejected(&observed),
        "the pipe is named rather than read: {said}"
    );
    assert!(
        said.contains("not a regular file"),
        "the refusal says what stands at the path: {said}"
    );
    assert!(
        said.contains("rebase-merge/orig-head"),
        "the refusal names the path: {said}"
    );
    assert!(
        git_path_is_there(&fixture, linked.as_path(), "rebase-merge"),
        "the rebase still waits: {said}"
    );
    // The advice it printed, run as printed.
    let quit: Observed = run_wrapped(&fixture, linked.as_path(), &["rebase", "--quit"]);
    let quit_said: String = stderr_of(&quit);
    assert_eq!(
        quit.code,
        Some(0),
        "the quit form the refusal named is allowed: {quit_said}"
    );
    assert!(
        !git_path_is_there(&fixture, linked.as_path(), "rebase-merge"),
        "the rebase is over: {quit_said}"
    );
    remove(&fixture);
}

/// What:
///  Whether the merge Git started recorded the result it computed (`AUTO_MERGE`).
/// Why:
///  The reading leans on that record to tell Git's own conflict text from a resolution the person wrote,
///  and a checked-in strategy can leave it absent,
///  which is the state the fallback has to answer for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const recorded = plain(fixture, where, ['rev-parse', '--verify', '--quiet', 'AUTO_MERGE']).trim().length > 0;
/// ```
fn merge_result_recorded(
    fixture: &Fixture,
    directory: &Path,
) -> bool {
    return git_path_is_there(fixture, directory, "AUTO_MERGE");
}

/// A merge under the `resolve` strategy records no result,
///  so a resolution written in the worktree and never staged is refused:
///  nothing proves which of the conflicted paths hold Git's own text,
///  and the abort writes that tree back over all of them.
#[test]
fn a_merge_that_records_no_result_refuses_an_unstaged_resolution() {
    let fixture: Fixture = fixture("abort-merge-resolve-resolution");
    let linked: PathBuf = linked_worktree_at_a_conflicted_merge_with(&fixture, Some("resolve"));
    assert!(
        !merge_result_recorded(&fixture, linked.as_path()),
        "the resolve strategy records no result"
    );
    std::fs::write(
        linked.join("a.txt"),
        b"HAND RESOLUTION written by the person\n",
    )
    .expect("the resolution");
    let observed: Observed = run_wrapped(&fixture, linked.as_path(), &["merge", "--abort"]);
    let said: String = stderr_of(&observed);
    assert!(
        rejected(&observed),
        "the abort would discard the resolution: {said}"
    );
    assert!(
        said.contains("a.txt (a conflicted path)"),
        "the path is named as one the wrapper cannot judge: {said}"
    );
    assert!(
        said.contains("Git recorded no result for the conflict it stopped at"),
        "the refusal says why it could not tell the resolution from Git's text: {said}"
    );
    assert!(
        said.contains("git merge --quit"),
        "the way out that keeps the work: {said}"
    );
    assert!(
        said.contains("git merge --no-enforce-worktree --abort"),
        "the opt-out: {said}"
    );
    assert!(
        git_path_is_there(&fixture, linked.as_path(), "MERGE_HEAD"),
        "the merge still waits: {said}"
    );
    assert_eq!(
        std::fs::read(linked.join("a.txt")).expect("the file"),
        b"HAND RESOLUTION written by the person\n",
        "nothing was changed: {said}"
    );
    assert!(
        saved_copy_names(common_dir(&fixture, linked.as_path()).as_path()).is_empty(),
        "nothing was copied"
    );
    // The opt-out runs the abort as real Git runs it, which is the loss the refusal named.
    let hatched: Observed = run_wrapped(
        &fixture,
        linked.as_path(),
        &["merge", "--no-enforce-worktree", "--abort"],
    );
    assert_eq!(
        hatched.code,
        Some(0),
        "the opt-out aborts the merge: {}",
        stderr_of(&hatched)
    );
    assert!(
        !git_path_is_there(&fixture, linked.as_path(), "MERGE_HEAD"),
        "the merge is gone"
    );
    remove(&fixture);
}

/// A cherry-pick under the `resolve` strategy records no result either,
///  so a resolution written in the worktree and never staged is refused before `--skip` goes on.
#[test]
fn a_cherry_pick_that_records_no_result_refuses_an_unstaged_resolution() {
    let fixture: Fixture = fixture("skip-pick-resolve-resolution");
    let linked: PathBuf = linked_worktree_with_a_diverged_side(&fixture);
    let side: String = plain(&fixture, linked.as_path(), &["rev-parse", "side"])
        .trim()
        .to_string();
    attempt(
        &fixture,
        linked.as_path(),
        &["cherry-pick", "--strategy=resolve", side.as_str()],
    );
    let during: String = plain(&fixture, linked.as_path(), &["status", "--porcelain=v1"]);
    assert!(during.contains("UU a.txt"), "the pick stopped: {during}");
    assert!(
        !merge_result_recorded(&fixture, linked.as_path()),
        "the resolve strategy records no result"
    );
    std::fs::write(
        linked.join("a.txt"),
        b"HAND RESOLUTION written by the person\n",
    )
    .expect("the resolution");
    let observed: Observed = run_wrapped(&fixture, linked.as_path(), &["cherry-pick", "--skip"]);
    let said: String = stderr_of(&observed);
    assert!(
        rejected(&observed),
        "the skip would discard the resolution: {said}"
    );
    assert!(said.contains("a.txt (a conflicted path)"), "{said}");
    assert!(
        said.contains("git cherry-pick --quit or git revert --quit"),
        "{said}"
    );
    assert!(
        said.contains("git cherry-pick --no-enforce-worktree --skip"),
        "{said}"
    );
    assert!(
        git_path_is_there(&fixture, linked.as_path(), "CHERRY_PICK_HEAD"),
        "the pick still waits: {said}"
    );
    assert_eq!(
        std::fs::read(linked.join("a.txt")).expect("the file"),
        b"HAND RESOLUTION written by the person\n",
        "nothing was changed: {said}"
    );
    let hatched: Observed = run_wrapped(
        &fixture,
        linked.as_path(),
        &["cherry-pick", "--no-enforce-worktree", "--skip"],
    );
    assert_ne!(
        hatched.code,
        Some(1),
        "the opt-out lets the skip go on: {}",
        stderr_of(&hatched)
    );
    remove(&fixture);
}

/// Where no result is recorded,
/// a conflicted path left exactly as Git wrote it is refused too,
///  and the refusal says why,
/// because nothing the wrapper can read proves it is Git's own text.
///  The advice it prints ends the operation and keeps the files.
#[test]
fn a_conflicted_path_left_as_git_wrote_it_is_refused_where_no_result_is_recorded() {
    let fixture: Fixture = fixture("abort-merge-resolve-untouched");
    let linked: PathBuf = linked_worktree_at_a_conflicted_merge_with(&fixture, Some("resolve"));
    let before: Vec<u8> = std::fs::read(linked.join("a.txt")).expect("the conflicted file");
    assert!(
        String::from_utf8_lossy(before.as_slice()).contains("<<<<<<<"),
        "Git wrote conflict markers: {}",
        String::from_utf8_lossy(before.as_slice())
    );
    let observed: Observed = run_wrapped(&fixture, linked.as_path(), &["merge", "--abort"]);
    let said: String = stderr_of(&observed);
    assert!(
        rejected(&observed),
        "the conflicted path cannot be told from a resolution: {said}"
    );
    assert!(said.contains("a.txt (a conflicted path)"), "{said}");
    assert!(
        said.contains("Git recorded no result for the conflict it stopped at"),
        "{said}"
    );
    assert_eq!(
        std::fs::read(linked.join("a.txt")).expect("the file"),
        before,
        "nothing was changed: {said}"
    );
    // The advice, run as printed: the quit form ends the merge and keeps the file as it is.
    let quit: Observed = run_wrapped(&fixture, linked.as_path(), &["merge", "--quit"]);
    let quit_said: String = stderr_of(&quit);
    assert_eq!(
        quit.code,
        Some(0),
        "the quit form the refusal named is allowed: {quit_said}"
    );
    assert!(
        !git_path_is_there(&fixture, linked.as_path(), "MERGE_HEAD"),
        "the merge is over: {quit_said}"
    );
    assert_eq!(
        std::fs::read(linked.join("a.txt")).expect("the file after the quit"),
        before,
        "the quit keeps the file as it was: {quit_said}"
    );
    remove(&fixture);
}

/// An abort in the main worktree whose only changes are the merge's own runs,
///  which ends the older rule that every abort there is refused.
#[test]
fn an_abort_in_the_main_worktree_runs_when_it_discards_nothing() {
    let fixture: Fixture = fixture("abort-main-worktree-own");
    let repo: PathBuf = main_worktree_at_a_conflicted_merge(&fixture, None);
    let observed: Observed = run_wrapped(&fixture, repo.as_path(), &["merge", "--abort"]);
    let said: String = stderr_of(&observed);
    assert_eq!(
        observed.code,
        Some(0),
        "the abort discards nothing the person made: {said}"
    );
    assert!(!rejected(&observed), "{said}");
    assert!(
        !git_path_is_there(&fixture, repo.as_path(), "MERGE_HEAD"),
        "the merge is gone: {said}"
    );
    assert_eq!(
        plain(&fixture, repo.as_path(), &["status", "--porcelain=v1"]).trim(),
        "",
        "the worktree is back to the state before the merge: {said}"
    );
    assert!(
        saved_copy_names(common_dir(&fixture, repo.as_path()).as_path()).is_empty(),
        "nothing was copied"
    );
    remove(&fixture);
}

/// An abort in the main worktree that would discard a hand resolution is refused,
/// naming the file,
///  and the opt-out leaves the state real Git leaves there.
#[test]
fn an_abort_in_the_main_worktree_refuses_a_hand_resolution() {
    let hatched_fixture: Fixture = fixture("abort-main-worktree-resolution");
    let repo: PathBuf = main_worktree_at_a_conflicted_merge(&hatched_fixture, None);
    std::fs::write(repo.join("a.txt"), b"resolved by hand\n").expect("the resolution");
    let observed: Observed = run_wrapped(&hatched_fixture, repo.as_path(), &["merge", "--abort"]);
    let said: String = stderr_of(&observed);
    assert!(
        rejected(&observed),
        "the abort would discard the resolution: {said}"
    );
    assert!(said.contains("git merge --abort is refused"), "{said}");
    assert!(
        said.contains("a.txt (a resolution or edit you made since Git stopped at the conflict)"),
        "{said}"
    );
    assert!(
        !said.contains("main git worktree"),
        "the older rule's words are gone: {said}"
    );
    assert!(said.contains("git merge --quit"), "{said}");
    assert!(
        said.contains("git merge --no-enforce-worktree --abort"),
        "{said}"
    );
    assert!(
        git_path_is_there(&hatched_fixture, repo.as_path(), "MERGE_HEAD"),
        "the merge still waits: {said}"
    );
    assert_eq!(
        std::fs::read(repo.join("a.txt")).expect("the file"),
        b"resolved by hand\n",
        "nothing was changed: {said}"
    );
    let hatched: Observed = run_wrapped(
        &hatched_fixture,
        repo.as_path(),
        &["merge", "--no-enforce-worktree", "--abort"],
    );
    assert_eq!(
        hatched.code,
        Some(0),
        "the opt-out aborts the merge: {}",
        stderr_of(&hatched)
    );
    assert!(
        !git_path_is_there(&hatched_fixture, repo.as_path(), "MERGE_HEAD"),
        "the merge is gone"
    );
    // The same state, built the same way, where real Git runs the abort itself.
    let oracle: Fixture = fixture("abort-main-worktree-resolution-oracle");
    let oracle_repo: PathBuf = main_worktree_at_a_conflicted_merge(&oracle, None);
    std::fs::write(oracle_repo.join("a.txt"), b"resolved by hand\n").expect("the resolution");
    let direct: Observed = run_direct(&oracle, oracle_repo.as_path(), &["merge", "--abort"]);
    assert_eq!(
        direct.code,
        Some(0),
        "real Git runs the abort in the same state: {}",
        stderr_of(&direct)
    );
    assert_eq!(
        state_after(&hatched_fixture, repo.as_path(), &["a.txt"]),
        state_after(&oracle, oracle_repo.as_path(), &["a.txt"]),
        "the opt-out leaves what real Git leaves"
    );
    remove(&hatched_fixture);
    remove(&oracle);
}

/// What:
///  A repository whose merge of `side2` into `main2` stops at a conflict that `rerere` resolves from a recorded postimage,
///  leaving the file resolved in the worktree and its index entry unmerged.
/// Why:
///  Git prints `Resolved 'a.txt' using previous resolution.` and leaves the recorded postimage in the file,
///  so the only change beside the merge's own state is the one Git itself put there.
fn a_repository_where_a_recorded_resolution_applies(fixture: &Fixture) -> PathBuf {
    return a_repository_where_a_recorded_resolution_applies_to(fixture, "a.txt");
}

/// What:
///  The same repository with its conflicted path named `name`,
///  so a control can speak of the file by the name it means.
/// Why:
///  A mode or content refusal is judged per path,
///  and a fixture naming its path keeps the refusal's own words checkable.
fn a_repository_where_a_recorded_resolution_applies_to(
    fixture: &Fixture,
    name: &str,
) -> PathBuf {
    let repo: PathBuf = repository(fixture, std::ffi::OsStr::new("repo"));
    git(
        fixture,
        repo.as_path(),
        &["config", "rerere.enabled", "true"],
    );
    std::fs::write(repo.join(name), b"base\n").expect("tracked file");
    git(fixture, repo.as_path(), &["add", "--", name]);
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    let base: String = plain(fixture, repo.as_path(), &["rev-parse", "HEAD"])
        .trim()
        .to_owned();
    git(
        fixture,
        repo.as_path(),
        &["switch", "--quiet", "--create", "side"],
    );
    std::fs::write(repo.join(name), b"side\n").expect("side edit");
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=side"],
    );
    git(fixture, repo.as_path(), &["switch", "--quiet", "main"]);
    std::fs::write(repo.join(name), b"main\n").expect("main edit");
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=main"],
    );
    attempt(fixture, repo.as_path(), &["merge", "--no-edit", "side"]);
    std::fs::write(repo.join(name), b"resolved\n").expect("the recorded resolution");
    git(fixture, repo.as_path(), &["add", "--", name]);
    git(fixture, repo.as_path(), &["commit", "--quiet", "--no-edit"]);
    git(
        fixture,
        repo.as_path(),
        &["switch", "--quiet", "--create", "side2", base.as_str()],
    );
    std::fs::write(repo.join(name), b"side\n").expect("side2 edit");
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=side2"],
    );
    git(
        fixture,
        repo.as_path(),
        &["switch", "--quiet", "--create", "main2", base.as_str()],
    );
    std::fs::write(repo.join(name), b"main\n").expect("main2 edit");
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=main2"],
    );
    let merged: Observed = run_direct(fixture, repo.as_path(), &["merge", "--no-edit", "side2"]);
    let merged_said: String = stderr_of(&merged);
    assert_eq!(
        merged.code,
        Some(1),
        "the second merge stops on the same conflict: {merged_said}"
    );
    assert!(
        merged_said.contains(format!("Resolved '{name}' using previous resolution.").as_str()),
        "Git resolved the conflict from the recorded postimage: {merged_said}"
    );
    assert_eq!(
        std::fs::read(repo.join(name)).expect("the resolved file"),
        b"resolved\n",
        "Git left the recorded postimage in the worktree"
    );
    assert!(
        plain(fixture, repo.as_path(), &["status", "--porcelain=v1"])
            .contains(format!("UU {name}").as_str()),
        "Git left the index entry unmerged"
    );
    return repo;
}

/// What:
///  A merge abort runs when the only difference from the recorded conflict result is the postimage `rerere` put there.
/// Why:
///  The file Git resolved itself stands in the rerere cache,
///  so the abort loses nothing and must not be refused as a person's resolution.
#[test]
fn a_merge_abort_runs_after_a_recorded_resolution() {
    let fixture: Fixture = fixture("abort-merge-rerere");
    let repo: PathBuf = a_repository_where_a_recorded_resolution_applies(&fixture);
    let observed: Observed = run_wrapped(&fixture, repo.as_path(), &["merge", "--abort"]);
    let said: String = stderr_of(&observed);
    assert_eq!(observed.code, Some(0), "the abort runs: {said}");
    assert!(
        !rejected(&observed),
        "the recorded resolution is not refused as a person's work: {said}"
    );
    assert!(
        !git_path_is_there(&fixture, repo.as_path(), "MERGE_HEAD"),
        "the merge is gone: {said}"
    );
    assert_eq!(
        std::fs::read(repo.join("a.txt")).expect("a.txt"),
        b"main\n",
        "the checkout is back to the branch's own bytes: {said}"
    );
    remove(&fixture);
}

/// What:
///  A merge abort is refused when a person changed the file after `rerere` resolved it.
/// Why:
///  Only content equal to the recorded postimage is Git's own;
///  anything else is the person's work and must keep the refusal.
#[test]
fn a_merge_abort_refuses_a_recorded_resolution_a_person_changed() {
    let fixture: Fixture = fixture("abort-merge-rerere-changed");
    let repo: PathBuf = a_repository_where_a_recorded_resolution_applies(&fixture);
    std::fs::write(repo.join("a.txt"), b"changed by person\n").expect("the person's edit");
    let before: String = state_after(&fixture, repo.as_path(), &["a.txt"]);
    let observed: Observed = run_wrapped(&fixture, repo.as_path(), &["merge", "--abort"]);
    let said: String = stderr_of(&observed);
    assert!(
        rejected(&observed),
        "the changed resolution is refused: {said}"
    );
    assert!(
        said.contains("a.txt (a resolution or edit you made since Git stopped at the conflict)"),
        "the refusal names the changed file: {said}"
    );
    assert_eq!(
        state_after(&fixture, repo.as_path(), &["a.txt"]),
        before,
        "nothing was changed: {said}"
    );
    assert!(
        git_path_is_there(&fixture, repo.as_path(), "MERGE_HEAD"),
        "the merge still waits: {said}"
    );
    remove(&fixture);
}

/// What:
///  A merge abort is refused when a person changed the mode of a file `rerere` resolved.
/// Why:
///  A mode change is the person's work too:
///  comparing only bytes would excuse the file and let the abort drop the mode.
#[test]
fn a_merge_abort_refuses_a_recorded_resolution_whose_mode_a_person_changed() {
    let fixture: Fixture = fixture("abort-merge-rerere-mode-changed");
    let repo: PathBuf = a_repository_where_a_recorded_resolution_applies_to(&fixture, "f");
    std::fs::set_permissions(
        repo.join("f"),
        std::os::unix::fs::PermissionsExt::from_mode(0o755),
    )
    .expect("the person's mode change");
    let before: String = state_after(&fixture, repo.as_path(), &["f"]);
    let mode_before: u32 = std::os::unix::fs::PermissionsExt::mode(
        &std::fs::metadata(repo.join("f")).expect("f").permissions(),
    );
    let observed: Observed = run_wrapped(&fixture, repo.as_path(), &["merge", "--abort"]);
    let said: String = stderr_of(&observed);
    assert!(rejected(&observed), "the changed mode is refused: {said}");
    assert!(
        said.contains("f (a resolution or edit you made since Git stopped at the conflict)"),
        "the refusal names the file: {said}"
    );
    assert_eq!(
        state_after(&fixture, repo.as_path(), &["f"]),
        before,
        "nothing was changed: {said}"
    );
    assert_eq!(
        std::os::unix::fs::PermissionsExt::mode(
            &std::fs::metadata(repo.join("f")).expect("f").permissions(),
        ),
        mode_before,
        "the mode was not changed: {said}"
    );
    assert!(
        git_path_is_there(&fixture, repo.as_path(), "MERGE_HEAD"),
        "the merge still waits: {said}"
    );
    remove(&fixture);
}

/// What:
///  The same recorded resolution without a mode change is still excused.
/// Why:
///  Only a mode or bytes that differ from what Git left is the person's work;
///  the mode check must not refuse a file whose mode is still the operation's own.
#[test]
fn a_merge_abort_still_excuses_a_recorded_resolution_without_a_mode_change() {
    let fixture: Fixture = fixture("abort-merge-rerere-mode-unchanged");
    let repo: PathBuf = a_repository_where_a_recorded_resolution_applies_to(&fixture, "f");
    let observed: Observed = run_wrapped(&fixture, repo.as_path(), &["merge", "--abort"]);
    let said: String = stderr_of(&observed);
    assert_eq!(observed.code, Some(0), "the abort runs: {said}");
    assert!(
        !rejected(&observed),
        "the recorded resolution is not refused as a person's work: {said}"
    );
    assert!(
        !git_path_is_there(&fixture, repo.as_path(), "MERGE_HEAD"),
        "the merge is gone: {said}"
    );
    assert_eq!(
        std::fs::read(repo.join("f")).expect("f"),
        b"main\n",
        "the checkout is back to the branch's own bytes: {said}"
    );
    remove(&fixture);
}

/// What:
///  A merge abort from a folder below the top runs after a recorded resolution at the top.
/// Why:
///  `ls-files` typed below the top lists only that folder,
///  so a resolution Git replayed elsewhere must still be compared as Git's own work.
#[test]
fn a_merge_abort_from_a_subfolder_runs_after_a_recorded_resolution_at_the_top() {
    let fixture: Fixture = fixture("abort-merge-rerere-subfolder");
    let repo: PathBuf = a_repository_where_a_recorded_resolution_applies(&fixture);
    let below: PathBuf = repo.join("below");
    std::fs::create_dir(below.as_path()).expect("a folder below the top");
    let observed: Observed = run_wrapped(
        &fixture,
        below.as_path(),
        &["--no-enforce-require-root", "merge", "--abort"],
    );
    let said: String = stderr_of(&observed);
    assert_eq!(
        observed.code,
        Some(0),
        "the abort runs from a folder below the top: {said}"
    );
    assert!(
        !rejected(&observed),
        "the recorded resolution at the top is not refused: {said}"
    );
    assert!(
        !git_path_is_there(&fixture, repo.as_path(), "MERGE_HEAD"),
        "the merge is gone: {said}"
    );
    assert_eq!(
        std::fs::read(repo.join("a.txt")).expect("a.txt"),
        b"main\n",
        "the checkout is back to the branch's own bytes: {said}"
    );
    remove(&fixture);
}

/// What:
///  A merge abort from a folder below the top still refuses a real edit at the top.
/// Why:
///  Listing the whole repository must not excuse a file the person changed;
///  only the recorded postimage itself is Git's own work.
#[test]
fn a_merge_abort_from_a_subfolder_refuses_a_real_edit_at_the_top() {
    let fixture: Fixture = fixture("abort-merge-rerere-subfolder-changed");
    let repo: PathBuf = a_repository_where_a_recorded_resolution_applies(&fixture);
    std::fs::write(repo.join("a.txt"), b"changed by person\n").expect("the person's edit");
    let below: PathBuf = repo.join("below");
    std::fs::create_dir(below.as_path()).expect("a folder below the top");
    let before: String = state_after(&fixture, repo.as_path(), &["a.txt"]);
    let observed: Observed = run_wrapped(
        &fixture,
        below.as_path(),
        &["--no-enforce-require-root", "merge", "--abort"],
    );
    let said: String = stderr_of(&observed);
    assert!(
        rejected(&observed),
        "the changed resolution at the top is refused: {said}"
    );
    assert!(
        said.contains("a.txt (a resolution or edit you made since Git stopped at the conflict)"),
        "the refusal names the changed file: {said}"
    );
    assert_eq!(
        state_after(&fixture, repo.as_path(), &["a.txt"]),
        before,
        "nothing was changed: {said}"
    );
    assert!(
        git_path_is_there(&fixture, repo.as_path(), "MERGE_HEAD"),
        "the merge still waits: {said}"
    );
    remove(&fixture);
}

/// What:
///  A merge abort from a folder below the top refuses a real edit at the top when `diff.relative` is set.
/// Why:
///  With that setting `git diff` names only what lies below the folder it is typed in,
///  so the edit was in no listing and the abort dropped it.
#[test]
fn a_merge_abort_from_a_subfolder_sees_an_edit_at_the_top_under_diff_relative() {
    let fixture: Fixture = fixture("abort-merge-diff-relative");
    let repo: PathBuf = a_repository_where_a_recorded_resolution_applies(&fixture);
    git(
        &fixture,
        repo.as_path(),
        &["config", "diff.relative", "true"],
    );
    std::fs::write(
        repo.join("a.txt"),
        b"changed by person
",
    )
    .expect("the person's edit");
    let below: PathBuf = repo.join("below");
    std::fs::create_dir(below.as_path()).expect("a folder below the top");
    let observed: Observed = run_wrapped(
        &fixture,
        below.as_path(),
        &["--no-enforce-require-root", "merge", "--abort"],
    );
    let said: String = stderr_of(&observed);
    assert!(
        rejected(&observed),
        "the edit at the top is seen under diff.relative: {said}"
    );
    assert_eq!(
        std::fs::read(repo.join("a.txt")).expect("a.txt"),
        b"changed by person
",
        "the person's edit stands: {said}"
    );
    remove(&fixture);
}

/// What:
///  A merge abort is refused when the person resolved the conflict by hand and `rerere` recorded no postimage for it.
/// Why:
///  With no recorded resolution there is nothing Git itself put there to compare with,
///  so the resolution is the person's work.
#[test]
fn a_merge_abort_refuses_a_person_resolution_with_no_record() {
    let fixture: Fixture = fixture("abort-merge-no-rerere-record");
    let repo: PathBuf = main_worktree_at_a_conflicted_merge(&fixture, None);
    git(
        &fixture,
        repo.as_path(),
        &["config", "rerere.enabled", "true"],
    );
    std::fs::write(repo.join("a.txt"), b"resolved by hand\n").expect("the resolution");
    let before: String = state_after(&fixture, repo.as_path(), &["a.txt"]);
    let observed: Observed = run_wrapped(&fixture, repo.as_path(), &["merge", "--abort"]);
    let said: String = stderr_of(&observed);
    assert!(
        rejected(&observed),
        "a hand resolution with no record is refused: {said}"
    );
    assert!(
        said.contains("a.txt (a resolution or edit you made since Git stopped at the conflict)"),
        "the refusal names the hand resolution: {said}"
    );
    assert_eq!(
        state_after(&fixture, repo.as_path(), &["a.txt"]),
        before,
        "nothing was changed: {said}"
    );
    remove(&fixture);
}

/// The path Git leaves conflicted beside the word-resolved file,
///  in every operation's repository the abort controls build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LEFT = 'left.txt';
/// ```
const LEFT: &str = "left.txt";

/// A repository prepared for `stop` with one file the word pass resolves and one it leaves.
/// Why:
///  A rebase and a revert need different commit histories,
///  and every operation must leave a conflict open beside the pass's own resolution
///  so the abort is asked while the operation still waits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const repo = preparedWithLeftConflict(fixture, stop); // ADJACENT resolves, left.txt stays unmerged
/// ```
fn prepared_with_a_left_conflict(
    fixture: &Fixture,
    stop: Stop,
) -> PathBuf {
    let repo: PathBuf = repository(fixture, OsStr::new("repo"));
    let write = |extension: &str, left: &[u8]| {
        std::fs::write(repo.join(tracked(ADJACENT)), corpus(ADJACENT, extension))
            .expect("the word-resolved input");
        std::fs::write(repo.join(LEFT), left).expect("the left-conflict input");
    };
    let commit_all = |message: &str| {
        git(fixture, repo.as_path(), &["add", "--all"]);
        git(
            fixture,
            repo.as_path(),
            &["commit", "--quiet", format!("--message={message}").as_str()],
        );
    };
    write("base", b"base-only\n");
    commit_all("base");
    if matches!(stop, Stop::Revert) {
        write("ours", b"ours-only\n");
        commit_all("the edit that is reverted");
        write("word.out", b"later-only\n");
        commit_all("the later state");
        return repo;
    }
    git(
        fixture,
        repo.as_path(),
        &["switch", "--quiet", "--create", "topic"],
    );
    write("theirs", b"theirs-only\n");
    commit_all("theirs");
    git(fixture, repo.as_path(), &["switch", "--quiet", "main"]);
    write("ours", b"ours-only\n");
    commit_all("ours");
    if matches!(stop, Stop::Rebase) {
        git(fixture, repo.as_path(), &["switch", "--quiet", "topic"]);
    }
    return repo;
}

/// What:
///  The commit a linked worktree of a word-merge repository starts at for `stop`.
/// Why:
///  A real merge in the main checkout parks a conflict instead of leaving it open,
///  while a linked worktree keeps Git's open operation and its word pass;
///  a rebase replays `topic` and the other operations run on `main`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const start = (stop) => stop === Stop.Rebase ? 'topic' : 'main';
/// ```
fn word_merge_start(stop: Stop) -> &'static str {
    return match stop {
        Stop::Rebase => "topic",
        _ => "main",
    };
}

/// What:
///  A linked worktree of a repository prepared for `stop`,
///  tracking `names`,
///  with no operation started yet.
/// Why:
///  The next word pass must run in a checkout where Git leaves a conflicted operation open,
///  which the main checkout does not for a merge.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const work = linkedWorktree(preparedWithLeftConflict(fixture, stop), start(stop));
/// ```
fn word_merge_worktree(
    fixture: &Fixture,
    stop: Stop,
) -> PathBuf {
    let repo: PathBuf = prepared_with_a_left_conflict(fixture, stop);
    let work: PathBuf = fixture.root.join("work");
    git(
        fixture,
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "--detach",
            work.to_str().expect("a text path"),
            word_merge_start(stop),
        ],
    );
    return work;
}

/// What:
///  The abort command words of `stop`.
/// Why:
///  Each operation has its own abort spelling,
///  and a rebase's `topic` start must be aborted through rebase rather than merge.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const abortWords = (stop) => ({ merge: ['merge', '--abort'], rebase: ['rebase', '--abort'], cherryPick: ['cherry-pick', '--abort'], revert: ['revert', '--abort'] }[stop]);
/// ```
fn abort_words(stop: Stop) -> Vec<&'static str> {
    return match stop {
        Stop::Merge => vec!["merge", "--abort"],
        Stop::Rebase => vec!["rebase", "--abort"],
        Stop::CherryPick => vec!["cherry-pick", "--abort"],
        Stop::Revert => vec!["revert", "--abort"],
    };
}

/// What:
///  A merge abort runs when the only resolution standing is what the second merge pass wrote.
/// Why:
///  The pass staged its own word-level merge and left the merge waiting,
///  and the same merge makes that same resolution again,
///  so nothing is lost by aborting it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await wrapped(['merge', '--no-commit', '--no-edit', 'topic']); // the pass resolved ADJACENT
/// expect(await wrapped(['merge', '--abort'])).toExit(0);
/// ```
#[test]
fn a_merge_abort_runs_when_only_the_second_pass_resolved_the_file() {
    let fixture: Fixture = fixture("abort-merge-word-pass");
    let repo: PathBuf = prepared(&fixture, Stop::Merge, &[ADJACENT]);
    let merged: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &["merge", "--no-commit", "--no-edit", "topic"],
    );
    let merged_said: String = stderr_of(&merged);
    assert_eq!(merged.code, Some(0), "{merged_said}");
    assert_eq!(
        unmerged(&fixture, repo.as_path()),
        Vec::<String>::new(),
        "{merged_said}"
    );
    assert!(
        std::fs::read(repo.join(tracked(ADJACENT))).expect("the file")
            == corpus(ADJACENT, "word.out"),
        "the pass wrote its resolution: {merged_said}"
    );
    let aborted: Observed = run_wrapped(&fixture, repo.as_path(), &["merge", "--abort"]);
    let said: String = stderr_of(&aborted);
    assert_eq!(aborted.code, Some(0), "{said}");
    assert!(!rejected(&aborted), "{said}");
    assert!(
        !git_path_is_there(&fixture, repo.as_path(), "MERGE_HEAD"),
        "the merge state is gone: {said}"
    );
    assert_eq!(
        std::fs::read(repo.join(tracked(ADJACENT))).expect("the file"),
        corpus(ADJACENT, "ours"),
        "the abort restored the branch's own bytes: {said}"
    );
    assert_eq!(
        plain(&fixture, repo.as_path(), &["status", "--porcelain=v1"]).trim(),
        "",
        "the worktree is clean after the abort: {said}"
    );
    remove(&fixture);
}

/// What:
///  The same abort runs for merge,
///  rebase,
///  cherry-pick and revert when only the pass resolved a file.
/// Why:
///  All four operations get the word-level second pass,
///  and the guard that lets an abort keep a pass resolution must answer them alike.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const stop of STOPS) { await wrapped(argumentsOf(stop)); expect(await wrapped(abortWords(stop))).toExit(0); }
/// ```
#[test]
fn an_abort_runs_after_the_second_pass_resolved_a_file_for_every_operation() {
    for &stop in STOPS {
        let fixture: Fixture = fixture(format!("abort-word-pass-{stop:?}").to_lowercase().as_str());
        let work: PathBuf = word_merge_worktree(&fixture, stop);
        let started: Observed =
            run_wrapped(&fixture, work.as_path(), arguments_of(stop).as_slice());
        let started_said: String = stderr_of(&started);
        assert_eq!(
            unmerged(&fixture, work.as_path()),
            vec![String::from(LEFT)],
            "{stop:?}: {started_said}"
        );
        assert_eq!(
            std::fs::read(work.join(tracked(ADJACENT))).expect("the file"),
            expected_after(stop, ADJACENT),
            "{stop:?}: the pass wrote its resolution: {started_said}"
        );
        let aborted: Observed = run_wrapped(&fixture, work.as_path(), abort_words(stop).as_slice());
        let said: String = stderr_of(&aborted);
        assert_eq!(aborted.code, Some(0), "{stop:?}: {said}");
        assert!(!rejected(&aborted), "{stop:?}: {said}");
        assert_eq!(
            plain(&fixture, work.as_path(), &["status", "--porcelain=v1"]).trim(),
            "",
            "{stop:?}: the worktree is clean after the abort: {said}"
        );
        remove(&fixture);
    }
}

/// What:
///  An abort is refused when a file the second pass resolved differs from it by one byte.
/// Why:
///  The person's edit is work that stands nowhere else,
///  so the resolution no longer being exactly what the pass wrote must keep the guard's refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await wrapped(argumentsOf(stop)); writeFile(ADJACENT, bytes + '!'); expect(await wrapped(abortWords(stop))).toBeRefused();
/// ```
#[test]
fn an_abort_refuses_a_second_pass_resolution_edited_by_a_byte() {
    for &stop in STOPS {
        let fixture: Fixture = fixture(
            format!("abort-word-pass-edited-{stop:?}")
                .to_lowercase()
                .as_str(),
        );
        let work: PathBuf = word_merge_worktree(&fixture, stop);
        let started: Observed =
            run_wrapped(&fixture, work.as_path(), arguments_of(stop).as_slice());
        assert_eq!(
            unmerged(&fixture, work.as_path()),
            vec![String::from(LEFT)],
            "{stop:?}: {}",
            stderr_of(&started)
        );
        let resolved: PathBuf = work.join(tracked(ADJACENT));
        let mut edited: Vec<u8> = std::fs::read(resolved.as_path()).expect("the resolved file");
        edited.push(b'!');
        std::fs::write(resolved.as_path(), edited.as_slice()).expect("the one-byte edit");
        let before: String = state_after(&fixture, work.as_path(), &[tracked(ADJACENT).as_str()]);
        let aborted: Observed = run_wrapped(&fixture, work.as_path(), abort_words(stop).as_slice());
        let said: String = stderr_of(&aborted);
        assert!(
            rejected(&aborted),
            "{stop:?}: the one-byte edit is refused: {said}"
        );
        assert!(
            said.contains(format!("{} (a resolution", tracked(ADJACENT)).as_str()),
            "{stop:?}: the refusal names the edited file: {said}"
        );
        assert_eq!(
            state_after(&fixture, work.as_path(), &[tracked(ADJACENT).as_str()]),
            before,
            "{stop:?}: nothing was changed: {said}"
        );
        remove(&fixture);
    }
}

/// What:
///  An abort is refused when one other file was resolved by hand beside a file the pass resolved.
/// Why:
///  The hand resolution stands nowhere else,
///  so the refusal must name it and never the pass's own file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await wrapped(argumentsOf(stop)); writeFile(LEFT, 'hand\n'); git add LEFT; expect(await wrapped(abortWords(stop))).toBeRefusedNamingOnly(LEFT);
/// ```
#[test]
fn an_abort_refuses_another_file_resolved_by_hand_beside_a_second_pass_file() {
    for &stop in STOPS {
        let fixture: Fixture = fixture(
            format!("abort-word-pass-by-hand-{stop:?}")
                .to_lowercase()
                .as_str(),
        );
        let work: PathBuf = word_merge_worktree(&fixture, stop);
        let started: Observed =
            run_wrapped(&fixture, work.as_path(), arguments_of(stop).as_slice());
        assert_eq!(
            unmerged(&fixture, work.as_path()),
            vec![String::from(LEFT)],
            "{stop:?}: {}",
            stderr_of(&started)
        );
        std::fs::write(work.join(LEFT), b"resolved by hand\n").expect("the hand resolution");
        git(&fixture, work.as_path(), &["add", "--", LEFT]);
        let before: String = state_after(
            &fixture,
            work.as_path(),
            &[tracked(ADJACENT).as_str(), LEFT],
        );
        let aborted: Observed = run_wrapped(&fixture, work.as_path(), abort_words(stop).as_slice());
        let said: String = stderr_of(&aborted);
        assert!(
            rejected(&aborted),
            "{stop:?}: the hand resolution is refused: {said}"
        );
        assert!(
            said.contains(format!("{LEFT} (a resolution").as_str()),
            "{stop:?}: the refusal names the hand resolution: {said}"
        );
        assert!(
            !said.contains(tracked(ADJACENT).as_str()),
            "{stop:?}: the pass's own file is not named: {said}"
        );
        assert_eq!(
            state_after(
                &fixture,
                work.as_path(),
                &[tracked(ADJACENT).as_str(), LEFT],
            ),
            before,
            "{stop:?}: nothing was changed: {said}"
        );
        remove(&fixture);
    }
}

/// How many joined files the small counted abort merges.
/// Why:
///  Three files already need one query per file when the comparison asks each path separately,
///  and thirty show how the count grows with the files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FEW_JOINED_FILES = 3;
/// ```
const FEW_JOINED_FILES: usize = 3;

/// How many joined files the large counted abort merges.
/// Why:
///  The count is the same shape as `FEW_JOINED_FILES` and a different order of magnitude,
///  so a per-file Git start changes the count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MANY_JOINED_FILES = 30;
/// ```
const MANY_JOINED_FILES: usize = 30;

/// What:
///  The repository-relative path of joined file `number`.
/// Why:
///  Each counted file needs its own name,
///  and the number is the only part that differs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const joinedFile = (number: number) => `joined-${String(number).padStart(2, '0')}.md`;
/// ```
fn joined_file(number: usize) -> String {
    return format!("joined-{number:02}.md");
}

/// What:
///  A repository ready for a merge of `count` files that all conflict on `ADJACENT` and all word-resolve.
/// Why:
///  The abort counts Git starts per file the second pass joined,
///  which needs the same conflict in every one of the counted files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const repo = preparedWithJoinedFiles(fixture, count);
/// ```
fn prepared_with_joined_files(
    fixture: &Fixture,
    count: usize,
) -> PathBuf {
    let repo: PathBuf = repository(fixture, OsStr::new("repo"));
    let write = |extension: &str| {
        for number in 0..count {
            std::fs::write(repo.join(joined_file(number)), corpus(ADJACENT, extension))
                .expect("a joined input");
        }
    };
    let commit_all = |message: &str| {
        git(fixture, repo.as_path(), &["add", "--all"]);
        git(
            fixture,
            repo.as_path(),
            &["commit", "--quiet", format!("--message={message}").as_str()],
        );
    };
    write("base");
    commit_all("base");
    git(
        fixture,
        repo.as_path(),
        &["switch", "--quiet", "--create", "topic"],
    );
    write("theirs");
    commit_all("theirs");
    git(fixture, repo.as_path(), &["switch", "--quiet", "main"]);
    write("ours");
    commit_all("ours");
    return repo;
}

/// What:
///  A stand-in for real Git that logs each start's arguments before running the real program.
/// Why:
///  The abort's Git starts are what the count reads,
///  and every start must still be real Git's own answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [shim, log] = recordingRealGit(fixture);
/// ```
fn recording_real_git(fixture: &Fixture) -> (PathBuf, PathBuf) {
    let directory: PathBuf = fixture.root.join("shim");
    std::fs::create_dir(directory.as_path()).expect("shim directory");
    let log: PathBuf = fixture.root.join("git-starts.log");
    let shim: PathBuf = directory.join("git");
    executable(
        shim.as_path(),
        format!(
            "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{}'\nexec /usr/bin/git \"$@\"\n",
            log.display()
        )
        .as_bytes(),
    );
    return (shim, log);
}

/// What:
///  Run `git merge --abort` through the wrapper with the recording Git first on its search path.
/// Why:
///  The log then names every Git process the abort itself started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const observed = abortWithRecordedGit(fixture, repo, shim);
/// ```
fn abort_with_recorded_git(
    fixture: &Fixture,
    repo: &Path,
    shim: &Path,
) -> Observed {
    let mut path: std::ffi::OsString = fixture.root.join("bin").into_os_string();
    path.push(":");
    path.push(shim.parent().expect("the shim's directory").as_os_str());
    path.push(":/bin");
    let mut command: Command = bounded(
        fixture,
        fixture.root.join("bin/git").as_path(),
        path.as_os_str(),
    );
    command.current_dir(repo).args(["merge", "--abort"]);
    return observe(&mut command, b"");
}

/// What:
///  An abort starts Git the same number of times whether the second pass joined three files or thirty.
/// Why:
///  One `ls-files --stage` and one worktree comparison answer for all paths together,
///  so the number of Git processes does not grow with the files the pass joined.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(startsFor(3).length).toBe(startsFor(30).length);
/// ```
#[test]
fn an_abort_starts_git_the_same_number_of_times_for_three_and_for_thirty_joined_files() {
    let mut counted: Vec<(usize, Vec<String>)> = Vec::new();
    for count in [FEW_JOINED_FILES, MANY_JOINED_FILES] {
        let fixture: Fixture = fixture(format!("abort-joined-{count}").as_str());
        let repo: PathBuf = prepared_with_joined_files(&fixture, count);
        let merged: Observed = run_wrapped(
            &fixture,
            repo.as_path(),
            &["merge", "--no-commit", "--no-edit", "topic"],
        );
        let merged_said: String = stderr_of(&merged);
        assert_eq!(merged.code, Some(0), "{count} files: {merged_said}");
        assert_eq!(
            unmerged(&fixture, repo.as_path()),
            Vec::<String>::new(),
            "{count} files: {merged_said}"
        );
        let (shim, log): (PathBuf, PathBuf) = recording_real_git(&fixture);
        let aborted: Observed = abort_with_recorded_git(&fixture, repo.as_path(), shim.as_path());
        let said: String = stderr_of(&aborted);
        assert_eq!(aborted.code, Some(0), "{count} files: {said}");
        let starts: Vec<String> = std::fs::read_to_string(log.as_path())
            .unwrap_or_default()
            .lines()
            .map(str::to_owned)
            .collect();
        assert!(
            !starts.is_empty(),
            "{count} files: the recording Git saw the abort's starts: {said}"
        );
        counted.push((count, starts));
        remove(&fixture);
    }
    let few: &[String] = counted[0].1.as_slice();
    let many: &[String] = counted[1].1.as_slice();
    assert_eq!(
        few.len(),
        many.len(),
        "{} files started {} Git processes and {} files started {}: few {few:?}, many {many:?}",
        FEW_JOINED_FILES,
        few.len(),
        MANY_JOINED_FILES,
        many.len()
    );
}
