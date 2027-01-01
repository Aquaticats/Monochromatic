//! What:
//!  The server side of `watch`:
//! keep the generated files current and warn when one is edited by hand.
//! Why:
//!  The server watches every path the last run depended on (inputs,
//! outputs,
//! listed directories,
//! the nearest existing ancestor of an absent one,
//! and the config),
//! re-runs when something changes,
//! and so also notices files and directories that appear later.
//! Its watch set is rebuilt after every cycle from what the run actually read.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! async function watchConnection(shared: Shared, sink: RpcSink, configPath: string): Promise<void>
//! ```

/// Imports `Shared` from `crate::server`.
use crate::server::Shared;
/// Imports `RpcSink` from `crate::server_connection`.
use crate::server_connection::RpcSink;
/// Imports the watch loop from `crate::watch_loop`.
use crate::watch_loop::run_watch_connection;
/// Imports `Path` from `std::path`.
use std::path::Path;
/// Imports `Duration` from `std::time`.
use std::time::Duration;

/// A wall-clock jump this far ahead of monotonic time means the machine slept or the clock stepped;
/// ordinary scheduling never separates the two clocks.
const WAKE_GAP: Duration = Duration::from_secs(5);

/// What:
///  Whether wall time and monotonic time separated by more than the wake tolerance.
/// Why:
///  A sleep or a clock step means events may have been missed,
/// so the watch drops its cache and reads everything again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function clock_lost(wallDelta: Duration, monoDelta: Duration): boolean {
///   return wallDelta > monoDelta + WAKE_GAP || monoDelta > wallDelta + WAKE_GAP;
/// }
/// ```
pub(crate) fn clock_lost(
    wall_delta: Duration,
    mono_delta: Duration,
) -> bool {
    return wall_delta > mono_delta + WAKE_GAP || mono_delta > wall_delta + WAKE_GAP;
}

/// What:
///  Serve one `watch` subscription until the client leaves or the server shuts down.
/// Why:
///  The first cycle brings every file current;
/// later cycles run when watched paths change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function watchConnection(shared: Shared, sink: RpcSink, configPath: string): Promise<void>
/// ```
pub fn watch_connection(
    shared: &Shared,
    sink: RpcSink,
    config_path: &Path,
) {
    run_watch_connection(shared, sink, config_path);
}

/// What:
///  Tests for a watch cycle's handling of its own write beside a source change.
/// Why:
///  The changed paths are built directly so one round holds both every time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './watch.test';
/// ```
#[cfg(test)]
#[path = "watch_tests.rs"]
mod tests;
