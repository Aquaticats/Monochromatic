//! Queueing the cache and gain-table memory limit on the service handle.
//!
//! What:
//! `TruePeakService::set_memory_limit` appends a limit message to the read queue and wakes the actor without
//! waiting for any reply.
//! Why:
//! Settings changes the memory limit while the app runs,
//! and the UI must not block on the actor's eviction or save.

/// Import the queue message type and the handle this module extends.
/// What:
///     `Read::SetMemoryLimit` is the actor request carrying the whole-MB choice or `None` for Automatic;
///     `TruePeakService` is the handle Kotlin holds.
/// Why:
///     The method queues the request on the handle's shared queue and returns immediately.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { Read, TruePeakService } from "./service.ts";
/// ```
use super::{
    Read,
    TruePeakService,
};

/// Memory-limit queueing on the service handle.
impl TruePeakService {
    /// Queue the memory limit for the actor and return without waiting for it to apply.
    /// What:
    ///     `pub(crate) fn set_memory_limit(&self, megabytes: Option<usize>)` accepts whole megabytes or `None`
    ///     for Automatic,
    /// appends `Read::SetMemoryLimit` to the read queue,
    /// and wakes the actor thread.
    /// Why:
    ///     A limits change evicts entries and may fail a save on the actor;
    ///     the settings row returns at once and the actor applies the limit in order.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// setMemoryLimit(megabytes: number | undefined): void {
    ///   const guard = this.state.lock();
    ///   if (!guard.open) return;
    ///   guard.reads.push({ kind: "setMemoryLimit", megabytes });
    ///   this.wake.notifyOne();
    /// }
    /// ```
    pub(crate) fn set_memory_limit(
        &self,
        megabytes: Option<usize>,
    ) {
        // What:     Lock the shared queue guard so the message is appended atomically.
        // Why:      The actor reads the same queue under this guard.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const guard = this.state.lock();
        // ```
        let mut guard = self
            .shared
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        // What:     Stop when the service queue is already closed.
        // Why:      A released service must not accept a limit message with no actor to handle it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!guard.open) return;
        // ```
        if !guard.open {
            return;
        }
        // What:     Append the limit message to the read queue.
        // Why:      The actor receives the limit on its next loop turn without blocking the caller.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // guard.reads.push({ kind: "setMemoryLimit", megabytes });
        // ```
        guard.reads.push_back(Read::SetMemoryLimit {
            megabytes,
        });
        // What:     Wake the actor thread so it handles the queued limit.
        // Why:      An idle actor is waiting on the condition variable and would otherwise stay asleep.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.wake.notifyOne();
        // ```
        self.shared.wake.notify_one();
    }
}
