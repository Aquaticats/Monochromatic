//! What:
//!  Pins an interleaving by freezing the scenario's commit service.
//! Why:
//!  Commits started under a freeze prepare against the branch as it is and wait at the service;
//!  a scenario checks that every queued commit connected before the service resumed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { queuedExpectation, startQueued } from './scenario-queue-fixture.ts';
//! ```

/// Import the boxed future type shared by runtime callbacks.
/// What:
///     `ConcurrentCatalogFuture` names a `Send` boxed future with a borrowed lifetime.
/// Why:
///     Starting and observing a queued attempt stays async without a third-party trait crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Future<T> = Promise<T>;
/// ```
use crate::concurrent_catalog_scenario_lifecycle::ConcurrentCatalogFuture;
/// Import the expectation record returned by the queue helper.
/// What:
///     `ExpectationObservation` is one named holds flag and detail.
/// Why:
///     The queue expectation joins the run's expectation list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Expectations = RunObservation['expectations'];
/// ```
use crate::commit_invariants_observation::ExpectationObservation;
/// Import the attempt selection mode.
/// What:
///     `AttemptMode` selects amend,
///     explicit,
///     index or foreign behavior.
/// Why:
///     Queued commits accept every non-foreign mode,
///     defaulting to explicit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AttemptMode = 'amend' | 'explicit' | 'foreign' | 'index';
/// ```
use crate::concurrent_report_ledger_model::AttemptMode;

/// What:
///  Name of the queue expectation in reports and observations.
/// Why:
///  Workloads compare this exact name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'agents-queued-in-order'
/// ```
pub const QUEUED_IN_ORDER_NAME: &str = "agents-queued-in-order";

/// What:
///  A started attempt whose token the expectation names.
/// Why:
///  `queuedExpectation` only needs the attempt token,
///  while callers keep the full started attempt value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface StartedAttempt { token: string; ... }
/// ```
pub trait QueuedAttemptToken {
    /// Return the attempt's unique message token.
    fn token(&self) -> &str;
}

/// What:
///  A commit started while the service was frozen.
/// Why:
///  It carries both the started attempt and whether it connected before settling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type QueuedAttempt = { attempt: StartedAttempt; queued: boolean };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct QueuedAttempt<A> {
    /// The started commit.
    pub attempt: A,
    /// Whether it connected to the service before settling.
    pub queued: bool,
}

/// What:
///  What waiting for a client connection observed.
/// Why:
///  Only a connected client proves its preparation ended while the service was frozen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'connected' | 'settled' | 'timeout'
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum QueueConnection {
    /// The wrapper held an open service socket.
    Connected,
    /// The wrapper settled before connecting.
    Settled,
    /// The connection wait reached its deadline.
    Timeout,
}

/// What:
///  The commit start a queued helper requests.
/// Why:
///  Launchers receive one typed record with label,
///  paths and resolved selection mode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { label: string; paths: readonly string[]; mode: Exclude<AttemptMode, 'foreign'> }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct QueuedAttemptRequest {
    /// Unique label within the scenario.
    pub label: String,
    /// Explicit paths selected by the attempt.
    pub paths: Vec<String>,
    /// Resolved non-foreign selection mode.
    pub mode: AttemptMode,
}

/// What:
///  Starts a commit attempt and observes whether it connected to the service.
/// Why:
///  Repository and process work stays behind this typed trait,
///  while the queue helper owns default mode and connected verdict.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface QueueLauncher {
///   startAttempt(context, request): Promise<StartedAttempt>;
///   waitForConnection(started): Promise<'connected' | 'settled' | 'timeout'>;
/// }
/// ```
pub trait QueuedAttemptLauncher {
    /// Caller-owned scenario context passed through to the launcher.
    type Context;
    /// Started attempt value whose token can be named.
    type Started: QueuedAttemptToken;

    /// Start one commit attempt while the service is frozen.
    fn start_attempt<'a>(
        &'a self,
        context: &'a Self::Context,
        request: &'a QueuedAttemptRequest,
    ) -> ConcurrentCatalogFuture<'a, Result<Self::Started, String>>;
    /// Wait until the started attempt connects or settles.
    fn wait_for_connection<'a>(
        &'a self,
        started: &'a Self::Started,
    ) -> ConcurrentCatalogFuture<'a, Result<QueueConnection, String>>;
}

/// What:
///  Start a commit and wait until it connects to the frozen service.
/// Why:
///  A scenario uses the returned attempt and flag to pin queue order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// startQueued({ context, label, paths, mode = 'explicit' })
/// ```
pub async fn start_queued<L: QueuedAttemptLauncher>(
    launcher: &L,
    context: &L::Context,
    label: &str,
    paths: &[String],
    mode: Option<AttemptMode>,
) -> Result<QueuedAttempt<L::Started>, String> {
    let resolved_mode: AttemptMode = mode.unwrap_or(AttemptMode::Explicit);
    if resolved_mode == AttemptMode::Foreign {
        return Err(String::from(
            "a queued commit cannot use the foreign selection mode",
        ));
    }
    let request: QueuedAttemptRequest = QueuedAttemptRequest {
        label: label.to_owned(),
        paths: paths.to_vec(),
        mode: resolved_mode,
    };
    let attempt: L::Started = launcher.start_attempt(context, &request).await?;
    let connection: QueueConnection = launcher.wait_for_connection(&attempt).await?;
    return Ok(QueuedAttempt {
        attempt,
        queued: connection == QueueConnection::Connected,
    });
}

/// What:
///  Expectation that every commit was queued behind the frozen service.
/// Why:
///  Unconnected attempts appear by token in the failure detail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// queuedExpectation(queued)
/// ```
pub fn queued_expectation<A: QueuedAttemptToken>(
    queued: &[QueuedAttempt<A>],
) -> ExpectationObservation {
    let mut unqueued: Vec<&str> = Vec::new();
    for entry in queued {
        if !entry.queued {
            unqueued.push(entry.attempt.token());
        }
    }
    let detail: String = format!(
        "{} did not connect to the frozen service",
        unqueued.join(", ")
    );
    return ExpectationObservation {
        name: QUEUED_IN_ORDER_NAME.to_owned(),
        holds: unqueued.is_empty(),
        detail,
    };
}

/// What:
///  Unit controls for queued expectations and start behavior.
/// Why:
///  Keeps test functions in a sidecar file as the repository's Rust rules require.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // see concurrent_catalog_scenario_queue_tests.rs
/// ```
#[cfg(test)]
#[path = "concurrent_catalog_scenario_queue_tests.rs"]
mod tests;
