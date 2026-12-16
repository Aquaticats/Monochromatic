//! What:
//!  Two `git merge` commands run at once in one checkout through the built executable,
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
//! const first = spawn(['merge','--no-ff','--message=test: merge one','one']);
//! const second = spawn(['merge','--no-ff','--message=test: merge two','two']);
//! expect(await first).toExit(0); expect(await second).toExit(0);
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
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    repository,
};
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::stopping_the_program_at_a_named_step_for_tests::phase_markers_for_crash_tests::PHASE_SIGNAL_VARIABLE;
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

/// How often a control looks for a marker.
const INSPECT_POLL: Duration = Duration::from_millis(20);

/// How many files each branch adds,
/// as in the issue's reproduction.
const FILES_PER_BRANCH: usize = 8;

/// The branches each control merges,
/// one after the other.
const BRANCHES: &[&str] = &["one", "two"];

/// How many rounds the side-by-side control runs.
///  The issue measured a stale index in 4 of 10 rounds on the unguarded program,
///  so twenty rounds leave the old race almost never unseen.
const SIDE_BY_SIDE_ROUNDS: usize = 20;

/// The test-only switch that shortens the install wait for the save control.
pub(super) const INSTALL_CEILING_VARIABLE: &str = "CLI_GIT_TEST_ONLY_MERGE_INSTALL_CEILING_MS";

/// The ceiling the save control gives that wait,
/// in whole milliseconds.
pub(super) const INSTALL_CEILING_MILLIS: &str = "1200";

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

/// Start a wrapped command whose two streams go to two files,
/// so another command may run beside it.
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
fn log_text(path: &Path) -> String {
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

/// A merge held at one phase,
/// with its standard error in a file.
pub(super) struct Held {
    pub(super) child: Option<Child>,
    pub(super) markers: PathBuf,
    pub(super) phase: String,
}

impl Held {
    /// Release the merge and wait for it.
    pub(super) fn release(mut self) -> Option<i32> {
        std::fs::write(self.markers.join(format!("{}.release", self.phase)), b"")
            .expect("the release");
        let child: Child = self.child.take().expect("the held merge");
        return wait_within(child, MARKER_PATIENCE)
            .expect("the held merge ends")
            .code();
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ended = child.kill();
            let _waited = wait_within(child, MARKER_PATIENCE);
        }
    }
}

/// Hold a merge of `feature` at `phase` and answer once it is there.
pub(super) fn hold_the_merge_at(
    fixture: &Fixture,
    repo: &Path,
    phase: &str,
) -> Held {
    let markers: PathBuf = fixture.root.join(format!("markers-{phase}"));
    std::fs::create_dir_all(markers.as_path()).expect("the marker directory");
    let said: PathBuf = fixture.root.join("held.stderr");
    let mut command: Command = wrapped_commit(fixture, repo, &["merge", "--no-edit", "feature"]);
    command
        .env(
            PHASE_SIGNAL_VARIABLE,
            format!("{phase}:pause:{}", markers.display()),
        )
        .stdout(Stdio::null())
        .stderr(Stdio::from(
            std::fs::File::create(said.as_path()).expect("the merge's log"),
        ));
    let child: Child = spawn_owned(&mut command).expect("the merge starts");
    let began: Instant = Instant::now();
    while !markers.join(format!("{phase}.reached")).exists() {
        assert!(
            began.elapsed() < MARKER_PATIENCE,
            "the merge never reached {phase}: {}",
            std::fs::read_to_string(said.as_path()).unwrap_or_default()
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    return Held {
        child: Some(child),
        markers,
        phase: String::from(phase),
    };
}

/// The worktree's install mark,
/// the one file no command may leave behind.
pub(super) fn installing_mark(repo: &Path) -> PathBuf {
    return repo
        .join(".git/monochromatic-git-policy-cli-merges")
        .join(".installing");
}

/// What:
///  Two merges started side by side in one checkout leave an index equal to `HEAD`,
///  both branches in the checkout,
///  and no record or install mark behind,
///  in every one of `SIDE_BY_SIDE_ROUNDS` rounds.
/// Why:
///  This is issue 6983's control:
///  both merges are computed on the same old head;
///  without the install mark their `git merge --ff-only` updates can overlap,
///  the second writes its stale tree after the first moved the branch,
///  its retry treats the difference as the person's staged deletion,
///  and `git write-tree` differs from `HEAD^{tree}`.
///  With the mark one waits for the other and computes on the branch it left.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const round of rounds) {
///   const first = spawn(['merge','--no-ff','--message=test: merge one','one']);
///   const second = spawn(['merge','--no-ff','--message=test: merge two','two']);
///   expect(await first).toExit(0); expect(await second).toExit(0);
///   expect(await writeTree(repo)).toEqual(await headTree(repo)); expect(await status()).toEqual('');
/// }
/// ```
#[test]
fn two_merges_at_once_leave_an_index_equal_to_the_branch() {
    let fixture: Fixture = fixture("merge-at-once-index");
    for round in 1..=SIDE_BY_SIDE_ROUNDS {
        let name: String = format!("repo-{round}");
        let repo: PathBuf = two_branches(&fixture, name.as_str());
        let markers: PathBuf = fixture.root.join(format!("markers-{round}"));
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
        let mut second: Command = wrapped_commit(
            &fixture,
            repo.as_path(),
            &["merge", "--no-ff", "--message=test: merge two", "two"],
        );
        let first_child: Child =
            spawn_to_logs(&mut first, first_out.as_path(), first_err.as_path());
        let second_child: Child =
            spawn_to_logs(&mut second, second_out.as_path(), second_err.as_path());
        let _first_said: String = finish_merge(first_child, first_err.as_path(), "the first merge");
        let _second_said: String =
            finish_merge(second_child, second_err.as_path(), "the second merge");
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
            "round {round}: the index equals the branch; status was {status:?}"
        );
        assert_eq!(status, "", "round {round}: the checkout is clean: {status}");
        assert_eq!(
            git_text(
                &fixture,
                repo.as_path(),
                &["rev-list", "--merges", "--count", "HEAD"]
            )
            .trim(),
            "2",
            "round {round}: both merges are in the branch"
        );
        both_folders_are_present(repo.as_path());
        assert!(
            !installing_mark(repo.as_path()).exists(),
            "round {round}: the install mark went with the merges"
        );
        let records: PathBuf = repo.join(".git/monochromatic-git-policy-cli-merges");
        assert_eq!(
            records_in(records.as_path()),
            Vec::<PathBuf>::new(),
            "round {round}: no merge record is left"
        );
    }
    remove_settled(&fixture);
}
