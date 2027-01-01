//! What:
//!  A `git merge` through the built executable in a linked worktree where the merge conflicts in one file
//! while another file holds uncommitted work,
//! or a commit of it is on its way.
//! Why:
//!  Nobody should wait for another file's commit before they merge (`SPEC.md`,
//! "A conflict beside staged files"),
//! and the other file's bytes,
//! staged entry and mode have to come through,
//! also when the merge is killed between two of its steps.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! write('a.txt', 'edit'); git(['add', 'a.txt']); const ran = await wrapped(['merge', '--no-edit', 'feature']);
//! expect(ran.code).toBe(1); expect(unmerged()).toEqual(['b.txt']); expect(entry('a.txt')).toBe(before);
//! ```

use super::commit::{
    git_text,
    remove_settled,
    wrapped_commit,
};
use super::merge_carries_edits::{
    run,
    said,
    status,
    text_at,
};
use super::service_commit::{
    Running,
    runtime_for,
    start_worktree,
};
use crate::support_fixture_directories::fixture;
use crate::support_fixture_service::Fixture;
/// A child waited for under the bound the whole harness keeps,
/// with its two pipes read on threads.
use crate::support_observation::supervised_wait;
use crate::support_observation::{
    Observed,
    observe,
};
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    repository,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::stopping_the_program_at_a_named_step_for_tests::phase_markers_for_crash_tests::PHASE_SIGNAL_VARIABLE;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable;
use std::ffi::OsStr;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::CommandExt;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Child,
    Command,
    Output,
    Stdio,
};
use std::time::{
    Duration,
    Instant,
};

/// The bytes of the file the merge does not touch,
/// as the person left them.
const WORK: &str = "uncommitted work\n";

/// A repository whose branch `work`,
/// checked out in a linked worktree,
/// and whose branch `feature` both change `b.txt`,
/// and where `feature` also adds `c.txt`;
/// `a.txt` is changed by neither.
fn conflicting(
    fixture: &Fixture,
    name: &str,
) -> (PathBuf, PathBuf) {
    return conflicting_with(fixture, name, false);
}

/// The same,
/// and with `words` also a file `d.txt` whose two changes are of different words of one line,
/// which the word-level second pass merges.
fn conflicting_with(
    fixture: &Fixture,
    name: &str,
    words: bool,
) -> (PathBuf, PathBuf) {
    let repo: PathBuf = repository(fixture, OsStr::new(name));
    let write = |file: &str, text: &str| {
        std::fs::write(repo.join(file), text).expect("a fixture file");
    };
    write("a.txt", "a base\n");
    write("b.txt", "b base\n");
    git(fixture, repo.as_path(), &["add", "--", "a.txt", "b.txt"]);
    if words {
        write("d.txt", "alpha beta gamma delta epsilon\n");
        git(fixture, repo.as_path(), &["add", "--", "d.txt"]);
    }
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
    write("b.txt", "b feature\n");
    write("c.txt", "c feature\n");
    git(fixture, repo.as_path(), &["add", "--", "b.txt", "c.txt"]);
    if words {
        write("d.txt", "alpha beta gamma delta zeta\n");
        git(fixture, repo.as_path(), &["add", "--", "d.txt"]);
    }
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=feature"],
    );
    git(fixture, repo.as_path(), &["switch", "--quiet", "main"]);
    let linked: PathBuf = fixture.root.join(format!("{name}-linked"));
    git(
        fixture,
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "work",
            linked.to_str().expect("path"),
        ],
    );
    std::fs::write(linked.join("b.txt"), "b work\n").expect("b.txt");
    git(
        fixture,
        linked.as_path(),
        &["commit", "--quiet", "--message=work", "--", "b.txt"],
    );
    if words {
        std::fs::write(linked.join("d.txt"), "omega beta gamma delta epsilon\n").expect("d.txt");
        git(
            fixture,
            linked.as_path(),
            &["commit", "--quiet", "--message=work words", "--", "d.txt"],
        );
    }
    return (repo, linked);
}

/// The index entries of one path.
fn entry(
    fixture: &Fixture,
    linked: &Path,
    path: &str,
) -> String {
    return git_text(
        fixture,
        linked,
        &["--no-optional-locks", "ls-files", "--stage", "--", path],
    );
}

/// A path's permission bits.
fn mode(
    linked: &Path,
    path: &str,
) -> u32 {
    return std::fs::metadata(linked.join(path))
        .expect("metadata")
        .permissions()
        .mode();
}

/// The worktree's own Git directory.
fn git_dir(
    fixture: &Fixture,
    linked: &Path,
) -> PathBuf {
    return PathBuf::from(git_text(fixture, linked, &["rev-parse", "--absolute-git-dir"]).trim());
}

/// The stopped merge as Git leaves one:
/// `b.txt` in conflict in the index and the folder,
/// `MERGE_HEAD` and the message in place,
/// and `c.txt` merged and staged.
fn assert_stopped(
    fixture: &Fixture,
    linked: &Path,
) {
    let directory: PathBuf = git_dir(fixture, linked);
    assert_eq!(
        std::fs::read_to_string(directory.join("MERGE_HEAD"))
            .expect("MERGE_HEAD")
            .trim(),
        git_text(fixture, linked, &["rev-parse", "feature"]).trim()
    );
    let message: String = std::fs::read_to_string(directory.join("MERGE_MSG")).expect("MERGE_MSG");
    assert!(
        message.starts_with("Merge branch 'feature' into work"),
        "{message}"
    );
    assert_eq!(
        entry(fixture, linked, "b.txt").lines().count(),
        3,
        "three stages"
    );
    assert_eq!(
        text_at(linked, "b.txt").as_deref(),
        Some("<<<<<<< HEAD\nb work\n=======\nb feature\n>>>>>>> feature\n")
    );
    assert_eq!(text_at(linked, "c.txt").as_deref(), Some("c feature\n"));
    assert!(
        entry(fixture, linked, "c.txt").contains(" 0\tc.txt"),
        "c.txt staged"
    );
    assert!(!directory.join("index.lock").exists(), "no lock is left");
    assert!(
        !directory.join("cli-git-stopped-merge").exists(),
        "nothing is left"
    );
}

/// What a test reads of `a.txt` to say it is as it was.
fn of_a(
    fixture: &Fixture,
    linked: &Path,
) -> (String, Option<String>, u32) {
    return (
        entry(fixture, linked, "a.txt"),
        text_at(linked, "a.txt"),
        mode(linked, "a.txt"),
    );
}

/// Merge and hold the answer to Git's own conflict stop.
fn merged_into_a_conflict(
    fixture: &Fixture,
    linked: &Path,
) {
    let ran: Observed = run(fixture, linked, &["merge", "--no-edit", "feature"]);
    assert_eq!(ran.code, Some(1), "{}", said(&ran));
    assert_stopped(fixture, linked);
}

/// `a.txt` edited and not staged.
#[test]
fn a_conflicting_merge_runs_beside_an_unstaged_edit() {
    let fixture: Fixture = fixture("conflict-beside-unstaged");
    let (_repo, linked) = conflicting(&fixture, "repo");
    std::fs::write(linked.join("a.txt"), WORK).expect("a.txt");
    let before = of_a(&fixture, &linked);
    merged_into_a_conflict(&fixture, &linked);
    assert_eq!(of_a(&fixture, &linked), before);
    remove_settled(&fixture);
}

/// `a.txt` staged,
/// with its mode changed and a further edit over the staged one.
#[test]
fn a_conflicting_merge_runs_beside_a_staged_edit() {
    let fixture: Fixture = fixture("conflict-beside-staged");
    let (_repo, linked) = conflicting(&fixture, "repo");
    std::fs::write(linked.join("a.txt"), "staged work\n").expect("a.txt");
    std::fs::set_permissions(linked.join("a.txt"), std::fs::Permissions::from_mode(0o755))
        .expect("mode");
    git(&fixture, linked.as_path(), &["add", "--", "a.txt"]);
    std::fs::write(linked.join("a.txt"), WORK).expect("a.txt");
    let before = of_a(&fixture, &linked);
    merged_into_a_conflict(&fixture, &linked);
    assert_eq!(of_a(&fixture, &linked), before);
    remove_settled(&fixture);
}

/// The stop says which staged files a commit without paths would put into the merge commit,
/// and committing them first keeps them out of it.
#[test]
fn the_stop_names_the_staged_files_and_committing_them_first_keeps_them_out() {
    let fixture: Fixture = fixture("conflict-staged-note");
    let (_repo, linked) = conflicting(&fixture, "repo");
    std::fs::write(linked.join("a.txt"), WORK).expect("a.txt");
    git(&fixture, linked.as_path(), &["add", "--", "a.txt"]);
    let ran: Observed = run(&fixture, &linked, &["merge", "--no-edit", "feature"]);
    assert_eq!(ran.code, Some(1), "{}", said(&ran));
    let words: String = said(&ran);
    assert!(
        words.contains("staged before this merge and are not part of it: a.txt."),
        "{words}"
    );
    assert!(
        words.contains("git commit --message <message> -- a.txt"),
        "{words}"
    );
    let committed: Observed = run(&fixture, &linked, &["commit", "--message=a", "--", "a.txt"]);
    assert_eq!(committed.code, Some(0), "{}", said(&committed));
    assert_stopped(&fixture, &linked);
    std::fs::write(linked.join("b.txt"), "b resolved\n").expect("b.txt");
    git(&fixture, linked.as_path(), &["add", "--", "b.txt"]);
    let concluded: Observed = run(&fixture, &linked, &["commit", "--message=merge"]);
    assert_eq!(concluded.code, Some(0), "{}", said(&concluded));
    assert_eq!(
        git_text(
            &fixture,
            &linked,
            &["diff", "--name-only", "HEAD^1", "HEAD"]
        ),
        "b.txt\nc.txt\n"
    );
    remove_settled(&fixture);
}

/// A second file whose conflict the word-level pass settles:
/// it is settled as after Git's own stop,
/// the other stays in conflict,
/// and no commit is made that would take the staged file along.
#[test]
fn the_word_level_pass_runs_on_the_stopped_merge_and_commits_nothing() {
    let fixture: Fixture = fixture("conflict-beside-staged-words");
    let (_repo, linked) = conflicting_with(&fixture, "repo", true);
    std::fs::write(linked.join("a.txt"), WORK).expect("a.txt");
    git(&fixture, linked.as_path(), &["add", "--", "a.txt"]);
    let head: String = git_text(&fixture, &linked, &["rev-parse", "HEAD"]);
    merged_into_a_conflict(&fixture, &linked);
    assert_eq!(
        text_at(&linked, "d.txt").as_deref(),
        Some("omega beta gamma delta zeta\n")
    );
    assert_eq!(git_text(&fixture, &linked, &["rev-parse", "HEAD"]), head);
    remove_settled(&fixture);
}

/// A new file that Git does not track,
/// a new file that is staged,
/// one only announced with `git add --intent-to-add`,
/// and a staged removal.
#[test]
fn a_conflicting_merge_runs_beside_new_and_removed_files() {
    for staging in ["untracked", "added", "intent", "removed"] {
        let fixture: Fixture = fixture(format!("conflict-beside-{staging}").as_str());
        let (_repo, linked) = conflicting(&fixture, "repo");
        std::fs::write(linked.join("new.txt"), WORK).expect("new.txt");
        match staging {
            "added" => {
                git(&fixture, linked.as_path(), &["add", "--", "new.txt"]);
            }
            "intent" => {
                git(
                    &fixture,
                    linked.as_path(),
                    &["add", "--intent-to-add", "--", "new.txt"],
                );
            }
            "removed" => {
                git(
                    &fixture,
                    linked.as_path(),
                    &["rm", "--quiet", "--", "a.txt"],
                );
            }
            _ => {}
        }
        let listed = status(&fixture, &linked);
        merged_into_a_conflict(&fixture, &linked);
        assert_eq!(
            text_at(&linked, "new.txt").as_deref(),
            Some(WORK),
            "{staging}"
        );
        let after = status(&fixture, &linked);
        for line in listed.lines() {
            assert!(
                after.lines().any(|found| return found == line),
                "{staging}: {line} in {after}"
            );
        }
        remove_settled(&fixture);
    }
}

/// Wait until a paused command wrote its marker.
fn reached(marker: &Path) {
    let began: Instant = Instant::now();
    while !marker.exists() {
        assert!(
            began.elapsed() < Duration::from_secs(100),
            "{} was not reached",
            marker.display()
        );
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// Start a wrapped command that pauses at `phase`,
/// and wait until it is there.
fn paused_at(
    fixture: &Fixture,
    linked: &Path,
    arguments: &[&str],
    service: &str,
    phase: &str,
    stem: &str,
) -> (Child, PathBuf) {
    let markers: PathBuf = fixture.root.join(format!("markers-{phase}"));
    std::fs::create_dir(&markers).expect("markers");
    let mut command: Command = wrapped_commit(fixture, linked, arguments);
    command.env("XDG_RUNTIME_DIR", runtime_for(service));
    command.env(
        PHASE_SIGNAL_VARIABLE,
        format!("{phase}:pause:{}", markers.display()),
    );
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let child: Child = spawn_owned(&mut command).expect("the command starts");
    reached(markers.join(format!("{stem}.reached")).as_path());
    return (child, markers.join(format!("{stem}.release")));
}

/// A commit of `a.txt` is on its way while the merge runs,
/// prepared before the merge and landing while the merge holds the worktree or after it:
/// the merge does not wait for it,
/// and both are whole afterwards.
#[test]
fn a_commit_of_the_other_file_on_its_way_and_the_merge_both_end_well() {
    for merge_pauses in [false, true] {
        let fixture: Fixture = fixture(format!("conflict-beside-commit-{merge_pauses}").as_str());
        let (repo, linked) = conflicting(&fixture, "repo");
        std::fs::write(linked.join("a.txt"), WORK).expect("a.txt");
        git(&fixture, linked.as_path(), &["add", "--", "a.txt"]);
        let name: String = format!("cbw-{merge_pauses}-{}", std::process::id());
        let service: Running = start_worktree(
            fixture.root.as_path(),
            runtime_for(name.as_str()).as_path(),
            repo.as_path(),
        );
        let (committing, commit_release) = paused_at(
            &fixture,
            &linked,
            &["commit", "--message=a", "--", "a.txt"],
            name.as_str(),
            "service-prepared",
            "service-prepared-1",
        );
        if merge_pauses {
            let (merging, merge_release) = paused_at(
                &fixture,
                &linked,
                &["merge", "--no-edit", "feature"],
                name.as_str(),
                "merge-stop-made",
                "merge-stop-made",
            );
            std::fs::write(&commit_release, "").expect("release");
            std::fs::write(&merge_release, "").expect("release");
            let merged: Output = supervised_wait(merging, b"", || {});
            assert_eq!(
                merged.status.code(),
                Some(1),
                "{}",
                String::from_utf8_lossy(&merged.stderr)
            );
        } else {
            merged_into_a_conflict(&fixture, &linked);
            std::fs::write(&commit_release, "").expect("release");
        }
        let committed: Output = supervised_wait(committing, b"", || {});
        assert_eq!(
            committed.status.code(),
            Some(0),
            "{}",
            String::from_utf8_lossy(&committed.stderr)
        );
        assert_stopped(&fixture, &linked);
        assert_eq!(
            git_text(&fixture, &linked, &["show", "HEAD:a.txt"]),
            WORK,
            "{merge_pauses}"
        );
        assert_eq!(text_at(&linked, "a.txt").as_deref(), Some(WORK));
        assert_eq!(
            git_text(
                &fixture,
                &linked,
                &["diff", "--cached", "--name-only", "HEAD", "--", "a.txt"]
            ),
            "",
            "the index caught up with the commit"
        );
        drop(service);
        remove_settled(&fixture);
    }
}

/// Merge and kill the wrapper as it reaches `phase`.
fn killed_at(
    fixture: &Fixture,
    linked: &Path,
    phase: &str,
) {
    let markers: PathBuf = fixture.root.join(format!("markers-{phase}"));
    std::fs::create_dir(&markers).expect("markers");
    let mut command: Command = wrapped_commit(fixture, linked, &["merge", "--no-edit", "feature"]);
    command.env(
        PHASE_SIGNAL_VARIABLE,
        format!("{phase}:kill:{}", markers.display()),
    );
    let _killed: Observed = observe(&mut command, b"");
    assert!(
        markers.join(format!("{phase}.reached")).exists(),
        "{phase} was reached"
    );
}

/// The private directories of stopped merges a worktree holds.
fn private_directories(directory: &Path) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for listed in std::fs::read_dir(directory)
        .expect("the git directory")
        .flatten()
    {
        let name: String = listed.file_name().to_string_lossy().into_owned();
        if name.starts_with("cli-git-stopped-merge") {
            found.push(name);
        }
    }
    return found;
}

/// A linked worktree where `a.txt` is staged with a further edit over it.
fn with_staged_work(fixture: &Fixture) -> PathBuf {
    let (_repo, linked) = conflicting(fixture, "repo");
    std::fs::write(linked.join("a.txt"), "staged work\n").expect("a.txt");
    git(fixture, linked.as_path(), &["add", "--", "a.txt"]);
    std::fs::write(linked.join("a.txt"), WORK).expect("a.txt");
    return linked;
}

/// The next commit of `a.txt` in the worktree goes through and records it.
fn commits_a(
    fixture: &Fixture,
    linked: &Path,
    phase: &str,
) -> Observed {
    let committed: Observed = run(fixture, linked, &["commit", "--message=a", "--", "a.txt"]);
    assert_eq!(committed.code, Some(0), "{phase}: {}", said(&committed));
    assert_eq!(
        git_text(fixture, linked, &["show", "HEAD:a.txt"]),
        WORK,
        "{phase}"
    );
    assert_eq!(text_at(linked, "a.txt").as_deref(), Some(WORK), "{phase}");
    return committed;
}

/// The merge killed before Git began:
/// no lock is left that stops the next commit,
/// and no merge is open.
#[test]
fn a_merge_killed_before_git_began_stops_no_later_commit() {
    for phase in [
        "merge-stop-prepared",
        "merge-stop-claimed",
        "merge-stop-locked",
    ] {
        let fixture: Fixture = fixture(format!("conflict-killed-{phase}").as_str());
        let linked: PathBuf = with_staged_work(&fixture);
        killed_at(&fixture, &linked, phase);
        let directory: PathBuf = git_dir(&fixture, &linked);
        // A command that reads only: what it leaves behind is recovery's own doing, not a writer's clearing of a lock
        //  whose holder is gone.
        let read: Observed = run(&fixture, &linked, &["log", "-1", "--format=%s"]);
        assert_eq!(read.code, Some(0), "{phase}: {}", said(&read));
        if phase != "merge-stop-prepared" {
            assert!(
                !directory.join("index.lock").exists(),
                "{phase}: {}",
                said(&read)
            );
            assert!(!directory.join("cli-git-stopped-merge").exists(), "{phase}");
        }
        commits_a(&fixture, &linked, phase);
        assert!(!directory.join("MERGE_HEAD").exists(), "{phase}");
        assert!(!directory.join("index.lock").exists(), "{phase}");
        assert!(!directory.join("cli-git-stopped-merge").exists(), "{phase}");
        // The next stopped merge goes through, and sweeps what an unclaimed preparation left.
        std::fs::write(linked.join("later.txt"), WORK).expect("later.txt");
        git(&fixture, linked.as_path(), &["add", "--", "later.txt"]);
        let ran: Observed = run(&fixture, &linked, &["merge", "--no-edit", "feature"]);
        assert_eq!(ran.code, Some(1), "{phase}: {}", said(&ran));
        assert_eq!(
            entry(&fixture, &linked, "b.txt").lines().count(),
            3,
            "{phase}"
        );
        assert_eq!(
            private_directories(&directory),
            Vec::<String>::new(),
            "{phase}"
        );
        remove_settled(&fixture);
    }
}

/// The merge killed while Git writes it,
/// every process of it at once,
/// while the filter of a file the merge writes holds Git up:
/// the next commit says so and goes through.
#[test]
fn a_merge_killed_while_git_writes_it_stops_no_later_commit() {
    let fixture: Fixture = fixture("conflict-killed-while-git-writes");
    let linked: PathBuf = with_staged_work(&fixture);
    let holding: PathBuf = fixture.root.join("holding");
    let filter: PathBuf = fixture.root.join("hold-the-merge");
    executable(
        filter.as_path(),
        format!(
            "#!/bin/sh\n: > '{holding}'\nexec sleep 100\n",
            holding = holding.display()
        )
        .as_bytes(),
    );
    git(
        &fixture,
        linked.as_path(),
        &[
            "config",
            "filter.hold.smudge",
            filter.to_str().expect("path"),
        ],
    );
    let common: String = git_text(&fixture, &linked, &["rev-parse", "--git-common-dir"]);
    std::fs::write(
        Path::new(common.trim()).join("info/attributes"),
        "c.txt filter=hold\n",
    )
    .expect("attributes");
    let mut command: Command =
        wrapped_commit(&fixture, &linked, &["merge", "--no-edit", "feature"]);
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .process_group(0);
    let merging: Child = spawn_owned(&mut command).expect("the merge starts");
    reached(holding.as_path());
    let directory: PathBuf = git_dir(&fixture, &linked);
    assert!(
        directory.join("index.lock").exists(),
        "the lock is held while Git writes"
    );
    // The group of the process this control started holds the wrapper, its Git and the filter.
    let group: String = format!("-{}", merging.id());
    let mut killing: Command = Command::new("kill");
    killing.args(["-s", "KILL", "--", group.as_str()]);
    killing
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let killer: Child = spawn_owned(&mut killing).expect("kill starts");
    let signalled: Output = supervised_wait(killer, b"", || {});
    assert!(
        signalled.status.success(),
        "the merge's group was signalled"
    );
    let _ended: Output = supervised_wait(merging, b"", || {});
    std::fs::remove_file(Path::new(common.trim()).join("info/attributes")).expect("attributes");
    let committed: Observed = commits_a(&fixture, &linked, "while Git writes");
    assert!(
        said(&committed).contains("was stopped while Git was writing it"),
        "{}",
        said(&committed)
    );
    assert!(!directory.join("MERGE_HEAD").exists());
    assert!(!directory.join("index.lock").exists());
    assert!(!directory.join("cli-git-stopped-merge").exists());
    remove_settled(&fixture);
}

/// The merge killed after Git made it:
/// the staged file is as it was,
/// no `MERGE_HEAD` stands beside an index without the merge,
/// and the next commit finishes the merge and records only its own path.
#[test]
fn a_merge_killed_between_two_steps_is_finished_by_the_next_command() {
    for phase in [
        "merge-stop-made",
        "merge-stop-before-index",
        "merge-stop-after-index",
    ] {
        let fixture: Fixture = fixture(format!("conflict-killed-{phase}").as_str());
        let linked: PathBuf = with_staged_work(&fixture);
        let before = of_a(&fixture, &linked);
        killed_at(&fixture, &linked, phase);
        assert!(
            !git_dir(&fixture, &linked).join("MERGE_HEAD").exists(),
            "{phase}: no MERGE_HEAD yet"
        );
        assert_eq!(
            of_a(&fixture, &linked),
            before,
            "{phase}: right after the kill"
        );
        commits_a(&fixture, &linked, phase);
        assert_stopped(&fixture, &linked);
        assert_eq!(
            git_text(&fixture, &linked, &["diff", "--name-only", "HEAD^", "HEAD"]),
            "a.txt\n",
            "{phase}"
        );
        remove_settled(&fixture);
    }
}

/// Another program takes the index lock before recovery can finish a stopped merge,
/// and a commit of a named path waits for it:
/// the commit records that path and nothing of the merge,
/// and a later command finishes the merge.
#[test]
fn a_commit_behind_another_lock_records_only_its_own_path() {
    let fixture: Fixture = fixture("conflict-killed-behind-a-lock");
    let linked: PathBuf = with_staged_work(&fixture);
    killed_at(&fixture, &linked, "merge-stop-after-index");
    let lock: PathBuf = git_dir(&fixture, &linked).join("index.lock");
    if lock.exists() {
        std::fs::remove_file(&lock).expect("the killed merge's lock");
    }
    // Held open, so nothing reads it as a lock its holder left.
    let foreign: std::fs::File = std::fs::File::create_new(&lock).expect("another program's lock");
    let mut command: Command =
        wrapped_commit(&fixture, &linked, &["commit", "--message=a", "--", "a.txt"]);
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let committing: Child = spawn_owned(&mut command).expect("the commit starts");
    // Long enough for the commit to have run its recovery and met the lock.
    std::thread::sleep(Duration::from_secs(3));
    drop(foreign);
    std::fs::remove_file(&lock).expect("the lock is given back");
    let committed: Output = supervised_wait(committing, b"", || {});
    assert_eq!(
        committed.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&committed.stderr)
    );
    assert_eq!(
        git_text(&fixture, &linked, &["diff", "--name-only", "HEAD^", "HEAD"]),
        "a.txt\n"
    );
    let after: Observed = run(&fixture, &linked, &["status", "--porcelain=v1"]);
    assert_eq!(after.code, Some(0), "{}", said(&after));
    assert_stopped(&fixture, &linked);
    remove_settled(&fixture);
}

/// A commit that takes the index while a stopped merge is still unfinished would take the merge's entries without
/// its `MERGE_HEAD`,
/// so it is refused,
/// and the next command finishes the merge.
#[test]
fn a_commit_taking_the_index_behind_another_lock_takes_nothing_of_the_merge() {
    for (name, words) in [
        (
            "include",
            &["commit", "--include", "--message=a", "--", "a.txt"][..],
        ),
        ("no-only", &["commit", "--no-only", "--message=a"][..]),
    ] {
        let fixture: Fixture = fixture(format!("conflict-killed-{name}").as_str());
        let linked: PathBuf = with_staged_work(&fixture);
        killed_at(&fixture, &linked, "merge-stop-after-index");
        let lock: PathBuf = git_dir(&fixture, &linked).join("index.lock");
        if lock.exists() {
            std::fs::remove_file(&lock).expect("the killed merge's lock");
        }
        let foreign: std::fs::File =
            std::fs::File::create_new(&lock).expect("another program's lock");
        let head: String = git_text(&fixture, &linked, &["rev-parse", "HEAD"]);
        let mut command: Command = wrapped_commit(&fixture, &linked, words);
        command
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let committing: Child = spawn_owned(&mut command).expect("the commit starts");
        std::thread::sleep(Duration::from_secs(3));
        drop(foreign);
        std::fs::remove_file(&lock).expect("the lock is given back");
        let committed: Output = supervised_wait(committing, b"", || {});
        let words_said: String = String::from_utf8_lossy(&committed.stderr).into_owned();
        assert_ne!(committed.status.code(), Some(0), "{name}: {words_said}");
        assert!(
            words_said.contains("is still being recorded"),
            "{name}: {words_said}"
        );
        assert_eq!(
            git_text(&fixture, &linked, &["rev-parse", "HEAD"]),
            head,
            "{name}"
        );
        let after: Observed = run(&fixture, &linked, &["status", "--porcelain=v1"]);
        assert_eq!(after.code, Some(0), "{name}: {}", said(&after));
        assert_stopped(&fixture, &linked);
        remove_settled(&fixture);
    }
}

/// A second merge asked for while the first one is being made waits for it,
/// and then for the merge it left open.
#[test]
fn a_second_merge_waits_for_the_one_being_made() {
    let fixture: Fixture = fixture("conflict-two-merges");
    let linked: PathBuf = with_staged_work(&fixture);
    let (first, release) = paused_at(
        &fixture,
        &linked,
        &["merge", "--no-edit", "feature"],
        "none",
        "merge-stop-claimed",
        "merge-stop-claimed",
    );
    let mut command: Command =
        wrapped_commit(&fixture, &linked, &["merge", "--no-edit", "feature"]);
    command.env("CLI_GIT_TEST_ONLY_OPEN_MERGE_CEILING_MS", "200");
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let second: Child = spawn_owned(&mut command).expect("the second merge starts");
    std::thread::sleep(Duration::from_secs(2));
    std::fs::write(&release, "").expect("release");
    let made: Output = supervised_wait(first, b"", || {});
    assert_eq!(
        made.status.code(),
        Some(1),
        "{}",
        String::from_utf8_lossy(&made.stderr)
    );
    let waited: Output = supervised_wait(second, b"", || {});
    let words: String = String::from_utf8_lossy(&waited.stderr).into_owned();
    assert!(!words.contains("could not be recorded"), "{words}");
    assert!(
        words.contains("merge that is already open") || words.contains("is still open"),
        "{words}"
    );
    assert_stopped(&fixture, &linked);
    remove_settled(&fixture);
}

/// The forms a merge is typed in reach Git whole,
/// a pull's merge included.
#[test]
fn every_word_of_the_typed_merge_reaches_git() {
    for (name, words, title) in [
        (
            "bare",
            &["merge", "feature"][..],
            "Merge branch 'feature' into work",
        ),
        (
            "message",
            &["merge", "-m", "my own words", "feature"][..],
            "my own words",
        ),
        (
            "option-first",
            &["merge", "--no-ff", "feature"][..],
            "Merge branch 'feature' into work",
        ),
        (
            "pull",
            &["pull", "--no-rebase", "--no-edit", ".", "feature"][..],
            "Merge branch 'feature'",
        ),
    ] {
        let fixture: Fixture = fixture(format!("conflict-form-{name}").as_str());
        let linked: PathBuf = with_staged_work(&fixture);
        let before = of_a(&fixture, &linked);
        let ran: Observed = run(&fixture, &linked, words);
        assert_eq!(ran.code, Some(1), "{name}: {}", said(&ran));
        let message: String = std::fs::read_to_string(git_dir(&fixture, &linked).join("MERGE_MSG"))
            .expect("MERGE_MSG");
        assert!(message.starts_with(title), "{name}: {message}");
        assert_eq!(
            entry(&fixture, &linked, "b.txt").lines().count(),
            3,
            "{name}"
        );
        assert_eq!(of_a(&fixture, &linked), before, "{name}");
        remove_settled(&fixture);
    }
}

/// Aborting beside a file staged before the merge is refused in words that are true of it,
/// with the command that keeps it,
/// and after that command the abort goes through.
#[test]
fn the_abort_names_the_staged_work_and_committing_it_lets_the_abort_through() {
    let fixture: Fixture = fixture("conflict-abort");
    let (_repo, linked) = conflicting(&fixture, "repo");
    std::fs::write(linked.join("a.txt"), WORK).expect("a.txt");
    git(&fixture, linked.as_path(), &["add", "--", "a.txt"]);
    merged_into_a_conflict(&fixture, &linked);
    let refused: Observed = run(&fixture, &linked, &["merge", "--abort"]);
    assert_eq!(refused.code, Some(1), "{}", said(&refused));
    let words: String = format!(
        "{}{}",
        String::from_utf8_lossy(&refused.stdout),
        said(&refused)
    );
    assert!(
        words.contains("a.txt (staged work that is not part of the merge)"),
        "{words}"
    );
    assert!(
        words.contains("git commit --message <message> -- a.txt"),
        "{words}"
    );
    assert!(!words.contains("since Git stopped"), "{words}");
    commits_a(&fixture, &linked, "abort");
    let aborted: Observed = run(&fixture, &linked, &["merge", "--abort"]);
    assert_eq!(aborted.code, Some(0), "{}", said(&aborted));
    assert_eq!(text_at(&linked, "a.txt").as_deref(), Some(WORK));
    assert!(!git_dir(&fixture, &linked).join("MERGE_HEAD").exists());
    remove_settled(&fixture);
}

/// Something staged at a path of the merge after a kill is not replaced when the merge is finished.
#[test]
fn a_change_staged_at_a_merge_path_after_a_kill_is_kept() {
    let fixture: Fixture = fixture("conflict-staged-after-kill");
    let (_repo, linked) = conflicting(&fixture, "repo");
    std::fs::write(linked.join("a.txt"), WORK).expect("a.txt");
    git(&fixture, linked.as_path(), &["add", "--", "a.txt"]);
    let markers: PathBuf = fixture.root.join("markers");
    std::fs::create_dir(&markers).expect("markers");
    let mut command: Command =
        wrapped_commit(&fixture, &linked, &["merge", "--no-edit", "feature"]);
    command.env(
        PHASE_SIGNAL_VARIABLE,
        format!("merge-stop-made:kill:{}", markers.display()),
    );
    let _killed: Observed = observe(&mut command, b"");
    // The killed merge's lock stands until something proves its holder gone; this control takes it away itself.
    std::fs::remove_file(git_dir(&fixture, &linked).join("index.lock")).expect("the lock");
    std::fs::write(linked.join("b.txt"), "staged since\n").expect("b.txt");
    git(&fixture, linked.as_path(), &["add", "--", "b.txt"]);
    let staged: String = entry(&fixture, &linked, "b.txt");
    let after: Observed = run(&fixture, &linked, &["status", "--porcelain=v1"]);
    assert_eq!(after.code, Some(0), "{}", said(&after));
    assert!(
        said(&after).contains("holds a staged change that is not the merge's"),
        "{}",
        said(&after)
    );
    assert_eq!(entry(&fixture, &linked, "b.txt"), staged);
    assert!(!git_dir(&fixture, &linked).join("MERGE_HEAD").exists());
    remove_settled(&fixture);
}

/// A file the merge writes holds uncommitted work:
/// nothing changes,
/// and the refusal names each such file,
/// what it holds and the way that stays here.
#[test]
fn a_file_of_the_merge_in_the_way_is_named_with_what_it_holds() {
    let fixture: Fixture = fixture("conflict-file-in-the-way");
    let (_repo, linked) = conflicting(&fixture, "repo");
    std::fs::write(linked.join("a.txt"), WORK).expect("a.txt");
    git(&fixture, linked.as_path(), &["add", "--", "a.txt"]);
    std::fs::write(linked.join("c.txt"), WORK).expect("c.txt");
    let before: String = status(&fixture, &linked);
    let ran: Observed = run(&fixture, &linked, &["merge", "--no-edit", "feature"]);
    assert_eq!(ran.code, Some(2), "{}", said(&ran));
    let words: String = said(&ran);
    assert!(words.contains("c.txt (not tracked)"), "{words}");
    assert!(words.contains("git add -- c.txt"), "{words}");
    assert!(!words.contains("a.txt"), "{words}");
    assert_eq!(status(&fixture, &linked), before);
    assert!(!git_dir(&fixture, &linked).join("MERGE_HEAD").exists());
    remove_settled(&fixture);
}
