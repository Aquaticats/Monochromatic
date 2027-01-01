//! A queued attempt must finish preparing against the frozen commit service before another worker changes the files.
//! A process that already exited did not prove that.

/// The catalog keeps the launch and its connection report together.
use crate::concurrent_catalog_scenario_queue::{
    QueueConnection,
    QueuedAttemptLauncher,
    QueuedAttemptRequest,
    QueuedAttemptToken,
};
/// A borrowed future keeps the scenario's process runner alive for the whole call.
use crate::concurrent_catalog_scenario_runtime::ConcurrentCatalogFuture;
/// Use the same socket observation and timeout policy as the captured TypeScript cases.
use crate::concurrent_leftovers_connection::{
    ConnectionWait,
    RunningProcessState,
    wait_for_connection,
};
/// The repository is shared with the setup and final observation steps.
use crate::concurrent_repository_model::ScenarioRepository;
/// Launches capture the selected bytes before spawning the wrapper.
use crate::concurrent_worker_attempt_launch::{
    StartedAttempt,
    start_attempt,
};
/// Keep the process handle available to the socket probe.
use crate::concurrent_worker_process::{
    ConcurrentWorkerProcess,
    RunningWorkerProcess,
};
/// A queued commit gets no extra environment variables.
use std::collections::BTreeMap;

/// The queue names the same token that will identify the commit and its ledger row.
impl QueuedAttemptToken for StartedAttempt {
    /// Report the original worker token unchanged.
    fn token(&self) -> &str {
        return StartedAttempt::token(self);
    }
}

/// What:
///  Keep the client and its process ID paired for the socket probe.
/// Why:
///  A recorded worker can have no process at all.
///  Never look up a placeholder PID.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const client = { pid: worker.pid, isSettled: () => worker.isSettled() };
/// ```
struct WaitingClient<'a> {
    /// The process number of the real wrapper client the socket probe looks up,
    /// never a placeholder,
    /// because a recorded worker may have no process at all.
    pid: u32,
    /// The worker process handle whose settlement the socket probe asks about between looks.
    worker: &'a dyn RunningWorkerProcess,
}

/// The observer checks settlement again before each socket lookup.
impl RunningProcessState for WaitingClient<'_> {
    /// The PID of the actual wrapper client.
    fn pid(&self) -> u32 {
        return self.pid;
    }

    /// A client may exit during any poll.
    fn is_settled(&self) -> bool {
        return self.worker.is_settled();
    }
}

/// Preserve each outcome.
/// A timeout is different from an early client exit.
fn observed(answer: ConnectionWait) -> QueueConnection {
    return match answer {
        ConnectionWait::Connected => QueueConnection::Connected,
        ConnectionWait::Settled => QueueConnection::Settled,
        ConnectionWait::Timeout => QueueConnection::Timeout,
    };
}

/// Only seeing the client hold a socket proves that it connected to the frozen service.
pub(crate) async fn worker_connection(
    worker: &dyn RunningWorkerProcess
) -> Result<ConnectionWait, String> {
    if worker.is_settled() {
        return Ok(ConnectionWait::Settled);
    }
    let Some(pid) = worker.process_id() else {
        return Err(String::from(
            "an active queued commit has no process ID to check for a connection",
        ));
    };
    let client = WaitingClient {
        pid,
        worker,
    };
    return wait_for_connection(&client).await;
}

/// Keep the queue's result vocabulary local to the queue.
async fn connection_of(worker: &dyn RunningWorkerProcess) -> Result<QueueConnection, String> {
    return Ok(observed(worker_connection(worker).await?));
}

/// What:
///  The queue borrows the same worker runner as the rest of the scenario.
/// Why:
///  The private index,
///  environment and service must belong to that scenario.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const queue = { startAttempt, waitForConnection };
/// ```
pub struct LiveQueue<'a> {
    /// The process runner that owns each commit.
    pub process: &'a dyn ConcurrentWorkerProcess,
}

/// Run the same launch and connection steps as the TypeScript queue.
impl QueuedAttemptLauncher for LiveQueue<'_> {
    /// What:
    ///  `Context` is the caller-owned scenario context the launcher passes straight through,
    ///  which here is the shared scenario repository handle.
    ///  Its sibling `Started` below is the handle of one started wrapper.
    /// Why:
    ///  every queued attempt starts against the scenario's own repository,
    ///  so the queue and the final observation name the same checkout.
    type Context = ScenarioRepository;
    /// What:
    ///  `Started` is the started-attempt value whose token the queue can name,
    ///  here `StartedAttempt` above.
    ///  Its sibling `WaitingClient` above is the socket-probe view of one attempt.
    /// Why:
    ///  the queue names the started attempt's token in its row and polls the client
    ///  until it connects or settles.
    type Started = StartedAttempt;

    /// Start one wrapper and keep its handle for completion,
    /// cancellation or recovery.
    fn start_attempt<'a>(
        &'a self,
        context: &'a Self::Context,
        request: &'a QueuedAttemptRequest,
    ) -> ConcurrentCatalogFuture<'a, Result<Self::Started, String>> {
        return Box::pin(async move {
            return start_attempt(
                self.process,
                context,
                &request.label,
                &request.paths,
                request.mode,
                &BTreeMap::new(),
                &[],
            )
            .await;
        });
    }

    /// The worker handle ties the PID to the live attempt,
    /// including a quick exit.
    fn wait_for_connection<'a>(
        &'a self,
        started: &'a Self::Started,
    ) -> ConcurrentCatalogFuture<'a, Result<QueueConnection, String>> {
        return Box::pin(connection_of(started.running()));
    }
}

/// Test socket and settlement evidence independently of a real commit service.
#[cfg(test)]
#[path = "concurrent_live_queue_tests.rs"]
mod tests;
