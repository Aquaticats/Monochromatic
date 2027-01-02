//! What:
//!     Real invocations of the built Rust `mvm` and today's TypeScript program
//!     for `--backend podman create <name>`,
//!     over a Podman stand-in,
//!     comparing both programs' streams,
//!     exit status,
//!     Podman calls,
//!     container state and records.
//! Why:
//!     The Rust program makes the same machine and leaves no machine or record after a failed or stopped create,
//!     and hands every other form over before Podman is asked.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // podman-create.test.ts: write two identical stand-in worlds, run both programs, compare status, streams and state.
//! ```

// What: `#![cfg(unix)]` builds this test binary only on Unix systems.
// Why:  the stand-in script, signals and process groups are Unix calls.
#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Turns the logger's file sink off for programs this test starts.
mod file_sink_off;

/// Import the plain and failing create cases.
#[path = "podman_create/cases.rs"]
mod cases;
/// Import the race and hand-over cases.
#[path = "podman_create/handovers.rs"]
mod handovers;
/// Import the stop cases.
#[path = "podman_create/stops.rs"]
mod stops;
/// Import the shared stand-in and comparison helpers.
#[path = "podman_create/support.rs"]
mod support;
