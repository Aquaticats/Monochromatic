//! What:
//!     An empty Rust program:
//!     it starts,
//!     does nothing and exits with the success status.
//! Why:
//!     The speed test of the `wfwc-svc` service times it in turns with this program.
//!     Cargo builds both from the same crate with the same toolchain and profile,
//!     so the comparison shows what the service adds over a Rust program's own start.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // process.exit(0);
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// What:
///     `main` is the process entry point,
///     and its empty body returns the success status.
/// Why:
///     It must pay only the start and end that every Rust program pays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function main(): void {}
/// ```
fn main() {}
