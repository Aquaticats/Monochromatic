//! What:
//!  The owner of a process that really started,
//! whose birth identity was read while it ran,
//! and which was then killed and reaped.
//! Why:
//!   An interrupted copy is a journal or a claim whose owner is gone;
//! a control builds one with this owner instead of waiting
//!  for a real crash.
//! It sits beside `test_support.rs` rather than in it,
//! because that file's helpers pass the line limit and this one would put it over.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const dead = await deadCopyOwner(); // { pid, birthIdentity, pidNamespace } of a killed child
//! ```

/// Waits a bounded time for the killed child to be reaped.
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
/// The bound after a killed child should be reaped.
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::watch_clock_marks_and_stopping::STOP_GRACE;
/// Starts a child whose process is cleaned up when the test ends.
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
/// Builds the command that starts the sleeping child.
use std::process::Command;

/// What:
///  The owner of a process that really started,
/// had its birth identity read while it ran,
/// and was then killed and reaped.
/// Why:
///   An interrupted copy is a journal or a claim whose owner is gone;
/// a control builds one with this owner instead of waiting for a real crash.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const dead = await deadCopyOwner(); // { pid, birthIdentity, pidNamespace } of a killed child
/// ```
pub fn dead_copy_owner()
-> crate::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_owner::CopyOwner {
    /// Connects no standard streams to the sleeping child.
    use std::process::Stdio;
    // Owned, so an assertion between the start and the kill does not leave the sleeper for a minute.
    let mut child: std::process::Child = spawn_owned(
        Command::new("sleep")
            .arg("60")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null()),
    )
    .expect("sleep starts");
    let pid: i64 = i64::from(child.id());
    let birth: String = monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::telling_one_process_from_a_reused_number::process_birth_identity(pid)
        .expect("identity readable")
        .expect("the child runs");
    child.kill().expect("child is killed");
    // The reap is the crate's own stop grace: a `SIGKILL`ed child is reaped at once, so the bound only covers the
    //  kernel and the scheduler, and the file no longer waits for a child the host never lets go.
    wait_within(child, STOP_GRACE).expect("child is reaped within the stop grace");
    return crate::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_owner::CopyOwner {
        pid,
        birth_identity: birth,
        pid_namespace: crate::who_owns_a_transaction_folder::process_numbers_in_other_containers::current_pid_namespace(),
    };
}
