//! Stops the private `speech-dispatcher` server and removes its private directory.
//!
//! Closes the supervision pipe,
//!  ends the server and recording module by process number,
//!  reaps the supervisor,
//!  and removes the directory the server owned.

/// Imports `Instant` for the bound on helpers disappearing.
use std::time::Instant;

/// Imports structured logging for cleanup warnings.
use tracing::warn;

/// Imports the time-bounded cleanup constant.
use crate::bus_step_bound::BUS_STEP_BOUND;

/// Imports the helper supervisor stop and process end entry points.
use crate::registry_daemon::{
    end_process,
    stop_supervisor,
};

/// Imports the process check shared with the server start and read code.
use super::configuration_files_and_process_checks::process_is_running;

/// Imports the server type and its poll interval from the module root.
use super::{
    POLL_INTERVAL,
    SpeechCapture,
};

/// Stops the private server and its helpers when the session ends.
impl SpeechCapture {
    /// Stops the server,
    ///  its module,
    ///  and the supervisor,
    ///  and removes the private directory.
    ///
    /// What:
    ///      `fn stop(&mut self)`.
    /// Why:
    ///       No helper may outlive the session,
    ///  both on normal drop and when the process is killed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function stop(): void {
    ///   close(control);
    ///   waitForSupervisor(); killSupervisor(); killDispatcher(); killModule(); waitSupervisor();
    ///   rmSync(directory, { recursive: true, force: true });
    /// }
    /// ```
    fn stop(&mut self) {
        if self.stopped {
            return;
        }
        self.stopped = true;
        // What: `self.control.take()` moves the pipe's write end out and drops it here.
        // Why:  Closing it gives the supervisor end of file, its normal stop signal.
        self.control.take();
        stop_supervisor(&mut self.supervisor);
        if self.dispatcher_pid != 0 {
            end_process(self.dispatcher_pid);
        }
        if self.module_pid != 0 {
            end_process(self.module_pid);
        }
        if let Err(error) = self.supervisor.wait() {
            warn!(%error, "failed to reap the speech-dispatcher supervisor");
        }
        let deadline = Instant::now() + BUS_STEP_BOUND;
        while (self.dispatcher_pid != 0 && process_is_running(self.dispatcher_pid))
            || (self.module_pid != 0 && process_is_running(self.module_pid))
        {
            if Instant::now() >= deadline {
                warn!(
                    dispatcher_pid = self.dispatcher_pid,
                    module_pid = self.module_pid,
                    "speech helpers did not disappear within the stop bound",
                );
                break;
            }
            std::thread::sleep(POLL_INTERVAL);
        }
        if let Err(error) = std::fs::remove_dir_all(&self.directory) {
            warn!(
                %error,
                path = %self.directory.display(),
                "failed to remove the private speech directory",
            );
        }
    }
}

/// Drop stops the server and its module and removes the private directory.
impl Drop for SpeechCapture {
    /// Runs the cleanup that ordinary returns and panics reach.
    fn drop(&mut self) {
        self.stop();
    }
}
