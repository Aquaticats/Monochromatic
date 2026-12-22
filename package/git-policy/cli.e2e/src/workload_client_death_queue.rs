//! What:
//!  The started attempt wrapper the queued commit helper names by token.
//! Why:
//!  `start_queued` requires a token-bearing started value,
//!  while the work load later settles and kills the underlying attempt.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type QueuedAttempt = { attempt: StartedAttempt; queued: boolean };
//! ```

/// Import the token trait the queued expectation reads.
/// What:
///     `QueuedAttemptToken` asks for the attempt's message token.
/// Why:
///     The expectation names unconnected attempts by that token.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// attempt.token
/// ```
use crate::concurrent_catalog_scenario_queue::QueuedAttemptToken;

/// Import the started attempt handle.
/// What:
///     `StartedAttempt` owns the running process and settles with the ledger record.
/// Why:
///     The scenario keeps this handle to kill or finish the queued commit later.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { StartedAttempt } from './worker-fixture.ts';
/// ```
use crate::concurrent_worker_attempt_launch::StartedAttempt;

/// What:
///  A queued commit's started attempt with its token exposed to the queue helper.
/// Why:
///  The queue helper owns request defaults and connection verdict,
///  and this wrapper preserves the real attempt handle it receives back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { attempt: StartedAttempt }
/// ```
pub struct ClientDeathQueuedAttempt {
    /// The started commit attempt.
    pub attempt: StartedAttempt,
}

/// Methods for wrapping one started attempt.
impl ClientDeathQueuedAttempt {
    /// What:
    ///  Wrap one started attempt for the queued commit helper.
    /// Why:
    ///  Both the live queue adapter and test launchers return this wrapper type.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return { attempt };
    /// ```
    pub fn new(attempt: StartedAttempt) -> Self {
        return Self { attempt };
    }
}

/// What:
///  Implementation of the queue token contract for the wrapper.
/// Why:
///  `start_queued` reads the message token through this trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// get token() { return this.attempt.token; }
/// ```
impl QueuedAttemptToken for ClientDeathQueuedAttempt {
    /// What:
    ///  Return the underlying attempt's message token.
    /// Why:
    ///  Queued expectation details list tokens that did not connect.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// attempt.token
    /// ```
    fn token(&self) -> &str {
        return self.attempt.token();
    }
}
