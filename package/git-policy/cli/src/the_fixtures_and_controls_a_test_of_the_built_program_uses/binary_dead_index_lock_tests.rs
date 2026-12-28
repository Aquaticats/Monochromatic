//! What:
//!  Controls on the built program for an `index.lock` that stands before a command begins:
//!  an empty one that nothing holds is removed and the command goes on,
//!  and one with content,
//!  one a process holds open and one beside a PID file are left as they are.
//! Why:
//!  Before issue 7289 only a landing commit asked whether such a lock was dead:
//!  a merge saved itself behind it,
//!  and a `git add` ended with Git's "Unable to create".
//!  A command removes only from the computer's first process namespace and first user namespace,
//!  and the release gate runs these tests inside containers,
//!  so a test that is about the lock names a process table of its own through a test-only switch.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('a lock that stands before a command', () => { /* merge, add, and the locks left alone */ });
//! ```

/// The helpers that run the built program in a commit fixture.
use super::commit::{
    git_text,
    remove_settled,
    run_commit,
    wrapped_commit,
};
/// A repository whose two branches diverged,
/// with the readers of what a merge leaves.
use super::merge_isolation::{
    diverged,
    records_in,
    stage_unrelated_work,
};
/// A process that holds the lock open,
/// seen by the same scan the program makes.
use super::merge_never_fails::hold_the_index_open_until_the_scan_sees_it;
use crate::support_fixture_directories::fixture;
use crate::support_fixture_service::Fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
/// The bounded wait for a child this file has ended.
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use crate::support_observation::{
    Observed,
    observe,
};
use std::path::{
    Path,
    PathBuf,
};
use std::process::Command;

/// How long an ended child may take to be reaped before the test goes on.
const PATIENCE: std::time::Duration = std::time::Duration::from_secs(60);

/// The kernel's spelling of the computer's first process namespace.
const THE_FIRST_PROCESS_NAMESPACE: &str = "pid:[4026531836]";

/// The kernel's spelling of the computer's first user namespace.
const THE_FIRST_USER_NAMESPACE: &str = "user:[4026531837]";

/// What:
///  Run one wrapped command that is told it stands where `processes` and `users` say:
///  each the text of a namespace link,
///  or nothing for a process table without that link.
/// Why:
///  The switch names only the table the namespaces are read from;
///  the scan of open files is the real one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// symlinkSync(processes, `${table}/self/ns/pid`); symlinkSync(users, `${table}/self/ns/user`); return wrapped(args, { env: { CLI_GIT_TEST_ONLY_COMMAND_PROCESS_TABLE: table } });
/// ```
fn run_standing_in(
    fixture: &Fixture,
    repo: &Path,
    processes: Option<&str>,
    users: Option<&str>,
    arguments: &[&str],
) -> Observed {
    let table: PathBuf = fixture.root.join("process-table-of-the-command");
    let links: PathBuf = table.join("self").join("ns");
    std::fs::create_dir_all(&links).expect("the namespace folder of the fixture");
    for (name, namespace) in [("pid", processes), ("user", users)] {
        if let Some(target) = namespace {
            std::os::unix::fs::symlink(target, links.join(name)).expect("the namespace link");
        }
    }
    let mut command: Command = wrapped_commit(fixture, repo, arguments);
    command.env("CLI_GIT_TEST_ONLY_COMMAND_PROCESS_TABLE", table);
    return observe(&mut command, b"");
}

/// Run one wrapped command that stands in the computer's first process namespace and first user namespace.
pub(super) fn run_in_the_first_process_namespace(
    fixture: &Fixture,
    repo: &Path,
    arguments: &[&str],
) -> Observed {
    return run_standing_in(
        fixture,
        repo,
        Some(THE_FIRST_PROCESS_NAMESPACE),
        Some(THE_FIRST_USER_NAMESPACE),
        arguments,
    );
}

/// The words of the line that says a lock was removed.
const REMOVED: &str = "removed the empty index lock";

/// What:
///  How many parents `HEAD` has.
/// Why:
///  Two parents is a merge commit that landed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const headParents = () => git(['rev-list', '--parents', '-n', '1', 'HEAD']).split(' ').length - 1;
/// ```
fn parents_of_head(
    fixture: &Fixture,
    repo: &Path,
) -> usize {
    return git_text(fixture, repo, &["rev-list", "--parents", "-n", "1", "HEAD"])
        .split_whitespace()
        .count()
        - 1;
}

/// A merge lands through an empty lock that nothing holds,
/// with and without staged work beside it.
#[test]
fn a_merge_removes_a_dead_empty_lock_and_lands() {
    for staged in [false, true] {
        let fixture: Fixture = fixture(format!("dead-lock-merge-{staged}").as_str());
        let repo: PathBuf = diverged(&fixture, "repo");
        if staged {
            stage_unrelated_work(&fixture, repo.as_path());
        }
        let lock: PathBuf = repo.join(".git/index.lock");
        std::fs::write(&lock, b"").expect("the lock a killed Git left");
        let merged = run_in_the_first_process_namespace(
            &fixture,
            repo.as_path(),
            &["merge", "--no-edit", "feature"],
        );
        let said: String = String::from_utf8_lossy(&merged.stderr).into_owned();
        assert_eq!(merged.code, Some(0), "staged={staged}: {said}");
        assert!(said.contains(REMOVED), "the removal is told: {said}");
        assert!(!lock.exists(), "staged={staged}: the lock is gone");
        assert_eq!(
            parents_of_head(&fixture, repo.as_path()),
            2,
            "staged={staged}: the merge landed: {said}"
        );
        assert_eq!(
            records_in(
                repo.join(".git/monochromatic-git-policy-cli-merges")
                    .as_path()
            ),
            Vec::<PathBuf>::new(),
            "staged={staged}: nothing is saved for later"
        );
        remove_settled(&fixture);
    }
}

/// What:
///  A merge that stands in another process namespace meets the lock of a gone Git at its own look,
///  lands,
///  and says that the lock is gone.
/// Why:
///  There the look before the command removes nothing,
///  so the merge first says that it does not apply until the lock is gone;
///  the release gate runs in such a namespace,
///  where the merge then removed the lock and landed without another word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const merged = runStandingIn({ processes: 'pid:[4026532000]' }, ['merge', '--no-edit', 'feature']); expect(merged.stderr).toContain(REMOVED);
/// ```
#[test]
fn a_merge_in_another_process_namespace_says_that_the_dead_lock_is_gone() {
    let fixture: Fixture = fixture("dead-lock-merge-other-namespace");
    let repo: PathBuf = diverged(&fixture, "repo");
    let lock: PathBuf = repo.join(".git/index.lock");
    std::fs::write(&lock, b"").expect("the lock a killed Git left");
    std::fs::write(repo.join(".git/index~pid.lock"), b"pid 4294967\n")
        .expect("the PID file of a process that is gone");
    let merged = run_standing_in(
        &fixture,
        repo.as_path(),
        Some("pid:[4026532000]"),
        Some(THE_FIRST_USER_NAMESPACE),
        &["merge", "--no-edit", "feature"],
    );
    let said: String = String::from_utf8_lossy(&merged.stderr).into_owned();
    assert_eq!(merged.code, Some(0), "{said}");
    assert!(!lock.exists(), "the lock is gone: {said}");
    assert_eq!(
        parents_of_head(&fixture, repo.as_path()),
        2,
        "the merge landed: {said}"
    );
    assert!(said.contains(REMOVED), "the removal is told: {said}");
    remove_settled(&fixture);
}

/// `git add` stages its path through an empty lock that nothing holds.
#[test]
fn an_add_removes_a_dead_empty_lock_and_stages() {
    let fixture: Fixture = fixture("dead-lock-add");
    let repo: PathBuf = diverged(&fixture, "repo");
    std::fs::write(repo.join("added.txt"), b"added\n").expect("a file to add");
    let lock: PathBuf = repo.join(".git/index.lock");
    std::fs::write(&lock, b"").expect("the lock a killed Git left");
    let added =
        run_in_the_first_process_namespace(&fixture, repo.as_path(), &["add", "--", "added.txt"]);
    let said: String = String::from_utf8_lossy(&added.stderr).into_owned();
    assert_eq!(added.code, Some(0), "{said}");
    assert!(said.contains(REMOVED), "the removal is told: {said}");
    assert!(!lock.exists(), "the lock is gone");
    assert_eq!(
        git_text(
            &fixture,
            repo.as_path(),
            &["diff", "--cached", "--name-only"]
        ),
        "added.txt\n"
    );
    remove_settled(&fixture);
}

/// A lock with content,
/// an empty lock a process holds open,
/// and an empty lock beside a PID file of a number this process table does not have (which is also what a Git of
/// another PID namespace looks like) keep their place,
/// and `git add` ends with Git's refusal.
#[test]
fn an_add_leaves_every_lock_the_proof_does_not_cover() {
    for kind in ["content", "held", "pid-file"] {
        let fixture: Fixture = fixture(format!("kept-lock-add-{kind}").as_str());
        let repo: PathBuf = diverged(&fixture, "repo");
        std::fs::write(repo.join("added.txt"), b"added\n").expect("a file to add");
        let lock: PathBuf = repo.join(".git/index.lock");
        let whole: Vec<u8> = std::fs::read(repo.join(".git/index")).expect("the whole index");
        let content: &[u8] = if kind == "content" {
            whole.as_slice()
        } else {
            b""
        };
        std::fs::write(&lock, content).expect("the lock");
        let older_git: Option<std::process::Child> = (kind == "pid-file").then(|| {
            let root: PathBuf = repo.parent().expect("fixture root").join("older-git");
            std::fs::create_dir_all(root.as_path()).expect("older Git folder");
            let program: PathBuf = root.join("git");
            std::fs::copy("/bin/sleep", program.as_path()).expect("a copy named git");
            let child = spawn_owned(
                std::process::Command::new(program.as_path())
                    .arg("30")
                    .current_dir(repo.as_path())
                    .stdin(std::process::Stdio::null())
                    .stdout(std::process::Stdio::null())
                    .stderr(std::process::Stdio::null()),
            )
            .expect("a Git of this repository");
            std::thread::sleep(std::time::Duration::from_millis(80));
            return child;
        });
        std::fs::write(&lock, content).expect("the lock");
        if kind == "pid-file" {
            std::fs::write(
                repo.join(".git/index~pid.lock"),
                format!("pid {}\n", older_git.as_ref().expect("the older Git").id()),
            )
            .expect("a PID file");
        }
        let holder: Option<std::process::Child> = (kind == "held")
            .then(|| return hold_the_index_open_until_the_scan_sees_it(lock.as_path()));
        let added = run_in_the_first_process_namespace(
            &fixture,
            repo.as_path(),
            &["add", "--", "added.txt"],
        );
        if let Some(mut running) = holder {
            // The test process's owner reaps it; an unbounded wait here would be one more wait to bound.
            running.kill().expect("the holder ends");
        }
        if let Some(mut running) = older_git {
            running.kill().expect("the older Git ends");
            let _waited: std::io::Result<std::process::ExitStatus> = wait_within(running, PATIENCE);
        }
        let said: String = String::from_utf8_lossy(&added.stderr).into_owned();
        assert_eq!(added.code, Some(128), "{kind}: {said}");
        assert!(!said.contains(REMOVED), "{kind}: {said}");
        assert_eq!(
            std::fs::read(&lock).expect("the lock still stands"),
            content,
            "{kind}"
        );
        remove_settled(&fixture);
    }
}

/// A cut real index in the lock is not a whole index,
/// so a forwarded `git add` removes it on the same proof and stages its path.
#[test]
fn an_add_removes_a_dead_cut_index_lock_and_stages() {
    let fixture: Fixture = fixture("dead-lock-add-cut");
    let repo: PathBuf = diverged(&fixture, "repo");
    std::fs::write(repo.join("added.txt"), b"added\n").expect("a file to add");
    let lock: PathBuf = repo.join(".git/index.lock");
    let whole: Vec<u8> = std::fs::read(repo.join(".git/index")).expect("the whole index");
    let cut: Vec<u8> = whole[..whole.len() / 2].to_vec();
    std::fs::write(&lock, cut.as_slice()).expect("the cut lock a killed Git left");
    let added =
        run_in_the_first_process_namespace(&fixture, repo.as_path(), &["add", "--", "added.txt"]);
    let said: String = String::from_utf8_lossy(&added.stderr).into_owned();
    assert_eq!(added.code, Some(0), "{said}");
    assert!(
        said.contains("removed the index lock") && said.contains("not a whole index"),
        "the removal is told: {said}"
    );
    assert!(!lock.exists(), "the cut lock is gone");
    assert_eq!(
        git_text(
            &fixture,
            repo.as_path(),
            &["diff", "--cached", "--name-only"]
        ),
        "added.txt\n"
    );
    remove_settled(&fixture);
}

/// The state of 2026-12-25:
/// an empty lock with no PID file that nobody living uses is removed,
/// and the add stages.
#[test]
fn an_add_removes_a_dead_empty_lock_with_no_living_git_using_it() {
    let fixture: Fixture = fixture("dead-lock-add-unowned");
    let repo: PathBuf = diverged(&fixture, "repo");
    std::fs::write(repo.join("added.txt"), b"added\n").expect("a file to add");
    let lock: PathBuf = repo.join(".git/index.lock");
    std::fs::write(&lock, b"").expect("the lock a killed Git left");
    let added =
        run_in_the_first_process_namespace(&fixture, repo.as_path(), &["add", "--", "added.txt"]);
    let said: String = String::from_utf8_lossy(&added.stderr).into_owned();
    assert_eq!(added.code, Some(0), "{said}");
    assert!(said.contains(REMOVED), "the removal is told: {said}");
    assert!(!lock.exists(), "the lock is set aside");
    assert_eq!(
        git_text(
            &fixture,
            repo.as_path(),
            &["diff", "--cached", "--name-only"]
        ),
        "added.txt\n"
    );
    remove_settled(&fixture);
}

/// A command in another process namespace,
/// one in another user namespace,
/// and one that cannot read where it stands,
/// leave an empty lock that nothing holds,
/// and `git add` ends with Git's refusal.
/// Both namespaces the first is what every test of a removal in this file states.
#[test]
fn an_add_outside_the_first_namespaces_leaves_the_lock() {
    for (name, processes, users) in [
        (
            "another-process-namespace",
            Some("pid:[4026532000]"),
            Some(THE_FIRST_USER_NAMESPACE),
        ),
        (
            "another-user-namespace",
            Some(THE_FIRST_PROCESS_NAMESPACE),
            Some("user:[4026532001]"),
        ),
        ("unreadable", None, None),
    ] {
        let fixture: Fixture = fixture(format!("kept-lock-namespace-{name}").as_str());
        let repo: PathBuf = diverged(&fixture, "repo");
        std::fs::write(repo.join("added.txt"), b"added\n").expect("a file to add");
        let lock: PathBuf = repo.join(".git/index.lock");
        std::fs::write(&lock, b"").expect("the lock a live Git outside might hold");
        let added = run_standing_in(
            &fixture,
            repo.as_path(),
            processes,
            users,
            &["add", "--", "added.txt"],
        );
        let said: String = String::from_utf8_lossy(&added.stderr).into_owned();
        assert_eq!(added.code, Some(128), "{name}: {said}");
        assert!(!said.contains(REMOVED), "{name}: {said}");
        assert!(lock.exists(), "{name}: the lock stays");
        remove_settled(&fixture);
    }
}

/// A cut index lock met outside the first namespaces is kept,
/// because a Git outside them may be writing it,
/// and the command says why it stays and what to do.
#[test]
fn an_add_outside_the_first_namespaces_keeps_a_cut_index_lock_and_says_why() {
    for (name, processes, users) in [
        (
            "another-process-namespace",
            Some("pid:[4026532000]"),
            Some(THE_FIRST_USER_NAMESPACE),
        ),
        (
            "another-user-namespace",
            Some(THE_FIRST_PROCESS_NAMESPACE),
            Some("user:[4026532001]"),
        ),
        ("unreadable", None, None),
    ] {
        let fixture: Fixture = fixture(format!("kept-cut-lock-namespace-{name}").as_str());
        let repo: PathBuf = diverged(&fixture, "repo");
        std::fs::write(repo.join("added.txt"), b"added\n").expect("a file to add");
        let lock: PathBuf = repo.join(".git/index.lock");
        let whole: Vec<u8> = std::fs::read(repo.join(".git/index")).expect("the whole index");
        let cut: Vec<u8> = whole[..whole.len() / 2].to_vec();
        std::fs::write(&lock, cut.as_slice())
            .expect("the cut lock a live Git outside may be writing");
        let added = run_standing_in(
            &fixture,
            repo.as_path(),
            processes,
            users,
            &["add", "--", "added.txt"],
        );
        let said: String = String::from_utf8_lossy(&added.stderr).into_owned();
        assert_eq!(added.code, Some(128), "{name}: {said}");
        assert!(!said.contains("removed the index lock"), "{name}: {said}");
        for part in [
            "kept the index lock",
            "not a whole index",
            "cannot see every process",
            "remove it by hand",
        ] {
            assert!(said.contains(part), "{name}: {part}: {said}");
        }
        assert_eq!(
            std::fs::read(&lock).expect("the lock still stands"),
            cut,
            "{name}"
        );
        remove_settled(&fixture);
    }
}

/// Without the switch a command reads where it really stands:
/// inside a container,
/// as in the release gate,
/// the lock stays,
/// and in the computer's first process and user namespaces it is removed.
#[test]
fn an_add_without_the_switch_judges_where_it_really_stands() {
    let fixture: Fixture = fixture("lock-namespace-without-the-switch");
    let repo: PathBuf = diverged(&fixture, "repo");
    std::fs::write(repo.join("added.txt"), b"added\n").expect("a file to add");
    let lock: PathBuf = repo.join(".git/index.lock");
    std::fs::write(&lock, b"").expect("an empty lock nothing holds");
    let first: bool = [
        ("/proc/self/ns/pid", THE_FIRST_PROCESS_NAMESPACE),
        ("/proc/self/ns/user", THE_FIRST_USER_NAMESPACE),
    ]
    .iter()
    .all(|(link, spelling)| {
        return std::fs::read_link(link).is_ok_and(|target| return target == Path::new(spelling));
    });
    let added = run_commit(&fixture, repo.as_path(), &["add", "--", "added.txt"]);
    let said: String = String::from_utf8_lossy(&added.stderr).into_owned();
    assert_eq!(
        added.code,
        Some(if first { 0 } else { 128 }),
        "first={first}: {said}"
    );
    assert_eq!(said.contains(REMOVED), first, "first={first}: {said}");
    assert_eq!(lock.exists(), !first, "first={first}: {said}");
    remove_settled(&fixture);
}
