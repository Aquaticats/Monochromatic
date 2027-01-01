//! What:
//! The seam itself:
//! `Runner`,
//! the one method that starts a program and reports what it did.
//! Why:
//! Every provider in this crate asks for a program to be started and never decides how,
//! so the recording fake implements the same trait and a test asserts the exact arguments a provider builds
//! without installing anything or touching the real host.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-seam-that-starts-a-program.ts
//! export interface Runner { run(request: RunRequest): RunOutcome }
//! ```

/// Imports what this module uses from `super::the_request_and_what_a_program_answers`.
use super::the_request_and_what_a_program_answers::{
    RunOutcome,
    RunRequest,
};

/// What:
/// The seam:
/// something that can start a program and report what it did.
/// Why:
/// `&self` and not `&mut self` so one runner is shared by every provider;
/// the fake records through interior mutability.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface Runner { run(request: RunRequest): RunOutcome }
/// ```
pub trait Runner {
    /// The host filesystem for read-only package inspection.
    /// An injected runner has no host programs unless it names a fixture.
    fn system_root(&self) -> Option<&std::path::Path> {
        return None;
    }

    /// The control-group lines of this process,
    /// which say whether it runs inside an agent run.
    /// An injected runner answers an empty reading unless it names a fixture.
    fn cgroup_of_this_process(&self) -> Option<String> {
        return std::fs::read_to_string("/proc/self/cgroup").ok();
    }

    /// Starts the program,
    /// waits for it and reports the outcome.
    fn run(
        &self,
        request: &RunRequest,
    ) -> RunOutcome;
}
