//! What:
//!  The calls a unit's stop asks of the account's manager:
//! the wait a phase of calls gets,
//! the stop of one unit and of nothing that requires it,
//! and the one implementation of them over the manager's own client.
//! Why:
//!  A service stops its own socket,
//!  and the command that starts a service stops the socket an earlier release loaded;
//!  both ask the same manager the same two calls,
//!  and both are written so a control records the call instead of reaching a real manager
//!  (`service_unit_manager_recorder_test_support.rs`).
//!  The trait hides the bus behind those two calls,
//!  so a control of a stop needs no bus and no manager program.
//!  The manager is a machine's own service manager and no part of this program's dependency:
//!  the commit service is started,
//!  found,
//!  replaced and stopped by the wrapper itself
//!  (`doc/decision/cli-git-commit-service-needs-no-service-manager-owner-answers-2026-11-12.md`,
//!  `:94` to `:100`),
//!  and what still asks a manager is a stop of a unit that exists.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! interface Manager { within(wait: number): void; stopAlone(unit: string): void /* throws CallError */ }
//! class TheBus implements Manager { /* the client's own stop */ }
//! ```

use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::talking_to_the_per_person_service_manager_over_the_session_bus::systemd_dbus::Bus;
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::talking_to_the_per_person_service_manager_over_the_session_bus::systemd_dbus_manager_calls_and_error_names::NO_SUCH_UNIT;
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::talking_to_the_per_person_service_manager_over_the_session_bus::systemd_dbus_wire_format::CallError;
use std::time::Duration;

/// What:
///  The manager a unit's stop is asked of,
///  as the two calls such a stop makes.
/// Why:
///  A stop asks the manager for its time and then one unit,
///  so a control can stand in for a manager by recording those two calls
///  and can prove what a refused stop answers without a manager.
pub(crate) trait Manager {
    /// Gives the calls that follow `wait` from now in all,
    /// so a phase of calls has one time of its own.
    fn within(
        &mut self,
        wait: Duration,
    );
    /// Stops one unit and none of the units that require it.
    fn stop_alone(
        &mut self,
        unit: &str,
    ) -> Result<(), CallError>;
}

/// What:
///  The manager's own client as the manager a stop asks.
/// Why:
///  this is the one implementation a real command uses,
///  so the two calls above reach the user manager through the session bus
///  and nothing else of the client is reachable from a stop.
impl Manager for Bus {
    fn within(
        &mut self,
        wait: Duration,
    ) {
        Bus::within(self, wait);
    }

    fn stop_alone(
        &mut self,
        unit: &str,
    ) -> Result<(), CallError> {
        return Bus::stop_unit_alone(self, unit);
    }
}

/// What:
///  `fn stop_one_unit_alone(manager, unit)` stops `unit` and nothing that requires it,
///  and answers a unit the manager does not hold as stopped already.
/// Why:
///  two stops of this program's own make the same call,
///  and a unit that is gone is the state the caller wanted:
///  a refusal that says the manager holds no such unit is no failure of the stop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stopOneUnitAlone(manager: Manager, unit: string) { try { manager.stopAlone(unit); } catch (error) { if (error.name !== NO_SUCH_UNIT) throw error; } }
/// ```
pub(crate) fn stop_one_unit_alone(
    manager: &mut dyn Manager,
    unit: &str,
) -> Result<(), CallError> {
    // What: the stop, or the one refusal that is the state the caller wanted.
    // Why:  a unit the manager unloaded is stopped already, and every other refusal is the caller's to report.
    return match manager.stop_alone(unit) {
        Err(CallError::Manager {
            name,
            ..
        }) if name == NO_SUCH_UNIT => Ok(()),
        other => other,
    };
}
