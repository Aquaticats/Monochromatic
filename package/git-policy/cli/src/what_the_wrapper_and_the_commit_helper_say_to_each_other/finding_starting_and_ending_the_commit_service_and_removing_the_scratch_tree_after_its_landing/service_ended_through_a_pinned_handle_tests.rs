//! Controls of the door every ending of a commit service goes through:
//! the signal through the kernel's own handle for the process the note names,
//! the service another command started that is left alone,
//! the service the kernel gave no handle for that is not signalled at all,
//! and the note that names no process that is there.

use super::*;
/// What:
///  `wait_within` waits for a child the caller owns,
///  and ends it past the ceiling it is given;
///  `fixture` names a folder of this call's own,
///  `spawn_owned_quiet` starts a child the thread's fixtures end and whose three streams nobody reads.
/// Why:
///  A child's own end is waited for with a bound the control states,
///  and both fixtures are this package's own rather than a copy here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { waitWithin } from './process/child_waited_for_within_a_ceiling.js';
/// import { fixture, spawnOwnedQuiet } from './testing/test_support.js';
/// ```
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    spawn_owned_quiet,
};
use std::process::Child;
use std::time::{
    Duration,
    Instant,
};

/// How long a control looks between two asks whether its stand-in still runs:
/// a poll of the control's own,
/// never the code's promise.
const A_LOOK: Duration = Duration::from_millis(10);

/// The instance these controls write a note for:
/// a worktree's own name,
/// as `service_instance.rs` makes one,
/// here one the controls make up because no worktree of the run is named.
const INSTANCE: &str = "3f9a";

/// What:
///  How long a control waits for the stand-in it started to end.
/// Why:
///   A sleeping program the door signalled ends at once,
///  and this is far past that moment,
///  so only a program the kernel never ended reaches it and is left to the reaper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_CHILD_ENDS_WITHIN = 30_000;
/// ```
const A_CHILD_ENDS_WITHIN: Duration = Duration::from_secs(30);

/// What:
///  How long a control gives a wrongly sent signal to land before it says the stand-in still runs.
/// Why:
///   A signal ends a sleeping program as soon as the kernel delivers it,
///  and this window is far past that moment;
///  it asserts nothing about the code's own timing,
///  only that no signal was sent to the process the note names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_SIGNAL_WOULD_HAVE_LANDED = 500;
/// ```
const A_SIGNAL_WOULD_HAVE_LANDED: Duration = Duration::from_millis(500);

/// What:
///  A stand-in for a service:
///  a process this control started,
///  whose number and birth identity a note can name,
///  and which this thread's fixtures end however the control ends.
/// Why:
///   The door ends a process,
///  so the control needs one of its own to end,
///  and a child this control leaves behind would hold the run's output open (`Own every child, end it on every path`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const serviceOfTheControl = () => spawnOwnedQuiet(new Command('/bin/sleep').arg('120'));
/// ```
fn a_process_to_end() -> Child {
    return spawn_owned_quiet(std::process::Command::new("/bin/sleep").arg("120"))
        .expect("a process to end");
}

/// What:
///  The note one process's own number and identity make,
///  beside `directory`.
/// Why:
///   The control writes the note the service would write,
///  so the door is asked exactly what a command finds beside a service's address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const noteFor = (directory, instance, pid) => writeFileSync(notePath(directory, instance), `${pid} ${identityOfBirth(birthOf(pid))}\n`);
/// ```
fn note_for(
    directory: &Path,
    instance: &str,
    pid: i32,
) -> std::path::PathBuf {
    // What: `path` is the note's own name in that folder, which every reader of the service asks for.
    // Why: the control must write the file the door reads, and not one beside it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const note = pidNote(directory, instance);
    // ```
    let note: std::path::PathBuf = pid_note(directory, instance);
    // What: `process_birth_identity` is the kernel's start tick for `pid`, and `expect` gives it or ends the control.
    // Why: a note whose identity is not the process's own would name nothing, and the control would prove nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const identity = processBirthIdentity(pid); // 'linux:8423337'
    // ```
    let identity: String = monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::telling_one_process_from_a_reused_number::process_birth_identity(i64::from(pid))
        .expect("the birth identity is readable")
        .expect("the process is there");
    // What: `identity_of_birth` spells that birth the way the note and a lock's record both spell it:
    //       the birth, then this boot, the PID namespace and the machine.
    // Why: the door proves that boot before it makes any handle, so a note of the birth alone would prove nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const written = identityOfBirth(identity);
    // ```
    let written: String = crate::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::lock_holder_records::identity_of_birth(identity.as_str());
    // What: `format!` builds the note's text and `write` makes the file.
    // Why: the door reads a note's text, so the control writes the text the service writes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(note, `${pid} ${written}\n`);
    // ```
    std::fs::write(note.as_path(), format!("{pid} {written}\n")).expect("the note");
    return note;
}

/// What:
///  Whether `child` is still running `window` from now,
///  which a signal that was wrongly sent would have ended.
/// Why:
///   A control that asserts a process still runs must give a signal that should not have been sent time to land,
///  and the answer must be a look at the process rather than a guess about how fast the kernel is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stillRunningAfter = (child, window) => { const until = Date.now() + window; while (Date.now() < until) { if (child.exitCode !== null) return false; await sleep(A_LOOK); } return child.exitCode === null; };
/// ```
fn still_running_after(
    child: &mut Child,
    window: Duration,
) -> bool {
    // What: `Instant::now() + window` is the moment this wait ends, on the monotonic clock.
    // Why: the control's own window is the bound, and nothing about the code under test sets it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const until = Date.now() + window;
    // ```
    let deadline: Instant = Instant::now() + window;
    // What: `while` looks at the child until the window has passed, and `try_wait` answers `None` while it runs.
    // Why: a child that ended inside the window is a signal that was sent, which is the defect the control refuses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (Date.now() < until) { if (child.tryWait() !== undefined) return false; sleepSync(A_LOOK); }
    // ```
    while Instant::now() < deadline {
        // What: `matches!(child.try_wait(), Ok(None))` is true only while the child runs and has not been collected.
        // Why: an ended child is the answer false, whatever its status was.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (child.tryWait() !== undefined) return false;
        // ```
        if !matches!(child.try_wait(), Ok(None)) {
            return false;
        }
        // What: `sleep` gives the child's own process a moment to be observed ending.
        // Why: the loop would otherwise ask the kernel as fast as the machine allows, which costs more than it learns.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // sleepSync(A_LOOK);
        // ```
        std::thread::sleep(A_LOOK);
    }
    // What: the last look decides, so a child that ended exactly at the window's end is not called running.
    // Why: the answer is about the child, and a signal that landed at the last moment still landed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return child.tryWait() === undefined;
    // ```
    return matches!(child.try_wait(), Ok(None));
}

/// What:
///  The service the note names,
///  and that this command started,
///  is ended through the kernel's handle for it.
/// Why:
///  The review of `567ae37198` (finding 4):
///  a signal by number after a birth check can reach a process that took the number.
///  The door makes a descriptor for the process while the identity is read,
///  and the signal travels through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// noteFor(folder, instance, service.pid); expect(endTheService(folder, instance, service.pid)).toBe('sent'); expect(await service.wait()).toBeSignalled(9);
/// ```
#[test]
#[cfg(target_os = "linux")]
fn the_service_the_note_names_is_ended_through_the_handle() {
    let root: std::path::PathBuf = fixture("ended-sent");
    let service: Child = a_process_to_end();
    let pid: i32 = i32::try_from(service.id()).expect("a process number fits a note");
    let _note: std::path::PathBuf = note_for(root.as_path(), INSTANCE, pid);
    assert_eq!(
        end_the_service(root.as_path(), INSTANCE, Some(pid)),
        Ended::Sent,
        "the note's process is this command's and is signalled"
    );
    // What: `wait()` collects the child's end, which is the status the control reads the signal from.
    // Why: a signal the door sends ends the child, and the status is the only proof of which signal it took.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ended = await service.wait();
    // ```
    let ended: std::process::ExitStatus =
        wait_within(service, A_CHILD_ENDS_WITHIN).expect("the process ends inside the bound");
    assert_eq!(
        std::os::unix::process::ExitStatusExt::signal(&ended),
        Some(libc::SIGKILL),
        "the signal the door sends is the one that ended it"
    );
    // What: `end_the_service_the_note_names` is the question a person's own stop and a removed worktree ask.
    // Why: it answers yes for the two endings that leave no service behind, and this note's process is gone now,
    //      which is the answer that lets a journal be removed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(endTheServiceTheNoteNames(folder, instance)).toBe(true);
    // ```
    assert!(
        end_the_service_the_note_names(root.as_path(), INSTANCE),
        "the question a person's stop asks answers yes once the note's process is gone"
    );
}

/// What:
///  A service the note names but this command did not start is left alone.
/// Why:
///  The review of `567ae37198` (finding 3):
///  a manager's fallback ended whichever service the shared note named,
///  and a delayed scope of another command's start can be the one that bound the address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(endTheService(folder, instance, another)).toBe('not-ours'); expect(stillRunningAfter(service, A_SIGNAL_WOULD_HAVE_LANDED)).toBe(true);
/// ```
#[test]
#[cfg(target_os = "linux")]
fn a_service_this_command_did_not_start_is_left_alone() {
    let root: std::path::PathBuf = fixture("ended-not-ours");
    let mut service: Child = a_process_to_end();
    let pid: i32 = i32::try_from(service.id()).expect("a process number fits a note");
    let _note: std::path::PathBuf = note_for(root.as_path(), INSTANCE, pid);
    let another_commands_process: i32 =
        i32::try_from(std::process::id()).expect("a process number");
    assert_eq!(
        end_the_service(root.as_path(), INSTANCE, Some(another_commands_process)),
        Ended::NotOurs,
        "another command's service is not this command's to end"
    );
    assert!(
        still_running_after(&mut service, A_SIGNAL_WOULD_HAVE_LANDED),
        "the service that another start began is still running"
    );
    assert_eq!(
        end_the_service(root.as_path(), INSTANCE, Some(pid)),
        Ended::Sent,
        "the control ends its own process, which is what proves the window above held a live one"
    );
    let _ended: std::process::ExitStatus =
        wait_within(service, A_CHILD_ENDS_WITHIN).expect("the process ends inside the bound");
}

/// What:
///  A service the kernel refuses a handle for is not signalled at all.
/// Why:
///  The review of `567ae37198` (finding 4):
///  the proof and the signal are two operations,
///  and the descriptor is what closes the interval.
///  A door that fell back to the number would end this process,
///  so its survival is the control that the signal travels through the descriptor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// refuseTheNextDescriptors(1); expect(endTheService(folder, instance, pid)).toEqual({ kind: 'unproven', cause: 'the-process-could-not-be-held' }); expect(stillRunningAfter(service, A_SIGNAL_WOULD_HAVE_LANDED)).toBe(true);
/// ```
#[test]
#[cfg(target_os = "linux")]
fn a_service_without_a_handle_is_not_signalled() {
    let root: std::path::PathBuf = fixture("ended-unproven");
    let mut service: Child = a_process_to_end();
    let pid: i32 = i32::try_from(service.id()).expect("a process number fits a note");
    let _note: std::path::PathBuf = note_for(root.as_path(), INSTANCE, pid);
    // What: `refuse_the_next_descriptors(1)` arms the next descriptor the kernel would make to be refused instead.
    // Why: a sandbox that denies `pidfd_open` and permits everything else cannot be built here, so the kernel's answer is
    //     injected, as `process/member_signalled_through_its_pidfd_tests.rs` does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // refuseTheNextDescriptors(1);
    // ```
    monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::member_signalled_through_its_pidfd::refuse_the_next_descriptors(1);
    assert_eq!(
        end_the_service(root.as_path(), INSTANCE, Some(pid)),
        Ended::Unproven {
            cause: CauseOfAnUnprovenNote::ProcessCouldNotBeHeld,
        },
        "no handle is no signal"
    );
    assert!(
        still_running_after(&mut service, A_SIGNAL_WOULD_HAVE_LANDED),
        "a service the kernel gave no handle for is still running"
    );
    assert_eq!(
        end_the_service(root.as_path(), INSTANCE, Some(pid)),
        Ended::Sent,
        "the handle is made once the refusal is spent"
    );
    let _ended: std::process::ExitStatus =
        wait_within(service, A_CHILD_ENDS_WITHIN).expect("the process ends inside the bound");
}

/// What:
///  A note that names no living process is gone,
///  and the process that now holds its number is not signalled.
/// Why:
///  The note outlives a killed service,
///  and a number it names can belong to another process.
///  The kernel's answer for a member that is not there is `Gone`,
///  and the successor is untouched.
///  The note carries this boot,
///  so the birth is the fact that decides the process,
///  which is the state a killed service leaves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFileSync(note, `${successor.pid} ${identityOfBirth('linux:000000')}\n`); expect(endTheService(folder, instance, successor.pid)).toBe('gone'); expect(stillRunningAfter(successor, A_SIGNAL_WOULD_HAVE_LANDED)).toBe(true);
/// ```
#[test]
#[cfg(target_os = "linux")]
fn a_note_that_names_no_living_process_is_gone() {
    let root: std::path::PathBuf = fixture("ended-gone");
    let mut successor: Child = a_process_to_end();
    let pid: i32 = i32::try_from(successor.id()).expect("a process number fits a note");
    let note: std::path::PathBuf = pid_note(root.as_path(), INSTANCE);
    // What: `linux:000000` is a birth no living process has: the kernel's start ticks count from boot, and zero is no tick.
    // Why: the number must be one that a process really holds while its birth is another, which is the state a killed
    //     service leaves behind; `identity_of_birth` adds this boot, the PID namespace and the machine, so the note is
    //     the one this release writes and the birth is what the door then compares.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(note, `${pid} ${identityOfBirth('linux:000000')}\n`);
    // ```
    std::fs::write(
        note.as_path(),
        format!(
            "{pid} {}\n",
            crate::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::lock_holder_records::identity_of_birth("linux:000000")
        ),
    )
    .expect("a note of a birth that is not this process's");
    assert_eq!(
        end_the_service(root.as_path(), INSTANCE, Some(pid)),
        Ended::Gone,
        "the note names no process that is there"
    );
    assert!(
        still_running_after(&mut successor, A_SIGNAL_WOULD_HAVE_LANDED),
        "the process that holds the number is not the one the note named, and is not signalled"
    );
    // What: `kill()` ends the control's own successor, and `wait_within` reaps it inside `A_CHILD_ENDS_WITHIN`.
    // Why: the child must not outlive the control, and a wait without a bound is what the package's guard refuses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // successor.kill(); waitWithin(successor, A_CHILD_ENDS_WITHIN);
    // ```
    let _killed = successor.kill();
    let _ended: std::process::ExitStatus =
        wait_within(successor, A_CHILD_ENDS_WITHIN).expect("the successor ends inside the bound");
}
