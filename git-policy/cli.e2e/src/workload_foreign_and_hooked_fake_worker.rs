//! What:
//! Settled and holding running-process handles for the workload fake.
//! Why:
//! Captured cases need immediate wrapper outcomes and a foreign commit whose
//! settlement waits for its editor release marker.

/// Import the process outcome record the handles answer with.
///
/// What:
///     `ProcessOutcome` holds one finished process's exit code,
///     signal,
///     standard output and error,
///     and duration;
///     its sibling loose values would let a caller forget a stream.
/// Why:
///     `SettledWorker` and `HoldingWorker` each answer one outcome from these records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ProcessOutcome } from './concurrent-report-ledger-model.ts';
/// ```
use crate::concurrent_report_ledger_model::ProcessOutcome;
/// Import the running-process trait and its future alias.
///
/// What:
///     `RunningWorkerProcess` is the trait whose `is_settled`,
///     `settle` and `kill` methods a started process answers;
///     its sibling running a real process would need a host process;
///     `WorkerFuture` is the boxed future those methods answer with.
/// Why:
///     both handles implement this trait for the fake process to answer with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RunningWorkerProcess, WorkerFuture } from './concurrent-worker-process.ts';
/// ```
use crate::concurrent_worker_process::{
    RunningWorkerProcess,
    WorkerFuture,
};
/// Import the owned filesystem path type for the release marker path.
///
/// What:
///     `PathBuf` is an owned growable filesystem path whose borrowed sibling is `Path`;
///     its sibling `String` would keep the platform separator in the path text.
/// Why:
///     `HoldingWorker` owns its release marker path for its whole life.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::PathBuf;
/// Import the duration type the holding wait sleeps for.
///
/// What:
///     `Duration` is a span of time the async runtime's sleep takes;
///     its sibling a bare integer would lose the unit of the 5-millisecond poll.
/// Why:
///     the holding handle sleeps one short duration between release checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: setTimeout(resolve, 5)
/// ```
use std::time::Duration;

/// A process that already settled with one outcome.
pub(super) struct SettledWorker {
    /// Outcome to return from settlement.
    pub outcome: ProcessOutcome,
}

/// Answer the settled-process queries with the stored outcome.
///
/// What:
///     this `impl` block makes `SettledWorker` satisfy `RunningWorkerProcess`:
///     `is_settled` answers true at once,
///     `settle` answers the stored outcome,
///     and `kill` does nothing;
///     its sibling a real handle would spawn a process.
/// Why:
///     the fake process answers wrapper commits and quick foreign steps with this handle.
impl RunningWorkerProcess for SettledWorker {
    /// Report the process as already finished.
    /// Why:
    ///     a settled worker needs no wait before its outcome is read.
    fn is_settled(&self) -> bool {
        return true;
    }

    /// Answer the stored outcome at once.
    /// Why:
    ///     the workload reads each wrapper commit's exit code and streams through this call.
    fn settle(&self) -> WorkerFuture<'_, ProcessOutcome> {
        let outcome: ProcessOutcome = self.outcome.clone();
        return Box::pin(async move {
            return Ok(outcome);
        });
    }

    /// Do nothing and answer success.
    /// Why:
    ///     a settled worker has no live process left for the workload to kill.
    fn kill(&self) -> WorkerFuture<'_, ()> {
        return Box::pin(async {
            return Ok(());
        });
    }
}

/// A process held until its editor release marker appears.
pub(super) struct HoldingWorker {
    /// Release file whose existence ends the hold.
    release: PathBuf,
    /// Outcome returned after release.
    outcome: ProcessOutcome,
}

/// Build a holding handle for one release marker path and outcome.
///
/// What:
///     this `impl` block gives `HoldingWorker` one constructor that stores the release path
///     whose existence ends the hold and the outcome it answers after release;
///     its sibling building the record at each call site would let the two fields drift.
/// Why:
///     the fake process builds one holding handle for each foreign commit that writes a marker.
impl HoldingWorker {
    /// Build a holding handle for one release path and outcome.
    pub(super) fn new(
        release: PathBuf,
        outcome: ProcessOutcome,
    ) -> Self {
        return Self {
            release,
            outcome,
        };
    }
}

/// Hold a foreign commit open until its editor release marker appears.
///
/// What:
///     this `impl` block makes `HoldingWorker` satisfy `RunningWorkerProcess`:
///     `is_settled` checks whether the release file exists,
///     `settle` waits for that file and then answers the stored outcome,
///     and `kill` does nothing;
///     its sibling answering at once would end the foreign hold before the bystanders commit.
/// Why:
///     the foreign scenario needs a commit held at its editor while the bystanders run.
impl RunningWorkerProcess for HoldingWorker {
    /// Report settled once the release marker file exists.
    /// Why:
    ///     the marker wait checks whether the foreign commit already finished.
    fn is_settled(&self) -> bool {
        return self.release.exists();
    }

    /// Wait for the release marker file and answer the stored outcome.
    /// Why:
    ///     the foreign commit settles only after its editor release marker exists.
    fn settle(&self) -> WorkerFuture<'_, ProcessOutcome> {
        return Box::pin(async move {
            while !self.release.exists() {
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
            return Ok(self.outcome.clone());
        });
    }

    /// Do nothing and answer success.
    /// Why:
    ///     the workload never kills the foreign holder,
    /// it releases it by its marker.
    fn kill(&self) -> WorkerFuture<'_, ()> {
        return Box::pin(async {
            return Ok(());
        });
    }
}
