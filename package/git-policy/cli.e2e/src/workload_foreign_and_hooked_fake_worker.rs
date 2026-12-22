//! What:
//! Settled and holding running-process handles for the workload fake.
//! Why:
//! Captured cases need immediate wrapper outcomes and a foreign commit whose
//! settlement waits for its editor release marker.

use crate::concurrent_report_ledger_model::ProcessOutcome;
use crate::concurrent_worker_process::{
    RunningWorkerProcess,
    WorkerFuture,
};
use std::path::PathBuf;
use std::time::Duration;

/// A process that already settled with one outcome.
pub(super) struct SettledWorker {
    /// Outcome to return from settlement.
    pub outcome: ProcessOutcome,
}

impl RunningWorkerProcess for SettledWorker {
    fn is_settled(&self) -> bool {
        return true;
    }

    fn settle(&self) -> WorkerFuture<'_, ProcessOutcome> {
        let outcome: ProcessOutcome = self.outcome.clone();
        return Box::pin(async move { return Ok(outcome); });
    }

    fn kill(&self) -> WorkerFuture<'_, ()> {
        return Box::pin(async { return Ok(()); });
    }
}

/// A process held until its editor release marker appears.
pub(super) struct HoldingWorker {
    /// Release file whose existence ends the hold.
    release: PathBuf,
    /// Outcome returned after release.
    outcome: ProcessOutcome,
}

impl HoldingWorker {
    /// Build a holding handle for one release path and outcome.
    pub(super) fn new(
        release: PathBuf,
        outcome: ProcessOutcome,
    ) -> Self {
        return Self { release, outcome };
    }
}

impl RunningWorkerProcess for HoldingWorker {
    fn is_settled(&self) -> bool {
        return self.release.exists();
    }

    fn settle(&self) -> WorkerFuture<'_, ProcessOutcome> {
        return Box::pin(async move {
            while !self.release.exists() {
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
            return Ok(self.outcome.clone());
        });
    }

    fn kill(&self) -> WorkerFuture<'_, ()> {
        return Box::pin(async { return Ok(()); });
    }
}
