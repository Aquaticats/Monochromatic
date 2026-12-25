//! What:
//!  A true `git merge` run through the built executable in a checkout whose index holds another session's staged
//!  changes,
//! checked against native Git on a clean copy of the same repository.
//! Why:
//!  Native Git refuses every merge that creates a commit while the index differs from `HEAD`
//!  (`doc/planning/cli-git-merge-with-staged-index.md`).
//!  The wrapper completes the merge without disturbing the staged or unstaged work,
//! so the merge commit must equal what native Git writes on a clean checkout,
//! every entry and file that is not the merge's must stay byte for byte,
//!  and a merge that would write over someone's work,
//! or that conflicts,
//! must change nothing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const ours = await wrapped(['merge', 'feature'], dirtyCopy); const native = await direct(['merge', 'feature'], cleanCopy);
//! expect(await commitShape(ours)).toEqual(await commitShape(native));
//! ```

use super::commit::{
    git_text,
    remove_settled,
    run_commit,
    wrapped_commit,
};
/// The one reading of a command's own line that gives both the bound the wait keeps and the bound the line states.
use super::support_observation_bound::line_bound_of;
use crate::support_fixture_directories::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable;
use crate::support_fixture_service::Fixture;
use crate::support_native_git_command::direct;
use crate::support_observation::{
    Observed,
    ADD_STANDING_NOTICE_PREFIX,
    SERVICE_INSIDE_WRITE_NOTICE_PREFIX,
    SERVICE_STUCK_WRITE_NOTICE_PREFIX,
    TIMED_OUT_SIGNAL,
    WAIT_NOTICE_PREFIX,
    is_a_wait_notice,
    observe,
    without_hint_fields,
    without_wait_notices,
};
use crate::support_pipes_and_pseudo_terminals::pseudo_terminal_slave_name;
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    repository,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use git_policy_cli::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::{
    MergeIntent,
    write_merge_intent,
};
/// A command run to its end under a ceiling of its own,
/// and a child waited for within one.
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::MERGE_LOCK_CEILING;
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::who_owns_a_transaction_folder::owner_record_of_a_folder::TransactionOwner;
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::stopping_the_program_at_a_named_step_for_tests::phase_markers_for_crash_tests::PHASE_SIGNAL_VARIABLE;
use std::ffi::OsStr;
use std::os::unix::process::ExitStatusExt;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Child,
    Command,
};
use std::time::{
    Duration,
    Instant,
};

/// The longest a wait of this file may run before it is ended:
/// the crate's own ceiling for the foreign `index.lock` a merge waits on
/// (`MERGE_LOCK_CEILING`,
/// five times the landing's measured holder wait of 8,000 ms,
/// one minute),
/// which is what every command of this file's controls does.
const WAIT_CEILING: Duration = MERGE_LOCK_CEILING;

/// Paths of the fixture repository and what each side of the history does to them:
///  `feature` changes `f.txt` and `g.txt`,
/// deletes `gone.txt` and adds `dir/new.txt`;
/// `main` changes `h.txt`;
///  `u.txt`,
/// `v.txt` and `w.txt` are untouched by the merge.
pub(super) fn diverged(
    fixture: &Fixture,
    name: &str,
) -> PathBuf {
    let repo: PathBuf = repository(fixture, OsStr::new(name));
    for file in [
        "u.txt", "v.txt", "w.txt", "f.txt", "g.txt", "h.txt", "gone.txt",
    ] {
        std::fs::write(repo.join(file), format!("{file} base\n")).expect("file");
    }
    std::fs::create_dir(repo.join("sub")).expect("subdirectory");
    std::fs::write(repo.join("sub/s.txt"), b"s base\n").expect("file");
    git(
        fixture,
        repo.as_path(),
        &[
            "add",
            "--",
            "u.txt",
            "v.txt",
            "w.txt",
            "f.txt",
            "g.txt",
            "h.txt",
            "gone.txt",
            "sub/s.txt",
        ],
    );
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
    std::fs::write(repo.join("f.txt"), b"f.txt feature\n").expect("file");
    std::fs::write(repo.join("g.txt"), b"g.txt feature\n").expect("file");
    std::fs::create_dir(repo.join("dir")).expect("directory");
    std::fs::write(repo.join("dir/new.txt"), b"new\n").expect("file");
    git(
        fixture,
        repo.as_path(),
        &["rm", "--quiet", "--", "gone.txt"],
    );
    git(
        fixture,
        repo.as_path(),
        &["add", "--", "f.txt", "g.txt", "dir/new.txt"],
    );
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=feature work"],
    );
    git(fixture, repo.as_path(), &["switch", "--quiet", "main"]);
    std::fs::write(repo.join("h.txt"), b"h.txt main\n").expect("file");
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=main work"],
    );
    return repo;
}

/// A byte-for-byte copy of a repository,
/// for the clean checkout the oracle merges in,
/// made by the one copy every fixture repository takes:
/// an entry that goes while the copy reads it costs the copy nothing,
/// which a fixture's own `git maintenance run --auto` makes necessary
/// (its lock file comes and goes under a copy,
/// issue 6685).
pub(super) fn copy_of(
    fixture: &Fixture,
    from: &Path,
    name: &str,
) -> PathBuf {
    let to: PathBuf = fixture.root.join(name);
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_repository_copy::copy_a_fixture_repository(from, to.as_path(), None);
    return to;
}

/// Another session's staged work:
/// a modification,
/// an addition and a deletion of paths the merge does not touch.
pub(super) fn stage_unrelated_work(
    fixture: &Fixture,
    repo: &Path,
) {
    std::fs::write(repo.join("u.txt"), b"u.txt staged by another session\n").expect("file");
    std::fs::write(repo.join("new.txt"), b"added by another session\n").expect("file");
    git(fixture, repo, &["add", "--", "u.txt", "new.txt"]);
    git(fixture, repo, &["rm", "--quiet", "--", "v.txt"]);
}

/// What another session would notice about a checkout.
#[derive(Debug, Eq, PartialEq)]
pub(super) struct Snapshot {
    /// The branch tip.
    pub(super) head: String,
    /// The index file,
    /// every byte.
    pub(super) index: Vec<u8>,
    /// Every index entry with its stat data.
    pub(super) entries: String,
    /// Porcelain status including untracked files.
    pub(super) status: String,
}

/// Read the observable state of a checkout without changing it.
pub(super) fn snapshot(
    fixture: &Fixture,
    repo: &Path,
) -> Snapshot {
    return Snapshot {
        head: git_text(fixture, repo, &["rev-parse", "HEAD"]),
        index: std::fs::read(repo.join(".git/index")).expect("the index"),
        entries: git_text(
            fixture,
            repo,
            &["--no-optional-locks", "ls-files", "--stage", "--debug"],
        ),
        status: git_text(
            fixture,
            repo,
            &[
                "--no-optional-locks",
                "status",
                "--porcelain=v1",
                "--untracked-files=all",
            ],
        ),
    };
}

/// A wrapped command with the merge's bound.
fn wrapped_in(
    fixture: &Fixture,
    repo: &Path,
    arguments: &[&str],
) -> Command {
    return wrapped_commit(fixture, repo, arguments);
}

/// Run a wrapped command to its end,
/// without the wait notices a slow step may print (`without_wait_notices`):
///  these controls compare the merge's diagnostics with native Git's words,
/// which a loaded host does not change.
fn run(
    fixture: &Fixture,
    repo: &Path,
    arguments: &[&str],
) -> Observed {
    let observed: Observed = observe(&mut wrapped_in(fixture, repo, arguments), b"");
    return Observed {
        stderr: without_wait_notices(observed.stderr.as_slice()),
        ..observed
    };
}

/// Wait notices go and nothing else does,
/// so the comparisons above still see every other diagnostic;
/// that includes the two the commit service sends about the write it is inside,
/// which a loaded host prints even when the commit lands.
#[test]
fn only_wait_notice_lines_are_left_out_of_the_diagnostics() {
    // Each line is worded as the file that writes it does (`markdown_linter_guard.rs` for the wait notice,
    //  `service_busy.rs` for the two notices of a write, `add_standing_notice.rs` for the add that is still running):
    //  the prefixes are held to those words below.
    let notice: &str = "monochromatic-git-policy-cli: still waiting for git commit-tree (process 7) after 10 seconds; it is ended only after 300 seconds with no sign of work.\n";
    let inside: &str = "monochromatic-git-policy-cli: this commit is inside a write of the commit service, `git update-ref --stdin in /repo` (it moves refs/heads/main to a commit), begun 0 seconds ago. The service never ends a write in the middle.\n";
    let stuck: &str = "monochromatic-git-policy-cli: the commit service has been inside a write for 1 minutes and has not heard back: `git update-ref --stdin`. The service never ends a write in the middle.\n";
    let standing: &str = "monochromatic-git-policy-cli: `git worktree add` is still running after 5 seconds; it is copying the ignored files into the new worktree.\n";
    let other: &str = "monochromatic-git-policy-cli: copied 1 ignored filesystem entry\nHint: still waiting for nothing\n";
    let mixed: String = format!("{notice}{standing}{other}{notice}{inside}{stuck}");
    assert_eq!(without_wait_notices(mixed.as_bytes()), other.as_bytes());
    assert_eq!(without_wait_notices(other.as_bytes()), other.as_bytes());
    assert_eq!(
        without_wait_notices(b"no newline at the end"),
        b"no newline at the end"
    );
    let held_to: [(&str, &[u8]); 4] = [
        (standing, ADD_STANDING_NOTICE_PREFIX),
        (notice, WAIT_NOTICE_PREFIX),
        (inside, SERVICE_INSIDE_WRITE_NOTICE_PREFIX),
        (stuck, SERVICE_STUCK_WRITE_NOTICE_PREFIX),
    ];
    for (line, prefix) in held_to {
        assert!(
            line.as_bytes().starts_with(prefix),
            "the prefix is the words the wrapper prints: {line}"
        );
        assert!(is_a_wait_notice(line.as_bytes()), "{line}");
    }
}

/// Run native Git directly,
/// whatever its exit status.
fn native(
    fixture: &Fixture,
    repo: &Path,
    arguments: &[&str],
) -> Observed {
    return observe(direct(fixture).current_dir(repo).args(arguments), b"");
}

/// What:
///  A merge that was saved on a side ref while another program's empty `index.lock` stood,
///  with nothing of it in the checkout:
///  the record the merge's own apply leaves when its wait reaches `MERGE_LOCK_CEILING`.
/// Why:
///  The state is the one two read-only commands then meet,
///  and building it directly keeps the control from spending the ceiling twice to make it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const saved = savedMerge(repo); // records a dead owner, a side ref and the merge commit
/// ```
fn saved_merge_record(
    fixture: &Fixture,
    repo: &Path,
) -> (String, String) {
    let old: String = git_text(fixture, repo, &["rev-parse", "main"]);
    let feature: String = git_text(fixture, repo, &["rev-parse", "feature"]);
    let printed: String = git_text(
        fixture,
        repo,
        &["merge-tree", "--write-tree", "main", "feature"],
    );
    let tree: String = printed.lines().next().expect("the merged tree").to_owned();
    let merge: String = git_text(
        fixture,
        repo,
        &[
            "commit-tree",
            tree.as_str(),
            "-p",
            old.trim(),
            "-p",
            feature.trim(),
            "-m",
            "merge feature",
        ],
    )
    .trim()
    .to_owned();
    git(
        fixture,
        repo,
        &["update-ref", "refs/cli-git/kept/1", merge.as_str()],
    );
    let ended: Child =
        spawn_owned(Command::new("/bin/sh").arg("-c").arg("exit 0")).expect("a process that ends");
    let gone: i64 = i64::from(ended.id());
    // What: `wait_within` waits for the shell under `WAIT_CEILING` and ends it at that bound.
    // Why:  `Child::wait` waits with no end, and a shell the kernel holds would hold this control; the status says
    //       nothing this function reads, and the number it answered is still the dead owner the record names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ended = waitWithin(shell, WAIT_CEILING);
    // ```
    let _ended: std::io::Result<std::process::ExitStatus> = wait_within(ended, WAIT_CEILING);
    let intent: MergeIntent = MergeIntent {
        owner: TransactionOwner {
            transaction_id: String::from("11111111-1111-4111-8111-111111111111"),
            owner_pid: gone,
            owner_identity: String::from("0"),
            created_at: String::from("2026-11-09T00:00:00Z"),
            owner_pid_namespace: None,
        },
        repository_root: repo.to_path_buf(),
        target_ref: Some(String::from("refs/heads/main")),
        old_oid: old.trim().to_owned(),
        new_oid: merge.clone(),
        side_ref: Some(String::from("refs/cli-git/kept/1")),
        carried: None,
        typed_ref: None,
        conflict_paths: None,
    };
    write_merge_intent(repo.join(".git").as_path(), &intent).expect("the merge record");
    return (old.trim().to_owned(), merge);
}

/// What:
///  A read-only command answers at once while a merge saved on a side ref waits for another program's `index.lock`,
///  names where that merge is,
///  and the next command finishes it once the lock is gone.
/// Why:
///  The recovery every command runs waited `MERGE_LOCK_CEILING` for the lock before it could report the saved merge,
///  so `git status` and `git log` each cost the person the whole ceiling for as long as the lock stood
///  (finding 3 of the merge-and-pull audit of 2026-11-09),
///  and the owner's rule is "nothing should ever wait forever or indefinitely".
///  Nothing of such a merge is in the checkout,
///  so no command has anything to wait for:
///  it reads the state as it is and says where the merge is saved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// savedMergeRecord(); writeFileSync(arrayLock, ''); expect(timed(['status', '--short']).ms).toBeLessThan(MERGE_LOCK_CEILING * 3 / 4);
/// ```
#[test]
fn a_read_only_command_over_a_saved_merge_answers_without_waiting_for_the_index_lock() {
    let fixture: Fixture = fixture("merge-saved-read-only");
    let repo: PathBuf = diverged(&fixture, "repo");
    let (old, merge): (String, String) = saved_merge_record(&fixture, repo.as_path());
    // A Git killed with the index lock leaves an empty file and no PID file, so nothing proves its holder dead or alive,
    //  which is the shape a wait runs to its ceiling for.
    let lock: PathBuf = repo.join(".git/index.lock");
    std::fs::write(lock.as_path(), b"").expect("a lock a killed Git left");
    let records: PathBuf = repo.join(".git/monochromatic-git-policy-cli-merges");
    // The wait lasts the whole ceiling and the honest answer is a few looks at the repository, so three quarters of it
    //  separates the two even on a loaded host.
    let bound: Duration = MERGE_LOCK_CEILING * 3 / 4;
    for arguments in [&["status", "--short"][..], &["log", "--oneline", "-1"][..]] {
        let began: Instant = Instant::now();
        let observed: Observed = observe(&mut wrapped_in(&fixture, repo.as_path(), arguments), b"");
        let took: Duration = began.elapsed();
        let said: String = text(&observed.stderr);
        assert_eq!(
            observed.code,
            Some(0),
            "git {}: {said}",
            arguments.join(" ")
        );
        assert!(
            took < bound,
            "git {} took {took:?}, and the wait for the lock this command used to make lasts {MERGE_LOCK_CEILING:?}: {said}",
            arguments.join(" ")
        );
        assert!(
            !said.contains("has changed nothing yet and waits for the index lock"),
            "a read-only command must not wait for the lock: git {}: {said}",
            arguments.join(" ")
        );
        assert!(
            said.contains("refs/cli-git/kept/1"),
            "it names the merge saved on its side ref: {said}"
        );
        assert!(
            said.contains("nothing of it is in the checkout yet"),
            "it says why it need not wait: {said}"
        );
        assert!(
            said.contains("goes on without waiting for it"),
            "it says this command goes on: {said}"
        );
    }
    assert!(lock.exists(), "the lock is not the command's to remove");
    assert_eq!(
        records_in(records.as_path()).len(),
        1,
        "the record is kept for the next command"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "main"]).trim(),
        old,
        "the branch did not move"
    );
    // The lock goes, and the next command finishes what the saved merge left undone and says so: the notice the route
    //  prints for a command that lands a merge someone else's process started.
    std::fs::remove_file(lock.as_path()).expect("the other program lets go");
    let finished: Observed = observe(
        &mut wrapped_in(&fixture, repo.as_path(), &["status", "--short"]),
        b"",
    );
    let said: String = text(&finished.stderr);
    assert_eq!(finished.code, Some(0), "{said}");
    assert!(
        said.contains("finished the merge saved on refs/cli-git/kept/"),
        "the command that lands the merge says so: {said}"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "main"]).trim(),
        merge,
        "the saved merge landed"
    );
    assert_eq!(
        records_in(records.as_path()).len(),
        0,
        "the record goes with the merge it named"
    );
    remove_settled(&fixture);
}

/// The parts of a merge commit that must equal native Git's:
/// tree,
/// both parents,
/// message,
/// author and committer names.
fn commit_shape(
    fixture: &Fixture,
    repo: &Path,
) -> Vec<String> {
    return vec![
        git_text(fixture, repo, &["rev-parse", "HEAD^{tree}"]),
        git_text(fixture, repo, &["rev-parse", "HEAD^1"]),
        git_text(fixture, repo, &["rev-parse", "HEAD^2"]),
        git_text(
            fixture,
            repo,
            &["log", "-1", "--format=%an <%ae>|%cn <%ce>|%B"],
        ),
    ];
}

/// The `ls-files --stage --debug` blocks (the entry line and the stat lines under it) of the named paths.
fn entries_of(
    listing: &str,
    names: &[&str],
) -> Vec<String> {
    let mut blocks: Vec<String> = Vec::new();
    let mut keep: bool = false;
    for line in listing.lines() {
        if !line.starts_with(' ') {
            let path: &str = line.split('\t').nth(1).unwrap_or_default();
            keep = names.contains(&path);
        }
        if keep {
            blocks.push(line.to_owned());
        }
    }
    return blocks;
}

/// The text of a stream.
fn text(bytes: &[u8]) -> String {
    return String::from_utf8_lossy(bytes).into_owned();
}

/// For each way of asking for a merge,
/// the wrapper's merge over another session's staged work has the tree,
/// the parents,
/// the message and the output that native Git's merge has on a clean copy.
#[test]
fn the_merge_equals_what_native_git_writes_on_a_clean_checkout() {
    let cases: [(&str, &[&str]); 9] = [
        ("default", &["feature"]),
        ("no-edit", &["--no-edit", "feature"]),
        ("message", &["-m", "custom message", "feature"]),
        (
            "messages",
            &["-m", "first paragraph", "-m", "second paragraph", "feature"],
        ),
        ("untidy", &["-m", "  spaced   \n\n\n\ntail  ", "feature"]),
        ("log", &["--log", "feature"]),
        ("no-log", &["--no-log", "feature"]),
        ("quiet", &["--quiet", "feature"]),
        ("no-stat", &["--no-stat", "feature"]),
    ];
    for (name, arguments) in cases {
        let fixture: Fixture = fixture(format!("merge-oracle-{name}").as_str());
        let dirty: PathBuf = diverged(&fixture, "dirty");
        let clean: PathBuf = copy_of(&fixture, dirty.as_path(), "clean");
        stage_unrelated_work(&fixture, dirty.as_path());
        let mut merge: Vec<&str> = vec!["merge"];
        merge.extend_from_slice(arguments);
        let ours: Observed = run(&fixture, dirty.as_path(), merge.as_slice());
        let theirs: Observed = native(&fixture, clean.as_path(), merge.as_slice());
        assert_eq!(
            theirs.code,
            Some(0),
            "{name}: native Git merges the clean copy: {}",
            text(&theirs.stderr)
        );
        assert_eq!(ours.code, Some(0), "{name}: {}", text(&ours.stderr));
        assert_eq!(text(&ours.stdout), text(&theirs.stdout), "{name}: output");
        assert_eq!(
            text(&ours.stderr),
            text(&theirs.stderr),
            "{name}: diagnostics"
        );
        assert_eq!(
            commit_shape(&fixture, dirty.as_path()),
            commit_shape(&fixture, clean.as_path()),
            "{name}"
        );
        remove_settled(&fixture);
    }
}

/// A tag,
/// a remote-tracking branch and an abbreviated commit name are described the way native Git describes them.
#[test]
fn every_kind_of_merged_name_is_worded_as_native_git_words_it() {
    for kind in ["tag", "remote-tracking", "abbreviated-commit"] {
        let fixture: Fixture = fixture(format!("merge-oracle-name-{kind}").as_str());
        let dirty: PathBuf = diverged(&fixture, "dirty");
        let tip: String = git_text(&fixture, dirty.as_path(), &["rev-parse", "feature"]);
        let name: String = match kind {
            "tag" => {
                git(&fixture, dirty.as_path(), &["tag", "release-1", "feature"]);
                String::from("release-1")
            }
            "remote-tracking" => {
                git(
                    &fixture,
                    dirty.as_path(),
                    &["update-ref", "refs/remotes/origin/work", tip.trim()],
                );
                String::from("origin/work")
            }
            _ => String::from(&tip.trim()[..10]),
        };
        let clean: PathBuf = copy_of(&fixture, dirty.as_path(), "clean");
        stage_unrelated_work(&fixture, dirty.as_path());
        let ours: Observed = run(
            &fixture,
            dirty.as_path(),
            &["merge", "--no-edit", name.as_str()],
        );
        let theirs: Observed = native(
            &fixture,
            clean.as_path(),
            &["merge", "--no-edit", name.as_str()],
        );
        assert_eq!(
            (ours.code, theirs.code),
            (Some(0), Some(0)),
            "{kind}: {}",
            text(&ours.stderr)
        );
        assert_eq!(
            commit_shape(&fixture, dirty.as_path()),
            commit_shape(&fixture, clean.as_path()),
            "{kind}"
        );
        remove_settled(&fixture);
    }
}

/// The staged entries,
/// the unstaged edits and the untracked files of the other session are exactly as they were:
/// the same index entries with the same stat data,
/// the same bytes on disk.
#[test]
fn other_sessions_work_is_byte_identical_afterwards() {
    let fixture: Fixture = fixture("merge-keeps-other-work");
    let repo: PathBuf = diverged(&fixture, "repo");
    stage_unrelated_work(&fixture, repo.as_path());
    std::fs::write(repo.join("w.txt"), b"w.txt edited and not staged\n").expect("unstaged edit");
    std::fs::write(repo.join("untracked.txt"), b"untracked\n").expect("untracked file");
    let before: Snapshot = snapshot(&fixture, repo.as_path());
    let observed: Observed = run(
        &fixture,
        repo.as_path(),
        &["merge", "--no-edit", "--no-ff", "feature"],
    );
    assert_eq!(observed.code, Some(0), "{}", text(&observed.stderr));
    let after: Snapshot = snapshot(&fixture, repo.as_path());
    assert_ne!(after.head, before.head, "the branch moved");
    let untouched = |snapshot: &Snapshot| -> Vec<String> {
        return entries_of(
            snapshot.entries.as_str(),
            &["u.txt", "w.txt", "h.txt", "new.txt"],
        );
    };
    assert_eq!(
        untouched(&after),
        untouched(&before),
        "the entries of paths the merge does not change"
    );
    assert!(
        untouched(&before)
            .iter()
            .filter(|line| {
                return !line.starts_with(' ');
            })
            .count()
            == 4
    );
    assert_eq!(
        after
            .status
            .lines()
            .filter(|line| {
                return !line.contains("dir/") && !line.contains("f.txt");
            })
            .collect::<Vec<&str>>(),
        before.status.lines().collect::<Vec<&str>>(),
        "the staged and unstaged work reads as it did"
    );
    assert_eq!(
        std::fs::read(repo.join("w.txt")).expect("w"),
        b"w.txt edited and not staged\n"
    );
    assert_eq!(
        std::fs::read(repo.join("u.txt")).expect("u"),
        b"u.txt staged by another session\n"
    );
    assert_eq!(
        std::fs::read(repo.join("untracked.txt")).expect("untracked"),
        b"untracked\n"
    );
    assert_eq!(
        std::fs::read(repo.join("f.txt")).expect("f"),
        b"f.txt feature\n"
    );
    assert!(!repo.join("gone.txt").exists() && repo.join("dir/new.txt").exists());
    assert_eq!(
        git_text(
            &fixture,
            repo.as_path(),
            &["rev-list", "--count", "--merges", "HEAD"]
        ),
        "1\n"
    );
    git(
        &fixture,
        repo.as_path(),
        &["fsck", "--strict", "--no-dangling"],
    );
    remove_settled(&fixture);
}

/// What:
///  A merge that changes a path the other session staged carries that work and lands:
/// the merge is made,
/// the staged edit stays staged over it,
/// and the unrelated staged and unstaged work is untouched.
/// Why:
///   The owner's answer for a merge over the person's own work is "Carry edits forward (Recommended)" (`SPEC.md`,
/// "Merges and commits never fail"),
/// and the rules are "Manual merge should never fail too."
/// and "never discard user data".
/// Native Git refuses this merge
/// (`Your local changes ... would be overwritten`),
/// and so did the wrapper.
#[test]
fn a_merge_over_a_staged_path_carries_it_and_lands() {
    let fixture: Fixture = fixture("merge-carries-staged-overlap");
    let repo: PathBuf = diverged(&fixture, "repo");
    std::fs::write(
        repo.join("g.txt"),
        b"g.txt base\nthe person's staged line\n",
    )
    .expect("file");
    git(&fixture, repo.as_path(), &["add", "--", "g.txt"]);
    stage_unrelated_work(&fixture, repo.as_path());
    let observed: Observed = run(
        &fixture,
        repo.as_path(),
        &["merge", "--no-edit", "--no-ff", "feature"],
    );
    assert_eq!(observed.code, Some(0), "{}", text(&observed.stderr));
    assert_eq!(
        git_text(
            &fixture,
            repo.as_path(),
            &["rev-list", "--count", "--merges", "HEAD"]
        ),
        "1\n",
        "the merge was made"
    );
    assert!(!repo.join(".git/MERGE_HEAD").exists());
    assert_eq!(
        std::fs::read(repo.join("g.txt")).expect("g"),
        b"g.txt feature\nthe person's staged line\n",
        "the merge's line and the person's staged line"
    );
    let status = |path: &str| -> String {
        return git_text(
            &fixture,
            repo.as_path(),
            &[
                "--no-optional-locks",
                "status",
                "--porcelain=v1",
                "--untracked-files=no",
                "--",
                path,
            ],
        );
    };
    assert_eq!(
        status("g.txt"),
        "M  g.txt\n",
        "the edit is still staged, with nothing unstaged over it"
    );
    assert_eq!(
        status("u.txt"),
        "M  u.txt\n",
        "the other session's staged edit is untouched"
    );
    assert_eq!(
        status("w.txt"),
        "",
        "a path the merge and the other session both leave alone is untouched"
    );
    assert_eq!(
        status("v.txt"),
        "D  v.txt\n",
        "the other session's staged deletion is untouched"
    );
    assert_eq!(
        records_in(
            repo.join(".git/monochromatic-git-policy-cli-merges")
                .as_path()
        ),
        Vec::<PathBuf>::new(),
        "the record went"
    );
    assert_eq!(
        git_text(
            &fixture,
            repo.as_path(),
            &["for-each-ref", "--format=%(refname)", "refs/cli-git"]
        ),
        "",
        "the capture's ref went"
    );
    git(
        &fixture,
        repo.as_path(),
        &["fsck", "--strict", "--no-dangling"],
    );
    remove_settled(&fixture);
}

/// What:
///  Every kind of overlap is carried:
/// a staged deletion of a path the merge changes stays staged,
/// an unstaged edit is merged,
/// and a staged rename leaves both of its names as they were.
#[test]
fn other_kinds_of_overlap_are_carried_the_same_way() {
    for kind in ["staged-deletion", "unstaged-edit", "staged-rename-source"] {
        let fixture: Fixture = fixture(format!("merge-carries-{kind}").as_str());
        let repo: PathBuf = diverged(&fixture, "repo");
        match kind {
            "staged-deletion" => {
                git(&fixture, repo.as_path(), &["rm", "--quiet", "--", "f.txt"]);
            }
            "unstaged-edit" => {
                std::fs::write(repo.join("f.txt"), b"f.txt feature\nthe person's line\n")
                    .expect("file");
            }
            _ => {
                git(&fixture, repo.as_path(), &["mv", "g.txt", "g-renamed.txt"]);
            }
        }
        let observed: Observed = run(
            &fixture,
            repo.as_path(),
            &["merge", "--no-edit", "--no-ff", "feature"],
        );
        assert_eq!(observed.code, Some(0), "{kind}: {}", text(&observed.stderr));
        assert_eq!(
            git_text(
                &fixture,
                repo.as_path(),
                &["rev-list", "--count", "--merges", "HEAD"]
            ),
            "1\n",
            "{kind}: the merge was made"
        );
        let status: String = git_text(
            &fixture,
            repo.as_path(),
            &[
                "--no-optional-locks",
                "status",
                "--porcelain=v1",
                "--untracked-files=no",
            ],
        );
        match kind {
            "staged-deletion" => {
                assert!(
                    status.contains("D  f.txt"),
                    "{kind}: the staged deletion stays staged: {status}"
                );
                assert!(
                    !repo.join("f.txt").exists(),
                    "{kind}: the deletion stays in the worktree"
                );
            }
            "unstaged-edit" => {
                assert_eq!(
                    status, " M f.txt\n",
                    "{kind}: the edit is still unsaved: {status}"
                );
                assert_eq!(
                    std::fs::read(repo.join("f.txt")).expect("f"),
                    b"f.txt feature\nthe person's line\n",
                    "{kind}: the merge's line and the person's line"
                );
            }
            _ => {
                assert!(
                    status.contains("A  g-renamed.txt") && status.contains("D  g.txt"),
                    "{kind}: both names stay as staged: {status}"
                );
                assert!(
                    !repo.join("g.txt").exists() && repo.join("g-renamed.txt").exists(),
                    "{kind}"
                );
            }
        }
        assert_eq!(
            records_in(
                repo.join(".git/monochromatic-git-policy-cli-merges")
                    .as_path()
            ),
            Vec::<PathBuf>::new(),
            "{kind}: the record went"
        );
        remove_settled(&fixture);
    }
}

/// A merge in conflict in the main checkout is parked on a side ref,
/// exits 1,
/// changes nothing in the branch,
/// the index or a file,
/// and names the conflicting paths and where to resolve them.
#[test]
fn a_conflicting_merge_is_parked_and_changes_nothing() {
    let fixture: Fixture = fixture("merge-parks-conflict");
    let repo: PathBuf = diverged(&fixture, "repo");
    std::fs::write(repo.join("f.txt"), b"f.txt main edit\n").expect("file");
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=main edits f"],
    );
    stage_unrelated_work(&fixture, repo.as_path());
    let before: Snapshot = snapshot(&fixture, repo.as_path());
    let observed: Observed = run(
        &fixture,
        repo.as_path(),
        &["merge", "--no-edit", "--no-ff", "feature"],
    );
    let said: String = text(&observed.stderr);
    assert_eq!(observed.code, Some(1), "{said}");
    assert!(
        said.contains("conflicts in f.txt") && !said.contains("g.txt"),
        "{said}"
    );
    assert!(
        said.contains("parked on refs/cli-git/kept/"),
        "the line names the side ref that keeps the merge: {said}"
    );
    assert!(
        said.contains("git worktree add"),
        "the line names the command that makes a worktree of the typed branch: {said}"
    );
    assert_eq!(snapshot(&fixture, repo.as_path()), before);
    assert!(!repo.join(".git/MERGE_HEAD").exists());
    assert_eq!(
        std::fs::read(repo.join("f.txt")).expect("f"),
        b"f.txt main edit\n",
        "no conflict markers"
    );
    let records: Vec<PathBuf> = records_in(
        repo.join(".git/monochromatic-git-policy-cli-merges")
            .as_path(),
    );
    assert_eq!(records.len(), 1, "one record names the parked merge");
    let record: String =
        std::fs::read_to_string(records[0].as_path()).expect("the parked merge's record");
    assert!(
        record.contains("conflictPathsHex") && record.contains("typedRef"),
        "the record keeps the conflicts and the typed branch: {record}"
    );
    assert_eq!(
        git_text(
            &fixture,
            repo.as_path(),
            &["for-each-ref", "--format=%(refname)", "refs/cli-git/kept"]
        )
        .lines()
        .count(),
        1,
        "one side ref keeps the parked merge commit"
    );
    let kept_record: PathBuf = repo
        .join(".git")
        .join("monochromatic-git-policy-cli")
        .join("kept-references");
    let mut saw_conflicts: bool = false;
    for item in std::fs::read_dir(kept_record.as_path()).expect("kept reference records") {
        let record_path = item.expect("an entry").path();
        let body: String = std::fs::read_to_string(record_path).expect("the kept reference record");
        saw_conflicts |= body.contains("it conflicts");
    }
    assert!(saw_conflicts, "the kept reference says why it was kept");
    git(
        &fixture,
        repo.as_path(),
        &["fsck", "--strict", "--no-dangling"],
    );
    remove_settled(&fixture);
}

/// What:
///  An untracked file where the merge adds one keeps both sides:
/// the file holds the person's bytes and the merge's between conflict markers,
/// the merge's version is in the commit,
/// and the command exits 0.
/// Why:
///   Native Git refuses this merge outright
/// (`The following untracked working tree files would be overwritten`),
/// and the owner's rule is "never discard user data".
#[test]
fn an_untracked_file_where_the_merge_adds_one_keeps_both_sides() {
    let fixture: Fixture = fixture("merge-carries-untracked");
    let repo: PathBuf = diverged(&fixture, "repo");
    stage_unrelated_work(&fixture, repo.as_path());
    std::fs::create_dir(repo.join("dir")).expect("directory");
    std::fs::write(repo.join("dir/new.txt"), b"the person's untracked file\n").expect("file");
    let observed: Observed = run(
        &fixture,
        repo.as_path(),
        &["merge", "--no-edit", "--no-ff", "feature"],
    );
    assert_eq!(observed.code, Some(0), "{}", text(&observed.stderr));
    assert_eq!(
        git_text(
            &fixture,
            repo.as_path(),
            &["rev-list", "--count", "--merges", "HEAD"]
        ),
        "1\n",
        "the merge was made"
    );
    let text_at: String = std::fs::read_to_string(repo.join("dir/new.txt")).expect("the file");
    assert!(
        text_at.contains("the person's untracked file"),
        "the person's bytes are kept: {text_at}"
    );
    assert!(
        text_at.contains("<<<<<<<") && text_at.contains(">>>>>>>"),
        "both sides are in the file: {text_at}"
    );
    assert!(
        text(&observed.stderr).contains("dir/new.txt"),
        "the file is named: {}",
        text(&observed.stderr)
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD:dir/new.txt"]).trim(),
        git_text(
            &fixture,
            repo.as_path(),
            &["rev-parse", "feature:dir/new.txt"]
        )
        .trim(),
        "the merge's version is in the commit"
    );
    assert_eq!(
        records_in(
            repo.join(".git/monochromatic-git-policy-cli-merges")
                .as_path()
        ),
        Vec::<PathBuf>::new(),
        "the record went"
    );
    git(
        &fixture,
        repo.as_path(),
        &["fsck", "--strict", "--no-dangling"],
    );
    remove_settled(&fixture);
}

/// With nothing staged the wrapper completes the merge itself,
/// because native Git's merge stashes first and moves the branch only after it changed the checkout:
/// the merge commit,
/// the output and the checkout equal what native Git writes on a clean copy.
#[test]
fn a_clean_index_merge_is_completed_and_equals_what_native_git_writes() {
    let fixture: Fixture = fixture("merge-clean-index");
    let wrapped_repo: PathBuf = diverged(&fixture, "wrapped");
    let clean: PathBuf = copy_of(&fixture, wrapped_repo.as_path(), "native");
    let ours: Observed = run(
        &fixture,
        wrapped_repo.as_path(),
        &["merge", "--no-edit", "--no-ff", "feature"],
    );
    let theirs: Observed = native(
        &fixture,
        clean.as_path(),
        &["merge", "--no-edit", "--no-ff", "feature"],
    );
    assert_eq!(
        (ours.code, text(&ours.stdout), text(&ours.stderr)),
        (theirs.code, text(&theirs.stdout), text(&theirs.stderr))
    );
    assert_eq!(
        commit_shape(&fixture, wrapped_repo.as_path()),
        commit_shape(&fixture, clean.as_path())
    );
    assert_eq!(
        git_text(
            &fixture,
            wrapped_repo.as_path(),
            &["status", "--porcelain=v1"]
        ),
        ""
    );
    assert_eq!(
        records_in(
            wrapped_repo
                .join(".git/monochromatic-git-policy-cli-merges")
                .as_path()
        ),
        Vec::<PathBuf>::new(),
        "no record is left"
    );
    remove_settled(&fixture);
}

/// A conflict with nothing staged is parked in the main checkout too:
/// nothing is written there,
/// and the next command lands the merge once the typed branch merges cleanly.
#[test]
fn a_clean_index_conflict_is_parked_and_lands_on_the_next_command() {
    let fixture: Fixture = fixture("merge-clean-index-conflict-parked");
    let repo: PathBuf = diverged(&fixture, "wrapped");
    std::fs::write(repo.join("f.txt"), b"f.txt main\n").expect("file");
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=main edits f"],
    );
    let main_before: String = git_text(&fixture, repo.as_path(), &["rev-parse", "main"])
        .trim()
        .to_owned();
    let ours: Observed = run(
        &fixture,
        repo.as_path(),
        &["merge", "--no-edit", "--no-ff", "feature"],
    );
    assert_eq!(ours.code, Some(1), "{}", text(&ours.stderr));
    assert!(!repo.join(".git/MERGE_HEAD").exists());
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "main"]).trim(),
        main_before,
        "the branch did not move"
    );
    assert_eq!(
        std::fs::read_to_string(repo.join("f.txt")).expect("file"),
        "f.txt main\n",
        "no markers in the file"
    );
    // The branch now merges cleanly into main: resolve feature against main by
    // taking main's line on top of feature's commit.
    git(&fixture, repo.as_path(), &["switch", "--quiet", "feature"]);
    std::fs::write(repo.join("f.txt"), b"f.txt main\n").expect("file");
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=feature resolves f"],
    );
    git(&fixture, repo.as_path(), &["switch", "--quiet", "main"]);
    let status: Observed = run(&fixture, repo.as_path(), &["status", "--short"]);
    let told: String = text(&status.stderr);
    assert_eq!(status.code, Some(0), "{told}");
    assert!(
        told.contains("the parked merge saved on refs/cli-git/kept/") && told.contains("landed"),
        "the command that lands the parked merge says so: {told}"
    );
    assert_eq!(
        git_text(
            &fixture,
            repo.as_path(),
            &["rev-list", "--count", "--merges", "HEAD"]
        ),
        "1\n",
        "the merge landed"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD^1"]).trim(),
        main_before,
        "the merge was made on the branch as it stood"
    );
    assert_eq!(
        records_in(
            repo.join(".git/monochromatic-git-policy-cli-merges")
                .as_path()
        )
        .len(),
        0,
        "the record went with the merge"
    );
    assert!(
        git_text(
            &fixture,
            repo.as_path(),
            &["for-each-ref", "--format=%(refname)", "refs/cli-git/kept"]
        )
        .trim()
        .is_empty(),
        "the side ref went with the merge"
    );
    git(
        &fixture,
        repo.as_path(),
        &["fsck", "--strict", "--no-dangling"],
    );
    remove_settled(&fixture);
}

/// A parked merge names the worktree that already has the typed branch checked out,
/// and the next command in the main checkout lands it once the conflict is resolved there.
#[test]
fn a_parked_merge_names_an_existing_worktree_and_lands_after_its_resolution() {
    let fixture: Fixture = fixture("merge-parked-existing-worktree");
    let repo: PathBuf = diverged(&fixture, "repo");
    std::fs::write(repo.join("f.txt"), b"f.txt main\n").expect("file");
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=main edits f"],
    );
    let linked: PathBuf = fixture.root.join("feature-worktree");
    git(
        &fixture,
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            linked.to_str().expect("a text path"),
            "feature",
        ],
    );
    let main_before: String = git_text(&fixture, repo.as_path(), &["rev-parse", "main"])
        .trim()
        .to_owned();
    let parked: Observed = run(
        &fixture,
        repo.as_path(),
        &["merge", "--no-edit", "--no-ff", "feature"],
    );
    let said: String = text(&parked.stderr);
    assert_eq!(parked.code, Some(1), "{said}");
    assert!(
        said.contains(linked.to_str().expect("a text path")) && !said.contains("git worktree add"),
        "the line names the worktree that already has the branch: {said}"
    );
    assert!(said.contains("conflicts in f.txt"), "{said}");
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "main"]).trim(),
        main_before,
        "the branch did not move"
    );
    assert!(!repo.join(".git/MERGE_HEAD").exists());
    // The linked worktree keeps Git's way and resolves the conflict there.
    let opened: Observed = run(&fixture, linked.as_path(), &["merge", "--no-edit", "main"]);
    assert_eq!(opened.code, Some(1), "{}", text(&opened.stderr));
    assert!(
        std::fs::read_to_string(linked.join("f.txt"))
            .expect("file")
            .contains("<<<<<<<"),
        "the linked worktree has Git's markers"
    );
    std::fs::write(linked.join("f.txt"), b"resolved line\n").expect("resolution");
    git(&fixture, linked.as_path(), &["add", "--", "f.txt"]);
    git(
        &fixture,
        linked.as_path(),
        &["commit", "--quiet", "--no-edit"],
    );
    let landed: Observed = run(&fixture, repo.as_path(), &["status", "--short"]);
    let told: String = text(&landed.stderr);
    assert_eq!(landed.code, Some(0), "{told}");
    assert!(
        told.contains("the parked merge saved on refs/cli-git/kept/") && told.contains("landed"),
        "the next command lands the parked merge and says so: {told}"
    );
    let parents: String = git_text(
        &fixture,
        repo.as_path(),
        &["rev-list", "--parents", "-n", "1", "HEAD"],
    );
    let ids: Vec<&str> = parents.split_whitespace().collect();
    assert_eq!(ids.len(), 3, "main names a merge commit: {parents}");
    assert_eq!(
        ids[1], main_before,
        "the merge's first parent is main as it stood"
    );
    assert_eq!(
        ids[2],
        git_text(&fixture, linked.as_path(), &["rev-parse", "HEAD"]).trim(),
        "the merge's second parent is the resolved feature branch"
    );
    assert_eq!(
        std::fs::read_to_string(repo.join("f.txt")).expect("file"),
        "resolved line\n",
        "the resolution is in the main checkout"
    );
    remove_settled(&fixture);
}

/// A linked worktree keeps Git's way:
/// the conflict stays open with markers and `MERGE_HEAD`.
#[test]
fn a_conflict_in_a_linked_worktree_is_git_own_way() {
    let fixture: Fixture = fixture("merge-linked-conflict");
    let repo: PathBuf = diverged(&fixture, "repo");
    std::fs::write(repo.join("f.txt"), b"f.txt main\n").expect("file");
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=main edits f"],
    );
    let linked: PathBuf = fixture.root.join("linked");
    git(
        &fixture,
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            linked.to_str().expect("a text path"),
            "feature",
        ],
    );
    let observed: Observed = run(&fixture, linked.as_path(), &["merge", "--no-edit", "main"]);
    let said: String = text(&observed.stderr);
    assert_eq!(observed.code, Some(1), "{said}");
    assert!(
        linked.join(".git").is_file() || std::fs::metadata(linked.join(".git")).is_ok(),
        "the linked worktree has its own git entry"
    );
    assert!(
        std::fs::read_to_string(linked.join("f.txt"))
            .expect("file")
            .contains("<<<<<<<"),
        "Git wrote its markers for the person"
    );
    let merge_head: String = git_text(
        &fixture,
        linked.as_path(),
        &["rev-parse", "--git-path", "MERGE_HEAD"],
    )
    .trim()
    .to_owned();
    assert!(
        Path::new(merge_head.as_str()).exists(),
        "the linked worktree has Git's MERGE_HEAD: {merge_head}"
    );
    remove_settled(&fixture);
}

/// A repository whose `main` and `feature` conflict in `f.txt`,
/// with the conflict parked by a wrapped merge.
fn a_repo_with_a_parked_conflict(
    fixture: &Fixture,
    name: &str,
) -> (PathBuf, String) {
    let repo: PathBuf = diverged(fixture, name);
    std::fs::write(repo.join("f.txt"), b"f.txt main\n").expect("file");
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=main edits f"],
    );
    let observed: Observed = run(
        fixture,
        repo.as_path(),
        &["merge", "--no-edit", "--no-ff", "feature"],
    );
    let said: String = text(&observed.stderr);
    assert_eq!(observed.code, Some(1), "{said}");
    return (repo, said);
}

/// The side refs the wrapper keeps in `repo`.
fn kept_refs_of(
    fixture: &Fixture,
    repo: &Path,
) -> Vec<String> {
    return git_text(
        fixture,
        repo,
        &["for-each-ref", "--format=%(refname)", "refs/cli-git/kept"],
    )
    .lines()
    .map(|line| return line.trim().to_owned())
    .filter(|name| return !name.is_empty())
    .collect();
}

/// A second merge of the same branch while the first is parked replaces it:
/// one record remains,
/// the newest one,
/// and the older side ref goes.
#[test]
fn a_second_merge_of_a_parked_branch_replaces_the_first() {
    let fixture: Fixture = fixture("merge-parked-replaced");
    let (repo, first): (PathBuf, String) = a_repo_with_a_parked_conflict(&fixture, "repo");
    let first_side: String = {
        let (_, rest) = first
            .split_once("parked on refs/")
            .expect("the line names the side ref");
        format!("refs/{}", rest.split_whitespace().next().expect("a ref"))
    };
    git(&fixture, repo.as_path(), &["switch", "--quiet", "feature"]);
    std::fs::write(repo.join("f.txt"), b"f.txt feature changed\n").expect("file");
    git(
        &fixture,
        repo.as_path(),
        &[
            "commit",
            "--quiet",
            "--all",
            "--message=feature changes again",
        ],
    );
    git(&fixture, repo.as_path(), &["switch", "--quiet", "main"]);
    let second: Observed = run(
        &fixture,
        repo.as_path(),
        &["merge", "--no-edit", "--no-ff", "feature"],
    );
    let said: String = text(&second.stderr);
    assert_eq!(second.code, Some(1), "{said}");
    let second_side: String = {
        let (_, rest) = said
            .split_once("parked on refs/")
            .expect("the line names the side ref");
        format!("refs/{}", rest.split_whitespace().next().expect("a ref"))
    };
    assert_ne!(
        first_side, second_side,
        "a newer side ref keeps the newer merge"
    );
    let records: Vec<PathBuf> = records_in(
        repo.join(".git/monochromatic-git-policy-cli-merges")
            .as_path(),
    );
    assert_eq!(records.len(), 1, "one parked merge remains for the branch");
    let record: String = std::fs::read_to_string(records[0].as_path()).expect("the newer record");
    assert!(record.contains(second_side.as_str()), "{record}");
    assert_eq!(
        kept_refs_of(&fixture, repo.as_path()),
        vec![second_side.clone()],
        "the older side ref went with the older record"
    );
    git(
        &fixture,
        repo.as_path(),
        &["fsck", "--strict", "--no-dangling"],
    );
    remove_settled(&fixture);
}

/// A parked merge whose typed branch is gone is dropped with a line,
/// and its side ref goes.
#[test]
fn a_parked_merge_whose_branch_is_gone_is_dropped() {
    let fixture: Fixture = fixture("merge-parked-branch-gone");
    let (repo, _said): (PathBuf, String) = a_repo_with_a_parked_conflict(&fixture, "repo");
    let head_before: String = git_text(&fixture, repo.as_path(), &["rev-parse", "main"])
        .trim()
        .to_owned();
    git(
        &fixture,
        repo.as_path(),
        &["branch", "--quiet", "-D", "feature"],
    );
    let observed: Observed = run(&fixture, repo.as_path(), &["status", "--short"]);
    let told: String = text(&observed.stderr);
    assert_eq!(observed.code, Some(0), "{told}");
    assert!(
        told.contains("dropped because feature no longer exists"),
        "{told}"
    );
    assert_eq!(
        records_in(
            repo.join(".git/monochromatic-git-policy-cli-merges")
                .as_path()
        )
        .len(),
        0,
        "the record went"
    );
    assert!(
        kept_refs_of(&fixture, repo.as_path()).is_empty(),
        "the side ref went"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "main"]).trim(),
        head_before,
        "the branch did not move"
    );
    remove_settled(&fixture);
}

/// A parked merge whose branch the target already contains is dropped with a line.
#[test]
fn a_parked_merge_already_contained_is_dropped() {
    let fixture: Fixture = fixture("merge-parked-contained");
    let (repo, _said): (PathBuf, String) = a_repo_with_a_parked_conflict(&fixture, "repo");
    git(
        &fixture,
        repo.as_path(),
        &["merge", "--quiet", "-s", "ours", "--no-edit", "feature"],
    );
    let contained: String = git_text(&fixture, repo.as_path(), &["rev-parse", "main"])
        .trim()
        .to_owned();
    let observed: Observed = run(&fixture, repo.as_path(), &["status", "--short"]);
    let told: String = text(&observed.stderr);
    assert_eq!(observed.code, Some(0), "{told}");
    assert!(told.contains("main already contains feature"), "{told}");
    assert_eq!(
        records_in(
            repo.join(".git/monochromatic-git-policy-cli-merges")
                .as_path()
        )
        .len(),
        0,
        "the record went"
    );
    assert!(
        kept_refs_of(&fixture, repo.as_path()).is_empty(),
        "the side ref went"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "main"]).trim(),
        contained,
        "the branch stays where it was"
    );
    remove_settled(&fixture);
}

/// A branch and a target that have not moved since the conflict answer ask nothing again:
/// no work is done for them on the next command.
#[test]
fn a_parked_merge_whose_branch_and_target_did_not_move_asks_nothing_again() {
    let fixture: Fixture = fixture("merge-parked-unchanged");
    let (repo, _said): (PathBuf, String) = a_repo_with_a_parked_conflict(&fixture, "repo");
    let records: PathBuf = repo.join(".git/monochromatic-git-policy-cli-merges");
    let before: String =
        std::fs::read_to_string(records_in(records.as_path())[0].as_path()).expect("the record");
    let mut command: Command = wrapped_in(&fixture, repo.as_path(), &["status", "--short"]);
    command.env("MONOCHROMATIC_VERBOSE", "true");
    let observed: Observed = observe(&mut command, b"");
    let told: String = text(&observed.stderr);
    assert_eq!(observed.code, Some(0), "{told}");
    assert!(
        !told.contains("theSavedMergeMadeAgain") && !told.contains("cannot be made again"),
        "the unchanged branch and target did not ask the merge again: {told}"
    );
    assert_eq!(
        std::fs::read_to_string(records_in(records.as_path())[0].as_path()).expect("the record"),
        before,
        "the record did not change"
    );
    remove_settled(&fixture);
}

/// The listing shows what is parked,
/// and `--take-back` withdraws one so it will not land later.
#[test]
fn parked_merges_lists_and_takes_one_back() {
    let fixture: Fixture = fixture("merge-parked-take-back");
    let (repo, said): (PathBuf, String) = a_repo_with_a_parked_conflict(&fixture, "repo");
    let side: String = {
        let (_, rest) = said
            .split_once("parked on refs/")
            .expect("the line names the side ref");
        format!("refs/{}", rest.split_whitespace().next().expect("a ref"))
    };
    let listing: Observed = run(
        &fixture,
        repo.as_path(),
        &["monochromatic-git-policy-cli", "parked-merges"],
    );
    let listed: String = text(&listing.stdout);
    assert_eq!(listing.code, Some(0), "{}", text(&listing.stderr));
    assert!(listed.contains("1 parked merge."), "{listed}");
    assert!(listed.contains(side.as_str()), "{listed}");
    assert!(
        listed.contains("keeps the merge of feature into main")
            && listed.contains("conflicts: f.txt"),
        "{listed}"
    );
    let back: Observed = run(
        &fixture,
        repo.as_path(),
        &[
            "monochromatic-git-policy-cli",
            "parked-merges",
            "--take-back",
            "feature",
        ],
    );
    let told: String = text(&back.stderr);
    assert_eq!(back.code, Some(0), "{told}");
    assert!(
        told.contains("took back the parked merge of feature into main"),
        "{told}"
    );
    assert_eq!(
        records_in(
            repo.join(".git/monochromatic-git-policy-cli-merges")
                .as_path()
        )
        .len(),
        0,
        "the record went"
    );
    assert!(
        kept_refs_of(&fixture, repo.as_path()).is_empty(),
        "the side ref went"
    );
    // Feature now merges cleanly; the withdrawn merge must not land.
    git(&fixture, repo.as_path(), &["switch", "--quiet", "feature"]);
    std::fs::write(repo.join("f.txt"), b"f.txt main\n").expect("file");
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=feature resolves f"],
    );
    git(&fixture, repo.as_path(), &["switch", "--quiet", "main"]);
    let main_before: String = git_text(&fixture, repo.as_path(), &["rev-parse", "main"])
        .trim()
        .to_owned();
    let later: Observed = run(&fixture, repo.as_path(), &["status", "--short"]);
    assert_eq!(later.code, Some(0), "{}", text(&later.stderr));
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "main"]).trim(),
        main_before,
        "the taken-back merge did not land"
    );
    remove_settled(&fixture);
}

/// A fast-forward with unrelated staged work is native Git's own two-way update,
/// which keeps the staged work.
#[test]
fn a_fast_forward_over_unrelated_staged_work_is_native_gits() {
    let fixture: Fixture = fixture("merge-fast-forward");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    std::fs::write(repo.join("u.txt"), b"u\n").expect("file");
    git(&fixture, repo.as_path(), &["add", "--", "u.txt"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    git(
        &fixture,
        repo.as_path(),
        &["switch", "--quiet", "--create", "feature"],
    );
    std::fs::write(repo.join("f.txt"), b"f\n").expect("file");
    git(&fixture, repo.as_path(), &["add", "--", "f.txt"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=feature"],
    );
    git(&fixture, repo.as_path(), &["switch", "--quiet", "main"]);
    std::fs::write(repo.join("u.txt"), b"u staged\n").expect("file");
    git(&fixture, repo.as_path(), &["add", "--", "u.txt"]);
    let observed: Observed = run(&fixture, repo.as_path(), &["merge", "feature"]);
    assert_eq!(observed.code, Some(0), "{}", text(&observed.stderr));
    assert!(
        text(&observed.stdout).contains("Fast-forward"),
        "{}",
        text(&observed.stdout)
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]),
        git_text(&fixture, repo.as_path(), &["rev-parse", "feature"])
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["status", "--porcelain=v1"]),
        "M  u.txt\n"
    );
    remove_settled(&fixture);
}

/// `--no-ff` over a fast-forward is a true merge,
/// which native Git refuses with staged work;
/// the wrapper completes it.
#[test]
fn no_ff_over_a_fast_forward_is_completed() {
    let fixture: Fixture = fixture("merge-no-ff");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    std::fs::write(repo.join("u.txt"), b"u\n").expect("file");
    git(&fixture, repo.as_path(), &["add", "--", "u.txt"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    git(
        &fixture,
        repo.as_path(),
        &["switch", "--quiet", "--create", "feature"],
    );
    std::fs::write(repo.join("f.txt"), b"f\n").expect("file");
    git(&fixture, repo.as_path(), &["add", "--", "f.txt"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=feature"],
    );
    git(&fixture, repo.as_path(), &["switch", "--quiet", "main"]);
    let clean: PathBuf = copy_of(&fixture, repo.as_path(), "clean");
    std::fs::write(repo.join("u.txt"), b"u staged\n").expect("file");
    git(&fixture, repo.as_path(), &["add", "--", "u.txt"]);
    let ours: Observed = run(
        &fixture,
        repo.as_path(),
        &["merge", "--no-ff", "--no-edit", "feature"],
    );
    let theirs: Observed = native(
        &fixture,
        clean.as_path(),
        &["merge", "--no-ff", "--no-edit", "feature"],
    );
    assert_eq!(
        (ours.code, theirs.code),
        (Some(0), Some(0)),
        "{}",
        text(&ours.stderr)
    );
    assert_eq!(
        commit_shape(&fixture, repo.as_path()),
        commit_shape(&fixture, clean.as_path())
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["status", "--porcelain=v1"]),
        "M  u.txt\n"
    );
    remove_settled(&fixture);
}

/// Shapes whose result the wrapper does not reproduce reach native Git unchanged,
/// with its refusal.
#[test]
fn shapes_that_cannot_be_made_exact_fall_back_to_native_git() {
    let cases: [(&str, &[&str]); 7] = [
        ("squash", &["--squash", "feature"]),
        ("no-commit", &["--no-commit", "feature"]),
        ("ours", &["-s", "ours", "feature"]),
        ("strategy-option", &["-X", "theirs", "feature"]),
        ("ff-only", &["--ff-only", "feature"]),
        ("abbreviation", &["--no-e", "feature"]),
        ("editor", &["--edit", "feature"]),
    ];
    for (name, arguments) in cases {
        let fixture: Fixture = fixture(format!("merge-fallback-{name}").as_str());
        let repo: PathBuf = diverged(&fixture, "repo");
        let clean: PathBuf = copy_of(&fixture, repo.as_path(), "clean");
        stage_unrelated_work(&fixture, repo.as_path());
        stage_unrelated_work(&fixture, clean.as_path());
        let mut merge: Vec<&str> = vec!["merge"];
        merge.extend_from_slice(arguments);
        let ours: Observed = run(&fixture, repo.as_path(), merge.as_slice());
        let theirs: Observed = native(&fixture, clean.as_path(), merge.as_slice());
        assert_eq!(
            (ours.code, text(&ours.stdout)),
            (theirs.code, text(&theirs.stdout)),
            "{name}"
        );
        assert_eq!(
            text(&ours.stderr),
            text(&theirs.stderr),
            "{name}: native Git's words"
        );
        assert!(
            !repo
                .join(".git/monochromatic-git-policy-cli-merges")
                .exists(),
            "{name}"
        );
        remove_settled(&fixture);
    }
}

/// Two branches at once is not one merge commit of two parents;
/// native Git refuses it and the wrapper does not guess.
#[test]
fn an_octopus_merge_falls_back_to_native_git() {
    let fixture: Fixture = fixture("merge-fallback-octopus");
    let repo: PathBuf = diverged(&fixture, "repo");
    git(&fixture, repo.as_path(), &["branch", "second", "feature"]);
    let clean: PathBuf = copy_of(&fixture, repo.as_path(), "clean");
    stage_unrelated_work(&fixture, repo.as_path());
    stage_unrelated_work(&fixture, clean.as_path());
    let ours: Observed = run(
        &fixture,
        repo.as_path(),
        &["merge", "--no-edit", "feature", "second"],
    );
    let theirs: Observed = native(
        &fixture,
        clean.as_path(),
        &["merge", "--no-edit", "feature", "second"],
    );
    assert_eq!(
        (ours.code, text(&ours.stdout), text(&ours.stderr)),
        (theirs.code, text(&theirs.stdout), text(&theirs.stderr))
    );
    remove_settled(&fixture);
}

/// A branch that is already merged is native Git's answer,
/// whatever is staged.
#[test]
fn an_up_to_date_merge_is_native_gits() {
    let fixture: Fixture = fixture("merge-up-to-date");
    let repo: PathBuf = diverged(&fixture, "repo");
    git(
        &fixture,
        repo.as_path(),
        &["merge", "--quiet", "--no-edit", "feature"],
    );
    stage_unrelated_work(&fixture, repo.as_path());
    let observed: Observed = run(
        &fixture,
        repo.as_path(),
        &["merge", "--no-edit", "--no-ff", "feature"],
    );
    assert_eq!(
        (observed.code, text(&observed.stdout)),
        (Some(0), String::from("Already up to date.\n"))
    );
    remove_settled(&fixture);
}

/// Configure a hook that appends its name to a marker file outside the worktree.
fn marker_hook(
    fixture: &Fixture,
    repo: &Path,
    event: &str,
) -> PathBuf {
    let marker: PathBuf = fixture.root.join(format!("{event}.marker"));
    let script: PathBuf = fixture.root.join(format!("{event}-hook"));
    executable(
        script.as_path(),
        format!("#!/bin/sh\necho ran >> '{}'\n", marker.display()).as_bytes(),
    );
    git(
        fixture,
        repo,
        &[
            "config",
            format!("hook.control-{event}.event").as_str(),
            event,
        ],
    );
    git(
        fixture,
        repo,
        &[
            "config",
            format!("hook.control-{event}.command").as_str(),
            script.to_str().expect("UTF-8"),
        ],
    );
    return marker;
}

/// The merge runs no configured hook at all,
/// `post-merge` included:
/// the wrapper supports no external hook program,
/// and the merge commit is made from objects,
/// as the auto-push merge is.
#[test]
fn no_configured_hook_runs_on_the_isolated_merge() {
    let fixture: Fixture = fixture("merge-hooks");
    let repo: PathBuf = diverged(&fixture, "repo");
    let post_merge: PathBuf = marker_hook(&fixture, repo.as_path(), "post-merge");
    let pre_merge_commit: PathBuf = marker_hook(&fixture, repo.as_path(), "pre-merge-commit");
    let commit_msg: PathBuf = marker_hook(&fixture, repo.as_path(), "commit-msg");
    stage_unrelated_work(&fixture, repo.as_path());
    let observed: Observed = run(
        &fixture,
        repo.as_path(),
        &["merge", "--no-edit", "--no-ff", "feature"],
    );
    assert_eq!(observed.code, Some(0), "{}", text(&observed.stderr));
    assert!(
        !post_merge.exists() && !pre_merge_commit.exists() && !commit_msg.exists(),
        "no hook runs on the isolated merge"
    );
    remove_settled(&fixture);
}

/// A repository that signs commits gets a signed merge,
/// as `commit-tree` never reads `commit.gpgSign` by itself.
#[test]
fn a_signing_repository_gets_a_signed_merge() {
    let fixture: Fixture = fixture("merge-signed");
    let repo: PathBuf = diverged(&fixture, "repo");
    let program: PathBuf = fixture.root.join("stand-in-gpg");
    executable(
        program.as_path(),
        b"#!/bin/sh\ncat > /dev/null\necho '[GNUPG:] SIG_CREATED ' >&2\nprintf -- '-----BEGIN PGP SIGNATURE-----\\n\\nplaceholder\\n-----END PGP SIGNATURE-----\\n'\n",
    );
    git(
        &fixture,
        repo.as_path(),
        &["config", "gpg.program", program.to_str().expect("UTF-8")],
    );
    git(
        &fixture,
        repo.as_path(),
        &["config", "commit.gpgsign", "true"],
    );
    stage_unrelated_work(&fixture, repo.as_path());
    let observed: Observed = run(
        &fixture,
        repo.as_path(),
        &["merge", "--no-edit", "--no-ff", "feature"],
    );
    assert_eq!(observed.code, Some(0), "{}", text(&observed.stderr));
    assert!(
        git_text(&fixture, repo.as_path(), &["cat-file", "commit", "HEAD"]).contains("\ngpgsig "),
        "signed"
    );
    remove_settled(&fixture);
}

/// What:
///  Run `command` to its end like `observe`,
/// and create the file `release` as soon as a wait notice is read from its standard error.
/// Why:
///  A child process held until its release file exists is still running when the wrapper's watcher prints,
/// whatever the host's load,
/// so a control for the notice depends on no sleep and no schedule.
fn observe_releasing_on_notice(
    command: &mut Command,
    release: &Path,
) -> Observed {
    use std::io::{
        BufRead,
        Read,
    };
    command
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    let mut child = spawn_owned(command).expect("process starts");
    let mut standard_output = child.stdout.take().expect("piped stdout");
    // Read concurrently, so a full pipe never blocks the child while this thread waits on its standard error.
    let output_reader = std::thread::spawn(move || {
        let mut bytes: Vec<u8> = Vec::new();
        let _read = standard_output.read_to_end(&mut bytes);
        return bytes;
    });
    let mut errors = std::io::BufReader::new(child.stderr.take().expect("piped stderr"));
    let mut stderr: Vec<u8> = Vec::new();
    loop {
        let line_start: usize = stderr.len();
        if errors
            .read_until(b'\n', &mut stderr)
            .expect("read standard error")
            == 0
        {
            break;
        }
        if stderr[line_start..].starts_with(WAIT_NOTICE_PREFIX) {
            std::fs::write(release, b"").expect("release the held child");
        }
    }
    // What: the bound the command's own line states, read from that line.
    // Why:  this control's command is a wrapped commit under `timeout --signal=KILL 120`, and the wait below keeps the
    //       figure that line already carries rather than one typed here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bound = lineBoundOf(command).kept;
    // ```
    let bound: Duration = line_bound_of(command).kept;
    // What: `wait_within` waits for the child under `bound` and ends it at that bound, answering its status.
    // Why:  `Child::wait` waits with no end, and this control reads only the status: both of the child's pipes were
    //       taken above and read on threads of their own, so no byte of its output waits on this call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const status = waitWithin(child, bound);
    // ```
    let status =
        wait_within(child, bound).expect("process finishes within the bound its own line states");
    assert_ne!(
        status.signal(),
        Some(TIMED_OUT_SIGNAL),
        "the command hit its bound before it ended: {:?}",
        command.get_args().collect::<Vec<&OsStr>>()
    );
    return Observed {
        code: status.code(),
        stdout: output_reader.join().expect("standard output reader"),
        stderr: without_hint_fields(stderr.as_slice()),
    };
}

/// What:
///  A healthy `git commit-tree` that outlasts the notice grace makes the wrapper print its wait notice,
/// and the controls that compare diagnostics leave that notice out.
/// Why:
///  A loaded host makes any step slow,
/// so the notice is correct behaviour and its absence cannot be asserted.
/// A signer
///  that merely sleeps longer than the grace proves nothing about a loaded host,
/// where the wrapper's watcher can resume
///  after the signer has ended and find nothing to announce.
/// The signer stand-in therefore waits for a release file,
///  and the control writes that file only when the notice has reached the wrapper's standard error,
/// so the step is still running when the notice is due on every host.
#[test]
fn a_slow_commit_tree_prints_a_wait_notice_that_the_comparison_leaves_out() {
    /// The notice interval,
    /// in seconds,
    /// and so the grace of the first notice.
    const NOTICE_SECONDS: u64 = 1;
    /// How long the signer stand-in waits for its release at most;
    /// it ends sooner as soon as the release exists,
    /// and only a wrapper that never prints the notice makes it run out,
    /// so that the control fails instead of hanging.
    const HOLD_LIMIT_SECONDS: u64 = 60;
    /// The tenths of a second the signer stand-in sleeps between two looks for its release.
    const LOOK_TENTHS: u64 = 1;
    let fixture: Fixture = fixture("merge-slow-signer");
    let repo: PathBuf = diverged(&fixture, "repo");
    let program: PathBuf = fixture.root.join("slow-gpg");
    let release: PathBuf = fixture.root.join("slow-gpg-release");
    executable(
        program.as_path(),
        format!(
            "#!/bin/sh\ncat > /dev/null\nlooks=0\nwhile [ ! -e '{}' ] && [ \"$looks\" -lt {} ]; do\n  sleep 0.{LOOK_TENTHS}\n  looks=$((looks + 1))\ndone\necho '[GNUPG:] SIG_CREATED ' >&2\nprintf -- '-----BEGIN PGP SIGNATURE-----\\n\\nplaceholder\\n-----END PGP SIGNATURE-----\\n'\n",
            release.display(),
            HOLD_LIMIT_SECONDS * 10 / LOOK_TENTHS
        )
        .as_bytes(),
    );
    git(
        &fixture,
        repo.as_path(),
        &["config", "gpg.program", program.to_str().expect("UTF-8")],
    );
    git(
        &fixture,
        repo.as_path(),
        &["config", "commit.gpgsign", "true"],
    );
    stage_unrelated_work(&fixture, repo.as_path());
    let raw: Observed = observe_releasing_on_notice(
        wrapped_in(
            &fixture,
            repo.as_path(),
            &["merge", "--no-edit", "--no-ff", "feature"],
        )
        .env("CLI_GIT_WAIT_NOTICE_SECONDS", NOTICE_SECONDS.to_string()),
        release.as_path(),
    );
    assert_eq!(raw.code, Some(0), "{}", text(&raw.stderr));
    assert!(
        text(&raw.stderr)
            .contains("monochromatic-git-policy-cli: still waiting for git commit-tree"),
        "the slow step announces itself: {}",
        text(&raw.stderr)
    );
    assert_eq!(
        text(&without_wait_notices(raw.stderr.as_slice())),
        "",
        "nothing else was said"
    );
    remove_settled(&fixture);
}

/// Global options before `merge` (`-c` settings and `-C` directories) reach every query the isolated merge makes.
#[test]
fn global_options_reach_every_query_of_the_merge() {
    let fixture: Fixture = fixture("merge-global-options");
    let repo: PathBuf = diverged(&fixture, "repo");
    stage_unrelated_work(&fixture, repo.as_path());
    std::fs::write(repo.join("sub/s.txt"), b"s staged by another session\n").expect("file");
    git(&fixture, repo.as_path(), &["add", "--", "sub/s.txt"]);
    let configured: Observed = run(
        &fixture,
        repo.as_path(),
        &["-c", "merge.stat=false", "merge", "--no-edit", "feature"],
    );
    assert_eq!(configured.code, Some(0), "{}", text(&configured.stderr));
    assert_eq!(
        text(&configured.stdout),
        "Merge made by the 'ort' strategy.\n",
        "merge.stat=false hides the diffstat"
    );
    assert_eq!(
        git_text(
            &fixture,
            repo.as_path(),
            &["rev-list", "--count", "--merges", "HEAD"]
        ),
        "1\n"
    );
    git(
        &fixture,
        repo.as_path(),
        &["reset", "--hard", "--quiet", "HEAD^"],
    );
    stage_unrelated_work(&fixture, repo.as_path());
    let elsewhere: Observed = run(
        &fixture,
        fixture.root.as_path(),
        &[
            "-C",
            repo.to_str().expect("UTF-8"),
            "merge",
            "--no-edit",
            "feature",
        ],
    );
    assert_eq!(elsewhere.code, Some(0), "{}", text(&elsewhere.stderr));
    assert_eq!(
        git_text(
            &fixture,
            repo.as_path(),
            &["rev-list", "--count", "--merges", "HEAD"]
        ),
        "1\n"
    );
    let reflog: String = git_text(
        &fixture,
        repo.as_path(),
        &["reflog", "show", "--format=%gs", "-1", "HEAD"],
    );
    assert_eq!(reflog, "merge feature: Fast-forward\n");
    remove_settled(&fixture);
}

/// A merge started from a linked worktree whose index holds staged work is completed there.
#[test]
fn a_linked_worktree_with_staged_work_merges_too() {
    let fixture: Fixture = fixture("merge-linked-worktree");
    let repo: PathBuf = diverged(&fixture, "repo");
    let linked: PathBuf = fixture.root.join("linked");
    git(
        &fixture,
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "side",
            linked.to_str().expect("UTF-8"),
            "main",
        ],
    );
    std::fs::write(
        linked.join("u.txt"),
        b"u.txt staged in the linked worktree\n",
    )
    .expect("file");
    git(&fixture, linked.as_path(), &["add", "--", "u.txt"]);
    let observed: Observed = run(
        &fixture,
        linked.as_path(),
        &["merge", "--no-edit", "--no-ff", "feature"],
    );
    assert_eq!(observed.code, Some(0), "{}", text(&observed.stderr));
    assert_eq!(
        git_text(&fixture, linked.as_path(), &["status", "--porcelain=v1"]),
        "M  u.txt\n"
    );
    assert_eq!(
        git_text(
            &fixture,
            linked.as_path(),
            &["rev-list", "--count", "--merges", "HEAD"]
        ),
        "1\n"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "main"]),
        git_text(&fixture, linked.as_path(), &["rev-parse", "main"])
    );
    remove_settled(&fixture);
}

/// Start a merge that a phase marker kills,
/// and return what the killed process left.
fn killed_merge_at(
    fixture: &Fixture,
    repo: &Path,
    phase: &str,
) -> PathBuf {
    let markers: PathBuf = fixture.root.join(format!("markers-{phase}"));
    std::fs::create_dir(&markers).expect("marker directory");
    let signal: String = format!("{phase}:kill:{}", markers.display());
    // What: the wrapped merge as this control built it, kept in a name so its own line can be read for the wait's bound.
    // Why:  the wait keeps the bound the command's line states, and reading the line is how that figure is derived
    //       rather than typed a second time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = wrappedCommit(['merge', '--no-edit', 'feature']).env(PHASE_SIGNAL_VARIABLE, signal);
    // ```
    let mut command: Command =
        wrapped_commit(fixture, repo, &["merge", "--no-edit", "--no-ff", "feature"]);
    command.env(PHASE_SIGNAL_VARIABLE, signal);
    // What: the bound the merge's own line states, read from that line.
    // Why:  a wait that ended at another figure would report a bound the line never made.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bound = lineBoundOf(command).kept;
    // ```
    let bound: Duration = line_bound_of(&command).kept;
    // What: `output_of_within_bound` runs the wrapped merge on this thread and ends it at `bound`.
    // Why:  `Command::output` waits with no end, so a merge that never answers holds the suite; the signal this control
    //       planted arrives long before the bound, and the asserts below read the ending it left.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = outputOfWithinBound(command, bound);
    // ```
    let output: std::process::Output =
        output_of_within_bound(&mut command, bound).expect("the merge starts");
    assert!(
        output.status.signal() == Some(9) || output.status.code() == Some(137),
        "the merge died of the marker: {:?} {}",
        output.status,
        text(&output.stderr)
    );
    assert!(
        markers.join(format!("{phase}.reached")).exists(),
        "{phase} was reached"
    );
    return repo.join(".git/monochromatic-git-policy-cli-merges");
}

/// The merge records in a records directory,
/// which are its `.json` files:
/// the reading of what Git's update left travels beside a record as a `.landed` file,
/// and it is no record of its own.
pub(super) fn records_in(directory: &Path) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(directory)
        .map(|entries| {
            return entries
                .flatten()
                .map(|entry| {
                    return entry.path();
                })
                .filter(|path| {
                    return path.extension().is_some_and(|extension| {
                        return extension == "json";
                    });
                })
                .collect();
        })
        .unwrap_or_default();
    files.sort();
    return files;
}

/// The readings of what Git's update left in a records directory.
pub(super) fn landed_in(directory: &Path) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(directory)
        .map(|entries| {
            return entries
                .flatten()
                .map(|entry| {
                    return entry.path();
                })
                .filter(|path| {
                    return path.extension().is_some_and(|extension| {
                        return extension == "landed";
                    });
                })
                .collect();
        })
        .unwrap_or_default();
    files.sort();
    return files;
}

/// A process killed after it wrote its record and before Git touched the checkout:
/// the next command discards the merge,
/// and the checkout is exactly as it was.
#[test]
fn a_kill_before_the_checkout_changes_is_discarded() {
    let fixture: Fixture = fixture("merge-kill-intent");
    let repo: PathBuf = diverged(&fixture, "repo");
    stage_unrelated_work(&fixture, repo.as_path());
    let before: Snapshot = snapshot(&fixture, repo.as_path());
    let records: PathBuf = killed_merge_at(&fixture, repo.as_path(), "merge-intent");
    assert_eq!(
        records_in(records.as_path()).len(),
        1,
        "the dead merge left its record"
    );
    let status: Observed = run(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    assert_eq!(status.code, Some(0), "{}", text(&status.stderr));
    assert_eq!(
        records_in(records.as_path()),
        Vec::<PathBuf>::new(),
        "recovery removed the record"
    );
    assert_eq!(snapshot(&fixture, repo.as_path()).head, before.head);
    assert_eq!(snapshot(&fixture, repo.as_path()).entries, before.entries);
    assert!(!repo.join(".git/index.lock").exists());
    git(
        &fixture,
        repo.as_path(),
        &["fsck", "--strict", "--no-dangling"],
    );
    let again: Observed = run(
        &fixture,
        repo.as_path(),
        &["merge", "--no-edit", "--no-ff", "feature"],
    );
    assert_eq!(
        again.code,
        Some(0),
        "the merge can be run again: {}",
        text(&again.stderr)
    );
    remove_settled(&fixture);
}

/// A process killed after Git moved the branch and before it removed its record:
/// the next command only removes it.
#[test]
fn a_kill_after_the_branch_moved_leaves_a_consistent_checkout() {
    let fixture: Fixture = fixture("merge-kill-applied");
    let repo: PathBuf = diverged(&fixture, "repo");
    stage_unrelated_work(&fixture, repo.as_path());
    let records: PathBuf = killed_merge_at(&fixture, repo.as_path(), "merge-applied");
    assert_eq!(records_in(records.as_path()).len(), 1);
    assert_eq!(
        landed_in(records.as_path()).len(),
        1,
        "the reading of what Git's update left went beside the record"
    );
    let status: Observed = run(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    assert_eq!(status.code, Some(0), "{}", text(&status.stderr));
    assert_eq!(
        text(&status.stdout)
            .lines()
            .filter(|line| {
                return line.starts_with("M  u.txt")
                    || line.starts_with("A  new.txt")
                    || line.starts_with("D  v.txt");
            })
            .count(),
        3
    );
    assert_eq!(
        text(&status.stdout).lines().count(),
        3,
        "only the other session's work is staged: {}",
        text(&status.stdout)
    );
    assert_eq!(records_in(records.as_path()), Vec::<PathBuf>::new());
    assert_eq!(
        landed_in(records.as_path()),
        Vec::<PathBuf>::new(),
        "the reading goes with the record it belongs to"
    );
    assert_eq!(
        git_text(
            &fixture,
            repo.as_path(),
            &["rev-list", "--count", "--merges", "HEAD"]
        ),
        "1\n"
    );
    git(
        &fixture,
        repo.as_path(),
        &["fsck", "--strict", "--no-dangling"],
    );
    remove_settled(&fixture);
}

/// Git updated the worktree and the index and the process died before the branch moved:
/// the next command finishes the merge,
/// and another session's staged work is untouched.
#[test]
fn a_kill_inside_gits_update_is_completed_by_the_next_command() {
    for stage in ["checkout-and-index", "worktree-only"] {
        let fixture: Fixture = fixture(format!("merge-kill-inside-{stage}").as_str());
        let repo: PathBuf = diverged(&fixture, "repo");
        stage_unrelated_work(&fixture, repo.as_path());
        let staged: String = git_text(
            &fixture,
            repo.as_path(),
            &[
                "--no-optional-locks",
                "ls-files",
                "--stage",
                "--debug",
                "--",
                "u.txt",
            ],
        );
        let records: PathBuf = killed_merge_at(&fixture, repo.as_path(), "merge-intent");
        let record: String =
            std::fs::read_to_string(records_in(records.as_path())[0].as_path()).expect("record");
        let new_oid: String = serde_json::from_str::<serde_json::Value>(record.as_str())
            .expect("record JSON")["newOid"]
            .as_str()
            .expect("newOid")
            .to_owned();
        let old_oid: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"])
            .trim()
            .to_owned();
        if stage == "checkout-and-index" {
            git(
                &fixture,
                repo.as_path(),
                &["read-tree", "-m", "-u", old_oid.as_str(), new_oid.trim()],
            );
        } else {
            std::fs::write(repo.join("f.txt"), b"f.txt feature\n").expect("file");
            std::fs::write(repo.join("g.txt"), b"g.txt feature\n").expect("file");
            std::fs::remove_file(repo.join("gone.txt")).expect("removed by Git");
        }
        let status: Observed = run(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
        assert_eq!(status.code, Some(0), "{stage}: {}", text(&status.stderr));
        assert_eq!(
            git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]).trim(),
            new_oid.trim(),
            "{stage}: the branch moved"
        );
        assert_eq!(
            text(&status.stdout).lines().count(),
            3,
            "{stage}: only the other session's work is staged: {}",
            text(&status.stdout)
        );
        assert_eq!(
            git_text(
                &fixture,
                repo.as_path(),
                &[
                    "--no-optional-locks",
                    "ls-files",
                    "--stage",
                    "--debug",
                    "--",
                    "u.txt"
                ]
            ),
            staged,
            "{stage}: the staged entry is byte-identical"
        );
        assert_eq!(
            records_in(records.as_path()),
            Vec::<PathBuf>::new(),
            "{stage}"
        );
        git(
            &fixture,
            repo.as_path(),
            &["fsck", "--strict", "--no-dangling"],
        );
        remove_settled(&fixture);
    }
}

/// A record damaged the way a power loss damages files:
/// emptied or cut in half,
/// recovery fails closed naming the record and keeps it;
/// deleted,
/// there is nothing to recover and the checkout is whatever Git left.
#[test]
fn a_damaged_record_fails_closed_and_a_missing_one_recovers_nothing() {
    for damage in ["empty", "half", "delete"] {
        let fixture: Fixture = fixture(format!("merge-tear-{damage}").as_str());
        let repo: PathBuf = diverged(&fixture, "repo");
        stage_unrelated_work(&fixture, repo.as_path());
        let records: PathBuf = killed_merge_at(&fixture, repo.as_path(), "merge-intent");
        let record: PathBuf = records_in(records.as_path())[0].clone();
        let bytes: Vec<u8> = std::fs::read(record.as_path()).expect("record");
        match damage {
            "empty" => std::fs::write(record.as_path(), b"").expect("empty it"),
            "half" => std::fs::write(record.as_path(), &bytes[..bytes.len() / 2]).expect("cut it"),
            _ => std::fs::remove_file(record.as_path()).expect("delete it"),
        }
        let status: Observed = run(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
        if damage == "delete" {
            assert_eq!(status.code, Some(0), "{}", text(&status.stderr));
        } else {
            assert_eq!(status.code, Some(2), "{damage}: {}", text(&status.stderr));
            assert!(
                text(&status.stderr).contains("malformed")
                    && text(&status.stderr).contains(record.to_string_lossy().as_ref())
            );
            assert!(record.exists(), "the damaged record is kept for inspection");
        }
        assert_eq!(
            git_text(
                &fixture,
                repo.as_path(),
                &["rev-list", "--count", "--merges", "HEAD"]
            ),
            "0\n",
            "{damage}"
        );
        remove_settled(&fixture);
    }
}

/// A merge that starts while another merge's record is live waits for the landing lock instead of recovering it;
/// here,
/// a record of a live process (this test) is left alone by a command that runs meanwhile.
#[test]
fn a_live_merges_record_is_left_alone() {
    let fixture: Fixture = fixture("merge-live-record");
    let repo: PathBuf = diverged(&fixture, "repo");
    let records: PathBuf = repo.join(".git/monochromatic-git-policy-cli-merges");
    std::fs::create_dir(&records).expect("directory");
    let owner = git_policy_cli::waits_logs_names_and_checksums_used_everywhere::who_owns_a_transaction_folder::owner_record_of_a_folder::current_transaction_owner(
        "0b6c2c1e-6f5b-4d0e-9a55-3f5d8e2f6a10",
        "2026-10-29T00:00:00.000Z",
    )
    .expect("owner");
    let tip: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"])
        .trim()
        .to_owned();
    let intent = git_policy_cli::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::MergeIntent {
        owner,
        repository_root: repo.to_path_buf(),
        target_ref: Some(String::from("refs/heads/main")),
        old_oid: tip.clone(),
        new_oid: tip,
        side_ref: None,
        carried: None,
        typed_ref: None,
        conflict_paths: None,
    };
    let record: PathBuf = git_policy_cli::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::write_merge_intent(
        repo.join(".git").as_path(),
        &intent,
    )
    .expect("record");
    let status: Observed = run(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    assert_eq!(status.code, Some(0), "{}", text(&status.stderr));
    assert!(record.exists(), "a running merge's record is not recovered");
    remove_settled(&fixture);
}

/// `merge.ff=only` refuses a merge that cannot fast-forward,
/// which is native Git's answer;
/// `--no-ff` and `--ff` on the command line choose otherwise,
/// and the wrapper completes those over staged work as native Git does on a clean copy.
#[test]
fn merge_ff_only_is_native_gits_unless_the_command_line_chooses() {
    let cases: [(&str, &[&str]); 3] = [
        ("default", &["feature"]),
        ("no-ff", &["--no-ff", "feature"]),
        ("ff", &["--ff", "feature"]),
    ];
    for (name, arguments) in cases {
        let fixture: Fixture = fixture(format!("merge-ff-only-{name}").as_str());
        let dirty: PathBuf = diverged(&fixture, "dirty");
        git(&fixture, dirty.as_path(), &["config", "merge.ff", "only"]);
        let clean: PathBuf = copy_of(&fixture, dirty.as_path(), "clean");
        stage_unrelated_work(&fixture, dirty.as_path());
        let mut merge: Vec<&str> = vec!["merge", "--no-edit"];
        merge.extend_from_slice(arguments);
        let ours: Observed = run(&fixture, dirty.as_path(), merge.as_slice());
        let theirs: Observed = native(&fixture, clean.as_path(), merge.as_slice());
        assert_eq!(
            theirs.code == Some(0),
            name != "default",
            "{name}: native Git on the clean copy"
        );
        assert_eq!(
            (ours.code, text(&ours.stdout)),
            (theirs.code, text(&theirs.stdout)),
            "{name}: {}",
            text(&ours.stderr)
        );
        if theirs.code == Some(0) {
            assert_eq!(
                commit_shape(&fixture, dirty.as_path()),
                commit_shape(&fixture, clean.as_path()),
                "{name}"
            );
        } else {
            assert_eq!(
                text(&ours.stderr),
                text(&theirs.stderr),
                "{name}: native Git's words"
            );
        }
        remove_settled(&fixture);
    }
}

/// What:
///  The directory a global `-C` names,
/// relative to where the command runs,
/// reaches the merge's own steps:
/// an untracked file in the merge's way is carried,
/// and the write finds it from that same directory.
/// Why:
///   The queries and the writes of a merge run from one place,
/// and a relative `-C` that reached only some of them would carry the bytes into a path nothing reads.
#[test]
fn a_relative_directory_option_carries_a_merge_over_an_untracked_file() {
    let fixture: Fixture = fixture("merge-carries-untracked-relative");
    let repo: PathBuf = diverged(&fixture, "repo");
    stage_unrelated_work(&fixture, repo.as_path());
    std::fs::create_dir(repo.join("dir")).expect("directory");
    std::fs::write(repo.join("dir/new.txt"), b"an untracked file in the way\n").expect("file");
    let observed: Observed = run(
        &fixture,
        fixture.root.as_path(),
        &["-C", "repo", "merge", "--no-edit", "feature"],
    );
    assert_eq!(observed.code, Some(0), "{}", text(&observed.stderr));
    assert_eq!(
        git_text(
            &fixture,
            repo.as_path(),
            &["rev-list", "--count", "--merges", "HEAD"]
        ),
        "1\n",
        "the merge was made"
    );
    let text_at: String = std::fs::read_to_string(repo.join("dir/new.txt")).expect("the file");
    assert!(
        text_at.contains("an untracked file in the way") && text_at.contains("<<<<<<<"),
        "both sides are in the file: {text_at}"
    );
    assert_eq!(
        records_in(
            repo.join(".git/monochromatic-git-policy-cli-merges")
                .as_path()
        ),
        Vec::<PathBuf>::new(),
        "the record is removed"
    );
    remove_settled(&fixture);
}

/// A merge that starts while a dead merge's record is waiting recovers it first,
/// before it looks at the staged work:
/// the half-applied checkout of the dead merge would otherwise read as another session's staged paths.
#[test]
fn a_merge_recovers_a_dead_merge_before_it_checks_the_staged_work() {
    let fixture: Fixture = fixture("merge-recovers-before-merging");
    let repo: PathBuf = diverged(&fixture, "repo");
    stage_unrelated_work(&fixture, repo.as_path());
    let staged: String = git_text(
        &fixture,
        repo.as_path(),
        &[
            "--no-optional-locks",
            "ls-files",
            "--stage",
            "--debug",
            "--",
            "u.txt",
        ],
    );
    let records: PathBuf = killed_merge_at(&fixture, repo.as_path(), "merge-intent");
    let record: String =
        std::fs::read_to_string(records_in(records.as_path())[0].as_path()).expect("record");
    let new_oid: String = serde_json::from_str::<serde_json::Value>(record.as_str())
        .expect("record JSON")["newOid"]
        .as_str()
        .expect("newOid")
        .to_owned();
    let old_oid: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"])
        .trim()
        .to_owned();
    git(
        &fixture,
        repo.as_path(),
        &["read-tree", "-m", "-u", old_oid.as_str(), new_oid.as_str()],
    );
    let again: Observed = run(
        &fixture,
        repo.as_path(),
        &["merge", "--no-edit", "--no-ff", "feature"],
    );
    assert_eq!(
        (again.code, text(&again.stdout)),
        (Some(0), String::from("Already up to date.\n")),
        "{}",
        text(&again.stderr)
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]).trim(),
        new_oid,
        "the dead merge was finished"
    );
    assert_eq!(records_in(records.as_path()), Vec::<PathBuf>::new());
    assert_eq!(
        git_text(
            &fixture,
            repo.as_path(),
            &[
                "--no-optional-locks",
                "ls-files",
                "--stage",
                "--debug",
                "--",
                "u.txt"
            ]
        ),
        staged,
        "the staged entry is byte-identical"
    );
    assert_eq!(
        git_text(
            &fixture,
            repo.as_path(),
            &["rev-list", "--count", "--merges", "HEAD"]
        ),
        "1\n"
    );
    remove_settled(&fixture);
}

/// A pseudo-terminal:
/// the master end the test keeps open,
/// and the slave end a child can use as a terminal.
struct Terminal {
    /// Kept so the slave stays open for the child's whole run.
    _master: std::fs::File,
    /// What the child's standard streams are made from.
    slave: std::fs::File,
}

/// Open a new pseudo-terminal.
fn terminal() -> Terminal {
    use std::os::fd::FromRawFd;
    use std::os::unix::fs::OpenOptionsExt;
    // SAFETY: `posix_openpt` returns a new descriptor that nothing else owns, which `File` takes over at once; the
    // other calls only read or change that descriptor.
    let (master, descriptor): (std::fs::File, libc::c_int) = unsafe {
        let descriptor: libc::c_int = libc::posix_openpt(libc::O_RDWR | libc::O_NOCTTY);
        assert!(descriptor >= 0, "a pseudo-terminal is opened");
        let master: std::fs::File = std::fs::File::from_raw_fd(descriptor);
        assert_eq!(libc::grantpt(descriptor), 0, "the slave is granted");
        assert_eq!(libc::unlockpt(descriptor), 0, "the slave is unlocked");
        (master, descriptor)
    };
    let name: std::ffi::CString = pseudo_terminal_slave_name(descriptor);
    let path: &str = name.to_str().expect("a UTF-8 terminal name");
    let slave: std::fs::File = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .custom_flags(libc::O_NOCTTY)
        .open(path)
        .expect("the slave opens");
    return Terminal {
        _master: master,
        slave,
    };
}

/// Run a wrapped command with the given standard input and output,
/// standard error piped,
/// and an editor named,
/// to its end.
fn run_on(
    fixture: &Fixture,
    repo: &Path,
    arguments: &[&str],
    streams: (std::process::Stdio, std::process::Stdio),
    editor: &Path,
) -> Observed {
    use std::io::Read;
    let (input, output) = streams;
    // What: the wrapped merge as this control built it, kept in a name so its own line can be read for the wait's bound.
    // Why:  the wait below keeps the bound the command's line states rather than one typed here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = wrappedIn(repo, arguments).env('GIT_EDITOR', editor).stdin(input).stdout(output).stderr('piped');
    // ```
    let mut command: Command = wrapped_in(fixture, repo, arguments);
    command
        .env("GIT_EDITOR", editor)
        .stdin(input)
        .stdout(output)
        .stderr(std::process::Stdio::piped());
    // What: the bound the merge's own line states, read from that line.
    // Why:  the wait below ends the merge at the figure its line already carries.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bound = lineBoundOf(command).kept;
    // ```
    let bound: Duration = line_bound_of(&command).kept;
    let mut child: Child = spawn_owned(&mut command).expect("process starts");
    // What: each pipe the child was given, read to its end on a thread of its own.
    // Why:  a merge that writes more than a pipe holds would be blocked by this thread's own wait, so both pipes are
    //       read while it runs; the caller's other streams (a terminal, a file, nothing) give no pipe to read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const drained = (pipe) => pipe === undefined ? undefined : spawnThread(() => pipe.readAll());
    // ```
    let stdout_reader = child.stdout.take().map(|mut pipe| {
        return std::thread::spawn(move || {
            let mut bytes: Vec<u8> = Vec::new();
            let _read = pipe.read_to_end(&mut bytes);
            return bytes;
        });
    });
    let stderr_reader = child.stderr.take().map(|mut pipe| {
        return std::thread::spawn(move || {
            let mut bytes: Vec<u8> = Vec::new();
            let _read = pipe.read_to_end(&mut bytes);
            return bytes;
        });
    });
    // What: `wait_within` waits for the merge under `bound` and ends it at that bound, answering its status.
    // Why:  `wait_with_output` waits for the child with no end, and a merge whose editor never returns would hold the
    //       whole suite; the bytes its two pipes hold are read by the threads above and never by this wait.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const status = waitWithin(child, bound);   // throws when the bound ended the merge
    // ```
    let status =
        wait_within(child, bound).expect("the merge finishes within the bound its own line states");
    return Observed {
        code: status.code(),
        stdout: stdout_reader
            .map(|reader| return reader.join().expect("standard output reader"))
            .unwrap_or_default(),
        stderr: stderr_reader
            .map(|reader| return reader.join().expect("standard error reader"))
            .unwrap_or_default(),
    };
}

/// What:
///  Without `--no-edit` or `GIT_MERGE_AUTOEDIT`,
/// a merge opens an editor only when standard input and output are one terminal (`default_edit_option`).
/// Why:
///   Native Git refuses such a merge over the staged work before it opens the editor,
/// so the wrapper opens the editor itself when the streams are one terminal,
/// and completes the merge with Git's own message in every other arrangement.
/// The line the editor wrote is the proof that it opened,
/// and the staged work stays staged in every case.
#[test]
fn the_editor_opens_only_when_input_and_output_are_one_terminal() {
    let one: Terminal = terminal();
    let other: Terminal = terminal();
    let same = || -> (std::process::Stdio, std::process::Stdio) {
        return (
            std::process::Stdio::from(one.slave.try_clone().expect("duplicate")),
            std::process::Stdio::from(one.slave.try_clone().expect("duplicate")),
        );
    };
    let two = || -> (std::process::Stdio, std::process::Stdio) {
        return (
            std::process::Stdio::from(one.slave.try_clone().expect("duplicate")),
            std::process::Stdio::from(other.slave.try_clone().expect("duplicate")),
        );
    };
    let input_only = || -> (std::process::Stdio, std::process::Stdio) {
        return (
            std::process::Stdio::from(one.slave.try_clone().expect("duplicate")),
            std::process::Stdio::piped(),
        );
    };
    let output_only = || -> (std::process::Stdio, std::process::Stdio) {
        return (
            std::process::Stdio::null(),
            std::process::Stdio::from(one.slave.try_clone().expect("duplicate")),
        );
    };
    let neither = || -> (std::process::Stdio, std::process::Stdio) {
        return (std::process::Stdio::null(), std::process::Stdio::piped());
    };
    let cases: [(
        &str,
        &dyn Fn() -> (std::process::Stdio, std::process::Stdio),
        bool,
    ); 5] = [
        ("one terminal", &same, true),
        ("two terminals", &two, false),
        ("terminal input only", &input_only, false),
        ("terminal output only", &output_only, false),
        ("no terminal", &neither, false),
    ];
    for (name, streams, opens_editor) in cases {
        let fixture: Fixture = fixture(format!("merge-editor-{}", name.replace(' ', "-")).as_str());
        let repo: PathBuf = diverged(&fixture, "repo");
        stage_unrelated_work(&fixture, repo.as_path());
        let before: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]);
        let editor: PathBuf = fixture.root.join("editor");
        executable(
            editor.as_path(),
            b"#!/bin/sh\nprintf 'written in the editor\\n' >> \"$1\"\n",
        );
        let observed: Observed = run_on(
            &fixture,
            repo.as_path(),
            &["merge", "feature"],
            streams(),
            editor.as_path(),
        );
        assert_eq!(
            observed.code,
            Some(0),
            "{name}: the staged work is carried: {}",
            text(&observed.stderr)
        );
        assert_ne!(
            git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]),
            before,
            "{name}: merged: {}",
            text(&observed.stderr)
        );
        let message: String = git_text(&fixture, repo.as_path(), &["log", "-1", "--format=%B"]);
        assert_eq!(
            message.contains("written in the editor"),
            opens_editor,
            "{name}: {}",
            text(&observed.stderr)
        );
        assert_eq!(
            git_text(
                &fixture,
                repo.as_path(),
                &["status", "--porcelain=v1", "--", "u.txt"]
            ),
            "M  u.txt\n",
            "{name}: the staged work is still staged: {}",
            text(&observed.stderr)
        );
        remove_settled(&fixture);
    }
}

/// What:
///  The Git starts of a wrapped true merge over staged work,
/// recorded by a stand-in that runs the real Git.
/// Why:
///   The owner's rule is that no Git start of the wrapper gets `--quiet` or `-q`.
/// The merge the wrapper completes ends in a
///  fast-forward of the checkout to the merge commit it built (Git 2.56.0 `builtin/merge.c` reads the option as less
///  output and nothing else),
/// and that start is looked at.
/// The stand-in stands where the wrapper looks for the real Git,
/// ahead of the conventional locations,
/// so every start the wrapper makes passes through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await wrapped(['merge', 'feature'], dirty, { realGit: recordingGit }); expect(startsWith('--ff-only')).toHaveLength(1); expect(quietAmong(startsWith('--ff-only'))).toEqual([]);
/// ```
#[test]
fn the_fast_forward_to_the_merge_commit_starts_without_quiet() {
    let fixture: Fixture = fixture("merge-no-quiet");
    let dirty: PathBuf = diverged(&fixture, "dirty");
    stage_unrelated_work(&fixture, dirty.as_path());
    let log: PathBuf = fixture.root.join("git-starts.log");
    let spy_directory: PathBuf = fixture.root.join("spy");
    std::fs::create_dir(&spy_directory).expect("stand-in directory");
    let script: String = format!(
        "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{}'\nexec {} \"$@\"\n",
        log.display(),
        crate::support_program_names_and_time_bound::REAL_GIT
    );
    executable(spy_directory.join("git").as_path(), script.as_bytes());
    let mut path: std::ffi::OsString = fixture.root.join("bin").into_os_string();
    path.push(":");
    path.push(spy_directory.as_os_str());
    let observed: Observed = observe(
        wrapped_in(&fixture, dirty.as_path(), &["merge", "feature"]).env("PATH", path),
        b"",
    );
    assert_eq!(observed.code, Some(0), "{}", text(&observed.stderr));
    let starts: Vec<String> = std::fs::read_to_string(&log)
        .expect("the stand-in saw the starts")
        .lines()
        .map(String::from)
        .collect();
    let forwards: Vec<&String> = starts
        .iter()
        .filter(|start| {
            return start.split(' ').any(|word| {
                return word == "--ff-only";
            });
        })
        .collect();
    assert_eq!(
        forwards.len(),
        1,
        "one fast-forward of the checkout: {starts:?}"
    );
    for start in forwards {
        assert!(
            !start.split(' ').any(|word| {
                return word == "--quiet" || word == "-q";
            }),
            "the fast-forward carries neither --quiet nor -q: {start}"
        );
    }
    remove_settled(&fixture);
}

/// What:
///  What Git says of the wrapper's own fast-forward reaches the journal,
/// and the person's merge prints what native Git's does.
/// Why:
///   The owner dropped `--quiet` from every run the wrapper starts,
/// so the fast-forward says "Updating a..b" and "Fast-forward";
///  those words are about the wrapper's step,
/// not the merge the person asked for,
/// whose output is compared with native Git's in `the_merge_equals_what_native_git_writes_on_a_clean_checkout`.
/// They go to the journal,
/// as one entry that names the command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { stdout } = await wrapped(['merge', 'feature'], dirty, { journal }); expect(stdout).not.toContain('Fast-forward'); expect(await journal.next()).toContain('Fast-forward');
/// ```
#[test]
fn what_git_says_of_the_fast_forward_reaches_the_journal_and_not_the_person() {
    use std::os::linux::net::SocketAddrExt;
    let fixture: Fixture = fixture("merge-words");
    let dirty: PathBuf = diverged(&fixture, "dirty");
    stage_unrelated_work(&fixture, dirty.as_path());
    let name: String = format!("cli-git-test-journal-merge-{}", std::process::id());
    let address = std::os::unix::net::SocketAddr::from_abstract_name(name.as_bytes())
        .expect("an abstract address");
    let receiver =
        std::os::unix::net::UnixDatagram::bind_addr(&address).expect("bind the journal stand-in");
    receiver
        .set_read_timeout(Some(std::time::Duration::from_secs(5)))
        .expect("a read timeout");
    let observed: Observed = observe(
        wrapped_in(&fixture, dirty.as_path(), &["merge", "feature"]).env(
            git_policy_cli::waits_logs_names_and_checksums_used_everywhere::sending_log_entries_to_the_system_journal::journald_native_the_sink::TEST_SOCKET_VARIABLE,
            format!("@{name}"),
        ),
        b"",
    );
    assert_eq!(observed.code, Some(0), "{}", text(&observed.stderr));
    assert!(
        !text(&observed.stdout).contains("Fast-forward"),
        "{}",
        text(&observed.stdout)
    );
    assert!(
        text(&observed.stdout).contains("Merge made by the 'ort' strategy."),
        "{}",
        text(&observed.stdout)
    );
    let mut said: Option<String> = None;
    let mut buffer: Vec<u8> = vec![0; 65_536];
    while said.is_none() {
        let length: usize = receiver
            .recv(buffer.as_mut_slice())
            .expect("the entry about the fast-forward reached the journal stand-in");
        let entry: String = String::from_utf8_lossy(&buffer[..length]).into_owned();
        if entry.contains("git merge --ff-only --no-edit") && entry.contains(" said: ") {
            said = Some(entry);
        }
    }
    assert!(said.is_some_and(|entry| {
        return entry.contains("Fast-forward");
    }));
    remove_settled(&fixture);
}

/// What:
///  `--no-summary` hides the end-of-merge diffstat,
///  and `--summary` prints it even with `merge.stat=false`,
///  as native Git 2.56.0 does (measured:
/// `git merge -h` documents `--[no-]summary` as a synonym to `--stat`).
/// Why:
///  The isolated merge prints the diffstat this command line asks for;
///  reading these two switches as no-ops printed the diffstat native Git suppresses,
///  and dropped the one native Git prints.
#[test]
fn the_summary_switches_decide_the_printed_diffstat() {
    let fixture: Fixture = fixture("merge-summary-switches");
    let repo: PathBuf = diverged(&fixture, "repo");
    stage_unrelated_work(&fixture, repo.as_path());
    let hidden: Observed = run(
        &fixture,
        repo.as_path(),
        &["merge", "--no-edit", "--no-summary", "feature"],
    );
    assert_eq!(hidden.code, Some(0), "{}", text(&hidden.stderr));
    assert_eq!(
        text(&hidden.stdout),
        "Merge made by the 'ort' strategy.\n",
        "--no-summary hides the diffstat, as native Git does"
    );
    assert_eq!(
        git_text(
            &fixture,
            repo.as_path(),
            &["rev-list", "--count", "--merges", "HEAD"]
        ),
        "1\n"
    );
    git(
        &fixture,
        repo.as_path(),
        &["reset", "--hard", "--quiet", "HEAD^"],
    );
    stage_unrelated_work(&fixture, repo.as_path());
    let shown: Observed = run(
        &fixture,
        repo.as_path(),
        &[
            "-c",
            "merge.stat=false",
            "merge",
            "--no-edit",
            "--summary",
            "feature",
        ],
    );
    assert_eq!(shown.code, Some(0), "{}", text(&shown.stderr));
    assert!(
        text(&shown.stdout).starts_with("Merge made by the 'ort' strategy.\n")
            && text(&shown.stdout).contains(" | "),
        "--summary prints the diffstat even with merge.stat=false, as native Git does: {}",
        text(&shown.stdout)
    );
    remove_settled(&fixture);
}

/// What:
///  A file set back to an earlier commit's bytes,
///  staged or unstaged,
///  which a clean merge would have written markers into,
///  keeps the person's bytes whole,
///  is named on standard error,
///  and the merge still lands with exit status 0.
#[test]
fn a_file_set_back_on_purpose_is_kept_whole_by_the_built_program() {
    for staged in [true, false] {
        let fixture: Fixture = fixture(format!("merge-set-back-program-{staged}").as_str());
        let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
        std::fs::write(repo.join("a.txt"), b"one\nD\nthree\n").expect("earlier");
        git(&fixture, repo.as_path(), &["add", "--", "a.txt"]);
        git(
            &fixture,
            repo.as_path(),
            &["commit", "--quiet", "--message=earlier"],
        );
        let earlier: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"])
            .trim()
            .to_owned();
        std::fs::write(repo.join("a.txt"), b"one\nB\nthree\n").expect("head");
        git(
            &fixture,
            repo.as_path(),
            &["commit", "--quiet", "--all", "--message=head"],
        );
        git(
            &fixture,
            repo.as_path(),
            &["switch", "--quiet", "--create", "feature"],
        );
        std::fs::write(repo.join("a.txt"), b"one\nT\nthree\n").expect("topic");
        git(
            &fixture,
            repo.as_path(),
            &["commit", "--quiet", "--all", "--message=topic"],
        );
        git(&fixture, repo.as_path(), &["switch", "--quiet", "main"]);
        std::fs::write(repo.join("a.txt"), b"one\nD\nthree\n").expect("set back");
        if staged {
            git(&fixture, repo.as_path(), &["add", "--", "a.txt"]);
        }
        let short_earlier: String = git_text(
            &fixture,
            repo.as_path(),
            &["rev-parse", "--short", earlier.as_str()],
        )
        .trim()
        .to_owned();
        let observed: Observed = run(
            &fixture,
            repo.as_path(),
            &["merge", "--no-edit", "--no-ff", "feature"],
        );
        let said: String = text(&observed.stderr);
        assert_eq!(observed.code, Some(0), "{said}");
        assert!(said.contains("a.txt"), "names the file: {said}");
        assert!(
            said.contains("holds what commit") && said.contains(short_earlier.as_str()),
            "names the commit: {said}"
        );
        assert!(said.contains("The merge's version of a.txt is in the merge commit and was not written into the file"), "says where the merge's version is: {said}");
        assert!(
            said.contains("git restore --")
                && said.contains("a.txt")
                && said.contains("takes the merged content"),
            "names restore: {said}"
        );
        assert!(
            said.contains("git commit --message <message> --") && said.contains("keeps this one"),
            "names commit: {said}"
        );
        assert_eq!(
            std::fs::read(repo.join("a.txt")).expect("file"),
            b"one\nD\nthree\n",
            "every byte is kept"
        );
        assert_eq!(
            git_text(&fixture, repo.as_path(), &["show", "HEAD:a.txt"]),
            "one\nT\nthree",
            "merge commit holds the merge's content"
        );
        assert_eq!(
            git_text(&fixture, repo.as_path(), &["show", ":a.txt"]),
            if staged {
                "one\nD\nthree"
            } else {
                "one\nT\nthree"
            },
            "the staged layer stays staged and the unsaved layer stays unsaved"
        );
        if staged {
            git(
                &fixture,
                repo.as_path(),
                &[
                    "restore",
                    "--no-enforce-worktree",
                    "--source=HEAD",
                    "--",
                    "a.txt",
                ],
            );
        } else {
            git(
                &fixture,
                repo.as_path(),
                &[
                    "restore",
                    "--no-enforce-worktree",
                    "--source=HEAD",
                    "--staged",
                    "--worktree",
                    "--",
                    "a.txt",
                ],
            );
        }
        assert_eq!(
            std::fs::read(repo.join("a.txt")).expect("file"),
            b"one\nT\nthree\n",
            "git restore gives the merged content"
        );
        remove_settled(&fixture);
    }
}

/// An ordinary commit writes and removes no file on disk for the cases a person meets every day.
#[test]
fn an_ordinary_commit_touches_no_file_on_disk() {
    // 1. git rm --cached keeps the untracked file.
    {
        let fixture: Fixture = fixture("commit-rm-cached-keeps");
        let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
        std::fs::write(repo.join("settings.local"), b"local\n").expect("file");
        git(&fixture, repo.as_path(), &["add", "--", "settings.local"]);
        git(
            &fixture,
            repo.as_path(),
            &["commit", "--quiet", "--message=base"],
        );
        git(
            &fixture,
            repo.as_path(),
            &["rm", "--cached", "--quiet", "--", "settings.local"],
        );
        let out: Observed = run_commit(
            &fixture,
            repo.as_path(),
            &["commit", "--no-only", "--quiet", "--message=untrack"],
        );
        assert_eq!(out.code, Some(0), "{}", text(&out.stderr));
        assert_eq!(
            std::fs::read(repo.join("settings.local")).expect("kept"),
            b"local\n"
        );
        remove_settled(&fixture);
    }
    // 2. git apply --cached with the old bytes on disk leaves the file alone.
    {
        let fixture: Fixture = fixture("commit-apply-cached-keeps");
        let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
        std::fs::write(repo.join("a.txt"), b"old\n").expect("file");
        git(&fixture, repo.as_path(), &["add", "--", "a.txt"]);
        git(
            &fixture,
            repo.as_path(),
            &["commit", "--quiet", "--message=base"],
        );
        let patch: PathBuf = fixture.root.join("change.patch");
        std::fs::write(
            &patch,
            b"diff --git a/a.txt b/a.txt\n--- a/a.txt\n+++ b/a.txt\n@@ -1 +1 @@\n-old\n+new\n",
        )
        .expect("patch");
        git(
            &fixture,
            repo.as_path(),
            &["apply", "--cached", patch.to_str().expect("path")],
        );
        let out: Observed = run_commit(
            &fixture,
            repo.as_path(),
            &["commit", "--no-only", "--quiet", "--message=patch"],
        );
        assert_eq!(out.code, Some(0), "{}", text(&out.stderr));
        assert_eq!(std::fs::read(repo.join("a.txt")).expect("file"), b"old\n");
        remove_settled(&fixture);
    }
    // 3. A staged mode change only leaves the worktree mode as it was.
    {
        let fixture: Fixture = fixture("commit-mode-change-keeps");
        let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
        std::fs::write(repo.join("a.txt"), b"same\n").expect("file");
        git(&fixture, repo.as_path(), &["add", "--", "a.txt"]);
        git(
            &fixture,
            repo.as_path(),
            &["commit", "--quiet", "--message=base"],
        );
        git(
            &fixture,
            repo.as_path(),
            &["update-index", "--chmod=+x", "--", "a.txt"],
        );
        let out: Observed = run_commit(
            &fixture,
            repo.as_path(),
            &["commit", "--quiet", "--message=mode", "--", "a.txt"],
        );
        assert_eq!(out.code, Some(0), "{}", text(&out.stderr));
        use std::os::unix::fs::PermissionsExt as _;
        let mode = std::fs::metadata(repo.join("a.txt"))
            .expect("file")
            .permissions()
            .mode()
            & 0o111;
        assert_eq!(mode, 0, "the worktree file was not chmodded by the commit");
        remove_settled(&fixture);
    }
    // 4. A symlink replaced in the index by a regular file keeps the file on disk.
    {
        let fixture: Fixture = fixture("commit-symlink-to-file-keeps");
        let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
        std::os::unix::fs::symlink("target", repo.join("link")).expect("link");
        git(&fixture, repo.as_path(), &["add", "--", "link"]);
        git(
            &fixture,
            repo.as_path(),
            &["commit", "--quiet", "--message=base"],
        );
        std::fs::remove_file(repo.join("link")).expect("remove link");
        std::fs::write(repo.join("link"), b"file now\n").expect("file");
        git(&fixture, repo.as_path(), &["add", "--", "link"]);
        let out: Observed = run_commit(
            &fixture,
            repo.as_path(),
            &["commit", "--quiet", "--message=type", "--", "link"],
        );
        assert_eq!(out.code, Some(0), "{}", text(&out.stderr));
        assert_eq!(
            std::fs::read(repo.join("link")).expect("file"),
            b"file now\n"
        );
        remove_settled(&fixture);
    }
}

/// Runs one real Git command and answers what it printed,
/// whatever its exit status.
fn native_git_observed(
    fixture: &Fixture,
    repo: &Path,
    arguments: &[&str],
) -> Observed {
    let mut command: Command = direct(fixture);
    command.current_dir(repo).args(arguments);
    return observe(&mut command, b"");
}

/// A repository whose main and feature both change `a.txt`,
/// plus `victim.txt`.
fn conflicted_merge_with_victim(name: &str) -> (Fixture, PathBuf) {
    let fixture: Fixture = fixture(name);
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    std::fs::write(repo.join("a.txt"), b"base\n").expect("a");
    std::fs::write(repo.join("victim.txt"), b"keep me\n").expect("victim");
    git(
        &fixture,
        repo.as_path(),
        &["add", "--", "a.txt", "victim.txt"],
    );
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    git(
        &fixture,
        repo.as_path(),
        &["switch", "--quiet", "--create", "feature"],
    );
    std::fs::write(repo.join("a.txt"), b"feature\n").expect("feature");
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=feature"],
    );
    git(&fixture, repo.as_path(), &["switch", "--quiet", "main"]);
    std::fs::write(repo.join("a.txt"), b"main\n").expect("main");
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=main"],
    );
    return (fixture, repo);
}

/// What:
///  A conflicted merge concluded by `git commit` keeps a file the person untracked with `git rm --cached`.
#[test]
fn a_conflicted_merge_commit_after_rm_cached_keeps_the_file() {
    let (fixture, repo) = conflicted_merge_with_victim("merge-commit-rm-cached");
    let merged: Observed = native_git_observed(
        &fixture,
        repo.as_path(),
        &["merge", "--no-edit", "--no-ff", "feature"],
    );
    assert_ne!(merged.code, Some(0), "the merge conflicted");
    git(
        &fixture,
        repo.as_path(),
        &["rm", "--cached", "--quiet", "--", "victim.txt"],
    );
    let committed: Observed = run_commit(&fixture, repo.as_path(), &["commit", "--no-edit"]);
    assert_eq!(committed.code, Some(0), "{}", text(&committed.stderr));
    assert_eq!(
        std::fs::read(repo.join("victim.txt")).expect("kept"),
        b"keep me\n"
    );
    remove_settled(&fixture);
}

/// What:
///  A conflicted cherry-pick continued by `git commit` keeps a file the person untracked with `git rm --cached`.
#[test]
fn a_conflicted_cherry_pick_commit_after_rm_cached_keeps_the_file() {
    let (fixture, repo) = conflicted_merge_with_victim("cherry-pick-commit-rm-cached");
    git(&fixture, repo.as_path(), &["switch", "--quiet", "feature"]);
    let pick: Observed = native_git_observed(&fixture, repo.as_path(), &["cherry-pick", "main"]);
    assert_ne!(pick.code, Some(0), "the pick conflicted");
    git(
        &fixture,
        repo.as_path(),
        &["rm", "--cached", "--quiet", "--", "victim.txt"],
    );
    let committed: Observed = run_commit(&fixture, repo.as_path(), &["commit", "--no-edit"]);
    assert_eq!(committed.code, Some(0), "{}", text(&committed.stderr));
    assert_eq!(
        std::fs::read(repo.join("victim.txt")).expect("kept"),
        b"keep me\n"
    );
    remove_settled(&fixture);
}

/// What:
///  A final-newline correction keeps a file's 0600 permissions.
#[test]
fn a_correction_keeps_file_permissions() {
    use std::os::unix::fs::PermissionsExt as _;
    let fixture: Fixture = fixture("commit-correction-keeps-mode");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    std::fs::write(repo.join("a.txt"), b"one\n").expect("base");
    git(&fixture, repo.as_path(), &["add", "--", "a.txt"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    std::fs::write(repo.join("a.txt"), b"one\ntwo").expect("no newline");
    std::fs::set_permissions(repo.join("a.txt"), std::fs::Permissions::from_mode(0o600))
        .expect("mode");
    let out: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--message=second", "--", "a.txt"],
    );
    assert_eq!(out.code, Some(0), "{}", text(&out.stderr));
    assert_eq!(
        std::fs::read(repo.join("a.txt")).expect("file"),
        b"one\ntwo\n"
    );
    let mode: u32 = std::fs::metadata(repo.join("a.txt"))
        .expect("file")
        .permissions()
        .mode()
        & 0o7777;
    assert_eq!(mode, 0o600, "0600 stays 0600");
    remove_settled(&fixture);
}

/// A repository with one file whose edit lacks its final newline.
fn newline_correction_repository(name: &str) -> (Fixture, PathBuf) {
    let fixture: Fixture = fixture(name);
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    std::fs::write(repo.join("a.txt"), b"one\n").expect("base");
    git(&fixture, repo.as_path(), &["add", "--", "a.txt"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    std::fs::write(repo.join("a.txt"), b"one\ntwo").expect("no newline");
    return (fixture, repo);
}

/// What:
///  A correction cut off between the landing and the write is written by the next command,
///  and is not written when the file was edited meanwhile.
#[test]
fn a_cut_off_correction_is_written_next_and_not_over_an_edit() {
    use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::FAULT_VARIABLE;
    let cases: [(bool, &[u8]); 2] = [(false, b"one\ntwo\n"), (true, b"one\ntwo\nmine\n")];
    for (edited, expected) in cases {
        let (fixture, repo) = newline_correction_repository(if edited {
            "cut-off-correction-edited"
        } else {
            "cut-off-correction"
        });
        let mut command: Command = wrapped_commit(
            &fixture,
            repo.as_path(),
            &["commit", "--message=second", "--", "a.txt"],
        );
        command.env(FAULT_VARIABLE, "after-ref");
        let killed: Observed = observe(&mut command, b"");
        let _ = killed;
        if edited {
            std::fs::write(repo.join("a.txt"), b"one\ntwo\nmine\n").expect("person edit");
        }
        let next: Observed = run_commit(
            &fixture,
            repo.as_path(),
            &["commit", "--allow-empty", "--message=next"],
        );
        assert_eq!(next.code, Some(0), "{}", text(&next.stderr));
        assert_eq!(std::fs::read(repo.join("a.txt")).expect("file"), expected);
        remove_settled(&fixture);
    }
}
