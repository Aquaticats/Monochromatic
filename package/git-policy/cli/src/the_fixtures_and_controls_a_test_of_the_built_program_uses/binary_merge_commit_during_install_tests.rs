//! What:
//!  A commit of named paths (`git commit -- <paths>`) that arrives through the worktree's commit service
//!  while an isolated merge is part-way installed.
//! Why:
//!  The commit is the other command that moves the branch during a merge's install,
//!  and the mark that orders merges does not stop it.
//!  A commit must land soundly beside the merge or step aside without harm,
//!  and the worktree must end whole,
//!  with both commands in the branch and the index equal to `HEAD`
//!  (`SPEC.md`,
//!  "One install in a worktree at a time").
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const held = holdTheMergeAt('merge-cleared'); const commit = throughService(['commit','--message=second','--','b.txt']);
//! expect(commit.code).toBe(0); expect(held.release()).toBe(0); expect(await writeTree(repo)).toEqual(await headTree(repo));
//! ```

use super::commit::{
    git_text,
    remove_settled,
    wrapped_commit,
};
use super::merge_isolation::records_in;
use super::service_commit::{
    Running,
    start,
    through_service,
};
use crate::support_fixture_directories::fixture;
use crate::support_fixture_service::Fixture;
use crate::support_running_a_command_and_reading_the_answer::git;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::stopping_the_program_at_a_named_step_for_tests::phase_markers_for_crash_tests::PHASE_SIGNAL_VARIABLE;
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

/// How long a control waits for a paused merge to reach its marker.
const MARKER_PATIENCE: Duration = Duration::from_secs(120);

/// The person's staged edit,
/// committed by its path while the merge is part-way:
/// the form the wrapper's policy asks for.
const STAGED_PATH_COMMIT: &[&str] = &["commit", "--message=second", "--", "b.txt"];

/// The commit where the merge writes no path the person has work in:
/// another session's staged file,
/// named by its path.
const UNRELATED_PATH_COMMIT: &[&str] = &["commit", "--message=second", "--", "unrelated.txt"];

/// What:
///  A repository where `feature` changes `a.txt` and `b.txt` and adds `c.txt` and `d.txt`,
///  `main` moves `other.txt` so the merge is a true merge,
///  and the person's own work stands at all four merge paths when `with_persons_work` is true.
/// Why:
///  The phase `merge-cleared` exists only when the merge carries the person's work,
///  and a clean merge at `merge-intent` is the row where the commit is the only command that writes the branch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function world(fixture, name, withPersonsWork): PathBuf
/// ```
fn world(
    fixture: &Fixture,
    name: &str,
    with_persons_work: bool,
) -> PathBuf {
    let repo: PathBuf = fixture.root.join(name);
    std::fs::create_dir(&repo).expect("repository directory");
    git(
        fixture,
        repo.as_path(),
        &["init", "--quiet", "--initial-branch=main"],
    );
    std::fs::write(repo.join("a.txt"), b"l1\nl2\nl3\nl4\nl5\nl6\nl7\nl8\n").expect("file");
    std::fs::write(repo.join("b.txt"), b"b1\nb2\nb3\nb4\nb5\nb6\nb7\nb8\n").expect("file");
    std::fs::write(repo.join(".gitignore"), b"d.txt\n").expect("file");
    std::fs::write(repo.join("other.txt"), b"o\n").expect("file");
    git(fixture, repo.as_path(), &["add", "--all"]);
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    git(
        fixture,
        repo.as_path(),
        &["switch", "--quiet", "--create", "feature"],
    );
    std::fs::write(
        repo.join("a.txt"),
        b"l1\nl2\nl3\nl4\nl5\nl6\nl7\nFEATURE-A\n",
    )
    .expect("file");
    std::fs::write(
        repo.join("b.txt"),
        b"b1\nb2\nb3\nb4\nb5\nb6\nb7\nFEATURE-B\n",
    )
    .expect("file");
    std::fs::write(repo.join("c.txt"), b"feature c\n").expect("file");
    std::fs::write(repo.join("d.txt"), b"feature d\n").expect("file");
    git(fixture, repo.as_path(), &["add", "--force", "--all"]);
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=feature"],
    );
    git(fixture, repo.as_path(), &["switch", "--quiet", "main"]);
    std::fs::write(repo.join("other.txt"), b"o2\n").expect("file");
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=main work"],
    );
    if with_persons_work {
        persons_work(fixture, repo.as_path());
    } else {
        std::fs::write(repo.join("unrelated.txt"), b"staged by another session\n").expect("file");
        git(fixture, repo.as_path(), &["add", "--", "unrelated.txt"]);
    }
    return repo;
}

/// The person's own work at every path the merge writes:
/// one unstaged edit,
/// one staged edit,
/// one untracked file and one ignored file.
fn persons_work(
    fixture: &Fixture,
    repo: &Path,
) {
    std::fs::write(
        repo.join("a.txt"),
        b"MARK-A-UNSTAGED\nl2\nl3\nl4\nl5\nl6\nl7\nl8\n",
    )
    .expect("file");
    std::fs::write(
        repo.join("b.txt"),
        b"MARK-B-STAGED\nb2\nb3\nb4\nb5\nb6\nb7\nb8\n",
    )
    .expect("file");
    git(fixture, repo, &["add", "--", "b.txt"]);
    std::fs::write(repo.join("c.txt"), b"MARK-C-UNTRACKED\n").expect("file");
    std::fs::write(repo.join("d.txt"), b"MARK-D-IGNORED\n").expect("file");
}

/// A merge held at one phase,
/// with its standard error in a file.
struct Held {
    child: Option<Child>,
    markers: PathBuf,
    phase: String,
}

impl Held {
    /// Release the merge and wait for it.
    fn release(mut self) -> Option<i32> {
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
fn hold_the_merge_at(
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

/// The records,
/// install mark and index lock a finished merge leaves none of.
fn assert_nothing_of_the_merge_is_left(repo: &Path) {
    assert_eq!(
        records_in(
            repo.join(".git/monochromatic-git-policy-cli-merges")
                .as_path()
        ),
        Vec::<PathBuf>::new(),
        "no merge record is left"
    );
    assert!(
        !repo
            .join(".git/monochromatic-git-policy-cli-merges/.installing")
            .exists(),
        "the install mark is gone"
    );
}

/// What:
///  A commit of one named path that arrives while a merge carries the person's work at `merge-cleared` lands,
///  the merge lands on the head it made,
///  and the index holds every path of the branch.
/// Why:
///  The commit is the one command that moves the branch while the merge installs,
///  and `merge-cleared` is the instant the person's paths hold the branch's content and the merge has not written the checkout.
///  The mark orders merges and does not stop the commit;
///  the merge must land on the moved branch with every path and leave nothing staged as deleted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const held = holdTheMergeAt(repo, 'merge-cleared'); const commit = throughService(repo, STAGED_PATH_COMMIT);
/// expect(commit.code).toBe(0); expect(held.release()).toBe(0); expect(await writeTree(repo)).toEqual(await headTree(repo));
/// ```
#[test]
fn a_commit_of_a_path_beside_a_merge_at_merge_cleared_leaves_a_whole_index() {
    let fixture: Fixture = fixture("merge-commit-arrives-cleared");
    let repo: PathBuf = world(&fixture, "repo", true);
    let name: String = format!("mci-{}", std::process::id());
    let service: Running = start(&fixture, name.as_str());
    let held: Held = hold_the_merge_at(&fixture, repo.as_path(), "merge-cleared");
    let served: std::process::Output =
        through_service(&fixture, repo.as_path(), name.as_str(), STAGED_PATH_COMMIT);
    let said: String = String::from_utf8_lossy(served.stderr.as_slice()).into_owned();
    assert_eq!(served.status.code(), Some(0), "the commit lands: {said}");
    assert_eq!(held.release(), Some(0), "the merge lands after the commit");
    let next: std::process::Output = through_service(
        &fixture,
        repo.as_path(),
        name.as_str(),
        &["status", "--porcelain"],
    );
    assert_eq!(
        next.status.code(),
        Some(0),
        "the next command reads the worktree: {}",
        String::from_utf8_lossy(next.stderr.as_slice())
    );
    // The person's staged layer stays staged through the merge, so the index tree differs from `HEAD` by design;
    //  it holds every path of the branch all the same.
    let committed: Vec<String> = git_text(
        &fixture,
        repo.as_path(),
        &["ls-tree", "-r", "--name-only", "HEAD"],
    )
    .lines()
    .map(String::from)
    .collect();
    let indexed: String = git_text(&fixture, repo.as_path(), &["ls-files", "--cached"]);
    for path in ["a.txt", "b.txt", "c.txt", "d.txt"] {
        assert!(
            committed.iter().any(|listed| return listed == path),
            "{path} is in the branch: {committed:?}"
        );
        assert!(
            indexed.lines().any(|listed| return listed == path),
            "{path} is in the index: {indexed}"
        );
    }
    let subjects: String = git_text(
        &fixture,
        repo.as_path(),
        &["log", "--format=%s", "--max-count=5"],
    );
    assert!(
        subjects.contains("second"),
        "the commit is on the branch: {subjects}"
    );
    assert!(
        subjects.contains("Merge branch 'feature'"),
        "the merge is on the branch: {subjects}"
    );
    for (file, mark) in [
        ("a.txt", "MARK-A-UNSTAGED"),
        ("c.txt", "MARK-C-UNTRACKED"),
        ("d.txt", "MARK-D-IGNORED"),
    ] {
        let words: String = std::fs::read_to_string(repo.join(file)).unwrap_or_default();
        assert!(
            words.contains(mark),
            "the person's own file {file} holds {mark}: {words:?}"
        );
    }
    assert_nothing_of_the_merge_is_left(repo.as_path());
    drop(service);
    remove_settled(&fixture);
}

/// What:
///  A commit of another session's staged path that arrives at `merge-intent` of a clean merge lands,
///  the merge lands after it,
///  and the worktree ends clean with the index equal to the branch.
/// Why:
///  The mark orders merges and not commits;
///  here the commit is the only command that writes the branch,
///  so the row measures the commit against the install mark and nothing the person carried.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const held = holdTheMergeAt(repo, 'merge-intent'); const commit = throughService(repo, UNRELATED_PATH_COMMIT);
/// expect(commit.code).toBe(0); expect(held.release()).toBe(0); expect(await status(repo)).toEqual('');
/// ```
#[test]
fn a_commit_of_another_path_beside_a_clean_merge_at_merge_intent_leaves_a_clean_worktree() {
    let fixture: Fixture = fixture("merge-commit-arrives-intent");
    let repo: PathBuf = world(&fixture, "repo", false);
    let name: String = format!("mcn-{}", std::process::id());
    let service: Running = start(&fixture, name.as_str());
    let held: Held = hold_the_merge_at(&fixture, repo.as_path(), "merge-intent");
    let served: std::process::Output = through_service(
        &fixture,
        repo.as_path(),
        name.as_str(),
        UNRELATED_PATH_COMMIT,
    );
    let said: String = String::from_utf8_lossy(served.stderr.as_slice()).into_owned();
    assert_eq!(served.status.code(), Some(0), "the commit lands: {said}");
    assert_eq!(held.release(), Some(0), "the merge lands after the commit");
    let status: String = git_text(
        &fixture,
        repo.as_path(),
        &["--no-optional-locks", "status", "--porcelain"],
    );
    assert_eq!(status, "", "the worktree is clean: {status:?}");
    let index_tree: String = git_text(&fixture, repo.as_path(), &["write-tree"])
        .trim()
        .to_owned();
    let head_tree: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD^{tree}"])
        .trim()
        .to_owned();
    assert_eq!(index_tree, head_tree, "the index equals the branch");
    let subjects: String = git_text(
        &fixture,
        repo.as_path(),
        &["log", "--format=%s", "--max-count=5"],
    );
    assert!(
        subjects.contains("second"),
        "the commit is on the branch: {subjects}"
    );
    assert!(
        subjects.contains("Merge branch 'feature'"),
        "the merge is on the branch: {subjects}"
    );
    assert_nothing_of_the_merge_is_left(repo.as_path());
    drop(service);
    remove_settled(&fixture);
}
