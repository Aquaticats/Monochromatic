//! What:
//!  Shared ordered log of process specifications received by the replay stand-ins.
//! Why:
//!  Wrapper commands,
//!  real-Git commands and simulated amend-evidence reads compare against one captured list.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const invocations: CommandSpec[] = [];
//! ```

use git_policy_cli_e2e::concurrent_worker_process::ProcessSpec;
use std::sync::Mutex;

/// What:
///  A synchronized list of recorded process specifications.
/// Why:
///  The process and reader stand-ins append to it and the test reads it afterward.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { specifications: CommandSpec[] }
/// ```
pub(crate) struct InvocationRecorder {
    /// Recorded process specifications in call order.
    specifications: Mutex<Vec<ProcessSpec>>,
}

/// Recording and reading behavior for the stand-in invocation log.
impl InvocationRecorder {
    /// What:
    ///  Build an empty invocation recorder.
    /// Why:
    ///  Each fixture case owns its own log.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { specifications: [] }
    /// ```
    pub(crate) fn new() -> Self {
        // What: Start the specification list empty.
        // Why: The case compares only calls its own workload made.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { specifications: [] };
        // ```
        return Self {
            specifications: Mutex::new(Vec::new()),
        };
    }

    /// What:
    ///  Append one process specification to the log.
    /// Why:
    ///  Tests normalize and compare the log after the workload finishes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// invocations.push(spec);
    /// ```
    pub(crate) fn record(
        &self,
        spec: &ProcessSpec,
    ) {
        // What: Lock the log and clone the specification.
        // Why: The log outlives the caller's borrow.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // invocations.push({ ...spec });
        // ```
        let mut guard = self
            .specifications
            .lock()
            .expect("the invocation recorder lock is healthy");
        guard.push(spec.clone());
    }

    /// What:
    ///  Copy every recorded specification.
    /// Why:
    ///  The test normalizes the copies without holding the lock.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// [...invocations]
    /// ```
    pub(crate) fn specifications(&self) -> Vec<ProcessSpec> {
        // What: Lock the log and clone the specification list.
        // Why: Later recording must not change the snapshot under test.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [...invocations];
        // ```
        let guard = self
            .specifications
            .lock()
            .expect("the invocation recorder lock is healthy");
        return guard.clone();
    }
}
