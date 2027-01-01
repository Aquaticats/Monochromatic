//! What:
//!  Controls of the two answers the pass makes about the files around its locks:
//!  which standing lock is named to the command that met it,
//!  and which of the repository's records of the processes it started is removed as litter.
//! Why:
//!  The gate on `0.6.1-alpha.34` failed an add that printed a standing-lock line about another add's `index.lock`,
//!  which the pass had found by walking the common directory into every linked worktree.
//!  The proof that clears or keeps a lock is unchanged everywhere;
//!  only the words stay where the person is,
//!  so the first three controls hold the line between the two.
//!  The sweep that removes a record was reached only by a walk that saw every folder of the Git directory,
//!  and a Git directory past `MOST_ENTRIES` entries therefore never swept anything:
//!  the last three controls hold the sweep to the records and the locks alone.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(standsInTheWay('/r/.git/worktrees/held/index.lock', '/r/.git', '/r/.git')).toBe(false);
//! expect(recordsAfterOnePass(gitDirectoryPastMOST_ENTRIES, recordOfADeadProcess)).toEqual([]);
//! ```

use super::{
    MOST_ENTRIES,
    Outcome,
    Walked,
    clear_abandoned_locks,
    clear_abandoned_locks_of_the_optional_index_lock,
    stands_in_the_way,
    walked,
};
use crate::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::lock_holder_records::{
    SELF_KIND,
    folder_of,
    identity_of_birth,
    identity_of_process,
    record_text,
};
use crate::running_the_real_git_program::clearing_leftover_reference_locks::stale_ref_lock_names::pid_file_beside;
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
    spawn_owned_quiet,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Child,
    Command,
};
use std::time::Duration;

/// The Git directory of a repository whose worktrees are below it,
/// as every path of a control is written.
const COMMON: &str = "/r/.git";

/// What:
///  A command of the main checkout meets the lock of the shared index and of a shared reference,
///  and not the lock of a linked worktree's own administrative directory.
/// Why:
///  The shared index and the references are the files this command's own Git writes;
///  the worktree below `worktrees/` is another worktree's state,
///  which its own commands meet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(standsInTheWay('/r/.git/index.lock', '/r/.git', '/r/.git')).toBe(true);
/// ```
#[test]
fn a_main_checkouts_command_meets_the_shared_locks_and_no_other_worktrees() {
    let common: &Path = Path::new(COMMON);
    assert!(
        stands_in_the_way(Path::new("/r/.git/index.lock"), common, common),
        "the shared index is this command's"
    );
    assert!(
        stands_in_the_way(Path::new("/r/.git/refs/heads/main.lock"), common, common),
        "a shared reference is this command's"
    );
    assert!(
        !stands_in_the_way(
            Path::new("/r/.git/worktrees/held/index.lock"),
            common,
            common
        ),
        "another worktree's index lock is not"
    );
}

/// What:
///  A command of a linked worktree meets its own administrative directory's lock,
///  the shared locks,
///  and not a sibling worktree's lock.
/// Why:
///  The index of a linked worktree lives in its own administrative directory,
///  so that lock is the one this command's Git writes;
///  a sibling's is not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(standsInTheWay('/r/.git/worktrees/held/index.lock', '/r/.git/worktrees/held', '/r/.git')).toBe(true);
/// ```
#[test]
fn a_linked_worktrees_command_meets_its_own_administrative_directory_and_the_shared_locks() {
    let common: &Path = Path::new(COMMON);
    let own: &Path = Path::new("/r/.git/worktrees/held");
    assert!(
        stands_in_the_way(Path::new("/r/.git/worktrees/held/index.lock"), own, common),
        "its own index lock is this command's"
    );
    assert!(
        stands_in_the_way(Path::new("/r/.git/index.lock"), own, common),
        "the shared index is this command's"
    );
    assert!(
        !stands_in_the_way(Path::new("/r/.git/worktrees/other/index.lock"), own, common),
        "a sibling's index lock is not"
    );
}

/// What:
///  A walk of the common Git directory finds no lock inside a linked worktree's registration,
///  and a walk of that worktree's own administrative directory beside the common directory finds its lock
///  and no sibling's.
/// Why:
///  Issue 7028 measured the lock pass opening every registration under `.git/worktrees` on every command
///  that needs a lock,
///  which grows with the count of other worktrees.
///  A command that needs nothing of another worktree reads none of its files,
///  and a command in a linked worktree reads its own registration and no sibling's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(walked([common]).locks).toEqual([commonLock]);
/// expect(walked([firstAdmin, common]).locks).toEqual([commonLock, firstAdminLock]);
/// ```
#[test]
fn a_common_walk_finds_no_linked_worktrees_lock_and_its_own_command_finds_only_its_own() {
    let root: PathBuf = fixture("lock-walk-linked-worktrees");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let git_dir: PathBuf = repo.join(".git");
    // Two linked worktrees made by Git itself, each with its own administrative directory.
    for (branch, destination) in [("topic-one", "../wt-one"), ("topic-two", "../wt-two")] {
        let _made = git(
            repo.as_path(),
            &[
                "worktree",
                "add",
                "--quiet",
                "--no-checkout",
                "--lock",
                "-b",
                branch,
                destination,
            ],
        );
    }
    // The registrations Git made, in name order, so the two worktrees are the ones this control plants locks in.
    let mut admins: Vec<PathBuf> = std::fs::read_dir(git_dir.join(super::LINKED_WORKTREES_FOLDER))
        .expect("the worktrees folder")
        .flatten()
        .map(|entry| return entry.path())
        .collect();
    admins.sort();
    assert_eq!(admins.len(), 2, "Git registered both linked worktrees");
    let first: &PathBuf = &admins[0];
    let second: &PathBuf = &admins[1];
    // A lock in each registration, at a place the old common-directory walk descended into,
    // and one shared lock at the common directory's root.
    let first_lock: PathBuf = first.join("index.lock");
    let second_lock: PathBuf = second.join("index.lock");
    let common_lock: PathBuf = git_dir.join("packed-refs.lock");
    for lock in [&first_lock, &second_lock, &common_lock] {
        std::fs::write(lock.as_path(), b"").expect("a planted lock");
    }
    // The main checkout needs none of the linked worktrees: its walk finds the shared lock and no registration.
    let common: Walked = walked(std::slice::from_ref(&git_dir));
    assert!(
        common.complete,
        "the common walk reached every folder it searched"
    );
    assert_eq!(common.locks, vec![common_lock.clone()]);
    // A command in the first linked worktree walks its own administrative directory beside the common one:
    // its own lock and the shared one, and nothing of the sibling worktree.
    let own: Walked = walked(&[first.clone(), git_dir.clone()]);
    assert!(
        own.complete,
        "the linked worktree's walk reached every folder it searched"
    );
    assert_eq!(own.locks, vec![common_lock, first_lock.clone()]);
    remove(root.as_path());
}

//region The sweep of the records where the walk stopped at its bound

/// What:
///  How many entries the filler folder of the oversized fixture holds:
///  one more than the walk reads,
///  and `usize` is the count type the walk's own bound has.
/// Why:
///  One entry past the bound is the first count the walk stops at,
///  so the filler alone makes the walk stop whatever else the Git directory holds,
///  and no count derived from how many files a Git release writes is typed here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FILLER_ENTRIES = MOST_ENTRIES + 1;
/// ```
const FILLER_ENTRIES: usize = MOST_ENTRIES + 1;

/// What:
///  A birth identity this machine's process table does not give the number it stands beside,
///  written in the platform's own spelling of a birth after its `linux:` prefix.
/// Why:
///  The control's subject is a number given to another process since its record was written,
///  and such a record is one whose birth is not the live process's;
///  a number no process has had and one another process has now judge the same way.
const A_BIRTH_THE_NUMBER_NO_LONGER_HAS: &str = "linux:1";

/// What:
///  How long a helper a control owns waits before it ends by itself,
///  in the seconds `sleep` reads.
/// Why:
///  The helper must be alive while the pass runs and must end only when the control ends it,
///  so its hold outlasts any one pass by a wide margin.
const HELPER_HOLD_SECONDS: &str = "300";

/// What:
///  How long a control waits for a helper it ended to be collected,
///  in seconds.
/// Why:
///  The control's own wait needs a bound,
///  and the collect is immediate once the helper is killed,
///  so this ceiling is the backstop a loaded host needs.
const THE_CEILING_OF_THE_CONTROLS_WAIT: u64 = 30;

/// What:
///  The record of a process that has ended is removed by the pass
///  even where the walk of the fixture's Git directory stopped at its bound.
/// Why:
///  The walk stops at `MOST_ENTRIES`,
///  and the fixture's filler folder is that many entries and one,
///  so the walk cannot reach every folder of a Git directory of this checkout's size (issue 6923).
///  A record folder of 1,756,015 records is no folder the walk descends into any more,
///  because its name is in the walk's skip list beside the object store's,
///  so a filler folder is what keeps this test's walk stopped at its bound.
///  The pass decides what is litter from the records and the locks alone,
///  so a walk that stopped at its bound no longer keeps the folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const record = aRecordOfADeadProcess(gitDirectoryPastMOST_ENTRIES);
/// clearAbandonedLocks([gitDirectory]);
/// expect(existsSync(record)).toBe(false);
/// ```
#[test]
fn a_record_of_a_process_that_ended_is_removed_where_the_walk_stopped_at_its_bound() {
    let root: PathBuf = fixture("record-swept-past-the-bound");
    let repository_root: PathBuf = repository(root.as_path(), "repo");
    let git_dir: PathBuf = repository_root.join(".git");
    // The one folder under `refs` that makes the fixture's walk past its bound, made once here:
    // the walk reads only the Git directory's top level, `refs` below it and `reftable`,
    // so a filler Git writes no lock beside still stops the walk there.
    let filler: PathBuf = git_dir.join("refs/heads/filler");
    std::fs::create_dir_all(filler.as_path()).expect("the filler folder");
    for index in 0..FILLER_ENTRIES {
        let entry: PathBuf = filler.join(format!("entry-{index}"));
        std::fs::write(entry.as_path(), b"").expect("a filler entry");
    }
    // The fixture's own control: this walk stops at its bound here, which is the state the record is about.
    let stopped: Walked = walked(std::slice::from_ref(&git_dir));
    assert!(
        !stopped.complete,
        "the fixture's refs folder holds one entry past MOST_ENTRIES, so this walk cannot see every folder it searches"
    );
    // A helper this control owns, whose birth identity is read while it waits, and which is then ended and collected.
    let mut helper: Child =
        spawn_owned_quiet(Command::new("sleep").arg(HELPER_HOLD_SECONDS)).expect("a helper starts");
    let number: i64 = i64::from(helper.id());
    let identity: String =
        identity_of_process(number).expect("the helper's identity while it waits");
    helper.kill().expect("the helper is ended");
    wait_within(
        helper,
        Duration::from_secs(THE_CEILING_OF_THE_CONTROLS_WAIT),
    )
    .expect("the helper is collected once it ended");
    // The record of the process that has just ended, in the folder this repository's commands write.
    let folder: PathBuf = folder_of(git_dir.as_path());
    std::fs::create_dir_all(folder.as_path()).expect("the folder of records");
    let record: PathBuf = folder.join(format!("{number}.finished"));
    std::fs::write(
        record.as_path(),
        record_text(&[(SELF_KIND, number, identity)]).as_bytes(),
    )
    .expect("the record of a process that ended");
    let outcome: Outcome = clear_abandoned_locks(std::slice::from_ref(&git_dir));
    assert!(
        !record.exists(),
        "the record of a process that ended goes even where the walk stopped at its bound"
    );
    assert!(
        outcome.cleared.is_empty(),
        "the fixture holds no lock, so the pass cleared none"
    );
    remove(root.as_path());
}

/// What:
///  The record of a holder that still runs is never removed,
///  whatever the walk before the sweep saw.
/// Why:
///  A record is the proof a lock's holder is gone,
///  so it stays exactly as long as it can explain a lock;
///  a sweep that removed a live command's record would take away the proof of its own lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const record = aRecordOfARunningHelper();
/// clearAbandonedLocks([gitDirectory]);
/// expect(existsSync(record)).toBe(true);
/// ```
#[test]
fn the_record_of_a_holder_that_still_runs_is_kept() {
    let root: PathBuf = fixture("record-of-a-live-holder");
    let repository_root: PathBuf = repository(root.as_path(), "repo");
    let git_dir: PathBuf = repository_root.join(".git");
    // A helper this control owns and holds alive across the pass, because its record is what the pass must keep.
    let mut helper: Child =
        spawn_owned_quiet(Command::new("sleep").arg(HELPER_HOLD_SECONDS)).expect("a helper starts");
    let number: i64 = i64::from(helper.id());
    let identity: String =
        identity_of_process(number).expect("the helper's identity while it waits");
    let folder: PathBuf = folder_of(git_dir.as_path());
    std::fs::create_dir_all(folder.as_path()).expect("the folder of records");
    let record: PathBuf = folder.join(format!("{number}.live"));
    std::fs::write(
        record.as_path(),
        record_text(&[(SELF_KIND, number, identity)]).as_bytes(),
    )
    .expect("the record of a holder that runs");
    let outcome: Outcome = clear_abandoned_locks(std::slice::from_ref(&git_dir));
    assert!(
        record.exists(),
        "a record of a holder that still runs is kept, whatever the walk before the sweep saw"
    );
    assert!(
        outcome.cleared.is_empty(),
        "the fixture holds no lock, so the pass cleared none"
    );
    assert!(
        helper.try_wait().expect("the helper's status").is_none(),
        "the helper still runs across the pass"
    );
    helper.kill().expect("the helper is ended");
    wait_within(
        helper,
        Duration::from_secs(THE_CEILING_OF_THE_CONTROLS_WAIT),
    )
    .expect("the helper is collected once it ended");
    remove(root.as_path());
}

/// What:
///  A record naming a birth the number no longer has leaves a lock whose PID file names that number standing,
///  and is itself removed once no lock names the number,
///  while the live process with that number keeps running.
/// Why:
///  A number alone proves nothing:
///  the sweep keeps a record a standing lock still needs,
///  and judges the record by its own birth once no lock names the number.
///  A sweep that read the number as gone and the birth as proof would take the record a lock of a dead holder needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const record = aRecordOfANumberGivenToAnotherProcess();
/// expect(clearAbandonedLocks([gitDirectory]).standing).toEqual([lock]);
/// removeFile(lock); expect(clearAbandonedLocks([gitDirectory])); expect(existsSync(record)).toBe(false);
/// ```
#[test]
fn a_record_of_a_number_given_to_another_process_keeps_its_lock_and_goes_once_the_lock_does() {
    let root: PathBuf = fixture("record-of-a-reused-number");
    let repository_root: PathBuf = repository(root.as_path(), "repo");
    let git_dir: PathBuf = repository_root.join(".git");
    // The live process the number was given to after the record was written, which this control owns.
    let mut helper: Child =
        spawn_owned_quiet(Command::new("sleep").arg(HELPER_HOLD_SECONDS)).expect("a helper starts");
    let number: i64 = i64::from(helper.id());
    // The record names that number by a birth it no longer has, so the record's own holder is gone.
    let earlier: String = identity_of_birth(A_BIRTH_THE_NUMBER_NO_LONGER_HAS);
    let folder: PathBuf = folder_of(git_dir.as_path());
    std::fs::create_dir_all(folder.as_path()).expect("the folder of records");
    let record: PathBuf = folder.join(format!("{number}.earlier"));
    std::fs::write(
        record.as_path(),
        record_text(&[(SELF_KIND, number, earlier)]).as_bytes(),
    )
    .expect("the record of a number whose birth has gone");
    // A lock and the PID file a Git killed between them leaves, naming the number a live process has now.
    let lock: PathBuf = git_dir.join("packed-refs.lock");
    std::fs::write(lock.as_path(), b"").expect("a lock");
    let pid_file: PathBuf = pid_file_beside(lock.as_path());
    std::fs::write(pid_file.as_path(), format!("pid {number}\n").as_bytes())
        .expect("the PID file beside it");
    let standing: Outcome = clear_abandoned_locks(std::slice::from_ref(&git_dir));
    assert!(
        lock.exists(),
        "a lock whose PID file names a number a live process has is kept"
    );
    assert!(standing.cleared.is_empty(), "the pass cleared no lock");
    assert!(
        record.exists(),
        "and the record the standing lock names is kept"
    );
    assert!(
        helper.try_wait().expect("the helper's status").is_none(),
        "the process with that number keeps running"
    );
    // The lock goes, and the pass judges the record by the birth it carries.
    std::fs::remove_file(lock.as_path()).expect("the lock this control wrote goes");
    std::fs::remove_file(pid_file.as_path()).expect("the PID file beside it goes");
    let swept: Outcome = clear_abandoned_locks(std::slice::from_ref(&git_dir));
    assert!(
        !record.exists(),
        "a record naming a birth the number no longer has is removed once no lock names the number"
    );
    assert!(
        swept.cleared.is_empty(),
        "the fixture holds no lock now, so the pass cleared none"
    );
    assert!(
        helper.try_wait().expect("the helper's status").is_none(),
        "the process with that number still runs"
    );
    helper.kill().expect("the helper is ended");
    wait_within(
        helper,
        Duration::from_secs(THE_CEILING_OF_THE_CONTROLS_WAIT),
    )
    .expect("the helper is collected once it ended");
    remove(root.as_path());
}

//endregion

/// What:
///  An abandoned `index.lock` of a recorded dead holder is cleared by the optional index lock pass,
///  and an abandoned lock of another name is left to the full pass.
/// Why:
///  `git status` asks only for its optional `index.lock` and goes on when it cannot take it,
///  so its start judges that lock alone without walking every Git directory.
///  A full pass still judges every lock,
///  and an index lock of a living process is never removed by either proof.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = clearAbandonedLocksOfTheOptionalIndexLock(gitDir);
/// expect(outcome.cleared).toHaveLength(1);
/// expect(indexLock).not.toExist();
/// expect(otherLock).toExist();
/// ```
#[test]
fn the_optional_index_lock_pass_clears_only_its_own_dead_lock() {
    let root: PathBuf = fixture("optional-index-lock");
    let repository_root: PathBuf = repository(root.as_path(), "repo");
    let git_dir: PathBuf = repository_root.join(".git");
    // A helper this control owns, whose birth identity is read while it waits, and which is then ended and collected.
    let mut helper: Child =
        spawn_owned_quiet(Command::new("sleep").arg(HELPER_HOLD_SECONDS)).expect("a helper starts");
    let number: i64 = i64::from(helper.id());
    let identity: String =
        identity_of_process(number).expect("the helper's identity while it waits");
    helper.kill().expect("the helper is ended");
    wait_within(
        helper,
        Duration::from_secs(THE_CEILING_OF_THE_CONTROLS_WAIT),
    )
    .expect("the helper is collected once it ended");
    // The record of the process that has just ended, in the folder this repository's commands write.
    let folder: PathBuf = folder_of(git_dir.as_path());
    std::fs::create_dir_all(folder.as_path()).expect("the folder of records");
    let record: PathBuf = folder.join(format!("{number}.finished"));
    std::fs::write(
        record.as_path(),
        record_text(&[(SELF_KIND, number, identity)]).as_bytes(),
    )
    .expect("the record of a process that ended");
    // The index lock this status would meet, with the PID file a killed Git leaves beside it.
    let index_lock: PathBuf = git_dir.join("index.lock");
    std::fs::write(index_lock.as_path(), b"").expect("the index lock");
    std::fs::write(
        pid_file_beside(index_lock.as_path()).as_path(),
        format!("pid {number}\n").as_bytes(),
    )
    .expect("the PID file beside the index lock");
    // Another abandoned lock of the same dead holder, which only the full pass may judge.
    let other_lock: PathBuf = git_dir.join("packed-refs.lock");
    std::fs::write(other_lock.as_path(), b"").expect("another lock");
    std::fs::write(
        pid_file_beside(other_lock.as_path()).as_path(),
        format!("pid {number}\n").as_bytes(),
    )
    .expect("the PID file beside the other lock");
    // The optional pass judges the index lock and leaves every other lock to the full pass.
    let outcome: Outcome = clear_abandoned_locks_of_the_optional_index_lock(git_dir.as_path());
    assert_eq!(
        outcome.cleared.len(),
        1,
        "the optional pass clears its own index lock"
    );
    assert!(!index_lock.exists(), "the dead holder's index lock goes");
    assert!(
        !pid_file_beside(index_lock.as_path()).exists(),
        "the index lock's PID file goes with it"
    );
    assert!(
        other_lock.exists(),
        "the optional pass leaves a lock of another name to the full pass"
    );
    assert!(
        pid_file_beside(other_lock.as_path()).exists(),
        "and leaves that lock's PID file too"
    );
    assert!(
        record.exists(),
        "the record that can explain the other standing lock is not swept by a pass that saw only index.lock"
    );
    remove(root.as_path());
}

/// What:
///  A lock the pass cannot place below the common directory is named.
/// Why:
///  A path this cannot place is the state every lock got before this answer existed,
///  so a lock is named unless the pass knows it is another worktree's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(standsInTheWay('/elsewhere/index.lock', '/r/.git', '/r/.git')).toBe(true);
/// ```
#[test]
fn a_lock_no_worktree_explains_is_named() {
    assert!(
        stands_in_the_way(
            Path::new("/elsewhere/index.lock"),
            Path::new(COMMON),
            Path::new(COMMON)
        ),
        "a lock outside the Git directories is named rather than hidden"
    );
}

/// What:
///  The first copy of a displaced Cargo lock and a real Git lock can both end in `Cargo.lock`.
/// Why:
///  A backup mistaken for a live Git lock restarts every reading of process records at the same names.
///  A reference under the same folder name still needs the normal lock checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(walked([gitDirWithBackupAndRefLock]).locks).toEqual([refLock]);
/// ```
#[test]
fn a_saved_cargo_lock_is_not_a_git_lock_but_a_ref_lock_under_the_same_folder_name_is() {
    use monochromatic_cargo_build_folder_copy::copying_a_build_folder::cargo_lock_names::{
        DISPLACED_DIRECTORY,
        LOCK_FILE,
        copies_directory,
    };

    let root: PathBuf = fixture("git-lock-and-saved-cargo-lock");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let git_dir: PathBuf = repo.join(".git");
    let lock: PathBuf = repo.join(LOCK_FILE);
    let copies: PathBuf = copies_directory(
        git_dir.as_path(),
        crate::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records::hex_of_path(lock.as_path()).as_str(),
    );
    std::fs::create_dir_all(&copies).expect("folder for the displaced lock");
    std::fs::write(copies.join(LOCK_FILE), b"saved bytes").expect("first saved copy");
    let roots: &[PathBuf] = std::slice::from_ref(&git_dir);
    let backups: Walked = walked(roots);
    assert!(backups.complete);
    assert!(
        backups.locks.is_empty(),
        "a saved file blocked cleanup: {:?}",
        backups.locks
    );

    let references = git_dir.join("refs/heads").join(DISPLACED_DIRECTORY);
    std::fs::create_dir_all(&references).expect("the branch folder");
    let reference = references.join(LOCK_FILE);
    std::fs::write(&reference, b"").expect("the Git lock for the Cargo branch");
    assert_eq!(walked(roots).locks, vec![reference]);
    remove(root.as_path());
}

/// What:
///  A branch may contain a folder named like Git or wrapper storage.
/// Why:
///  Real Git accepts those branch names.
///  Skipping folders by spelling alone misses their actual ref locks.
///  Queue records can also end in `.lock`.
///  A record with that suffix still belongs to the queue.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(walked([gitDir]).locks).toEqual([gitDir + '/refs/heads/logs/topic.lock']);
/// ```
#[test]
fn git_storage_names_in_branches_still_have_reference_locks() {
    use crate::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::lock_holder_records::HOLDER_FOLDER;
    use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::WORK_DIRECTORY;
    let root = fixture("git-locks-below-storage-names");
    let git = repository(root.as_path(), "repo").join(".git");
    let mut expected = Vec::new();
    // The storage folders the walk once skipped are only private at the Git directory's root;
    // a branch may carry the same name and its lock still needs proof.
    let storage_names: &[&str] = &["objects", "logs", "rr-cache", HOLDER_FOLDER];
    for storage in storage_names.iter().copied().chain([WORK_DIRECTORY]) {
        let private = git.join(storage);
        let branch = git.join("refs/heads").join(storage);
        for folder in [&private, &branch] {
            std::fs::create_dir_all(folder).expect("a folder with a reserved spelling");
            std::fs::write(folder.join("topic.lock"), b"").expect("a name a lock may take");
        }
        expected.push(branch.join("topic.lock"));
    }
    let mut found = walked(std::slice::from_ref(&git));
    assert!(found.complete);
    found.locks.sort();
    expected.sort();
    assert_eq!(
        found.locks, expected,
        "only the files under refs are Git locks"
    );
    remove(root.as_path());
}

/// Saved files can have a lock's name without being Git locks.
/// A job queue belongs to its worktree even when the walk reaches it from the common directory.
/// Only those exact locations are private.
/// Check identical paths below refs and elsewhere too.
#[test]
fn saved_files_and_linked_worktree_jobs_are_not_git_locks() {
    use crate::saving_copies_of_what_a_command_would_throw_away::keeping_the_copies_and_audit_of_discarded_work::where_discarded_copies_live::SAVED_DIRECTORY;
    use crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::{
        DATA_FOLDER,
        WORKTREE_COPY_RECORD_FOLDER,
    };
    use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::WORK_DIRECTORY;
    let root = fixture("private-copies-and-queued-jobs");
    let git = repository(root.as_path(), "repo").join(".git");
    let mut expected = Vec::new();
    // A lock the walk finds outside `refs` and the Git directory's own top level stands where
    // Git writes no lock a person's command can meet,
    // so the walk reads no folder of `other` either.
    let linked = Path::new(super::LINKED_WORKTREES_FOLDER).join("linked");
    let mut private = vec![
        PathBuf::from(WORKTREE_COPY_RECORD_FOLDER.current),
        PathBuf::from(WORKTREE_COPY_RECORD_FOLDER.earlier),
    ];
    for stored in [SAVED_DIRECTORY, WORK_DIRECTORY] {
        let tail = Path::new(stored)
            .strip_prefix(DATA_FOLDER.current)
            .expect("a data folder");
        for name in [DATA_FOLDER.current, DATA_FOLDER.earlier] {
            let relative = Path::new(name).join(tail);
            if stored == WORK_DIRECTORY {
                private.push(linked.join(&relative));
            }
            private.push(relative);
        }
    }
    for relative in private {
        for parent in [git.clone(), git.join("refs/heads"), git.join("other")] {
            let folder = parent.join(&relative);
            std::fs::create_dir_all(&folder).expect("a folder holding a saved file or a Git lock");
            let lock = folder.join("topic.lock");
            std::fs::write(&lock, b"").expect("a name that ends in .lock");
            if parent == git.join("refs/heads") {
                expected.push(lock);
            }
        }
    }
    let found = walked(std::slice::from_ref(&git));
    assert!(found.complete);
    expected.sort();
    assert_eq!(
        found.locks, expected,
        "only the locks below refs stand where Git writes a lock; private copies, queues and other folders are never searched"
    );
    remove(root.as_path());
}

/// What:
///  A walk finds the locks Git writes beside the files a person's command writes:
///  the Git directory's own top level,
///  every `refs` below it,
///  the reftable backend's list,
///  `info/sparse-checkout`,
///  the sequencer's `todo` and `head`,
///  and the `rebase-merge` and `rebase-apply` state folders,
///  and no lock below a folder Git writes no such lock in.
/// Why:
///  The common Git directory holds the wrapper's own record folders,
///  the hidden drawn copies of worktrees,
///  Git's large-file cache and hundreds of folders of other work,
///  and no lock below any of them can refuse the person's command:
///  Git puts a reference lock beside the reference,
///  `index.lock`,
///  `config.lock`,
///  `shallow.lock`,
///  `HEAD.lock` and `packed-refs.lock` at the top level,
///  beside `MERGE_RR.lock` there,
///  and `logs` holds none;
///  it holds `info/sparse-checkout.lock` while `builtin/sparse-checkout.c` writes the patterns through
///  `dir.c`'s `get_sparse_checkout_filename`,
///  `sequencer/todo.lock` and `sequencer/head.lock` through `sequencer.c`'s `save_todo` and `save_head`,
///  `rebase-merge/*.lock` through `sequencer.c`'s `write_message` and `write_update_refs_state`,
///  and `rebase-apply/patch-merge-index.lock` through `builtin/am.c`'s `fall_back_threeway`
///  and `apply.c`'s `build_fake_ancestor`.
///  A walk that descends the whole common directory therefore pays for folders a command's lock never stands in,
///  and on this repository those were about 560 folders before the first Git program started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(walked([gitDir]).locks).toEqual([gitDir + '/index.lock', gitDir + '/refs/heads/main.lock', gitDir + '/reftable/tables.list.lock', gitDir + '/info/sparse-checkout.lock', gitDir + '/sequencer/todo.lock', gitDir + '/rebase-merge/git-rebase-todo.lock', gitDir + '/rebase-apply/patch-merge-index.lock']);
/// ```
#[test]
fn a_walk_finds_only_the_locks_a_persons_command_can_meet() {
    let root = fixture("walk-only-locks-a-command-can-meet");
    let git = repository(root.as_path(), "repo").join(".git");
    // Every lock a person's command can meet, where Git writes it.
    let mut expected = vec![
        git.join("index.lock"),
        git.join("HEAD.lock"),
        git.join("packed-refs.lock"),
        git.join("config.lock"),
        git.join("shallow.lock"),
        git.join("MERGE_RR.lock"),
        git.join("refs/heads/main.lock"),
        git.join("refs/remotes/origin/main.lock"),
        git.join("refs/worktree/topic.lock"),
        git.join("reftable/tables.list.lock"),
        git.join("info/sparse-checkout.lock"),
        git.join("sequencer/todo.lock"),
        git.join("sequencer/head.lock"),
        git.join("rebase-merge/git-rebase-todo.lock"),
        git.join("rebase-merge/message.lock"),
        git.join("rebase-apply/patch-merge-index.lock"),
    ];
    // A lock-shaped file in each folder a person's Git lock never stands in:
    // the wrapper's record folder and data folder,
    // its hidden drawn copies and scratch,
    // Git's large-file cache and object pack locks,
    // the rerere cache,
    // the logs,
    // another worktree's registration,
    // and any other folder of the common directory.
    let mut elsewhere = vec![
        git.join("cli-git-lock-holders/topic.lock"),
        git.join("monochromatic-git-policy-cli/work/topic.lock"),
        git.join(
            "monochromatic-git-policy-cli-shadow-drawn/worktree-x/drawn-1/refs/heads/topic.lock",
        ),
        git.join("monochromatic-git-policy-cli-scratch/topic.lock"),
        git.join("lfs/cache/locks/refs/heads/topic.lock"),
        git.join("objects/pack/topic.lock"),
        git.join("rr-cache/topic/preimage.lock"),
        git.join("logs/HEAD.lock"),
        git.join("worktrees/other/index.lock"),
        git.join("other/topic.lock"),
    ];
    let mut planted = expected.clone();
    planted.append(&mut elsewhere);
    for lock in &planted {
        std::fs::create_dir_all(lock.parent().expect("the lock's folder"))
            .expect("the lock's folder");
        std::fs::write(lock, b"").expect("a planted lock");
    }
    let found = walked(std::slice::from_ref(&git));
    assert!(found.complete, "the walk reached every folder it searched");
    expected.sort();
    assert_eq!(
        found.locks, expected,
        "only the locks beside the files a person's command writes are found"
    );
    remove(root.as_path());
}
