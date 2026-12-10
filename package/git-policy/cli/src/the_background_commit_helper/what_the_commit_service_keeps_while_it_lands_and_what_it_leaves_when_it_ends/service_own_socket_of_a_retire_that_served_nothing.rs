//! What:
//!  Stops this service's own socket when the service was retired before it served anything.
//! Why:
//!   A client of another release asks this service to retire,
//! and the manager starts the service again for that client's next
//!  connection,
//! so a client that retries every hundred milliseconds starts and retires one service after another until the
//!  manager's start limit ends the unit as failed
//! (`doc/troubleshooting/`,
//! the install of `0.6.1-alpha.21` on
//!  2026-11-13).
//! A service that has served nothing has nothing to protect by staying,
//! and a socket that is stopped cannot start it
//!  again;
//! the client's own wait starts the unit when it finds it inactive,
//! which is its documented repair
//!  (`service_client_reach_service.rs`).
//! Only the socket is stopped,
//! and in the mode that leaves the service alone:
//! this process is already
//!  ending,
//! and a stop of its own unit from inside would signal it before it finished what it was doing.
//! A manager that cannot
//!  be asked only logs,
//! and the next command in that worktree starts the service again.
//!  The manager call here is kept for one stop and names it:
//! the socket unit an earlier release loaded for this instance,
//! which is the only thing that can start this release's service again behind a client that keeps retiring it.
//! A service this release started has no unit,
//! so its own address goes as this process ends and the next command starts a service itself.
//! The stop of an earlier release's units is round C2's
//! (`service_server_earlier_release_units.rs`),
//! and this call goes when that file owns it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! stopOwnSocketBeforeServingAnything(instance) // true: the socket was stopped
//! ```

use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::socket_unit_instance;
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::talking_to_the_per_person_service_manager_over_the_session_bus::systemd_dbus::Bus;
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::talking_to_the_per_person_service_manager_over_the_session_bus::systemd_dbus_manager_calls_and_error_names::EXCHANGE_WAIT;
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::talking_to_the_per_person_service_manager_over_the_session_bus::systemd_dbus_session_address::session_bus_path;
use crate::the_background_commit_helper::talking_to_the_systemd_user_manager::systemd_dbus_the_calls_a_stop_asks::stop_one_unit_alone;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::log;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::warn;

/// What:
///  Stops the socket of `instance` when this service is of one and was retired before it served anything.
/// Why:
///   The unit's socket is what starts the service for every arriving connection,
/// so a service that keeps exiting at once keeps the socket
///  starting it,
/// and the manager's start limit turns that into a unit that stays failed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// stopOwnSocketBeforeServingAnything(instance)
/// ```
pub fn stop_own_socket_before_serving_anything(instance: &str) -> bool {
    // What:     the two facts a manager is reached by, read in the one place this crate reads them.
    // Why:      a build made for tests answers only what a control handed in, so a test process stops no socket of
    //           this account's (issue 6586).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const runtime = session.runtimeDirectory(); if (!runtime) return false;
    // ```
    let Some(runtime_dir) =
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::session_runtime_directory_and_bus_address::runtime_directory()
    else {
        return false;
    };
    let address: Option<String> =
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::session_runtime_directory_and_bus_address::bus_address();
    let Some(socket) = session_bus_path(address.as_deref(), Some(runtime_dir.as_path())) else {
        warn(format!(
            "this commit service of {instance} was retired before it served anything, but no session bus was found to stop its socket, so a connection starts it again"
        ).as_str());
        return false;
    };
    let mut bus: Bus = match Bus::connect(socket.as_path(), EXCHANGE_WAIT) {
        Ok(connected) => connected,
        Err(error) => {
            warn(format!(
                "this commit service of {instance} was retired before it served anything, but the session bus could not be reached ({error:?}) to stop its socket, so a connection starts it again"
            ).as_str());
            return false;
        }
    };
    bus.within(EXCHANGE_WAIT);
    return match stop_one_unit_alone(&mut bus, socket_unit_instance(instance).as_str()) {
        Ok(()) => {
            log(format!(
                "this commit service of {instance} was retired before it served anything, and it stopped its own socket so no connection starts it again"
            ).as_str());
            true
        }
        Err(error) => {
            warn(format!(
                "the socket of this commit service of {instance} was not stopped ({error:?}), so a connection starts the service again"
            ).as_str());
            false
        }
    };
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "service_own_socket_of_a_retire_that_served_nothing_tests.rs"]
mod tests;
