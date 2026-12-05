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
//!  Where a service manager may be asked,
//!  that manager is asked and its units are what start the service,
//!  exactly as before
//!  (`service_provision.rs`),
//!  so a machine that has a manager behaves as it did.
//!  Where no manager may be asked,
//!  the wrapper starts the server itself
//!  (`service_server_start_by_the_wrapper.rs`),
//!  which is the base the whole design rests on:
//!  a machine with no service manager is a machine where a commit still lands.
//!  A start that another command of the same worktree is making is not a failure:
//!  this returns as provisioned and the submit's own connect wait takes over,
//!  because the other command is making the same service exist.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! provisioned = makeTheServiceExist(starter, provisioning, provisioned, timing);
//! ```

use crate::service_client_listen_and_ask_to_retire::START_WAIT;
use crate::service_host_of_a_worktree::ServiceHost;
use crate::service_messages::ClientFailure;
use crate::service_provision::{
    ProvisionHost,
    provision_when_needed,
};
use crate::service_server::Bind;
use crate::service_server_start_by_the_wrapper::start_within;
use crate::service_server_start_greeting::{
    GREETING_POLL,
    accepts,
};
use crate::service_server_start_what_a_start_needs::{
    ServerToStart,
    StartAttempt,
};
use std::time::{
    Duration,
    Instant,
};

/// What:
///  Makes sure the service exists,
///  once per command,
///  and gives whether it does.
/// Why:
///   A command that already made it exist asks nothing more,
///  and a worktree with no route to any service has nothing to make.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (provisioned) return true; const began = now(); const made = make(starter, provisioning); timing.provision += now() - began;
/// ```
pub(crate) fn make_the_service_exist(
    host: Option<&ServiceHost>,
    provisioning: Option<&ProvisionHost>,
    provisioned: bool,
    timing: &mut std::time::Duration,
) -> Result<bool, crate::commit_transaction::TransactionStop> {
    if provisioned {
        return Ok(true);
    }
    // What: A route to a manager provisions, and a route to nothing but this program starts the server itself.
    // Why:  The two states are the route's own decision (`landing/service_route.rs`), so this function never reads the
    //       environment to decide between them, and a control hands in the one its route chose.
    let Some(service_host) = host else {
        return provision_when_needed(provisioning, provisioned, timing);
    };
    let began: std::time::Instant = std::time::Instant::now();
    let made: Result<(), ClientFailure> = start_the_server(&service_host.server());
    *timing += began.elapsed();
    return match made {
        Ok(()) => Ok(true),
        Err(failure) => Err(crate::commit_transaction::client_stop(failure)),
    };
}

/// What:
///  Starts the server and reports a start that does not greet,
///  naming the file its output went to.
/// Why:
///   The one failure left on the commit path is a service the wrapper started that never came up,
///  and the only record of why is that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// switch (startWithin(server, START_WAIT)) { case 'greeted': case 'another-command': return; case 'did-not-greet': throw couldNotStart(log) }
/// ```
fn start_the_server(server: &ServerToStart) -> Result<(), ClientFailure> {
    return match start_within(server, START_WAIT) {
        StartAttempt::Greeted | StartAttempt::AnotherCommandStartsIt => Ok(()),
        StartAttempt::DidNotGreet(log) => {
            Err(ClientFailure::CouldNotStart(not_greeted(log.as_path())))
        }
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
    let ended: crate::service_ended_through_a_pinned_handle::Ended =
        crate::service_ended_through_a_pinned_handle::end_the_service(
            server.directory().as_path(),
            server.instance.as_str(),
            None,
        );
    // What: `matches!` asks whether the kernel took the signal for the note's process.
    // Why:  only an ending this command made is followed by a start; a note naming nobody is a service nothing here can end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (ended !== 'sent') return false;
    // ```
    if !matches!(
        ended,
        crate::service_ended_through_a_pinned_handle::Ended::Sent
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
    if !the_address_is_free_within(&server.address, START_WAIT) {
        return false;
    }
    // What: `matches!` asks whether the start this command made greeted.
    // Why:  a fresh service that never greets is the state the caller's failure is about, and it is not a replacement.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return startWithin(server, START_WAIT) === 'greeted';
    // ```
    return matches!(start_within(server, START_WAIT), StartAttempt::Greeted);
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
///   in `invocation/management_service_stop.rs` `free_within`;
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

/// What:
///  The words for a start that sent no greeting,
///  which name the file the service's output went to.
/// Why:
///   A person whose commit failed this way has one thing to read,
///  and a message that named nothing about the service is what sent them looking for a service that does not exist.
///  Removing the address beside the log is the remedy for a socket file a killed service left,
///  because a service binds over a stale file and refuses a directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// notGreeted('/run/user/1000/monochromatic-git-policy-cli/3f9a.log') // 'the commit service was started and sent no greeting ...'
/// ```
pub(crate) fn not_greeted(log: &std::path::Path) -> String {
    return format!(
        "the commit service of this worktree was started and sent no greeting within {} seconds, so this commit was not \
         made. Its output is in {}; if it says nothing, remove that file and the address beside it and run the commit \
         again.",
        START_WAIT.as_secs(),
        log.display()
    );
}

/// Controls of the start a commit makes stay out of the release executable.
#[cfg(test)]
#[path = "service_commit_starts_the_server_tests.rs"]
mod tests;
