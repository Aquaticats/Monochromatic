//! The terminal and clock a rented gate call writes to,
//! injected so tests record exact output and step lengths without touching process state.

use std::time::{
    SystemTime,
    UNIX_EPOCH,
};

/// Exact terminal lines and wall-clock reading one gate program uses.
pub trait RemoteGateConsole {
    /// Print one line on standard output.
    fn stdout_line(&mut self, line: &str);
    /// Print one line on standard error.
    fn stderr_line(&mut self, line: &str);
    /// Read the wall clock in milliseconds since the Unix epoch.
    fn now_milliseconds(&mut self) -> i64;
}

/// Read the wall clock in milliseconds since the Unix epoch.
pub fn system_now_milliseconds() -> i64 {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(duration) => return i64::try_from(duration.as_millis()).unwrap_or(i64::MAX),
        Err(_error) => return 0,
    }
}

/// The process's own stdout and stderr with the system clock.
#[derive(Debug, Default, Clone, Copy)]
pub struct ProcessConsole;

impl RemoteGateConsole for ProcessConsole {
    fn stdout_line(&mut self, line: &str) {
        println!("{line}");
    }

    fn stderr_line(&mut self, line: &str) {
        eprintln!("{line}");
    }

    fn now_milliseconds(&mut self) -> i64 {
        return system_now_milliseconds();
    }
}
