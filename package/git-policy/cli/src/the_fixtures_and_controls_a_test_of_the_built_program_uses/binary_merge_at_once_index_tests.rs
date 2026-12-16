//! What:
//!  Two `git merge` commands run at once in one checkout through the built executable,
//!  through the real Git step that moves the checkout,
//!  and what the index holds after both end.
//! Why:
//!  Issue 6983:
//!  two merges that arrive together both exited 0,
//!  the branch and the files on disk held both merges,
//!  and the index lacked every file one of them brought,
//!  so the next commit would have deleted them.
//!  One merge installs in a worktree at a time;
//!  a merge that waits for the other and lands after it leaves an index equal to the branch,
//!  and a merge that meets the other at its bound is saved and the next command lands it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const first = holdTheMergeAtItsCheckoutWrite(); const second = run(['merge','--no-ff','--message=...','two']);
//! release(first); expect(await first).toExit(0); expect(await second).toExit(0);
//! expect(await writeTree(repo)).toEqual(await headTree(repo));
//! ```

use super::commit::{
    git_text,
    remove_settled,
    wrapped_commit,
};
use super::merge_isolation::records_in;
use crate::support_fixture_directories::fixture;
use crate::support_fixture_service::Fixture;
use crate::support_observation::{
    Observed,
    observe,
};
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    repository,
};
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::stopping_the_program_at_a_named_step_for_tests::phase_markers_for_crash_tests::PHASE_SIGNAL_VARIABLE;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use std::ffi::OsStr;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Child,
    Command,
    Stdio,
};
use std::time::{
    Duration,
    Instant,
};

/// How long a control waits for a marker or a merge's end.
pub(super) const MARKER_PATIENCE: Duration = Duration::from_secs(120);

/// How often a control looks for a marker or a wait notice.
const INSPECT_POLL: Duration = Duration::from_millis(20);

/// How many files each branch adds, as in the issue's reproduction.
const FILES_PER_BRANCH: usize = 8;

/// The branches each control merges, one after the other.
const BRANCHES: [&str; 2] = ["one", "two"];

/// The test-only switch that shortens the install wait for the save control.
pub(super) const INSTALL_CEILING_VARIABLE: &str = "CLI_GIT_TEST_ONLY_MERGE_INSTALL_CEILING_MS";

/// The ceiling the save control gives that wait, in whole milliseconds.
pub(super) const INSTALL_CEILING_MILLIS: &str = "1200";

/// The wait notice the installing merge's waiter prints when it starts waiting.
const WAITING_FOR_THE_INSTALL: &str = "still waiting for the merge that is installing";

/// A Git reference-transaction hook that stops a merge's branch update after its checkout write,
/// until the control releases the tag it was started with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (phase === 'prepared' && input.includes('refs/heads/main')) { write(tag + '.reached'); while (!exists(tag + '.release')) sleep(50); }
/// ```
const REFERENCE_TRANSACTION_HOOK: &str = r#"#!/bin/sh
input=$(cat)
if [ "$1" = "prepared" ]; then
  case "$input" in
    *refs/heads/main*|*" HEAD"*)
      if [ -n "$HOOK_TAG" ] && [ -n "$HOOK_MARKERS" ]; then
        : > "$HOOK_MARKERS/$HOOK_TAG.reached"
        while [ ! -e "$HOOK_MARKERS/$HOOK_TAG.release" ]; do sleep 0.05; done
      fi
      ;;
  esac
fi
exit 0
"#;

/// What:
///  A repository whose branches `one` and `two` each add eight files of their own.
/// Why:
///  The issue's reproduction has this shape:
///  the merges touch no shared path,
///  so both merge trees hold both folders and the only question is what the index keeps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// base('base.txt'); for (const branch of ['one','two']) { branchAddsEightFiles(branch); }
/// ```
pub(super) fn two_branches(
    fixture: &Fixture,
    name: &str,
) -> PathBuf {
    let repo: PathBuf = repository(fixture, OsStr::new(name));
    std::fs::write(repo.join("base.txt"), b"base\n").expect("base.txt");
    git(fixture, repo.as_path(), &["add", "--", "base.txt"]);
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    for branch in BRANCHES {
        git(
            fixture,
            repo.as_path(),
            &["switch", "--quiet", "--create", branch],
        );
        std::fs::create_dir(repo.join(branch)).expect("the branch's folder");
        for number in 1..=FILES_PER_BRANCH {
            std::fs::write(
                repo.join(branch).join(format!("file-{number}.txt")),
                format!("{branch} {number}\n"),
            )
            .expect("a file of the branch");
        }
        git(fixture, repo.as_path(), &["add", "--all"]);
        let message: String = format!("--message=add {branch}");
        git(
            fixture,
            repo.as_path(),
            &["commit", "--quiet", message.as_str()],
        );
        git(fixture, repo.as_path(), &["switch", "--quiet", "main"]);
    }
    return repo;
}

/// Install the reference-transaction hook in a fixture repository.
fn write_merge_hook(repo: &Path) {
    let hooks: PathBuf = repo.join(".git/hooks");
    std::fs::create_dir_all(hooks.as_path()).expect("the hooks folder");
    executable(
        hooks.join("reference-transaction").as_path(),
        REFERENCE_TRANSACTION_HOOK.as_bytes(),
    );
}

/// Start a wrapped command whose two streams go to two files,
/// so a control can see a wait notice while the command still runs.
pub(super) fn spawn_to_logs(
    command: &mut Command,
    stdout_log: &Path,
    stderr_log: &Path,
) -> Child {
    let stdout = std::fs::File::create(stdout_log).expect("the stdout log");
    let stderr = std::fs::File::create(stderr_log).expect("the stderr log");
    command
        .stdin(Stdio::null())
        .stdout(Stdio::from(stdout))
        .stderr(Stdio::from(stderr));
    return spawn_owned(command).expect("the merge starts");
}

/// The bytes of a log,
/// or empty when the command wrote none.
pub(super) fn log_text(path: &Path) -> String {
    return std::fs::read_to_string(path).unwrap_or_default();
}

/// Wait until `path` exists,
/// failing after `MARKER_PATIENCE` with `what`.
pub(super) fn wait_until_file(
    path: &Path,
    what: &str,
) {
    let began: Instant = Instant::now();
    while !path.exists() {
        assert!(
            began.elapsed() < MARKER_PATIENCE,
            "{what} did not happen within {:?}",
            MARKER_PATIENCE
        );
        std::thread::sleep(INSPECT_POLL);
    }
}

/// Wait until `file` exists or `log` holds `text`,
/// which is how a control tells the old race from a merge waiting at the install mark.
fn wait_until_file_or_log_text(
    file: &Path,
    log: &Path,
    text: &str,
    what: &str,
) {
    let began: Instant = Instant::now();
    while !file.exists() && !log_text(log).contains(text) {
        assert!(
            began.elapsed() < MARKER_PATIENCE,
            "{what} did not happen within {:?}",
            MARKER_PATIENCE
        );
        std::thread::sleep(INSPECT_POLL);
    }
}

/// Let the hook of `tag` continue.
fn release(
    markers: &Path,
    tag: &str,
) {
    std::fs::write(markers.join(format!("{tag}.release")), b"").expect("the release");
}

/// Wait for one merge to end,
/// assert its status 0,
/// and answer its standard error.
pub(super) fn finish_merge(
    child: Child,
    stderr_log: &Path,
    which: &str,
) -> String {
    let status = wait_within(child, MARKER_PATIENCE).expect("the merge ends");
    let said: String = log_text(stderr_log);
    assert_eq!(status.code(), Some(0), "{which} exits 0: {said}");
    return said;
}

/// The files of the two branches and `base.txt`,
/// each one path the merge left in the checkout.
pub(super) fn both_folders_are_present(repo: &Path) {
    assert!(repo.join("base.txt").exists(), "base.txt is there");
    for branch in BRANCHES {
        for number in 1..=FILES_PER_BRANCH {
            assert!(
                repo.join(branch)
                    .join(format!("file-{number}.txt"))
                    .exists(),
                "{branch}/file-{number}.txt is in the checkout"
            );
        }
    }
}

/// The worktree's install mark,
/// the one file no command may leave behind.
pub(super) fn installing_mark(repo: &Path) -> PathBuf {
    return repo
        .join(".git/monochromatic-git-policy-cli-merges")
        .join(".installing");
}

/// What:
///  Two merges at once whose real Git checkout updates overlap leave an index equal to `HEAD`,
///  both branches in the checkout,
///  and no record or install mark behind.
/// Why:
///  This is issue 6983's control:
///  without the install mark the second `git merge --ff-only` writes its index after the first moved the branch,
///  its retry leaves one branch's files staged as deleted,
///  and `git write-tree` differs from `HEAD^{tree}`;
///  with the mark the second waits for the first and recomputes on the branch it left.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const first = mergeHeldAtCheckoutWrite('one'); const second = run(['merge','--no-ff','--message=test: merge two','two']);
/// waitForHookOrWaitNotice(); releaseFirst(); waitForSecondHook(); releaseSecond();
/// expect(await writeTree(repo)).toEqual(await headTree(repo)); expect(await status()).toEqual('');
/// ```
#[test]
fn two_merges_at_once_leave_an_index_equal_to_the_branch() {
    let fixture: Fixture = fixture("merge-at-once-index");
    let repo: PathBuf = two_branches(&fixture, "repo");
    write_merge_hook(repo.as_path());
    let markers: PathBuf = fixture.root.join("markers");
    std::fs::create_dir(markers.as_path()).expect("the markers folder");
    let first_err: PathBuf = markers.join("first.stderr.log");
    let first_out: PathBuf = markers.join("first.stdout.log");
    let second_err: PathBuf = markers.join("second.stderr.log");
    let second_out: PathBuf = markers.join("second.stdout.log");
    let mut first: Command = wrapped_commit(
        &fixture,
        repo.as_path(),
        &["merge", "--no-ff", "--message=test: merge one", "one"],
    );
    first
        .env("HOOK_TAG", "first")
        .env("HOOK_MARKERS", markers.as_os_str());
    let first_child: Child = spawn_to_logs(&mut first, first_out.as_path(), first_err.as_path());
    wait_until_file(
        markers.join("first.reached").as_path(),
        "the first merge's checkout write",
    );
    let mut second: Command = wrapped_commit(
        &fixture,
        repo.as_path(),
        &["merge", "--no-ff", "--message=test: merge two", "two"],
    );
    second
        .env("HOOK_TAG", "second")
        .env("HOOK_MARKERS", markers.as_os_str());
    let second_child: Child =
        spawn_to_logs(&mut second, second_out.as_path(), second_err.as_path());
    wait_until_file_or_log_text(
        markers.join("second.reached").as_path(),
        second_err.as_path(),
        WAITING_FOR_THE_INSTALL,
        "the second merge's checkout write or wait notice",
    );
    release(markers.as_path(), "first");
    let first_said: String = finish_merge(first_child, first_err.as_path(), "the first merge");
    assert!(
        first_said.is_empty() || !first_said.contains("error"),
        "the first merge reported no error: {first_said}"
    );
    wait_until_file(
        markers.join("second.reached").as_path(),
        "the second merge's checkout write",
    );
    release(markers.as_path(), "second");
    let _second_said: String = finish_merge(second_child, second_err.as_path(), "the second merge");
    let index_tree: String = git_text(&fixture, repo.as_path(), &["write-tree"])
        .trim()
        .to_owned();
    let head_tree: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD^{tree}"])
        .trim()
        .to_owned();
    let status: String = git_text(
        &fixture,
        repo.as_path(),
        &["--no-optional-locks", "status", "--porcelain=v1"],
    );
    assert_eq!(
        index_tree, head_tree,
        "the index equals the branch; status was {status:?}"
    );
    assert_eq!(status, "", "the checkout is clean: {status}");
    assert_eq!(
        git_text(
            &fixture,
            repo.as_path(),
            &["rev-list", "--merges", "--count", "HEAD"]
        )
        .trim(),
        "2",
        "both merges are in the branch"
    );
    both_folders_are_present(repo.as_path());
    assert!(
        !installing_mark(repo.as_path()).exists(),
        "the install mark went with the merges"
    );
    let records: PathBuf = repo.join(".git/monochromatic-git-policy-cli-merges");
    assert_eq!(
        records_in(records.as_path()),
        Vec::<PathBuf>::new(),
        "no merge record is left"
    );
    remove_settled(&fixture);
}
