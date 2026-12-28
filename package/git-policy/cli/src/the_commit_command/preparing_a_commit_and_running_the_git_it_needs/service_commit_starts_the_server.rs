//! What:
//!  The first thing a commit does about the service when it needs one:
//!  makes sure the worktree's service exists,
//!  starting it when nothing answers,
//!  and says why when it does not come up.
//! Why:
//!   A commit that never reaches the service (a declined one,
//!  one a policy blocked,
//!  one abandoned in the editor) must not start one,
//!  so this runs at the first submission and nowhere else,
//!  and its time is the timing record's `provisionMs`.
//!  The start itself is the wrapper's own
//!  (`service_server_start_by_the_wrapper.rs`),
//!  which is the base the whole design rests on:
//!  a machine with no service manager is a machine where a commit still lands.
//!  A start that another command of the same worktree is making is not a failure:
//!  this returns as made and the submit's own connect wait takes over,
//!  because the other command is making the same service exist.
//!  A route whose address another program made has no host,
//!  and then this command starts nothing and the submit's connect is all there is to do.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! provisioned = makeTheServiceExist(the.host, provisioned, timing);
//! ```

use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_the_failures_a_person_can_meet::ClientFailure;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_client_listen_and_ask_to_retire::start_wait;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_host_of_a_worktree::ServiceHost;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_binding::Bind;
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_server_start_by_the_wrapper::{
    start_the_server_of,
    start_within,
};
use crate::names_kept_from_the_earlier_release::talking_to_the_running_commit_service_and_retiring_the_units_an_earlier_release_left::service_server_start_greeting::{
    GREETING_POLL,
    accepts,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_start_what_a_start_needs::{
    ServerToStart,
    StartAttempt,
};
use std::time::{
    Duration,
    Instant,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::warn;

/// What:
///  Makes sure the service exists,
///  once per command,
///  and gives whether there is nothing more to do.
/// Why:
///   A command that already made it exist asks nothing more,
///  and a worktree whose route names no host starts nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (provisioned) return true; if (host === undefined) return provisioned; const began = now(); make(host.server()); timing.provision += now() - began; return true;
/// ```
pub(crate) fn make_the_service_exist(
    host: Option<&ServiceHost>,
    provisioned: bool,
    timing: &mut std::time::Duration,
) -> Result<bool, crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::commit_transaction::TransactionStop>{
    if provisioned {
        return Ok(true);
    }
    // What: A route with no host names an address another program made, and a command that starts nothing has nothing more
    //       to do about it.
    // Why:  The route's own decision says which of the two states this is (`asking_the_commit_service_to_save_a_commit/sending_a_commit_request_to_the_service_and_starting_it/service_route.rs`), so this function
    //       never reads the environment to decide, and a control hands in the route it chose.
    let Some(service_host) = host else {
        return Ok(provisioned);
    };
    let began: std::time::Instant = std::time::Instant::now();
    let made: Result<(), ClientFailure> = start_the_server_of(service_host);
    *timing += began.elapsed();
    return match made {
        Ok(()) => Ok(true),
        Err(failure) => Err(crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::commit_transaction::client_stop(failure)),
    };
}

/// What:
///  Ends the service that answered nothing at this worktree's address,
///  and starts this release's server,
///  and answers whether the fresh service greeted.
/// Why:
///  A command that waited the whole start wait at an address that takes connections has met one thing:
///  a service that stopped inside its own process.
///  No service manager has to repair it:
///  the note the service writes names the one process to end (`service_ended_through_a_pinned_handle.rs`),
///  and this release's own start is what replaces it (`service_server_start_by_the_wrapper.rs`).
///  A note that names no live process is a service this command cannot name,
///  which is what an address that is a name leaves beside its socket;
///  nothing is started then,
///  because something else still holds that address.
///  A note of another boot names no process here either,
///  so nothing is ended and nothing is started over it,
///  and one line of this command's log says which boot the note names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// replaceTheStoppedService(server) // true when a fresh service of this release greeted
/// ```
pub(crate) fn replace_the_stopped_service(server: &ServerToStart) -> bool {
    // What: `end_the_service` sends `SIGKILL` through a descriptor the kernel made for the process the note proves.
    // Why:  the number may be reused between a read and a signal, and the descriptor names one process for good.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ended = endTheService(server.directory, server.instance, undefined);
    // ```
    let ended: crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_ended_through_a_pinned_handle::Ended =
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_ended_through_a_pinned_handle::end_the_service(
            server.directory().as_path(),
            server.instance.as_str(),
            None,
        );
    // What: a note of another boot is answered with one line of this command's log.
    // Why:  a note a boot that has ended wrote names no process of this boot,
    //       so the service that answered nothing is not ended and nothing is started over it,
    //       and a person reading only the commit's failure would not know which of the two states they are in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (ended === 'another-boot') { warn(`the note beside ${note} names another boot, so no service was replaced`); return false; }
    // ```
    if matches!(
        ended,
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_ended_through_a_pinned_handle::Ended::AnotherBoot
    ) {
        // What: the note's own path, which is the file a person looks at to see the boot it names.
        // Why:  the line names what the boot was read out of, and not a folder a reader would have to search.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const note = pidNote(server.directory, server.instance);
        // ```
        let note: std::path::PathBuf = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_pid_note_of_an_instance::path(
            server.directory().as_path(),
            server.instance.as_str(),
        );
        warn(format!(
            "the commit service of this worktree (instance {}) was not ended: the note beside its address ({}) names another boot, so no process of this boot was signalled and no service is started over one this command cannot prove",
            server.instance,
            note.display()
        ).as_str());
        return false;
    }
    // What: `matches!` asks whether the kernel took the signal for the note's process.
    // Why:  only an ending this command made is followed by a start; a note naming nobody is a service nothing here can end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (ended !== 'sent') return false;
    // ```
    if !matches!(
        ended,
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_ended_through_a_pinned_handle::Ended::Sent
    ) {
        return false;
    }
    // What: The address is waited for, under `START_WAIT`, to stop taking connections.
    // Why:  the kernel closes the killed process's socket a moment after the signal is taken, and a start that looked at
    //       the address first would read a service that is leaving as another command's start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!theAddressIsFreeWithin(server.address, START_WAIT)) return false;
    // ```
    if !the_address_is_free_within(&server.address, start_wait()) {
        return false;
    }
    // What: `matches!` asks whether the start this command made greeted.
    // Why:  a fresh service that never greets is the state the caller's failure is about, and it is not a replacement.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return startWithin(server, START_WAIT) === 'greeted';
    // ```
    return matches!(start_within(server, start_wait()), StartAttempt::Greeted);
}

/// What:
///  Waits until nothing takes a connection at `address`,
///  bounded by `bound`,
///  and answers whether it became free.
/// Why:
///   A service ended by a signal stops taking connections a moment later,
///   so this is a wait and not one look.
///   The bound is the caller's own,
///   and the cadence is the start's own (`GREETING_POLL`),
///   so nothing here adds a number to the waits the package already keeps.
///   Round A4's own stop asks the same question the same way,
///   in `what_happens_when_you_type_a_command/reading_a_typed_command_and_deciding_what_runs/management_service_stop.rs` `free_within`;
///   a service's own folder cannot use that file,
///   whose place is above this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// theAddressIsFreeWithin(address, bound) // true when nothing accepts at the address before the bound
/// ```
fn the_address_is_free_within(
    address: &Bind,
    bound: Duration,
) -> bool {
    // What: `Instant::now() + bound` is the fixed moment this wait ends, kept as an instant rather than a count of looks.
    // Why:  a deadline compared with the clock cannot be stretched by the looks between two of them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const deadline = Date.now() + bound;
    // ```
    let deadline: Instant = Instant::now() + bound;
    loop {
        // What: `accepts` connects once and answers whether any process holds the address.
        // Why:  nothing accepting is the state this wait is for, and it is the start's own question.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!accepts(address)) return true;
        // ```
        if !accepts(address) {
            return true;
        }
        // What: `Instant::now() >= deadline` reads the clock once per look and ends the wait at its bound.
        // Why:  a service that never stops taking connections must not hold the command for ever.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (Date.now() >= deadline) return false;
        // ```
        if Instant::now() >= deadline {
            return false;
        }
        std::thread::sleep(GREETING_POLL);
    }
}

/// Controls of the start a commit makes stay out of the release executable.
#[cfg(test)]
#[path = "service_commit_starts_the_server_tests.rs"]
mod tests;
