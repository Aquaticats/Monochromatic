//! What:
//!  Awaitable path claim signals and the per-operation claim planner for trace replay.
//! Why:
//!  A later trace operation waits for an earlier operation's capture,
//!  or for its landing when it removes a path the earlier operation creates,
//!  and every signal must release its waiters whatever the operation's ending.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // PathClaim { captured, finished, adds }, Promise.withResolvers and blockerOf
//! ```

/// Import the shared trace path claim decisions.
/// What:
///     `TraceReplayPathClaim`,
///     `TraceReplayBlockerSignal`,
///     `blocker_of`,
///     `created_paths` and `removed_paths` hold the pure claim rules.
/// Why:
///     The live adapter must reuse these decisions instead of duplicating path kind rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { blockerOf, createdPaths, removedPaths } from './trace-execution-fixture.ts';
/// ```
use crate::trace_replay_execution::{
    TraceReplayBlockerSignal,
    TraceReplayPathClaim,
    blocker_of,
    created_paths,
    removed_paths,
};
/// Import the planned operation record.
/// What:
///     `TraceOperation` carries label,
///     changes,
///     staged adds and selected paths.
/// Why:
///     Claim planning reads the operation's selected,
///     created and removed paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { TraceOperation } from './trace-replay-fixture.ts';
/// ```
use crate::trace_replay_planning::TraceOperation;
/// Import the sorted map type for claims keyed by repository path.
/// What:
///     `BTreeMap` stores one claim per path in stable key order.
/// Why:
///     Claim lookup is by path text and iteration order does not affect decisions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Claims = Map<string, PathClaim>;
/// ```
use std::collections::BTreeMap;
/// Import the shared reference-counted pointer.
/// What:
///     `Arc` lets one signal be awaited by many waiters and the settling guard together.
/// Why:
///     The TypeScript promise is shared by every waiter and the operation's dispose hook.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SharedSignal = { promise: Promise<void> };
/// ```
use std::sync::Arc;
/// Import the broadcast watch channel.
/// What:
///     `watch::Sender` stores the raised flag and wakes every subscriber when it changes.
/// Why:
///     A watch channel keeps its current value,
///     so a raise before a waiter subscribes is never lost and repeated raises are harmless.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let resolved = false; const waiters = [];
/// ```
use tokio::sync::watch;

/// What:
///  One signal waiters can await and any holder can raise once.
/// Why:
///  It mirrors the TypeScript `Promise.withResolvers<void>()` pair without losing multiple waiters.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { promise, resolve } = Promise.withResolvers<void>();
/// ```
pub(crate) struct ClaimSignal {
    /// Whether the signal has been raised and the subscribers waiting for the change.
    raised: watch::Sender<bool>,
}

/// What:
///  Create and await claim signals.
/// Why:
///  The trace operation and its settling guard share one signal object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { promise, resolve }
/// ```
impl ClaimSignal {
    /// What:
    ///  Build an unraised signal shared through `Arc`.
    /// Why:
    ///  Claims in the map and blockers hold the same shared signal.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const signal = Promise.withResolvers<void>();
    /// ```
    pub(crate) fn new() -> Arc<Self> {
        let (sender, _receiver) = watch::channel(false);
        return Arc::new(Self {
            raised: sender,
        });
    }

    /// What:
    ///  Raise the signal and wake every waiter.
    /// Why:
    ///  Resolving a promise delivers its result to every waiter and repeated raise is a no-op.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// resolve();
    /// ```
    pub(crate) fn raise(&self) {
        // What: Store the raised value and wake every subscriber.
        // Why: Repeating the write is harmless and subscribers see the current value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // resolved = true; waiters.forEach(wake);
        // ```
        let _previous: bool = self.raised.send_replace(true);
    }

    /// What:
    ///  Report whether the signal has already been raised.
    /// Why:
    ///  Concurrency controls check that a gated creator is still unsettled.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// resolved
    /// ```
    #[cfg(test)]
    pub(crate) fn is_raised(&self) -> bool {
        return *self.raised.borrow();
    }

    /// What:
    ///  Suspend until the signal is raised.
    /// Why:
    ///  Operations await blocker signals before applying their own changes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await signal.promise;
    /// ```
    pub(crate) async fn wait(&self) {
        // What: Subscribe to the current signal value.
        // Why: A subscriber always sees the stored value even if it subscribed after the raise.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const subscriber = signal.subscribe();
        // ```
        let mut receiver = self.raised.subscribe();
        loop {
            // What: Return immediately when the current value is raised.
            // Why: The stored value prevents a lost wake before the first await.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (resolved) return;
            // ```
            if *receiver.borrow_and_update() {
                return;
            }
            // What: Suspend until the stored value changes.
            // Why: Every raise wakes all subscribers and the loop rechecks the value.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // await changed;
            // ```
            if receiver.changed().await.is_err() {
                return;
            }
        }
    }
}

/// What:
///  The live claim an operation holds on one selected path.
/// Why:
///  It carries the shared capture and finish signals and whether a creator chain holds the path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathClaim = { captured: Promise<void>; finished: Promise<void>; adds: boolean };
/// ```
#[derive(Clone)]
pub(crate) struct TracePathClaim {
    /// Signal raised once the claiming operation captured its paths.
    pub(crate) captured: Arc<ClaimSignal>,
    /// Signal raised once the claiming operation settled or failed.
    pub(crate) finished: Arc<ClaimSignal>,
    /// Whether the claiming operation or an earlier in-flight operation creates the path.
    pub(crate) adds: bool,
}

/// What:
///  The signals and guards created for one operation's claims.
/// Why:
///  The operation awaits blockers and releases its captured signal,
///  and the guard releases both signals on every ending.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { blockers, captured, finished }
/// ```
pub(crate) struct PlannedOperationClaims {
    /// Signals this operation must wait for before applying changes.
    pub(crate) blockers: Vec<Arc<ClaimSignal>>,
    /// This operation's own capture signal.
    pub(crate) captured: Arc<ClaimSignal>,
    /// This operation's own finish signal.
    pub(crate) finished: Arc<ClaimSignal>,
}

/// What:
///  Plan an operation's blockers and register its claims in the shared map.
/// Why:
///  Blockers must be computed from claims that existed before this operation registers its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const removes = removedPaths(operation);
/// const creates = createdPaths(operation);
/// const blockers = operation.selected.flatMap(path => {
///   const claim = claims.get(path);
///   return claim === undefined ? [] : [blockerOf({ claim, removes: removes.has(path) })];
/// });
/// const captured = Promise.withResolvers<void>();
/// const finished = Promise.withResolvers<void>();
/// operation.selected.forEach(path => claims.set(path, {
///   captured: captured.promise,
///   finished: finished.promise,
///   adds: creates.has(path) || (claims.get(path)?.adds ?? false),
/// }));
/// ```
pub(crate) fn plan_operation_claims(
    claims: &mut BTreeMap<String, TracePathClaim>,
    operation: &TraceOperation,
) -> PlannedOperationClaims {
    // What: Compute paths this operation removes and creates through the shared pure helpers.
    // Why: Blocker choice and propagated add flags obey the captured trace execution rules.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const removes = removedPaths(operation);
    // const creates = createdPaths(operation);
    // ```
    let removes: Vec<String> = removed_paths(operation);
    let creates: Vec<String> = created_paths(operation);
    // What: Collect every blocker signal before this operation registers any claim.
    // Why: Claim registration for one path must not change the blockers of another selected path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const blockers = [];
    // ```
    let mut blockers: Vec<Arc<ClaimSignal>> = Vec::new();
    // What: Visit each selected path in operation order.
    // Why: The reference uses `flatMap` over selected paths and skips unclaimed paths.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const path of operation.selected) { ... }
    // ```
    for path in &operation.selected {
        // What: Look up the latest claim on this selected path.
        // Why: Only a path with an earlier in-flight claim has a blocker.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const claim = claims.get(path);
        // ```
        if let Some(existing) = claims.get(path) {
            // What: Ask the shared pure decision whether removal waits for landing or capture.
            // Why: Removing a created path waits for finish; every other overlap waits for capture.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const signal = blockerOf({ claim: existing, removes: removes.has(path) });
            // ```
            let decision = blocker_of(
                &TraceReplayPathClaim {
                    adds: existing.adds,
                },
                removes.contains(path),
            );
            // What: Clone the chosen shared signal into the blocker list.
            // Why: The operation awaits it while the claim map keeps its own reference.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // blockers.push(signal);
            // ```
            match decision {
                TraceReplayBlockerSignal::Captured => {
                    blockers.push(Arc::clone(&existing.captured));
                }
                TraceReplayBlockerSignal::Finished => {
                    blockers.push(Arc::clone(&existing.finished));
                }
            }
        }
    }
    // What: Create this operation's shared capture and finish signals.
    // Why: Every selected path of one operation claims the same two signals.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const captured = Promise.withResolvers<void>();
    // const finished = Promise.withResolvers<void>();
    // ```
    let captured: Arc<ClaimSignal> = ClaimSignal::new();
    let finished: Arc<ClaimSignal> = ClaimSignal::new();
    // What: Register one claim per selected path.
    // Why: Later operations read these signals and the propagated add flag.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // operation.selected.forEach(path => claims.set(path, { ... }));
    // ```
    for path in &operation.selected {
        // What: Read whether an earlier in-flight claim already creates this path.
        // Why: A later operation inherits the add flag for its own in-flight followers.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const existingAdds = claims.get(path)?.adds ?? false;
        // ```
        let existing_adds: bool = claims
            .get(path)
            .map(|claim| return claim.adds)
            .unwrap_or(false);
        // What: Combine creation by this operation with the inherited add flag.
        // Why: The reference sets `adds: creates.has(path) || (claims.get(path)?.adds ?? false)`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const adds = creates.includes(path) || existingAdds;
        // ```
        let adds: bool = creates.contains(path) || existing_adds;
        // What: Store the shared signals and add flag for this path.
        // Why: The next operation touching the path will read this claim.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // claims.set(path, { captured: captured.promise, finished: finished.promise, adds });
        // ```
        claims.insert(
            path.clone(),
            TracePathClaim {
                captured: Arc::clone(&captured),
                finished: Arc::clone(&finished),
                adds,
            },
        );
    }
    // What: Return the blockers and this operation's shared signals.
    // Why: The caller awaits blockers and raises both signals at the operation's ending.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { blockers, captured, finished };
    // ```
    return PlannedOperationClaims {
        blockers,
        captured,
        finished,
    };
}

/// What:
///  Raise both claim signals when the operation frame ends.
/// Why:
///  The TypeScript `using` disposal resolves both promises whether the operation returns or throws.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// using _settled = { [Symbol.dispose]() { captured.resolve(); finished.resolve(); } };
/// ```
pub(crate) struct SettledClaimsGuard {
    /// The operation's captured signal.
    captured: Arc<ClaimSignal>,
    /// The operation's finish signal.
    finished: Arc<ClaimSignal>,
}

/// What:
///  Build the settling guard for one operation.
/// Why:
///  Holding both shared signals until drop releases every waiter on error and success paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { captured, finished }
/// ```
impl SettledClaimsGuard {
    /// What:
    ///  Remember both signals for the operation's ending.
    /// Why:
    ///  The guard's `Drop` implementation raises them without manual cleanup at every return.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { [Symbol.dispose]: () => { captured.resolve(); finished.resolve(); } }
    /// ```
    pub(crate) fn new(
        captured: Arc<ClaimSignal>,
        finished: Arc<ClaimSignal>,
    ) -> Self {
        return Self {
            captured,
            finished,
        };
    }
}

/// What:
///  Raise both claim signals when the guard is dropped.
/// Why:
///  Both success and error returns drop the guard after the operation finishes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// captured.resolve();
/// finished.resolve();
/// ```
impl Drop for SettledClaimsGuard {
    /// What:
    ///  Raise capture and finish signals.
    /// Why:
    ///  No later operation may hang on an operation that ended or failed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// captured.resolve();
    /// finished.resolve();
    /// ```
    fn drop(&mut self) {
        self.captured.raise();
        self.finished.raise();
    }
}
