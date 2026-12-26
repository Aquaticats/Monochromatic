//! What:
//!  A fetch that moves the checked-out branch,
//!  a lock that holds its update,
//!  the measurement of the split pull,
//!  and an empty dead lock.
//! Why:
//!  The pull controls are split by what they cover so each file stays inside the package's code-line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // pull_isolation split by part.
//! ```

use super::super::commit::{
    git_text,
    remove_settled,
    wrapped_commit,
};
use super::super::dead_index_lock::run_in_the_first_process_namespace;
use super::super::held_lock_support::{
    Ended,
    run_acting_on_line,
};
use super::super::merge_isolation::{
    copy_of,
    diverged,
};
use super::{
    diverged_with_remote,
    run,
};
use crate::support_fixture_directories::fixture;
use crate::support_fixture_service::Fixture;
use crate::support_observation::{
    Observed,
    observe,
    without_wait_notices,
};
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    repository,
};
use std::path::{
    Path,
    PathBuf,
};

/// A repository whose `main` is one commit behind a bare remote and whose fetch refspec updates the branches,
/// so a fetch moves the checked-out branch.
pub(super) fn behind_with_mirror_refspec(fixture: &Fixture) -> PathBuf {
    let repo: PathBuf = repository(fixture, std::ffi::OsStr::new("repo"));
    let remote: PathBuf = fixture.root.join("remote.git");
    git(
        fixture,
        fixture.root.as_path(),
        &[
            "init",
            "--quiet",
            "--bare",
            "--initial-branch=main",
            "remote.git",
        ],
    );
    git(
        fixture,
        repo.as_path(),
        &["remote", "add", "origin", remote.to_str().expect("UTF-8")],
    );
    std::fs::write(repo.join("f.txt"), b"one\n").expect("file");
    git(fixture, repo.as_path(), &["add", "--", "f.txt"]);
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=one"],
    );
    std::fs::write(repo.join("f.txt"), b"two\n").expect("file");
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=two"],
    );
    git(
        fixture,
        repo.as_path(),
        &["push", "--quiet", "origin", "main"],
    );
    git(
        fixture,
        repo.as_path(),
        &["reset", "--quiet", "--hard", "HEAD~1"],
    );
    git(
        fixture,
        repo.as_path(),
        &[
            "config",
            "remote.origin.fetch",
            "+refs/heads/*:refs/heads/*",
        ],
    );
    git(
        fixture,
        repo.as_path(),
        &["config", "branch.main.remote", "origin"],
    );
    git(
        fixture,
        repo.as_path(),
        &["config", "branch.main.merge", "refs/heads/main"],
    );
    return repo;
}

/// A fetch that moves the checked-out branch takes the working tree along,
/// then the pull merges,
/// as in native Git.
#[test]
fn a_fetch_that_moves_the_checked_out_branch_updates_the_working_tree_as_native_git_does() {
    let fixture: Fixture = fixture("pull-moved-head");
    let repo: PathBuf = behind_with_mirror_refspec(&fixture);
    let clean: PathBuf = copy_of(&fixture, repo.as_path(), "clean");
    let arguments: [&str; 3] = ["pull", "--no-rebase", "--no-edit"];
    let theirs: Observed = native(&fixture, clean.as_path(), &arguments);
    let ours: Observed = run(&fixture, repo.as_path(), &arguments);
    assert_eq!(
        (ours.code, theirs.code),
        (Some(0), Some(0)),
        "{}",
        String::from_utf8_lossy(&ours.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&ours.stdout),
        String::from_utf8_lossy(&theirs.stdout),
        "output"
    );
    assert_eq!(
        String::from_utf8_lossy(&ours.stderr),
        String::from_utf8_lossy(&theirs.stderr),
        "diagnostics"
    );
    assert_eq!(
        std::fs::read_to_string(repo.join("f.txt")).expect("file"),
        "two\n",
        "the working tree followed the fetch"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["status", "--porcelain=v1"]),
        "",
        "nothing is left modified"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]),
        git_text(&fixture, clean.as_path(), &["rev-parse", "HEAD"])
    );
    remove_settled(&fixture);
}

/// A fetch that moves the checked-out branch while another program holds `index.lock`:
/// the pull says what it waits for and takes the working tree along when the lock is gone,
/// where native Git's `read-tree` step would have died on the lock.
#[test]
fn a_pull_whose_fetch_moved_the_branch_waits_for_a_held_index_lock() {
    let fixture: Fixture = fixture("pull-moved-head-lock");
    let repo: PathBuf = behind_with_mirror_refspec(&fixture);
    let lock: PathBuf = repo.join(".git/index.lock");
    // Content in the lock keeps it: an empty one that nothing holds is removed without a wait.
    std::fs::write(&lock, b"an index").expect("another program holds the lock");
    let mut command = wrapped_commit(
        &fixture,
        repo.as_path(),
        &["pull", "--no-rebase", "--no-edit"],
    );
    command.env("CLI_GIT_WAIT_NOTICE_SECONDS", "1");
    let ended: Ended = run_acting_on_line(&mut command, "waits for the index lock", &mut || {
        std::fs::remove_file(&lock).expect("the other program lets go");
    });
    assert_eq!(ended.code, Some(0), "{}", ended.stderr);
    assert_eq!(
        std::fs::read_to_string(repo.join("f.txt")).expect("file"),
        "two\n",
        "the working tree followed the fetch"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["status", "--porcelain=v1"]),
        "",
        "nothing is left modified"
    );
    remove_settled(&fixture);
}

/// The elapsed times of one arm,
/// in milliseconds,
/// sorted.
fn sorted_milliseconds(times: &[std::time::Duration]) -> Vec<u128> {
    let mut milliseconds: Vec<u128> = times.iter().map(std::time::Duration::as_millis).collect();
    milliseconds.sort_unstable();
    return milliseconds;
}

/// A measurement for the handover,
/// not a control:
/// the same pull timed with native Git (twice,
/// so the spread of one arm shows),
///  with the wrapper's split pull,
/// with a pull the wrapper leaves to native Git (`--autostash`) and with the typed merge of the fetched branch,
/// run in turns on fresh copies of one repository,
/// each with a remote of its own,
/// under the load the host has.
///  Once for a pull that merges and once for a pull that fast-forwards.
/// It prints the sorted times;
/// nothing is asserted.
#[test]
#[ignore = "a measurement for the handover, not a control"]
fn measure_the_split_pull_against_native_git() {
    const ROUNDS: usize = 9;
    const ARMS: &[&str] = &[
        "native first",
        "wrapper split",
        "wrapper leaves it to native",
        "native second",
        "wrapper typed merge",
    ];
    for scenario in ["merging", "fast-forwarding"] {
        let fixture: Fixture = fixture(format!("pull-measure-{scenario}").as_str());
        let template: PathBuf = diverged_with_remote(&fixture);
        if scenario == "fast-forwarding" {
            git(
                &fixture,
                template.as_path(),
                &["reset", "--quiet", "--hard", "feature~1"],
            );
        }
        git(
            &fixture,
            template.as_path(),
            &["fetch", "--quiet", "origin"],
        );
        let mut times: Vec<Vec<std::time::Duration>> = vec![Vec::new(); ARMS.len()];
        for round in 0..ROUNDS {
            for arm in 0..ARMS.len() {
                let copy: PathBuf = copy_of(
                    &fixture,
                    template.as_path(),
                    format!("copy-{scenario}-{round}-{arm}").as_str(),
                );
                // Each copy pulls from a remote of its own, because a merge the wrapper completes is pushed and would turn the
                // next copy's pull into a fast-forward.
                let own_remote: PathBuf = copy_of(
                    &fixture,
                    fixture.root.join("remote.git").as_path(),
                    format!("remote-{scenario}-{round}-{arm}.git").as_str(),
                );
                git(
                    &fixture,
                    copy.as_path(),
                    &[
                        "remote",
                        "set-url",
                        "origin",
                        own_remote.to_str().expect("UTF-8"),
                    ],
                );
                let started = std::time::Instant::now();
                let observed: Observed = match arm {
                    0 | 3 => native(
                        &fixture,
                        copy.as_path(),
                        &["pull", "--no-rebase", "--no-edit"],
                    ),
                    1 => observe(
                        &mut wrapped_commit(
                            &fixture,
                            copy.as_path(),
                            &["pull", "--no-rebase", "--no-edit"],
                        ),
                        b"",
                    ),
                    2 => observe(
                        &mut wrapped_commit(
                            &fixture,
                            copy.as_path(),
                            &["pull", "--no-rebase", "--autostash", "--no-edit"],
                        ),
                        b"",
                    ),
                    _ => observe(
                        &mut wrapped_commit(
                            &fixture,
                            copy.as_path(),
                            &["merge", "--no-edit", "origin/main"],
                        ),
                        b"",
                    ),
                };
                times[arm].push(started.elapsed());
                assert_eq!(
                    observed.code,
                    Some(0),
                    "{scenario} arm {arm}: {}",
                    String::from_utf8_lossy(&observed.stderr)
                );
                if round == 0 {
                    eprintln!(
                        "MEASURE {scenario} {} reflog: {}",
                        ARMS[arm],
                        git_text(&fixture, copy.as_path(), &["reflog", "-1", "--format=%gs"])
                    );
                }
            }
        }
        for arm in 0..ARMS.len() {
            eprintln!(
                "MEASURE {scenario} {} {:?}",
                ARMS[arm],
                sorted_milliseconds(times[arm].as_slice())
            );
        }
        remove_settled(&fixture);
    }
}
