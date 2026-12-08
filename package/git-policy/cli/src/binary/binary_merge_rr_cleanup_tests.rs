//! What:
//!  A conflicted merge that a wrapped commit concludes,
//!  compared with real Git on the rerere state it leaves:
//!  `MERGE_RR`,
//!  the cache `git rerere` rewrites while a merge waits.
//! Why:
//!  Real `git commit` runs rerere and rewrites `MERGE_RR` as it records the resolution;
//! a wrapped commit runs in the shadow repository,
//! and the worktree must end with the same bytes the same commit leaves natively.
//! A copy-back that keeps an entry native Git cleared names a conflict the merge no longer has.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await mergeSide(); write('a.txt', 'resolved\n'); add('a.txt');
//! expecting(<git> commit --no-edit).toLeaveTheSameMergeRrAsNativeGit();
//! ```

use super::service_commit::{
    Running,
    start,
};
use super::service_landing_support::{
    Case,
    case,
    compare,
};
/// The one reading of a command's own line that gives the bound its wait keeps.
use super::support_observation_bound::line_bound_of;
use crate::support_fixture_directories::fixture;
use crate::support_fixture_service::Fixture;
use crate::support_native_git_command::direct;
/// A read of real Git under the bound of one fixture command,
/// which ends it at the figure its own line states.
use crate::support_native_git_command::native_git_within;
/// The text `timeout` takes for one native Git command,
/// which is the shared backstop.
use crate::support_program_names_and_time_bound::NATIVE_GIT_BOUND_SECONDS;
use crate::support_running_a_command_and_reading_the_answer::git;
/// A command run to its end under a ceiling of its own.
use git_policy_cli::starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use std::path::{
    Path,
    PathBuf,
};
use std::process::Command;
use std::time::Duration;

/// Runs real Git and accepts any status,
/// because a conflicted merge exits 1.
fn attempt(
    fixture: &Fixture,
    repo: &Path,
    arguments: &[&str],
) {
    let mut command: Command = direct(fixture);
    command
        .current_dir(repo)
        .args(arguments)
        .env("GIT_EDITOR", "true");
    // What: the bound the command's own line states, read from that line.
    // Why:  this fixture Git runs under `timeout --signal=KILL 600`, and a wait that ended at another figure would
    //       report a bound the line never made.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bound = lineBoundOf(command).kept;
    // ```
    let bound: Duration = line_bound_of(&command).kept;
    // What: `output_of_within_bound` runs Git on this thread and ends it at `bound`.
    // Why:  `Command::output` waits for the child with no end, so a conflicted merge that never answers would hold the
    //       whole suite; this helper's answer is the `Output` this function threw away.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = outputOfWithinBound(command, bound);
    // ```
    let _output = output_of_within_bound(&mut command, bound).expect("Git starts");
}

/// What:
///  A repository whose merge of `side` conflicts on a.txt,
/// with rerere on so Git writes `MERGE_RR`.
/// Why:
///   The cache is what this control is about,
/// and Git writes it only when rerere is enabled.
fn conflicted_merge_with_rerere(
    fixture: &Fixture,
    name: &str,
) -> PathBuf {
    let repo: PathBuf = crate::support_running_a_command_and_reading_the_answer::repository(
        fixture,
        std::ffi::OsStr::new(name),
    );
    git(
        fixture,
        repo.as_path(),
        &["config", "rerere.enabled", "true"],
    );
    std::fs::write(repo.join("a.txt"), "base\n").expect("tracked file");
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
    std::fs::write(repo.join("a.txt"), "side\n").expect("side edit");
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=side"],
    );
    git(fixture, repo.as_path(), &["checkout", "--quiet", "main"]);
    std::fs::write(repo.join("a.txt"), "main\n").expect("main edit");
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=main"],
    );
    return repo;
}

/// A conflicted merge committed through the service leaves `MERGE_RR` as real Git leaves it.
#[test]
fn a_concluded_merge_leaves_the_rerere_cache_as_native_git_does() {
    let fixture: Fixture = fixture("landing-merge-rr");
    let name: String = format!("landing-merge-rr-{}", std::process::id());
    let mut service: Running = start(&fixture, name.as_str());
    let repo: PathBuf = conflicted_merge_with_rerere(&fixture, "merge-rr");
    attempt(&fixture, repo.as_path(), &["merge", "side"]);
    assert!(
        repo.join(".git/MERGE_RR").exists(),
        "the conflicted merge wrote MERGE_RR: {}",
        std::fs::read_to_string(repo.join(".git/MERGE_RR")).unwrap_or_default()
    );
    std::fs::write(repo.join("a.txt"), "resolved\n").expect("resolution");
    git(&fixture, repo.as_path(), &["add", "--", "a.txt"]);
    let line: Case = Case {
        index_commit: true,
        ..case("conclude the merge", &["commit", "--no-edit"])
    };
    let (native, served) = compare(&fixture, repo.as_path(), name.as_str(), &line);
    let _killed = service.kill();
    // What: dropping the handle runs the service's own end, which kills each of its children and reaps it.
    // Why:  a wait on the handle here would wait with no end on children this file cannot reach; the handle's own end
    //       runs at this point either way, and `binary_service_commit_tests.rs` holds the one ledger line for that wait.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // service.close();   // the handle's own end: kill and reap every child it started
    // ```
    drop(service);
    assert_eq!(native.code, Some(0), "{}", native.output);
    assert_eq!(
        served
            .left
            .iter()
            .find(|(label, _)| {
                return label == "state MERGE_RR";
            })
            .map(|(_, value)| {
                return value.as_str();
            }),
        native
            .left
            .iter()
            .find(|(label, _)| {
                return label == "state MERGE_RR";
            })
            .map(|(_, value)| {
                return value.as_str();
            }),
        "MERGE_RR after the commit"
    );
}

/// The bytes of a file,
/// or the text that says it is absent.
fn bytes_of(path: &Path) -> String {
    let Ok(bytes) = std::fs::read(path) else {
        return String::from("(absent)");
    };
    return format!("{bytes:?}");
}

/// A merge whose one conflicted file the wrapper's own pass resolves,
/// finished inside the merge command,
/// leaves `MERGE_RR` as real Git leaves the same conclusion.
#[test]
fn a_merge_the_wrapper_finishes_itself_leaves_the_rerere_cache_as_native_git_does() {
    let fixture: Fixture = fixture("word-merge-rr");
    let repo: PathBuf = super::word_merge::prepared(
        &fixture,
        super::word_merge::Stop::Merge,
        &[super::word_merge::ADJACENT],
    );
    git(
        &fixture,
        repo.as_path(),
        &["config", "rerere.enabled", "true"],
    );
    let native: PathBuf =
        super::service_landing_support::copy_beside(&fixture, repo.as_path(), "native");
    // Real Git stops on the same input, and the person settles the file the way the pass does.
    attempt(&fixture, native.as_path(), &["merge", "--no-edit", "topic"]);
    let resolved: PathBuf = native.join(super::word_merge::tracked(super::word_merge::ADJACENT));
    std::fs::write(
        resolved.as_path(),
        super::word_merge::corpus(super::word_merge::ADJACENT, "word.out"),
    )
    .expect("the settled file");
    let merged: String = super::word_merge::tracked(super::word_merge::ADJACENT);
    git(&fixture, native.as_path(), &["add", "--", merged.as_str()]);
    let committed = {
        let mut command: Command = direct(&fixture);
        command
            .current_dir(native.as_path())
            .args(["commit", "--no-edit", "--cleanup=whitespace"])
            .env("GIT_EDITOR", "true");
        // What: the bound the command's own line states, read from that line.
        // Why:  the wait keeps the figure the line already carries (`timeout --signal=KILL 600`).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const bound = lineBoundOf(command).kept;
        // ```
        let bound: Duration = line_bound_of(&command).kept;
        output_of_within_bound(&mut command, bound).expect("native Git starts")
    };
    assert!(
        committed.status.success(),
        "{}",
        String::from_utf8_lossy(committed.stderr.as_slice())
    );
    let wrapped: crate::support_observation::Observed =
        crate::support_running_a_command_and_reading_the_answer::run_wrapped(
            &fixture,
            repo.as_path(),
            &["merge", "--no-edit", "topic"],
        );
    assert_eq!(
        wrapped.code,
        Some(0),
        "{}",
        crate::support_running_a_command_and_reading_the_answer::stderr_of(&wrapped)
    );
    let expected: String = bytes_of(native.join(".git/MERGE_RR").as_path());
    let found: String = bytes_of(repo.join(".git/MERGE_RR").as_path());
    remove_settled_with(&fixture, &[native.as_path(), repo.as_path()]);
    assert_eq!(
        found, expected,
        "MERGE_RR after the wrapper finished the merge"
    );
}

/// Remove a fixture and the copies made inside it.
fn remove_settled_with(
    fixture: &Fixture,
    copies: &[&Path],
) {
    for copy in copies {
        let _ = std::fs::remove_dir_all(copy);
    }
    super::commit::remove_settled(fixture);
}

/// The rerere cache a merge the wrapper finishes itself leaves in a linked worktree:
/// no entry may name a conflict the merge no longer has,
/// which is the state the `/var/home/user/temp/agent/pi-runs` report found in
/// `.git/worktrees/<name>/MERGE_RR`.
#[test]
fn a_merge_finished_in_a_linked_worktree_leaves_no_conflict_entry_behind() {
    let fixture: Fixture = fixture("word-merge-rr-linked");
    let repo: PathBuf = super::word_merge::prepared(
        &fixture,
        super::word_merge::Stop::Merge,
        &[super::word_merge::ADJACENT],
    );
    git(
        &fixture,
        repo.as_path(),
        &["config", "rerere.enabled", "true"],
    );
    let linked: PathBuf = fixture.root.join("linked");
    git(
        &fixture,
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "merged",
            linked.to_str().expect("UTF-8 path"),
            "main",
        ],
    );
    let wrapped: crate::support_observation::Observed =
        crate::support_running_a_command_and_reading_the_answer::run_wrapped(
            &fixture,
            linked.as_path(),
            &["merge", "--no-edit", "topic"],
        );
    let said: String = crate::support_running_a_command_and_reading_the_answer::stderr_of(&wrapped);
    let git_dir: String = {
        let answer: std::process::Output = native_git_within(
            &fixture,
            linked.as_path(),
            &["rev-parse", "--absolute-git-dir"],
            NATIVE_GIT_BOUND_SECONDS,
        );
        String::from_utf8_lossy(answer.stdout.as_slice())
            .trim()
            .to_string()
    };
    let left: String = bytes_of(Path::new(git_dir.as_str()).join("MERGE_RR").as_path());
    let _ = std::fs::remove_dir_all(&linked);
    super::commit::remove_settled(&fixture);
    assert_eq!(wrapped.code, Some(0), "{said}");
    assert!(
        left == "(absent)" || left == "[]",
        "no conflict entry may survive the merge: {left} (in {git_dir}, {said})"
    );
}

/// Where rerere is off,
/// nothing writes `MERGE_RR` at all:
/// not the `git merge` that stopped,
/// and not the finish the wrapper runs after its second pass,
/// in a linked worktree as in the main one.
/// A cache left there would be the wrapper's own,
/// because native Git writes none:
/// measured with Git 2.56.0 on a conflicted merge:
/// `MERGE_RR` is absent with
/// `rerere.enabled` false and holds one entry per conflicted path with it true.
#[test]
fn a_merge_finished_in_a_linked_worktree_writes_no_rerere_cache_where_rerere_is_off() {
    let fixture: Fixture = fixture("word-merge-rr-off");
    let repo: PathBuf = super::word_merge::prepared(
        &fixture,
        super::word_merge::Stop::Merge,
        &[super::word_merge::ADJACENT],
    );
    let enabled: String = String::from_utf8_lossy(
        native_git_within(
            &fixture,
            repo.as_path(),
            &["config", "--get", "rerere.enabled"],
            NATIVE_GIT_BOUND_SECONDS,
        )
        .stdout
        .as_slice(),
    )
    .trim()
    .to_string();
    assert_eq!(enabled, "", "the fixture must not enable rerere");
    let linked: PathBuf = fixture.root.join("linked");
    git(
        &fixture,
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "merged",
            linked.to_str().expect("UTF-8 path"),
            "main",
        ],
    );
    let wrapped: crate::support_observation::Observed =
        crate::support_running_a_command_and_reading_the_answer::run_wrapped(
            &fixture,
            linked.as_path(),
            &["merge", "--no-edit", "topic"],
        );
    let said: String = crate::support_running_a_command_and_reading_the_answer::stderr_of(&wrapped);
    let git_dir: String = {
        let answer: std::process::Output = native_git_within(
            &fixture,
            linked.as_path(),
            &["rev-parse", "--absolute-git-dir"],
            NATIVE_GIT_BOUND_SECONDS,
        );
        String::from_utf8_lossy(answer.stdout.as_slice())
            .trim()
            .to_string()
    };
    let left: String = bytes_of(Path::new(git_dir.as_str()).join("MERGE_RR").as_path());
    let _ = std::fs::remove_dir_all(&linked);
    super::commit::remove_settled(&fixture);
    assert_eq!(wrapped.code, Some(0), "{said}");
    assert_eq!(
        left, "(absent)",
        "no rerere cache may be written where rerere is off (in {git_dir}, {said})"
    );
}
