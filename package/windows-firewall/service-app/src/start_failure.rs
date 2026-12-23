//! What:
//!     Reading and describing the service's last failed start.
//! Why:
//!     Commands must tell the person the reason itself instead of sending them to Event Viewer.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function describeStoppedStart(recorded: string | null): string
//! ```

/// What:
///     `describe_stopped_start` builds the plain message for a service that stopped before running.
/// Why:
///     The person sees the recorded reason or where to find it,
///     never an Event Viewer instruction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function describeStoppedStart(recorded: string | null): string
/// ```
pub fn describe_stopped_start(recorded: Option<&str>) -> String {
    let value_name: &str = wfwc_service_messages::LAST_START_FAILURE_VALUE;
    return match recorded {
        Some(reason) => format!(
            "the service stopped before it finished starting: {reason} (recorded in the service registry key HKLM\\SYSTEM\\CurrentControlSet\\Services\\wfwc\\Parameters under {value_name})"
        ),
        None => format!(
            "the service stopped before it finished starting; no reason was recorded in the service registry key HKLM\\SYSTEM\\CurrentControlSet\\Services\\wfwc\\Parameters under {value_name}"
        ),
    };
}

/// What:
///     `mod tests` declares the sidecar start failure message controls.
/// Why:
///     The message wording is pure and tested on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `start_failure_tests.rs` beside `start_failure.rs`.
/// ```
#[cfg(test)]
#[path = "start_failure_tests.rs"]
mod tests;
