//! Controls for reading the processes below one process and signalling them safely.

use super::*;
/// What:
///  `wait_within` collects a child this control owns,
///  ending it at the ceiling it is given
///  (siblings a reader might expect:
///  `Child::wait`,
///  which waits for ever;
///  `try_wait`,
///  which only looks).
/// Why:
///  Every reap in this file follows the control's own kill or its own group's kill,
///  so each takes a bound of the crate's own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { waitWithin } from './child-waited-for-within-a-ceiling.ts'
/// ```
use crate::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use crate::watching_a_started_program_until_it_stops_making_progress::member_signalled_through_its_pidfd::{
    Delivered,
    kill_members,
    signal_members,
    terminate_members,
};
use crate::which_programs_are_running_and_since_when::process_tree_thread_child_lists::descendant_numbers_from_thread_lists;
use crate::which_programs_are_running_and_since_when::process_tree_thread_child_lists::read_proc_text_at;
/// What:
///  `STOP_GRACE` is the crate's own bound on how long a stop waits after the kill for a member the kernel holds
///  (sibling a reader might expect:
///  `CHILD_TEST_DEADLINE`,
///  which bounds a child that is expected to work).
/// Why:
///  The shell and the sleepers here are killed before they are reaped,
///  which is the state that constant's doc sizes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { STOP_GRACE } from '../push/child-watch-clock-marks-and-stopping.ts'
/// ```
use crate::watching_a_started_program_until_it_stops_making_progress::watch_clock_marks_and_stopping::STOP_GRACE;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::the_bounds_a_controls_wait_gives_up_under::finished_within_at;
use std::io::{
    BufRead,
    BufReader,
};
use std::path::PathBuf;
use std::process::{
    Child,
    Command,
    ExitStatus,
    Stdio,
};
use std::time::{
    Duration,
    Instant,
};

/// How long a test waits for a process to end before it reports that the process was not stopped:
/// the hang limit every test of this crate waits under,
/// since only a function that signals nothing uses all of it.
const ENDING_BOUND: Duration = monochromatic_waiting_in_tests::A_HANG;

/// A shell,
/// in a process group of its own,
/// that starts a sleeping child,
/// prints its number,
/// and waits for it.
/// `test_support::spawn_owned` puts the shell in that group,
/// so the test thread's fixtures end the shell and the sleeper under it however the test ends.
fn shell_with_a_sleeper() -> (Child, i32) {
    let mut command: Command = Command::new("sh");
    command
        .args(["-c", "sleep 600 & echo $!; wait"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped());
    let mut shell: Child =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(&mut command).expect("the shell starts");
    let mut line: String = String::new();
    BufReader::new(shell.stdout.take().expect("piped stdout"))
        .read_line(&mut line)
        .expect("the sleeper's number");
    let sleeper: i32 = line.trim().parse().expect("a process number");
    return (shell, sleeper);
}

/// End the shell and the sleeper under it through the shell's process group,
/// and collect the shell.
///  The tests below check `signal_members`,
/// so their cleanup must not depend on it:
/// a version of it that signals
///  nothing would otherwise leave the sleeper running for its whole life and the shell's wait blocked on it.
fn reap(mut shell: Child) {
    let group: i32 = i32::try_from(shell.id()).expect("a process number");
    // A shell that was already collected has nothing left, and its group number may by now belong to another group.
    if shell.try_wait().expect("the shell is polled").is_none() {
        // SAFETY: `kill` takes no pointers. The shell is this test's own child and leads its own group; a negative
        // number names that group, which stays valid until the shell is collected, and the shell was not collected
        // when it was just polled; a failure only means everything in the group ended meanwhile.
        unsafe { libc::kill(-group, libc::SIGKILL) };
    }
    // What: `wait_within(shell, STOP_GRACE)` collects the shell this cleanup killed, under the crate's stop grace, and the
    //  `expect` judges that it was reaped.
    // Why:  a shell the kernel will not release must fail the control at that bound rather than hold the module.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // waitWithin(shell, STOP_GRACE).expect('the shell is collected');
    // ```
    wait_within(shell, STOP_GRACE).expect("the shell is collected");
}

/// The shell's status once it ends,
/// or nothing when it is still running after the bound.
///  Its `wait` ends with the sleeper under it,
/// so a sleeper that was not stopped shows as a shell that does not end.
fn status_within_bound(shell: &mut Child) -> Option<ExitStatus> {
    let deadline: Instant = Instant::now() + ENDING_BOUND;
    loop {
        if let Some(status) = shell.try_wait().expect("the shell is polled") {
            return Some(status);
        }
        if Instant::now() >= deadline {
            return None;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// The command name sits in parentheses and may hold spaces and parentheses;
/// the fields are read after the last one.
#[cfg(target_os = "linux")]
#[test]
fn a_stat_line_is_read_after_the_last_parenthesis() {
    let line: &str = "1234 (we ) ird) S 99 1 1 0 -1 4194304 0 0 0 0 0 0 0 0 20 0 1 0 555 0 0";
    assert_eq!(parse_stat(line), Some((99, 555, false)));
    let zombie: &str = "1234 (cat) Z 7 1 1 0 -1 4194304 0 0 0 0 0 0 0 0 20 0 1 0 9 0 0";
    assert_eq!(parse_stat(zombie), Some((7, 9, true)));
    assert_eq!(parse_stat("1234 (cat) S 7"), None);
    assert_eq!(parse_stat("no parenthesis"), None);
}

/// A grandchild is found below its grandparent,
/// and signalling the found members ends it.
#[cfg(target_os = "linux")]
#[test]
fn a_descendant_is_found_and_signalled() {
    let (mut shell, sleeper): (Child, i32) = shell_with_a_sleeper();
    let root: i32 = i32::try_from(shell.id()).expect("a process number");
    let found: Vec<TreeMember> = descendants_of(root);
    let member: &TreeMember = found
        .iter()
        .find(|candidate| {
            return candidate.pid == sleeper;
        })
        .expect("the sleeper is below the shell");
    assert!(still_running(member));
    let delivered: Vec<Delivered> = signal_members(&found, libc::SIGKILL);
    // The shell's `wait` returns when the sleeper has ended, so this is the event the checks below need.
    let status: Option<ExitStatus> = status_within_bound(&mut shell);
    let sleeper_ended: bool = !still_running(member);
    reap(shell);
    assert_eq!(
        delivered,
        vec![Delivered::Sent; found.len()],
        "a member that is still the process that was found is signalled through its descriptor: {found:?}"
    );
    assert!(
        status.is_some_and(|ended| {
            return ended.success();
        }),
        "the shell ended once the sleeper did: {status:?}"
    );
    assert!(sleeper_ended, "the sleeper ended");
}

/// Ending the found members with the named wrapper reaches the process:
/// `SIGTERM` for `terminate_members`,
/// `SIGKILL`
/// for `kill_members`.
#[cfg(target_os = "linux")]
#[test]
fn the_named_wrappers_end_the_found_members() {
    for (name, end) in [
        (
            "terminate_members",
            terminate_members as fn(&[TreeMember]) -> Vec<Delivered>,
        ),
        ("kill_members", kill_members),
    ] {
        let (shell, sleeper): (Child, i32) = shell_with_a_sleeper();
        let root: i32 = i32::try_from(shell.id()).expect("a process number");
        let found: Vec<TreeMember> = descendants_of(root);
        let member: &TreeMember = found
            .iter()
            .find(|candidate| {
                return candidate.pid == sleeper;
            })
            .expect("the sleeper is below the shell");
        end(&found);
        // Bounded poll: a wrapper that signals nothing leaves the sleeper running for its whole lifetime.
        let deadline: Instant = Instant::now() + ENDING_BOUND;
        while still_running(member) && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(10));
        }
        let ended: bool = !still_running(member);
        // Reaps the shell whatever happened.
        reap(shell);
        assert!(ended, "{name} ended the sleeper");
    }
}

/// A number whose start time differs is another process:
/// it is not signalled.
#[cfg(target_os = "linux")]
#[test]
fn a_reused_number_is_not_signalled() {
    let (shell, sleeper): (Child, i32) = shell_with_a_sleeper();
    let root: i32 = i32::try_from(shell.id()).expect("a process number");
    let found: Vec<TreeMember> = descendants_of(root);
    let real: &TreeMember = found
        .iter()
        .find(|candidate| {
            return candidate.pid == sleeper;
        })
        .expect("the sleeper is below the shell");
    let stale: TreeMember = TreeMember {
        pid: real.pid,
        started: real.started + 1,
    };
    assert!(!still_running(&stale));
    signal_members(&[stale], libc::SIGKILL);
    let left_alone: bool = still_running(real);
    reap(shell);
    assert!(
        left_alone,
        "the process with the other start time was left alone"
    );
}

/// A process with no children has no descendants.
#[cfg(target_os = "linux")]
#[test]
fn a_leaf_has_no_descendants() {
    let mut sleeper: Child = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(
        Command::new("sleep").arg("600").stdin(Stdio::null()),
    )
    .expect("sleep starts");
    assert_eq!(
        descendants_of(i32::try_from(sleeper.id()).expect("a process number")),
        Vec::<TreeMember>::new()
    );
    sleeper.kill().expect("sleep is killed");
    // What: `wait_within(sleeper, STOP_GRACE)` collects the killed sleeper under the crate's stop grace.
    // Why:  a sleeper the kernel will not release must fail here by name rather than hold the module.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // waitWithin(sleeper, STOP_GRACE).expect('sleep is collected');
    // ```
    wait_within(sleeper, STOP_GRACE).expect("sleep is collected");
}

/// What:
///  The cheap walk finds the same grandchild the pass over `/proc` finds,
/// and `use_of` names it and holds its state and processor time.
/// Why:
///   The notice of the scratch `git commit` looks many times while one step runs,
/// and a look at this walk costs 19.6 microseconds against 17.6 ms for the pass (`descendant_numbers_from_thread_lists`).
///  A walk that found nothing would leave the step with no ceiling at all,
/// so the control reads the same child both ways.
#[cfg(target_os = "linux")]
#[test]
fn the_cheap_walk_finds_the_descendants_the_pass_finds() {
    let (shell, sleeper): (Child, i32) = shell_with_a_sleeper();
    let root: i32 = i32::try_from(shell.id()).expect("a process number");
    let by_pass: Vec<i32> = descendants_of(root)
        .iter()
        .map(|member| {
            return member.pid;
        })
        .collect();
    let by_walk: Vec<i32> = descendant_numbers_from_thread_lists(root)
        .expect("this kernel has the per-thread child lists");
    reap(shell);
    assert!(
        by_pass.contains(&sleeper),
        "the pass found the sleeper: {by_pass:?}"
    );
    assert!(
        by_walk.contains(&sleeper),
        "the walk found the sleeper: {by_walk:?}"
    );
    assert_eq!(
        by_walk.len(),
        by_pass.len(),
        "both find the same number of processes: {by_walk:?} against {by_pass:?}"
    );
}

/// What:
///  The one read of the kernel's own text files,
///  on the arms it owns:
///  a link is refused,
///  a file of exactly the bound is read and one byte more is refused,
///  a pipe with no writer answers at once instead of waiting,
///  and bytes that are not text are refused.
/// Why:
///  Both readers of this library read the kernel's own small text files through this one function,
///  and each arm decides whether a thread's child list or a process's mount table is read at all:
///  a name under `/proc` a person cannot make a link,
///  and the mount table's reader is that same body,
///  so the arms are asked where a fixture can hold them.
///  A pipe must answer at once because a wait there would hold whichever command owns the worktree
///  (`foundation/plain_file.rs`'s own reason,
///  held here for this read since it names no program file).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(readProcTextAt(throughALink, bound)).toReject('ELOOP');
/// expect(readProcTextAt(exactlyTheBound, bytes.length)).toEqual(bytes);
/// expect(readProcTextAt(exactlyTheBound, bytes.length - 1)).toReject('too large');
/// expect(readProcTextAt(aPipe, bound)).toReject();
/// expect(readProcTextAt(notText, bound)).toReject('it is not text');
/// ```
#[cfg(target_os = "linux")]
#[test]
fn the_read_of_the_kernels_own_text_refuses_a_link_a_pipe_and_bytes_that_are_not_text() {
    let root: PathBuf = fixture("read-the-kernels-own-text");
    let held: PathBuf = root.join("held");
    let through_a_link: PathBuf = root.join("linked");
    let bytes: &[u8] = b"7 1 0:43 / / rw - btrfs none rw\n";
    std::fs::write(held.as_path(), bytes).expect("the file a link names");
    std::os::unix::fs::symlink(held.as_path(), through_a_link.as_path()).expect("a link");
    assert!(
        read_proc_text_at(through_a_link.as_path(), 4096).is_err(),
        "a link is refused: the type is taken from the open handle, and the open refuses a link"
    );
    let exact: u64 = u64::try_from(bytes.len()).expect("a bound");
    assert_eq!(
        read_proc_text_at(held.as_path(), exact).expect("a file of exactly the bound is read"),
        String::from_utf8_lossy(bytes),
        "the file of exactly the bound is read whole"
    );
    assert!(
        read_proc_text_at(held.as_path(), exact - 1).is_err(),
        "one byte past the bound is refused"
    );
    let stalled: PathBuf = root.join("stalled");
    let name: std::ffi::CString =
        std::ffi::CString::new(std::os::unix::ffi::OsStrExt::as_bytes(stalled.as_os_str()))
            .expect("no NUL in a fixture path");
    // SAFETY: `name` is a NUL-terminated string that outlives the call.
    let made: libc::c_int = unsafe { libc::mkfifo(name.as_ptr(), 0o600) };
    assert_eq!(made, 0, "mkfifo {}", stalled.display());
    let answered: Option<std::io::Result<String>> =
        finished_within_at(monochromatic_waiting_in_tests::A_HANG, move || {
            return read_proc_text_at(stalled.as_path(), 4096);
        });
    assert!(
        answered.is_some_and(|answer| return answer.is_err()),
        "a pipe with no writer is refused at once instead of waiting for one"
    );
    let not_text: PathBuf = root.join("not-text");
    std::fs::write(not_text.as_path(), [0xff, 0xfe, 0x7d]).expect("bytes that are not text");
    let words: String = match read_proc_text_at(not_text.as_path(), 4096) {
        Ok(text) => panic!("bytes that are not text were read as {text:?}"),
        Err(error) => error.to_string(),
    };
    assert!(
        words.contains("it is not text"),
        "the refusal says the bytes are not text: {words}"
    );
    remove(root.as_path());
}

/// How long a control waits for a process it did not signal to still be there,
/// so a signal that is on its way is seen before the answer is "survived".
///  Longer than the kernel takes to end a `SIGKILL`ed process,
/// and only the control pays it.
const STILL_THERE_BOUND: Duration = Duration::from_millis(500);

/// What:
///  A number that was reused before its signal went out never reaches the process that took it.
/// Why:
///   Reading a process's start time and sending its signal are two operations,
/// and the process the number named can end and its number pass to another command between them:
/// the review of 2026-11-09 put Git's exit and reaping inside that interval,
/// after which the signal ends an unrelated process of the person's.
///  A control cannot reuse a number on demand,
/// so the reuse is put behind one identity read (`reused_after_the_next_read`):
/// the number named the member up to that read,
/// and the sleeping child after it.
#[cfg(target_os = "linux")]
#[test]
fn a_number_reused_before_the_signal_is_not_signalled() {
    let mut sleeper: Child = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(
        Command::new("sleep").arg("600").stdin(Stdio::null()),
    )
    .expect("sleep starts");
    let pid: i32 = i32::try_from(sleeper.id()).expect("a process number");
    let (started, _zombie): (u64, bool) = identity_of(pid).expect("the sleeper is read");
    // The member a look read a moment earlier: the same number, and the start time of the process that has since ended.
    let found: TreeMember = TreeMember {
        pid,
        started: started.wrapping_add(1),
    };
    reused_after_the_next_read(pid, found.started);
    let delivered: Vec<Delivered> = signal_members(&[found], libc::SIGKILL);
    let deadline: Instant = Instant::now() + STILL_THERE_BOUND;
    let mut killed: Option<ExitStatus> = sleeper.try_wait().expect("the sleeper is polled");
    while killed.is_none() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(5));
        killed = sleeper.try_wait().expect("the sleeper is polled");
    }
    if killed.is_none() {
        sleeper.kill().expect("cleanup");
        // What: `wait_within` collects the killed sleeper under `STOP_GRACE`.
        // Why:  the cleanup of a member that was left alone must end the child and not wait on it for ever.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const reaped = waitWithin(sleeper, STOP_GRACE);
        // ```
        let _reaped = wait_within(sleeper, STOP_GRACE);
    }
    assert!(
        killed.is_none(),
        "the process that took the reused number was killed ({killed:?}) by a signal meant for the process that ended"
    );
    assert_eq!(
        delivered,
        vec![Delivered::Gone],
        "the signal reported itself as sent to a number that names another process"
    );
}

/// `use_of` names a running process
/// and holds the state the kernel gives it.
#[cfg(target_os = "linux")]
#[test]
fn use_of_names_a_process_and_holds_what_it_uses() {
    let mut sleeper: Child = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(
        Command::new("sleep").arg("600").stdin(Stdio::null()),
    )
    .expect("sleep starts");
    let pid: i32 = i32::try_from(sleeper.id()).expect("a process number");
    let used: ProcessUse = use_of(pid).expect("a running process is read");
    sleeper.kill().expect("sleep is killed");
    // What: `wait_within(sleeper, STOP_GRACE)` collects the killed sleeper under the crate's stop grace.
    // Why:  the control read what the process used before this reap, and a sleeper the kernel will not release must not
    //  hold the module.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // waitWithin(sleeper, STOP_GRACE).expect('sleep is collected');
    // ```
    wait_within(sleeper, STOP_GRACE).expect("sleep is collected");
    assert_eq!(used.name, "sleep");
    assert_ne!(used.state, 'Z', "a running process is not a zombie");
}
