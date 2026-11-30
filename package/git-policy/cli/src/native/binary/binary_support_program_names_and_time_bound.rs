//! What:
//!  The names of the two programs a binary-level control starts,
//! and the time bound every wrapped command and every native Git read runs under.
//! Why:
//!  The fixture,
//! the observation and the helpers that start commands all need them and none depends on another's files,
//! so
//!  they live in a file that imports nothing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const WRAPPER = "monochromatic-git-policy-cli"; export const REAL_GIT = "/usr/bin/git"; export const TIME_BOUND_SECONDS = 5;
//! ```

/// The native executable Cargo built for this test run.
pub const WRAPPER: &str = env!("CARGO_BIN_EXE_monochromatic-git-policy-cli");

/// The real Git 2.56.0 executable installed in the verification image.
pub const REAL_GIT: &str = "/usr/bin/git";

/// The wall-clock backstop,
/// in seconds,
/// of the shared bound:
/// a hang guard of the test harness,
/// not a requirement on the
///  wrapper,
/// which has no time limit on a wrapped command;
///  the one latency requirement is that a commit made through the wrapper takes less than 5 seconds longer than the
///  same commit made with native Git.
/// Real commands here finish in milliseconds.
/// The bound that fails a hung command quickly is not this one but the
///  supervisor's (`binary_supervisor.rs`):
/// it ends a command whose process tree shows no progress for five seconds or has
///  used ten seconds of processor time,
/// and it does not count time spent waiting for the disk or for the processor,
/// which
///  other sessions on a shared host stretch without limit.
/// A mutant that loops or deadlocks still fails every affected
///  control within seconds.
pub const TIME_BOUND_SECONDS: &str = super::supervisor::SHARED_BACKSTOP_SECONDS;

/// The bound of one native Git command this harness runs for its own oracle or its fixtures,
/// as the text `timeout` takes:
/// the shared backstop,
/// which is the line the supervisor watches.
/// Why the shared backstop and not a number of its own:
///  a fixture's read of native Git is one Git command,
///  which is the work the shared bound is sized for,
///  so the progress guard watches it the way it watches a wrapped command
///  (`binary_supervisor.rs`):
///  a read that is waiting for the disk, or for the processor, is waited for,
///  and one that shows nothing for the window, or burns the processor budget, is ended with its reason named.
///  The number in the line is then a wall clock that only stops a hang.
/// Why it was sixty seconds until 2026-11-30:
///  the whole container gate on `main` at `2005f92347` met that bound with a `git config` write that a loaded
///  host's disk held past it, and the control that ran it failed naming the bound rather than the code
///  (issue 6479).
///  A bound that a slow host can reach measures the host.
pub const NATIVE_GIT_BOUND_SECONDS: &str = TIME_BOUND_SECONDS;
