//! What:
//!  Whether the commit service of an instance is gone,
//!  which is what lets the journal it writes be removed.
//! Why:
//!   A service killed at any instruction ends without answering anything,
//! and one that was asked to retire answers before it ends (`service_client_listen_and_ask_to_retire.rs`),
//! so the answer a stop gives is not the answer that nothing writes any more.
//! The sweep of removed worktrees and the removal a person runs both ask this before they remove a journal
//! (`service_units_of_removed_worktrees.rs`,
//! `worktree_removal_stops_units.rs`),
//! and a journal whose service may still run keeps the note and the socket file that name its instance,
//! so a later sweep finishes the removal instead of a record being deleted under a running writer.
//!  There is no service manager to ask:
//!  a service is started by the command that needs one
//! (`service_server_start_by_the_wrapper.rs`),
//! so the answer is read from the records the service and the wrapper leave beside its address.
//!  Three records answer it,
//!  and each one is a way a service says it is there:
//! the note that names the service's process (`service_server_pid_note_of_an_instance.rs`),
//! the address itself (`service_address_of_a_worktree.rs`),
//! and the claim a takeover of that address holds (`service_address_takeover_claim.rs`).
//!  A note that names a living process is a service that is there.
//! A note that is missing or names no living process is not proof on its own:
//! a service writes its note after it binds,
//! so a service that has bound its address and has not yet written its note is a live writer with no note,
//! and reading that absence as an end let a sweep remove a live journal
//! (the review of `567ae37198`,
//!  finding 1).
//!  So the address answers second:
//! a bound socket accepts a connection whether or not it will greet,
//! and a file a killed service left behind refuses one or is not there.
//!  The claim answers third:
//! the microseconds a takeover spends between removing a dead socket file and binding its own
//! are an address that answers nothing while a service is arriving,
//! and a claim another process holds is that arrival.
//!  Anything the kernel answers with that this reading cannot see is not an end,
//! and a claim this command cannot take proves nothing either:
//! the caller then keeps the journal,
//!  the note and the address for the next sweep.
//!  Bounded by `SERVICE_GONE_AFTER_A_STOP`:
//! a service that outlasts the wait just keeps its journal for a later sweep.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! serviceIsGone(runtimeDir, instance) // true only when nothing of the instance is there
//! ```

use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::holder_identity_parts_and_the_readers_own_facts::{
    HolderParts,
    split_identity,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_address_of_a_worktree::socket_address_of;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::SOCKET_DIRECTORY;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_pid_note_of_an_instance::{
    path as pid_note,
    read as read_note,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_address::Bind;
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::{
    SERVICE_GONE_AFTER_A_STOP,
    WARM_REQUEST_CONNECT_CEILING,
};
use std::path::{
    Path,
    PathBuf,
};
use std::time::{
    Duration,
    Instant,
};

/// How often the records are read again while they say a service is there.
/// Why:
///   The interval the retirement of an earlier service polls at,
/// which is short against every stop and long against the kernel's own work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVICE_GONE_POLL = 50; // milliseconds
/// ```
const SERVICE_GONE_POLL: Duration = Duration::from_millis(50);

/// What:
///  Whether no record of this instance says a service is there,
///  read at most `SERVICE_GONE_AFTER_A_STOP` from now.
/// Why:
///   A service that was ended is a process the kernel takes a moment to end,
/// and its note names it until it is gone:
/// the answer is the instant its records agree,
/// which is the end of that moment and not the end of the signal.
/// A note that is not there is no proof on its own,
/// so the address and the claim are read too.
///  Bounded:
/// a service that outlasts the wait keeps its journal for a later sweep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function serviceIsGone(runtimeDir, instance) { const deadline = now() + SERVICE_GONE_AFTER_A_STOP; while (aServiceIsThere(runtimeDir, instance)) { if (now() >= deadline) return false; sleep(min(POLL, deadline - now())); } return true; }
/// ```
pub(crate) fn service_is_gone(
    runtime_dir: &Path,
    instance: &str,
) -> bool {
    // The instant this answer is given up at.
    let deadline: Instant = Instant::now() + SERVICE_GONE_AFTER_A_STOP;
    loop {
        // `!a_service_is_there(...)` is the whole answer: no record of the instance says a service is there.
        if !a_service_is_there(runtime_dir, instance) {
            return true;
        }
        // The reading of this process's clock now.
        let now: Instant = Instant::now();
        if now >= deadline {
            return false;
        }
        // `saturating_duration_since` is TS's `Math.max(0, deadline - now)`: a clock that stepped past the deadline
        //  waits nothing, and `min` keeps the last look one poll before it.
        std::thread::sleep(SERVICE_GONE_POLL.min(deadline.saturating_duration_since(now)));
    }
}

/// What:
///  Whether any of the instance's three records says a service is there:
///  its note,
///  its address,
///  or the claim on that address.
/// Why:
///   This is one look,
///  without a wait:
/// the wait belongs to the question that removes a journal,
/// and the removal of the files asks this same look at the instant it removes them.
///  A record this command cannot read answers "there",
///  because a fact it cannot see is not an end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// aServiceIsThere(runtimeDir, instance) // noteNamesALivingProcess(...) || addressState(...) !== 'nothing' || takeoverInFlight(...)
/// ```
pub(crate) fn a_service_is_there(
    runtime_dir: &Path,
    instance: &str,
) -> bool {
    // The folder the service keeps its note in: the address's own folder under the runtime directory.
    let socket_directory: PathBuf = runtime_dir.join(SOCKET_DIRECTORY);
    if a_note_names_a_living_process(socket_directory.as_path(), instance) {
        return true;
    }
    // The address the service of this instance is asked at, as a path or as a name.
    let address: Bind = socket_address_of(runtime_dir, instance);
    match address_state(&address) {
        // The kernel refused the connection or the address is not there: nothing is bound.
        AddressState::Nothing => {}
        // A process holds the address, or the kernel's answer is one this reading cannot use as an end.
        AddressState::Serves | AddressState::CannotTell => return true,
    }
    return a_takeover_is_in_flight(&address);
}

/// What:
///  Whether the note beside an instance's address still names the process it named when it was written.
/// Why:
///  A process number alone is reused by the kernel,
///  and the birth identity at the front of the note's identity is what says the number still names that process;
///  the note is removed only as the service's own run ends (`TheNoteOfThisRun`,
///  in `service_server_pid_note_of_an_instance.rs`),
///  so a note that names no living process is a service that ended or was killed.
///  The identity goes on with the boot it was written in,
///  the PID namespace and the machine,
///  which the ending proves before any signal (`service_ended_through_a_pinned_handle.rs`),
///  and this question is about the birth alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const note = readNote(pidNote(dir, instance)); note !== undefined && birthIdentity(note.pid) === splitIdentity(note.identity).birth
/// ```
fn a_note_names_a_living_process(
    socket_directory: &Path,
    instance: &str,
) -> bool {
    // The note of this instance, read as the process and the identity it names.
    let named = read_note(pid_note(socket_directory, instance).as_path());
    let Some(service) = named else {
        return false;
    };
    // What: The birth identity the kernel holds for that number now, `None` when no process has that number.
    // Why:  it is compared with the birth the note holds, and a reused number carries another one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const birth = processBirthIdentity(note.pid); birth !== undefined && birth === splitIdentity(note.identity).birth
    // ```
    let born: Option<String> =
        monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::telling_one_process_from_a_reused_number::process_birth_identity(i64::from(service.pid))
            .ok()
            .flatten();
    // What: the first part of the note's identity, which is the birth the kernel records for a process.
    // Why:  the identity goes on with the boot, the PID namespace and the machine,
    //       so a comparison of the whole text with a birth would never agree and every service would read as gone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const birthOfTheNote = splitIdentity(service.identity).birth;
    // ```
    let parts: HolderParts<'_> = split_identity(service.identity.as_str());
    return born.as_deref() == Some(parts.birth);
}

/// What:
///  What the kernel answers about one address,
///  in the three answers a caller must keep apart.
/// Why:
///  "Nothing holds it" and "this command cannot see what holds it" are different facts,
/// and only the first lets a journal be removed
/// (the review of `567ae37198`,
///  finding 1).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AddressState = 'serves' | 'nothing' | 'cannot-tell';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum AddressState {
    /// A process holds the address:
    /// the connection was made,
    /// or its queue is full and it took none.
    Serves,
    /// No process holds it:
    /// the socket is not there,
    /// or the kernel refused the connection.
    Nothing,
    /// The kernel answered with something that says neither.
    CannotTell,
}

/// What:
///  Which of the three answers this address gives now.
/// Why:
///  The refusal and the missing socket are the two forms "nothing is bound" takes,
/// and every other error is a fact this reading cannot use as an end.
///  The connect is bounded by the ceiling this crate gives a courtesy look at a service:
/// a queue that is full for that long is still a process holding the address,
/// and the question itself waits no longer than `SERVICE_GONE_AFTER_A_STOP` for its answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const error = tryConnect(address, 250); error?.code === 'ECONNREFUSED' || error?.code === 'ENOENT' ? 'nothing' : error === undefined ? 'serves' : 'cannot-tell'
/// ```
pub(crate) fn address_state(address: &Bind) -> AddressState {
    // The connect's own answer: the stream it made, or the error the kernel refused it with.
    let connected = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_client_connect_within_a_bound::connect_within_for(
        address,
        WARM_REQUEST_CONNECT_CEILING,
    );
    return match connected {
        // The connection was made, which is a process holding the address.
        Ok(_stream) => AddressState::Serves,
        // A full queue is a process that holds the address and takes no more this instant.
        Err(error) if error.kind() == std::io::ErrorKind::TimedOut => AddressState::Serves,
        // A refusal is a socket file nothing listens at.
        Err(error) if error.kind() == std::io::ErrorKind::ConnectionRefused => {
            AddressState::Nothing
        }
        // A path address with no socket file, and an abstract name nothing holds.
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => AddressState::Nothing,
        // Every other refusal says neither that it is held nor that it is free.
        Err(_refused_for_another_reason) => AddressState::CannotTell,
    };
}

/// What:
///  Whether a process is taking this address over at this instant.
/// Why:
///  A takeover removes a dead socket file and binds its own in two system calls,
/// and an address between them answers nothing while a service is arriving:
/// the claim `service_address_takeover_claim.rs` grants one process at a time is the record of that moment,
/// and a claim file nobody holds is the leftover a command killed inside it leaves.
///  The probe is a claim taken and given back at once:
/// a leftover file is removed by that,
/// and a file another process holds answers for it.
/// No file is made where none is there,
/// and an abstract name has no file a claim could be made on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// address.kind === 'path' && exists(claimPath(address.path)) ? claim(address.path).answer !== 'held' : false
/// ```
fn a_takeover_is_in_flight(address: &Bind) -> bool {
    // What: The address as a file, or nothing when it is an abstract name that leaves no file behind.
    // Why:  a claim is held on a file, and a name has none.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const socket = address.kind === 'path' ? address.path : undefined; if (socket === undefined) return false;
    // ```
    let Bind::Path(socket) = address else {
        return false;
    };
    // The claim file this address's takeovers are serialised on.
    let claim_file: PathBuf =
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_address_takeover_claim::path(socket.as_path());
    // What: `exists` asks the file system whether anything stands there, and creates nothing.
    // Why:  a probe of an address no takeover ever touched costs one read and writes nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!existsSync(claimFile)) return false;
    // ```
    if !claim_file.exists() {
        return false;
    }
    // What: `claim` takes the kernel's claim on that file without waiting, or answers that another process has it.
    // Why:  that answer is the fact this reading wants;
    //       the claim a leftover file held is given back and its file removed as this value is dropped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const taken = claim(socket);
    // ```
    return match crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_address_takeover_claim::claim(socket.as_path()) {
        // A claim this call took is a file nobody held: it was a leftover, and it is gone as this value is dropped.
        Ok(crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_address_takeover_claim::Claim::Held(_held)) => false,
        // Another process holds it: a service is arriving at this address.
        Ok(crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_address_takeover_claim::Claim::AnotherProcessTakesOver) => true,
        // A claim that could not be made proves nothing, so the caller keeps the journal for a later sweep.
        Err(_cannot_claim) => true,
    };
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "service_is_gone_after_a_stop_tests.rs"]
mod tests;
