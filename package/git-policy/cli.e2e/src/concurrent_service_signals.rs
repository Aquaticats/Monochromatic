//! What:
//!  Signals,
//!  stopping and exit waiting for one scenario service.
//! Why:
//!  Stall,
//!  resume,
//!  kill,
//!  restart and disposal must reach only the pinned child and wait at bounded deadlines.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! service.stall(); service.resume(); await service.kill();
//! ```

/// Import the scenario service type and its bounded timings.
/// What:
///     `ScenarioService` holds the shared state and timing used by every signal method.
/// Why:
///     This module adds the signal and stop methods to the same public type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const service = await startScenarioService({ root });
/// ```
use crate::concurrent_service::ScenarioService;

/// Import the shared running-process record and signal helper.
/// What:
///     `RunningService` carries the pinned pidfd,
/// and `send_signal_to` delivers one signal through it.
/// Why:
///     A signal by number could reach a reused process;
/// the pin reaches this service child only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.kill(service.pid(), 'SIGSTOP');
/// ```
use crate::concurrent_service_state::{
    RunningService,
    send_signal_to,
};

/// Import the shared signal delivery answer.
/// What:
///     `Delivered` says whether the signal was sent,
/// the process was gone or no process proof existed.
/// Why:
///     Stall and resume report a missing process while stop and kill tolerate a gone process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.kill(pid, signal);
/// ```
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::member_signalled_through_its_pidfd::Delivered;

/// Import the signal numbers used by the lifecycle.
/// What:
///     `Signal` names `SIGSTOP`,
/// `SIGCONT`,
/// `SIGTERM` and `SIGKILL` with their OS numbers.
/// Why:
///     The pidfd signal call takes the raw number of the named signal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// child.kill('SIGTERM');
/// ```
use rustix::process::Signal;

/// Import shared ownership for one running record.
/// What:
///     `Arc<RunningService>` keeps the pidfd pin alive while a signal is sent.
/// Why:
///     State clones the shared record out of its lock before awaiting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const running = current.child;
/// ```
use std::sync::Arc;

/// Methods that signal and stop the current service.
impl ScenarioService {
    /// What:
    ///  Freeze the current service process with `SIGSTOP`.
    /// Why:
    ///  A queued commit waits at the kernel's accepted connection while the service is frozen.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// service.stall()
    /// ```
    ///
    /// # Errors
    ///  Returns an error when no process runs or the pin cannot deliver `SIGSTOP`.
    pub fn stall(&self) -> Result<(), String> {
        return self.signal_current(Signal::STOP.as_raw(), "SIGSTOP");
    }

    /// What:
    ///  Let a frozen service run again with `SIGCONT`.
    /// Why:
    ///  Releasing the service lets queued commits land as one batch.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// service.resume()
    /// ```
    ///
    /// # Errors
    ///  Returns an error when no process runs or the pin cannot deliver `SIGCONT`.
    pub fn resume(&self) -> Result<(), String> {
        return self.signal_current(Signal::CONT.as_raw(), "SIGCONT");
    }

    /// What:
    ///  Deliver one signal to the current process and turn a missing delivery into an error.
    /// Why:
    ///  Stall and resume mirror `process.kill`,
    ///  which throws when the process is gone or cannot be reached.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// process.kill(service.pid(), 'SIGSTOP');
    /// ```
    fn signal_current(
        &self,
        signal: i32,
        name: &str,
    ) -> Result<(), String> {
        let running: Arc<RunningService> = match self.current_service() {
            Some(current) => current,
            None => return Err("the scenario has no running commit service".to_owned()),
        };
        return match send_signal_to(&running, signal) {
            Delivered::Sent => Ok(()),
            Delivered::Gone => Err(format!(
                "the commit service process {} has already ended",
                running.pid
            )),
            Delivered::Unproven => Err(format!(
                "no process proof for {}, so {name} was not sent",
                running.pid
            )),
        };
    }

    /// What:
    ///  Kill the current service with `SIGKILL` and wait until it is gone.
    /// Why:
    ///  Recovery scenarios kill the service abruptly and leave its socket file for the restart to take over.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await service.kill()
    /// ```
    ///
    /// # Errors
    ///  Returns an error when no process runs or the exit notice does not arrive within the stop deadline.
    pub async fn kill(&self) -> Result<(), String> {
        if self.has_exited() {
            return Ok(());
        }
        let running: Arc<RunningService> = match self.current_service() {
            Some(current) => current,
            None => return Ok(()),
        };
        let _delivered: Delivered = send_signal_to(&running, Signal::KILL.as_raw());
        return self.wait_for_exit(&running, "after SIGKILL").await;
    }

    /// What:
    ///  Wait for one process exit notice under the configured stop deadline.
    /// Why:
    ///  Kill and stop must report a process the kernel held past the bound instead of waiting forever.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await current.ended;
    /// ```
    async fn wait_for_exit(
        &self,
        running: &RunningService,
        phase: &str,
    ) -> Result<(), String> {
        // What: `tokio::time::timeout(duration, future).await` returns `Ok(())` when the future finished in time.
        // Why:  SIGKILL normally ends the helper at once; a held process must fail this call by its bound.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await current.ended;
        // ```
        let waited = tokio::time::timeout(
            self.timing.stop_deadline,
            running.exit.wait_until_ended(),
        )
        .await;
        return match waited {
            Ok(()) => Ok(()),
            Err(_) => Err(format!(
                "the commit service process {} did not end {phase}",
                running.pid
            )),
        };
    }

    /// What:
    ///  End the current process with `SIGCONT`,
    ///  `SIGTERM` and finally `SIGKILL` after the stop deadline.
    /// Why:
    ///  Restart and disposal stop a possibly frozen service politely before forcing it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// stopping.kill('SIGCONT'); stopping.kill('SIGTERM');
    /// const forced = setTimeout(() => stopping.kill('SIGKILL'), STOP_DEADLINE_MILLISECONDS);
    /// await current.ended; clearTimeout(forced);
    /// ```
    pub(crate) async fn stop(&self) -> Result<(), String> {
        if self.has_exited() {
            return Ok(());
        }
        let running: Arc<RunningService> = match self.current_service() {
            Some(current) => current,
            None => return Ok(()),
        };
        let _continued: Delivered = send_signal_to(&running, Signal::CONT.as_raw());
        let _terminated: Delivered = send_signal_to(&running, Signal::TERM.as_raw());
        // What: `tokio::time::timeout` returns `Err(_elapsed)` when the deadline passes first.
        // Why:  A process that ignored `SIGTERM` or could not be continued gets the forced kill.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const ended = await Promise.race([current.ended.then(() => true), sleep(5000).then(() => false)]);
        // ```
        let ended: bool = tokio::time::timeout(
            self.timing.stop_deadline,
            running.exit.wait_until_ended(),
        )
        .await
        .is_ok();
        if ended {
            return Ok(());
        }
        let _killed: Delivered = send_signal_to(&running, Signal::KILL.as_raw());
        return self.wait_for_exit(&running, "after SIGKILL").await;
    }
}
