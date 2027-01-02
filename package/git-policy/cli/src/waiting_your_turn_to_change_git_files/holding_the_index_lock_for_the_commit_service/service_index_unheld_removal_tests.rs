//! Controls for the removal of an `index.lock` that no living record and no live Git using this index holds:
//! the proof the owner named (a complete scan that finds no holder,
//! no usable PID file naming a live maker,
//! no live Git using this index),
//! the cases that must never be removed (a holder in another process,
//! a holder inside this one,
//! a PID file naming a living process,
//! a scan that did not finish,
//! a lock another program put in its place),
//! the words of the journal and of the person,
//! and the acquisition that goes on to land over it.

use super::*;
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::service_index_unheld_removal_proof::{
    Disuse,
    Proof,
    Unheld,
    journal_words,
    kept_for_an_unseen_git_words,
    told_words,
};
use monochromatic_waits_logs_and_checksums::the_proof_that_says_which_process_holds_a_lock::which_namespaces_this_process_stands_in::{
    THE_FIRST_PROCESS_NAMESPACE,
    THE_FIRST_USER_NAMESPACE,
};
use monochromatic_waits_logs_and_checksums::the_proof_that_says_which_process_holds_a_lock::service_index_identity::own_identity;
use monochromatic_waits_logs_and_checksums::the_proof_that_says_which_process_holds_a_lock::lock_holder_records::{
    folder_of,
    identity_of_process,
    record_text,
};
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::the_hold_on_the_index_lock::{
    acquire_on,
    acquire_within,
};
use monochromatic_waits_logs_and_checksums::the_proof_that_says_which_process_holds_a_lock::service_index_marker::marker_text;
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::putting_the_marked_file_in_place_as_the_lock::{
    Platform,
    SYSTEM,
    standing_in_the_first_namespaces_of,
};
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::the_names_of_the_index_lock::{
    Announce,
    LockFailure,
    lock_path_of,
};
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::holder_scan_evidence::Holder;
use crate::waiting_your_turn_to_change_git_files::gathering_the_evidence_about_a_foreign_index_lock::index_lock_evidence_holder_scans::the_bounded_holder_scan_where_only_a_writer_counts;
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::proc_fd_holder_scan::{
    ScanLimit,
    scan_proc_fd_holders_stopping,
};
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use monochromatic_waits_logs_and_checksums::stopping_the_program_at_a_named_step_for_tests::service_fault_hooks_test_support as hooks;
use monochromatic_waits_logs_and_checksums::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::FailureCode;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use crate::the_background_commit_helper::landing_commits::index_reset_support_probe::index_with_extensions;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::query_bounds::FIXTURE_GIT_BOUND;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::{
    FIXTURE_GLOBAL_CONFIG,
    REAL_GIT,
    fixture_git_commands::with_no_account_setting::git as fixture_git,
    fixture_repository_makers::repository,
};
use monochromatic_waits_logs_and_checksums::saving_files_so_a_crash_leaves_no_half_file::file_steps_that_report_why_they_failed::lock_pid_path;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
#[cfg(target_os = "linux")]
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::root_namespace_test_support::in_a_root_namespace;
use std::io::Write;
use std::sync::Mutex;
use std::sync::atomic::{
    AtomicI64,
    AtomicUsize,
    Ordering,
};
use std::time::{
    Duration,
    Instant,
};

/// How long a child this control started is waited for,
/// once it has been killed or once it is a program as short as `true`.
/// Why:
///  `FIXTURE_GIT_BOUND`,
///  the bound the crate gives one child a control waits on,
///  and the measurement that sizes it is the same one:
///  the longest disk stall one `fsync` of a trivial command showed on this host is 4.74 s
///  (`doc/troubleshooting/native-binary-tests-hit-the-shared-bound-under-host-load.md`),
///  so sixty seconds is more than ten times it.
///  A child a `SIGKILL` ended is reaped at once,
///  so only a hang reaches this bound.
const A_CHILD_ENDS_WITHIN: Duration = FIXTURE_GIT_BOUND;

/// What:
///  How many walks of the account's process table the counting scan below made.
/// Why:
///  The platform carries its scan as a plain function,
///  so a control that counts walks has nowhere but a static to keep the count:
///  a closure cannot be handed over as such a function.
///  No other control of this file calls that scan,
///  and the control below stores zero before it starts,
///  so the count it reads is its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let walksMadeByTheCountingScan = 0;
/// ```
static WALKS_MADE: AtomicUsize = AtomicUsize::new(0);

/// What:
///  The number of the process the counting scan reports as the lock's holder,
///  stored by the control that started it.
/// Why:
///  The answer has to name the process that really has the lock open,
///  and a plain function cannot be given that number as an argument.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let theHolderTheControlStarted = 0;
/// ```
static THE_HOLDER: AtomicI64 = AtomicI64::new(0);

fn index_in(name: &str) -> (PathBuf, PathBuf) {
    let root: PathBuf = fixture(name);
    let index: PathBuf = root.join("index");
    std::fs::write(&index, "old index").expect("index");
    return (root, index);
}

/// A namespace question that says this process stands in the computer's first process and user namespaces.
fn in_the_first_namespaces() -> bool {
    return true;
}

/// A namespace question that says this process cannot see every process of the computer.
fn outside_the_first_namespaces() -> bool {
    return false;
}

/// The real platform with its namespace question answered `First`.
fn platform_in_the_first_namespaces() -> Platform<'static> {
    return Platform {
        in_the_first_namespaces,
        ..SYSTEM
    };
}

/// The real platform with its namespace question answered `Another` or `Unreadable`.
fn platform_outside_the_first_namespaces() -> Platform<'static> {
    return Platform {
        in_the_first_namespaces: outside_the_first_namespaces,
        ..SYSTEM
    };
}

/// A fixture process table whose namespace links stand where `processes` and `users` say.
fn process_table_standing(
    name: &str,
    processes: Option<&str>,
    users: Option<&str>,
) -> PathBuf {
    let root: PathBuf = fixture(name);
    let links: PathBuf = root.join("self").join("ns");
    std::fs::create_dir_all(links.as_path()).expect("the namespace folder");
    for (file, target) in [("pid", processes), ("user", users)] {
        if let Some(path) = target {
            std::os::unix::fs::symlink(path, links.join(file)).expect("the namespace link");
        }
    }
    return root;
}

/// A rename that the filesystem refuses because it has no rename that never replaces.
fn rename_refused_here(
    _: &Path,
    _: &Path,
) -> std::io::Result<()> {
    return Err(std::io::Error::from_raw_os_error(libc::EINVAL));
}

/// A hard link that the filesystem refuses.
fn link_refused_here(
    _: &Path,
    _: &Path,
) -> std::io::Result<()> {
    return Err(std::io::Error::from_raw_os_error(libc::EPERM));
}

/// A scan that looked at every process and found no holder.
fn complete_and_empty(
    _lock: &Path,
    _device: u64,
    _inode: u64,
) -> HolderEvidence {
    return HolderEvidence {
        method: "proc-fd",
        holders: Vec::new(),
        partial: Vec::new(),
        unresolvable: Vec::new(),
    };
}

/// A child of this process that has the file at `lock` open for writing as its standard input,
/// and no other descriptor of this process names it.
/// Whoever makes a lock has it open for writing,
/// so this is a writer holder.
fn holder_of(lock: &Path) -> std::process::Child {
    let file: std::fs::File = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(lock)
        .expect("the lock");
    let mut command: std::process::Command = std::process::Command::new("sleep");
    command.arg("120").stdin(std::process::Stdio::from(file));
    let child: std::process::Child = spawn_owned(&mut command).expect("a holder");
    // The command held the parent's copy of the descriptor until here.
    drop(command);
    return child;
}

/// A child of this process that has the file at `lock` open for reading only as its standard input,
/// which is a reader and no holder.
fn reader_of(lock: &Path) -> std::process::Child {
    let file: std::fs::File = std::fs::File::open(lock).expect("the lock");
    let mut command: std::process::Command = std::process::Command::new("sleep");
    command.arg("120").stdin(std::process::Stdio::from(file));
    let child: std::process::Child = spawn_owned(&mut command).expect("a reader");
    drop(command);
    return child;
}

/// Ends a holder started by `holder_of`.
fn release(mut child: std::process::Child) {
    // What: the holder is this control's own child and is reaped by `wait_within` under a ceiling.
    // Why: the `Command` below it is started with `spawn_owned` and not handed whole to a helper because the control writes
    //      a file while that child runs, so a child waited on with no end would hold the control.
    child.kill().expect("the holder ends");
    wait_within(child, A_CHILD_ENDS_WITHIN).expect("reaped");
}

/// The number of a process that has exited and been reaped.
fn dead_pid() -> i64 {
    let child = spawn_owned(&mut std::process::Command::new("true")).expect("a short process");
    let pid: i64 = i64::from(child.id());
    wait_within(child, A_CHILD_ENDS_WITHIN).expect("reaped");
    return pid;
}

/// What:
///  A walk of the account's process table that counts itself,
///  reporting the process the control started as the one holding the lock.
/// Why:
///  The count is the whole subject of the control below,
///  and the answer is a fixture that describes the lock the control made:
///  empty,
///  unmarked,
///  with no PID file beside it,
///  and open in that process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aWalkThatCountsItself(lock, device, inode): LockHolderEvidence { walksMadeByTheCountingScan += 1; return { method: 'proc-fd', holders: [{ pid: theHolderTheControlStarted }], partial: [], unresolvable: [] }; }
/// ```
fn a_walk_that_counts_itself(
    _lock: &Path,
    _device: u64,
    _inode: u64,
) -> HolderEvidence {
    WALKS_MADE.fetch_add(1, Ordering::SeqCst);
    return HolderEvidence {
        method: "proc-fd",
        holders: vec![Holder {
            pid: THE_HOLDER.load(Ordering::SeqCst),
            command: None,
        }],
        partial: Vec::new(),
        unresolvable: Vec::new(),
    };
}

/// What:
///  An empty lock nothing holds,
///  with no PID file beside it,
///  as the one of the incident of 2026-11-07,
/// is removed on a proof that names the file as it was opened:
/// its device,
/// inode and size,
/// and how many processes the scan could not read.
#[test]
fn an_empty_unheld_lock_with_no_pid_file_is_removed_and_the_proof_names_the_file() {
    let (root, index) = index_in("unheld-removed");
    let lock: PathBuf = lock_path_of(&index);
    std::fs::write(&lock, "").expect("empty foreign lock");
    let before: std::fs::Metadata = std::fs::metadata(&lock).expect("lock");
    let outcome: Unheld = remove_if_unowned(&SYSTEM, &index, &complete_and_empty);
    let Unheld::Removed(proof) = outcome else {
        panic!("an unheld lock was not removed: {outcome:?}")
    };
    assert_eq!(
        proof,
        Proof {
            set_aside: proof.set_aside.clone(),
            lock: lock.clone(),
            disuse: Disuse::Unowned,
            gone_pid: None,
            device: before.dev(),
            inode: before.ino(),
            size: before.len(),
            unreadable: 0
        }
    );
    assert!(!lock.exists());
    assert_eq!(proof.set_aside.len(), 1, "the lock was set aside");
    assert!(proof.set_aside[0].exists());
    remove(root.as_path());
}

/// A lock with content is never removed,
/// though nothing holds it that the scan can see:
/// a native `git commit --all` (and `--only`,
/// and one with paths) keeps `index.lock` with the whole index written into it through its editor,
/// with no descriptor open on it and no PID file unless `core.lockfilePid` is on,
/// so a lock with content that nothing holds is what a person's commit in its editor looks like,
/// and removing it would make that commit fail when the editor closes.
/// The control runs real Git:
/// it waits in its editor,
/// the scan finds nothing holding the lock,
/// the removal leaves it,
/// and the commit then succeeds.
#[test]
fn a_lock_with_content_is_never_removed_and_a_real_commit_in_its_editor_is_why() {
    let root: PathBuf = fixture("unheld-real-editor");
    let repo: PathBuf = repository(root.as_path(), "repo");
    std::fs::write(repo.join("a.txt"), "a\n").expect("a");
    fixture_git(repo.as_path(), &["add", "a.txt"]);
    fixture_git(repo.as_path(), &["commit", "--quiet", "--message=a"]);
    std::fs::write(repo.join("a.txt"), "changed\n").expect("change a");
    // The editor gives the commit its message, says it started, and waits (a bounded number of looks) for the control to release it.
    let editor: PathBuf = root.join("editor");
    executable(
        editor.as_path(),
        b"#!/bin/sh\necho message > \"$1\"\ntouch \"$0.started\"\nlooks=0\nwhile [ ! -e \"$0.release\" ] && [ $looks -lt 1200 ]; do sleep 0.05; looks=$((looks + 1)); done\n",
    );
    let mut command: std::process::Command = std::process::Command::new(REAL_GIT);
    command
        .current_dir(&repo)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", FIXTURE_GLOBAL_CONFIG)
        .env("GIT_AUTHOR_NAME", "Fixture")
        .env("GIT_AUTHOR_EMAIL", "fixture@example.invalid")
        .env("GIT_COMMITTER_NAME", "Fixture")
        .env("GIT_COMMITTER_EMAIL", "fixture@example.invalid")
        .env("GIT_EDITOR", &editor)
        .args(["commit", "--all", "--quiet"]);
    let commit: std::process::Child = spawn_owned(&mut command).expect("a real commit");
    let started: PathBuf = root.join("editor.started");
    let give_up: Instant = Instant::now() + Duration::from_secs(60);
    while !started.exists() && Instant::now() < give_up {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(started.exists(), "the real commit never reached its editor");
    let index: PathBuf = repo.join(".git").join("index");
    let lock: PathBuf = lock_path_of(&index);
    let meta: std::fs::Metadata =
        std::fs::metadata(&lock).expect("the editor phase holds the lock");
    assert!(
        meta.len() > 0,
        "the lock of an editor-phase commit holds the index"
    );
    let seen: HolderEvidence =
        the_bounded_holder_scan_where_only_a_writer_counts(&lock, meta.dev(), meta.ino());
    assert!(
        seen.holders.is_empty(),
        "the scan sees a holder the measurement says there is none: {seen:?}"
    );
    let outcome: Unheld = remove_if_unowned(
        &SYSTEM,
        &index,
        &the_bounded_holder_scan_where_only_a_writer_counts,
    );
    std::fs::write(root.join("editor.release"), "").expect("release");
    let status: std::process::ExitStatus =
        wait_within(commit, FIXTURE_GIT_BOUND).expect("the commit ends");
    assert_eq!(outcome, Unheld::Kept);
    assert!(
        status.success(),
        "the commit failed after its lock was judged: {status}"
    );
    assert!(!lock.exists(), "Git released its own lock");
    remove(root.as_path());
}

/// A lock a live process in this namespace has open is never removed:
/// the scan finds it,
/// and the lock stands.
/// A positive control first shows the scan does find that process,
/// so the stay is for that reason and no other.
#[test]
fn a_lock_a_live_process_has_open_is_never_removed() {
    let (root, index) = index_in("unheld-live-holder");
    let lock: PathBuf = lock_path_of(&index);
    std::fs::write(&lock, "").expect("empty foreign lock");
    let holder: std::process::Child = holder_of(&lock);
    let meta: std::fs::Metadata = std::fs::metadata(&lock).expect("lock");
    let seen: HolderEvidence =
        the_bounded_holder_scan_where_only_a_writer_counts(&lock, meta.dev(), meta.ino());
    assert!(
        seen.holders.iter().any(|found| {
            return found.pid == i64::from(holder.id());
        }),
        "the scan does not see the holder: {seen:?}"
    );
    let outcome: Unheld = remove_if_unowned(
        &SYSTEM,
        &index,
        &the_bounded_holder_scan_where_only_a_writer_counts,
    );
    release(holder);
    assert_eq!(outcome, Unheld::Kept);
    assert_eq!(std::fs::read_to_string(&lock).expect("the lock stands"), "");
    remove(root.as_path());
}

/// A lock whose Git lock PID file names a live process is never removed,
/// however empty the scan.
#[test]
fn a_lock_with_a_pid_file_naming_a_live_process_is_never_removed() {
    let (root, index) = index_in("unheld-pid-file-live");
    let lock: PathBuf = lock_path_of(&index);
    std::fs::write(&lock, "").expect("empty foreign lock");
    std::fs::write(
        lock_pid_path(&index),
        format!("pid {}\n", std::process::id()),
    )
    .expect("PID file");
    assert_eq!(
        remove_if_unowned(&SYSTEM, &index, &complete_and_empty),
        Unheld::Kept
    );
    assert_eq!(std::fs::read_to_string(&lock).expect("the lock stands"), "");
    remove(root.as_path());
}

/// A PID file that names nobody,
/// whether it is damaged or names a gone process,
/// does not keep the lock:
/// the lock and the PID file are set aside together.
/// Only a PID file that names a living process keeps the lock.
#[test]
fn a_pid_file_that_names_nobody_does_not_keep_the_lock() {
    for (name, text) in [
        ("malformed", String::from("not a pid line\n")),
        ("gone", format!("pid {}\n", dead_pid())),
    ] {
        let (root, index) = index_in(format!("unowned-pid-file-{name}").as_str());
        let lock: PathBuf = lock_path_of(&index);
        let pid_path: PathBuf = lock_pid_path(&index);
        std::fs::write(&lock, "").expect("empty foreign lock");
        std::fs::write(&pid_path, text).expect("PID file");
        let outcome: Unheld = remove_if_unowned(&SYSTEM, &index, &complete_and_empty);
        assert!(
            matches!(outcome, Unheld::Removed(_)),
            "{name}: a PID file that names nobody does not keep the lock: {outcome:?}"
        );
        assert!(!lock.exists(), "{name}");
        assert!(!pid_path.exists(), "{name}: the PID file is set aside too");
        remove(root.as_path());
    }
}

/// A lock replaced between the scan and the unlink is never removed:
/// the scan was of the file that was opened,
/// and the name now refers to another file whose holders nobody looked for.
#[test]
fn a_lock_replaced_between_the_scan_and_the_unlink_is_never_removed() {
    let (root, index) = index_in("unheld-replaced");
    let lock: PathBuf = lock_path_of(&index);
    std::fs::write(&lock, "").expect("empty foreign lock");
    let (hook_lock, hook_root) = (lock.clone(), root.clone());
    hooks::set(
        "unheld-scanned",
        std::rc::Rc::new(move || {
            // The scanned lock goes and another program's lock takes its name, as Git's own `index.lock` would.
            std::fs::remove_file(&hook_lock).expect("the scanned lock is removed by someone else");
            std::fs::write(hook_root.join("staged-foreign"), "a foreign program's lock")
                .expect("staged");
            std::fs::rename(hook_root.join("staged-foreign"), &hook_lock).expect("placed");
        }),
    );
    assert_eq!(
        remove_if_unowned(&SYSTEM, &index, &complete_and_empty),
        Unheld::Changed
    );
    assert_eq!(
        std::fs::read_to_string(&lock).expect("the other program's lock stands"),
        "a foreign program's lock"
    );
    remove(root.as_path());
}

/// A Git that writes its index into the lock while the scan runs and closes its descriptor is the editor-phase
/// holder this module measured,
/// so the file is judged again after the scan and before the removal:
/// the lock that is no longer empty keeps its name.
/// Why:
///  The emptiness that was read when the file was opened says nothing about the file the unlink then reaches,
///  and a lock judged empty there was a live commit's
///  (cross-vendor review of 2026-11-09,
/// finding 1).
#[test]
fn a_lock_filled_during_the_scan_is_never_removed() {
    let (root, index) = index_in("unheld-filled-during-scan");
    let lock: PathBuf = lock_path_of(&index);
    std::fs::write(&lock, "").expect("empty foreign lock");
    let hook_lock: PathBuf = lock.clone();
    hooks::set(
        "unheld-scanned",
        std::rc::Rc::new(move || {
            // A native Git writes the whole index into its lock and closes the descriptor, as its editor phase does.
            std::fs::write(&hook_lock, "DIRC".repeat(48)).expect("the index written into the lock");
        }),
    );
    let outcome: Unheld = remove_if_unowned(&SYSTEM, &index, &complete_and_empty);
    hooks::clear();
    assert_eq!(
        outcome,
        Unheld::Kept,
        "a lock a Git filled after the scan was removed"
    );
    assert!(lock.exists(), "a live commit's lock was unlinked");
    remove(root.as_path());
}

/// What:
///  An unrelated memory file of this process does not stop the removal of an abandoned lock.
/// Why:
///  A descriptor of this process on a file no repository could hold is skipped by the count,
///  and the count decides whether the lock may be removed at all.
///  A memory file's link is `/memfd:<name> (deleted)`,
/// with the leading slash the kernel writes:
///  a test for `memfd:` alone missed it,
///  the count became unknown,
///  and an abandoned lock stayed while a capture was open
///  (cross-vendor review of 2026-11-09,
/// finding 4).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const capture = memfdCreate('capture'); expect(removeIfUnowned(SYSTEM, index, completeAndEmpty)).toEqual({ kind: 'removed' });
/// ```
#[test]
#[cfg(target_os = "linux")]
fn a_memory_file_of_this_process_does_not_keep_an_abandoned_lock() {
    let (root, index) = index_in("unheld-memfd");
    let lock: PathBuf = lock_path_of(&index);
    std::fs::write(&lock, "").expect("empty foreign lock");
    let name: std::ffi::CString = std::ffi::CString::new("capture").expect("a name");
    // SAFETY: `memfd_create` takes a name that outlives the call and a flag word of zero, and returns a descriptor this
    //  control keeps open until the memory file is dropped.
    let descriptor: std::os::fd::RawFd = unsafe { libc::memfd_create(name.as_ptr(), 0) };
    assert!(
        descriptor >= 0,
        "a memory file: {}",
        std::io::Error::last_os_error()
    );
    // SAFETY: the descriptor came from `memfd_create` and is owned by this control alone.
    let capture: std::fs::File =
        unsafe { <std::fs::File as std::os::fd::FromRawFd>::from_raw_fd(descriptor) };
    let link: PathBuf = PathBuf::from(format!("/proc/self/fd/{descriptor}"));
    let named: PathBuf = std::fs::read_link(link.as_path()).expect("the memory file's link");
    assert!(
        named.to_string_lossy().starts_with("/memfd:"),
        "the link names a memory file: {}",
        named.display()
    );
    let outcome: Unheld = remove_if_unowned(&SYSTEM, &index, &complete_and_empty);
    drop(capture);
    assert!(
        matches!(outcome, Unheld::Removed(_)),
        "a memory file of this process kept an abandoned lock: {outcome:?}"
    );
    assert!(!lock.exists());
    remove(root.as_path());
}

/// A lock that is gone asks for another placement,
/// not for a wait.
#[test]
fn a_lock_that_is_gone_asks_for_another_placement() {
    let (root, index) = index_in("unheld-gone");
    assert_eq!(
        remove_if_unowned(&SYSTEM, &index, &complete_and_empty),
        Unheld::Changed
    );
    remove(root.as_path());
}

/// A scan that did not look at every process proves nothing:
/// one cut at its time bound,
/// and one that could not list the processes at all,
/// leave the lock.
/// A process whose descriptors were refused is an unseen process the owner accepted as the limit,
/// so it is counted in the proof and does not stop the removal.
/// The scan's own wording is used,
/// so the classification follows what the scan really says.
#[test]
fn only_a_scan_that_finished_may_prove_a_lock_unheld() {
    let proc: PathBuf = fixture("unheld-fake-proc");
    std::fs::create_dir_all(proc.join("9")).expect("a process");
    let cut = |_lock: &Path, device: u64, inode: u64| {
        return scan_proc_fd_holders_stopping(
            &proc,
            device,
            inode,
            0,
            monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::process_use_targets_and_answers::WhoCountsAsHolder::OnlyAWriterOfALock,
            ScanLimit {
                deadline: None,
                processes: Some(0),
            },
        );
    };
    let missing_proc: PathBuf = proc.join("no-such-proc-root");
    let unlistable = |_lock: &Path, device: u64, inode: u64| {
        return scan_proc_fd_holders_stopping(
            &missing_proc,
            device,
            inode,
            0,
            monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::process_use_targets_and_answers::WhoCountsAsHolder::OnlyAWriterOfALock,
            ScanLimit::default(),
        );
    };
    // The process 9 has a descriptor directory that is not a directory, which the scan reports as that process's descriptors being unreadable.
    std::fs::write(proc.join("9").join("fd"), "").expect("descriptors that cannot be listed");
    let refused = |_lock: &Path, device: u64, inode: u64| {
        return scan_proc_fd_holders_stopping(
            &proc,
            device,
            inode,
            0,
            monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::process_use_targets_and_answers::WhoCountsAsHolder::OnlyAWriterOfALock,
            ScanLimit::default(),
        );
    };
    for (name, scan, removed) in [
        (
            "cut at its bound",
            &cut as &dyn Fn(&Path, u64, u64) -> HolderEvidence,
            false,
        ),
        (
            "no process list",
            &unlistable as &dyn Fn(&Path, u64, u64) -> HolderEvidence,
            false,
        ),
        (
            "one process refused",
            &refused as &dyn Fn(&Path, u64, u64) -> HolderEvidence,
            true,
        ),
    ] {
        let (root, index) = index_in(format!("unheld-scan-{}", name.replace(' ', "-")).as_str());
        let lock: PathBuf = lock_path_of(&index);
        std::fs::write(&lock, "").expect("empty foreign lock");
        let outcome: Unheld = remove_if_unowned(&SYSTEM, &index, scan);
        match (removed, outcome) {
            (true, Unheld::Removed(proof)) => assert_eq!(proof.unreadable, 1, "{name}"),
            (false, Unheld::Kept) => assert!(lock.exists(), "{name}"),
            (_, other) => panic!("{name}: {other:?}"),
        }
        remove(root.as_path());
    }
    remove(proc.as_path());
}

/// A lock this process itself holds open for writing (another landing of the service,
/// placing a lock on a file system that makes no file whole) is never removed,
/// though the scan leaves this process out;
/// it is removable once that descriptor is closed.
#[test]
fn a_lock_a_thread_of_this_process_holds_open_is_never_removed() {
    let (root, index) = index_in("unheld-own-descriptor");
    let lock: PathBuf = lock_path_of(&index);
    std::fs::write(&lock, "").expect("empty foreign lock");
    let held: std::fs::File = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(&lock)
        .expect("another thread's descriptor");
    assert_eq!(
        remove_if_unowned(&SYSTEM, &index, &complete_and_empty),
        Unheld::Kept
    );
    assert!(lock.exists());
    drop(held);
    assert!(
        matches!(
            remove_if_unowned(&SYSTEM, &index, &complete_and_empty),
            Unheld::Removed(_)
        ),
        "closing the descriptor makes it removable"
    );
    remove(root.as_path());
}

/// A lock the service itself marked is judged by the stale-lock removal,
/// never here,
/// whoever holds it.
#[test]
fn a_lock_with_the_services_marker_is_not_judged_here() {
    let (root, index) = index_in("unheld-marked");
    let lock: PathBuf = lock_path_of(&index);
    std::fs::write(&lock, marker_text(7, &own_identity).expect("an identity"))
        .expect("a marked lock");
    assert_eq!(
        remove_if_unowned(&SYSTEM, &index, &complete_and_empty),
        Unheld::Kept
    );
    assert!(lock.exists());
    remove(root.as_path());
}

/// A link named `index.lock` is left where it is and what it points at is never touched:
/// the lock is opened without following links.
#[test]
fn a_link_named_as_the_lock_is_left_and_its_target_is_untouched() {
    let (root, index) = index_in("unheld-link");
    let lock: PathBuf = lock_path_of(&index);
    let target: PathBuf = root.join("target");
    std::fs::write(&target, "the person's file").expect("target");
    std::os::unix::fs::symlink(&target, &lock).expect("link");
    assert_eq!(
        remove_if_unowned(&SYSTEM, &index, &complete_and_empty),
        Unheld::Kept
    );
    assert!(
        std::fs::symlink_metadata(&lock)
            .expect("the link stands")
            .file_type()
            .is_symlink()
    );
    assert_eq!(
        std::fs::read_to_string(&target).expect("target"),
        "the person's file"
    );
    remove(root.as_path());
}

/// The journal's line names every part of the proof,
/// and the person's words add what the scan cannot see and what to do about it.
#[test]
fn the_journal_and_the_person_are_given_the_proof_and_its_limit() {
    let proof: Proof = Proof {
        lock: PathBuf::from("/repo/.git/index.lock"),
        disuse: Disuse::Unowned,
        gone_pid: None,
        device: 2049,
        inode: 9183,
        size: 0,
        unreadable: 3,
        set_aside: vec![PathBuf::from(
            "/repo/.git/monochromatic-git-policy-cli/discarded/2026-12-25T19-55-16/index.lock-inode-9183",
        )],
    };
    let journal: String = journal_words(&proof);
    for part in [
        "/repo/.git/index.lock",
        "device 2049",
        "inode 9183",
        "0 bytes",
        "no Git lock PID file",
        "unreadable processes: 3",
    ] {
        assert!(journal.contains(part), "{part}: {journal}");
    }
    let told: String = told_words(&proof);
    for part in [
        "/repo/.git/index.lock",
        "removed the empty index lock",
        "another user namespace",
        "run its command again",
    ] {
        assert!(told.contains(part), "{part}: {told}");
    }
    assert!(told.ends_with('\n'));
}

/// What:
///  The acquisition that meets an unheld lock removes it on its first look,
///  takes its own lock instead of waiting a notice interval,
///  and tells the person what was removed.
/// Why:
///   The first look is what the removal is decided at,
/// and a wait for a lock is what the person hears while there is one;
/// so the removal being the only line,
/// and the first line,
/// is the event this control means.
/// A clock cannot say it:
/// on 2026-11-09 this control failed alone at 11 to 40 s against its own 8 s bound while the host's scan of 1,253
/// processes was cut at its budget,
/// which the removal cannot act on,
/// and the acquisition then waited a notice interval for a lock nothing held.
/// The scan is the platform's,
/// so the control gives it a scan that finished and found no holder,
/// and the host's process table stops deciding what this controls.
#[test]
fn a_landing_over_an_unheld_lock_removes_it_and_goes_on() {
    let (root, index) = index_in("unheld-acquire");
    std::fs::write(lock_path_of(&index), "").expect("empty foreign lock");
    let heard: Mutex<Vec<Announce>> = Mutex::new(Vec::new());
    let unheld: Platform = Platform {
        scan: complete_and_empty,
        ..SYSTEM
    };
    let lock = acquire_on(&unheld, &index, 3, &|note| {
        heard.lock().expect("lock").push(note);
    })
    .expect("taken over the unheld lock");
    let said: Vec<Announce> = heard.lock().expect("lock").clone();
    assert_eq!(
        said.len(),
        1,
        "the person hears the removal and no wait for a lock nothing holds: {said:?}"
    );
    assert!(
        matches!(&said[0], Announce::Waiting(text) if text.contains("removed") && text.contains("index.lock")),
        "the first line is the removal: {said:?}"
    );
    assert!(
        std::fs::read_to_string(lock_path_of(&index))
            .expect("the service's lock")
            .starts_with("cli-git-service ")
    );
    drop(lock);
    remove(root.as_path());
}

/// The acquisition never removes a lock a live process holds:
/// it waits to its ceiling,
/// is refused,
/// and the lock stands as it was.
#[test]
fn a_landing_never_removes_a_lock_a_live_process_holds() {
    let (root, index) = index_in("unheld-acquire-held");
    let lock: PathBuf = lock_path_of(&index);
    std::fs::write(&lock, "").expect("empty foreign lock");
    let holder: std::process::Child = holder_of(&lock);
    let refused: Result<_, LockFailure> =
        acquire_within(&SYSTEM, &index, 4, Duration::from_millis(1500), &|_| {});
    release(holder);
    assert_eq!(refused.expect_err("refused").code, FailureCode::IndexInUse);
    assert_eq!(std::fs::read_to_string(&lock).expect("the lock stands"), "");
    remove(root.as_path());
}

/// What:
///  One look at a lock that is empty,
///  carries no marker of the service,
///  has no Git lock PID file beside it,
///  and is open in a process this control started:
///  it walks the account's process table once,
///  because the removal decides on that walk,
///  and the line naming the holder is written from the same walk.
/// Why:
///  Both readings asked the same question of the same host,
///  and each walked every readable process of the account,
///  so one look paid two walks of 313 to 398 ms over about 1,000 processes
///  (measured on 2026-11-07,
///  `index_lock_holders.rs`).
///  The count is read at the first line the person is told,
///  so it counts the walks of one look and not of the whole wait,
///  and no clock is read for it.
///  The scan is a fixture answer that names the process this control started,
///  so the lock's state is the one that answer describes
///  and the host's own process table decides nothing here.
#[test]
fn one_look_at_a_held_lock_walks_the_process_table_once() {
    let (root, index) = index_in("unheld-one-walk");
    let lock: PathBuf = lock_path_of(&index);
    std::fs::write(&lock, "").expect("empty foreign lock");
    let holder: std::process::Child = holder_of(&lock);
    let holder_pid: i64 = i64::from(holder.id());
    THE_HOLDER.store(holder_pid, Ordering::SeqCst);
    WALKS_MADE.store(0, Ordering::SeqCst);
    let platform: Platform = Platform {
        scan: a_walk_that_counts_itself,
        ..SYSTEM
    };
    let lines_and_walks: Mutex<Vec<(String, usize)>> = Mutex::new(Vec::new());
    let refused: Result<_, LockFailure> =
        acquire_within(&platform, &index, 6, Duration::from_millis(1500), &|note| {
            if let Announce::Waiting(text) = note {
                lines_and_walks
                    .lock()
                    .expect("lock")
                    .push((text, WALKS_MADE.load(Ordering::SeqCst)));
            }
        });
    let heard: Vec<(String, usize)> = lines_and_walks.lock().expect("lock").clone();
    release(holder);
    assert_eq!(
        refused
            .expect_err("the process that has the lock open never lets go")
            .code,
        FailureCode::IndexInUse
    );
    let (first_line, walks_behind_it) = heard
        .first()
        .expect("the person is told which process holds the lock")
        .clone();
    assert!(
        first_line.contains(format!("PID {holder_pid}").as_str())
            && first_line.contains("index.lock"),
        "the first line names the process the walk saw holding the empty, unmarked lock: {first_line}"
    );
    assert_eq!(
        walks_behind_it, 1,
        "one look at a held lock walks the account's process table once, and the walks of each line are {heard:?}"
    );
    remove(root.as_path());
}

/// The acquisition never removes a lock whose PID file names a live process.
#[test]
fn a_landing_never_removes_a_lock_whose_pid_file_names_a_live_process() {
    let (root, index) = index_in("unheld-acquire-pid-file");
    let lock: PathBuf = lock_path_of(&index);
    std::fs::write(&lock, "").expect("empty foreign lock");
    std::fs::write(
        lock_pid_path(&index),
        format!("pid {}\n", std::process::id()),
    )
    .expect("PID file");
    let refused: Result<_, LockFailure> =
        acquire_within(&SYSTEM, &index, 5, Duration::from_millis(1500), &|_| {});
    assert_eq!(refused.expect_err("refused").code, FailureCode::IndexInUse);
    assert_eq!(std::fs::read_to_string(&lock).expect("the lock stands"), "");
    remove(root.as_path());
}

/// A descriptor whose record names the lock and which the scan could not identify
/// (a file system whose attributes are not in memory,
/// or a process the scan may not look into) is not a scan that proved anything:
/// the lock stays.
#[test]
fn a_descriptor_the_scan_could_not_identify_keeps_the_lock() {
    let (root, index) = index_in("unheld-unresolvable");
    let lock: PathBuf = lock_path_of(&index);
    std::fs::write(&lock, "").expect("empty foreign lock");
    let refused = |_lock: &Path, _device: u64, _inode: u64| {
        return HolderEvidence {
            method: "proc-fd",
            holders: Vec::new(),
            partial: Vec::new(),
            unresolvable: vec![String::from(
                "PID 4242 fd 3: its mount is a `fuse` file system, whose attributes are not in the memory of this kernel, so the file is not read",
            )],
        };
    };
    assert_eq!(remove_if_unowned(&SYSTEM, &index, &refused), Unheld::Kept);
    assert!(lock.exists());
    remove(root.as_path());
}

/// The removal reads this process's own descriptors through the reader that asks the kernel about the open file itself:
/// `std::fs::metadata` on every `/proc/self/fd` entry asks each file system for its own attributes,
/// and one that has stopped waits there as it waits on a path walk
/// (cross-vendor review of 2026-11-09,
/// finding 2),
/// while the walk a mount type cannot vouch for is refused altogether,
/// which on a container's overlay filesystem makes the count unknown for every descriptor
/// (`open_file_of_a_descriptor.rs`,
/// `opened_file_of_our_own`).
#[test]
fn this_processes_descriptors_are_read_through_the_reader_that_walks_no_path() {
    let source: &str = include_str!("own_descriptors_that_write_the_lock.rs");
    assert!(
        !source.contains("fs::metadata("),
        "no descriptor of this process is read with `metadata`"
    );
    assert!(
        source.contains("opened_file_of_our_own("),
        "the reader that asks the kernel about the open file is what reads them"
    );
    assert!(
        !source.contains("open_file_of_a_descriptor::opened_file_of("),
        "no descriptor of this process is read through the path of its link"
    );
}

/// A descriptor of this process that is no file of a repository at all
/// (a pipe,
/// a socket,
/// an anonymous inode,
/// a device,
/// a file under `/proc`) cannot name the lock,
/// so it does not make the count unknown either:
/// the removal would never act if it did.
#[test]
fn a_pipe_or_a_device_of_this_process_does_not_make_the_count_unknown() {
    /// The device of a lock this host cannot have.
    const NOWHERE: u64 = 0;
    assert_eq!(
        own_descriptors_of(NOWHERE, NOWHERE),
        0,
        "the counts of this process's pipes and devices name no lock, and are not unknown"
    );
}

/// What:
///  An empty lock whose Git lock PID file names a number this process table does not have is removed by the
///  removal a merge makes,
///  and the same lock with a PID file naming a process this table has is left where it is.
/// Why:
///  A merge that waited on the first kind used to refuse after twenty rounds with advice that could not work,
/// so the merge clears it on this proof
/// (`doc/planning/cli-git-merge-and-repair-route-findings-on-main.md`,
/// finding 3):
/// the same body the service's removal uses,
/// with the PID file of a process this table does not have as its evidence of disuse instead of no PID file at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writePidFile(index, deadPid()); expect(removeIfTheOwnerIsGone(SYSTEM, index, completeAndEmpty)).toEqual({ kind: 'removed' }); writePidFile(index, process.pid); expect(removeIfTheOwnerIsGone(...)).toEqual({ kind: 'kept' });
/// ```
#[test]
fn a_lock_a_process_this_table_does_not_have_left_is_removed_and_one_a_live_process_left_is_kept() {
    let (root, index) = index_in("unheld-gone-owner");
    let lock: PathBuf = lock_path_of(&index);
    let pid_file: PathBuf = lock_pid_path(&index);
    std::fs::write(&lock, "").expect("the killed Git's lock");
    std::fs::write(pid_file.as_path(), format!("pid {}\n", dead_pid()))
        .expect("the PID file of a process that is gone");
    let outcome: Unheld = remove_if_unowned(&SYSTEM, &index, &complete_and_empty);
    assert!(
        matches!(outcome, Unheld::Removed(_)),
        "a lock a process this table does not have left is removed: {outcome:?}"
    );
    assert!(!lock.exists());
    // The same again, with a PID file naming a process this table has: nothing proves it is done with the index.
    std::fs::write(&lock, "").expect("a live Git's lock");
    std::fs::write(pid_file.as_path(), format!("pid {}\n", std::process::id()))
        .expect("the PID file of this process, which runs");
    assert_eq!(
        remove_if_unowned(&SYSTEM, &index, &complete_and_empty),
        Unheld::Kept
    );
    assert!(lock.exists(), "a live owner's lock is left where it is");
    remove(root.as_path());
}

/// A lock holding a whole index,
/// a lock carrying the service's marker,
/// and a lock a scan saw a holder of are all left where they are,
/// whatever the PID file says:
/// only an empty lock or one holding no whole index that nothing stands behind is removed.
#[test]
fn a_killed_processes_lock_is_kept_when_anything_may_still_use_it() {
    let (root, index) = index_in("unheld-gone-owner-kept");
    let lock: PathBuf = lock_path_of(&index);
    let pid_file: PathBuf = lock_pid_path(&index);
    std::fs::write(pid_file.as_path(), format!("pid {}\n", dead_pid()))
        .expect("the PID file of a process that is gone");
    // A Git's editor-phase lock holds the whole index; removing it would make that commit fail when the editor closes.
    let whole: Vec<u8> = index_with_extensions("unheld-gone-owner-index", "2");
    std::fs::write(&lock, whole).expect("a lock with the whole index");
    assert_eq!(
        remove_if_unowned(&SYSTEM, &index, &complete_and_empty),
        Unheld::Kept
    );
    assert!(lock.exists(), "a lock with content is never removed");
    // The service's own marker is the service's to judge, not a merge's.
    std::fs::write(
        &lock,
        marker_text(1, &own_identity).expect("the marker's text"),
    )
    .expect("the service's marker");
    assert_eq!(
        remove_if_unowned(&SYSTEM, &index, &complete_and_empty),
        Unheld::Kept
    );
    assert!(
        lock.exists(),
        "the service's lock is not a merge's to remove"
    );
    // A process that has the lock open is a holder, whatever the PID file says.
    std::fs::write(&lock, "").expect("an empty lock");
    let child: std::process::Child = holder_of(&lock);
    let scanned = |_lock: &Path, _device: u64, _inode: u64| -> HolderEvidence {
        return HolderEvidence {
            method: "proc-fd",
            holders: vec![Holder {
                pid: i64::from(child.id()),
                command: None,
            }],
            partial: Vec::new(),
            unresolvable: Vec::new(),
        };
    };
    assert_eq!(remove_if_unowned(&SYSTEM, &index, &scanned), Unheld::Kept);
    assert!(lock.exists(), "a held lock is never removed");
    release(child);
    remove(root.as_path());
}

/// What:
///  The journal line and the person's line of a removal that acted on a PID file say so,
///  and never claim there was no PID file.
/// Why:
///  The two removals act on different evidence,
/// and the words of the first were reused by the second,
/// so a removal
///  that acted on a PID file recorded the opposite.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const proof = removed(removeIfTheOwnerIsGone(index)); expect(journalWords(proof)).toMatch(/PID .* does not have/); expect(journalWords(proof)).not.toMatch(/no Git lock PID file/);
/// ```
#[test]
fn the_words_of_a_removal_that_acted_on_a_pid_file_name_the_evidence_it_acted_on() {
    let (root, index) = index_in("unheld-gone-owner-words");
    let lock: PathBuf = lock_path_of(&index);
    let pid: i64 = dead_pid();
    std::fs::write(&lock, "").expect("the killed Git's lock");
    std::fs::write(lock_pid_path(&index), format!("pid {pid}\n"))
        .expect("the PID file of a process that is gone");
    let Unheld::Removed(proof) = remove_if_unowned(&SYSTEM, &index, &complete_and_empty) else {
        panic!("a lock a process this table does not have left is removed");
    };
    assert_eq!(proof.disuse, Disuse::Unowned);
    assert_eq!(proof.gone_pid, Some(pid));
    let journal: String = journal_words(&proof);
    let told: String = told_words(&proof);
    assert!(
        journal.contains(format!("{pid}").as_str()),
        "the process is named: {journal}"
    );
    assert!(
        journal.contains("which this process table does not have"),
        "the number is said for what it is: {journal}"
    );
    assert!(
        !journal.contains("there is no Git lock PID file"),
        "it does not claim there was none: {journal}"
    );
    assert!(
        !told.contains("no Git lock PID file stood beside it"),
        "the person is told what was judged: {told}"
    );
    assert!(
        told.contains(format!("{pid}").as_str()),
        "the process is named: {told}"
    );
    remove(root.as_path());
}

/// What:
///  The state of issue 7289 exactly:
///  an empty index lock,
///  no living process holding it,
///  and an older `index~pid.lock` of a process that no longer exists.
/// Why:
///  An older PID file belongs to an earlier holder and is not a sign of this lock's maker;
///  the lock is set aside,
///  and the leftover PID file goes with it.
#[test]
fn an_empty_lock_beside_an_older_dead_pid_file_is_set_aside_with_it() {
    let (root, index) = index_in("unowned-older-pid-file");
    let lock: PathBuf = lock_path_of(&index);
    let pid_path: PathBuf = lock_pid_path(&index);
    std::fs::write(pid_path.as_path(), format!("pid {}\n", dead_pid())).expect("an old PID file");
    std::thread::sleep(Duration::from_millis(30));
    std::fs::write(&lock, "").expect("the empty lock");
    let outcome: Unheld = remove_if_unowned(&SYSTEM, &index, &complete_and_empty);
    let Unheld::Removed(proof) = outcome else {
        panic!("the dead lock with an older dead PID file must be set aside: {outcome:?}")
    };
    assert_eq!(proof.disuse, Disuse::Unowned);
    assert!(!lock.exists());
    assert!(!pid_path.exists(), "the dead leftover PID file goes too");
    assert_eq!(proof.set_aside.len(), 2);
    assert!(proof.set_aside.iter().all(|p| return p.exists()));
    let told: String = told_words(&proof);
    assert!(told.contains("set aside at"), "{told}");
    remove(root.as_path());
}

/// A lock a stopped writer holds open is never touched.
#[test]
#[cfg(unix)]
fn a_stopped_process_holding_the_lock_open_keeps_it() {
    let (root, index) = index_in("unowned-stopped-holder");
    let lock: PathBuf = lock_path_of(&index);
    std::fs::write(&lock, "").expect("empty lock");
    let holder: std::process::Child = holder_of(&lock);
    // SAFETY: the signal goes to the child this control started, named by the number spawn returned.
    let _stopped = unsafe { libc::kill(holder.id() as i32, libc::SIGSTOP) };
    let outcome: Unheld = remove_if_unowned(
        &SYSTEM,
        &index,
        &the_bounded_holder_scan_where_only_a_writer_counts,
    );
    // SAFETY: the same child, resumed before it is killed and reaped.
    let _continued = unsafe { libc::kill(holder.id() as i32, libc::SIGCONT) };
    release(holder);
    assert_eq!(outcome, Unheld::Kept);
    assert!(lock.exists());
    remove(root.as_path());
}

/// A stopped reader of the lock does not keep it:
/// a descriptor opened for reading alone is no holder,
/// and the lock is set aside while the reader still has it open.
#[test]
#[cfg(unix)]
fn a_stopped_reader_of_the_lock_does_not_keep_it() {
    let (root, index) = index_in("unowned-stopped-reader");
    let lock: PathBuf = lock_path_of(&index);
    std::fs::write(&lock, "").expect("empty lock");
    let reader: std::process::Child = reader_of(&lock);
    // SAFETY: the signal goes to the child this control started, named by the number spawn returned.
    let _stopped = unsafe { libc::kill(reader.id() as i32, libc::SIGSTOP) };
    let outcome: Unheld = remove_if_unowned(
        &SYSTEM,
        &index,
        &the_bounded_holder_scan_where_only_a_writer_counts,
    );
    // SAFETY: the same child, resumed before it is killed and reaped.
    let _continued = unsafe { libc::kill(reader.id() as i32, libc::SIGCONT) };
    release(reader);
    assert!(
        matches!(outcome, Unheld::Removed(_)),
        "a reader does not keep the lock: {outcome:?}"
    );
    assert!(!lock.exists());
    remove(root.as_path());
}

/// A PID file whose number another process has now does not prove the lock's owner alive.
#[test]
fn a_pid_file_naming_a_number_reused_after_the_lock_does_not_keep_the_lock() {
    let (root, index) = index_in("unowned-reused-number");
    let lock: PathBuf = lock_path_of(&index);
    let pid_path: PathBuf = lock_pid_path(&index);
    std::fs::write(&lock, "").expect("empty lock");
    std::thread::sleep(Duration::from_millis(30));
    let mut child: std::process::Child =
        spawn_owned(std::process::Command::new("sleep").arg("120")).expect("a later process");
    std::fs::write(pid_path.as_path(), format!("pid {}\n", child.id())).expect("a PID file");
    let outcome: Unheld = remove_if_unowned(&SYSTEM, &index, &complete_and_empty);
    child.kill().expect("ends");
    let _ = wait_within(child, A_CHILD_ENDS_WITHIN);
    assert!(matches!(outcome, Unheld::Removed(_)), "{outcome:?}");
    assert!(!lock.exists());
    remove(root.as_path());
}

/// Two commands that find the same dead lock at once cannot both remove it:
/// neither judge keeps the lock for the other's read-only descriptor's sake,
/// one rename decides it,
/// the other finds the name gone and answers changed.
#[test]
fn two_removals_of_one_dead_lock_at_once_set_aside_one_file_once() {
    let (root, index) = index_in("unowned-two-at-once");
    let lock: PathBuf = lock_path_of(&index);
    std::fs::write(&lock, "").expect("empty lock");
    let first: PathBuf = index.clone();
    let second: PathBuf = index.clone();
    let one =
        std::thread::spawn(move || return remove_if_unowned(&SYSTEM, &first, &complete_and_empty));
    let two =
        std::thread::spawn(move || return remove_if_unowned(&SYSTEM, &second, &complete_and_empty));
    let a: Unheld = one.join().expect("thread one");
    let b: Unheld = two.join().expect("thread two");
    let removed: usize = [&a, &b]
        .iter()
        .filter(|o| matches!(o, Unheld::Removed(_)))
        .count();
    let changed: usize = [&a, &b]
        .iter()
        .filter(|o| matches!(o, Unheld::Changed))
        .count();
    assert_eq!(removed, 1, "one removal: {a:?} and {b:?}");
    assert_eq!(
        changed, 1,
        "the second finds the name gone: {a:?} and {b:?}"
    );
    assert!(!lock.exists());
    remove(root.as_path());
}

/// Two processes that find one dead lock at once,
/// both held at the point after the scan,
/// remove it once and answer one removed,
/// the other changed.
/// Why:
///  Both judges pass the last look while the other has not moved the file yet;
/// holding both after the scan makes that certain.
///  The one rename stays the deciding step,
/// and a new lock that took the name between them is put back and stays.
#[test]
fn two_processes_that_judge_one_dead_lock_at_once_remove_it_once() {
    if std::env::var_os("UNHELD_WHO").is_some() {
        judge_one_dead_lock_at_once_in_this_process();
        return;
    }
    let (root, index) = index_in("unowned-two-processes");
    let lock: PathBuf = lock_path_of(&index);
    std::fs::write(&lock, "").expect("empty lock");
    let barrier: PathBuf = root.join("barrier");
    std::fs::create_dir(barrier.as_path()).expect("barrier folder");
    let path: String = format!(
        "{}::two_processes_that_judge_one_dead_lock_at_once_remove_it_once",
        module_path!()
            .split_once("::")
            .map_or(module_path!(), |(_, rest)| return rest)
    );
    let mut threads: Vec<std::thread::JoinHandle<()>> = Vec::new();
    for who in ["one", "two"] {
        let index_for_child: PathBuf = index.clone();
        let barrier_for_child: PathBuf = barrier.clone();
        let path_for_child: String = path.clone();
        threads.push(std::thread::spawn(move || {
            let environment: [(&str, &std::ffi::OsStr); 3] = [
                ("UNHELD_INDEX", index_for_child.as_os_str()),
                ("UNHELD_BARRIER", barrier_for_child.as_os_str()),
                ("UNHELD_WHO", std::ffi::OsStr::new(who)),
            ];
            let _output = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::passed(
                monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ChildTest {
                    exact_test: path_for_child.as_str(),
                    environment: environment.as_slice(),
                    ..monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ChildTest::default()
                },
            );
        }));
    }
    for thread in threads {
        thread.join().expect("the judge process ends");
    }
    let mut outcomes: Vec<String> = Vec::new();
    for who in ["one", "two"] {
        let file: PathBuf = barrier.join(format!("{who}.outcome"));
        outcomes.push(std::fs::read_to_string(file.as_path()).expect("the judge's answer"));
    }
    outcomes.sort();
    assert_eq!(
        outcomes,
        vec![String::from("changed"), String::from("removed")],
        "one removal, the other changed"
    );
    assert!(!lock.exists());
    remove(root.as_path());
}

/// The body of one judge process of the two-process control,
/// held after its scan until the other judge has also reached that point.
fn judge_one_dead_lock_at_once_in_this_process() {
    let index: PathBuf = PathBuf::from(std::env::var_os("UNHELD_INDEX").expect("the index"));
    let barrier: PathBuf = PathBuf::from(std::env::var_os("UNHELD_BARRIER").expect("the barrier"));
    let who: String = std::env::var("UNHELD_WHO").expect("the judge's name");
    let hook_barrier: PathBuf = barrier.clone();
    let hook_who: String = who.clone();
    hooks::set(
        "unheld-scanned",
        std::rc::Rc::new(move || {
            let here: PathBuf = hook_barrier.join(format!("{hook_who}.here"));
            std::fs::write(here.as_path(), "").expect("the judge's arrival");
            let began: Instant = Instant::now();
            loop {
                let arrived: usize = std::fs::read_dir(hook_barrier.as_path())
                    .expect("the barrier folder")
                    .flatten()
                    .filter(|entry| {
                        return entry.file_name().to_string_lossy().ends_with(".here");
                    })
                    .count();
                if arrived >= 2 {
                    break;
                }
                assert!(
                    began.elapsed() < Duration::from_secs(10),
                    "the other judge never reached the point after the scan"
                );
                std::thread::sleep(Duration::from_millis(5));
            }
        }),
    );
    let outcome: Unheld = remove_if_unowned(
        &SYSTEM,
        &index,
        &the_bounded_holder_scan_where_only_a_writer_counts,
    );
    hooks::clear();
    let word: &str = match outcome {
        Unheld::Removed(_) => "removed",
        Unheld::Changed => "changed",
        Unheld::Kept => "kept",
        Unheld::KeptForAnUnseenGit => "kept-for-an-unseen-git",
    };
    std::fs::write(barrier.join(format!("{who}.outcome")), word).expect("the judge's answer");
    assert!(
        word == "removed" || word == "changed",
        "a judge kept the dead lock for the other's read-only descriptor's sake: {outcome:?}"
    );
}

/// A kill between judging the lock and setting it aside never moves a replacement lock.
#[test]
fn a_lock_replaced_between_judging_and_renaming_is_never_moved() {
    let (root, index) = index_in("unowned-kill-before-rename");
    let lock: PathBuf = lock_path_of(&index);
    std::fs::write(&lock, "").expect("empty lock");
    let hook_lock: PathBuf = lock.clone();
    let hook_root: PathBuf = root.clone();
    hooks::set(
        "unheld-judged",
        std::rc::Rc::new(move || {
            std::fs::remove_file(&hook_lock).expect("the judged lock goes");
            std::fs::write(hook_root.join("replacement"), "a live holder's index")
                .expect("replacement");
            std::fs::rename(hook_root.join("replacement"), &hook_lock).expect("placed");
        }),
    );
    let outcome: Unheld = remove_if_unowned(&SYSTEM, &index, &complete_and_empty);
    hooks::clear();
    assert_eq!(outcome, Unheld::Kept, "a changed file is not moved");
    assert_eq!(
        std::fs::read_to_string(&lock).expect("replacement stands"),
        "a live holder's index"
    );
    remove(root.as_path());
}

/// A lock a living Git makes between the last look and the rename is moved aside,
/// compared with the one judged,
/// and put back whole at its name.
#[test]
fn a_lock_replaced_between_the_last_look_and_the_rename_is_put_back() {
    let (root, index) = index_in("unowned-rename-replaced");
    let lock: PathBuf = lock_path_of(&index);
    std::fs::write(&lock, "").expect("empty lock");
    let hook_lock: PathBuf = lock.clone();
    let hook_root: PathBuf = root.clone();
    hooks::set(
        "unheld-renaming",
        std::rc::Rc::new(move || {
            std::fs::remove_file(&hook_lock).expect("the judged lock goes");
            std::fs::write(hook_root.join("replacement"), "a live holder's index")
                .expect("replacement");
            std::fs::rename(hook_root.join("replacement"), &hook_lock).expect("placed");
        }),
    );
    let outcome: Unheld = remove_if_unowned(&SYSTEM, &index, &complete_and_empty);
    hooks::clear();
    assert_eq!(outcome, Unheld::Kept, "the new lock is not removed");
    assert_eq!(
        std::fs::read_to_string(&lock).expect("the new lock is put back"),
        "a live holder's index"
    );
    remove(root.as_path());
}

/// When a third Git's lock takes the name while a wrong lock is aside,
/// the moved lock is left at the set-aside path,
/// the third lock stays,
/// and the index stays as it was.
#[test]
fn a_third_gits_lock_is_not_written_over_when_the_moved_lock_cannot_be_put_back() {
    let (root, index) = index_in("unowned-rename-third");
    let lock: PathBuf = lock_path_of(&index);
    std::fs::write(&lock, "").expect("empty lock");
    let hook_lock: PathBuf = lock.clone();
    let hook_root: PathBuf = root.clone();
    hooks::set(
        "unheld-renaming",
        std::rc::Rc::new(move || {
            std::fs::remove_file(&hook_lock).expect("the judged lock goes");
            std::fs::write(hook_root.join("second"), "a live holder's index").expect("second lock");
            std::fs::rename(hook_root.join("second"), &hook_lock).expect("placed");
        }),
    );
    let third_lock: PathBuf = lock.clone();
    let puts_third = move |from: &Path, to: &Path| -> std::io::Result<()> {
        std::fs::write(&third_lock, "a third Git's lock").expect("third lock");
        return std::fs::hard_link(from, to);
    };
    let platform: Platform = Platform {
        link: &puts_third,
        ..SYSTEM
    };
    let outcome: Unheld = remove_if_unowned(&platform, &index, &complete_and_empty);
    hooks::clear();
    assert_eq!(
        outcome,
        Unheld::Kept,
        "no index lock is removed by this step"
    );
    assert_eq!(
        std::fs::read_to_string(&lock).expect("the third lock stays"),
        "a third Git's lock"
    );
    assert_eq!(
        std::fs::read_to_string(&index).expect("the index is untouched"),
        "old index"
    );
    let mut moved: Vec<String> = Vec::new();
    for entry in std::fs::read_dir(root.join("monochromatic-git-policy-cli/discarded"))
        .expect("discarded store")
        .flatten()
    {
        if let Ok(files) = std::fs::read_dir(entry.path()) {
            for file in files.flatten() {
                moved.push(file.file_name().to_string_lossy().into_owned());
            }
        }
    }
    assert!(
        moved
            .iter()
            .any(|name| return name.contains("index.lock-inode-")),
        "the moved lock waits in the discarded store: {moved:?}"
    );
    remove(root.as_path());
}
/// A filesystem without a rename that never replaces sets the judged lock aside by a hard link and an unlink.
#[test]
fn a_filesystem_without_rename_noreplace_sets_the_lock_aside_by_hard_link() {
    let (root, index) = index_in("unowned-link-fallback");
    let lock: PathBuf = lock_path_of(&index);
    std::fs::write(&lock, "").expect("empty lock");
    let platform: Platform = Platform {
        rename: &rename_refused_here,
        ..SYSTEM
    };
    let outcome: Unheld = remove_if_unowned(&platform, &index, &complete_and_empty);
    let Unheld::Removed(proof) = outcome else {
        panic!("the lock is set aside by a hard link: {outcome:?}")
    };
    assert!(!lock.exists(), "the judged lock name is gone");
    assert_eq!(proof.set_aside.len(), 1, "one file is set aside");
    assert!(proof.set_aside[0].exists(), "the set-aside file stays");
    remove(root.as_path());
}

/// A filesystem that refuses both ways leaves the lock where it is and no empty set-aside folder.
#[test]
fn a_filesystem_that_refuses_both_leaves_no_empty_set_aside_folder() {
    let (root, index) = index_in("unowned-link-refused");
    let lock: PathBuf = lock_path_of(&index);
    std::fs::write(&lock, "").expect("empty lock");
    let platform: Platform = Platform {
        rename: &rename_refused_here,
        link: &link_refused_here,
        ..SYSTEM
    };
    let outcome: Unheld = remove_if_unowned(&platform, &index, &complete_and_empty);
    assert_eq!(outcome, Unheld::Kept, "the lock is not removed");
    assert!(lock.exists(), "the lock stays where it is");
    let discarded: PathBuf = root.join("monochromatic-git-policy-cli/discarded");
    let left: Vec<PathBuf> = match std::fs::read_dir(discarded.as_path()) {
        Ok(entries) => entries.flatten().map(|entry| return entry.path()).collect(),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Vec::new(),
        Err(error) => panic!("the discarded store is readable: {error}"),
    };
    assert!(left.is_empty(), "no empty set-aside folder stays: {left:?}");
    remove(root.as_path());
}

/// A PID file that names nobody (empty or damaged) says nothing about this lock,
/// so the other proofs decide and it is set aside together with the lock.
#[test]
fn an_empty_or_damaged_pid_file_is_set_aside_with_the_lock_it_says_nothing_about() {
    for (name, make_pid_file) in [
        (
            "empty",
            &(|path: &Path| return std::fs::write(path, ""))
                as &dyn Fn(&Path) -> std::io::Result<()>,
        ),
        (
            "damaged",
            &(|path: &Path| {
                return std::fs::write(
                    path,
                    "not a pid line
",
                );
            }),
        ),
        (
            "unreadable",
            &(|path: &Path| return std::fs::create_dir(path)),
        ),
    ] {
        let (root, index) = index_in(format!("unowned-pid-file-{name}").as_str());
        let lock: PathBuf = lock_path_of(&index);
        let pid_path: PathBuf = lock_pid_path(&index);
        std::fs::write(&lock, "").expect("empty lock");
        make_pid_file(pid_path.as_path()).expect("the pid file that names nobody");
        let outcome: Unheld = remove_if_unowned(&SYSTEM, &index, &complete_and_empty);
        let Unheld::Removed(proof) = outcome else {
            panic!("{name}: the lock must be set aside: {outcome:?}")
        };
        assert!(!lock.exists(), "{name}");
        assert!(!pid_path.exists(), "{name}: the pid file goes too");
        assert_eq!(proof.set_aside.len(), 2, "{name}");
        assert!(
            proof.set_aside.iter().all(|path| return path.exists()),
            "{name}"
        );
        assert!(
            proof.set_aside[0]
                .to_string_lossy()
                .contains("monochromatic-git-policy-cli/discarded"),
            "{name}: the lock waits in the discarded store: {:?}",
            proof.set_aside
        );
        remove(root.as_path());
    }
}

/// A cut real index in the lock is removed on the same proof as an empty one,
/// and the set-aside file keeps the cut bytes.
#[test]
fn a_cut_index_lock_is_removed_on_the_proof_of_an_empty_one() {
    let (root, index) = index_in("cut-index-removed");
    let lock: PathBuf = lock_path_of(&index);
    let whole: Vec<u8> = index_with_extensions("cut-index-removed-source", "2");
    let cut: Vec<u8> = whole[..whole.len() / 2].to_vec();
    std::fs::write(&lock, cut.as_slice()).expect("a cut index lock");
    let outcome: Unheld = remove_if_unowned(
        &platform_in_the_first_namespaces(),
        &index,
        &complete_and_empty,
    );
    let Unheld::Removed(proof) = outcome else {
        panic!("a cut index lock was not removed: {outcome:?}");
    };
    assert_eq!(proof.size, cut.len() as u64);
    assert!(!lock.exists(), "the cut lock is gone");
    let aside: &PathBuf = proof.set_aside.first().expect("the lock is set aside");
    assert_eq!(
        std::fs::read(aside).expect("the set-aside bytes"),
        cut,
        "the cut bytes are kept in the set-aside file"
    );
    remove(root.as_path());
}

/// A cut index lock is kept where this process cannot see every process,
/// because a Git outside its namespaces may be writing it.
#[test]
fn a_cut_index_lock_is_kept_where_this_program_cannot_see_every_process() {
    let (root, index) = index_in("cut-index-unseen");
    let lock: PathBuf = lock_path_of(&index);
    let whole: Vec<u8> = index_with_extensions("cut-index-unseen-source", "2");
    let cut: Vec<u8> = whole[..whole.len() / 2].to_vec();
    std::fs::write(&lock, cut.as_slice()).expect("a cut index lock");
    let outcome: Unheld = remove_if_unowned(
        &platform_outside_the_first_namespaces(),
        &index,
        &complete_and_empty,
    );
    assert_eq!(outcome, Unheld::KeptForAnUnseenGit);
    assert_eq!(std::fs::read(&lock).expect("the lock stays"), cut);
    remove(root.as_path());
}

/// An empty index lock keeps the rule of release 0.6.1-alpha.149
/// and is removed where this program cannot see every process.
#[test]
fn an_empty_index_lock_is_removed_where_this_program_cannot_see_every_process() {
    let (root, index) = index_in("empty-index-unseen");
    std::fs::write(lock_path_of(&index), "").expect("an empty index lock");
    let outcome: Unheld = remove_if_unowned(
        &platform_outside_the_first_namespaces(),
        &index,
        &complete_and_empty,
    );
    assert!(
        matches!(outcome, Unheld::Removed(_)),
        "an empty lock is removed in any namespace: {outcome:?}"
    );
    assert!(!lock_path_of(&index).exists(), "the empty lock is gone");
    remove(root.as_path());
}

/// The words for a lock kept for an unseen Git name the lock,
/// why it stays,
/// the command that removes it,
/// and quote a path with a space.
#[test]
fn the_words_for_a_lock_kept_for_an_unseen_git_say_why_and_what_to_do() {
    let lock: PathBuf = PathBuf::from("/repo/.git/index lock");
    let said: String = kept_for_an_unseen_git_words(lock.as_path());
    for part in [
        "/repo/.git/index lock",
        "not a whole index",
        "cannot see every process",
        "remove it by hand",
        "rm -- '/repo/.git/index lock'",
    ] {
        assert!(said.contains(part), "{part}: {said}");
    }
}

/// Both namespaces must be the computer's first for a lock with content to be removed.
#[test]
fn a_lock_with_content_is_removed_only_in_the_first_process_and_user_namespaces() {
    for (name, processes, users, first) in [
        (
            "namespace-standing-first",
            Some(THE_FIRST_PROCESS_NAMESPACE),
            Some(THE_FIRST_USER_NAMESPACE),
            true,
        ),
        (
            "namespace-standing-process",
            Some("pid:[4026532000]"),
            Some(THE_FIRST_USER_NAMESPACE),
            false,
        ),
        (
            "namespace-standing-user",
            Some(THE_FIRST_PROCESS_NAMESPACE),
            Some("user:[4026532001]"),
            false,
        ),
        ("namespace-standing-unreadable", None, None, false),
    ] {
        let table: PathBuf = process_table_standing(name, processes, users);
        assert_eq!(
            standing_in_the_first_namespaces_of(table.as_path()),
            first,
            "{name}"
        );
        remove(table.as_path());
    }
}

/// A whole index in each real Git variant is kept by the removal.
#[test]
fn a_whole_index_lock_of_every_kind_is_kept() {
    for version in ["2", "3", "4"] {
        let (root, index) = index_in(format!("whole-index-kept-{version}").as_str());
        let lock: PathBuf = lock_path_of(&index);
        let whole: Vec<u8> = index_with_extensions(
            format!("whole-index-kept-source-{version}").as_str(),
            version,
        );
        std::fs::write(&lock, whole.as_slice()).expect("the whole index lock");
        assert_eq!(
            remove_if_unowned(&SYSTEM, &index, &complete_and_empty),
            Unheld::Kept,
            "version {version}"
        );
        assert_eq!(std::fs::read(&lock).expect("the lock stays"), whole);
        remove(root.as_path());
    }
    let sha_root: PathBuf = fixture("whole-index-kept-sha256");
    let repo: PathBuf = sha_root.join("repo");
    std::fs::create_dir_all(repo.as_path()).expect("the repository folder");
    fixture_git(
        repo.as_path(),
        &[
            "init",
            "--quiet",
            "--object-format=sha256",
            "--initial-branch=main",
        ],
    );
    std::fs::write(repo.join("a.txt"), b"one\n").expect("a.txt");
    fixture_git(repo.as_path(), &["add", "a.txt"]);
    fixture_git(repo.as_path(), &["commit", "--quiet", "--message=one"]);
    let sha_index: PathBuf = repo.join(".git").join("index");
    let lock: PathBuf = lock_path_of(&sha_index);
    let sha_whole: Vec<u8> = std::fs::read(&sha_index).expect("the sha256 index");
    std::fs::write(&lock, sha_whole.as_slice()).expect("a sha256 lock");
    assert_eq!(
        remove_if_unowned(&SYSTEM, &sha_index, &complete_and_empty),
        Unheld::Kept,
        "SHA-256 index"
    );
    remove(sha_root.as_path());
    let skip_root: PathBuf = fixture("whole-index-kept-skip-hash");
    let skip_repo: PathBuf = repository(skip_root.as_path(), "repo");
    fixture_git(skip_repo.as_path(), &["config", "index.skipHash", "true"]);
    std::fs::write(skip_repo.join("a.txt"), b"one\n").expect("a.txt");
    fixture_git(skip_repo.as_path(), &["add", "a.txt"]);
    fixture_git(skip_repo.as_path(), &["commit", "--quiet", "--message=one"]);
    let skip_index: PathBuf = skip_repo.join(".git").join("index");
    let skip_lock: PathBuf = lock_path_of(&skip_index);
    let skip_whole: Vec<u8> = std::fs::read(&skip_index).expect("the skipHash index");
    std::fs::write(&skip_lock, skip_whole.as_slice()).expect("a skipHash lock");
    assert_eq!(
        remove_if_unowned(&SYSTEM, &skip_index, &complete_and_empty),
        Unheld::Kept,
        "skipHash index"
    );
    remove(skip_root.as_path());
}

/// A cut index lock that a process holds open for writing is kept.
#[test]
fn a_cut_index_lock_open_for_writing_is_kept() {
    let (root, index) = index_in("cut-index-held");
    let lock: PathBuf = lock_path_of(&index);
    let whole: Vec<u8> = index_with_extensions("cut-index-held-source", "2");
    let cut: Vec<u8> = whole[..whole.len() / 2].to_vec();
    std::fs::write(&lock, cut.as_slice()).expect("a cut index lock");
    let child: std::process::Child = holder_of(&lock);
    let outcome: Unheld = remove_if_unowned(
        &platform_in_the_first_namespaces(),
        &index,
        &the_bounded_holder_scan_where_only_a_writer_counts,
    );
    release(child);
    assert_eq!(outcome, Unheld::Kept);
    assert_eq!(
        std::fs::read(&lock).expect("the lock stays"),
        cut,
        "the held cut lock keeps its bytes"
    );
    remove(root.as_path());
}

/// A cut index lock that grows between the two looks is kept.
#[test]
fn a_cut_index_lock_that_grows_between_the_looks_is_kept() {
    let (root, index) = index_in("cut-index-grows");
    let lock: PathBuf = lock_path_of(&index);
    let whole: Vec<u8> = index_with_extensions("cut-index-grows-source", "2");
    let cut: Vec<u8> = whole[..whole.len() / 2].to_vec();
    std::fs::write(&lock, cut.as_slice()).expect("a cut index lock");
    let growing_lock: PathBuf = lock.clone();
    let scan = move |given_lock: &Path, device: u64, inode: u64| -> HolderEvidence {
        let mut file: std::fs::File = std::fs::OpenOptions::new()
            .append(true)
            .open(growing_lock.as_path())
            .expect("the lock opens to grow");
        file.write_all(b"more bytes").expect("the lock grows");
        return complete_and_empty(given_lock, device, inode);
    };
    let outcome: Unheld = remove_if_unowned(&platform_in_the_first_namespaces(), &index, &scan);
    assert_eq!(outcome, Unheld::Kept);
    assert!(
        std::fs::metadata(&lock).expect("the lock stays").len() > cut.len() as u64,
        "the grown lock is left where it is"
    );
    remove(root.as_path());
}

/// A cut index lock that becomes a whole index between the two looks is kept.
#[test]
fn a_cut_index_lock_that_becomes_whole_between_the_looks_is_kept() {
    let (root, index) = index_in("cut-index-becomes-whole");
    let lock: PathBuf = lock_path_of(&index);
    let whole: Vec<u8> = index_with_extensions("cut-index-becomes-whole-source", "2");
    let cut: Vec<u8> = whole[..whole.len() / 2].to_vec();
    std::fs::write(&lock, cut.as_slice()).expect("a cut index lock");
    let changing_lock: PathBuf = lock.clone();
    let complete_whole: Vec<u8> = whole.clone();
    let scan = move |given_lock: &Path, device: u64, inode: u64| -> HolderEvidence {
        std::fs::write(changing_lock.as_path(), complete_whole.as_slice())
            .expect("the lock becomes whole");
        return complete_and_empty(given_lock, device, inode);
    };
    let outcome: Unheld = remove_if_unowned(&platform_in_the_first_namespaces(), &index, &scan);
    assert_eq!(outcome, Unheld::Kept);
    assert_eq!(
        std::fs::read(&lock).expect("the whole lock stays"),
        whole,
        "the whole index is not removed"
    );
    remove(root.as_path());
}

/// An index lock whose version cannot be judged is kept.
#[test]
fn an_unjudged_index_version_keeps_the_lock() {
    let (root, index) = index_in("unjudged-index-version");
    let lock: PathBuf = lock_path_of(&index);
    let mut changed: Vec<u8> = index_with_extensions("unjudged-index-version-source", "2");
    changed[4..8].copy_from_slice(&9u32.to_be_bytes());
    std::fs::write(&lock, changed.as_slice()).expect("an unjudged index version");
    assert_eq!(
        remove_if_unowned(&SYSTEM, &index, &complete_and_empty),
        Unheld::Kept
    );
    assert!(lock.exists(), "an unjudged index version keeps the lock");
    remove(root.as_path());
}

/// A cut lock whose PID file names a number this table does not have and which no record of the wrapper's commands names is kept:
/// a Git in another PID namespace or container may be writing at that moment.
#[test]
fn a_cut_index_lock_with_an_unknown_pid_and_no_record_is_kept() {
    let (root, index) = index_in("cut-index-no-record");
    let lock: PathBuf = lock_path_of(&index);
    let whole: Vec<u8> = index_with_extensions("cut-index-no-record-source", "2");
    let cut: Vec<u8> = whole[..whole.len() / 2].to_vec();
    std::fs::write(&lock, cut.as_slice()).expect("a cut index lock");
    let pid: i64 = dead_pid();
    std::fs::write(lock_pid_path(&index), format!("pid {pid}\n"))
        .expect("the PID file of a process this table does not have");
    let outcome: Unheld = remove_if_unowned(
        &platform_in_the_first_namespaces(),
        &index,
        &complete_and_empty,
    );
    assert_eq!(outcome, Unheld::Kept);
    assert_eq!(std::fs::read(&lock).expect("the lock stays"), cut);
    remove(root.as_path());
}

/// A cut lock whose PID file names an unknown number is removed when a record of the wrapper's own commands proves that process ended.
#[test]
fn a_cut_index_lock_with_a_record_of_the_gone_process_is_removed() {
    let (root, index) = index_in("cut-index-recorded-gone");
    let lock: PathBuf = lock_path_of(&index);
    let whole: Vec<u8> = index_with_extensions("cut-index-recorded-gone-source", "2");
    let cut: Vec<u8> = whole[..whole.len() / 2].to_vec();
    std::fs::write(&lock, cut.as_slice()).expect("a cut index lock");
    let mut child: std::process::Child = spawn_owned(std::process::Command::new("sleep").arg("30"))
        .expect("a process that will end");
    let pid: i64 = i64::from(child.id());
    let identity: String = identity_of_process(pid).expect("its identity while it runs");
    child.kill().expect("the process ends");
    wait_within(child, A_CHILD_ENDS_WITHIN).expect("reaped");
    std::fs::write(lock_pid_path(&index), format!("pid {pid}\n")).expect("the PID file");
    let folder: PathBuf = folder_of(index.parent().expect("the git directory"));
    std::fs::create_dir_all(folder.as_path()).expect("the record folder");
    std::fs::write(
        folder.join("record-killed-status"),
        record_text(&[("child", pid, identity)]),
    )
    .expect("the record of our killed command");
    let outcome: Unheld = remove_if_unowned(
        &platform_in_the_first_namespaces(),
        &index,
        &complete_and_empty,
    );
    assert!(
        matches!(outcome, Unheld::Removed(_)),
        "a recorded gone process lets the cut lock go: {outcome:?}"
    );
    assert!(!lock.exists());
    remove(root.as_path());
}

/// The variable that makes the cross-device control run its inner half.
#[cfg(target_os = "linux")]
const CROSS_DEVICE_NAMESPACE: &str = "CLI_GIT_DEAD_LOCK_TEST_CROSS_DEVICE_ROOT";

/// A tmpfs this control mounted and unmounted when it goes.
#[cfg(target_os = "linux")]
struct MountedTmpfs {
    /// The folder the tmpfs was mounted on.
    at: PathBuf,
}

#[cfg(target_os = "linux")]
impl MountedTmpfs {
    /// Mount one tmpfs at `path` inside this control's private user and mount namespace.
    fn at(path: &Path) -> Self {
        use std::os::unix::ffi::OsStrExt as _;
        let source: std::ffi::CString = std::ffi::CString::new("tmpfs").expect("no NUL in the source");
        let target: std::ffi::CString =
            std::ffi::CString::new(path.as_os_str().as_bytes()).expect("no NUL in the path");
        let kind: std::ffi::CString = std::ffi::CString::new("tmpfs").expect("no NUL in the type");
        // SAFETY: the three names outlive the call, the type is a NUL-terminated filesystem name, and no data is read.
        let mounted: libc::c_int = unsafe {
            libc::mount(
                source.as_ptr(),
                target.as_ptr(),
                kind.as_ptr(),
                0,
                std::ptr::null(),
            )
        };
        assert_eq!(
            mounted,
            0,
            "a tmpfs mounts at {}: {}",
            path.display(),
            std::io::Error::last_os_error()
        );
        return Self {
            at: path.to_path_buf(),
        };
    }
}

#[cfg(target_os = "linux")]
impl Drop for MountedTmpfs {
    fn drop(&mut self) {
        use std::os::unix::ffi::OsStrExt as _;
        let target: std::ffi::CString =
            std::ffi::CString::new(self.at.as_os_str().as_bytes()).expect("no NUL in the path");
        // SAFETY: `target` is a NUL-terminated path that outlives the call, and no flag is passed.
        let _taken: libc::c_int = unsafe { libc::umount2(target.as_ptr(), 0) };
    }
}

/// A dead lock whose worktree Git folder is on another filesystem than the common directory is set aside
/// beside itself,
/// on the lock's own filesystem,
/// and the waiting commit goes on.
#[cfg(target_os = "linux")]
#[test]
fn a_dead_index_lock_whose_common_directory_is_on_another_filesystem_is_set_aside_beside_it() {
    if !in_a_root_namespace(
        CROSS_DEVICE_NAMESPACE,
        "waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::service_index_unheld_removal::tests::a_dead_index_lock_whose_common_directory_is_on_another_filesystem_is_set_aside_beside_it",
    ) {
        return;
    }
    use std::os::unix::ffi::OsStrExt as _;
    let root: PathBuf = fixture("unowned-cross-device");
    let git_dir: PathBuf = root.join("worktree-git");
    std::fs::create_dir_all(git_dir.as_path()).expect("the worktree's Git directory");
    let other: PathBuf = root.join("other-filesystem");
    std::fs::create_dir_all(other.as_path()).expect("the second filesystem's mount point");
    let mounted: MountedTmpfs = MountedTmpfs::at(other.as_path());
    std::fs::write(
        git_dir.join("commondir"),
        other.as_os_str().as_bytes(),
    )
    .expect("the common directory on the other filesystem");
    let index: PathBuf = git_dir.join("index");
    std::fs::write(&index, "old index").expect("index");
    let lock: PathBuf = lock_path_of(&index);
    std::fs::write(&lock, "").expect("empty lock");
    assert_ne!(
        std::fs::metadata(git_dir.as_path()).expect("git dir").dev(),
        std::fs::metadata(other.as_path()).expect("other").dev(),
        "the fixture's two directories are on two devices"
    );
    let outcome: Unheld = remove_if_unowned(&SYSTEM, &index, &complete_and_empty);
    let Unheld::Removed(proof) = outcome else {
        panic!("the dead lock on another filesystem is not set aside: {outcome:?}");
    };
    assert!(!lock.exists(), "the dead lock is taken away");
    assert_eq!(proof.set_aside.len(), 1, "only the lock is set aside");
    assert!(proof.set_aside[0].exists(), "the set-aside file stays");
    assert!(
        proof.set_aside[0].starts_with(git_dir.as_path()),
        "the lock is set aside beside itself, on its own filesystem: {:?}",
        proof.set_aside
    );
    drop(mounted);
    remove(root.as_path());
}
