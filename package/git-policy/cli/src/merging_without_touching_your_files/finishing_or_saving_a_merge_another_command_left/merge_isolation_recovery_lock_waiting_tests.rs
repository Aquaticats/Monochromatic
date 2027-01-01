//! What:
//!  What a recovery does about `index.lock`:
//!  the wait for another program's lock and the line that says what it waits for,
//!  the three answers a held lock gets,
//!  the clearing of a lock a killed Git left,
//!  and a saved merge that a live holder defers at once.
//! Why:
//!  One held lock used to end every command in the worktree with status 2,
//!  and a recovery that wrote the index after giving up would put Git's own sentence in place of the record.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(mayInstall(place, { kind: 'owner-gone' })).toBe(true); expect(exists(lock)).toBe(false);
//! ```

use super::super::*;
use super::fixtures::{
    World,
    dead_owner,
    deferred_record_of,
    place,
    record_of,
    record_with_a_capture,
    world,
};
use super::readings::{
    snapshot,
    the_action_for,
};
use crate::waiting_your_turn_to_change_git_files::which_commands_write_the_index_and_what_came_of_a_wait::index_wait_outcome::IndexWait;
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::parse_merge_intent;
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_index_lock::{
    LIVE_GIT_LOCK_LOOK_AGAIN_BOUND,
    may_install,
};
use crate::waiting_your_turn_to_change_git_files::looking_at_the_index_lock_another_program_holds_and_waiting_for_it_to_go::index_lock_looks::{
    IndexLook,
    look_at_the_index_lock_again_within_watching,
    look_at_the_index_lock_once_with,
};
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::watching_the_lock_folder::wakes_by_the_timer_on_this_thread;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
/// The three facts that decide what a command says about an index it cannot write.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_record::IndexHeldAt;
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_record::MergeRecoveryAction;
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_record::MergeRefusal;
use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_isolation_recovery_records::recover_interrupted_merges;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::git_text;
use std::path::{
    Path,
    PathBuf,
};
use std::time::{
    Duration,
    Instant,
};

/// What:
///  A writer that lets another program's `index.lock` go the first time the wait says what it waits for,
///  and keeps everything the wait wrote.
/// Why:
///  The control must not sleep until a lock is released:
/// the notice of the wait is the instant the holder is known to be
///  waited for (`doc/planning/cli-git-merge-and-repair-route-findings-on-main.md`,
/// finding 2).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ReleasingSink { write(bytes) { this.said += bytes; if (exists(lock)) rm(lock); return bytes.length; } }
/// ```
struct ReleasingSink<'a> {
    /// The lock the other program holds.
    lock: &'a Path,
    /// Everything the wait wrote.
    said: Vec<u8>,
}

impl std::io::Write for ReleasingSink<'_> {
    fn write(
        &mut self,
        bytes: &[u8],
    ) -> std::io::Result<usize> {
        self.said.extend_from_slice(bytes);
        // A wait that has said what it waits for is waiting; the other program lets go at that instant.
        if self.lock.exists() {
            std::fs::remove_file(self.lock)?;
        }
        return Ok(bytes.len());
    }

    fn flush(&mut self) -> std::io::Result<()> {
        return Ok(());
    }
}

/// What:
///  A recovery waits for another program's `index.lock`,
///  says what it waits for,
///  and finishes the merge when the lock is free.
/// Why:
///  `git update-index` dies on a held lock,
/// so one held lock used to end every command in the worktree with
///  status 2 until it was gone (`doc/planning/cli-git-merge-and-repair-route-findings-on-main.md`,
/// finding 2).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sink = new ReleasingSink(lock); await recoverInterruptedMerges(place, dir, sink); expect(outcome.action).toBe('completed');
/// ```
#[test]
fn recovery_waits_for_another_programs_index_lock() {
    let world: World = world("merge-recovery-waits-for-lock");
    git(
        world.repo.as_path(),
        &[
            "read-tree",
            "-m",
            "-u",
            world.old_oid.as_str(),
            world.new_oid.as_str(),
        ],
    );
    let _record: PathBuf = record_of(
        &world,
        dead_owner("12121212-0000-4000-8000-000000000012"),
        Some("refs/heads/main"),
    );
    let lock: PathBuf = world.git_dir.join("index.lock");
    std::fs::write(lock.as_path(), b"").expect("another program holds the index");
    let mut sink: ReleasingSink<'_> = ReleasingSink {
        lock: lock.as_path(),
        said: Vec::new(),
    };
    let outcomes = recover_interrupted_merges(&place(&world), world.git_dir.as_path(), &mut sink)
        .expect("recovery");
    assert_eq!(
        outcomes[0].action,
        MergeRecoveryAction::Completed,
        "the merge is finished once the lock is free"
    );
    let said: String = String::from_utf8(sink.said).expect("the notices are UTF-8");
    assert!(
        said.contains(lock.to_string_lossy().as_ref()),
        "the lock is named: {said}"
    );
    assert!(
        said.contains("waits for the index lock"),
        "it says what it waits for: {said}"
    );
    assert!(
        !lock.exists(),
        "the lock was the other program's and nothing removed it on the wrapper's side"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", "main"]),
        world.new_oid
    );
    remove(world.parent.as_path());
}

/// What:
///  A wait that ends with the index still held by a program that lives writes nothing,
/// a free or released lock lets the merge go on,
///  and a lock a gone process left is removed and then lets it go on.
/// Why:
///  The decision is the whole of recovery's behaviour on a held lock,
/// and every half of it is checked:
///  a recovery that wrote the index after giving up would put Git's own sentence in place of the record,
/// while one that treated a dead Git's lock as a live holder's left every command in the worktree exiting 2
///  (finding 4 of the merge-and-pull audit of 2026-11-09).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(mayInstall(place, { kind: 'not-held' })).toBe(true);
/// expect(mayInstall(place, { kind: 'gave-up' })).toBe(false);
/// expect(mayInstall(place, { kind: 'owner-gone' })).toBe(true); expect(exists(lock)).toBe(false);
/// ```
#[test]
fn only_a_lock_that_is_free_or_left_by_a_gone_process_lets_the_merge_be_written() {
    let second: std::time::Duration = std::time::Duration::from_secs(1);
    let world: World = world("merge-recovery-may-install");
    // What the decision says to the person, kept as bytes.
    let mut said: Vec<u8> = Vec::new();
    assert!(may_install(
        world.git_dir.as_path(),
        IndexWait::NotHeld,
        &mut said
    ));
    assert!(may_install(
        world.git_dir.as_path(),
        IndexWait::Released(second),
        &mut said
    ));
    assert!(!may_install(
        world.git_dir.as_path(),
        IndexWait::GaveUp(second),
        &mut said
    ));
    assert!(said.is_empty(), "no lock was removed, so nothing is said");

    // A lock whose PID file names a process that no longer runs is nobody's to release, so it is removed.
    let dead: PathBuf = world.git_dir.join("index.lock");
    std::fs::write(dead.as_path(), b"").expect("a killed Git left its empty lock");
    std::fs::write(
        crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::file_steps_that_report_why_they_failed::lock_pid_path(world.git_dir.join("index").as_path()),
        b"pid 4294967\n",
    )
    .expect("the PID file of a process that is gone");
    assert!(
        may_install(
            world.git_dir.as_path(),
            IndexWait::OwnerGone(second),
            &mut said
        ),
        "a dead Git's lock is cleared and the merge goes on"
    );
    assert!(!dead.exists(), "the lock of a Git nothing runs was removed");
    assert!(
        String::from_utf8_lossy(said.as_slice()).contains("removed the empty index lock"),
        "the removal is told"
    );
    said.clear();

    // A lock a program that lives holds is not the recovery's to remove.
    std::fs::write(dead.as_path(), b"").expect("a program holds the index");
    std::fs::write(
        crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::file_steps_that_report_why_they_failed::lock_pid_path(world.git_dir.join("index").as_path()),
        format!("pid {}\n", std::process::id()),
    )
    .expect("the PID file names this process, which runs");
    assert!(
        !may_install(
            world.git_dir.as_path(),
            IndexWait::OwnerGone(second),
            &mut said
        ),
        "a live holder's lock stays"
    );
    assert!(said.is_empty(), "a lock that stays is not said to be gone");
    assert!(dead.exists(), "the live holder's lock is not removed");
    remove(world.parent.as_path());
}

/// What:
///  A held index stops a merge that is already installed and leaves a merge that installed nothing for the next
///  command.
/// Why:
///  The control proves both ends of the rule:
/// a merge whose files and entries are installed must not be read
///  as another session's staged work,
/// while one that installed nothing is left for the next command.
///  The holder lives here,
/// because a lock a gone process left is cleared and the merge finished
///  (`recovery_clears_the_index_lock_of_a_git_that_was_killed_and_finishes_the_merge`),
/// and the ceiling is shortened so the control ends in a moment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// shortCeiling(ms(100)); await expect(settleFailedMerge(installed)).rejects; await expect(settleFailedMerge(saved)).resolves.toBe('discarded');
/// ```
#[test]
fn a_held_index_defers_a_merge_that_installed_nothing_and_stops_an_installed_one() {
    // A merge that was already installed is not deferred: a command that went on would read it as staged work, so it stops.
    let installed: World = world("merge-recovery-dead-holder-lock-installed");
    git(
        installed.repo.as_path(),
        &[
            "read-tree",
            "-m",
            "-u",
            installed.old_oid.as_str(),
            installed.new_oid.as_str(),
        ],
    );
    let installed_record: PathBuf = record_of(
        &installed,
        dead_owner("13131313-0000-4000-8000-000000000013"),
        Some("refs/heads/main"),
    );
    let installed_intent: MergeIntent = parse_merge_intent(
        std::fs::read(installed_record.as_path())
            .expect("read")
            .as_slice(),
    )
    .expect("intent");
    std::fs::write(installed.git_dir.join("index.lock"), b"").expect("a Git left the index lock");
    // The holder is this process, which runs, so nothing may remove the lock and the wait ends at its ceiling.
    std::fs::write(
        crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::file_steps_that_report_why_they_failed::lock_pid_path(
            installed.git_dir.join("index").as_path(),
        ),
        format!("pid {}\n", std::process::id()),
    )
    .expect("the PID file of a process that runs");
    let mut installed_said: Vec<u8> = Vec::new();
    let settled =
        crate::waiting_your_turn_to_change_git_files::looking_at_the_index_lock_another_program_holds_and_waiting_for_it_to_go::index_holder_wait::RECOVERY_LOCK_CEILING_FOR_THIS_THREAD.with(|shortened| {
            shortened.set(Some(std::time::Duration::from_millis(100)));
            return settle_failed_merge(
                &place(&installed),
                installed_record.as_path(),
                &installed_intent,
                &mut installed_said,
            );
        });
    let refused: MergeRefusal =
        settled.expect_err("an installed merge behind a held index stops the command");
    assert!(refused.began, "it reports that the merge is installed");
    assert!(installed_record.exists(), "the record stays");
    remove(installed.parent.as_path());

    // A merge that was saved and installed nothing is deferred: the next command finishes it.
    let world: World = world("merge-recovery-dead-holder-lock");
    let before = snapshot(&world);
    let record: PathBuf = record_of(
        &world,
        dead_owner("13131313-0000-4000-8000-000000000014"),
        Some("refs/heads/main"),
    );
    let intent: MergeIntent =
        parse_merge_intent(std::fs::read(record.as_path()).expect("read").as_slice())
            .expect("intent");
    let lock: PathBuf = world.git_dir.join("index.lock");
    std::fs::write(lock.as_path(), b"").expect("a Git left the index lock");
    std::fs::write(
        crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::file_steps_that_report_why_they_failed::lock_pid_path(world.git_dir.join("index").as_path()),
        b"pid 4294967\n",
    )
    .expect("the PID file of a process that is gone");
    let mut said: Vec<u8> = Vec::new();
    let action =
        settle_failed_merge(&place(&world), record.as_path(), &intent, &mut said).expect("settled");
    assert_eq!(
        action,
        MergeRecoveryAction::Discarded,
        "nothing of it was installed, so the record only goes"
    );
    assert!(!record.exists(), "the record goes");
    assert!(lock.exists(), "the lock is not the recovery's to remove");
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", "main"]),
        world.old_oid,
        "the branch did not move"
    );
    assert_eq!(
        snapshot(&world),
        before,
        "the index and the worktree are exactly as they were"
    );
    remove(world.parent.as_path());
}

/// What:
///  A lock a Git that no longer runs left over a merge it had partly installed is cleared on the same proof the
///  merge's own path acts on,
///  and the command finishes the merge instead of exiting 2.
/// Why:
///  An out-of-memory kill of the cgroup,
///  or `kill -9` of the process group,
///  leaves the merge's record,
///  its installed checkout and the dead Git's `index.lock`:
/// `git status`,
///  `git log`,
/// `git rev-parse HEAD`,
/// `git merge` and `git commit` all exited 2 until the person deleted the lock by hand,
///  where real Git answers `git status` with 0 in the same state
///  (finding 4 of the merge-and-pull audit).
/// The merge's own path already removes such a lock (`merge_isolation_apply_record.rs`),
/// and recovery is the same decision from the same evidence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeLock(index, { pid: gonePid }); await expect(recoverInterruptedMerges(place, dir)).resolves.toMatchObject([{ action: 'completed' }]); expect(exists(lock)).toBe(false);
/// ```
#[test]
fn recovery_clears_the_index_lock_of_a_git_that_was_killed_and_finishes_the_merge() {
    let world: World = world("merge-recovery-dead-git-lock");
    // Git had updated the checkout and had not moved the branch when it was killed with the lock.
    git(
        world.repo.as_path(),
        &[
            "read-tree",
            "-m",
            "-u",
            world.old_oid.as_str(),
            world.new_oid.as_str(),
        ],
    );
    let record: PathBuf = record_of(
        &world,
        dead_owner("15151515-0000-4000-8000-000000000015"),
        Some("refs/heads/main"),
    );
    let lock: PathBuf = world.git_dir.join("index.lock");
    std::fs::write(lock.as_path(), b"").expect("a killed Git left its empty lock");
    std::fs::write(
        crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::file_steps_that_report_why_they_failed::lock_pid_path(world.git_dir.join("index").as_path()),
        b"pid 4294967\n",
    )
    .expect("the PID file of a process that is gone");
    let mut said: Vec<u8> = Vec::new();
    let outcomes = recover_interrupted_merges(&place(&world), world.git_dir.as_path(), &mut said)
        .expect("the merge is finished, not refused");
    assert_eq!(
        the_action_for(&outcomes, record.as_path()),
        Some(MergeRecoveryAction::Completed)
    );
    assert!(!lock.exists(), "the lock of a Git nothing runs was removed");
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", "main"]),
        world.new_oid,
        "the branch moved onto the merge"
    );
    remove(world.parent.as_path());
}

/// What:
///  A merge saved on its side ref,
///  with nothing of it in the checkout and a live program holding `index.lock`,
///  is left for the next command at once,
///  which says where the merge is and what it waits for.
/// Why:
///  The merge itself saves its result and exits 0 (`MERGE_LOCK_CEILING`,
///  one minute);
/// after that every command,
/// `git rev-parse HEAD` included,
/// waited the whole ceiling again for as long as the lock stood,
/// where real Git answers each of them in a few milliseconds
///  (finding 3 of the merge-and-pull audit of 2026-11-09).
/// Nothing of the merge is in the checkout,
///  so the next command has nothing to wait for:
/// the merge is on its record and its side ref,
/// and a later command finishes it once the lock is free.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const began = now(); const outcomes = await recoverInterruptedMerges(place, dir, said);
/// expect(now() - began).toBeLessThan(seconds(2)); expect(outcomes[0].action).toBe('index-held');
/// ```
#[test]
fn a_saved_merge_behind_a_live_lock_is_left_for_the_next_command_at_once() {
    let world: World = world("merge-recovery-saved-live-lock");
    let side_ref: &str = "refs/cli-git/kept/1";
    let record: PathBuf =
        deferred_record_of(&world, "16161616-0000-4000-8000-000000000016", side_ref);
    let lock: PathBuf = world.git_dir.join("index.lock");
    std::fs::write(lock.as_path(), b"").expect("another program holds the index");
    // The holder is this process, which runs: nothing may remove the lock, and waiting gains nothing.
    std::fs::write(
        crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::file_steps_that_report_why_they_failed::lock_pid_path(world.git_dir.join("index").as_path()),
        format!("pid {}\n", std::process::id()),
    )
    .expect("the PID file of a process that runs");
    let before = snapshot(&world);
    let mut said: Vec<u8> = Vec::new();
    let began: std::time::Instant = std::time::Instant::now();
    let outcomes = recover_interrupted_merges(&place(&world), world.git_dir.as_path(), &mut said)
        .expect("the command goes on");
    let took: std::time::Duration = began.elapsed();
    assert_eq!(
        the_action_for(&outcomes, record.as_path()),
        Some(MergeRecoveryAction::IndexHeld(IndexHeldAt {
            the_merges_entries_in_the_checkout: false,
            landed: false,
            branch_moved: false
        }))
    );
    assert!(
        took < std::time::Duration::from_secs(2),
        "the command does not wait for a lock that stands over a merge nothing of which is installed: {took:?}"
    );
    assert!(
        record.exists(),
        "the record stays for the command that finishes the merge"
    );
    assert_eq!(snapshot(&world), before, "nothing was written");
    let text: String = String::from_utf8(said).expect("the notices are UTF-8");
    assert!(
        text.contains(side_ref),
        "the line says where the merge is saved: {text}"
    );
    assert!(
        text.contains(lock.to_string_lossy().as_ref()),
        "the line names what it waits for: {text}"
    );
    assert!(
        text.contains("goes on"),
        "the line says this command goes on: {text}"
    );
    remove(world.parent.as_path());
}

/// How long a busy machine may add to a measured wait before the control calls it late.
/// Why:
///  The bound is the wait's own;
/// a host that holds the thread asleep past the wake or the timer is not a defect of the wait.
///  Thirty seconds is the slack the repository's other timing controls state for a busy host.
const BUSY_MACHINE_ALLOWANCE: Duration = Duration::from_secs(30);

/// What:
///  A lock that goes while its holder is read is free,
///  and one whose holder nothing proved while the file still stands is the unproven holder that gets the bounded second look.
/// Why:
///  A hold of a few milliseconds can end between the first metadata read and the gather,
///  and a Git closes its lock descriptor before it renames the file;
///  both would otherwise read as a lock that defers the saved merge at once,
///  and neither command would finish it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gone = lookAtTheIndexLockOnceWith(index, (path) => { rm(lock); return undefined; }); expect(gone).toBe('free');
/// ```
#[test]
fn a_lock_that_goes_during_the_look_is_free_and_a_standing_unproven_one_is_named_unproven() {
    let root: PathBuf = fixture("merge-recovery-lock-goes-in-look");
    let index: PathBuf = root.join("index");
    let lock: PathBuf = root.join("index.lock");
    std::fs::write(lock.as_path(), b"").expect("the brief lock");
    let removing_lock: PathBuf = lock.clone();
    let gone: IndexLook = look_at_the_index_lock_once_with(index.as_path(), &|_path| {
        std::fs::remove_file(removing_lock.as_path()).expect("the lock goes during the gather");
        return Ok(None);
    });
    assert_eq!(
        gone,
        IndexLook::Free,
        "a lock that went while its holder was read is free, not held"
    );
    assert!(!lock.exists(), "the control removed the lock");
    // The same answer from the gather with the file still standing leaves the lock named unproven, never a live holder.
    std::fs::write(lock.as_path(), b"").expect("the standing lock");
    let unproven: IndexLook = look_at_the_index_lock_once_with(index.as_path(), &|_path| {
        return Ok(None);
    });
    assert_eq!(
        unproven,
        IndexLook::HeldByAnUnprovenHolder,
        "a standing lock no gather proved is unproven, not held by a live holder"
    );
    remove(root.as_path());
}

/// What:
///  When the lock goes during the bounded look-again wait,
///  the removal event ends the look well before the bound,
///  not the wait's timer.
/// Why:
///  The saved merge does wait on purpose for a short bound,
///  and the event-driven wake is what makes a brief Git hold finish the merge instead of waiting the bound out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const began = performance.now(); const look = lookAtTheIndexLockAgainWithinWatching(index, BOUND, () => rm(lock));
/// expect(look).toBe('free'); expect(wakesByTimer()).toBe(0); expect(performance.now() - began).toBeLessThan(BOUND + ALLOWANCE);
/// ```
#[test]
fn the_lock_going_during_the_wait_ends_it_by_the_removal_event_before_the_bound() {
    let root: PathBuf = fixture("merge-recovery-lock-wait-event");
    let index: PathBuf = root.join("index");
    let lock: PathBuf = root.join("index.lock");
    std::fs::write(lock.as_path(), b"").expect("the brief lock");
    let timer_wakes_before: usize = wakes_by_the_timer_on_this_thread();
    let removing_lock: PathBuf = lock.clone();
    let began: Instant = Instant::now();
    let look: IndexLook = look_at_the_index_lock_again_within_watching(
        index.as_path(),
        LIVE_GIT_LOCK_LOOK_AGAIN_BOUND,
        &|| {
            std::fs::remove_file(removing_lock.as_path()).expect("the lock goes during the wait");
        },
    );
    let took: Duration = began.elapsed();
    assert_eq!(
        look,
        IndexLook::Free,
        "the merge may write once the lock is gone"
    );
    assert_eq!(
        wakes_by_the_timer_on_this_thread(),
        timer_wakes_before,
        "the removal event ended the wait, not its timer"
    );
    assert!(
        took < LIVE_GIT_LOCK_LOOK_AGAIN_BOUND + BUSY_MACHINE_ALLOWANCE,
        "the look ended by the event well before the bound plus the busy-machine allowance: {took:?}"
    );
    remove(root.as_path());
}

/// What:
///  A live Git command's index lock that appears after the saved merge's look and before its `update-index`
///  gets its second look,
///  and the merge finishes once that lock goes.
/// Why:
///  `git update-index` takes the lock after the merge's own look,
///  so a brief live Git lock in that window made the saved merge fail;
///  the second look lets it finish without a second command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// hookBeforeIndexWrite(() => writeLiveGitLock(20ms)); const outcomes = recover(...); expect(outcomes[0].action).toBe('completed');
/// ```
#[test]
fn a_live_git_lock_at_the_index_write_gets_a_second_look_and_the_merge_finishes() {
    let world: World = world("merge-recovery-live-lock-index-write");
    let record: PathBuf = deferred_record_of(
        &world,
        "18181818-0000-4000-8000-000000000018",
        "refs/cli-git/kept/18",
    );
    let mut live_git: std::process::Child = {
        let mut command: std::process::Command = std::process::Command::new(
            monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::REAL_GIT,
        );
        command
            .current_dir(world.repo.as_path())
            .args(["cat-file", "--batch"])
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null());
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(&mut command)
            .expect("the live Git process starts")
    };
    let _live_stdin: std::process::ChildStdin = live_git
        .stdin
        .take()
        .expect("the live Git process holds its input open");
    let lock: PathBuf = world.git_dir.join("index.lock");
    let pid_file: PathBuf = crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::file_steps_that_report_why_they_failed::lock_pid_path(world.git_dir.join("index").as_path());
    let lock_for_hook: PathBuf = lock.clone();
    let pid_for_hook: PathBuf = pid_file.clone();
    let live_pid: u32 = live_git.id();
    let release_thread: std::rc::Rc<std::cell::RefCell<Option<std::thread::JoinHandle<()>>>> =
        std::rc::Rc::new(std::cell::RefCell::new(None));
    let thread_slot: std::rc::Rc<std::cell::RefCell<Option<std::thread::JoinHandle<()>>>> =
        std::rc::Rc::clone(&release_thread);
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::set(
        "merge-recovery-before-index-write",
        std::rc::Rc::new(move || {
            std::fs::write(lock_for_hook.as_path(), b"").expect("the brief live Git lock stands");
            std::fs::write(pid_for_hook.as_path(), format!("pid {live_pid}\n"))
                .expect("the lock's PID file names the live Git process");
            let lock_gone: PathBuf = lock_for_hook.clone();
            let pid_gone: PathBuf = pid_for_hook.clone();
            let started = std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(20));
                let _lock = std::fs::remove_file(lock_gone.as_path());
                let _pid = std::fs::remove_file(pid_gone.as_path());
            });
            *thread_slot.borrow_mut() = Some(started);
        }),
    );
    let mut said: Vec<u8> = Vec::new();
    let outcomes = recover_interrupted_merges(&place(&world), world.git_dir.as_path(), &mut said)
        .expect("the merge finishes once the brief lock goes");
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::clear();
    if let Some(handle) = release_thread.borrow_mut().take() {
        let _joined = handle.join();
    }
    assert_eq!(
        outcomes[0].action,
        MergeRecoveryAction::Completed,
        "the saved merge is finished: {}",
        String::from_utf8_lossy(said.as_slice())
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", "main"]),
        world.new_oid,
        "the branch names the merge"
    );
    assert!(!record.exists(), "the record goes once the merge landed");
    let _killed = live_git.kill();
    let _reaped = monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within(live_git, Duration::from_secs(30));
    remove(world.parent.as_path());
}

/// What:
///  A live Git command's index lock that stays when the saved merge's `update-index` meets it leaves the merge whole
///  on its record and side ref,
///  and the command goes on without calling it partly installed.
/// Why:
///  One held lock must not leave half a merge or stop every command in the worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// hookBeforeIndexWrite(() => writeLiveGitLockForever()); const outcomes = recover(...); expect(outcomes[0].action).toEqual({ kind: 'index-held', theMergesEntriesInTheCheckout: false });
/// ```
#[test]
fn a_live_git_lock_that_stays_at_the_index_write_leaves_the_saved_merge_whole() {
    let world: World = world("merge-recovery-live-lock-index-write-stays");
    let record: PathBuf = deferred_record_of(
        &world,
        "19191919-0000-4000-8000-000000000019",
        "refs/cli-git/kept/19",
    );
    let mut live_git: std::process::Child = {
        let mut command: std::process::Command = std::process::Command::new(
            monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::REAL_GIT,
        );
        command
            .current_dir(world.repo.as_path())
            .args(["cat-file", "--batch"])
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null());
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(&mut command)
            .expect("the live Git process starts")
    };
    let _live_stdin: std::process::ChildStdin = live_git
        .stdin
        .take()
        .expect("the live Git process holds its input open");
    let lock: PathBuf = world.git_dir.join("index.lock");
    let pid_file: PathBuf = crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::file_steps_that_report_why_they_failed::lock_pid_path(world.git_dir.join("index").as_path());
    let lock_for_hook: PathBuf = lock.clone();
    let pid_for_hook: PathBuf = pid_file.clone();
    let live_pid: u32 = live_git.id();
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::set(
        "merge-recovery-before-index-write",
        std::rc::Rc::new(move || {
            std::fs::write(lock_for_hook.as_path(), b"").expect("the live Git lock stands");
            std::fs::write(pid_for_hook.as_path(), format!("pid {live_pid}\n"))
                .expect("the lock's PID file names the live Git process");
        }),
    );
    let mut said: Vec<u8> = Vec::new();
    let outcomes = recover_interrupted_merges(&place(&world), world.git_dir.as_path(), &mut said)
        .expect("the command goes on with the merge still saved");
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::clear();
    let text: String = String::from_utf8_lossy(said.as_slice()).into_owned();
    assert_eq!(
        outcomes[0].action,
        MergeRecoveryAction::IndexHeld(IndexHeldAt {
            the_merges_entries_in_the_checkout: false,
            landed: false,
            branch_moved: false
        }),
        "nothing of the merge is installed: {text}"
    );
    assert!(
        !text.contains("partly installed"),
        "it is not called partly installed: {text}"
    );
    assert!(text.contains("goes on"), "the command goes on: {text}");
    assert!(
        record.exists(),
        "the record stays whole for the next command"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", "main"]),
        world.old_oid,
        "the branch did not move"
    );
    assert!(
        lock.exists(),
        "the live Git command's lock is left in place"
    );
    let _removed_lock = std::fs::remove_file(lock.as_path());
    let _removed_pid = std::fs::remove_file(pid_file.as_path());
    let _killed = live_git.kill();
    let _reaped = monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within(live_git, Duration::from_secs(30));
    remove(world.parent.as_path());
}

/// What:
///  A merged file written before the index,
///  with the record's install marker standing and the index held by a live process,
///  makes recovery refuse as partly installed rather than go on as if the merge never began.
/// Why:
///  Git's own fast-forward and `read-tree -u` write worktree files before the index;
///  a killed install leaves the branch and index old,
///  and a command must not run on the half merge.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// markInstallStarted(record); write('f.txt', mergeContent); holdLiveLock(); await expect(recover(...)).rejects.toMatch(/partly installed/);
/// ```
#[test]
fn a_marked_merged_file_over_the_old_index_refuses_while_the_index_is_held() {
    let world: World = world("merge-recovery-marked-file-live-lock");
    let record: PathBuf = deferred_record_of(
        &world,
        "41414141-0000-4000-8000-000000000041",
        "refs/cli-git/kept/41",
    );
    crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_install_marker::mark_install_started(record.as_path())
        .expect("the install marker stands before the write");
    std::fs::write(world.repo.join("f.txt"), b"f.txt feature\n")
        .expect("the merged bytes of one path");
    let lock: PathBuf = world.git_dir.join("index.lock");
    std::fs::write(lock.as_path(), b"").expect("a live holder's lock");
    let pid_file: PathBuf = crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::file_steps_that_report_why_they_failed::lock_pid_path(world.git_dir.join("index").as_path());
    std::fs::write(pid_file.as_path(), format!("pid {}\n", std::process::id()))
        .expect("the PID file names this live process");
    let mut said: Vec<u8> = Vec::new();
    let refused = crate::waiting_your_turn_to_change_git_files::looking_at_the_index_lock_another_program_holds_and_waiting_for_it_to_go::index_holder_wait::RECOVERY_LOCK_CEILING_FOR_THIS_THREAD.with(|shortened| {
        shortened.set(Some(Duration::from_millis(100)));
        return recover_interrupted_merges(&place(&world), world.git_dir.as_path(), &mut said);
    });
    let error = refused.expect_err("the half merge stops the command");
    assert!(
        error.0.contains("partly installed"),
        "the refusal says the merge is partly installed: {}",
        error.0
    );
    assert!(record.exists(), "the record is kept");
    assert!(
        crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_install_marker::install_marker_exists(record.as_path()),
        "the marker stays while the install is not put back"
    );
    assert_eq!(
        std::fs::read(world.repo.join("f.txt")).expect("the written file"),
        b"f.txt feature\n",
        "the merged bytes stay in the worktree"
    );
    let _removed_lock = std::fs::remove_file(lock.as_path());
    let _removed_pid = std::fs::remove_file(pid_file.as_path());
    remove(world.parent.as_path());
}

/// What:
///  A record left by 0.6.1-alpha.148,
///  with no marker and no word that its writer places none,
///  is judged as 148 judged it:
///  a merged file over the branch's old index entry still counts and the command refuses.
/// Why:
///  Such a record must never be read as one whose install did not begin.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// record = writeMergeIntent(...); rewriteSchemaVersion(record, 5); write('f.txt', mergeContent); holdLiveLock(); await expect(recover(...)).rejects.toMatch(/partly installed/);
/// ```
#[test]
fn an_alpha_148_record_without_a_marker_is_still_read_as_that_release_read_it() {
    let world: World = world("merge-recovery-alpha-148-record");
    let record: PathBuf = deferred_record_of(
        &world,
        "42424242-0000-4000-8000-000000000042",
        "refs/cli-git/kept/42",
    );
    let text: String = std::fs::read_to_string(record.as_path()).expect("the record");
    let earlier: String = text.replace(",\"installMarker\":true", "");
    assert_ne!(earlier, text, "the record names the install marker field");
    assert!(
        earlier.contains("\"schemaVersion\":5"),
        "the record keeps the schema version the installed release reads: {earlier}"
    );
    std::fs::write(record.as_path(), earlier.as_bytes()).expect("the earlier record");
    std::fs::write(world.repo.join("f.txt"), b"f.txt feature\n")
        .expect("the merged bytes of one path");
    let lock: PathBuf = world.git_dir.join("index.lock");
    std::fs::write(lock.as_path(), b"").expect("a live holder's lock");
    let pid_file: PathBuf = crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::file_steps_that_report_why_they_failed::lock_pid_path(world.git_dir.join("index").as_path());
    std::fs::write(pid_file.as_path(), format!("pid {}\n", std::process::id()))
        .expect("the PID file names this live process");
    let mut said: Vec<u8> = Vec::new();
    let refused = crate::waiting_your_turn_to_change_git_files::looking_at_the_index_lock_another_program_holds_and_waiting_for_it_to_go::index_holder_wait::RECOVERY_LOCK_CEILING_FOR_THIS_THREAD.with(|shortened| {
        shortened.set(Some(Duration::from_millis(100)));
        return recover_interrupted_merges(&place(&world), world.git_dir.as_path(), &mut said);
    });
    let error = refused.expect_err("the earlier record is judged as its release judged it");
    assert!(
        error.0.contains("partly installed"),
        "the refusal says the merge is partly installed: {}",
        error.0
    );
    assert!(record.exists(), "the record is kept");
    let _removed_lock = std::fs::remove_file(lock.as_path());
    let _removed_pid = std::fs::remove_file(pid_file.as_path());
    remove(world.parent.as_path());
}

/// What:
///  A marker made before a kill with nothing written yet does not by itself say the merge began:
///  a held lock leaves the saved merge whole for the next command.
/// Why:
///  The marker's own kill point before the first write must not turn an old entry into an install.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// markInstallStarted(record); holdLiveLock(); const outcomes = await recover(...); expect(outcomes[0].action.kind).toBe('index-held');
/// ```
#[test]
fn a_marker_with_nothing_written_yet_leaves_the_saved_merge_whole() {
    let world: World = world("merge-recovery-marker-nothing-written");
    let record: PathBuf = deferred_record_of(
        &world,
        "43434343-0000-4000-8000-000000000043",
        "refs/cli-git/kept/43",
    );
    crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_install_marker::mark_install_started(record.as_path())
        .expect("the marker stands");
    let lock: PathBuf = world.git_dir.join("index.lock");
    std::fs::write(lock.as_path(), b"").expect("a live holder's lock");
    let pid_file: PathBuf = crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::file_steps_that_report_why_they_failed::lock_pid_path(world.git_dir.join("index").as_path());
    std::fs::write(pid_file.as_path(), format!("pid {}\n", std::process::id()))
        .expect("the PID file names this live process");
    let mut said: Vec<u8> = Vec::new();
    let outcomes = recover_interrupted_merges(&place(&world), world.git_dir.as_path(), &mut said)
        .expect("nothing was written, so the command goes on");
    assert_eq!(
        outcomes[0].action,
        MergeRecoveryAction::IndexHeld(IndexHeldAt {
            the_merges_entries_in_the_checkout: false,
            landed: false,
            branch_moved: false
        }),
        "the marker alone is not an install"
    );
    assert!(record.exists(), "the record stays whole");
    let _removed_lock = std::fs::remove_file(lock.as_path());
    let _removed_pid = std::fs::remove_file(pid_file.as_path());
    remove(world.parent.as_path());
}

/// What:
///  A real Git killed between writing its first worktree file and writing the index leaves a marked half install,
///  and recovery refuses while the index is held.
/// Why:
///  This is the order Git's own `read-tree -u -m` leaves,
///  not a hand-written file;
///  the marker placed before it makes the written file evidence of a begun install.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// markInstallStarted(record); runRealGitKilledBySmudgeOnSecondFile('read-tree','-u','-m',old,new); expect(firstFileWritten).toBe(true); expect(indexUnchanged).toBe(true); holdLiveLock(); await expect(recover(...)).rejects.toMatch(/partly installed/);
/// ```
#[test]
fn a_real_git_killed_between_its_files_and_its_index_leaves_a_refused_half_install() {
    use std::os::unix::fs::PermissionsExt;
    let world: World = world("merge-recovery-real-git-killed-between-files-and-index");
    let record: PathBuf = deferred_record_of(
        &world,
        "44444444-0000-4000-8000-000000000044",
        "refs/cli-git/kept/44",
    );
    crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_install_marker::mark_install_started(record.as_path())
        .expect("the marker stands before Git starts");
    let before_stage: String = git_text(world.repo.as_path(), &["ls-files", "--stage"]);
    let filter: PathBuf = world.parent.join("killer-filter");
    let count_file: PathBuf = world.parent.join("filter-count");
    let pid_file: PathBuf = world.parent.join("git-pid");
    std::fs::write(
        filter.as_path(),
        b"#!/bin/sh\ncount_file=\"$1\"\npid_file=\"$2\"\ncount=0\nif [ -f \"$count_file\" ]; then count=$(cat \"$count_file\"); fi\ncount=$((count + 1))\necho \"$count\" > \"$count_file\"\nif [ \"$count\" -ge 2 ]; then\n  cat > /dev/null\n  kill -9 \"$(cat \"$pid_file\")\" 2>/dev/null\n  exit 1\nfi\ncat\n",
    )
    .expect("the filter script");
    let mut mode = std::fs::metadata(filter.as_path())
        .expect("mode")
        .permissions();
    mode.set_mode(0o755);
    std::fs::set_permissions(filter.as_path(), mode).expect("executable filter");
    std::fs::write(
        world.repo.join(".gitattributes"),
        b"f.txt filter=kill\ndir/new.txt filter=kill\n",
    )
    .expect("the attributes");
    git(
        world.repo.as_path(),
        &[
            "config",
            "filter.kill.smudge",
            format!(
                "{} {} {}",
                filter.display(),
                count_file.display(),
                pid_file.display()
            )
            .as_str(),
        ],
    );
    let mut command: std::process::Command = std::process::Command::new("/bin/sh");
    command
        .current_dir(world.repo.as_path())
        .args([
            "-c",
            format!(
                "echo $$ > '{}'; exec {} read-tree -u -m {} {}",
                pid_file.display(),
                monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::REAL_GIT,
                world.old_oid,
                world.new_oid
            )
            .as_str(),
        ]);
    let killed = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(&mut command)
        .expect("real Git starts");
    let ended = monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within(killed, Duration::from_secs(30));
    assert!(
        ended.expect("the Git child is reaped").code().is_none(),
        "real Git was killed by the signal"
    );
    let after_stage: String = git_text(world.repo.as_path(), &["ls-files", "--stage"]);
    assert_eq!(after_stage, before_stage, "the index is still the old one");
    let f_written: bool = std::fs::read(world.repo.join("f.txt"))
        .map(|bytes| return bytes == b"f.txt feature\n")
        .unwrap_or(false);
    let new_written: bool = std::fs::read(world.repo.join("dir/new.txt"))
        .map(|bytes| return bytes == b"new\n")
        .unwrap_or(false);
    assert!(
        f_written || new_written,
        "real Git wrote one merged file before it was killed"
    );
    let lock: PathBuf = world.git_dir.join("index.lock");
    let _old_lock = std::fs::remove_file(lock.as_path());
    std::fs::write(lock.as_path(), b"").expect("a live holder's lock");
    let lock_pid_file: PathBuf = crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::file_steps_that_report_why_they_failed::lock_pid_path(world.git_dir.join("index").as_path());
    std::fs::write(
        lock_pid_file.as_path(),
        format!("pid {}\n", std::process::id()),
    )
    .expect("the PID file names this live process");
    let mut said: Vec<u8> = Vec::new();
    let refused = crate::waiting_your_turn_to_change_git_files::looking_at_the_index_lock_another_program_holds_and_waiting_for_it_to_go::index_holder_wait::RECOVERY_LOCK_CEILING_FOR_THIS_THREAD.with(|shortened| {
        shortened.set(Some(Duration::from_millis(100)));
        return recover_interrupted_merges(&place(&world), world.git_dir.as_path(), &mut said);
    });
    let error = refused.expect_err("the real Git half install stops the command");
    assert!(
        error.0.contains("partly installed"),
        "the refusal says the merge is partly installed: {}",
        error.0
    );
    assert!(record.exists(), "the record is kept");
    let _removed_lock = std::fs::remove_file(lock.as_path());
    let _removed_pid = std::fs::remove_file(lock_pid_file.as_path());
    remove(world.parent.as_path());
}

/// What:
///  A file saved in the instant before a refused branch write keeps its bytes when the install is put back,
///  the other paths go back to the branch,
///  and the command goes on.
/// Why:
///  Only a path still holding the merge's content is the install's to put back;
///  a newer save is the person's and is named,
///  and the path is the index's and the file's each on its own.
#[test]
fn a_file_saved_before_the_refused_branch_write_keeps_its_bytes_when_the_install_is_put_back() {
    let world: World = world("merge-recovery-save-before-refused-write");
    let record: PathBuf = deferred_record_of(
        &world,
        "45454545-0000-4000-8000-000000000045",
        "refs/cli-git/kept/45",
    );
    let lock: PathBuf = world.git_dir.join("refs/heads/main.lock");
    let lock_for_hook: PathBuf = lock.clone();
    let repo_for_hook: PathBuf = world.repo.clone();
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::set(
        "before-the-branch-write",
        std::rc::Rc::new(move || {
            std::fs::write(lock_for_hook.as_path(), b"").expect("the branch lock stands");
            std::fs::write(repo_for_hook.join("f.txt"), b"the person's newer save\n")
                .expect("the person's save");
        }),
    );
    let mut said: Vec<u8> = Vec::new();
    let outcomes = recover_interrupted_merges(&place(&world), world.git_dir.as_path(), &mut said)
        .expect("the install is put back and the command goes on");
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::clear();
    let text: String = String::from_utf8_lossy(said.as_slice()).into_owned();
    assert_eq!(
        outcomes[0].action,
        MergeRecoveryAction::IndexHeld(IndexHeldAt {
            the_merges_entries_in_the_checkout: false,
            landed: false,
            branch_moved: false,
        }),
        "the saved merge waits whole and the command goes on: {text}"
    );
    assert_eq!(
        std::fs::read(world.repo.join("f.txt")).expect("f.txt"),
        b"the person's newer save\n",
        "the newer save keeps its bytes: {text}"
    );
    assert!(
        text.contains("f.txt") && text.contains("left as it is"),
        "the path left as it is is named: {text}"
    );
    assert!(
        !world.repo.join("dir/new.txt").exists(),
        "the added path is put back to the branch: {text}"
    );
    assert_eq!(
        std::fs::read(world.repo.join("gone.txt")).expect("gone.txt"),
        b"gone.txt base\n",
        "the deleted path is put back to the branch: {text}"
    );
    assert!(
        !crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_install_marker::install_marker_exists(record.as_path()),
        "the install marker is gone once the install is put back"
    );
    assert!(
        record.exists(),
        "the record stays whole for the next command"
    );
    let _removed = std::fs::remove_file(lock.as_path());
    remove(world.parent.as_path());
}

/// What:
///  A version staged after the put-back planned its entries is not overwritten with the old entry.
/// Why:
///  The index entries are judged after the lock look,
///  under which another program can stage a new version.
#[test]
fn a_put_back_leaves_an_index_entry_staged_after_it_planned_its_writes() {
    let world: World = world("merge-recovery-putback-staged-after-plan");
    let record: PathBuf = deferred_record_of(
        &world,
        "46464646-0000-4000-8000-000000000046",
        "refs/cli-git/kept/46",
    );
    let lock: PathBuf = world.git_dir.join("refs/heads/main.lock");
    let lock_for_hook: PathBuf = lock.clone();
    let repo_for_hook: PathBuf = world.repo.clone();
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::set(
        "before-the-branch-write",
        std::rc::Rc::new(move || {
            std::fs::write(lock_for_hook.as_path(), b"").expect("the branch lock stands");
            let repo = repo_for_hook.clone();
            let stage: std::rc::Rc<dyn Fn()> = std::rc::Rc::new(move || {
                std::fs::write(repo.join("f.txt"), b"staged during putback\n")
                    .expect("the staged bytes");
                git(repo.as_path(), &["add", "--", "f.txt"]);
            });
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::set(
                "put-back-before-index-write",
                stage,
            );
        }),
    );
    let mut said: Vec<u8> = Vec::new();
    let _outcomes = recover_interrupted_merges(&place(&world), world.git_dir.as_path(), &mut said)
        .expect("the put-back goes on");
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::clear();
    assert_eq!(
        std::fs::read(world.repo.join("f.txt")).expect("f.txt"),
        b"staged during putback\n",
        "the staged version keeps its bytes: {}",
        String::from_utf8_lossy(said.as_slice())
    );
    let blob: String = git_text(world.repo.as_path(), &["hash-object", "f.txt"]);
    let staged: String = git_text(
        world.repo.as_path(),
        &["ls-files", "--stage", "--", "f.txt"],
    );
    assert!(
        staged.contains(blob.trim()),
        "the index still holds the staged version: {staged}"
    );
    assert!(
        String::from_utf8_lossy(said.as_slice()).contains("f.txt")
            && String::from_utf8_lossy(said.as_slice()).contains("left as it is"),
        "the path left because it was saved meanwhile is named: {}",
        String::from_utf8_lossy(said.as_slice())
    );
    assert!(record.exists(), "the saved record stays");
    let _removed = std::fs::remove_file(lock.as_path());
    remove(world.parent.as_path());
}

/// What:
///  A mode change made to a merged file after the install is left as it is when the install is put back.
/// Why:
///  The worktree file is the merge's only when its content and its mode both match the merge's entry.
#[test]
fn a_put_back_leaves_a_chmod_made_after_the_install() {
    use std::os::unix::fs::PermissionsExt;
    let world: World = world("merge-recovery-putback-chmod");
    let _record: PathBuf = deferred_record_of(
        &world,
        "47474747-0000-4000-8000-000000000047",
        "refs/cli-git/kept/47",
    );
    let lock: PathBuf = world.git_dir.join("refs/heads/main.lock");
    let lock_for_hook: PathBuf = lock.clone();
    let repo_for_hook: PathBuf = world.repo.clone();
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::set(
        "before-the-branch-write",
        std::rc::Rc::new(move || {
            std::fs::write(lock_for_hook.as_path(), b"").expect("the branch lock stands");
            let mut mode = std::fs::metadata(repo_for_hook.join("f.txt"))
                .expect("the merged file")
                .permissions();
            mode.set_mode(0o755);
            std::fs::set_permissions(repo_for_hook.join("f.txt"), mode)
                .expect("the mode change");
        }),
    );
    let mut said: Vec<u8> = Vec::new();
    let _outcomes = recover_interrupted_merges(&place(&world), world.git_dir.as_path(), &mut said)
        .expect("the put-back goes on");
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::clear();
    let mode: u32 = std::fs::metadata(world.repo.join("f.txt"))
        .expect("f.txt")
        .permissions()
        .mode();
    assert_eq!(
        mode & 0o111,
        0o111,
        "the mode change stands: {}",
        String::from_utf8_lossy(said.as_slice())
    );
    let text: String = String::from_utf8_lossy(said.as_slice()).into_owned();
    assert!(
        text.contains("f.txt") && text.contains("left as it is"),
        "the changed path is named: {text}"
    );
    let _removed = std::fs::remove_file(lock.as_path());
    remove(world.parent.as_path());
}

/// What:
///  A saved merge behind a branch lock that stays says one line naming the lock and what finishes the merge,
///  once for each command,
///  and the command goes on.
/// Why:
///  A merge waits whole while a reference lock can refuse its branch write,
///  and a person who ran a command saw no line at all while it waited.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// write('.git/refs/heads/main.lock', ''); const outcomes = await recover(...); expect(outcome.action.kind).toBe('index-held'); expect(said.match(/waits for the branch lock/g)).toHaveLength(1);
/// ```
#[test]
fn a_saved_merge_behind_a_branch_lock_that_stays_says_so_once_and_the_command_goes_on() {
    let world: World = world("merge-recovery-saved-behind-branch-lock");
    let record: PathBuf = deferred_record_of(
        &world,
        "46464646-0000-4000-8000-000000000046",
        "refs/cli-git/kept/46",
    );
    let lock: PathBuf = world.git_dir.join("refs/heads/main.lock");
    std::fs::write(lock.as_path(), b"").expect("the branch lock stands");
    for round in 0..2 {
        let mut said: Vec<u8> = Vec::new();
        let outcomes =
            recover_interrupted_merges(&place(&world), world.git_dir.as_path(), &mut said)
                .expect("the command goes on while the branch lock stands");
        let text: String = String::from_utf8_lossy(said.as_slice()).into_owned();
        assert_eq!(
            outcomes[0].action,
            MergeRecoveryAction::IndexHeld(IndexHeldAt {
                the_merges_entries_in_the_checkout: false,
                landed: false,
                branch_moved: false,
            }),
            "the saved merge waits whole and the command goes on: {text}"
        );
        assert!(record.exists(), "the record stays whole: {text}");
        assert_eq!(
            text.matches("waits for the branch lock").count(),
            1,
            "one line says what it waits for in round {round}: {text}"
        );
        assert!(
            text.contains(lock.to_string_lossy().as_ref()),
            "the line names the lock: {text}"
        );
        assert!(
            text.contains("A command run once that lock is free finishes the merge"),
            "the line says what happens once the lock is free: {text}"
        );
        assert_eq!(
            git_text(world.repo.as_path(), &["rev-parse", "main"]),
            world.old_oid,
            "the branch did not move while the branch lock stood: {text}"
        );
    }
    std::fs::remove_file(lock.as_path()).expect("the branch lock goes");
    let mut said: Vec<u8> = Vec::new();
    let landed = recover_interrupted_merges(&place(&world), world.git_dir.as_path(), &mut said)
        .expect("the command after the lock lands the merge");
    let text: String = String::from_utf8_lossy(said.as_slice()).into_owned();
    assert_eq!(
        landed[0].action,
        MergeRecoveryAction::Completed,
        "the saved merge lands once the lock is free: {text}"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", "main"]),
        world.new_oid,
        "the branch names the merge: {text}"
    );
    remove(world.parent.as_path());
}

/// What:
///  A cut put-back that meets a held index leaves the merge's entries in the checkout,
///  and the command that meets them stops and never says the checkout is free of the merge.
/// Why:
///  The person was told nothing of the merge was in the checkout while `git status` showed its entries and files,
///  and the command went on to read them as the person's own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // install refused by a ref lock; put-back meets a held index; recover again with the index still held
/// // expect(recovery).rejects.toMatch('partly installed'); expect(said).not.toContain('nothing of it is in the checkout')
/// ```
#[test]
fn a_put_back_that_waits_for_the_index_lock_never_says_the_checkout_has_none_of_the_merge() {
    let world: World = world("merge-recovery-putback-index-held");
    let record: PathBuf = deferred_record_of(
        &world,
        "48484848-0000-4000-8000-000000000048",
        "refs/cli-git/kept/48",
    );
    let ref_lock: PathBuf = world.git_dir.join("refs/heads/main.lock");
    let index_lock: PathBuf = world.git_dir.join("index.lock");
    let pid_file: PathBuf = crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::file_steps_that_report_why_they_failed::lock_pid_path(world.git_dir.join("index").as_path());
    let ref_lock_for_hook: PathBuf = ref_lock.clone();
    let index_lock_for_hook: PathBuf = index_lock.clone();
    let pid_file_for_hook: PathBuf = pid_file.clone();
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::set(
        "before-the-branch-write",
        std::rc::Rc::new(move || {
            std::fs::write(ref_lock_for_hook.as_path(), b"").expect("the branch lock stands");
            std::fs::write(index_lock_for_hook.as_path(), b"").expect("the index lock stands");
            std::fs::write(pid_file_for_hook.as_path(), format!("pid {}\n", std::process::id()))
                .expect("the PID file names this live process");
        }),
    );
    let mut first_said: Vec<u8> = Vec::new();
    let first = crate::waiting_your_turn_to_change_git_files::looking_at_the_index_lock_another_program_holds_and_waiting_for_it_to_go::index_holder_wait::RECOVERY_LOCK_CEILING_FOR_THIS_THREAD.with(|shortened| {
        shortened.set(Some(Duration::from_millis(100)));
        return recover_interrupted_merges(&place(&world), world.git_dir.as_path(), &mut first_said);
    });
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::clear();
    let first_error =
        first.expect_err("the put-back waits for the index lock and stops the command");
    assert!(
        first_error.0.contains("partly installed"),
        "the first command says the merge is partly installed: {}",
        first_error.0
    );
    assert!(
        crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_install_marker::put_back_marker_exists(record.as_path()),
        "the putting-back marker stays for the next command"
    );
    assert_eq!(
        std::fs::read(world.repo.join("f.txt")).expect("f.txt"),
        b"f.txt feature\n",
        "the merge's file is still in the checkout"
    );
    std::fs::remove_file(ref_lock.as_path()).expect("the branch lock goes");
    let mut second_said: Vec<u8> = Vec::new();
    let second = crate::waiting_your_turn_to_change_git_files::looking_at_the_index_lock_another_program_holds_and_waiting_for_it_to_go::index_holder_wait::RECOVERY_LOCK_CEILING_FOR_THIS_THREAD.with(|shortened| {
        shortened.set(Some(Duration::from_millis(100)));
        let refused = recover_interrupted_merges(&place(&world), world.git_dir.as_path(), &mut second_said);
        shortened.set(None);
        return refused;
    });
    let text: String = String::from_utf8_lossy(second_said.as_slice()).into_owned();
    let second_error =
        second.expect_err("the command stops while the merge's entries are still here");
    assert!(
        second_error.0.contains("partly installed"),
        "the refusal says the merge is partly installed: {}",
        second_error.0
    );
    assert!(
        !text.contains("nothing of it is in the checkout"),
        "no line says the checkout is free of the merge: {text}"
    );
    assert_eq!(
        std::fs::read(world.repo.join("f.txt")).expect("f.txt"),
        b"f.txt feature\n",
        "the merge's file is still in the checkout after the stopped command"
    );
    assert!(record.exists(), "the record is kept");
    let _removed_index_lock = std::fs::remove_file(index_lock.as_path());
    let _removed_pid = std::fs::remove_file(pid_file.as_path());
    remove(world.parent.as_path());
}

/// What:
///  A record without a side ref whose merge was killed before it installed anything gives the edits back.
///  It drops the record at once,
///  even while a branch lock stands.
/// Why:
///  The merge set the paths aside and was killed before the install.
///  Nothing of it is in the checkout or on a side ref,
///  so waiting for the branch lock left the person's edits out of their files,
///  with no saved merge to finish.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const world = world(); write('f.txt', person); const capture = keepCapture(...); const record = recordWithCapture(world, id, capture); git(['checkout', '--', 'f.txt']); write('.git/refs/heads/main.lock', ''); const outcomes = await recover(...); expect(outcomes[0].action).toBe('discarded'); expect(read('f.txt')).toEqual(person); expect(exists(record)).toBe(false);
/// ```
#[test]
fn a_record_without_a_side_ref_gives_the_edits_back_at_once_while_the_branch_is_locked() {
    let world: World = world("merge-recovery-no-side-ref-behind-branch-lock");
    let id: &str = "47474747-0000-4000-8000-000000000047";
    let person: &[u8] = b"f.txt base\nthe person's line\n";
    std::fs::write(world.repo.join("f.txt"), person).expect("the person's edit");
    let context = crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context();
    let capture = crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_ref::keep_capture(
        &context,
        world.repo.as_path(),
        &crate::merging_without_touching_your_files::reading_the_checkout_where_a_merge_or_pull_would_write::merge_isolation_carry::capture_work(
            &context,
            world.repo.as_path(),
            &[b"f.txt".to_vec()],
        )
        .expect("the capture"),
    )
    .expect("kept");
    let record: PathBuf = record_with_a_capture(&world, id, &capture);
    git(
        world.repo.as_path(),
        &["checkout", "--quiet", "--", "f.txt"],
    );
    assert_eq!(
        std::fs::read(world.repo.join("f.txt")).expect("f.txt"),
        b"f.txt base\n",
        "the merge set the person's edit aside before install"
    );
    let lock: PathBuf = world.git_dir.join("refs/heads/main.lock");
    std::fs::write(lock.as_path(), b"").expect("the branch lock stands");
    let mut said: Vec<u8> = Vec::new();
    let outcomes = recover_interrupted_merges(&place(&world), world.git_dir.as_path(), &mut said)
        .expect("the edits come back and the command goes on");
    let text: String = String::from_utf8_lossy(said.as_slice()).into_owned();
    assert_eq!(
        outcomes[0].action,
        MergeRecoveryAction::Discarded,
        "the record goes without waiting for the lock: {text}"
    );
    assert_eq!(
        std::fs::read(world.repo.join("f.txt")).expect("f.txt"),
        person,
        "the person's edit is back in its file: {text}"
    );
    assert!(
        !record.exists(),
        "the record goes once the edits are back: {text}"
    );
    assert!(lock.is_file(), "the branch lock stays: {text}");
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", "main"]),
        world.old_oid,
        "the branch did not move: {text}"
    );
    let _removed = std::fs::remove_file(lock.as_path());
    remove(world.parent.as_path());
}
