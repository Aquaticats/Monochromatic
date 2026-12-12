//! What:
//!  A client of the user session bus,
//! on `zbus` 6 and the process's runtime:
//! connect,
//! authenticate as the current user,
//! and ask `org.freedesktop.systemd1.Manager` to stop one unit and to answer a unit's state,
//! each call bounded by one deadline for the whole exchange.
//! Why:
//!  The wrapper is whole on a machine with no service manager,
//! and on one that has it,
//! no commit depends on it:
//! the commit service is started,
//!  found,
//!  replaced and stopped by the wrapper itself,
//!  as Bazel's client does with its server
//! (`doc/decision/cli-git-commit-service-needs-no-service-manager-owner-answers-2026-11-12.md`,
//! `:94` to `:100`).
//! The one act left to ask a manager for is the forced removal's stop of a locked holder's unit,
//! which the owner's answer of 2026-11-23 lets the wrapper ask for
//! (`doc/decision/cli-git-zfs-step-17-forced-and-cancelled-removal-designs-accepted.md`,
//! "A holder whose copy is locked (V10)"),
//! and the state read that says whether that unit is at rest afterwards.
//! The supported surface of the manager is its D-Bus API (`org.freedesktop.systemd1(5)`),
//! reached through the session bus;
//! the manager's own private socket is documented as private to systemd.
//! So this client asks for `StopUnit`,
//!  for `GetUnit`,
//! and for one property read of the object that answers;
//! no start,
//! restart or reset of a unit is asked here,
//! because no enhancement writes a unit file or asks for a reload
//! (`doc/decision/cli-git-commit-service-needs-no-service-manager-owner-answers-2026-11-12.md`,
//! `:134` to `:143`).
//! `Reload` is deliberately absent:
//! it makes the manager re-read every unit it holds,
//! so its cost grows with
//!  everything else the manager runs and it holds the manager's own event loop while it lasts
//! (`doc/troubleshooting/plasma-session-ended-after-service-manager-timeouts.md`).
//! Nothing here may ask for it.
//! The owner chose `zbus` 6 over the
//!  hand-written client that stood here (2026-11-07:
//! "zbus 6,
//! and I suppose the lack of a blocking api can be worked around."):
//!  `zbus` 6 has no blocking client,
//! so the calls of this synchronous face enter the process's runtime
//!  (`foundation/lazy_runtime.rs`),
//! which builds on the first need,
//! until their callers are asynchronous (plan step T11).
//! A
//!  connection kept between calls keeps its reading tasks on the runtime's workers,
//! so a `Bus` is usable across the waits of a
//!  caller.
//! The hand-written wire format (`systemd_dbus_wire_format.rs`) is read from outside this crate by the fuzz target,
//! which the format's own file names,
//! so it stays until step T13 removes it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const bus = await connect(address, 5000); await bus.stopUnit('cli-git.socket'); // throws with the error name
//! ```
//!
//! The names it calls the manager by are `systemd_dbus_manager_calls_and_error_names.rs`,
//! what a failed exchange means is `systemd_dbus_failures.rs`,
//! and where the bus listens is `systemd_dbus_session_address.rs`.
//!

use super::systemd_dbus_failures::{
    malformed,
    remaining,
    zbus_failure,
};
use super::systemd_dbus_manager_calls_and_error_names::{
    PROPERTIES_INTERFACE,
    UNIT_INTERFACE,
    UNKNOWN_OBJECT,
};
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::talking_to_the_per_person_service_manager_over_the_session_bus::systemd_dbus_manager_calls_and_error_names::MANAGER_INTERFACE;
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::talking_to_the_per_person_service_manager_over_the_session_bus::systemd_dbus_manager_calls_and_error_names::MANAGER_NAME;
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::talking_to_the_per_person_service_manager_over_the_session_bus::systemd_dbus_manager_calls_and_error_names::MANAGER_PATH;
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::talking_to_the_per_person_service_manager_over_the_session_bus::systemd_dbus_manager_calls_and_error_names::NO_SUCH_UNIT;
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::talking_to_the_per_person_service_manager_over_the_session_bus::systemd_dbus_manager_calls_and_error_names::STOP_ALONE_MODE;
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::talking_to_the_per_person_service_manager_over_the_session_bus::systemd_dbus_wire_format::CallError;
use std::path::Path;
use std::time::{
    Duration,
    Instant,
};

/// What:
///  A connected bus:
///  the connection has authenticated and said `Hello`,
///  and every call that follows shares what is left of its deadline.
/// Why:
///  `zbus`'s connection builder performs the handshake and `Hello`,
///  so a caller holding a `Bus` holds a bus that has answered,
///  and the reading tasks of the connection live as long as this value does.
pub struct Bus {
    /// The connection;
    /// its reading tasks run on the process's runtime for as long as this value lives.
    connection: zbus::Connection,
    /// When the calls that follow must have ended.
    deadline: Instant,
}

/// What:
///  Runs `work` on the process's runtime and gives up when `deadline` has passed.
/// Why:
///  One deadline covers the connect (the handshake and `Hello` are inside the connection's build) and each call,
/// so a bus that
///  accepts and says nothing never holds a commit longer.
/// A call from inside the runtime is refused with a plain connection error
///  rather than waiting for the runtime from within it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await Promise.race([work, delay(deadline - now)]).catch(() => { throw timedOut });
/// ```
fn bounded<T, F>(
    deadline: Instant,
    work: F,
) -> Result<T, CallError>
where
    F: std::future::Future<Output = Result<T, CallError>>,
{
    let left: Duration = remaining(deadline)?;
    let outcome = monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(async move {
        return match tokio::time::timeout(left, work).await {
            Ok(result) => result,
            Err(_elapsed) => Err(CallError::TimedOut),
        };
    });
    return match outcome {
        Ok(result) => result,
        Err(refusal) => Err(CallError::Connection(refusal.to_string())),
    };
}

impl Bus {
    /// What:
    ///  Connects to the bus socket,
    /// authenticates as the current user and says `Hello`,
    /// all within `wait`.
    /// Why:
    ///   The deadline of the whole exchange starts here,
    /// so every later call shares what is left of it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const bus = await Bus.connect(path, 20000)
    /// ```
    pub fn connect(
        socket: &Path,
        wait: Duration,
    ) -> Result<Bus, CallError> {
        let deadline: Instant = Instant::now() + wait;
        let address: String = format!("unix:path={}", socket.display());
        let connection: zbus::Connection = bounded(deadline, async move {
            return zbus::connection::Builder::address(address.as_str())
                .build()
                .await
                .map_err(zbus_failure);
        })?;
        return Ok(Bus {
            connection,
            deadline,
        });
    }

    /// What:
    ///  Gives the calls that follow `wait` from now,
    /// replacing what was left of the time the connection was given.
    /// Why:
    ///   The time of the connection bounds a stuck bus,
    /// but a caller that spends time between calls (waiting for a service to
    ///  stop) must bound each phase by its own budget:
    /// a slow phase must not make the next one fail,
    /// and a query must not run
    ///  past the phase it belongs to.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// bus.within(10000) // the next calls may take ten seconds in all
    /// ```
    pub fn within(
        &mut self,
        wait: Duration,
    ) {
        self.deadline = Instant::now() + wait;
    }

    /// What:
    ///  One method call of the user manager with `body` as its arguments,
    /// answered by the reply that belongs to it.
    /// Why:
    ///   A return is the receiver's confirmation (a stop returns once the job is queued);
    /// an error reply comes back
    ///  with its name and text so the caller can say what to do.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await manager.call('StopUnit', [name, 'ignore-dependencies'])
    /// ```
    fn call_manager<B>(
        &self,
        member: &'static str,
        body: B,
    ) -> Result<zbus::Message, CallError>
    where
        B: zbus::export::serde::Serialize + zbus::wire::Type + Send + 'static,
    {
        let connection: zbus::Connection = self.connection.clone();
        return bounded(self.deadline, async move {
            return connection
                .call_method(
                    Some(MANAGER_NAME),
                    MANAGER_PATH,
                    Some(MANAGER_INTERFACE),
                    member,
                    &body,
                )
                .await
                .map_err(zbus_failure);
        });
    }

    /// What:
    ///  Ask the manager about the installed unit file without loading or starting a service.
    /// Why:
    ///  A dataset can name an encryption root on a machine with no matching key loader.
    ///  An installed but disabled service can still be started by the gate.
    ///  A masked one cannot.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const state = await manager.getUnitFileState(name);
    /// ```
    ///
    /// # Errors
    /// The manager or the connection failed,
    /// or systemd gave a state that does not establish availability.
    pub fn unit_file_is_available(
        &self,
        name: &str,
    ) -> Result<bool, CallError> {
        let reply = match self.call_manager("GetUnitFileState", (name.to_string(),)) {
            Ok(message) => message,
            Err(CallError::Manager {
                name: error,
                ..
            }) if error == "org.freedesktop.DBus.Error.FileNotFound" || error == NO_SUCH_UNIT => {
                return Ok(false);
            }
            Err(error) => return Err(error),
        };
        let state: String = reply.body().deserialize().map_err(malformed)?;
        // systemctl(1), "is-enabled", lists the unit file states.
        return match state.as_str() {
            "masked" | "masked-runtime" => Ok(false),
            "enabled" | "enabled-runtime" | "linked" | "linked-runtime" | "alias" | "static"
            | "indirect" | "disabled" | "generated" | "transient" => Ok(true),
            _ => Err(CallError::Malformed(format!(
                "systemd returned unit file state `{state}` for `{name}`, which does not establish whether it can start"
            ))),
        };
    }

    /// Stops a unit,
    /// replacing a queued job for it.
    pub fn stop_unit(
        &mut self,
        name: &str,
    ) -> Result<(), CallError> {
        return self
            .call_manager("StopUnit", (name.to_string(), String::from("replace")))
            .map(drop);
    }

    /// What:
    ///  Stops one unit and nothing that depends on it (job mode `ignore-dependencies`).
    /// Why:
    ///   A service that `Requires=` a socket is stopped by the manager when that socket is stopped in the `replace` mode
    ///  (`systemd.unit(5)`,
    /// `Requires=`),
    /// which would cut the batch of a helper that is running.
    /// This mode applies the job to
    ///  the named unit only.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await bus.stopUnitAlone('cli-git@3f9a.socket') // the service of that socket keeps running
    /// ```
    pub fn stop_unit_alone(
        &mut self,
        name: &str,
    ) -> Result<(), CallError> {
        return self
            .call_manager(
                "StopUnit",
                (name.to_string(), String::from(STOP_ALONE_MODE)),
            )
            .map(drop);
    }

    /// What:
    ///  The unit's `ActiveState` (`active`,
    /// `activating`,
    /// `deactivating`,
    /// `inactive`,
    /// `failed`),
    /// or nothing when the manager
    ///  does not hold the unit.
    /// Why:
    ///   A stop call returns when the job is queued,
    /// so only this state says the unit and its processes are gone.
    /// `GetUnit`
    ///  answers the unit's object path and the property read answers a variant holding the state text.
    /// A unit that is not
    ///  loaded,
    /// or that unloads between the two calls,
    /// is not running.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await bus.activeState('cli-git.service') // 'deactivating' | 'inactive' | undefined
    /// ```
    pub fn active_state(
        &mut self,
        name: &str,
    ) -> Result<Option<String>, CallError> {
        let path: String = match self.call_manager("GetUnit", (name.to_string(),)) {
            Ok(reply) => reply
                .body()
                .deserialize::<zbus::OwnedObjectPath>()
                .map_err(malformed)?
                .to_string(),
            Err(CallError::Manager {
                name: error,
                ..
            }) if error == NO_SUCH_UNIT => return Ok(None),
            Err(error) => return Err(error),
        };
        let connection: zbus::Connection = self.connection.clone();
        let reply = bounded(self.deadline, async move {
            return connection
                .call_method(
                    Some(MANAGER_NAME),
                    path.as_str(),
                    Some(PROPERTIES_INTERFACE),
                    "Get",
                    &(UNIT_INTERFACE, "ActiveState"),
                )
                .await
                .map_err(zbus_failure);
        });
        return match reply {
            Ok(message) => {
                let value: zbus::OwnedVariant = message.body().deserialize().map_err(malformed)?;
                match String::try_from(value) {
                    Ok(text) => Ok(Some(text)),
                    Err(error) => Err(CallError::Malformed(error.to_string())),
                }
            }
            Err(CallError::Manager {
                name: error,
                ..
            }) if error == NO_SUCH_UNIT || error == UNKNOWN_OBJECT => Ok(None),
            Err(error) => Err(error),
        };
    }
}

/// Client controls stay out of the release executable.
#[cfg(test)]
#[path = "systemd_dbus_tests.rs"]
mod tests;
