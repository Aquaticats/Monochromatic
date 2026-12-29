//! What:
//!  What the built executable does with an ordinary worktree removal:
//!  it answers while the files stand under the hidden sibling name,
//!  the commit service deletes them once it goes on,
//!  an add at the freed path works at once,
//!  a kill after the rename is finished by the next command,
//!  and the calls the command makes do not grow with the files of the tree.
//! Why:
//!  The ordinary removal used to unlink every entry before answering;
//!  the page on where its seconds go measures that wait as 1.31 to 1.42 times `rm --recursive`
//!  (`doc/planning/where-the-seconds-of-an-ordinary-worktree-removal-go-2026-12-29.md`).
//!  So the command must answer after one rename and the service must finish the deletion later.

use super::support::{
    give_service_environment,
    wrapped,
    wrapper_first_path,
};
use crate::support_fixture_directories::{
    fixture,
    remove,
};
use crate::support_fixture_service::Fixture;
use crate::support_observation::{
    Observed,
    observe_without_waiting_for_the_after_commit_work,
};
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    repository,
    run_wrapped,
};
use crate::support_program_names_and_time_bound::TIME_BOUND_SECONDS;
use super::strace::{
    strace_available_or_acknowledged,
    strace_program,
};
use git_policy_cli::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leaves_a_subvolume_for_the_service::DELETING_PREFIX;
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::stopping_the_program_at_a_named_step_for_tests::phase_markers_for_crash_tests::PHASE_SIGNAL_VARIABLE;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::age;
use std::ffi::OsStr;
use std::path::{
    Path,
    PathBuf,
};
use std::process::Command;
use std::time::{
    Duration,
    Instant,
};

/// How long a control waits for a phase marker or a completed deletion.
const WAIT: Duration = Duration::from_secs(30);

/// The pause between two looks of one wait.
const PAUSE: Duration = Duration::from_millis(20);

/// What:
///  A repository with one tracked file and an ordinary linked worktree `../topic`.
/// Why:
///  The ordinary worktree is the subject of every control here.
fn a_plain_worktree(
    fixture: &Fixture,
) -> (PathBuf, PathBuf) {
    let repo: PathBuf = repository(fixture, OsStr::new("repo"));
    std::fs::write(repo.join("tracked.txt"), b"tracked\n").expect("a tracked file");
    std::fs::write(repo.join(".gitignore"), b"ignored/\n").expect("an ignore rule");
    git(
        fixture,
        repo.as_path(),
        &["add", "--", "tracked.txt", ".gitignore"],
    );
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=tracked"],
    );
    git(
        fixture,
        repo.as_path(),
        &["worktree", "add", "--quiet", "-b", "topic", "../topic"],
    );
    let linked: PathBuf = fixture.root.join("topic");
    age(linked.join("tracked.txt").as_path());
    age(linked.join(".gitignore").as_path());
    git(
        fixture,
        linked.as_path(),
        &["update-index", "--refresh"],
    );
    return (repo, linked);
}

/// Wait,
/// bounded,
/// until `file` exists.
fn wait_for_file(file: &Path) {
    let began: Instant = Instant::now();
    while !file.exists() {
        assert!(
            began.elapsed() < WAIT,
            "{} was not written within {WAIT:?}",
            file.display()
        );
        std::thread::sleep(PAUSE);
    }
}

/// Wait,
/// bounded,
/// until no entry named with `DELETING_PREFIX` stands in `parent`.
fn wait_for_hidden_gone(parent: &Path) {
    let began: Instant = Instant::now();
    loop {
        let hidden: Vec<PathBuf> = hidden_in(parent);
        if hidden.is_empty() {
            return;
        }
        assert!(
            began.elapsed() < WAIT,
            "the hidden folders stayed within {WAIT:?}: {hidden:?}"
        );
        std::thread::sleep(PAUSE);
    }
}

/// The hidden sibling folders of one worktree parent.
fn hidden_in(parent: &Path) -> Vec<PathBuf> {
    let mut hidden: Vec<PathBuf> = Vec::new();
    let Ok(listing) = std::fs::read_dir(parent) else {
        return hidden;
    };
    for entry in listing.flatten() {
        let name: String = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with(DELETING_PREFIX) {
            hidden.push(entry.path());
        }
    }
    hidden.sort();
    return hidden;
}

/// The porcelain worktree list of `repo`.
fn worktree_list(
    fixture: &Fixture,
    repo: &Path,
) -> String {
    let output = git(
        fixture,
        repo,
        &["worktree", "list", "--porcelain"],
    );
    return String::from_utf8_lossy(&output.stdout).into_owned();
}

/// The command answers with the files still under the hidden name,
/// an add at the freed path works at once,
/// and the held service deletes the files once the control lets it go on.
#[test]
fn a_plain_removal_answers_while_the_service_is_held_and_an_add_reuses_the_path() {
    let fixture: Fixture = fixture("plain-hand-over-answers-first");
    let (repo, linked) = a_plain_worktree(&fixture);
    let markers: PathBuf = fixture.root.join("markers");
    std::fs::create_dir(markers.as_path()).expect("the markers folder");
    give_service_environment(
        &fixture,
        PHASE_SIGNAL_VARIABLE,
        format!(
            "plain-removal-deleting:pause:{}",
            markers.display()
        )
        .as_str(),
    );
    let removed: Observed = observe_without_waiting_for_the_after_commit_work(
        wrapped(&fixture)
            .current_dir(repo.as_path())
            .args(["worktree", "remove", "../topic"]),
        b"",
    );
    assert_eq!(
        removed.code,
        Some(0),
        "the removal answers: {}",
        String::from_utf8_lossy(removed.stderr.as_slice())
    );
    wait_for_file(markers.join("plain-removal-deleting.reached").as_path());
    assert!(
        !linked.exists(),
        "the person's path is free at the answer"
    );
    let hidden: Vec<PathBuf> = hidden_in(fixture.root.as_path());
    assert_eq!(
        hidden.len(),
        1,
        "the files stand under one hidden sibling name: {hidden:?}"
    );
    assert!(
        hidden[0].join("tracked.txt").is_file(),
        "the held service has not deleted the files yet"
    );
    assert!(
        !worktree_list(&fixture, repo.as_path()).contains(linked.display().to_string().as_str()),
        "git worktree list no longer names it"
    );
    let added: Observed = observe_without_waiting_for_the_after_commit_work(
        wrapped(&fixture)
            .current_dir(repo.as_path())
            .args(["worktree", "add", "--quiet", "-b", "again", "../topic"]),
        b"",
    );
    assert_eq!(
        added.code,
        Some(0),
        "an add at the same path works at once: {}",
        String::from_utf8_lossy(added.stderr.as_slice())
    );
    assert!(
        linked.join("tracked.txt").is_file(),
        "the new worktree stands at the freed path"
    );
    std::fs::write(markers.join("plain-removal-deleting.release").as_path(), b"")
        .expect("let the service go on");
    wait_for_hidden_gone(fixture.root.as_path());
    remove(&fixture);
}

/// A kill of the command after the rename leaves the folder hidden and the registration standing,
/// and the next command finishes the registration and the service deletes the folder.
#[test]
fn a_kill_after_the_plain_removals_rename_is_finished_by_the_next_command() {
    let fixture: Fixture = fixture("plain-hand-over-kill-built");
    let (repo, linked) = a_plain_worktree(&fixture);
    let markers: PathBuf = fixture.root.join("markers");
    std::fs::create_dir(markers.as_path()).expect("the markers folder");
    let killed: Observed = observe_without_waiting_for_the_after_commit_work(
        wrapped(&fixture)
            .current_dir(repo.as_path())
            .env(
                PHASE_SIGNAL_VARIABLE,
                format!(
                    "plain-removal-renamed:kill:{}",
                    markers.display()
                ),
            )
            .args(["worktree", "remove", "../topic"]),
        b"",
    );
    assert_ne!(
        killed.code,
        Some(0),
        "the command was killed: {}",
        String::from_utf8_lossy(killed.stderr.as_slice())
    );
    assert!(!linked.exists(), "the rename took the path out of the way");
    let hidden: Vec<PathBuf> = hidden_in(fixture.root.as_path());
    assert_eq!(hidden.len(), 1, "the files stand hidden: {hidden:?}");
    assert!(
        hidden[0].join("tracked.txt").is_file(),
        "nothing was deleted yet"
    );
    assert!(
        repo.join(".git/worktrees/topic").is_dir(),
        "the kill left the registration standing"
    );
    let next: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &["status", "--short"],
    );
    assert_eq!(
        next.code,
        Some(0),
        "the next command runs: {}",
        String::from_utf8_lossy(next.stderr.as_slice())
    );
    wait_for_hidden_gone(fixture.root.as_path());
    assert!(
        !repo.join(".git/worktrees/topic").exists(),
        "the next command finished the registration"
    );
    assert!(
        !worktree_list(&fixture, repo.as_path()).contains(linked.display().to_string().as_str()),
        "git worktree list no longer names it"
    );
    remove(&fixture);
}

/// What:
///  One repository of `files` tracked two-byte files and a clean ordinary worktree of it,
///  with a fixture service already serving it.
/// Why:
///  The call count of a removal of two sizes shows whether its calls grow with the files.
fn counted_removal_fixture(
    label: &str,
    files: usize,
) -> (Fixture, PathBuf, PathBuf) {
    let fixture: Fixture = fixture(label);
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    let mut names: Vec<String> = Vec::new();
    for index in 0..files {
        let name: String = format!("file-{index:04}.txt");
        std::fs::write(repo.join(name.as_str()), b"x\n").expect("a tracked file");
        names.push(name);
    }
    let mut arguments: Vec<&str> = vec!["add", "--"];
    for name in &names {
        arguments.push(name.as_str());
    }
    git(&fixture, repo.as_path(), arguments.as_slice());
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=files"],
    );
    git(
        &fixture,
        repo.as_path(),
        &["worktree", "add", "--quiet", "-b", "topic", "../topic"],
    );
    let linked: PathBuf = fixture.root.join("topic");
    for name in &names {
        age(linked.join(name.as_str()).as_path());
    }
    git(
        &fixture,
        linked.as_path(),
        &["update-index", "--refresh"],
    );
    return (fixture, repo, linked);
}

/// Count the `unlinkat` calls the wrapped removal makes,
/// traced around the command alone.
fn unlinkat_calls_of_removal(
    fixture: &Fixture,
    repo: &Path,
    label: &str,
) -> usize {
    let trace: PathBuf = fixture.root.join(format!("{label}-unlinkat.trace"));
    let mut command: Command = crate::support::bounded_for(
        fixture,
        strace_program().expect("strace is installed").as_path(),
        wrapper_first_path(fixture).as_os_str(),
        TIME_BOUND_SECONDS,
    );
    command
        .arg("--follow-forks")
        .arg("--quiet")
        .arg("--quiet")
        .arg(format!("--output={}", trace.display()))
        .arg("--trace=unlinkat")
        .arg(fixture.root.join("bin/git"))
        .args(["worktree", "remove", "../topic"])
        .current_dir(repo);
    let observed: Observed =
        observe_without_waiting_for_the_after_commit_work(&mut command, b"");
    assert_eq!(
        observed.code,
        Some(0),
        "the traced removal runs: {}",
        String::from_utf8_lossy(observed.stderr.as_slice())
    );
    let traced: String =
        std::fs::read_to_string(trace.as_path()).expect("the tracer's own log");
    return traced
        .lines()
        .filter(|line| return line.contains("unlinkat("))
        .count();
}

/// The command's `unlinkat` calls do not grow with the files of the worktree.
#[test]
fn a_plain_removals_unlink_calls_do_not_grow_with_the_files_of_the_tree() {
    let label: &str = "plain-removal-calls-not-per-file";
    if !strace_available_or_acknowledged(label) {
        return;
    }
    let (small, small_repo, _small_linked) =
        counted_removal_fixture("plain-removal-calls-small", 8);
    let small_calls: usize =
        unlinkat_calls_of_removal(&small, small_repo.as_path(), "small");
    remove(&small);
    let (large, large_repo, _large_linked) =
        counted_removal_fixture("plain-removal-calls-large", 48);
    let large_calls: usize =
        unlinkat_calls_of_removal(&large, large_repo.as_path(), "large");
    remove(&large);
    assert_eq!(
        large_calls, small_calls,
        "the removal's unlinkat calls grew from {small_calls} for 8 files to {large_calls} for 48 files, \
         so the command still deletes one entry per file"
    );
}
