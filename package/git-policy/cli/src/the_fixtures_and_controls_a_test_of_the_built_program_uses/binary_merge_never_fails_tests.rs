//! What:
//!  A `git merge` through the built executable while something else uses the checkout:
//! another program holds `index.lock`,
//! or the branch moves between the merge's computation and its application.
//! Why:
//!  The owner's rules (`SPEC.md`,
//! "Merges and commits never fail"):
//! "Auto merging should never fail."
//! and "Manual merge should never fail too."
//! Native Git dies on a held lock (`stash failed`,
//! `Unable to create ... index.lock`) and,
//! when its ref update loses a race,
//! leaves the checkout half merged with `MERGE_HEAD` behind.
//! The wrapper waits for the lock,
//!  and lands the merge on the head that moved,
//! leaving the checkout either as it was or merged,
//! never between.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const merge = spawn(['merge', '--no-edit', 'feature']); await sawNotice(merge); removeLock(); expect(await merge).toExit(0);
//! ```

use super::commit::{
    git_text,
    remove_settled,
    run_commit,
    wrapped_commit,
};
use super::held_lock_support::{
    Ended,
    PATIENCE,
    run_acting_on_line,
};
use super::merge_isolation::{
    diverged,
    records_in,
    snapshot,
    stage_unrelated_work,
};
use crate::support::{
    shorten_reference_lock_wait,
    stub_manual_viewer,
};
use crate::support_fixture_directories::fixture;
use crate::support_fixture_service::Fixture;
use crate::support_native_git_command::direct;
/// A child waited for under the bound the whole harness keeps,
/// with its two pipes read on threads.
use crate::support_observation::supervised_wait;
use crate::support_observation::{
    Observed,
    observe,
};
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    porcelain,
    repository,
    run_direct,
    run_wrapped,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::stopping_the_program_at_a_named_step_for_tests::phase_markers_for_crash_tests::PHASE_SIGNAL_VARIABLE;
use std::ffi::{
    OsStr,
    OsString,
};
use std::os::unix::ffi::OsStringExt;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Command,
    Stdio,
};

/// The parents of one commit,
/// as object names.
fn parents_of(
    fixture: &Fixture,
    repo: &Path,
    commit: &str,
) -> Vec<String> {
    return git_text(fixture, repo, &["rev-list", "--parents", "-n", "1", commit])
        .split_whitespace()
        .skip(1)
        .map(String::from)
        .collect();
}

/// The parents of `HEAD`,
/// as object names.
fn parents(
    fixture: &Fixture,
    repo: &Path,
) -> Vec<String> {
    return git_text(fixture, repo, &["rev-list", "--parents", "-n", "1", "HEAD"])
        .split_whitespace()
        .skip(1)
        .map(String::from)
        .collect();
}

/// What:
///  A merge that meets an `index.lock` nothing proves the owner of saves its result at once,
///  exits 0,
///  names the lock and the ref that keeps it,
///  and the next command in that worktree finishes the checkout once the lock is gone.
/// Why:
///  This is the owner's answer for a foreign `index.lock`,
///  and the paragraph `SPEC.md` states it in:
///  the merge never waits for another program's command
///  (a cross-vendor audit of alpha.12,
///  "A merge waits for another agent's live index holder",
///  found the minute of waiting this replaces).
///  The fixture is that rule at its hardest:
///  a lock with content and no PID file,
///  which is what a person's own `git commit --all` holds through its editor
///  (`service_index_unheld_removal.rs`,
///  the measurement of 2026-11-07),
///  so nothing can tell that owner from another program's live command,
///  and a merge that waited for it would wait a minute for the person at the machine.
///  An empty lock that nothing holds is removed before the merge begins (`binary_dead_index_lock_tests.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// write('.git/index.lock', 'an index')
/// const saved = await wrapped(['merge', '--no-edit', 'feature'])
/// expect(saved.code).toBe(0)
/// expect(saved.stderr).toContain('this merge does not wait for it')
/// const side = sideRefOf(saved.stderr)
/// expect(parents(await revParse(side))).toHaveLength(2)
/// rm('.git/index.lock')
/// await wrapped(['status'])
/// expect(await revParse('HEAD')).toEqual(await revParse(side))
/// ```
#[test]
fn a_merge_that_meets_a_lock_no_process_proves_saves_itself_and_the_next_command_lands_it() {
    for staged in [false, true] {
        let fixture: Fixture = fixture(format!("merge-unproven-lock-{staged}").as_str());
        let repo: PathBuf = diverged(&fixture, "repo");
        if staged {
            stage_unrelated_work(&fixture, repo.as_path());
        }
        let before = snapshot(&fixture, repo.as_path());
        let lock: PathBuf = repo.join(".git/index.lock");
        let whole: Vec<u8> = std::fs::read(repo.join(".git/index")).expect("the whole index");
        std::fs::write(&lock, whole).expect("a lock nothing proves the owner of");
        let saved =
            super::commit::run_commit(&fixture, repo.as_path(), &["merge", "--no-edit", "feature"]);
        let said: String = String::from_utf8_lossy(&saved.stderr).into_owned();
        assert_eq!(saved.code, Some(0), "staged={staged}: {said}");
        assert!(
            said.contains("an owner nothing proves alive"),
            "the words say why the merge does not wait: {said}"
        );
        assert!(
            said.contains("this merge does not wait for it"),
            "the line says the merge did not wait: {said}"
        );
        assert!(said.contains("index.lock"), "the lock is named: {said}");
        assert!(
            !said.contains("waits for the index lock"),
            "nothing promises a wait the merge does not make: {said}"
        );
        let side: String = side_ref_of(said.as_str());
        let merged: String = git_text(&fixture, repo.as_path(), &["rev-parse", side.as_str()])
            .trim()
            .to_owned();
        assert_eq!(
            parents_of(&fixture, repo.as_path(), merged.as_str()).len(),
            2,
            "the side ref names a merge commit"
        );
        assert_eq!(
            snapshot_head(&fixture, repo.as_path()),
            before.head,
            "nothing of the merge is in the branch yet"
        );
        assert!(
            !repo.join(".git/MERGE_HEAD").exists(),
            "the checkout is not half merged"
        );
        assert_eq!(
            records_in(
                repo.join(".git/monochromatic-git-policy-cli-merges")
                    .as_path()
            )
            .len(),
            1,
            "one merge leaves one record"
        );
        // The next command in the worktree finishes the checkout once the lock is gone.
        std::fs::remove_file(lock.as_path()).expect("the other program lets go");
        let finished =
            super::commit::run_commit(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
        let result: String = String::from_utf8_lossy(&finished.stderr).into_owned();
        assert_eq!(finished.code, Some(0), "staged={staged}: {result}");
        assert!(
            result.contains("finished the merge saved on refs/cli-git/kept/"),
            "the finish is stated: {result}"
        );
        assert_eq!(
            git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]).trim(),
            merged,
            "the branch holds the saved merge"
        );
        assert_eq!(
            parents(&fixture, repo.as_path()).len(),
            2,
            "staged={staged}: a merge commit"
        );
        assert_eq!(
            records_in(
                repo.join(".git/monochromatic-git-policy-cli-merges")
                    .as_path()
            ),
            Vec::<PathBuf>::new(),
            "no record stays"
        );
        assert_eq!(
            kept_refs(&fixture, repo.as_path()),
            Vec::<String>::new(),
            "the side ref goes away when the merge lands"
        );
        git(
            &fixture,
            repo.as_path(),
            &["fsck", "--strict", "--no-dangling"],
        );
        remove_settled(&fixture);
    }
}

/// The branch tip,
/// read without taking any lock.
fn snapshot_head(
    fixture: &Fixture,
    repo: &Path,
) -> String {
    return git_text(fixture, repo, &["rev-parse", "HEAD"]);
}

/// The branch moves while the merge is between its computation and its application (a commit by another session,
/// or the auto-push's own reconcile merge):
/// the merge lands on the head that moved,
/// the checkout holds both,
/// and there is no `MERGE_HEAD` and no record.
/// Native Git's update of the branch loses the same race after it changed the checkout.
#[test]
fn a_merge_whose_branch_moved_underneath_it_lands_on_the_new_head() {
    for staged in [true, false] {
        let fixture: Fixture = fixture(format!("merge-moved-{staged}").as_str());
        let repo: PathBuf = diverged(&fixture, "repo");
        if staged {
            stage_unrelated_work(&fixture, repo.as_path());
        }
        let markers: PathBuf = fixture.root.join("markers");
        std::fs::create_dir(&markers).expect("marker directory");
        let mut command: Command =
            wrapped_commit(&fixture, repo.as_path(), &["merge", "--no-edit", "feature"]);
        command.env(
            PHASE_SIGNAL_VARIABLE,
            format!("merge-intent:pause:{}", markers.display()),
        );
        command
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let child = spawn_owned(&mut command).expect("the merge starts");
        let began = std::time::Instant::now();
        while !markers.join("merge-intent.reached").exists() {
            assert!(
                began.elapsed() < PATIENCE,
                "staged={staged}: the merge never reached the point between computing and applying"
            );
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        // Another session commits to the branch meanwhile: the merge's first parent is no longer the branch tip.
        std::fs::write(repo.join("z.txt"), b"committed meanwhile\n").expect("file");
        git(&fixture, repo.as_path(), &["add", "--", "z.txt"]);
        git(
            &fixture,
            repo.as_path(),
            &["commit", "--quiet", "--message=meanwhile", "--", "z.txt"],
        );
        let moved: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"])
            .trim()
            .to_owned();
        std::fs::write(markers.join("merge-intent.release"), b"").expect("release the merge");
        // What: `supervised_wait` waits for the merge under the bound the whole harness keeps (`SHARED.backstop`,
        //       600 s) and reads both of its pipes on threads of its own.
        // Why:  `wait_with_output` waits for the child with no end, and a merge whose release never arrived would hold the
        //       whole suite. The command cannot be rebuilt for `output_of_within_bound` because this control started the
        //       merge and drives it through markers, and `wait_within` answers the status alone while the asserts read the
        //       bytes the merge wrote.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const output = supervisedWait(child, EMPTY_INPUT, () => {});   // throws when the bound ended the merge
        // ```
        let output = supervised_wait(child, &[], || {});
        let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
        assert_eq!(output.status.code(), Some(0), "staged={staged}: {stderr}");
        let parents: Vec<String> = parents(&fixture, repo.as_path());
        assert_eq!(parents.len(), 2, "staged={staged}: a merge commit");
        assert_eq!(
            parents[0], moved,
            "staged={staged}: the merge sits on the head that moved"
        );
        assert_eq!(
            parents[1],
            git_text(&fixture, repo.as_path(), &["rev-parse", "feature"]).trim()
        );
        assert!(
            repo.join("z.txt").exists() && repo.join("dir/new.txt").exists(),
            "staged={staged}: both sides are in the checkout"
        );
        assert!(!repo.join(".git/MERGE_HEAD").exists());
        assert_eq!(
            records_in(
                repo.join(".git/monochromatic-git-policy-cli-merges")
                    .as_path()
            ),
            Vec::<PathBuf>::new()
        );
        let status: String = git_text(
            &fixture,
            repo.as_path(),
            &["--no-optional-locks", "status", "--porcelain=v1"],
        );
        assert_eq!(
            status.lines().count(),
            if staged { 3 } else { 0 },
            "staged={staged}: only the other session's work is staged: {status}"
        );
        git(
            &fixture,
            repo.as_path(),
            &["fsck", "--strict", "--no-dangling"],
        );
        remove_settled(&fixture);
    }
}

/// What:
///  A command run only to look at the worktree finishes the merge a killed command had started,
///  and says so on standard error alone.
/// Why:
///  The startup step settles a dead merge before any command reads the checkout,
/// so `git status` can move the branch onto the merge commit;
/// silence there was the audit's finding 1
///  (`doc/planning/cli-git-merge-and-repair-route-findings-on-main.md`).
/// Standard output stays byte for byte what a script reads today,
/// because scripts parse `git status --porcelain`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeKilledMergeRecord(repo); await readTree(repo, old, merged); const looked = await run(['status', '--porcelain=v1']);
/// expect(looked.code).toBe(0); expect(looked.stdout).toEqual(''); expect(looked.stderr).toContain(merged);
/// ```
#[test]
fn a_read_only_command_that_finishes_a_killed_merge_says_so() {
    let fixture: Fixture = fixture("merge-recovery-reported");
    let repo: PathBuf = diverged(&fixture, "repo");
    let old_oid: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"])
        .trim()
        .to_owned();
    let feature: String = git_text(&fixture, repo.as_path(), &["rev-parse", "feature"])
        .trim()
        .to_owned();
    let tree: String = git_text(
        &fixture,
        repo.as_path(),
        &[
            "merge-tree",
            "--write-tree",
            old_oid.as_str(),
            feature.as_str(),
        ],
    )
    .trim()
    .to_owned();
    let merged: String = git_text(
        &fixture,
        repo.as_path(),
        &[
            "commit-tree",
            tree.as_str(),
            "-p",
            old_oid.as_str(),
            "-p",
            feature.as_str(),
            "-m",
            "merge",
        ],
    )
    .trim()
    .to_owned();
    let record: PathBuf =
        killed_after_the_checkout(&fixture, repo.as_path(), old_oid.as_str(), merged.as_str());
    let looked = super::commit::run_commit(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    assert_eq!(
        looked.code,
        Some(0),
        "{}",
        String::from_utf8_lossy(&looked.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&looked.stdout),
        "",
        "the command's standard output is what it always was"
    );
    let said: String = String::from_utf8_lossy(&looked.stderr).into_owned();
    assert!(
        said.contains("finished an interrupted merge"),
        "the recovery is stated: {said}"
    );
    assert!(
        said.contains("refs/heads/main"),
        "the ref it landed on is named: {said}"
    );
    assert!(
        said.contains(merged.as_str()),
        "the merge commit is named: {said}"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]).trim(),
        merged,
        "the branch is on the merge"
    );
    assert!(!record.exists(), "the record is gone");
    remove_settled(&fixture);
}

/// What:
///  Put `repo` in the state a merge killed after Git moved the checkout and before it moved the branch leaves,
///  with the record such a merge leaves.
/// Why:
///  Two controls start from that state,
/// one where only a read-only command meets it and one where another program holds
///  `index.lock` while that command runs,
/// so the state is made in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const record = writeMergeRecord({ repo, oldOid, merged, deadOwner }); await readTree(repo, oldOid, merged); return record;
/// ```
fn killed_after_the_checkout(
    fixture: &Fixture,
    repo: &Path,
    old_oid: &str,
    merged: &str,
) -> PathBuf {
    use git_policy_cli::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::{
        MergeIntent,
        write_merge_intent,
    };
    use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::who_owns_a_transaction_folder::owner_record_of_a_folder::{
        TransactionOwner,
        current_transaction_owner,
    };
    // The owner is one whose process-birth identity no process has, so recovery judges it dead.
    let mut owner: TransactionOwner = current_transaction_owner(
        "dddddddd-0000-4000-8000-00000000000d",
        "2026-10-29T00:00:00.000Z",
    )
    .expect("owner");
    owner.owner_identity = String::from("linux:1");
    let intent: MergeIntent = MergeIntent {
        owner,
        repository_root: repo.to_path_buf(),
        target_ref: Some(String::from("refs/heads/main")),
        old_oid: String::from(old_oid),
        new_oid: String::from(merged),
        side_ref: None,
        carried: None,
        typed_ref: None,
        saved_behind_index_lock: false,
        conflict_paths: None,
    };
    let record: PathBuf =
        write_merge_intent(repo.join(".git").as_path(), &intent).expect("the record");
    git(fixture, repo, &["read-tree", "-m", "-u", old_oid, merged]);
    assert_eq!(
        git_text(fixture, repo, &["rev-parse", "HEAD"]).trim(),
        old_oid,
        "the checkout holds the merge and the branch does not"
    );
    return record;
}

/// What:
///  A killed merge is finished even though another program holds `index.lock` while the finishing command runs,
///  and the command says what it waits for.
/// Why:
///  Recovery writes the index to finish the merge,
/// and `git update-index` dies on a held lock;
/// before this control every command in that worktree exited 2 for as long as any other program held the index,
/// with Git's own sentence in place of
///  what is unfinished (`doc/planning/cli-git-merge-and-repair-route-findings-on-main.md`,
/// finding 2).
/// The lock goes when the wait is proven to be waiting,
/// so the recovery finishes and the command exits 0.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lock = write('.git/index.lock'); const ended = await runActingOnLine(['status'], 'waits for the index lock', () => rm(lock)); expect(ended.code).toBe(0);
/// ```
#[test]
fn a_held_index_lock_does_not_end_every_command_in_the_worktree() {
    let fixture: Fixture = fixture("merge-recovery-held-index");
    let repo: PathBuf = diverged(&fixture, "repo");
    let old_oid: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"])
        .trim()
        .to_owned();
    let feature: String = git_text(&fixture, repo.as_path(), &["rev-parse", "feature"])
        .trim()
        .to_owned();
    let tree: String = git_text(
        &fixture,
        repo.as_path(),
        &[
            "merge-tree",
            "--write-tree",
            old_oid.as_str(),
            feature.as_str(),
        ],
    )
    .trim()
    .to_owned();
    let merged: String = git_text(
        &fixture,
        repo.as_path(),
        &[
            "commit-tree",
            tree.as_str(),
            "-p",
            old_oid.as_str(),
            "-p",
            feature.as_str(),
            "-m",
            "merge",
        ],
    )
    .trim()
    .to_owned();
    let record: PathBuf =
        killed_after_the_checkout(&fixture, repo.as_path(), old_oid.as_str(), merged.as_str());
    let lock: PathBuf = repo.join(".git/index.lock");
    std::fs::write(&lock, b"").expect("another program holds the index");
    let mut command: Command =
        wrapped_commit(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    command.env("CLI_GIT_WAIT_NOTICE_SECONDS", "1");
    let ended: Ended = run_acting_on_line(&mut command, "waits for the index lock", &mut || {
        assert_eq!(
            git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]).trim(),
            old_oid,
            "nothing was finished while the lock was held"
        );
        std::fs::remove_file(&lock).expect("the other program lets go");
    });
    assert_eq!(ended.code, Some(0), "{}", ended.stderr);
    assert!(
        ended.stderr.contains("index.lock"),
        "the lock is named: {}",
        ended.stderr
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]).trim(),
        merged,
        "the merge is finished"
    );
    assert!(!record.exists(), "the record is gone");
    remove_settled(&fixture);
}

/// What:
///  A merge whose repository holds an `index.lock` that a gone Git left lands and exits 0,
///  the way a commit does,
///  and says what became of the lock.
/// Why:
///  A Git killed under `core.lockfilePid` leaves the empty lock and a PID file naming a process that ended;
/// the merge used to wait on it twenty times and then exit 2 with advice that could not work,
/// while the commit service removed exactly such a lock and landed
/// (`doc/planning/cli-git-merge-and-repair-route-findings-on-main.md`,
/// finding 3).
/// The removal acts on the commit service's proof of disuse,
/// so this control is the merge's half of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// write('.git/index.lock', ''); write('.git/index~pid.lock', 'pid 4294967\n'); expect((await wrapped(['merge', '--no-edit', 'feature'])).code).toBe(0);
/// ```
#[test]
fn a_lock_a_gone_git_left_does_not_end_a_merge() {
    for staged in [false, true] {
        let fixture: Fixture = fixture(format!("merge-dead-lock-{staged}").as_str());
        let repo: PathBuf = diverged(&fixture, "repo");
        if staged {
            stage_unrelated_work(&fixture, repo.as_path());
        }
        let head: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"])
            .trim()
            .to_owned();
        let lock: PathBuf = repo.join(".git/index.lock");
        std::fs::write(lock.as_path(), b"").expect("a Git left the lock");
        // The PID file `core.lockfilePid` leaves beside it, naming a process that has ended.
        std::fs::write(repo.join(".git/index~pid.lock"), b"pid 4294967\n")
            .expect("the PID file of a process that is gone");
        let mut command: Command =
            wrapped_commit(&fixture, repo.as_path(), &["merge", "--no-edit", "feature"]);
        command.env("CLI_GIT_WAIT_NOTICE_SECONDS", "1");
        let ended: Ended = run_acting_on_line(&mut command, "no longer runs", &mut || {});
        assert_eq!(ended.code, Some(0), "staged={staged}: {}", ended.stderr);
        assert!(
            ended.stderr.contains("removed the empty index lock")
                && ended.stderr.contains("the command goes on"),
            "the line says what became of the lock and that the merge goes on: {}",
            ended.stderr
        );
        assert!(
            !lock.exists(),
            "staged={staged}: the lock a gone process left is gone"
        );
        assert_eq!(
            parents(&fixture, repo.as_path()).len(),
            2,
            "staged={staged}: a merge commit"
        );
        assert_ne!(
            git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]).trim(),
            head,
            "staged={staged}: the branch moved"
        );
        assert_eq!(
            records_in(
                repo.join(".git/monochromatic-git-policy-cli-merges")
                    .as_path()
            ),
            Vec::<PathBuf>::new()
        );
        git(
            &fixture,
            repo.as_path(),
            &["fsck", "--strict", "--no-dangling"],
        );
        remove_settled(&fixture);
    }
}

/// What:
/// What:
///  Put a repository in the state a kill between dropping a merge record's capture ref and removing the record leaves,
///  and answer the record's path.
/// Why:
///  The state is the wrapper's own record bytes,
/// a landed merge,
/// a capture ref that is gone,
/// and (for the second round) the sibling marker that says the carry finished.
/// It is built from a real saved merge,
/// so the record names a real capture of the person's bytes,
/// and the ref that kept them is deleted the way the wrapper deletes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { record, bytes } = saveMergeAndFinish(fixture, repo);
/// git(["update-ref", "--no-deref", "-d", carried]); write(record, bytes); if (settled) write(record.replace(/\.json$/, ".settled"), "");
/// return record;
/// ```
fn killed_between_the_drop_and_the_removal(
    fixture: &Fixture,
    repo: &Path,
    settled: bool,
) -> PathBuf {
    std::fs::write(
        repo.join("f.txt"),
        b"my own edit of a file the merge changes\n",
    )
    .expect("the person's edit");
    let lock: PathBuf = repo.join(".git/index.lock");
    std::fs::write(lock.as_path(), b"").expect("a running program's lock");
    std::fs::write(
        repo.join(".git/index~pid.lock"),
        format!("pid {}\n", std::process::id()),
    )
    .expect("the PID file of a process that runs");
    let saved = super::commit::run_commit(fixture, repo, &["merge", "--no-edit", "feature"]);
    assert_eq!(
        saved.code,
        Some(0),
        "the merge is saved for a later finish: {}",
        String::from_utf8_lossy(&saved.stderr)
    );
    // The merge's one record is the saved one; its bytes are what the kill leaves behind.
    let directory: PathBuf = repo.join(".git/monochromatic-git-policy-cli-merges");
    let records: Vec<PathBuf> = records_in(directory.as_path());
    assert_eq!(records.len(), 1, "one merge leaves one record");
    let record: PathBuf = records[0].clone();
    let bytes: Vec<u8> = std::fs::read(record.as_path()).expect("the record");
    std::fs::remove_file(lock.as_path()).expect("the holder lets go");
    let _pid = std::fs::remove_file(repo.join(".git/index~pid.lock"));
    let finished = super::commit::run_commit(fixture, repo, &["status", "--porcelain=v1"]);
    assert_eq!(
        finished.code,
        Some(0),
        "{}",
        String::from_utf8_lossy(&finished.stderr)
    );
    assert_eq!(
        records_in(directory.as_path()),
        Vec::<PathBuf>::new(),
        "the merge is finished and its records are gone"
    );
    // The kill state: the merge landed and the carry is in the files, the record is back, and the ref it names is gone.
    for name in carried_refs(fixture, repo) {
        git(
            fixture,
            repo,
            &["update-ref", "--no-deref", "-d", name.as_str()],
        );
    }
    assert_eq!(
        carried_refs(fixture, repo),
        Vec::<String>::new(),
        "no ref keeps the capture any more"
    );
    std::fs::write(record.as_path(), bytes.as_slice()).expect("the record a kill left");
    if settled {
        std::fs::write(record.with_extension("settled"), b"")
            .expect("the marker of a finished carry");
    }
    return record;
}

/// What:
///  A kill between dropping a merge record's capture ref and removing the record is finished by the next command,
///  and a commit is made afterwards,
///  even once `git gc --prune=now` has collected the capture's objects.
/// Why:
///  Git refuses a compare-and-delete of a ref that is already gone,
/// so the record stayed for ever,
/// every command printed that a ref its record keeps could not be removed,
/// and after a gc the carry could not read the objects the record names and refused every command,
/// commit among them
/// (the second review of this branch,
/// its first finding,
/// against "Commits should never fail").
/// A deletion of a name that is already gone is what the deletion wanted,
/// and a record whose sibling says its carry finished needs nothing from the objects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const record = killedBetween(false); const after = await runCommit(["status"]);
/// expect(after.code).toBe(0); expect(existsSync(record)).toBe(false);
/// git(["gc", "--prune=now"]); expect((await runCommit(["commit", "--allow-empty", "-m", "after"])).code).toBe(0);
/// ```
#[test]
fn a_kill_after_the_capture_ref_is_dropped_is_finished_by_the_next_command() {
    for settled in [false, true] {
        let fixture: Fixture = fixture(format!("merge-kill-after-drop-{settled}").as_str());
        let repo: PathBuf = diverged(&fixture, "repo");
        let record: PathBuf =
            killed_between_the_drop_and_the_removal(&fixture, repo.as_path(), settled);
        let after =
            super::commit::run_commit(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
        let said: String = String::from_utf8_lossy(&after.stderr).into_owned();
        assert_eq!(
            after.code,
            Some(0),
            "settled={settled}: the next command reads the worktree: {said}"
        );
        assert!(
            !record.exists(),
            "settled={settled}: the record whose ref was already gone is removed: {said}"
        );
        assert!(
            !said.contains("could not be removed yet"),
            "settled={settled}: no notice about a ref that is gone: {said}"
        );
        // A collection of everything no ref names is what a person runs next, and the objects the record named go with it.
        git(&fixture, repo.as_path(), &["gc", "--prune=now", "--quiet"]);
        let committed = super::commit::run_commit(
            &fixture,
            repo.as_path(),
            &["commit", "--allow-empty", "--message=after the kill"],
        );
        let commit_said: String = String::from_utf8_lossy(&committed.stderr).into_owned();
        assert_eq!(
            committed.code,
            Some(0),
            "settled={settled}: a commit is made after the gc: {commit_said}"
        );
        assert_eq!(
            git_text(&fixture, repo.as_path(), &["log", "--format=%s", "-1"]).trim(),
            "after the kill",
            "settled={settled}: the commit is in the branch"
        );
        assert_eq!(
            records_in(
                repo.join(".git/monochromatic-git-policy-cli-merges")
                    .as_path()
            ),
            Vec::<PathBuf>::new(),
            "settled={settled}"
        );
        super::commit::remove_settled(&fixture);
    }
}

/// What:
///  A saved merge whose kept ref was pruned away is finished by the next command,
///  and a commit is made after it.
/// Why:
///  The record names the ref its merge commit was kept on,
/// and a wrapper that prunes kept refs by age removes that name while the record still waits
/// (`refs/cli-git/kept/`,
/// the answers of 2026-11-12T11:58:45-05:00).
/// The deletion of a name already gone is refused by Git,
/// and the record then stayed for ever with the notice that a ref it keeps could not be removed
/// (the second review of this branch,
/// its first finding,
/// whose shape the side ref shares with the capture's ref).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const saved = await wrapped(["merge", "--no-edit", "feature"]); git(["update-ref", "--no-deref", "-d", sideRefOf(saved.stderr)]);
/// rm(lock); const after = await wrapped(["status"]); expect(after.code).toBe(0); expect(records()).toEqual([]);
/// ```
#[test]
fn a_saved_merge_whose_kept_ref_was_pruned_is_finished_by_the_next_command() {
    let fixture: Fixture = fixture("merge-kept-ref-pruned");
    let repo: PathBuf = diverged(&fixture, "repo");
    std::fs::write(
        repo.join("f.txt"),
        b"my own edit of a file the merge changes\n",
    )
    .expect("the person's edit");
    let lock: PathBuf = repo.join(".git/index.lock");
    std::fs::write(lock.as_path(), b"").expect("a running program's lock");
    std::fs::write(
        repo.join(".git/index~pid.lock"),
        format!("pid {}\n", std::process::id()),
    )
    .expect("the PID file of a process that runs");
    let saved =
        super::commit::run_commit(&fixture, repo.as_path(), &["merge", "--no-edit", "feature"]);
    let said: String = String::from_utf8_lossy(&saved.stderr).into_owned();
    assert_eq!(
        saved.code,
        Some(0),
        "the merge is saved for a later finish: {said}"
    );
    let side: String = side_ref_of(said.as_str());
    let merged: String = git_text(&fixture, repo.as_path(), &["rev-parse", side.as_str()])
        .trim()
        .to_owned();
    // The prune of kept refs by age, which is another command's work, removes the name the record keeps.
    git(
        &fixture,
        repo.as_path(),
        &["update-ref", "--no-deref", "-d", side.as_str()],
    );
    assert_eq!(
        kept_refs(&fixture, repo.as_path()),
        Vec::<String>::new(),
        "the kept ref is pruned away"
    );
    std::fs::remove_file(lock.as_path()).expect("the holder lets go");
    let _pid = std::fs::remove_file(repo.join(".git/index~pid.lock"));
    let finished =
        super::commit::run_commit(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    let out: String = String::from_utf8_lossy(&finished.stderr).into_owned();
    assert_eq!(finished.code, Some(0), "the next command goes on: {out}");
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]).trim(),
        merged,
        "the saved merge is in the branch: {out}"
    );
    assert_eq!(
        records_in(
            repo.join(".git/monochromatic-git-policy-cli-merges")
                .as_path()
        ),
        Vec::<PathBuf>::new(),
        "the record goes: {out}"
    );
    assert!(
        !out.contains("could not be removed yet"),
        "no notice about a ref that is gone: {out}"
    );
    let committed = super::commit::run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--allow-empty", "--message=after the prune"],
    );
    assert_eq!(
        committed.code,
        Some(0),
        "a commit is made: {}",
        String::from_utf8_lossy(&committed.stderr)
    );
    super::commit::remove_settled(&fixture);
}

///  The side ref a deferred merge's line names.
/// Why:
///  The control reads the merge commit from the very name the person is given,
/// so the line and the ref cannot disagree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const side = /saved on (\S+)/.exec(stderr)?.[1];
/// ```
/// The carried refs the wrapper keeps in `repo`.
fn carried_refs(
    fixture: &Fixture,
    repo: &Path,
) -> Vec<String> {
    let listed: String = git_text(
        fixture,
        repo,
        &[
            "for-each-ref",
            "--format=%(refname)",
            "refs/cli-git/carried",
        ],
    );
    return listed
        .lines()
        .map(|line| {
            return line.trim().to_owned();
        })
        .filter(|name| {
            return !name.is_empty();
        })
        .collect();
}

/// What:
///  A merge saved behind a live foreign `index.lock` while the worktree holds an edit to a path the merge changes
///  finishes once,
///  and then leaves no ref and no record behind.
/// Why:
///  The save's one record names the capture of the person's bytes,
/// and its finish must be able to let the capture go,
/// or the person is left with refs and records nothing will ever remove,
/// and a notice on every later command
/// (the alpha.14 audit's finding 3).
/// The edit is to `f.txt`,
/// a path the merge changes,
/// which is what makes the merge capture anything at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// write('f.txt', 'mine\n'); await mergeBehindLiveLock(); rm(lock); await wrapped(['status']);
/// expect(carriedRefs()).toEqual([]); expect(keptRefs()).toEqual([]); expect(records()).toEqual([]);
/// const later = await wrapped(['diff', '--stat']); expect(later.stderr).not.toContain('finished');
/// ```
#[test]
fn a_saved_merge_that_carries_an_edit_leaves_no_ref_and_no_record_behind() {
    let fixture: Fixture = fixture("merge-saved-carry-cleanup");
    let repo: PathBuf = diverged(&fixture, "repo");
    std::fs::write(
        repo.join("f.txt"),
        b"my own edit of a file the merge changes\n",
    )
    .expect("the person's edit");
    let lock: PathBuf = repo.join(".git/index.lock");
    std::fs::write(lock.as_path(), b"").expect("a running program's lock");
    std::fs::write(
        repo.join(".git/index~pid.lock"),
        format!("pid {}\n", std::process::id()),
    )
    .expect("the PID file of this process, which runs");
    let saved =
        super::commit::run_commit(&fixture, repo.as_path(), &["merge", "--no-edit", "feature"]);
    let said: String = String::from_utf8_lossy(&saved.stderr).into_owned();
    assert_eq!(
        saved.code,
        Some(0),
        "the merge is saved, not failed: {said}"
    );
    assert!(
        said.contains("saved on refs/cli-git/kept/"),
        "the side ref is named: {said}"
    );
    let merged: String = git_text(
        &fixture,
        repo.as_path(),
        &["rev-parse", side_ref_of(said.as_str()).as_str()],
    )
    .trim()
    .to_owned();
    assert_eq!(
        records_in(
            repo.join(".git/monochromatic-git-policy-cli-merges")
                .as_path()
        )
        .len(),
        1,
        "one merge leaves one record"
    );
    assert_eq!(
        carried_refs(&fixture, repo.as_path()).len(),
        1,
        "the edit is kept on a carried ref"
    );
    std::fs::remove_file(lock.as_path()).expect("the holder lets go");
    let _pid = std::fs::remove_file(repo.join(".git/index~pid.lock"));
    // The next command finishes the merge, once.
    let finished =
        super::commit::run_commit(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    let result: String = String::from_utf8_lossy(&finished.stderr).into_owned();
    assert_eq!(finished.code, Some(0), "{result}");
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]).trim(),
        merged,
        "the branch holds the saved merge"
    );
    let file: Vec<u8> = std::fs::read(repo.join("f.txt")).expect("the person's file");
    let carried: String = String::from_utf8_lossy(file.as_slice()).into_owned();
    assert!(
        carried.contains("my own edit of a file the merge changes"),
        "the edit is carried: {carried}"
    );
    assert_eq!(
        records_in(
            repo.join(".git/monochromatic-git-policy-cli-merges")
                .as_path()
        ),
        Vec::<PathBuf>::new(),
        "no record stays: {result}"
    );
    assert_eq!(
        kept_refs(&fixture, repo.as_path()),
        Vec::<String>::new(),
        "the side ref goes: {result}"
    );
    assert_eq!(
        carried_refs(&fixture, repo.as_path()),
        Vec::<String>::new(),
        "the carried ref goes: {result}"
    );
    // A read-only command afterwards says nothing about a merge: nothing is left to finish and nothing to retry.
    let later = super::commit::run_commit(&fixture, repo.as_path(), &["diff", "--stat"]);
    let quiet: String = String::from_utf8_lossy(&later.stderr).into_owned();
    assert!(
        !quiet.contains("finished the merge saved on") && !quiet.contains("could not be removed"),
        "no merge is spoken of any more: {quiet}"
    );
    git(
        &fixture,
        repo.as_path(),
        &["fsck", "--strict", "--no-dangling"],
    );
    remove_settled(&fixture);
}

/// What:
///  A merge typed while an earlier commit of its branch is held behind a lock does not land before it:
///  the merge saves itself beside the checkout,
///  and the next command lands the held commit first and then the merge.
/// Why:
///  A merge that landed first on the same file changed the tree the held commit carried
///  and took the held commit's message and author out of the history.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// holdCommitBehindLock('held change'); const merge = pausedMerge(); removeLock(); release(merge); expect(merge.stderr).toContain('held commit'); expect(await run(['status']).code).toBe(0); expect(subjects()).toContain('held change')
/// ```
#[test]
fn a_merge_lands_after_an_earlier_held_commit_of_its_branch() {
    for round in 0..20 {
        a_merge_lands_after_an_earlier_held_commit_of_its_branch_once(round);
    }
}

/// One round of the merge-behind-a-held-commit control.
fn a_merge_lands_after_an_earlier_held_commit_of_its_branch_once(round: usize) {
    let fixture: Fixture = fixture(format!("merge-behind-held-commit-{round}").as_str());
    shorten_reference_lock_wait(&fixture);
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    std::fs::write(repo.join("f.txt"), b"base\n").expect("base file");
    git(&fixture, repo.as_path(), &["add", "--", "f.txt"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base", "--", "f.txt"],
    );
    git(
        &fixture,
        repo.as_path(),
        &["switch", "--quiet", "--create", "feature"],
    );
    std::fs::write(repo.join("f.txt"), b"shared change\n").expect("feature file");
    std::fs::write(repo.join("g.txt"), b"another file\n").expect("feature adds a file");
    git(&fixture, repo.as_path(), &["add", "--", "g.txt"]);
    git(
        &fixture,
        repo.as_path(),
        &[
            "commit",
            "--quiet",
            "--message=feature change",
            "--",
            "f.txt",
            "g.txt",
        ],
    );
    git(&fixture, repo.as_path(), &["switch", "--quiet", "main"]);
    let before: String = git_text(&fixture, repo.as_path(), &["rev-parse", "main"])
        .trim()
        .to_owned();
    let lock: PathBuf = repo.join(".git/refs/heads/main.lock");
    std::fs::create_dir_all(lock.parent().expect("lock folder")).expect("lock folder");
    let lock_file: std::fs::File = std::fs::File::create(lock.as_path()).expect("the lock");
    lock_file
        .set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(120))
        .expect("the lock's age");
    std::fs::write(repo.join("f.txt"), b"shared change\n").expect("held file");
    let held = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=held change", "--", "f.txt"],
    );
    let held_said: String = String::from_utf8_lossy(&held.stderr).into_owned();
    assert_eq!(held.code, Some(0), "the held commit is made: {held_said}");
    assert!(
        held_said.contains("is held"),
        "the commit is held: {held_said}"
    );
    if let Ok(mut service) = fixture.service.lock() {
        drop(service.take());
    }
    let _ended: Vec<i32> =
        crate::support_fixture_ends_started_services::end_the_programs_running_from(
            fixture.root.as_path(),
        );
    // No competing fixture service runs beside the commands that check the held commit and saved merge.
    *fixture.service_launch.lock().expect("the service launch") =
        crate::support_resource_limits::ServiceLaunch {
            the_command_starts_it: true,
            ..crate::support_resource_limits::ServiceLaunch::default()
        };
    let markers: PathBuf = fixture.root.join("markers");
    std::fs::create_dir(&markers).expect("marker directory");
    let mut command: Command = wrapped_commit(
        &fixture,
        repo.as_path(),
        &["merge", "--no-ff", "--no-edit", "feature"],
    );
    command.env(
        PHASE_SIGNAL_VARIABLE,
        format!("merge-intent:pause:{}", markers.display()),
    );
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let child = spawn_owned(&mut command).expect("the merge starts");
    let began = std::time::Instant::now();
    while !markers.join("merge-intent.reached").exists() {
        assert!(
            began.elapsed() < PATIENCE,
            "the merge never reached the point between computing and applying"
        );
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    std::fs::write(markers.join("merge-intent.release"), b"").expect("release the merge");
    let output = supervised_wait(child, &[], || {});
    let merge_said: String = String::from_utf8_lossy(&output.stderr).into_owned();
    assert_eq!(
        output.status.code(),
        Some(0),
        "the merge waits behind the held commit and exits 0: {merge_said}"
    );
    assert!(
        merge_said.contains("earlier held commit") && merge_said.contains("held commit"),
        "the merge names the held commit it waits behind: {merge_said}"
    );
    assert!(
        merge_said.contains("saved on refs/cli-git/kept/"),
        "the merge is saved for a later command: {merge_said}"
    );
    let while_locked = run_commit(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    let while_locked_said: String = String::from_utf8_lossy(&while_locked.stderr).into_owned();
    assert_eq!(
        while_locked.code,
        Some(0),
        "a command while the lock stands waits whole and goes on: {while_locked_said}"
    );
    assert!(
        !while_locked_said.contains("partly installed"),
        "nothing of the merge is installed while the lock stands: {while_locked_said}"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "main"]).trim(),
        before,
        "the branch stays where it was while the lock stands: {while_locked_said}"
    );
    std::fs::remove_file(lock.as_path()).expect("the lock goes after the merge saved");
    let status = run_commit(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    let status_said: String = String::from_utf8_lossy(&status.stderr).into_owned();
    assert_eq!(
        status.code,
        Some(0),
        "the next command settles both: {status_said}"
    );
    let subjects: String = git_text(&fixture, repo.as_path(), &["log", "--format=%s", "-4"]);
    assert!(
        subjects.contains("held change") && subjects.contains("Merge branch 'feature'"),
        "the held commit and the merge are both in the history: {subjects} (status said: {status_said})"
    );
    assert!(
        subjects
            .find("Merge branch 'feature'")
            .is_some_and(|merge_at| {
                return subjects
                    .find("held change")
                    .is_some_and(|held_at| return merge_at < held_at);
            }),
        "the merge sits above the held commit: {subjects}"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["show", "HEAD:f.txt"]).trim(),
        "shared change",
        "the merged file holds the change"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["show", "HEAD:g.txt"]).trim(),
        "another file",
        "the merged tree holds the file the merge added"
    );
    remove_settled(&fixture);
}

/// What:
///  A merge saved behind a held commit waits whole while only `packed-refs.lock` holds that commit,
///  and the held commit lands before the merge.
/// Why:
///  A held commit's write deletes its side ref,
///  and deleting a packed side ref needs `packed-refs.lock`,
///  while the merge's own branch write needs only the branch's lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// holdByPackedRefsLock(); const merge = mergeFeature(); expect(merge.code).toBe(0); const s = status(); expect(s.code).toBe(0); expect(main()).toBe(before); rm('.git/packed-refs.lock'); status(); expect(subjects()).toContain('held change'); expect(subjects()).toContain("Merge branch 'feature'")
/// ```
#[test]
fn a_merge_waits_whole_while_only_packed_refs_lock_holds_an_earlier_commit() {
    let fixture: Fixture = fixture("merge-behind-packed-refs-lock");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    std::fs::write(repo.join("f.txt"), b"base\n").expect("base file");
    git(&fixture, repo.as_path(), &["add", "--", "f.txt"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base", "--", "f.txt"],
    );
    git(
        &fixture,
        repo.as_path(),
        &["switch", "--quiet", "--create", "feature"],
    );
    std::fs::write(repo.join("f.txt"), b"shared change\n").expect("feature file");
    git(
        &fixture,
        repo.as_path(),
        &[
            "commit",
            "--quiet",
            "--message=feature change",
            "--",
            "f.txt",
        ],
    );
    git(&fixture, repo.as_path(), &["switch", "--quiet", "main"]);
    let before: String = git_text(&fixture, repo.as_path(), &["rev-parse", "main"])
        .trim()
        .to_owned();
    let branch_lock: PathBuf = repo.join(".git/refs/heads/main.lock");
    let branch_lock_file: std::fs::File =
        std::fs::File::create(branch_lock.as_path()).expect("the lock");
    branch_lock_file
        .set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(120))
        .expect("the lock's age");
    std::fs::write(repo.join("f.txt"), b"shared change\n").expect("held file");
    let held = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=held change", "--", "f.txt"],
    );
    let held_said: String = String::from_utf8_lossy(&held.stderr).into_owned();
    assert_eq!(held.code, Some(0), "the held commit is made: {held_said}");
    assert!(
        held_said.contains("is held"),
        "the commit is held: {held_said}"
    );
    git(&fixture, repo.as_path(), &["pack-refs", "--all"]);
    let packed_lock: PathBuf = repo.join(".git/packed-refs.lock");
    let packed_lock_file: std::fs::File =
        std::fs::File::create(packed_lock.as_path()).expect("the packed refs lock");
    packed_lock_file
        .set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(120))
        .expect("the packed lock's age");
    std::fs::remove_file(branch_lock.as_path()).expect("the branch lock goes");
    if let Ok(mut service) = fixture.service.lock() {
        drop(service.take());
    }
    let merge = run_commit(
        &fixture,
        repo.as_path(),
        &["merge", "--no-ff", "--no-edit", "feature"],
    );
    let merge_said: String = String::from_utf8_lossy(&merge.stderr).into_owned();
    assert_eq!(merge.code, Some(0), "the merge saves itself: {merge_said}");
    assert!(
        merge_said.contains("saved on refs/cli-git/kept/"),
        "the merge names its side ref: {merge_said}"
    );
    let while_held = run_commit(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    let while_held_said: String = String::from_utf8_lossy(&while_held.stderr).into_owned();
    assert_eq!(
        while_held.code,
        Some(0),
        "the command while only packed-refs.lock stands goes on: {while_held_said}"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "main"]).trim(),
        before,
        "the merge does not land ahead of the held commit: {while_held_said}"
    );
    std::fs::remove_file(packed_lock.as_path()).expect("the packed refs lock goes");
    let after = run_commit(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    let after_said: String = String::from_utf8_lossy(&after.stderr).into_owned();
    assert_eq!(
        after.code,
        Some(0),
        "the next command lands both: {after_said}"
    );
    let subjects: String = git_text(&fixture, repo.as_path(), &["log", "--format=%s", "-4"]);
    assert!(
        subjects.contains("held change") && subjects.contains("Merge branch 'feature'"),
        "both the held commit and the merge are in the history: {subjects} (said: {after_said})"
    );
    assert!(
        subjects
            .find("Merge branch 'feature'")
            .is_some_and(|merge_at| {
                return subjects
                    .find("held change")
                    .is_some_and(|held_at| return merge_at < held_at);
            }),
        "the merge sits above the held commit: {subjects}"
    );
    remove_settled(&fixture);
}

/// What:
///  A merge saved behind a held commit leaves an edit the person made on top of that held commit untouched.
/// Why:
///  Only bytes differing from the landed held commit are the person's;
///  the merge must not write over them.
#[test]
fn a_merge_saved_behind_a_held_commit_leaves_the_persons_edit_untouched() {
    let fixture: Fixture = fixture("merge-behind-held-edit");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    std::fs::write(repo.join("f.txt"), b"base\n").expect("base file");
    git(&fixture, repo.as_path(), &["add", "--", "f.txt"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base", "--", "f.txt"],
    );
    git(
        &fixture,
        repo.as_path(),
        &["switch", "--quiet", "--create", "feature"],
    );
    std::fs::write(repo.join("f.txt"), b"shared change\n").expect("feature file");
    git(
        &fixture,
        repo.as_path(),
        &[
            "commit",
            "--quiet",
            "--message=feature change",
            "--",
            "f.txt",
        ],
    );
    git(&fixture, repo.as_path(), &["switch", "--quiet", "main"]);
    let lock: PathBuf = repo.join(".git/refs/heads/main.lock");
    std::fs::create_dir_all(lock.parent().expect("lock folder")).expect("lock folder");
    let lock_file: std::fs::File = std::fs::File::create(lock.as_path()).expect("the lock");
    lock_file
        .set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(120))
        .expect("the lock's age");
    std::fs::write(repo.join("f.txt"), b"shared change\n").expect("held file");
    let held = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=held change", "--", "f.txt"],
    );
    assert_eq!(
        held.code,
        Some(0),
        "{}",
        String::from_utf8_lossy(&held.stderr)
    );
    if let Ok(mut service) = fixture.service.lock() {
        drop(service.take());
    }
    std::fs::write(repo.join("f.txt"), b"the person's edit\n").expect("person's edit");
    let markers: PathBuf = fixture.root.join("markers");
    std::fs::create_dir(&markers).expect("marker directory");
    let mut command: Command = wrapped_commit(
        &fixture,
        repo.as_path(),
        &["merge", "--no-ff", "--no-edit", "feature"],
    );
    command.env(
        PHASE_SIGNAL_VARIABLE,
        format!("merge-intent:pause:{}", markers.display()),
    );
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let child = spawn_owned(&mut command).expect("the merge starts");
    let began = std::time::Instant::now();
    while !markers.join("merge-intent.reached").exists() {
        assert!(
            began.elapsed() < PATIENCE,
            "the merge never reached the point between computing and applying"
        );
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    std::fs::write(markers.join("merge-intent.release"), b"").expect("release the merge");
    let output = supervised_wait(child, &[], || {});
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    std::fs::remove_file(lock.as_path()).expect("the lock goes after the merge saved");
    let status = run_commit(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    let status_said: String = String::from_utf8_lossy(&status.stderr).into_owned();
    assert_eq!(status.code, Some(0), "{status_said}");
    assert_eq!(
        std::fs::read_to_string(repo.join("f.txt")).expect("f.txt"),
        "the person's edit\n",
        "the person's edit stays untouched: {status_said}"
    );
    let subjects: String = git_text(&fixture, repo.as_path(), &["log", "--format=%s", "-3"]);
    assert!(
        subjects.contains("held change"),
        "the held commit landed: {subjects} ({status_said})"
    );
    remove_settled(&fixture);
}

fn side_ref_of(said: &str) -> String {
    // Every wait notice can say the merge is saved on a ref of its own, so the line is read at the ref it names.
    let (_, rest) = said
        .split_once("saved on refs/")
        .expect("the line names the side ref");
    return format!(
        "refs/{}",
        rest.split_whitespace().next().expect("a ref name")
    );
}

/// The side refs the wrapper keeps in `repo`.
fn kept_refs(
    fixture: &Fixture,
    repo: &Path,
) -> Vec<String> {
    let listed: String = git_text(
        fixture,
        repo,
        &["for-each-ref", "--format=%(refname)", "refs/cli-git/kept"],
    );
    return listed
        .lines()
        .map(|line| {
            return line.trim().to_owned();
        })
        .filter(|name| {
            return !name.is_empty();
        })
        .collect();
}

/// What:
///  A merge that meets an index lock it may not clear saves its result on a side ref,
///  exits 0,
///  says so,
///  and the next command in that worktree finishes the checkout once the lock is free,
///  keeping an edit made meanwhile to a file the merge does not change.
/// Why:
///  That is the owner's answer for a live foreign `index.lock` (`SPEC.md:2187`):
/// "a merge saves its result on a side ref,
/// exits 0,
/// and finishes the checkout when the lock frees,
/// carrying edits made meanwhile forward",
/// and "Manual merge should never fail too.".
/// The lock holds the whole index beside a PID file of a process that is gone,
/// which is what a person's editor-phase `git commit --all` leaves and what the removal proof refuses,
/// so the wait ends at once
///  and the control needs no minute of patience.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const saved = await wrapped(['merge', '--no-edit', 'feature']); expect(saved.code).toBe(0);
/// const side = sideRefOf(saved.stderr); expect(parents(await revParse(side))).toHaveLength(2);
/// write('u.txt', edit); rm(lock); await wrapped(['status']); expect(await revParse('HEAD')).toEqual(await revParse(side)); expect(read('u.txt')).toEqual(edit);
/// ```
#[test]
fn a_merge_that_may_not_clear_the_lock_saves_itself_and_the_next_command_finishes_it() {
    let fixture: Fixture = fixture("merge-deferred-save");
    let repo: PathBuf = diverged(&fixture, "repo");
    let head: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"])
        .trim()
        .to_owned();
    let lock: PathBuf = repo.join(".git/index.lock");
    let whole: Vec<u8> = std::fs::read(repo.join(".git/index")).expect("the whole index");
    std::fs::write(lock.as_path(), whole).expect("a lock with a whole index");
    std::fs::write(repo.join(".git/index~pid.lock"), b"pid 4294967\n")
        .expect("the PID file of a process that is gone");
    let saved =
        super::commit::run_commit(&fixture, repo.as_path(), &["merge", "--no-edit", "feature"]);
    let said: String = String::from_utf8_lossy(&saved.stderr).into_owned();
    assert_eq!(
        saved.code,
        Some(0),
        "a merge that may not clear the lock still exits 0: {said}"
    );
    assert!(
        said.contains("saved on refs/cli-git/kept/"),
        "the side ref is named: {said}"
    );
    assert!(
        said.contains("The next git command in this worktree finishes the checkout"),
        "{said}"
    );
    assert!(
        said.contains("This merge wrote nothing to your files"),
        "a merge that captured nothing claims no path it changed: {said}"
    );
    let side: String = side_ref_of(said.as_str());
    let merged: String = git_text(&fixture, repo.as_path(), &["rev-parse", side.as_str()])
        .trim()
        .to_owned();
    assert_eq!(
        parents_of(&fixture, repo.as_path(), merged.as_str()).len(),
        2,
        "the side ref names a merge commit"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]).trim(),
        head,
        "the branch did not move yet"
    );
    assert_eq!(
        records_in(
            repo.join(".git/monochromatic-git-policy-cli-merges")
                .as_path()
        )
        .len(),
        1,
        "one merge leaves one record"
    );
    // The person works on while the lock is held, in a file the merge does not change.
    std::fs::write(
        repo.join("u.txt"),
        b"an edit made while the lock was held\n",
    )
    .expect("the person's edit");
    std::fs::remove_file(lock.as_path()).expect("the other program lets go");
    let _pid = std::fs::remove_file(repo.join(".git/index~pid.lock"));
    // The next command finishes the checkout.
    let finished =
        super::commit::run_commit(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    let result: String = String::from_utf8_lossy(&finished.stderr).into_owned();
    assert_eq!(finished.code, Some(0), "{result}");
    assert!(
        result.contains("finished the merge saved on refs/cli-git/kept/"),
        "the finish is stated: {result}"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]).trim(),
        merged,
        "the branch holds the saved merge"
    );
    assert_eq!(
        std::fs::read(repo.join("u.txt")).expect("the person's file"),
        b"an edit made while the lock was held\n",
        "the edit made meanwhile is kept"
    );
    assert!(
        repo.join("dir/new.txt").exists(),
        "the merge's own files are in the checkout"
    );
    assert_eq!(
        records_in(
            repo.join(".git/monochromatic-git-policy-cli-merges")
                .as_path()
        ),
        Vec::<PathBuf>::new(),
        "no record stays"
    );
    assert_eq!(
        kept_refs(&fixture, repo.as_path()),
        Vec::<String>::new(),
        "the side ref goes away when the merge lands"
    );
    git(
        &fixture,
        repo.as_path(),
        &["fsck", "--strict", "--no-dangling"],
    );
    remove_settled(&fixture);
}

/// What:
///  A merge that meets a lock a running process holds open saves its result at once,
///  exits 0,
///  names that process and the proof the scan made,
///  and the next command in that worktree finishes the checkout once the lock is gone.
/// Why:
///  A holder that runs is not this command's to remove,
///  so the merge must not fail and its result must not be collectable before it lands,
///  and the merge does not wait for another program's command either
///  (`SPEC.md`,
///  "Merges and commits never fail";
///  the audit of alpha.12 named above).
///  The holder is a process of this account holding the file open,
///  which is the proof the scan makes;
///  a PID file naming this test process proves nothing,
///  because this binary's command name is not Git's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const holder = holdOpenUntilTheScanSeesIt(lock)
/// const saved = await wrapped(['merge', '--no-edit', 'feature'])
/// expect(saved.code).toBe(0)
/// expect(saved.stderr).toContain('proven by an open descriptor')
/// const side = sideRefOf(saved.stderr)
/// expect(parents(await revParse(side))).toHaveLength(2)
/// rm(lock)
/// holder.kill()
/// await wrapped(['status'])
/// expect(await revParse('HEAD')).toEqual(await revParse(side))
/// ```
#[test]
fn a_merge_that_meets_a_holder_proven_alive_saves_itself_at_once() {
    let fixture: Fixture = fixture("merge-live-holder-saved");
    let repo: PathBuf = diverged(&fixture, "repo");
    let head: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"])
        .trim()
        .to_owned();
    let lock: PathBuf = repo.join(".git/index.lock");
    std::fs::write(lock.as_path(), b"").expect("a running program's lock");
    let mut holder: std::process::Child =
        hold_the_index_open_until_the_scan_sees_it(lock.as_path());
    let saved =
        super::commit::run_commit(&fixture, repo.as_path(), &["merge", "--no-edit", "feature"]);
    let said: String = String::from_utf8_lossy(&saved.stderr).into_owned();
    assert_eq!(
        saved.code,
        Some(0),
        "a merge behind a running holder still exits 0: {said}"
    );
    assert!(
        said.contains(format!("PID {}", holder.id()).as_str()),
        "the holder is named: {said}"
    );
    assert!(
        said.contains("proven by an open descriptor"),
        "the proof is named: {said}"
    );
    assert!(
        said.contains("this merge does not wait for it"),
        "the line says the merge did not wait: {said}"
    );
    assert!(
        !said.contains("waits for the index lock"),
        "nothing promises a wait the merge does not make: {said}"
    );
    assert!(said.contains("saved on refs/cli-git/kept/"), "{said}");
    // The line says what this merge does, not what Git does after a wait it never makes.
    assert!(
        !said.contains("reports what Git says"),
        "no line promises another command's report: {said}"
    );
    assert!(
        !said.contains("meets Git's own refusal"),
        "no line promises a refusal the merge does not make: {said}"
    );
    let side: String = side_ref_of(said.as_str());
    let merged: String = git_text(&fixture, repo.as_path(), &["rev-parse", side.as_str()])
        .trim()
        .to_owned();
    assert_eq!(
        parents_of(&fixture, repo.as_path(), merged.as_str()).len(),
        2,
        "the side ref names a merge commit"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]).trim(),
        head,
        "the branch has not moved"
    );
    std::fs::remove_file(lock.as_path()).expect("the name of the lock goes");
    let _ended = holder.kill();
    // What: `wait_within` waits for the holder under `PATIENCE` and ends it at that bound, answering its status.
    // Why:  `Child::wait` waits with no end, and a holder the kernel holds would hold this control and the whole suite;
    //       nothing reads the status here, so the error of a held child is let go as `wait_within`'s own sentence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const collected = waitWithin(holder, PATIENCE);
    // ```
    let _collected =
        monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within(holder, PATIENCE);
    let finished =
        super::commit::run_commit(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    assert_eq!(
        finished.code,
        Some(0),
        "{}",
        String::from_utf8_lossy(&finished.stderr)
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]).trim(),
        merged,
        "the branch holds the saved merge"
    );
    assert_eq!(
        kept_refs(&fixture, repo.as_path()),
        Vec::<String>::new(),
        "the side ref goes away when the merge lands"
    );
    remove_settled(&fixture);
}

/// How long a holder this control starts may take to appear in the scan,
/// so a broken start fails the control instead of holding it.
const HOW_LONG_A_HOLDER_MAY_TAKE_TO_APPEAR: std::time::Duration =
    std::time::Duration::from_secs(20);

/// What:
///  Start a process of this account that holds `lock` open on descriptor 3,
///  and wait for the scan the wrapper makes to see it,
///  bounded,
///  so the merge it tests meets a holder that is there.
/// Why:
///  A control about a holder proven alive needs the proof in place before the merge runs,
///  and a shell that has not reached its redirect yet is a process holding nothing.
///  The scan is the one the wrapper reads,
///  so the control waits on the same fact.
pub(super) fn hold_the_index_open_until_the_scan_sees_it(lock: &Path) -> std::process::Child {
    let holder: std::process::Child = spawn_owned(
        std::process::Command::new("sh")
            .args([
                "-c",
                "exec 3<>\"$0\"; exec sleep 30",
                lock.to_str().expect("a UTF-8 lock path"),
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null()),
    )
    .expect("a holder starts");
    let began: std::time::Instant = std::time::Instant::now();
    while !the_scan_sees(lock, holder.id()) {
        assert!(
            began.elapsed() < HOW_LONG_A_HOLDER_MAY_TAKE_TO_APPEAR,
            "the scan never saw the holder {}",
            holder.id()
        );
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    return holder;
}

/// Whether the host's bounded scan for open holders sees `pid` holding `lock` open.
fn the_scan_sees(
    lock: &Path,
    pid: u32,
) -> bool {
    let Ok(Some(metadata)) = git_policy_cli::waiting_your_turn_to_change_git_files::gathering_the_evidence_about_a_foreign_index_lock::index_lock_evidence::read_lock_metadata(lock)
    else {
        return false;
    };
    let seen = git_policy_cli::waiting_your_turn_to_change_git_files::gathering_the_evidence_about_a_foreign_index_lock::index_lock_evidence_holder_scans::the_bounded_holder_scan_where_only_a_writer_counts(
        lock,
        metadata.device,
        metadata.inode,
    );
    return seen.holders.iter().any(|holder| {
        return holder.pid == i64::from(pid);
    });
}

/// What:
///  The variable that shortens the wait a merge makes for a merge another command left open,
///  so a control of what a held merge does reaches that bound in a moment instead of a minute.
/// Why:
///  The shipped bound is `MERGE_LOCK_CEILING`,
///  and three controls of the owner's own commands would pay it each;
///  a build without the `test-only-switches` feature answers nothing to this variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// command.env('CLI_GIT_TEST_ONLY_OPEN_MERGE_CEILING_MS', '1200')
/// ```
const OPEN_MERGE_CEILING_VARIABLE: &str = "CLI_GIT_TEST_ONLY_OPEN_MERGE_CEILING_MS";

/// The milliseconds that switch is set to in a control:
/// long enough that the wait is a real wait,
/// short enough that three of them cost a few seconds.
const OPEN_MERGE_CEILING_MILLIS: &str = "1200";

/// What:
///  A repository whose `main` and `other` both change `one.txt` and `two.txt`,
///  so a merge of `other` stops on a conflict in both and can be left open,
///  whose `feature` changes `free.txt`,
///  which neither of them touches,
///  and whose `clash` changes `one.txt` and `two.txt` from `main`'s side,
///  so a merge of it conflicts with `main` alone.
/// Why:
///  The state this file's new controls are about is a merge that stopped on a conflict and was left open,
///  and a merge of a branch that does not conflict is what a person asks for in that checkout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aCheckoutWhereOtherConflicts(fixture): PathBuf;
/// ```
fn a_checkout_where_other_conflicts(fixture: &Fixture) -> PathBuf {
    let repo: PathBuf = repository(fixture, OsStr::new("repo"));
    for file in ["one.txt", "two.txt", "free.txt"] {
        std::fs::write(repo.join(file), format!("{file} base\n")).expect("file");
        git(fixture, repo.as_path(), &["add", "--", file]);
    }
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    git(
        fixture,
        repo.as_path(),
        &["switch", "--quiet", "--create", "other"],
    );
    for file in ["one.txt", "two.txt"] {
        std::fs::write(repo.join(file), format!("{file} other\n")).expect("file");
    }
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=other work"],
    );
    git(fixture, repo.as_path(), &["switch", "--quiet", "main"]);
    git(
        fixture,
        repo.as_path(),
        &["switch", "--quiet", "--create", "feature"],
    );
    std::fs::write(repo.join("free.txt"), b"free.txt feature\n").expect("file");
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=feature work"],
    );
    git(fixture, repo.as_path(), &["switch", "--quiet", "main"]);
    for file in ["one.txt", "two.txt"] {
        std::fs::write(repo.join(file), format!("{file} main\n")).expect("file");
    }
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=main work"],
    );
    git(
        fixture,
        repo.as_path(),
        &["switch", "--quiet", "--create", "clash"],
    );
    for file in ["one.txt", "two.txt"] {
        std::fs::write(repo.join(file), format!("{file} clash\n")).expect("file");
    }
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=clash work"],
    );
    git(fixture, repo.as_path(), &["switch", "--quiet", "main"]);
    return repo;
}

/// What:
///  A repository whose `one.txt` has twelve lines,
///  whose `main` and `other` change the second of them differently,
///  so a merge of `other` stops on a conflict in that path and can be left open,
///  and whose `beside` changes the eleventh line,
///  which merges into `main` cleanly while it changes the same path.
/// Why:
///  A merge whose own paths the merge that is open holds unmerged is the state this control is about:
///  the path must be one the open merge left conflicted and one this merge writes,
///  and this merge must not have a conflict of its own,
///  or it would stop for that reason instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aCheckoutWhereACleanBranchTouchesTheConflictedPath(fixture): PathBuf;
/// ```
fn a_checkout_where_a_clean_branch_touches_the_conflicted_path(fixture: &Fixture) -> PathBuf {
    let repo: PathBuf = repository(fixture, OsStr::new("repo"));
    std::fs::write(repo.join("one.txt"), lines_of_one()).expect("file");
    std::fs::write(repo.join("two.txt"), b"two.txt base\n").expect("file");
    for file in ["one.txt", "two.txt"] {
        git(fixture, repo.as_path(), &["add", "--", file]);
    }
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    git(
        fixture,
        repo.as_path(),
        &["switch", "--quiet", "--create", "other"],
    );
    std::fs::write(repo.join("one.txt"), lines_of_one_at(2, "other")).expect("file");
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=other work"],
    );
    git(fixture, repo.as_path(), &["switch", "--quiet", "main"]);
    git(
        fixture,
        repo.as_path(),
        &["switch", "--quiet", "--create", "beside"],
    );
    std::fs::write(repo.join("one.txt"), lines_of_one_at(11, "beside")).expect("file");
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=beside work"],
    );
    git(fixture, repo.as_path(), &["switch", "--quiet", "main"]);
    std::fs::write(repo.join("one.txt"), lines_of_one_at(2, "main")).expect("file");
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=main work"],
    );
    return repo;
}

/// The twelve lines of `one.txt` as the base commit holds them.
fn lines_of_one() -> String {
    let mut text: String = String::new();
    for number in 1..=12 {
        text.push_str(format!("one.txt line {number}\n").as_str());
    }
    return text;
}

/// The same twelve lines,
/// with line `number` naming `side`.
fn lines_of_one_at(
    number: usize,
    side: &str,
) -> String {
    let mut text: String = String::new();
    for line in 1..=12 {
        if line == number {
            text.push_str(format!("one.txt line {line} {side}\n").as_str());
        } else {
            text.push_str(format!("one.txt line {line}\n").as_str());
        }
    }
    return text;
}

/// What:
///  The merge of `other` stopped on its conflict and left open,
///  as the session that owns it leaves it.
/// Why:
///  This is the state the whole control is about,
///  and native Git makes it without the wrapper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runDirect(fixture, repo, ['merge','--no-edit','other']).code).toBe(1);
/// ```
fn leave_the_merge_of_other_open(
    fixture: &Fixture,
    repo: &Path,
) {
    let merged: Observed = run_direct(fixture, repo, &["merge", "--no-edit", "other"]);
    assert_eq!(
        merged.code,
        Some(1),
        "the merge of other stops on its conflict: {}",
        String::from_utf8_lossy(merged.stderr.as_slice())
    );
    assert!(
        repo.join(".git/MERGE_HEAD").exists(),
        "the stopped merge writes MERGE_HEAD"
    );
}

/// What:
///  Every byte the open merge holds:
///  its `MERGE_HEAD`,
///  the index with its conflict stages,
///  the two conflicted files,
///  and the status the checkout reports.
/// Why:
///  A control that says the open merge was left exactly as it was compares this reading before and after,
///  and the index is read as bytes because that is where the unmerged entries are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theOpenMergesState(fixture, repo): string[]; // [MERGE_HEAD, index, one.txt, two.txt, status]
/// ```
fn the_open_merges_state(
    fixture: &Fixture,
    repo: &Path,
) -> Vec<String> {
    let git_dir: PathBuf = repo.join(".git");
    let mut kept: Vec<String> = Vec::new();
    for path in ["MERGE_HEAD", "index"] {
        let bytes: Vec<u8> = std::fs::read(git_dir.join(path)).expect("a file of the open merge");
        kept.push(format!("{path}: {}", hex_of(bytes.as_slice())));
    }
    for path in ["one.txt", "two.txt"] {
        let bytes: Vec<u8> = std::fs::read(repo.join(path)).expect("a conflicted file");
        kept.push(format!("{path}: {}", hex_of(bytes.as_slice())));
    }
    kept.push(format!(
        "status: {}",
        git_text(
            fixture,
            repo,
            &["--no-optional-locks", "status", "--porcelain=v1"],
        )
    ));
    return kept;
}

/// The bytes of `bytes` as hexadecimal,
/// so a comparison prints both readings.
fn hex_of(bytes: &[u8]) -> String {
    let mut text: String = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        text.push_str(format!("{byte:02x}").as_str());
    }
    return text;
}

/// What:
///  The person concludes the open merge with real Git,
///  which is what the owner of that merge does.
/// Why:
///  A control of a second merge that waited for the first one needs the first one to conclude the way its owner does;
///  the conflict stages go with `git add` and the merge commit with `git commit`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function concludeTheOpenMerge(fixture, repo) { git(['add','--','one.txt','two.txt']); git(['commit','--quiet','--no-edit']); }
/// ```
fn conclude_the_open_merge(
    fixture: &Fixture,
    repo: &Path,
) {
    for file in ["one.txt", "two.txt"] {
        std::fs::write(repo.join(file), format!("{file} resolved\n")).expect("file");
    }
    git(fixture, repo, &["add", "--", "one.txt", "two.txt"]);
    git(fixture, repo, &["commit", "--quiet", "--no-edit"]);
}

/// What:
///  A merge asked for while another merge is open in the same checkout waits for that merge,
///  and lands on the head that merge made.
/// Why:
///  Native Git refuses such a merge at once with `error: Merging is not possible because you have unmerged files.`,
///  `fatal: Exiting because of an unresolved conflict.` and status 128,
///  and the owner's bar is that nothing other processes do ends a merge the person typed with a nonzero status
///  (`SPEC.md`,
///  "Merges and commits never fail").
///  The merge that concludes inside the wait is the case where the second merge runs on the new head,
///  so its first parent is the merge commit the first one became.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ended = await runActingOnLine(command, 'waits for the merge that is already open', () => concludeTheOpenMerge());
/// expect(ended.code).toBe(0); expect(parents(HEAD)[0]).toBe(parents(await revParse('HEAD^'))[0]);
/// ```
#[test]
fn a_merge_asked_while_another_merge_is_open_waits_and_lands_on_the_head_it_made() {
    let fixture: Fixture = fixture("merge-open-waits-and-lands");
    let repo: PathBuf = a_checkout_where_other_conflicts(&fixture);
    leave_the_merge_of_other_open(&fixture, repo.as_path());
    let feature: String = git_text(&fixture, repo.as_path(), &["rev-parse", "feature"])
        .trim()
        .to_owned();
    let mut command: Command = wrapped_commit(
        &fixture,
        repo.as_path(),
        &["merge", "--no-ff", "--no-edit", "feature"],
    );
    let ended: Ended = run_acting_on_line(
        &mut command,
        "waits for the merge that is already open in this checkout",
        &mut || {
            conclude_the_open_merge(&fixture, repo.as_path());
        },
    );
    assert_eq!(
        ended.code,
        Some(0),
        "the merge of feature lands: {}",
        ended.stderr
    );
    assert!(
        ended
            .stderr
            .contains("waits for the merge that is already open in this checkout (MERGE_HEAD "),
        "the wait line names the merge it waits for as a thing, with its heads and its paths: {}",
        ended.stderr
    );
    assert!(
        !ended.stderr.contains(
            "waits for the merge that is already open in this checkout has not concluded"
        ),
        "the wait line holds no clause where the thing it waits for belongs: {}",
        ended.stderr
    );
    assert!(
        ended.stderr.contains(
            "If that merge is aborted, the next git command here lands the saved merge and the side reference goes."
        ),
        "the wait line says what the next git command does after that merge is aborted: {}",
        ended.stderr
    );
    assert!(
        ended.stderr.contains(
            "If that merge is concluded, the next git command here merges the branch you typed again on the head it made, \
             and the side reference goes where that merge can be made again; where it cannot (what you typed would \
             conflict there, names nothing any more, or is already in the head it made, would only fast-forward, your own \
             bytes stand at a path it writes, the saved commit is signed or cannot be read, or another program holds the \
             index; or another reason the command finds), it keeps the saved merge on its side reference and names it."
        ),
        "the wait line says what the next git command does after that merge is concluded, in every state where the saved \
         merge cannot be made again: {}",
        ended.stderr
    );
    let landed: Vec<String> = parents(&fixture, repo.as_path());
    assert_eq!(landed.len(), 2, "the merge of feature is a merge commit");
    assert_eq!(
        landed[1], feature,
        "its second parent is the branch it names"
    );
    let below: Vec<String> = parents_of(&fixture, repo.as_path(), landed[0].as_str());
    assert_eq!(
        below.len(),
        2,
        "the merge it landed on is the merge of other"
    );
    assert!(!repo.join(".git/MERGE_HEAD").exists());
    assert_eq!(
        records_in(
            repo.join(".git/monochromatic-git-policy-cli-merges")
                .as_path()
        ),
        Vec::<PathBuf>::new()
    );
    assert_eq!(
        kept_refs(&fixture, repo.as_path()),
        Vec::<String>::new(),
        "a merge that landed needs no side ref"
    );
    git(
        &fixture,
        repo.as_path(),
        &["fsck", "--strict", "--no-dangling"],
    );
    remove_settled(&fixture);
}

/// What:
///  A merge whose wait for the open one ends first saves its result on a side ref,
///  exits 0,
///  says in one sentence that it is held and behind what,
///  leaves the open merge byte for byte,
///  and says in that sentence what the next git command does in each ending:
///  it lands this merge once that one is aborted,
///  and it keeps this merge on its side reference and names that reference once that one is concluded instead.
/// Why:
///  This is the behaviour the owner's answer gives a merge that meets a lock another program holds,
///  applied to the other thing another process does to the checkout
///  (`SPEC.md`,
///  "Merges and commits never fail"):
///  the branch has not moved,
///  nothing of the held merge is in the checkout,
///  and the next git command finishes it once that merge is concluded.
///  The open merge is a person's resolution in progress:
///  its `MERGE_HEAD`,
///  its unmerged index entries and the files it left conflicted are compared before and after the held merge's whole
///  command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const saved = await wrapped(['merge','--no-ff','--no-edit','feature']); expect(saved.code).toBe(0); expect(theState()).toEqual(before);
/// expect(await revParse('HEAD')).toEqual(main); expect(await keptRefs()).toEqual([side]);
/// ```
#[test]
fn a_merge_that_outlasts_the_wait_is_held_and_the_open_merge_stands_byte_for_byte() {
    let fixture: Fixture = fixture("merge-open-saved");
    let repo: PathBuf = a_checkout_where_other_conflicts(&fixture);
    leave_the_merge_of_other_open(&fixture, repo.as_path());
    let before: Vec<String> = the_open_merges_state(&fixture, repo.as_path());
    let feature: String = git_text(&fixture, repo.as_path(), &["rev-parse", "feature"])
        .trim()
        .to_owned();
    let mut command: Command = wrapped_commit(
        &fixture,
        repo.as_path(),
        &["merge", "--no-ff", "--no-edit", "feature"],
    );
    command.env(OPEN_MERGE_CEILING_VARIABLE, OPEN_MERGE_CEILING_MILLIS);
    let saved: Observed = observe(&mut command, b"");
    let said: String = String::from_utf8_lossy(saved.stderr.as_slice()).into_owned();
    assert_eq!(saved.code, Some(0), "the held merge exits 0: {said}");
    assert!(
        said.contains("the merge that is already open in this checkout (MERGE_HEAD ")
            && said.contains(") has not concluded, so this merge is saved on refs/cli-git/kept/"),
        "the line names the merge that holds it, says it has not concluded, and names where the merge is: {said}"
    );
    assert!(
        said.contains("is still open after") && said.contains("seconds"),
        "the wait's bound says what it found: {said}"
    );
    let side: String = side_ref_of(&said);
    assert!(
        !said.contains("finishes this merge once that one is concluded or aborted"),
        "the save line promises nothing that a conclusion of the open merge does not do: {said}"
    );
    assert!(
        said.contains(
            "The next git command in this worktree lands this merge and the side reference goes if that merge is aborted."
        ),
        "the save line says what the next git command does after that merge is aborted: {said}"
    );
    assert!(
        said.contains(&format!(
            "If that merge is concluded, the next git command here merges the branch you typed again on the head it made, \
             and the side reference goes where that merge can be made again; where it cannot (what you typed would \
             conflict there, names nothing any more, or is already in the head it made, would only fast-forward, your own \
             bytes stand at a path it writes, the saved commit is signed or cannot be read, or another program holds the \
             index; or another reason the command finds), it keeps this merge on {side} and names that reference."
        )),
        "the save line says what the next git command does after that merge is concluded, in every state where the saved \
         merge cannot be made again, naming the side reference: {said}"
    );
    let held_parents: Vec<String> = parents_of(&fixture, repo.as_path(), side.as_str());
    assert_eq!(
        held_parents.len(),
        2,
        "the saved commit is the merge it was asked for"
    );
    assert_eq!(held_parents[1], feature);
    assert_eq!(
        the_open_merges_state(&fixture, repo.as_path()),
        before,
        "the merge that is open stands byte for byte"
    );
    assert_eq!(
        kept_refs(&fixture, repo.as_path()),
        vec![side.clone()],
        "the merge commit is kept on its side ref until the checkout frees"
    );
    git(
        &fixture,
        repo.as_path(),
        &["fsck", "--strict", "--no-dangling"],
    );
    remove_settled(&fixture);
}

/// What:
///  A merge that cannot be kept on a side reference beside an open merge says which merge stood in the way,
///  and never that another program holds the index.
/// Why:
///  The line a merge that is not saved prints named the index lock whatever held the checkout,
///  so beside an open merge it sent a person to remove a lock that is not there
///  (the second-pass read of 0.6.1-alpha.63,
///  finding K4).
///  The side ref is made to fail the way `binary_merge_lock_after_the_clear_tests.rs` makes it fail:
///  `refs/cli-git/kept` is a regular file,
///  so no `refs/cli-git/kept/<n>` can be created under it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// write('.git/refs/cli-git/kept', 'not a directory'); const ended = await wrapped(['merge','--no-ff','--no-edit','feature']);
/// expect(ended.code).toBe(0); expect(ended.stderr).toContain(') has not concluded, and this merge is not saved for a later command');
/// expect(ended.stderr).not.toContain("another program holds this repository's index");
/// ```
#[test]
fn a_merge_beside_an_open_merge_that_cannot_be_saved_names_the_open_merge_and_no_lock() {
    let fixture: Fixture = fixture("merge-open-save-refused");
    let repo: PathBuf = a_checkout_where_other_conflicts(&fixture);
    leave_the_merge_of_other_open(&fixture, repo.as_path());
    let before: Vec<String> = the_open_merges_state(&fixture, repo.as_path());
    let main: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"])
        .trim()
        .to_owned();
    std::fs::create_dir_all(repo.join(".git/refs/cli-git"))
        .expect("the folder the side refs are made in");
    // Everything the merge could be kept on is a path that cannot hold a ref, which is the review's own fault.
    std::fs::write(repo.join(".git/refs/cli-git/kept"), b"not a directory\n")
        .expect("the side ref cannot be made");
    let mut command: Command = wrapped_commit(
        &fixture,
        repo.as_path(),
        &["merge", "--no-ff", "--no-edit", "feature"],
    );
    command.env(OPEN_MERGE_CEILING_VARIABLE, OPEN_MERGE_CEILING_MILLIS);
    let ended: Observed = observe(&mut command, b"");
    let said: String = String::from_utf8_lossy(ended.stderr.as_slice()).into_owned();
    assert_eq!(
        ended.code,
        Some(0),
        "a save that cannot be made does not fail the merge: {said}"
    );
    // What: the line says what stood in the way and that the save is what failed.
    // Why:  an open merge and a foreign lock are two different states, and only one of them has a lock to remove.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(said).toContain(') has not concluded, and this merge is not saved for a later command');
    // ```
    assert!(
        said.contains("the merge that is already open in this checkout (MERGE_HEAD ")
            && said
                .contains(") has not concluded, and this merge is not saved for a later command"),
        "the line names the open merge as what stood in the way: {said}"
    );
    assert!(
        !said.contains("another program holds this repository's index"),
        "no line sends the person to a lock the open merge is not: {said}"
    );
    assert!(
        !said.contains("removing that lock lets a command run"),
        "no line offers the removal of a lock that is not there: {said}"
    );
    assert_eq!(
        the_open_merges_state(&fixture, repo.as_path()),
        before,
        "the merge that is open stands byte for byte"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]).trim(),
        main,
        "the branch did not move"
    );
    assert_eq!(
        kept_refs(&fixture, repo.as_path()),
        Vec::<String>::new(),
        "no side ref keeps a merge that could not be saved"
    );
    // The fault this control planted is a file where the side refs are made, so it goes before the
    // check that reads the whole object database.
    std::fs::remove_file(repo.join(".git/refs/cli-git/kept")).expect("the fault goes");
    git(
        &fixture,
        repo.as_path(),
        &["fsck", "--strict", "--no-dangling"],
    );
    remove_settled(&fixture);
}
/// Why:
///  `git merge --abort` is the other way the owner of an open merge ends it,
///  and the held merge's record must survive it and land on the branch the abort left.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const saved = await wrapped(['merge','--no-ff','--no-edit','feature']); const side = sideRefOf(saved);
/// runDirect(['merge','--abort']); await wrapped(['status']); expect(await revParse('HEAD')).toEqual(side);
/// ```
#[test]
fn an_aborted_open_merge_lets_the_held_merge_land() {
    let fixture: Fixture = fixture("merge-open-aborted");
    let repo: PathBuf = a_checkout_where_other_conflicts(&fixture);
    leave_the_merge_of_other_open(&fixture, repo.as_path());
    let main: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"])
        .trim()
        .to_owned();
    let mut command: Command = wrapped_commit(
        &fixture,
        repo.as_path(),
        &["merge", "--no-ff", "--no-edit", "feature"],
    );
    command.env(OPEN_MERGE_CEILING_VARIABLE, OPEN_MERGE_CEILING_MILLIS);
    let saved: Observed = observe(&mut command, b"");
    let said: String = String::from_utf8_lossy(saved.stderr.as_slice()).into_owned();
    assert_eq!(saved.code, Some(0), "the held merge exits 0: {said}");
    let side: String = side_ref_of(&said);
    let aborted: Observed = run_direct(&fixture, repo.as_path(), &["merge", "--abort"]);
    assert_eq!(
        aborted.code,
        Some(0),
        "the open merge is aborted: {}",
        String::from_utf8_lossy(aborted.stderr.as_slice())
    );
    assert!(!repo.join(".git/MERGE_HEAD").exists());
    let landed: String = git_text(&fixture, repo.as_path(), &["rev-parse", side.as_str()])
        .trim()
        .to_owned();
    let looked: Observed = run_wrapped(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    assert_eq!(looked.code, Some(0));
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]).trim(),
        landed,
        "the held merge is the branch"
    );
    assert_eq!(
        parents_of(&fixture, repo.as_path(), landed.as_str())[0],
        main,
        "it landed on the branch the abort left"
    );
    assert_eq!(
        kept_refs(&fixture, repo.as_path()),
        Vec::<String>::new(),
        "the side ref goes when the merge lands"
    );
    assert_eq!(
        std::fs::read_to_string(repo.join("free.txt")).expect("the feature's file"),
        "free.txt feature\n"
    );
    git(
        &fixture,
        repo.as_path(),
        &["fsck", "--strict", "--no-dangling"],
    );
    remove_settled(&fixture);
}

/// What:
///  The merge of `branch` that a command asked for while the merge of `other` is open,
///  as the side ref it was saved on and the line the command printed.
/// Why:
///  Every control of this ending starts from the same save,
///  and one helper keeps the shape of that state in one place:
///  the command exits 0 and names the ref the commit is kept on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [side, said] = aMergeSavedBesideTheOpenMerge(fixture, repo, 'feature');
/// ```
fn a_merge_saved_beside_the_open_merge(
    fixture: &Fixture,
    repo: &Path,
    branch: &str,
) -> (String, String) {
    let mut command: Command =
        wrapped_commit(fixture, repo, &["merge", "--no-ff", "--no-edit", branch]);
    command.env(OPEN_MERGE_CEILING_VARIABLE, OPEN_MERGE_CEILING_MILLIS);
    let saved: Observed = observe(&mut command, b"");
    let said: String = String::from_utf8_lossy(saved.stderr.as_slice()).into_owned();
    assert_eq!(saved.code, Some(0), "the held merge exits 0: {said}");
    let side: String = side_ref_of(&said);
    return (side, said);
}

/// What:
///  The next command in `repo` after the open merge was concluded,
///  as what it printed and what it exited with.
/// Why:
///  The ending this round builds is reached by a command a person runs for another reason,
///  so a control reads it from a `git status` and nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [looked, told] = theNextCommandIn(fixture, repo);
/// ```
fn the_next_command_in(
    fixture: &Fixture,
    repo: &Path,
) -> (Observed, String) {
    let looked: Observed = run_wrapped(fixture, repo, &["status", "--porcelain=v1"]);
    let told: String = String::from_utf8_lossy(looked.stderr.as_slice()).into_owned();
    return (looked, told);
}

/// What:
///  A `git commit` that concludes the open merge still concludes it,
///  and the held merge is then made again on the head that commit made:
///  the branch names a merge of the branch that was typed,
///  the side ref is gone,
///  and the line says what was done.
/// Why:
///  The commit is the third way the owner of an open merge ends it,
///  and the owner answered on 2026-12-04 what becomes of a merge saved beside it
///  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
///  "After the open merge is concluded,
///  the next git command merges the typed branch again"):
///  the next git command works out,
///  apart from the checkout,
///  whether the branch that was typed merges cleanly into the branch as it now stands,
///  and lands that merge when it does,
///  leaving the first saved commit unreferenced.
///  Before this round the merge stayed on its side ref and the line said it could not land as it was saved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [side] = aMergeSavedBesideTheOpenMerge(fixture, repo, 'feature'); concludeTheOpenMerge();
/// const concluded = await revParse('HEAD'); const [looked, told] = theNextCommandIn(fixture, repo);
/// expect(looked.code).toBe(0); expect(told).toContain(`the merge saved on ${side} was made again`);
/// expect(parents(HEAD)).toEqual([concluded, await revParse('feature')]); expect(await keptRefs()).toEqual([]);
/// ```
#[test]
fn a_commit_that_concludes_the_open_merge_lets_the_held_merge_be_made_again_on_it() {
    let fixture: Fixture = fixture("merge-open-committed");
    let repo: PathBuf = a_checkout_where_other_conflicts(&fixture);
    leave_the_merge_of_other_open(&fixture, repo.as_path());
    let main: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"])
        .trim()
        .to_owned();
    let (side, said): (String, String) =
        a_merge_saved_beside_the_open_merge(&fixture, repo.as_path(), "feature");
    let held: String = git_text(&fixture, repo.as_path(), &["rev-parse", side.as_str()])
        .trim()
        .to_owned();
    assert_eq!(
        parents_of(&fixture, repo.as_path(), held.as_str()),
        vec![
            main,
            git_text(&fixture, repo.as_path(), &["rev-parse", "feature"])
                .trim()
                .to_owned()
        ],
        "the saved merge is the merge it was asked for: {said}"
    );
    conclude_the_open_merge(&fixture, repo.as_path());
    assert!(
        !repo.join(".git/MERGE_HEAD").exists(),
        "the merge concluded"
    );
    let concluded: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"])
        .trim()
        .to_owned();
    let feature: String = git_text(&fixture, repo.as_path(), &["rev-parse", "feature"])
        .trim()
        .to_owned();
    let (looked, told): (Observed, String) = the_next_command_in(&fixture, repo.as_path());
    assert_eq!(looked.code, Some(0), "the command exits 0: {told}");
    assert!(
        told.contains(&format!("the merge saved on {side} was made again"))
            && told.contains("feature merges cleanly into what main now holds")
            && told.contains("main now names")
            && told.contains("the merge commit saved earlier")
            && told.contains(held.as_str()),
        "the line says the merge was made again, names what it merged, and names the commit saved first: {told}"
    );
    assert_eq!(
        parents_of(&fixture, repo.as_path(), "HEAD"),
        vec![concluded.clone(), feature.clone()],
        "the branch names a merge of the branch that was typed on the head the conclusion made: {told}"
    );
    assert_eq!(
        kept_refs(&fixture, repo.as_path()),
        Vec::<String>::new(),
        "the side ref went with the merge that landed"
    );
    assert!(
        !told.contains("cannot land as it was saved"),
        "the line no longer says the saved merge cannot land: {told}"
    );
    git(
        &fixture,
        repo.as_path(),
        &["fsck", "--strict", "--no-dangling"],
    );
    remove_settled(&fixture);
}

/// What:
///  The branch that was typed gained a commit between the save and the conclusion,
///  and the merge that lands holds it:
///  its second parent is what the name points at now,
///  not the commit the merge was computed on.
/// Why:
///  The owner's answer merges "whatever that name points at by then",
///  and says what that gives up:
///  it can be newer than what the person asked for.
///  The second worktree is how a commit reaches the typed branch while the checkout holds another merge:
///  a commit in this worktree would have to conclude or abort that merge first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// git(['worktree','add','--quiet','../typed','feature']); const [side] = aMergeSavedBesideTheOpenMerge(...);
/// write('typed/later.txt'); commit in the second worktree; const later = await revParse('feature');
/// concludeTheOpenMerge(); const [looked, told] = theNextCommandIn(fixture, repo);
/// expect(parents(HEAD)).toEqual([concluded, later]); expect(await fileAt('HEAD', 'later.txt')).toEqual('later\n'); expect(await keptRefs()).toEqual([]);
/// ```
#[test]
fn a_held_merge_lands_with_the_commit_the_typed_branch_gained_meanwhile() {
    let fixture: Fixture = fixture("merge-open-branch-gained");
    let repo: PathBuf = a_checkout_where_other_conflicts(&fixture);
    let typed: PathBuf = fixture.root.join("typed");
    leave_the_merge_of_other_open(&fixture, repo.as_path());
    git(
        &fixture,
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            typed.to_str().expect("a fixture path is text"),
            "feature",
        ],
    );
    let (_side, said): (String, String) =
        a_merge_saved_beside_the_open_merge(&fixture, repo.as_path(), "feature");
    assert!(
        said.contains("has not concluded, so this merge is saved on"),
        "the merge was saved beside the open one: {said}"
    );
    std::fs::write(typed.join("later.txt"), b"later\n").expect("the branch's newer file");
    git(&fixture, typed.as_path(), &["add", "--", "later.txt"]);
    let committed: Observed = run_direct(
        &fixture,
        typed.as_path(),
        &["commit", "--quiet", "--message=later work"],
    );
    assert_eq!(
        committed.code,
        Some(0),
        "the typed branch gains a commit: {}",
        String::from_utf8_lossy(committed.stderr.as_slice())
    );
    let later: String = git_text(&fixture, typed.as_path(), &["rev-parse", "HEAD"])
        .trim()
        .to_owned();
    conclude_the_open_merge(&fixture, repo.as_path());
    let concluded: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"])
        .trim()
        .to_owned();
    let (looked, told): (Observed, String) = the_next_command_in(&fixture, repo.as_path());
    assert_eq!(looked.code, Some(0), "the command exits 0: {told}");
    assert_eq!(
        parents_of(&fixture, repo.as_path(), "HEAD"),
        vec![concluded, later.clone()],
        "the merge that lands holds the commit the name points at by then: {told}"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD:later.txt"],).trim(),
        git_text(&fixture, typed.as_path(), &["rev-parse", "HEAD:later.txt"]).trim(),
        "the newer commit's file is in the branch"
    );
    assert_eq!(
        kept_refs(&fixture, repo.as_path()),
        Vec::<String>::new(),
        "the side ref went with the merge that landed"
    );
    git(
        &fixture,
        repo.as_path(),
        &["fsck", "--strict", "--no-dangling"],
    );
    remove_settled(&fixture);
}

/// What:
///  The branch that was typed would conflict with what the conclusion committed:
///  nothing is started,
///  no `MERGE_HEAD` appears,
///  the saved commit stays on its side ref,
///  and the line is the one the tool prints today.
/// Why:
///  The owner's answer starts nothing when the branch that was typed would conflict there,
///  and keeps the saved commit on its side ref with the line it prints today
///  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
///  "After the open merge is concluded,
///  the next git command merges the typed branch again").
///  The open merge changes `held.txt`,
///  which is the only path it touches,
///  so it leaves nothing of its own staged;
///  the conclusion resolves that path and writes `typed.txt` too,
///  which is the path the branch that was typed changes.
///  A file the open merge leaves unmerged cannot be the typed branch's,
///  because a second merge whose own paths those are is refused before it is saved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [side, said] = aMergeSavedBesideTheOpenMerge(fixture, repo, 'typed'); concludeTheOpenMerge();
/// const concluded = await revParse('HEAD'); const [looked, told] = theNextCommandIn(fixture, repo);
/// expect(looked.code).toBe(0); expect(exists('.git/MERGE_HEAD')).toBe(false);
/// expect(await revParse('HEAD')).toEqual(concluded); expect(await keptRefs()).toEqual([side]);
/// expect(told).toContain(`the merge saved on ${side} does not apply`); expect(told).toContain('cannot land as it was saved');
/// ```
#[test]
fn a_held_merge_whose_branch_would_conflict_stays_on_its_ref() {
    let fixture: Fixture = fixture("merge-open-remerge-conflicts");
    let repo: PathBuf = a_checkout_where_the_conclusion_will_touch_the_typed_branchs_file(&fixture);
    leave_the_merge_of_held_open(&fixture, repo.as_path());
    let main: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"])
        .trim()
        .to_owned();
    let (side, said): (String, String) =
        a_merge_saved_beside_the_open_merge(&fixture, repo.as_path(), "typed");
    assert!(
        said.contains("has not concluded, so this merge is saved on"),
        "the merge was saved beside the open one: {said}"
    );
    let held: String = git_text(&fixture, repo.as_path(), &["rev-parse", side.as_str()])
        .trim()
        .to_owned();
    assert_eq!(
        parents_of(&fixture, repo.as_path(), held.as_str()),
        vec![
            main,
            git_text(&fixture, repo.as_path(), &["rev-parse", "typed"])
                .trim()
                .to_owned()
        ],
        "the saved merge is a merge of the branch that was typed: {said}"
    );
    conclude_the_open_merge_of_held_and_typed(&fixture, repo.as_path());
    let concluded: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"])
        .trim()
        .to_owned();
    let (looked, told): (Observed, String) = the_next_command_in(&fixture, repo.as_path());
    assert_eq!(looked.code, Some(0), "the command exits 0: {told}");
    assert!(
        !repo.join(".git/MERGE_HEAD").exists(),
        "nothing was started in the checkout: {told}"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]).trim(),
        concluded,
        "the branch still names the merge the person concluded"
    );
    assert_eq!(
        kept_refs(&fixture, repo.as_path()),
        vec![side.clone()],
        "the saved commit stays on its side ref"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", side.as_str()]).trim(),
        held,
        "the side ref still names the commit that was saved"
    );
    assert!(
        told.contains("still waits")
            && told.contains(side.as_str())
            && told.contains(held.as_str())
            && told.contains("git merge -- "),
        "the line says the saved merge still waits, names it and says how to finish it: {told}"
    );
    let records: Vec<PathBuf> = records_in(
        repo.join(".git/monochromatic-git-policy-cli-merges")
            .as_path(),
    );
    assert_eq!(records.len(), 1, "the record stays while it waits: {told}");
    assert!(
        records[0].with_extension("waiting").exists(),
        "the wait marker stays while it waits"
    );
    git(
        &fixture,
        repo.as_path(),
        &["fsck", "--strict", "--no-dangling"],
    );
    remove_settled(&fixture);
}

/// What:
///  The branch that was typed no longer exists,
///  so nothing can be merged again:
///  the saved commit stays on its side ref and the line is today's.
/// Why:
///  The owner's answer merges the branch that was typed again,
///  which no command can do for a name that resolves to nothing,
///  and `SZ` of this repository's own rules says the cheapest safe ending is the one the tool has.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [side] = aMergeSavedBesideTheOpenMerge(fixture, repo, 'feature'); git(['branch','--delete','--force','feature']);
/// concludeTheOpenMerge(); const concluded = await revParse('HEAD'); const [looked, told] = theNextCommandIn(fixture, repo);
/// expect(looked.code).toBe(0); expect(await revParse('HEAD')).toEqual(concluded); expect(await keptRefs()).toEqual([side]);
/// expect(told).toContain('cannot land as it was saved');
/// ```
#[test]
fn a_held_merge_whose_branch_is_gone_stays_on_its_ref() {
    let fixture: Fixture = fixture("merge-open-branch-gone");
    let repo: PathBuf = a_checkout_where_other_conflicts(&fixture);
    leave_the_merge_of_other_open(&fixture, repo.as_path());
    let (side, _said): (String, String) =
        a_merge_saved_beside_the_open_merge(&fixture, repo.as_path(), "feature");
    git(
        &fixture,
        repo.as_path(),
        &["branch", "--delete", "--force", "feature"],
    );
    conclude_the_open_merge(&fixture, repo.as_path());
    let concluded: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"])
        .trim()
        .to_owned();
    let (looked, told): (Observed, String) = the_next_command_in(&fixture, repo.as_path());
    assert_eq!(looked.code, Some(0), "the command exits 0: {told}");
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]).trim(),
        concluded,
        "the branch still names the merge the person concluded"
    );
    assert_eq!(
        kept_refs(&fixture, repo.as_path()),
        vec![side.clone()],
        "the saved commit stays on its side ref"
    );
    assert!(
        told.contains(&format!("the merge saved on {side} does not apply"))
            && told.contains("cannot land as it was saved"),
        "the line is the one the tool prints today: {told}"
    );
    git(
        &fixture,
        repo.as_path(),
        &["fsck", "--strict", "--no-dangling"],
    );
    remove_settled(&fixture);
}

/// What:
///  A record a release before this one wrote holds no ref that was typed,
///  so the saved merge stays on its side ref and the line is today's.
/// Why:
///  The owner's answer merges the branch that was typed again,
///  and a record that names no such branch leaves the ending the tool has.
///  The record written here is that earlier shape:
///  the same merge,
///  the same side ref,
///  and no `typedRef` member.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [side] = aMergeSavedBesideTheOpenMerge(fixture, repo, 'feature'); replaceTheRecordWithOneOfTheEarlierShape();
/// concludeTheOpenMerge(); const concluded = await revParse('HEAD'); const [looked, told] = theNextCommandIn(fixture, repo);
/// expect(looked.code).toBe(0); expect(await revParse('HEAD')).toEqual(concluded); expect(await keptRefs()).toEqual([side]);
/// expect(told).toContain('cannot land as it was saved');
/// ```
#[test]
fn a_record_that_names_no_typed_branch_stays_on_its_ref() {
    let fixture: Fixture = fixture("merge-open-record-without-ref");
    let repo: PathBuf = a_checkout_where_other_conflicts(&fixture);
    leave_the_merge_of_other_open(&fixture, repo.as_path());
    let main: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"])
        .trim()
        .to_owned();
    let (side, _said): (String, String) =
        a_merge_saved_beside_the_open_merge(&fixture, repo.as_path(), "feature");
    let saved: String = git_text(&fixture, repo.as_path(), &["rev-parse", side.as_str()])
        .trim()
        .to_owned();
    let records: PathBuf = repo.join(".git/monochromatic-git-policy-cli-merges");
    for record in records_in(records.as_path()) {
        std::fs::remove_file(record.as_path()).expect("the record the save wrote");
    }
    // What: the record's identifier, made up from its groups rather than written as one run,
    //       so the branch scan reads no provider's identifier shape in this file.
    // Why:  a record's file name is its transaction identifier, and this one names a process that is gone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const identifier = ['17171717', '0000', '4000', '8000', '000000000031'].join('-');
    // ```
    let identifier: String = format!(
        "{first}-0000-4000-8000-{last}",
        first = "17171717",
        last = "000000000031"
    );
    let owner = git_policy_cli::waits_logs_names_and_checksums_used_everywhere::who_owns_a_transaction_folder::owner_record_of_a_folder::TransactionOwner {
        transaction_id: identifier,
        owner_pid: i64::from(std::process::id()),
        owner_identity: String::from("linux:1"),
        created_at: String::from("2026-12-04T00:00:00.000Z"),
        owner_pid_namespace: None,
    };
    let intent = git_policy_cli::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::MergeIntent {
        owner,
        repository_root: repo.clone(),
        target_ref: Some(String::from("refs/heads/main")),
        old_oid: main,
        new_oid: saved,
        side_ref: Some(side.clone()),
        carried: None,
        typed_ref: None,
        saved_behind_index_lock: false,
        conflict_paths: None,
    };
    git_policy_cli::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::write_merge_intent(
        repo.join(".git").as_path(),
        &intent,
    )
    .expect("a record of the earlier shape");
    conclude_the_open_merge(&fixture, repo.as_path());
    let concluded: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"])
        .trim()
        .to_owned();
    let (looked, told): (Observed, String) = the_next_command_in(&fixture, repo.as_path());
    assert_eq!(looked.code, Some(0), "the command exits 0: {told}");
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]).trim(),
        concluded,
        "the branch still names the merge the person concluded"
    );
    assert_eq!(
        kept_refs(&fixture, repo.as_path()),
        vec![side.clone()],
        "the saved commit stays on its side ref"
    );
    assert!(
        told.contains(&format!("the merge saved on {side} does not apply"))
            && told.contains("cannot land as it was saved"),
        "the line is the one the tool prints today: {told}"
    );
    git(
        &fixture,
        repo.as_path(),
        &["fsck", "--strict", "--no-dangling"],
    );
    remove_settled(&fixture);
}

/// What:
///  A checkout whose open merge changes `held.txt` against the branch and `sided.txt` on its own,
///  with a branch `typed` that changes `sided.txt` from the shared base.
/// Why:
///  The second merge must be clean against the branch when it is saved and conflict with what the open merge
///  concludes,
///  and a path the open merge leaves unmerged cannot be its own:
///  a second merge whose own paths those are is refused before it is saved.
///  So the open merge needs a path it changes cleanly,
///  which is `sided.txt` here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aCheckoutWhereTheOpenMergeAlsoChangesAFileOfItsOwn(fixture) { base: held+sided; other: both; main: held; typed: sided; return repo; }
/// ```
fn a_checkout_where_the_conclusion_will_touch_the_typed_branchs_file(fixture: &Fixture) -> PathBuf {
    let repo: PathBuf = repository(fixture, OsStr::new("repo"));
    for file in ["held.txt", "typed.txt"] {
        std::fs::write(repo.join(file), format!("{file} base\n")).expect("file");
        git(fixture, repo.as_path(), &["add", "--", file]);
    }
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    git(
        fixture,
        repo.as_path(),
        &["switch", "--quiet", "--create", "other"],
    );
    std::fs::write(repo.join("held.txt"), b"held.txt other\n").expect("file");
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=other work"],
    );
    git(fixture, repo.as_path(), &["switch", "--quiet", "main"]);
    git(
        fixture,
        repo.as_path(),
        &["switch", "--quiet", "--create", "typed"],
    );
    std::fs::write(repo.join("typed.txt"), b"typed.txt typed\n").expect("file");
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=typed work"],
    );
    git(fixture, repo.as_path(), &["switch", "--quiet", "main"]);
    std::fs::write(repo.join("held.txt"), b"held.txt main\n").expect("file");
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=main work"],
    );
    return repo;
}

/// What:
///  Leave the merge of `other` open in `repo`,
///  which stops on `held.txt` and takes `sided.txt` cleanly.
/// Why:
///  The control needs the state a person's own merge leaves when it conflicts on one path and merges another.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const merged = runDirect(['merge', '--no-edit', 'other']); expect(merged.code).toBe(1); expect(exists('.git/MERGE_HEAD')).toBe(true);
/// ```
fn leave_the_merge_of_held_open(
    fixture: &Fixture,
    repo: &Path,
) {
    let merged: Observed = run_direct(fixture, repo, &["merge", "--no-edit", "other"]);
    assert_eq!(
        merged.code,
        Some(1),
        "the merge of other stops on its conflict: {}",
        String::from_utf8_lossy(merged.stderr.as_slice())
    );
    assert!(
        repo.join(".git/MERGE_HEAD").exists(),
        "the stopped merge writes MERGE_HEAD"
    );
}

/// What:
///  Conclude the open merge of `other` with real Git,
///  resolving `held.txt` and leaving the cleanly merged `sided.txt` as the merge wrote it.
/// Why:
///  This is what the owner of that merge does,
///  and it is the head the second merge is made again on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function concludeTheOpenMergeOfHeldAndSided(fixture, repo) { write('held.txt', 'held.txt resolved'); git(['add','--','held.txt']); git(['commit','--quiet','--no-edit']); }
/// ```
fn conclude_the_open_merge_of_held_and_typed(
    fixture: &Fixture,
    repo: &Path,
) {
    std::fs::write(repo.join("held.txt"), b"held.txt resolved\n").expect("file");
    std::fs::write(repo.join("typed.txt"), b"typed.txt resolved\n").expect("file");
    git(fixture, repo, &["add", "--", "held.txt", "typed.txt"]);
    git(fixture, repo, &["commit", "--quiet", "--no-edit"]);
}

/// What:
///  A second merge whose own conflict no resolver settles is parked,
///  exits 1,
///  and leaves no `MERGE_HEAD` and no markers in the checkout.
/// Why:
///  The owner chose on 2026-12-16 that a real conflict in the main checkout is parked and landed later
///  (`doc/decision/cli-git-a-merge-in-conflict-is-parked-and-built-files-are-built-again.md`,
///  "A real conflict in the main checkout").
///  The conflict here is the second merge's own,
///  against `main`,
///  and main is unchanged after the open merge the command waited for concluded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ended = await runActingOnLine(command, 'waits for the merge that is already open', () => concludeTheOpenMerge());
/// expect(ended.code).toBe(1); expect(exists('.git/MERGE_HEAD')).toBe(false); expect(read('one.txt')).not.toContain('<<<<<<<');
/// ```
#[test]
fn a_second_merge_with_a_conflict_of_its_own_is_parked() {
    let fixture: Fixture = fixture("merge-open-second-conflicts");
    let repo: PathBuf = a_checkout_where_other_conflicts(&fixture);
    leave_the_merge_of_other_open(&fixture, repo.as_path());
    let mut command: Command = wrapped_commit(
        &fixture,
        repo.as_path(),
        &["merge", "--no-ff", "--no-edit", "clash"],
    );
    let ended: Ended = run_acting_on_line(
        &mut command,
        "waits for the merge that is already open in this checkout",
        &mut || {
            conclude_the_open_merge(&fixture, repo.as_path());
        },
    );
    assert_eq!(
        ended.code,
        Some(1),
        "the second merge parks on its own conflict: {}",
        ended.stderr
    );
    assert!(
        !repo.join(".git/MERGE_HEAD").exists(),
        "the checkout is not left in a merge: {}",
        ended.stderr
    );
    assert!(
        !std::fs::read_to_string(repo.join("one.txt"))
            .expect("the conflicted file")
            .contains("<<<<<<<"),
        "no markers were written: {}",
        ended.stderr
    );
    assert!(
        ended.stderr.contains("conflicts in one.txt"),
        "the line names the conflict: {}",
        ended.stderr
    );
    remove_settled(&fixture);
}

/// What:
///  A second merge whose own paths the merge that is open holds unmerged is refused,
///  with the paths,
///  that merge and both ways to end it named,
///  and the open merge is left exactly as it was.
/// Why:
///  In this state the merge can be neither carried nor held:
///  the carry refuses a path whose index holds conflict stages,
///  because those bytes are a resolution in progress that no later command may write over,
///  so a command with no refusal here falls through to native Git,
///  which ends it with status 128 and its own conflict words.
///  The red arm is this control with that refusal taken out,
///  and it fails on the exit status for exactly that reason,
///  while the merge that is open stands as it did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ended = await wrapped(['merge','--no-ff','--no-edit','beside']);
/// expect(ended.code).toBe(2); expect(ended.stderr).toContain('one.txt'); expect(theState()).toEqual(before);
/// ```
#[test]
fn a_second_merge_whose_paths_the_open_merge_holds_is_refused_and_leaves_it_alone() {
    let fixture: Fixture = fixture("merge-open-overlap-refused");
    let repo: PathBuf = a_checkout_where_a_clean_branch_touches_the_conflicted_path(&fixture);
    leave_the_merge_of_other_open(&fixture, repo.as_path());
    let before: Vec<String> = the_open_merges_state(&fixture, repo.as_path());
    let head: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"])
        .trim()
        .to_owned();
    let mut command: Command = wrapped_commit(
        &fixture,
        repo.as_path(),
        &["merge", "--no-ff", "--no-edit", "beside"],
    );
    command.env(OPEN_MERGE_CEILING_VARIABLE, OPEN_MERGE_CEILING_MILLIS);
    let ended: Observed = observe(&mut command, b"");
    let said: String = String::from_utf8_lossy(ended.stderr.as_slice()).into_owned();
    // The work the refusal keeps, read before the refusal itself:
    //  a control whose red arm is the refusal taken out fails on the first of these,
    //  which names what a held merge would write over.
    let unmerged: String = git_text(&fixture, repo.as_path(), &["ls-files", "--unmerged", "-z"]);
    assert!(
        unmerged.contains("one.txt"),
        "the conflict stages the merge that is open keeps are still in the index: {unmerged:?}"
    );
    assert!(
        repo.join(".git/MERGE_HEAD").exists(),
        "the merge that is open is still open"
    );
    assert_eq!(
        the_open_merges_state(&fixture, repo.as_path()),
        before,
        "the merge that is open stands byte for byte"
    );
    let kept: Vec<String> = kept_refs(&fixture, repo.as_path());
    let records: Vec<PathBuf> = records_in(
        repo.join(".git/monochromatic-git-policy-cli-merges")
            .as_path(),
    );
    assert_eq!(
        ended.code,
        Some(2),
        "the second merge is refused, not held: {said}; kept {kept:?}; records {records:?}"
    );
    assert!(
        said.contains("git merge beside"),
        "the line names the merge that was asked for: {said}"
    );
    assert!(
        said.contains("the merge that is already open in this checkout holds these paths unmerged"),
        "the line names the merge that holds them: {said}"
    );
    assert!(
        said.contains("one.txt"),
        "the line names the path this merge changes: {said}"
    );
    assert!(
        said.contains("`git merge --continue` or `git commit`")
            && said.contains("`git merge --abort`"),
        "the line names both ways to end the open merge: {said}"
    );
    assert_eq!(
        the_open_merges_state(&fixture, repo.as_path()),
        before,
        "the merge that is open stands byte for byte"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]).trim(),
        head,
        "the branch did not move"
    );
    assert_eq!(
        kept,
        Vec::<String>::new(),
        "no side reference keeps a merge that was refused"
    );
    assert_eq!(
        records,
        Vec::<PathBuf>::new(),
        "no record was left for a merge that was refused"
    );
    git(
        &fixture,
        repo.as_path(),
        &["fsck", "--strict", "--no-dangling"],
    );
    remove_settled(&fixture);
}

/// The line every wait of this round prints,
/// and so the line a command that does not wait never writes.
const THE_WAIT_LINE: &str = "waits for the merge that is already open in this checkout";

/// What:
///  `git merge --abort` asked through the built wrapper while another merge is open
///  ends that merge as native Git ends it,
///  and the wrapper does not wait first.
/// Why:
///  The abort is the owner's own command on the merge that is open.
///  A wait in front of it would make a person wait for the minute
///  before they can drop a merge they have decided against,
///  and it would answer with a merge computed in a checkout they are trying to clear.
///  `merge_options.rs` forwards every option it does not read,
///  so the state is read as native Git's,
///  as on `main`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ended = await wrapped(['merge','--abort']); expect(ended.code).toBe(0); expect(ended.stderr).not.toContain(THE_WAIT_LINE);
/// expect(await exists('.git/MERGE_HEAD')).toBe(false); expect(await revParse('HEAD')).toEqual(head);
/// ```
#[test]
fn an_abort_through_the_wrapper_ends_the_open_merge_and_does_not_wait() {
    let fixture: Fixture = fixture("merge-open-abort-through-the-wrapper");
    let repo: PathBuf = a_checkout_where_other_conflicts(&fixture);
    leave_the_merge_of_other_open(&fixture, repo.as_path());
    let head: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"])
        .trim()
        .to_owned();
    let ended: Observed = run_commit(&fixture, repo.as_path(), &["merge", "--abort"]);
    let said: String = String::from_utf8_lossy(ended.stderr.as_slice()).into_owned();
    assert!(
        !said.contains(THE_WAIT_LINE),
        "the abort does not wait for the merge it is ending: {said}"
    );
    assert_eq!(ended.code, Some(0), "the abort ends the open merge: {said}");
    assert!(
        !repo.join(".git/MERGE_HEAD").exists(),
        "the merge that was open is gone"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]).trim(),
        head,
        "the branch did not move"
    );
    for file in ["one.txt", "two.txt"] {
        assert_eq!(
            std::fs::read_to_string(repo.join(file)).expect("a file the abort restored"),
            format!("{file} main\n"),
            "the checkout is back to the branch's own bytes"
        );
    }
    git(
        &fixture,
        repo.as_path(),
        &["fsck", "--strict", "--no-dangling"],
    );
    remove_settled(&fixture);
}

/// What:
///  `git merge --continue` asked through the built wrapper while another merge is open
///  goes on as native Git does in the same state,
///  and the wrapper does not wait first.
/// Why:
///  The continuation is the other command the owner of the open merge runs on it.
///  The comparison is a second checkout in the same state,
///  where real Git runs the same command,
///  so the control says what the wrapper adds to that answer,
///  which is nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const wrapped = await wrappedMergeContinue(); const plain = await directMergeContinue();
/// expect(wrapped.stderr).not.toContain(THE_WAIT_LINE); expect(wrapped.code).toBe(plain.code);
/// ```
#[test]
fn a_continuation_through_the_wrapper_concludes_the_open_merge_as_native_git_does() {
    let wrapped_fixture: Fixture = fixture("merge-open-continue-through-the-wrapper");
    let wrapped_repo: PathBuf = a_checkout_where_other_conflicts(&wrapped_fixture);
    leave_the_merge_of_other_open(&wrapped_fixture, wrapped_repo.as_path());
    let head_before: String = git_text(
        &wrapped_fixture,
        wrapped_repo.as_path(),
        &["rev-parse", "HEAD"],
    )
    .trim()
    .to_owned();
    stage_the_resolution(&wrapped_fixture, wrapped_repo.as_path());
    let plain_fixture: Fixture = fixture("merge-open-continue-direct");
    let plain_repo: PathBuf = a_checkout_where_other_conflicts(&plain_fixture);
    leave_the_merge_of_other_open(&plain_fixture, plain_repo.as_path());
    stage_the_resolution(&plain_fixture, plain_repo.as_path());
    let mut command: Command = wrapped_commit(
        &wrapped_fixture,
        wrapped_repo.as_path(),
        &["merge", "--continue"],
    );
    command.env("GIT_EDITOR", "true");
    let wrapped: Observed = observe(&mut command, b"");
    let said: String = String::from_utf8_lossy(wrapped.stderr.as_slice()).into_owned();
    let plain: Observed = observe(
        direct(&plain_fixture)
            .current_dir(plain_repo.as_path())
            .args(["merge", "--continue"])
            .env("GIT_EDITOR", "true"),
        b"",
    );
    let plain_said: String = String::from_utf8_lossy(plain.stderr.as_slice()).into_owned();
    assert!(
        !said.contains(THE_WAIT_LINE),
        "the continuation does not wait for the merge it is ending: {said}"
    );
    assert_eq!(
        wrapped.code, plain.code,
        "the wrapper ends as native Git does: wrapped {said}, direct {plain_said}"
    );
    assert_eq!(
        wrapped.code,
        Some(0),
        "the continuation concludes it: {said}"
    );
    assert!(
        !wrapped_repo.join(".git/MERGE_HEAD").exists(),
        "the merge that was open is concluded"
    );
    assert_eq!(
        git_text(
            &wrapped_fixture,
            wrapped_repo.as_path(),
            &["log", "--format=%s", "-1"]
        ),
        git_text(
            &plain_fixture,
            plain_repo.as_path(),
            &["log", "--format=%s", "-1"]
        ),
        "both commits carry the message the merge wrote"
    );
    let other: String = git_text(
        &wrapped_fixture,
        wrapped_repo.as_path(),
        &["rev-parse", "other"],
    )
    .trim()
    .to_owned();
    assert_eq!(
        parents_of(&wrapped_fixture, wrapped_repo.as_path(), "HEAD"),
        vec![head_before, other],
        "the concluded merge is the merge it was, on the branch it was asked for"
    );
    git(
        &wrapped_fixture,
        wrapped_repo.as_path(),
        &["fsck", "--strict", "--no-dangling"],
    );
    remove_settled(&wrapped_fixture);
    remove_settled(&plain_fixture);
}

/// The person stages a resolution of both conflicted paths,
/// and says nothing else,
/// so the next command concludes the merge.
fn stage_the_resolution(
    fixture: &Fixture,
    repo: &Path,
) {
    for file in ["one.txt", "two.txt"] {
        std::fs::write(repo.join(file), format!("{file} resolved\n")).expect("file");
    }
    git(fixture, repo, &["add", "--", "one.txt", "two.txt"]);
}
//region A merge typed with an option the wrapper passes to Git waits for the merge that is open

/// What:
///  A branch named `name` that stands one commit above `main`,
///  changing a path no other branch of the fixture touches,
///  so a `--ff-only` merge of it fast-forwards.
/// Why:
///  The controls of this region are about a `git merge` the wrapper passes to Git beside a merge another command left
///  open,
///  and the ending the owner's decision promises is a merge that lands,
///  which a fast-forward is the plainest form of.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aBranchAheadOfTheBranch(fixture, repo, name) { git(['switch', '--quiet', '--create', name]); write(`${name}.txt`); git(['commit', '--quiet', '--all']); git(['switch', '--quiet', 'main']); }
/// ```
fn a_branch_ahead_of_the_branch(
    fixture: &Fixture,
    repo: &Path,
    name: &str,
) {
    git(fixture, repo, &["switch", "--quiet", "--create", name]);
    // The one file only this branch writes, so the fast-forward adds nothing another branch changed.
    let file: String = format!("{name}.txt");
    std::fs::write(repo.join(file.as_str()), format!("{file} {name}\n")).expect("file");
    // `git add` stages the new file here, because `git commit --all` stages the changes of tracked files alone.
    git(fixture, repo, &["add", "--", file.as_str()]);
    // The message as one argument, because Git takes it as the value of `--message`.
    let message: String = format!("--message={name} work");
    git(fixture, repo, &["commit", "--quiet", message.as_str()]);
    git(fixture, repo, &["switch", "--quiet", "main"]);
}

/// What:
///  The person drops the merge that is open with real Git,
///  which puts the branch's own bytes back and deletes `MERGE_HEAD`.
/// Why:
///  A control of a merge that waits for the open one needs that merge to end while the wait runs,
///  and an abort is the way its owner ends it without moving the branch,
///  so the merge that waited still fast-forwards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function abortTheOpenMerge(fixture, repo) { expect(runDirect(fixture, repo, ['merge', '--abort']).code).toBe(0); }
/// ```
fn abort_the_open_merge(
    fixture: &Fixture,
    repo: &Path,
) {
    let aborted: Observed = run_direct(fixture, repo, &["merge", "--abort"]);
    assert_eq!(
        aborted.code,
        Some(0),
        "the merge that is open is aborted: {}",
        String::from_utf8_lossy(aborted.stderr.as_slice())
    );
}

/// What:
///  The branch's upstream:
///  a bare remote beside the checkout whose `main` stands at `ahead`,
///  so a `git merge` that names no commit has the remote-tracking branch Git merges in that case.
/// Why:
///  `git merge --ff-only` with no commit named merges the remote-tracking branch the current branch is configured to use
///  as its upstream (`git-merge(1)`,
///  `<commit>...`),
///  and a checkout with no upstream ends on `fatal: No remote for the current branch.` before it merges anything,
///  so a control of that form needs an upstream that fast-forwards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function anUpstreamThatFastForwards(fixture, repo) { git(['init', '--quiet', '--bare', 'remote.git']); git(['remote', 'add', 'origin', '../remote.git']); git(['push', 'origin', 'main']); git(['push', 'origin', 'ahead:main']); git(['fetch', 'origin']); }
/// ```
fn an_upstream_that_fast_forwards(
    fixture: &Fixture,
    repo: &Path,
) {
    git(
        fixture,
        fixture.root.as_path(),
        &["init", "--quiet", "--bare", "remote.git"],
    );
    git(fixture, repo, &["remote", "add", "origin", "../remote.git"]);
    // `--set-upstream` is what makes `main` configured to merge `origin/main`, which is the branch a
    // `git merge` with no commit named reads.
    git(
        fixture,
        repo,
        &["push", "--quiet", "--set-upstream", "origin", "main"],
    );
    git(fixture, repo, &["push", "--quiet", "origin", "ahead:main"]);
    git(fixture, repo, &["fetch", "--quiet", "origin"]);
}

/// The promises the plain merge's lines make about a merge this wrapper saved,
/// none of which holds for a command the wrapper passes to Git unchanged:
///  nothing is saved,
///  no side reference is made,
///  and no later git command lands a saved merge.
const WHAT_A_FORWARDED_COMMAND_NEVER_PROMISES: &[&str] = &[
    "saved on a side reference",
    "saved beside the checkout",
    "lands the saved merge",
    "this command exits 0",
];

/// What:
///  A `git merge --ff-only` of a branch that fast-forwards,
///  asked while another merge is open in the same checkout,
///  waits for that merge to end and then runs as Git runs it on a free checkout.
/// Why:
///  `merge_options.rs` forwards a `--ff-only` merge to native Git instead of completing it,
///  and native Git refuses every merge of a checkout that holds unmerged files at once,
///  so this command ended with status 128 and Git's conflict words however soon the open merge ended,
///  which is issue 6908.
///  The owner's decision of 2026-12-04 makes the wrapper wait for the open merge first:
///  `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
///  section "A merge typed with an option the wrapper passes to Git waits for the open merge first".
///  The red arm is this control without the wait,
///  and it fails on the wait's first line,
///  which the command never writes while it ends at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ended = await runActingOnLine(command, 'waits for the merge that is already open', () => abortTheOpenMerge());
/// expect(ended.code).toBe(0); expect(await revParse('HEAD')).toEqual(ahead);
/// ```
#[test]
fn a_ff_only_merge_asked_beside_an_open_merge_waits_and_then_git_runs_it() {
    // The checkout that holds no open merge, which the last arm compares against; made before the binding below,
    //  because that binding shadows the name of the function that makes a fixture.
    let free_fixture: Fixture = fixture("merge-ff-only-free-checkout");
    let fixture: Fixture = fixture("merge-open-ff-only-waits");
    let repo: PathBuf = a_checkout_where_other_conflicts(&fixture);
    a_branch_ahead_of_the_branch(&fixture, repo.as_path(), "ahead");
    leave_the_merge_of_other_open(&fixture, repo.as_path());
    let ahead: String = git_text(&fixture, repo.as_path(), &["rev-parse", "ahead"])
        .trim()
        .to_owned();
    let mut command: Command =
        wrapped_commit(&fixture, repo.as_path(), &["merge", "--ff-only", "ahead"]);
    let ended: Ended = run_acting_on_line(&mut command, THE_WAIT_LINE, &mut || {
        abort_the_open_merge(&fixture, repo.as_path());
    });
    assert!(
        ended.stderr.contains(THE_WAIT_LINE),
        "the person was told what it waited for: {}",
        ended.stderr
    );
    // What: the first line says what becomes of THIS command.
    // Why:  A command the wrapper passes to Git is not saved and exits with Git's own status, so the plain merge's
    //       promise of a side reference and status 0 would tell the person something that never happens.
    // The command as the person typed it, which is what a line no shape of `merge_options.rs` reads can name.
    let typed: &str = "git merge --ff-only ahead waits for the merge that is already open in this checkout (MERGE_HEAD ";
    assert!(
        ended.stderr.contains(typed),
        "the first line names the command as it was typed and the merge it waits for: {}",
        ended.stderr
    );
    assert!(
        ended.stderr.contains("for at most ")
            && ended.stderr.contains(
                " seconds, and then this command is passed to Git exactly as it was typed, with nothing saved in either \
                 ending."
            ),
        "the first line says how long at most it waits, and that the command then goes to Git as typed with nothing \
         saved: {}",
        ended.stderr
    );
    assert!(
        ended
            .stderr
            .contains("Git runs this command on the checkout that merge leaves"),
        "the first line says what happens when that merge ends within the wait: {}",
        ended.stderr
    );
    assert!(
        ended
            .stderr
            .contains(
                "where Git refuses it in its own words, and nothing here is changed: where those words name the open \
                 merge, run this command again once that merge has ended."
            ),
        "the first line says Git's own words decide the ending and the reason: {}",
        ended.stderr
    );
    for promise in WHAT_A_FORWARDED_COMMAND_NEVER_PROMISES {
        assert!(
            !ended.stderr.contains(promise),
            "a command the wrapper passes to Git holds no promise of a saved merge, and {promise:?} is one: {}",
            ended.stderr
        );
    }
    assert_eq!(
        ended.code,
        Some(0),
        "the merge of ahead lands once the open merge is aborted: {}",
        ended.stderr
    );
    assert!(
        !repo.join(".git/MERGE_HEAD").exists(),
        "the merge that was open is gone"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]).trim(),
        ahead,
        "the branch a free checkout fast-forwards to is the one it names"
    );
    // What Git itself makes of this command on a checkout that holds no open merge,
    //  so the control says the wait added nothing to the ending.
    let free_repo: PathBuf = a_checkout_where_other_conflicts(&free_fixture);
    a_branch_ahead_of_the_branch(&free_fixture, free_repo.as_path(), "ahead");
    let free_ahead: String = git_text(&free_fixture, free_repo.as_path(), &["rev-parse", "ahead"])
        .trim()
        .to_owned();
    let direct_merge: Observed = run_direct(
        &free_fixture,
        free_repo.as_path(),
        &["merge", "--ff-only", "ahead"],
    );
    assert_eq!(
        direct_merge.code,
        Some(0),
        "native Git fast-forwards on a free checkout: {}",
        String::from_utf8_lossy(direct_merge.stderr.as_slice())
    );
    assert_eq!(
        git_text(&free_fixture, free_repo.as_path(), &["rev-parse", "HEAD"]).trim(),
        free_ahead,
        "and lands the branch the command names"
    );
    assert_eq!(
        kept_refs(&fixture, repo.as_path()),
        Vec::<String>::new(),
        "a merge that Git itself ran wants no side reference"
    );
    assert_eq!(
        records_in(
            repo.join(".git/monochromatic-git-policy-cli-merges")
                .as_path()
        ),
        Vec::<PathBuf>::new(),
        "and no record"
    );
    git(
        &fixture,
        repo.as_path(),
        &["fsck", "--strict", "--no-dangling"],
    );
    remove_settled(&fixture);
    remove_settled(&free_fixture);
}

/// What:
///  The same `git merge --ff-only` is asked beside an open merge that outlasts the wait,
///  and it is passed to Git unchanged once the wait ends,
///  ending as Git ends it there,
///  with the checkout untouched.
/// Why:
///  The owner's decision gives up one thing when the open merge outlasts the minute:
///  "the same refusal comes a minute later than it does today".
///  So this control compares the wrapper's ending with real Git's own on a checkout in the same state,
///  and holds the checkout,
///  the open merge and the refs to what they were.
///  The wait is shortened by the switch the other controls of this file use,
///  so no control sleeps the shipping minute.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// command.env(OPEN_MERGE_CEILING_VARIABLE, OPEN_MERGE_CEILING_MILLIS);
/// const ended = await observe(command);
/// expect(ended.stderr).toContain(THE_WAIT_LINE); expect(ended.code).toEqual(direct.code); expect(theState()).toEqual(before);
/// ```
#[test]
fn a_ff_only_merge_that_outlasts_the_wait_is_passed_to_git_unchanged() {
    // The checkout in the same state that real Git runs the command in; made before the binding below,
    //  because that binding shadows the name of the function that makes a fixture.
    let plain_fixture: Fixture = fixture("merge-open-ff-only-outlasts-direct");
    let fixture: Fixture = fixture("merge-open-ff-only-outlasts");
    let repo: PathBuf = a_checkout_where_other_conflicts(&fixture);
    a_branch_ahead_of_the_branch(&fixture, repo.as_path(), "ahead");
    leave_the_merge_of_other_open(&fixture, repo.as_path());
    let before: Vec<String> = the_open_merges_state(&fixture, repo.as_path());
    let head: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"])
        .trim()
        .to_owned();
    let mut command: Command =
        wrapped_commit(&fixture, repo.as_path(), &["merge", "--ff-only", "ahead"]);
    command.env(OPEN_MERGE_CEILING_VARIABLE, OPEN_MERGE_CEILING_MILLIS);
    let ended: Observed = observe(&mut command, b"");
    let said: String = String::from_utf8_lossy(ended.stderr.as_slice()).into_owned();
    assert!(
        said.contains(THE_WAIT_LINE),
        "the person was told what it waited for: {said}"
    );
    // What: the line after the wait ran out says what becomes of THIS command, not of a saved merge.
    // Why:  Nothing of a command the wrapper passes to Git is saved, and the ending the owner's answer gives up is that
    //       the same refusal comes later, so the line that ends the wait has to say so.
    assert!(
        said.contains("is still open after ")
            && said.contains(
                "so git merge --ff-only ahead stops waiting and is passed to Git exactly as it was typed, with nothing \
                 saved"
            )
            && said.contains("that merge was left exactly as it was"),
        "the line the bound writes says the command goes to Git as typed, that nothing is saved and that the open merge \
         was left alone: {said}"
    );
    assert!(
        said.contains(
            "Git refuses this command on the checkout the open merge holds, in its own words, which follow; where those \
             words name the open merge, run this command again once that merge has ended."
        ),
        "the line the bound writes says the ending is Git's own and when a second run is the remedy: {said}"
    );
    for promise in WHAT_A_FORWARDED_COMMAND_NEVER_PROMISES {
        assert!(
            !said.contains(promise),
            "neither line of this wait promises a saved merge, and {promise:?} is one: {said}"
        );
    }
    // The same command with real Git on a checkout in the same state,
    //  which is the answer the wrapper must add nothing to.
    let plain_repo: PathBuf = a_checkout_where_other_conflicts(&plain_fixture);
    a_branch_ahead_of_the_branch(&plain_fixture, plain_repo.as_path(), "ahead");
    leave_the_merge_of_other_open(&plain_fixture, plain_repo.as_path());
    let theirs: Observed = run_direct(
        &plain_fixture,
        plain_repo.as_path(),
        &["merge", "--ff-only", "ahead"],
    );
    let plain_said: String = String::from_utf8_lossy(theirs.stderr.as_slice()).into_owned();
    assert_eq!(
        ended.code, theirs.code,
        "the wrapper ends as native Git ends it: wrapped {said}, direct {plain_said}"
    );
    assert_eq!(
        ended.code,
        Some(128),
        "native Git refuses a merge beside an open one with its unresolved-conflict status: {plain_said}"
    );
    assert!(
        said.contains("Merging is not possible because you have unmerged files")
            && said.contains("Exiting because of an unresolved conflict"),
        "the refusal is Git's own words: {said}"
    );
    assert_eq!(
        the_open_merges_state(&fixture, repo.as_path()),
        before,
        "the merge that is open stands byte for byte"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]).trim(),
        head,
        "the branch did not move"
    );
    assert_eq!(
        kept_refs(&fixture, repo.as_path()),
        Vec::<String>::new(),
        "a merge the wrapper passed on keeps no side reference"
    );
    assert_eq!(
        records_in(
            repo.join(".git/monochromatic-git-policy-cli-merges")
                .as_path()
        ),
        Vec::<PathBuf>::new(),
        "and leaves no record"
    );
    git(
        &fixture,
        repo.as_path(),
        &["fsck", "--strict", "--no-dangling"],
    );
    remove_settled(&fixture);
    remove_settled(&plain_fixture);
}

/// What:
///  The same `git merge --ff-only` is typed on a checkout that holds no open merge,
///  and it is handed to Git at once,
///  with no wait and no line of its own.
/// Why:
///  A wait belongs to the state and not to the option:
///  a checkout with no `MERGE_HEAD` has nothing to wait for,
///  so a wrapper that waited anyway would print a line about a merge that is not there.
///  The shipping ceiling is a minute,
///  so a wait here fails the control on its line alone,
///  and never on the clock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ended = await runCommit(fixture, repo, ['merge', '--ff-only', 'ahead']);
/// expect(ended.code).toBe(0); expect(stderr).not.toContain(THE_WAIT_LINE); expect(await revParse('HEAD')).toEqual(ahead);
/// ```
#[test]
fn a_ff_only_merge_with_no_open_merge_is_forwarded_at_once_without_a_line() {
    let fixture: Fixture = fixture("merge-ff-only-no-open-merge");
    let repo: PathBuf = a_checkout_where_other_conflicts(&fixture);
    a_branch_ahead_of_the_branch(&fixture, repo.as_path(), "ahead");
    let ahead: String = git_text(&fixture, repo.as_path(), &["rev-parse", "ahead"])
        .trim()
        .to_owned();
    let ended: Observed = run_commit(&fixture, repo.as_path(), &["merge", "--ff-only", "ahead"]);
    let said: String = String::from_utf8_lossy(ended.stderr.as_slice()).into_owned();
    assert_eq!(ended.code, Some(0), "the fast-forward lands: {said}");
    assert!(
        !said.contains(THE_WAIT_LINE),
        "a checkout with no open merge gives this merge nothing to wait for: {said}"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]).trim(),
        ahead,
        "the branch a fast-forward lands is the one it names"
    );
    git(
        &fixture,
        repo.as_path(),
        &["fsck", "--strict", "--no-dangling"],
    );
    remove_settled(&fixture);
}

/// What:
///  A command word that is not UTF-8 text,
///  which is one byte and then `x`,
///  as one argument of a Git start.
/// Why:
///  `merge_options.rs` reads a word that does not start with a dash whether or not it is text,
///  and Git takes the word's own bytes,
///  so a control of a commit whose name is not text has to build the argument from bytes and cannot spell it.
///  The value is made up,
///  and it stands for no program's output but only for a word a command line can hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aWordThatIsNotText = (byte) => Buffer.from([byte, 0x78]);
/// ```
fn a_word_that_is_not_text(byte: u8) -> OsString {
    // The two bytes of the argument, which `OsString` takes on Unix as they are; `String` is the sibling that would
    //  refuse them.
    let bytes: Vec<u8> = vec![byte, b'x'];
    return OsString::from_vec(bytes);
}

/// What:
///  `git merge --help` asked through the built wrapper while another merge is open prints the manual page and exits 0,
///  and the wrapper does not wait first.
/// Why:
///  A help request makes no merge,
///  because Git prints the page and changes nothing,
///  and a person in the middle of a merge asks for exactly that to read what the next step is.
///  Since the forwarded wait fell on every line Git reads as a merge,
///  this form waited the minute where it answered at once before,
///  which is the defect this control holds shut.
///  The control says what the wrapper adds to Git's own answer,
///  and what it adds is nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const wrapped = await runCommit(fixture, repo, ['merge', '--help']); const plain = await runDirect(free, repo2, ['merge', '--help']);
/// expect(wrapped.stderr).not.toContain(THE_WAIT_LINE); expect(wrapped.code).toBe(plain.code);
/// ```
#[test]
fn a_help_request_beside_an_open_merge_answers_at_once_and_does_not_wait() {
    let fixture: Fixture = fixture("merge-open-help-does-not-wait");
    // The test is about the wait, not the host's manual pages: a stub `man` marks that Git took its manual-page path
    // whether or not the runner carries manual pages (the GitHub runner is minimized and has none).
    stub_manual_viewer(&fixture);
    let repo: PathBuf = a_checkout_where_other_conflicts(&fixture);
    leave_the_merge_of_other_open(&fixture, repo.as_path());
    let before: Vec<String> = the_open_merges_state(&fixture, repo.as_path());
    for words in [vec!["merge", "--help"], vec!["merge", "-h"]] {
        let ended: Observed = run_commit(&fixture, repo.as_path(), &words);
        let said: String = String::from_utf8_lossy(ended.stderr.as_slice()).into_owned();
        let printed: String = String::from_utf8_lossy(ended.stdout.as_slice()).into_owned();
        assert!(
            !said.contains(THE_WAIT_LINE),
            "a help request merges nothing, so {words:?} waits for nothing: {said}"
        );
        assert_eq!(
            ended.code,
            Some(0),
            "Git answers a help request with status 0: {words:?}: {said}"
        );
        assert!(
            printed.contains("manual page requested: git-merge")
                || printed.contains("git merge")
                || printed.contains("usage: git merge"),
            "the answer is Git's own page or usage for `git merge`: {words:?}: {printed}"
        );
    }
    assert_eq!(
        the_open_merges_state(&fixture, repo.as_path()),
        before,
        "the merge that is open stands byte for byte"
    );
    git(
        &fixture,
        repo.as_path(),
        &["fsck", "--strict", "--no-dangling"],
    );
    remove_settled(&fixture);
}

/// What:
///  A `git merge` whose one commit word is not UTF-8 text,
///  asked while another merge is open in the same checkout,
///  waits for that merge to end and is then passed to Git as it was typed.
/// Why:
///  `merge_options.rs` reads such a word as the merge's commit,
///  and `merge_isolation_round.rs` could not turn it into a text reference,
///  so it was handed to Git before any wait and refused at once beside an open merge,
///  which is status 128 and Git's unmerged-files refusal
///  (`keep/probe-a-commit-word-that-is-not-text.txt`).
///  The owner's answer of 2026-12-04 makes every form of such a merge wait first,
///  and this is the one form whose word the wrapper cannot read.
///  On a free checkout Git refuses the word itself (`not something we can merge`),
///  so the control asserts the wait and the pass-on,
///  and compares the ending with real Git's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ended = await runActingOnLine(command, 'waits for the merge that is already open', () => abortTheOpenMerge());
/// expect(ended.code).toBe(direct.code); expect(theState()).toEqual(before);
/// ```
#[test]
fn a_commit_word_that_is_not_text_beside_an_open_merge_waits_and_is_then_passed_on() {
    let plain_fixture: Fixture = fixture("merge-open-not-text-direct");
    let fixture: Fixture = fixture("merge-open-not-text-waits");
    let repo: PathBuf = a_checkout_where_other_conflicts(&fixture);
    leave_the_merge_of_other_open(&fixture, repo.as_path());
    // The word as one argument of the start: bytes that are not text, so no `&str` can spell the command.
    let word: OsString = a_word_that_is_not_text(0xff);
    let mut command: Command = wrapped_commit(&fixture, repo.as_path(), &["merge"]);
    command.arg(word.as_os_str());
    let ended: Ended = run_acting_on_line(&mut command, THE_WAIT_LINE, &mut || {
        abort_the_open_merge(&fixture, repo.as_path());
    });
    assert!(
        ended.stderr.contains(THE_WAIT_LINE),
        "the person was told what this command waits for: {}",
        ended.stderr
    );
    assert!(
        !ended.stderr.contains("so this merge is made then"),
        "no line of this wait says the merge is made, because nothing reads the word: {}",
        ended.stderr
    );
    // What: the command ends as native Git ends it on the checkout the wait left, which is a checkout with no open
    //       merge once the one that stood was aborted.
    // Why:  this word cannot name a commit, so Git answers that it is not something it can merge, with status 1, and
    //       that answer is the same with an open merge behind it as without one.
    let plain_repo: PathBuf = a_checkout_where_other_conflicts(&plain_fixture);
    let mut plain_command: Command = direct(&plain_fixture);
    plain_command
        .current_dir(plain_repo.as_path())
        .args(["merge"])
        .arg(word.as_os_str());
    let their: Observed = observe(&mut plain_command, b"");
    assert_eq!(
        ended.code,
        their.code,
        "the command ends as native Git ends it: wrapped {}, direct {}",
        ended.stderr,
        String::from_utf8_lossy(their.stderr.as_slice())
    );
    assert_eq!(
        ended.code,
        Some(1),
        "Git answers that this word is not something it can merge: {}",
        String::from_utf8_lossy(their.stderr.as_slice())
    );
    assert!(
        String::from_utf8_lossy(their.stderr.as_slice()).contains("not something we can merge"),
        "Git's own words name the word it cannot read: {}",
        String::from_utf8_lossy(their.stderr.as_slice())
    );
    // What: the open merge is gone because this control's own act ended it, and nothing of the wrapper wrote a side
    //       reference or a record for the command it passed on.
    // Why:  the state before the wait is not a comparison here, because the act that ends the wait aborts that merge.
    assert!(
        !repo.join(".git/MERGE_HEAD").exists(),
        "the control's own abort ended the merge that was open"
    );
    assert_eq!(
        kept_refs(&fixture, repo.as_path()),
        Vec::<String>::new(),
        "a command the wrapper passed on keeps no side reference"
    );
    git(
        &fixture,
        repo.as_path(),
        &["fsck", "--strict", "--no-dangling"],
    );
    remove_settled(&fixture);
    remove_settled(&plain_fixture);
}

/// What:
///  A `git merge --ff-only` typed with no commit word at all,
///  asked while another merge is open in the same checkout,
///  waits for that merge to end and then runs as Git runs it on a free checkout,
///  landing the upstream it names by naming none.
/// Why:
///  A line that names no commit is still a merge:
///  Git merges the remote-tracking branch the branch is configured to use,
///  and beside a merge that has not concluded Git refused it at once with status 128 (issue 6908).
///  The owner's answer of 2026-12-04 makes the wrapper wait for the open merge first in every form a merge can be typed
///  in,
///  and this is the form that names no commit at all,
///  so before this control the wait hung on a word that does not start with a dash and never happened here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ended = await runActingOnLine(command, 'git merge --ff-only waits for', () => abortTheOpenMerge());
/// expect(ended.code).toBe(0); expect(await revParse('HEAD')).toEqual(ahead);
/// ```
#[test]
fn a_ff_only_merge_with_no_commit_word_beside_an_open_merge_waits_and_then_git_runs_it() {
    let fixture: Fixture = fixture("merge-open-ff-only-no-commit-word");
    let repo: PathBuf = a_checkout_where_other_conflicts(&fixture);
    a_branch_ahead_of_the_branch(&fixture, repo.as_path(), "ahead");
    an_upstream_that_fast_forwards(&fixture, repo.as_path());
    leave_the_merge_of_other_open(&fixture, repo.as_path());
    let ahead: String = git_text(&fixture, repo.as_path(), &["rev-parse", "ahead"])
        .trim()
        .to_owned();
    let mut command: Command = wrapped_commit(&fixture, repo.as_path(), &["merge", "--ff-only"]);
    let ended: Ended = run_acting_on_line(&mut command, THE_WAIT_LINE, &mut || {
        abort_the_open_merge(&fixture, repo.as_path());
    });
    assert!(
        ended.stderr.contains(
            "git merge --ff-only waits for the merge that is already open in this checkout (MERGE_HEAD "
        ),
        "the person was told what this command waits for, naming it as it was typed: {}",
        ended.stderr
    );
    assert_eq!(
        ended.code,
        Some(0),
        "the merge of the upstream lands once the open merge is aborted: {}",
        ended.stderr
    );
    assert!(
        !repo.join(".git/MERGE_HEAD").exists(),
        "the merge that was open is gone"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]).trim(),
        ahead,
        "the branch fast-forwards to the upstream the command named by naming none"
    );
    assert_eq!(
        kept_refs(&fixture, repo.as_path()),
        Vec::<String>::new(),
        "a merge that Git itself ran wants no side reference"
    );
    assert_eq!(
        records_in(
            repo.join(".git/monochromatic-git-policy-cli-merges")
                .as_path()
        ),
        Vec::<PathBuf>::new(),
        "and no record"
    );
    git(
        &fixture,
        repo.as_path(),
        &["fsck", "--strict", "--no-dangling"],
    );
    remove_settled(&fixture);
}

/// What:
///  `git merge --quit` asked through the built wrapper while another merge is open
///  forgets that merge as native Git does,
///  and the wrapper does not wait first.
/// Why:
///  The quit is the third command the owner of the open merge runs on it,
///  and it is the one that leaves the index and the worktree exactly as they are,
///  so the control compares it with real Git on a checkout in the same state rather than asserting a clean tree.
///  A wait in front of it would make a person wait for the merge they have decided against.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const wrapped = await wrappedMergeQuit(); const plain = await directMergeQuit();
/// expect(wrapped.stderr).not.toContain(THE_WAIT_LINE); expect(wrapped.code).toBe(plain.code); expect(porcelain(wrapped)).toBe(porcelain(plain));
/// ```
#[test]
fn a_quit_through_the_wrapper_forgets_the_open_merge_and_does_not_wait() {
    let wrapped_fixture: Fixture = fixture("merge-open-quit-through-the-wrapper");
    let wrapped_repo: PathBuf = a_checkout_where_other_conflicts(&wrapped_fixture);
    leave_the_merge_of_other_open(&wrapped_fixture, wrapped_repo.as_path());
    let head_before: String = git_text(
        &wrapped_fixture,
        wrapped_repo.as_path(),
        &["rev-parse", "HEAD"],
    )
    .trim()
    .to_owned();
    let plain_fixture: Fixture = fixture("merge-open-quit-direct");
    let plain_repo: PathBuf = a_checkout_where_other_conflicts(&plain_fixture);
    leave_the_merge_of_other_open(&plain_fixture, plain_repo.as_path());
    let wrapped: Observed = run_commit(
        &wrapped_fixture,
        wrapped_repo.as_path(),
        &["merge", "--quit"],
    );
    let plain: Observed = run_direct(&plain_fixture, plain_repo.as_path(), &["merge", "--quit"]);
    let said: String = String::from_utf8_lossy(wrapped.stderr.as_slice()).into_owned();
    assert!(
        !said.contains(THE_WAIT_LINE),
        "the quit does not wait for the merge it forgets: {said}"
    );
    assert_eq!(
        wrapped.code,
        plain.code,
        "the quit ends as native Git ends it: wrapped {said}, direct {}",
        String::from_utf8_lossy(plain.stderr.as_slice())
    );
    assert!(
        !wrapped_repo.join(".git/MERGE_HEAD").exists(),
        "the merge that was open is forgotten"
    );
    assert_eq!(
        git_text(
            &wrapped_fixture,
            wrapped_repo.as_path(),
            &["rev-parse", "HEAD"]
        )
        .trim(),
        head_before,
        "the branch did not move"
    );
    assert_eq!(
        porcelain(&wrapped_fixture, wrapped_repo.as_path()),
        porcelain(&plain_fixture, plain_repo.as_path()),
        "the index and the worktree are as Git leaves them, conflict stages included"
    );
    git(
        &wrapped_fixture,
        wrapped_repo.as_path(),
        &["fsck", "--strict", "--no-dangling"],
    );
    remove_settled(&wrapped_fixture);
    remove_settled(&plain_fixture);
}

/// What:
///  A saved merge lands beside a held commit that conflicts with the branch and stays kept,
///  and the kept commit's line stays.
/// Why:
///  A record that conflicts waits for no lock:
///  it must hold no saved merge of that branch back for ever.
#[test]
fn a_saved_merge_lands_beside_a_kept_conflicting_held_commit() {
    use git_policy_cli::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::{
        MergeIntent,
        write_merge_intent,
    };
    use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::who_owns_a_transaction_folder::owner_record_of_a_folder::{
        TransactionOwner,
        current_transaction_owner,
    };
    let fixture: Fixture = fixture("merge-beside-kept-conflict");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    std::fs::write(repo.join("f.txt"), b"base\n").expect("base file");
    git(&fixture, repo.as_path(), &["add", "--", "f.txt"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base", "--", "f.txt"],
    );
    git(
        &fixture,
        repo.as_path(),
        &["switch", "--quiet", "--create", "feature"],
    );
    std::fs::write(repo.join("f.txt"), b"feature\n").expect("feature file");
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=feature", "--", "f.txt"],
    );
    git(&fixture, repo.as_path(), &["switch", "--quiet", "main"]);
    let lock: PathBuf = repo.join(".git/refs/heads/main.lock");
    std::fs::create_dir_all(lock.parent().expect("lock folder")).expect("lock folder");
    let lock_file: std::fs::File = std::fs::File::create(lock.as_path()).expect("the lock");
    lock_file
        .set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(120))
        .expect("the lock's age");
    std::fs::write(repo.join("f.txt"), b"held change\n").expect("held file");
    let held = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=held change", "--", "f.txt"],
    );
    assert_eq!(
        held.code,
        Some(0),
        "the commit is held: {}",
        String::from_utf8_lossy(held.stderr.as_slice())
    );
    if let Ok(mut service) = fixture.service.lock() {
        drop(service.take());
    }
    let _ended: Vec<i32> =
        crate::support_fixture_ends_started_services::end_the_programs_running_from(
            fixture.root.as_path(),
        );
    // No competing service is started for the second command: the control tests the command's own recovery beside a kept
    // conflict, and a live service settling the same conflict would hold the index lock while this command reads it.
    *fixture.service_launch.lock().expect("the service launch") =
        crate::support_resource_limits::ServiceLaunch {
            the_command_starts_it: true,
            ..crate::support_resource_limits::ServiceLaunch::default()
        };
    let (held_then, _damaged) =
        git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_record::list(repo.join(".git").as_path());
    assert_eq!(held_then.len(), 1, "the commit is held as a record");
    std::fs::remove_file(lock.as_path()).expect("the lock goes");
    assert!(!lock.exists(), "the held commit's lock file is gone");
    let base: String = git_text(
        &fixture,
        repo.as_path(),
        ["rev-parse", "feature^"].as_slice(),
    )
    .trim()
    .to_owned();
    let feature: String = git_text(&fixture, repo.as_path(), &["rev-parse", "feature"])
        .trim()
        .to_owned();
    git(
        &fixture,
        repo.as_path(),
        &["update-ref", "refs/heads/main", feature.as_str()],
    );
    let tree: String = git_text(
        &fixture,
        repo.as_path(),
        &[
            "merge-tree",
            "--write-tree",
            feature.as_str(),
            base.as_str(),
        ],
    )
    .trim()
    .to_owned();
    let merged: String = git_text(
        &fixture,
        repo.as_path(),
        &[
            "commit-tree",
            tree.as_str(),
            "-p",
            feature.as_str(),
            "-p",
            base.as_str(),
            "-m",
            "saved merge",
        ],
    )
    .trim()
    .to_owned();
    let side_ref: &str = "refs/cli-git/kept/900";
    git(
        &fixture,
        repo.as_path(),
        &["update-ref", "--no-deref", side_ref, merged.as_str()],
    );
    let mut owner: TransactionOwner = current_transaction_owner(
        "eeeeeeee-0000-4000-8000-00000000000e",
        "2026-12-26T00:00:00.000Z",
    )
    .expect("owner");
    owner.owner_identity = String::from("linux:1");
    let intent: MergeIntent = MergeIntent {
        owner,
        repository_root: repo.clone(),
        target_ref: Some(String::from("refs/heads/main")),
        old_oid: feature.clone(),
        new_oid: merged.clone(),
        side_ref: Some(String::from(side_ref)),
        carried: None,
        typed_ref: None,
        saved_behind_index_lock: false,
        conflict_paths: None,
    };
    let _record: PathBuf =
        write_merge_intent(repo.join(".git").as_path(), &intent).expect("the saved record");
    assert!(
        !repo.join(".git/index.lock").exists(),
        "no index.lock stands before the second command"
    );
    let status = run_commit(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    let said: String = String::from_utf8_lossy(status.stderr.as_slice()).into_owned();
    assert_eq!(status.code, Some(0), "the command goes on: {said}");
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "main"]).trim(),
        merged,
        "the saved merge lands beside the kept conflict: {said}"
    );
    assert!(
        records_in(
            repo.join(".git/monochromatic-git-policy-cli-merges")
                .as_path()
        )
        .is_empty(),
        "the saved merge's record goes once it lands: {said}"
    );
    let (records, damaged) =
        git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_record::list(repo.join(".git").as_path());
    assert_eq!(damaged, Vec::<PathBuf>::new(), "the records read: {said}");
    assert_eq!(records.len(), 1, "the kept conflict record stays: {said}");
    remove_settled(&fixture);
}

/// What:
///  A kill in the middle of putting an install back leaves the marker standing,
///  and the next command finishes the putting back and goes on,
///  and the command after the lock goes lands the merge.
/// Why:
///  Putting back is an install in reverse:
///  the marker stands before its first write and goes after its last,
///  so a kill between them is known and the next command can finish it.
#[test]
fn a_kill_in_the_middle_of_putting_an_install_back_is_finished_by_the_next_command() {
    let fixture: Fixture = fixture("merge-put-back-kill");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    std::fs::write(repo.join("f.txt"), b"base\n").expect("base file");
    git(&fixture, repo.as_path(), &["add", "--", "f.txt"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base", "--", "f.txt"],
    );
    git(
        &fixture,
        repo.as_path(),
        &["switch", "--quiet", "--create", "feature"],
    );
    std::fs::write(repo.join("f.txt"), b"feature\n").expect("feature file");
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=feature", "--", "f.txt"],
    );
    git(&fixture, repo.as_path(), &["switch", "--quiet", "main"]);
    let index_lock: PathBuf = repo.join(".git/index.lock");
    let whole: Vec<u8> = std::fs::read(repo.join(".git/index")).expect("the whole index");
    std::fs::write(index_lock.as_path(), whole).expect("the index lock");
    let saved = run_commit(
        &fixture,
        repo.as_path(),
        &["merge", "--no-ff", "--no-edit", "feature"],
    );
    let saved_said: String = String::from_utf8_lossy(saved.stderr.as_slice()).into_owned();
    assert_eq!(saved.code, Some(0), "the merge saves itself: {saved_said}");
    assert!(
        saved_said.contains("saved on refs/cli-git/kept/"),
        "the merge names its side ref: {saved_said}"
    );
    std::fs::remove_file(index_lock.as_path()).expect("the index lock goes");
    let markers: PathBuf = fixture.root.join("markers-putback");
    std::fs::create_dir(&markers).expect("marker directory");
    let mut command: Command =
        wrapped_commit(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    command.env(
        PHASE_SIGNAL_VARIABLE,
        format!("merge-recovery-installed:pause:{}", markers.display()),
    );
    command.env(
        git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::FAULT_VARIABLE,
        "merge-put-back-index-written",
    );
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let child = spawn_owned(&mut command).expect("the status command starts");
    let began = std::time::Instant::now();
    while !markers.join("merge-recovery-installed.reached").exists() {
        assert!(
            began.elapsed() < PATIENCE,
            "the command reaches the installed instant"
        );
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    let branch_lock: PathBuf = repo.join(".git/refs/heads/main.lock");
    std::fs::write(branch_lock.as_path(), b"").expect("the branch lock stands");
    std::fs::write(markers.join("merge-recovery-installed.release"), b"")
        .expect("release the command");
    let output = supervised_wait(child, &[], || {});
    assert!(
        output.status.code().is_none(),
        "the command is killed in the middle of the putting back: {}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    let records: Vec<PathBuf> = records_in(
        repo.join(".git/monochromatic-git-policy-cli-merges")
            .as_path(),
    );
    assert_eq!(records.len(), 1, "one merge record stands");
    let marker: PathBuf = records[0].with_extension("installing");
    assert!(marker.exists(), "the install marker stands after the kill");
    assert_eq!(
        std::fs::read(repo.join("f.txt")).expect("f.txt"),
        b"feature\n",
        "the file still holds the merge's content after the index was put back"
    );
    let next = run_commit(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    let next_said: String = String::from_utf8_lossy(next.stderr.as_slice()).into_owned();
    assert_eq!(
        next.code,
        Some(0),
        "the next command finishes the putting back and goes on: {next_said}"
    );
    assert_eq!(
        std::fs::read(repo.join("f.txt")).expect("f.txt"),
        b"base\n",
        "the file is put back to the branch: {next_said}"
    );
    assert!(!marker.exists(), "the install marker is gone");
    assert!(records[0].exists(), "the saved record stays whole");
    std::fs::remove_file(branch_lock.as_path()).expect("the branch lock goes");
    let landed = run_commit(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    let landed_said: String = String::from_utf8_lossy(landed.stderr.as_slice()).into_owned();
    assert_eq!(
        landed.code,
        Some(0),
        "the last command lands: {landed_said}"
    );
    let subjects: String = git_text(&fixture, repo.as_path(), &["log", "--format=%s", "-2"]);
    assert!(
        subjects.contains("Merge branch 'feature'"),
        "the saved merge lands after the lock goes: {subjects} ({landed_said})"
    );
    assert_eq!(
        std::fs::read(repo.join("f.txt")).expect("f.txt"),
        b"feature\n",
        "the merged file holds the feature change"
    );
    remove_settled(&fixture);
}

/// What:
///  A typed `merge --no-ff` that meets only a branch lock puts its install back,
///  is saved on a side ref with a truthful line,
///  and lands on the first command after the lock goes.
/// Why:
///  A merge reported as exit 0 must not be dropped by the next command.
#[test]
fn a_typed_merge_meets_a_branch_lock_and_lands_after_the_lock_goes() {
    let fixture: Fixture = fixture("typed-merge-branch-lock");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    std::fs::write(repo.join("f.txt"), b"base\n").expect("base file");
    git(&fixture, repo.as_path(), &["add", "--", "f.txt"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base", "--", "f.txt"],
    );
    git(
        &fixture,
        repo.as_path(),
        &["switch", "--quiet", "--create", "feature"],
    );
    std::fs::write(repo.join("g.txt"), b"feature file\n").expect("feature file");
    git(&fixture, repo.as_path(), &["add", "--", "g.txt"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=feature", "--", "g.txt"],
    );
    git(&fixture, repo.as_path(), &["switch", "--quiet", "main"]);
    let before: String = git_text(&fixture, repo.as_path(), &["rev-parse", "main"])
        .trim()
        .to_owned();
    let lock: PathBuf = repo.join(".git/refs/heads/main.lock");
    std::fs::create_dir_all(lock.parent().expect("lock folder")).expect("lock folder");
    let lock_file: std::fs::File = std::fs::File::create(lock.as_path()).expect("the lock");
    lock_file
        .set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(120))
        .expect("the lock's age");
    let merge = run_commit(
        &fixture,
        repo.as_path(),
        &["merge", "--no-ff", "--no-edit", "feature"],
    );
    let merge_said: String = String::from_utf8_lossy(merge.stderr.as_slice()).into_owned();
    assert_eq!(merge.code, Some(0), "the merge goes on saved: {merge_said}");
    assert!(
        !merge_said.contains("partly installed"),
        "the put-back is not called partly installed: {merge_said}"
    );
    assert!(
        merge_said.contains("nothing of it is in the checkout"),
        "the line says nothing of the merge is in the checkout: {merge_said}"
    );
    assert!(
        merge_said.contains("main.lock"),
        "the line names the reference lock that refused: {merge_said}"
    );
    assert!(
        merge_said.contains("refs/cli-git/kept/"),
        "the line names the side ref the merge is saved on: {merge_said}"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "main"]).trim(),
        before,
        "the branch has not moved: {merge_said}"
    );
    assert!(
        !repo.join("g.txt").exists(),
        "nothing of the merge is in the checkout"
    );
    assert_eq!(
        records_in(
            repo.join(".git/monochromatic-git-policy-cli-merges")
                .as_path()
        )
        .len(),
        1,
        "the saved merge record stands"
    );
    std::fs::remove_file(lock.as_path()).expect("the lock goes");
    let status = run_commit(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    let status_said: String = String::from_utf8_lossy(status.stderr.as_slice()).into_owned();
    assert_eq!(
        status.code,
        Some(0),
        "the next command lands it: {status_said}"
    );
    let subjects: String = git_text(&fixture, repo.as_path(), &["log", "--format=%s", "-3"]);
    assert!(
        subjects.contains("Merge branch 'feature'"),
        "the merge is in the history once the lock goes: {subjects} ({status_said})"
    );
    assert_eq!(
        std::fs::read_to_string(repo.join("g.txt")).expect("g.txt"),
        "feature file\n",
        "the merged file is in the checkout"
    );
    remove_settled(&fixture);
}

/// What:
///  A kill after a put-back's paths are back and before the captured edit is restored
///  leaves the next command to restore that edit even while the reference lock still stands.
/// Why:
///  The captured edits must come back before anything waits on a reference lock.
#[test]
fn a_killed_put_back_restores_the_persons_captured_edit_before_the_lock_wait() {
    let fixture: Fixture = fixture("killed-putback-captured-edit");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    std::fs::write(repo.join("f.txt"), b"one\ntwo\nthree\n").expect("base file");
    git(&fixture, repo.as_path(), &["add", "--", "f.txt"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base", "--", "f.txt"],
    );
    git(
        &fixture,
        repo.as_path(),
        &["switch", "--quiet", "--create", "feature"],
    );
    std::fs::write(repo.join("f.txt"), b"one\nfeature\nthree\n").expect("feature file");
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=feature", "--", "f.txt"],
    );
    git(&fixture, repo.as_path(), &["switch", "--quiet", "main"]);
    std::fs::write(repo.join("f.txt"), b"mine\ntwo\nthree\n").expect("person's edit");
    let lock: PathBuf = repo.join(".git/refs/heads/main.lock");
    std::fs::create_dir_all(lock.parent().expect("lock folder")).expect("lock folder");
    let lock_file: std::fs::File = std::fs::File::create(lock.as_path()).expect("the lock");
    lock_file
        .set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(120))
        .expect("the lock's age");
    let mut merge = wrapped_commit(
        &fixture,
        repo.as_path(),
        &["merge", "--no-ff", "--no-edit", "feature"],
    );
    merge.env(
        git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::FAULT_VARIABLE,
        "merge-put-back-before-restore",
    );
    let killed = observe(&mut merge, b"");
    assert!(
        killed.code != Some(0),
        "the merge is killed before the captured edit is restored: {}",
        String::from_utf8_lossy(killed.stderr.as_slice())
    );
    assert_eq!(
        std::fs::read_to_string(repo.join("f.txt")).expect("f.txt"),
        "one\ntwo\nthree\n",
        "the put-back reached the branch's old content before the kill"
    );
    let next = run_commit(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    let next_said: String = String::from_utf8_lossy(next.stderr.as_slice()).into_owned();
    assert_eq!(
        next.code,
        Some(0),
        "the next command restores the edit and goes on: {next_said}"
    );
    assert_eq!(
        std::fs::read_to_string(repo.join("f.txt")).expect("f.txt"),
        "mine\ntwo\nthree\n",
        "the captured edit is back before the reference lock wait: {next_said}"
    );
    assert!(
        lock.exists(),
        "the reference lock still stands while the edit came back"
    );
    std::fs::remove_file(lock.as_path()).expect("the lock goes");
    let landed = run_commit(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    assert_eq!(
        landed.code,
        Some(0),
        "the command after the lock goes lands the merge: {}",
        String::from_utf8_lossy(landed.stderr.as_slice())
    );
    let subjects: String = git_text(&fixture, repo.as_path(), &["log", "--format=%s", "-3"]);
    assert!(
        subjects.contains("Merge branch 'feature'"),
        "the merge is in the history: {subjects}"
    );
    remove_settled(&fixture);
}

/// What:
///  A checkout whose open merge stops on `conflict.txt` and stages `staged.txt` from its branch,
///  with `feature` changing another line of `staged.txt` and adding `feature.txt`.
/// Why:
///  The open merge leaves an unmerged index entry and a staged path the second merge changes,
///  so capturing the second merge's paths reads an index that holds conflict stages.
///  With `recorded`,
///  a `rerere` resolution of the open merge's conflict was recorded first,
///  so Git resolves `conflict.txt` itself and leaves its postimage in the worktree with the index still unmerged.
fn a_checkout_where_the_open_merge_stages_a_path_the_second_merge_changes(
    fixture: &Fixture,
    recorded: bool,
) -> PathBuf {
    let repo: PathBuf = repository(fixture, OsStr::new("repo"));
    std::fs::write(repo.join("conflict.txt"), b"conflict base\n").expect("conflict file");
    std::fs::write(repo.join("staged.txt"), lines_of_one()).expect("staged file");
    std::fs::write(repo.join("person.txt"), b"person base\n").expect("person file");
    for file in ["conflict.txt", "staged.txt", "person.txt"] {
        git(fixture, repo.as_path(), &["add", "--", file]);
    }
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    let base: String = git_text(fixture, repo.as_path(), &["rev-parse", "HEAD"])
        .trim()
        .to_owned();
    git(
        fixture,
        repo.as_path(),
        &["switch", "--quiet", "--create", "other"],
    );
    std::fs::write(repo.join("conflict.txt"), b"conflict other\n").expect("other conflict");
    std::fs::write(repo.join("staged.txt"), lines_of_one_at(2, "other")).expect("other staged");
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=other work"],
    );
    git(fixture, repo.as_path(), &["switch", "--quiet", "main"]);
    std::fs::write(repo.join("conflict.txt"), b"conflict main\n").expect("main conflict");
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=main work"],
    );
    if recorded {
        git(
            fixture,
            repo.as_path(),
            &["config", "rerere.enabled", "true"],
        );
        git(
            fixture,
            repo.as_path(),
            &["switch", "--quiet", "--create", "recorded"],
        );
        let first: Observed = run_direct(fixture, repo.as_path(), &["merge", "--no-edit", "other"]);
        assert_eq!(
            first.code,
            Some(1),
            "the first merge conflicts: {}",
            String::from_utf8_lossy(first.stderr.as_slice())
        );
        std::fs::write(repo.join("conflict.txt"), b"resolved\n").expect("recorded resolution");
        git(fixture, repo.as_path(), &["add", "--", "conflict.txt"]);
        git(fixture, repo.as_path(), &["commit", "--quiet", "--no-edit"]);
        git(fixture, repo.as_path(), &["switch", "--quiet", "main"]);
    }
    git(
        fixture,
        repo.as_path(),
        &["switch", "--quiet", "--create", "feature", base.as_str()],
    );
    std::fs::write(repo.join("staged.txt"), lines_of_one_at(11, "feature"))
        .expect("feature staged");
    std::fs::write(repo.join("feature.txt"), b"feature text\n").expect("feature file");
    git(
        fixture,
        repo.as_path(),
        &["add", "--", "staged.txt", "feature.txt"],
    );
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=feature work"],
    );
    git(fixture, repo.as_path(), &["switch", "--quiet", "main"]);
    let open: Observed = run_direct(fixture, repo.as_path(), &["merge", "--no-edit", "other"]);
    let open_said: String = String::from_utf8_lossy(open.stderr.as_slice()).into_owned();
    assert_eq!(
        open.code,
        Some(1),
        "the open merge stops on its conflict: {open_said}"
    );
    if recorded {
        assert!(
            open_said.contains("Resolved 'conflict.txt' using previous resolution."),
            "Git resolved the open merge's conflict from the record: {open_said}"
        );
    }
    let status: String = porcelain(fixture, repo.as_path());
    assert!(
        status.contains("UU conflict.txt"),
        "the conflict is unmerged: {status}"
    );
    assert!(
        status.contains("M  staged.txt"),
        "the open merge staged a path the second merge changes: {status}"
    );
    std::fs::write(repo.join("person.txt"), b"person edit\n").expect("person edit");
    return repo;
}

/// The twelve lines of `one.txt` as the open merge leaves them,
/// with one further line of the person's own.
fn lines_of_one_with_person_edit() -> String {
    let mut text: String = String::new();
    for line in 1..=12 {
        if line == 2 {
            text.push_str("one.txt line 2 other\n");
        } else if line == 3 {
            text.push_str("one.txt line 3 person\n");
        } else {
            text.push_str(format!("one.txt line {line}\n").as_str());
        }
    }
    return text;
}

/// The one line of the person's own further edit of `staged.txt`.
const PERSON_EDIT_LINE: &str = "one.txt line 3 person\n";

/// What:
///  Save the second merge beside the open merge and end that open merge as the arm names.
/// Why:
///  Both endings of the open merge are the same save followed by one command,
///  and one helper keeps each arm's setup and its assertions readable.
fn save_the_second_merge_and_end_the_open_merge(
    fixture: &Fixture,
    repo: &Path,
    recorded: bool,
    concluded: bool,
) -> String {
    let mut command: Command = wrapped_commit(fixture, repo, &["merge", "--no-edit", "feature"]);
    command.env(OPEN_MERGE_CEILING_VARIABLE, OPEN_MERGE_CEILING_MILLIS);
    let saved: Observed = observe(&mut command, b"");
    let said: String = String::from_utf8_lossy(saved.stderr.as_slice()).into_owned();
    assert_eq!(
        saved.code,
        Some(0),
        "recorded={recorded}, concluded={concluded}: the merge is saved beside the open one: {said}"
    );
    assert!(
        said.contains("has not concluded, so this merge is saved on refs/cli-git/kept/"),
        "recorded={recorded}, concluded={concluded}: the line names the saved merge: {said}"
    );
    if concluded {
        std::fs::write(repo.join("conflict.txt"), b"resolved\n")
            .expect("the conclusion's resolution");
        git(fixture, repo, &["add", "--", "conflict.txt"]);
        git(fixture, repo, &["commit", "--quiet", "--no-edit"]);
    } else {
        let aborted: Observed = run_direct(fixture, repo, &["merge", "--abort"]);
        assert_eq!(
            aborted.code,
            Some(0),
            "recorded={recorded}, concluded={concluded}: the open merge is aborted: {}",
            String::from_utf8_lossy(aborted.stderr.as_slice())
        );
    }
    return side_ref_of(&said);
}

/// What:
///  A person's own further edit of the path the open merge staged,
///  made before the second merge's capture,
///  survives the open merge's conclusion or abort,
///  and a staged edit is carried back by the saved merge when the open merge is aborted.
/// Why:
///  The capture drops only what equals what the open merge left;
///  a layer the person changed on top of it is theirs and must not be dropped.
#[test]
fn a_persons_further_edit_before_the_capture_survives_the_open_merges_end() {
    for recorded in [false, true] {
        for staged_edit in [false, true] {
            for concluded in [false, true] {
                // Real Git refuses to abort a merge over an unstaged edit on a path the merge changed.
                if !concluded && !staged_edit {
                    continue;
                }
                let label: String =
                    format!("merge-open-edit-before-{recorded}-{staged_edit}-{concluded}");
                let fixture: Fixture = fixture(label.as_str());
                let repo: PathBuf =
                    a_checkout_where_the_open_merge_stages_a_path_the_second_merge_changes(
                        &fixture, recorded,
                    );
                std::fs::write(repo.join("staged.txt"), lines_of_one_with_person_edit())
                    .expect("the person's edit");
                if staged_edit {
                    git(&fixture, repo.as_path(), &["add", "--", "staged.txt"]);
                }
                let _side: String = save_the_second_merge_and_end_the_open_merge(
                    &fixture,
                    repo.as_path(),
                    recorded,
                    concluded,
                );
                let looked: Observed =
                    run_wrapped(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
                let told: String = String::from_utf8_lossy(looked.stderr.as_slice()).into_owned();
                assert_eq!(
                    looked.code,
                    Some(0),
                    "recorded={recorded}, staged={staged_edit}, concluded={concluded}: the next command settles the saved merge: {told}"
                );
                let content: String =
                    std::fs::read_to_string(repo.join("staged.txt")).expect("the person's file");
                assert!(
                    content.contains(PERSON_EDIT_LINE),
                    "recorded={recorded}, staged={staged_edit}, concluded={concluded}: the person's edit survives: {content} {told}"
                );
                assert!(!repo.join(".git/MERGE_HEAD").exists());
                let status: String = porcelain(&fixture, repo.as_path());
                if concluded && staged_edit {
                    assert!(
                        !status.contains("staged.txt"),
                        "recorded={recorded}, staged={staged_edit}, concluded={concluded}: the staged edit is in the merged branch: {status} {told}"
                    );
                }
                if !concluded && staged_edit {
                    assert!(
                        status.contains("M  staged.txt"),
                        "recorded={recorded}, staged={staged_edit}, concluded={concluded}: the saved merge carries the staged edit back: {status} {told}"
                    );
                }
                assert_eq!(
                    std::fs::read_to_string(repo.join("person.txt")).expect("the person file"),
                    "person edit\n",
                    "recorded={recorded}, staged={staged_edit}, concluded={concluded}: the person's other edit survives: {told}"
                );
                git(
                    &fixture,
                    repo.as_path(),
                    &["fsck", "--strict", "--no-dangling"],
                );
                remove_settled(&fixture);
            }
        }
    }
}

/// What:
///  A person's own further edit of `staged.txt`,
///  staged or unstaged,
///  made after the open merge is concluded or aborted and before the next command lands the saved merge,
///  survives in every ending,
///  and the saved merge is kept on its side reference instead of writing over it.
/// Why:
///  The capture no longer holds the path the open merge left,
///  so a later edit stands as bytes newer than the capture;
///  recovery keeps them and names the saved merge rather than replacing them,
///  or holds the saved merge while the edit stands in the way of writing it.
#[test]
fn a_persons_further_edit_after_the_open_merge_ends_survives_every_ending() {
    for recorded in [false, true] {
        for concluded in [false, true] {
            for staged_edit in [false, true] {
                let label: String =
                    format!("merge-open-edit-after-{recorded}-{concluded}-{staged_edit}");
                let fixture: Fixture = fixture(label.as_str());
                let repo: PathBuf =
                    a_checkout_where_the_open_merge_stages_a_path_the_second_merge_changes(
                        &fixture, recorded,
                    );
                let _side: String = save_the_second_merge_and_end_the_open_merge(
                    &fixture,
                    repo.as_path(),
                    recorded,
                    concluded,
                );
                std::fs::write(repo.join("staged.txt"), lines_of_one_with_person_edit())
                    .expect("the person's edit");
                if staged_edit {
                    git(&fixture, repo.as_path(), &["add", "--", "staged.txt"]);
                }
                let looked: Observed =
                    run_wrapped(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
                let told: String = String::from_utf8_lossy(looked.stderr.as_slice()).into_owned();
                assert_eq!(
                    looked.code,
                    Some(0),
                    "recorded={recorded}, concluded={concluded}, staged={staged_edit}: the next command keeps the person's edit: {told}"
                );
                let content: String =
                    std::fs::read_to_string(repo.join("staged.txt")).expect("the person's file");
                assert!(
                    content.contains(PERSON_EDIT_LINE),
                    "recorded={recorded}, concluded={concluded}, staged={staged_edit}: the person's edit survives: {content} {told}"
                );
                let status: String = porcelain(&fixture, repo.as_path());
                if staged_edit {
                    assert!(
                        status.contains("M  staged.txt"),
                        "recorded={recorded}, concluded={concluded}, staged={staged_edit}: the staged edit stays staged: {status} {told}"
                    );
                } else {
                    assert!(
                        status.contains(" M staged.txt"),
                        "recorded={recorded}, concluded={concluded}, staged={staged_edit}: the unstaged edit stays unstaged: {status} {told}"
                    );
                }
                assert!(
                    !kept_refs(&fixture, repo.as_path()).is_empty(),
                    "recorded={recorded}, concluded={concluded}, staged={staged_edit}: the saved merge stays on its side reference: {told}"
                );
                if !concluded {
                    assert_eq!(
                        records_in(
                            repo.join(".git/monochromatic-git-policy-cli-merges")
                                .as_path()
                        ),
                        Vec::<PathBuf>::new(),
                        "recorded={recorded}, concluded={concluded}, staged={staged_edit}: the record settles: {told}"
                    );
                }
                assert!(!repo.join(".git/MERGE_HEAD").exists());
                git(
                    &fixture,
                    repo.as_path(),
                    &["fsck", "--strict", "--no-dangling"],
                );
                remove_settled(&fixture);
            }
        }
    }
}

/// What:
///  A second merge beside an open merge whose index holds an unmerged path and a staged path the second merge changes
///  is saved and landed by the next command after the first merge is concluded or after it is aborted,
///  with and without a recorded resolution of the open merge's conflict.
/// Why:
///  Capturing the second merge's paths read the whole index and refused it because any entry had a conflict stage,
///  so the command fell back to native Git,
///  which refused the unmerged index with status 128 instead of saving the merge as its wait line said.
#[test]
fn a_second_merge_beside_an_open_merge_with_an_unmerged_index_is_saved_and_lands() {
    for recorded in [false, true] {
        for concluded in [false, true] {
            let label: String = format!("merge-open-index-{recorded}-{concluded}");
            let fixture: Fixture = fixture(label.as_str());
            let repo: PathBuf =
                a_checkout_where_the_open_merge_stages_a_path_the_second_merge_changes(
                    &fixture, recorded,
                );
            let feature: String = git_text(&fixture, repo.as_path(), &["rev-parse", "feature"])
                .trim()
                .to_owned();
            let mut command: Command =
                wrapped_commit(&fixture, repo.as_path(), &["merge", "--no-edit", "feature"]);
            command.env(OPEN_MERGE_CEILING_VARIABLE, OPEN_MERGE_CEILING_MILLIS);
            let saved: Observed = observe(&mut command, b"");
            let said: String = String::from_utf8_lossy(saved.stderr.as_slice()).into_owned();
            assert_eq!(
                saved.code,
                Some(0),
                "recorded={recorded}, concluded={concluded}: the merge is saved beside the open one: {said}"
            );
            assert!(
                said.contains("has not concluded, so this merge is saved on refs/cli-git/kept/"),
                "recorded={recorded}, concluded={concluded}: the line names the saved merge: {said}"
            );
            let side: String = side_ref_of(&said);
            assert_eq!(
                kept_refs(&fixture, repo.as_path()),
                vec![side.clone()],
                "recorded={recorded}, concluded={concluded}: the side reference keeps it"
            );
            if concluded {
                std::fs::write(repo.join("conflict.txt"), b"resolved\n")
                    .expect("the conclusion's resolution");
                git(&fixture, repo.as_path(), &["add", "--", "conflict.txt"]);
                git(
                    &fixture,
                    repo.as_path(),
                    &["commit", "--quiet", "--no-edit"],
                );
            } else {
                let aborted: Observed = run_direct(&fixture, repo.as_path(), &["merge", "--abort"]);
                assert_eq!(
                    aborted.code,
                    Some(0),
                    "recorded={recorded}, concluded={concluded}: the open merge is aborted: {}",
                    String::from_utf8_lossy(aborted.stderr.as_slice())
                );
            }
            let head_before_next: String =
                git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"])
                    .trim()
                    .to_owned();
            let looked: Observed =
                run_wrapped(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
            let told: String = String::from_utf8_lossy(looked.stderr.as_slice()).into_owned();
            assert_eq!(
                looked.code,
                Some(0),
                "recorded={recorded}, concluded={concluded}: the next command lands the saved merge: {told}"
            );
            assert_eq!(
                parents_of(&fixture, repo.as_path(), "HEAD"),
                vec![head_before_next.clone(), feature.clone()],
                "recorded={recorded}, concluded={concluded}: the merge landed on the head the first merge left: {told}"
            );
            assert_eq!(
                std::fs::read_to_string(repo.join("feature.txt")).expect("the feature file"),
                "feature text\n",
                "recorded={recorded}, concluded={concluded}: the feature is in the checkout: {told}"
            );
            let expected_staged: String = if concluded {
                lines_of_one_at(11, "feature").replace("one.txt line 2\n", "one.txt line 2 other\n")
            } else {
                lines_of_one_at(11, "feature")
            };
            assert_eq!(
                std::fs::read_to_string(repo.join("staged.txt")).expect("the staged file"),
                expected_staged,
                "recorded={recorded}, concluded={concluded}: the merge holds the branch's and the feature's bytes, and an aborted merge's do not come back: {told}"
            );
            let status: String = porcelain(&fixture, repo.as_path());
            assert!(
                !status.contains("staged.txt"),
                "recorded={recorded}, concluded={concluded}: nothing is staged at staged.txt: {status} {told}"
            );
            for line in status.lines() {
                assert!(
                    line.starts_with(' '),
                    "recorded={recorded}, concluded={concluded}: nothing is staged that the person did not stage: {status} {told}"
                );
            }
            assert_eq!(
                std::fs::read_to_string(repo.join("person.txt")).expect("the person file"),
                "person edit\n",
                "recorded={recorded}, concluded={concluded}: the person's unstaged edit survives: {told}"
            );
            assert_eq!(
                kept_refs(&fixture, repo.as_path()),
                Vec::<String>::new(),
                "recorded={recorded}, concluded={concluded}: the side reference goes with the landing: {told}"
            );
            assert_eq!(
                records_in(
                    repo.join(".git/monochromatic-git-policy-cli-merges")
                        .as_path()
                ),
                Vec::<PathBuf>::new(),
                "recorded={recorded}, concluded={concluded}: no record stays: {told}"
            );
            assert!(!repo.join(".git/MERGE_HEAD").exists());
            git(
                &fixture,
                repo.as_path(),
                &["fsck", "--strict", "--no-dangling"],
            );
            remove_settled(&fixture);
        }
    }
}

/// A checkout whose `git stash pop` left `a.txt` conflicted,
///  with `other` changing only `b.txt`.
fn a_checkout_whose_stash_pop_left_a_conflict(
    fixture: &Fixture,
    change_a: bool,
) -> PathBuf {
    let repo: PathBuf = repository(fixture, OsStr::new("repo"));
    std::fs::write(repo.join("a.txt"), b"a base\n").expect("a base");
    std::fs::write(repo.join("b.txt"), b"b base\n").expect("b base");
    git(fixture, repo.as_path(), &["add", "--", "a.txt", "b.txt"]);
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    std::fs::write(repo.join("a.txt"), b"a main one\n").expect("a main one");
    git(fixture, repo.as_path(), &["add", "--", "a.txt"]);
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=main one"],
    );
    std::fs::write(repo.join("a.txt"), b"a stashed\n").expect("a stashed");
    git(fixture, repo.as_path(), &["stash", "push", "--", "a.txt"]);
    std::fs::write(repo.join("a.txt"), b"a main two\n").expect("a main two");
    git(fixture, repo.as_path(), &["add", "--", "a.txt"]);
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=main two"],
    );
    git(
        fixture,
        repo.as_path(),
        &["switch", "--quiet", "--create", "other"],
    );
    std::fs::write(repo.join("b.txt"), b"b side\n").expect("b side");
    let mut other_files: Vec<&str> = vec!["b.txt"];
    if change_a {
        std::fs::write(repo.join("a.txt"), b"a other\n").expect("a other");
        other_files.push("a.txt");
    }
    let mut add_words: Vec<&str> = vec!["add", "--"];
    add_words.extend(other_files);
    git(fixture, repo.as_path(), &add_words);
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=other"],
    );
    git(fixture, repo.as_path(), &["switch", "--quiet", "main"]);
    std::fs::write(repo.join("c.txt"), b"c main\n").expect("c main");
    git(fixture, repo.as_path(), &["add", "--", "c.txt"]);
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=main three"],
    );
    let popped: Observed = run_direct(fixture, repo.as_path(), &["stash", "pop"]);
    assert_ne!(popped.code, Some(0), "stash pop conflicts");
    return repo;
}

/// What:
///  A merge beside a `git stash pop` conflict that changes only another path
///  leaves the conflict's stages and worktree bytes and the stash entry as they were,
///  and is made as the wrapper makes a merge.
#[test]
fn a_merge_beside_a_stash_pop_conflict_changes_only_its_own_path() {
    let fixture: Fixture = fixture("merge-beside-stash-pop");
    let repo: PathBuf = a_checkout_whose_stash_pop_left_a_conflict(&fixture, false);
    let before_stages: String = git_text(&fixture, repo.as_path(), &["ls-files", "--unmerged"]);
    let before_bytes: Vec<u8> = std::fs::read(repo.join("a.txt")).expect("a bytes");
    let before_stash: String =
        git_text(&fixture, repo.as_path(), &["stash", "list", "--format=%H"]);
    let before_head: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"])
        .trim()
        .to_owned();
    let merged: Observed = run_wrapped(&fixture, repo.as_path(), &["merge", "--no-edit", "other"]);
    let said: String = String::from_utf8_lossy(merged.stderr.as_slice()).into_owned();
    assert_ne!(
        merged.code,
        Some(0),
        "the merge is refused as Git does: {said}"
    );
    assert!(
        said.contains("Merging is not possible because you have unmerged files."),
        "the refusal is Git's own: {said}"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["ls-files", "--unmerged"]),
        before_stages,
        "the stages of a.txt stay: {said}"
    );
    assert_eq!(
        std::fs::read(repo.join("a.txt")).expect("a bytes"),
        before_bytes,
        "the bytes of a.txt stay: {said}"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["stash", "list", "--format=%H"]),
        before_stash,
        "the stash entry stays: {said}"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]).trim(),
        before_head,
        "the branch stays: {said}"
    );
    remove_settled(&fixture);
}

/// What:
///  A merge beside a `git stash pop` conflict that changes the conflicted path too
///  is refused naming that path and changes nothing at all.
#[test]
fn a_merge_beside_a_stash_pop_conflict_that_changes_its_path_is_refused() {
    let fixture: Fixture = fixture("merge-beside-stash-pop-conflict");
    let repo: PathBuf = a_checkout_whose_stash_pop_left_a_conflict(&fixture, true);
    let before_head: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"])
        .trim()
        .to_owned();
    let before_stages: String = git_text(&fixture, repo.as_path(), &["ls-files", "--unmerged"]);
    let before_bytes: Vec<u8> = std::fs::read(repo.join("a.txt")).expect("a bytes");
    let before_stash: String =
        git_text(&fixture, repo.as_path(), &["stash", "list", "--format=%H"]);
    let merged: Observed = run_wrapped(&fixture, repo.as_path(), &["merge", "--no-edit", "other"]);
    let said: String = String::from_utf8_lossy(merged.stderr.as_slice()).into_owned();
    assert_eq!(merged.code, Some(1), "the merge is refused: {said}");
    assert!(said.contains("a.txt"), "the refusal names a.txt: {said}");
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]).trim(),
        before_head,
        "the branch stays: {said}"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["ls-files", "--unmerged"]),
        before_stages,
        "the stages stay: {said}"
    );
    assert_eq!(
        std::fs::read(repo.join("a.txt")).expect("a bytes"),
        before_bytes,
        "the bytes stay: {said}"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["stash", "list", "--format=%H"]),
        before_stash,
        "the stash entry stays: {said}"
    );
    assert!(
        git_text(
            &fixture,
            repo.as_path(),
            &["for-each-ref", "refs/cli-git/carried"]
        )
        .trim()
        .is_empty(),
        "no capture ref is left: {said}"
    );
    remove_settled(&fixture);
}

//endregion
