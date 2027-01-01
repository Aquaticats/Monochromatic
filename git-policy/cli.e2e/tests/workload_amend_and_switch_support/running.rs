//! What:
//!  The settled running-process handle returned by the replay stand-in.
//! Why:
//!  Every scripted start settles immediately with its scripted outcome.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! { settled: true, outcome }
//! ```

use git_policy_cli_e2e::concurrent_report_ledger_model::ProcessOutcome;
use git_policy_cli_e2e::concurrent_worker_process::{
    RunningWorkerProcess,
    WorkerFuture,
};

/// What:
///  One already-settled stand-in process carrying its recorded outcome.
/// Why:
///  Attempts and queries read outcomes through this handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { outcome }
/// ```
pub(crate) struct ReplayRunning {
    /// Outcome returned on settlement.
    outcome: ProcessOutcome,
}

/// Construction and running behavior of the settled stand-in handle.
impl ReplayRunning {
    /// What:
    ///  Build a settled handle for one scripted outcome.
    /// Why:
    ///  The process stand-in returns it from every successful start.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { outcome }
    /// ```
    pub(crate) fn new(outcome: ProcessOutcome) -> Self {
        // What: Store the scripted outcome.
        // Why: Settlement returns this exact record.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { outcome };
        // ```
        return Self {
            outcome,
        };
    }
}

/// Settlement behavior of one replay running process.
impl RunningWorkerProcess for ReplayRunning {
    /// What:
    ///  Report the stand-in as settled.
    /// Why:
    ///  Queries and attempts expect the outcome without a wait.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// true
    /// ```
    fn is_settled(&self) -> bool {
        return true;
    }

    /// What:
    ///  Return the scripted outcome.
    /// Why:
    ///  The worker records exit code and streams from it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return this.outcome;
    /// ```
    fn settle(&self) -> WorkerFuture<'_, ProcessOutcome> {
        // What: Clone the outcome outside the async block.
        // Why: The future returns an owned record.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const outcome = this.outcome;
        // ```
        let outcome: ProcessOutcome = self.outcome.clone();
        return Box::pin(async move {
            // What: Yield the scripted outcome to the caller.
            // Why: Settlement succeeds with the recorded process outcome.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return outcome;
            // ```
            return Ok(outcome);
        });
    }

    /// What:
    ///  Accept a kill request without changing the settled outcome.
    /// Why:
    ///  The captured workload cases do not kill a process.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // already settled
    /// ```
    fn kill(&self) -> WorkerFuture<'_, ()> {
        // What: Return success without signalling anything.
        // Why: No child process exists in this stand-in.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return Box::pin(async {
            // What: Complete the kill future immediately.
            // Why: The trait requires a unit result.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return;
            // ```
            return Ok(());
        });
    }
}
