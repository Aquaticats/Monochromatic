//! What:
//! The shadow mode of this package,
//! not built yet.
//! Why:
//! The package and its tests are committed before the shadow mode replaces itself with podman,
//! so every test fails until the shadow runs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function runShim(args: Buffer[]): number {
//!   process.stderr.write('podman-shadow: shadow mode is not built yet\n');
//!   return 1;
//! }
//! ```

/// Import the owned operating-system text type,
/// which shadow mode will receive its arguments as.
use std::ffi::OsString;

/// What:
/// `pub fn run_shim(arguments: Vec<OsString>) -> i32` is the stub entry point of shadow mode.
/// Why:
/// It returns `1` without running podman,
/// which makes every test of the built shadow fail until the
/// real implementation is committed.
pub fn run_shim(_arguments: Vec<OsString>) -> i32 {
    eprintln!("podman-shadow: shadow mode is not built yet");
    return 1;
}
