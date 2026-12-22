//! What:
//!  Native connection observers for trace workload controls.
//! Why:
//!  Fixture replay reports immediate settlement while claim controls release gated connection waits.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // waitForConnection stand-ins
//! ```
use super::super::trace_claims::ClaimSignal;
use crate::concurrent_leftovers_connection::ConnectionWait;
use crate::concurrent_worker_process::{
    RunningWorkerProcess,
    WorkerFuture,
};
use std::collections::VecDeque;
use std::sync::{
    Arc,
    Mutex,
};
use tokio::sync::watch;
use super::super::connection::RunningConnectionWait;
pub(crate) struct ImmediateSettledConnection;

/// What:
///  Implementation of the immediate settled connection observer.
/// Why:
///  Trace fixture replay reaches the captured post-connection behavior without real processes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return 'settled';
/// ```
impl RunningConnectionWait for ImmediateSettledConnection {
    /// What:
    ///  Return settled immediately.
    /// Why:
    ///  The captured stand-in processes settle before the connection poll.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return 'settled';
    /// ```
    fn wait_for_connection<'a>(
        &'a self,
        _running: &'a dyn RunningWorkerProcess,
    ) -> WorkerFuture<'a, ConnectionWait> {
        return Box::pin(async {
            return Ok(ConnectionWait::Settled);
        });
    }
}

/// What:
///  A connection observer that waits behind per-call optional gates.
/// Why:
///  Claim controls release one wrapper's prepared capture at the exact test moment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const gate of gates) { await gate?.wait(); return 'settled'; }
/// ```
pub(crate) struct GatedConnectionWait {
    /// Gate for each connection wait in call order.
    gates: Mutex<VecDeque<Option<Arc<ClaimSignal>>>>,
    /// Number of wait calls reached,
    /// stored in a broadcast watch channel.
    calls: watch::Sender<usize>,
}

/// What:
///  Construction and observation methods for the gated connection observer.
/// Why:
///  Tests wait for arrival before releasing a gate and read the call count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new GatedConnectionWait(gates)
/// ```
impl GatedConnectionWait {
    /// What:
    ///  Build a waiter with one optional gate per connection wait.
    /// Why:
    ///  The first trace operation can hold while later operations use immediate settlement.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { gates, calls: 0 }
    /// ```
    pub(crate) fn new(gates: Vec<Option<Arc<ClaimSignal>>>) -> Self {
        let (calls, _receiver) = watch::channel(0usize);
        return Self {
            gates: Mutex::new(gates.into()),
            calls,
        };
    }

    /// What:
    ///  Return how many connection waits have arrived.
    /// Why:
    ///  Tests assert that an operation reached its connection wait before releasing it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return calls;
    /// ```
    pub(crate) fn calls(&self) -> usize {
        return *self.calls.borrow();
    }

}

/// What:
///  Implementation of the gated connection observer.
/// Why:
///  Each trace operation's connection wait consumes one gate in start order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await gate?.wait(); return 'settled';
/// ```
impl RunningConnectionWait for GatedConnectionWait {
    /// What:
    ///  Consume the next gate,
    ///  announce arrival and wait when gated.
    /// Why:
    ///  Claim controls release a wrapper's captured claim on a test signal.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const gate = gates.shift(); calls += 1; await gate?.wait(); return 'settled';
    /// ```
    fn wait_for_connection<'a>(
        &'a self,
        _running: &'a dyn RunningWorkerProcess,
    ) -> WorkerFuture<'a, ConnectionWait> {
        return Box::pin(async move {
            // What: Take the next configured gate under the short mutex.
            // Why: Gate order matches operation connection order.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const gate = gates.shift();
            // ```
            let gate: Option<Arc<ClaimSignal>> = {
                let mut guard = self.gates.lock().expect("the connection gate lock is healthy");
                guard.pop_front().unwrap_or(None)
            };
            // What: Announce that this connection wait arrived.
            // Why: Tests wait for arrival before releasing the gate.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // calls += 1; arrived.notifyAll();
            // ```
            let previous_calls: usize = *self.calls.borrow();
            let _previous_calls: usize = self.calls.send_replace(previous_calls + 1);
            // What: Wait behind the gate when one was configured.
            // Why: A released gate marks the wrapper's prepared connection.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // await gate?.wait();
            // ```
            if let Some(signal) = gate {
                signal.wait().await;
            }
            // What: Report settled after the wait.
            // Why: The trace executor only needs the wait to finish before releasing capture.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return 'settled';
            // ```
            return Ok(ConnectionWait::Settled);
        });
    }
}
