//! Reseal worker scheduling and completion for lock-recovered Android cache secrets.
//!
//! What:
//! These methods extend `ActorState` with requesting a secret be sealed,
//! spawning one seal worker,
//! and handling a written or failed seal.
//! Why:
//! A lock-recovered secret must be sealed again without waiting for another Kotlin caller,
//! and moving the reseal worker out of `service_actor_keystore.rs` keeps that file under its line budget.

/// Import thread spawning for the seal worker.
/// What:
///     `thread::spawn` starts an OS thread that runs the keystore seal call off the actor thread.
/// Why:
///     The platform keystore seal must never block the cache actor or a lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Worker } from 'node:worker_threads';
/// ```
use std::thread;

/// Import the length of time a wait lasts.
/// What:
///     `Duration` is the standard library's span of time.
/// Why:
///     The wait after a failed seal is computed here and grows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a number of milliseconds
/// ```
use std::time::Duration;

/// Import the shared retry spacing between failed seals.
/// What:
///     `KEYSTORE_RETRY_SPACING` is the one-second delay before the first retry.
/// Why:
///     A seal that failed once is retried after the same spacing as an unreachable keystore call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEYSTORE_RETRY_SPACING = 1000;
/// ```
use truepeak_core::KEYSTORE_RETRY_SPACING;

/// Import the worker answer variant that carries a finished seal.
/// What:
///     `KeystoreWorkerAnswer::Seal` reports the attempt,
/// secret and whether the write succeeded.
/// Why:
///     The actor matches the answer's attempt against the seal worker in flight.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { KeystoreWorkerAnswer } from './service_keystore.ts';
/// ```
use crate::service_keystore::KeystoreWorkerAnswer;

/// Import the actor state these operations extend.
/// What:
///     `ActorState` owns the pending secret,
/// worker attempt and retry deadline on the actor thread.
/// Why:
///     Reseal state is changed only on that thread and needs no lock of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // class ActorState { ... }
/// ```
use super::ActorState;

/// How often the wait after a failed seal is doubled:
/// from one second to about seventeen minutes.
/// The owner's phone tried once a second without end when a release build could not reach the keystore.
const RESEAL_LONGEST_DOUBLINGS: u32 = 10;

/// Reseal scheduling and completion over the actor state.
impl ActorState {
    /// What:
    ///     `request_reseal` asks the keystore worker to write a recovered secret and keeps it until written.
    /// Why:
    ///     a seal requested by an actor event must not wait for a later Kotlin caller,
    ///     and a failed seal must be retried instead of lost.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// requestReseal(secret: Uint8Array): void {
    ///   this.pendingReseal = secret; this.resealRetryAt = null;
    ///   if (!this.source.canSeal()) return;
    ///   if (this.resealInFlight === null) this.spawnReseal();
    /// }
    /// ```
    pub(super) fn request_reseal(
        &mut self,
        secret: [u8; 32],
    ) {
        if self.pending_reseal == Some(secret)
            && (self.reseal_in_flight.is_some() || self.reseal_retry_at.is_some())
        {
            return;
        }
        self.pending_reseal = Some(secret);
        self.reseal_retry_at = None;
        if !self.keystore_source.can_seal() {
            return;
        }
        if self.reseal_in_flight.is_none() {
            self.spawn_reseal();
        }
    }

    /// What:
    ///     `spawn_reseal` runs one seal call on its own worker thread.
    /// Why:
    ///     the platform keystore seal must stay off the cache actor thread and never delay a lookup.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// spawnReseal(): void {
    ///   const secret = this.pendingReseal; if (!secret) return;
    ///   const attempt = this.nextResealAttempt++; this.resealInFlight = attempt;
    ///   thread.spawn(() => this.sink({ kind: "seal", attempt, secret, sealed: this.source.seal(secret) }));
    /// }
    /// ```
    pub(super) fn spawn_reseal(&mut self) {
        if self.reseal_in_flight.is_some() {
            return;
        }
        let Some(secret) = self.pending_reseal else {
            return;
        };
        let attempt: u64 = self.next_reseal_attempt;
        self.next_reseal_attempt += 1;
        self.reseal_in_flight = Some(attempt);
        self.reseal_retry_at = None;
        let source = self.keystore_source.clone();
        let sink = std::sync::Arc::clone(&self.keystore_answer_sink);
        let _detached = thread::spawn(move || {
            let sealed: bool = source.seal(secret);
            sink(KeystoreWorkerAnswer::Seal {
                attempt,
                secret,
                sealed,
            });
        });
    }

    /// What:
    ///     `receive_keystore_seal_finished` clears a written seal or schedules another attempt after a failure.
    /// Why:
    ///     the actor keeps the recovered secret until the platform confirmed the sealed file was written.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// receiveSealFinished(attempt, secret, sealed): void {
    ///   if (this.resealInFlight !== attempt) return;
    ///   this.resealInFlight = null;
    ///   if (sealed) { if (this.pendingReseal === secret) this.pendingReseal = null; else if (this.pendingReseal) this.spawnReseal(); return; }
    ///   if (this.pendingReseal) this.resealRetryAt = this.clock.now() + wait; // twice as long each time
    /// }
    /// ```
    pub(crate) fn receive_keystore_seal_finished(
        &mut self,
        attempt: u64,
        secret: [u8; 32],
        sealed: bool,
    ) {
        if self.reseal_in_flight != Some(attempt) {
            return;
        }
        self.reseal_in_flight = None;
        if sealed {
            tracing::info!(sealed = true, "android peak cache secret seal written");
            self.reseal_failures = 0;
            if self.pending_reseal == Some(secret) {
                self.pending_reseal = None;
                self.reseal_retry_at = None;
            } else if self.pending_reseal.is_some() {
                self.spawn_reseal();
            }
            return;
        }
        // What:     Wait twice as long after each failure, up to the longest wait.
        // Why:      A keystore that keeps refusing must not wake the phone every second. The cache is open already,
        //           and the secret is needed again only at the next start.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const wait = KEYSTORE_RETRY_SPACING * 2 ** Math.min(this.resealFailures, RESEAL_LONGEST_DOUBLINGS);
        // this.resealFailures += 1;
        // ```
        let wait: Duration =
            KEYSTORE_RETRY_SPACING * 2_u32.pow(self.reseal_failures.min(RESEAL_LONGEST_DOUBLINGS));
        self.reseal_failures = self.reseal_failures.saturating_add(1);
        tracing::warn!(
            sealed = false,
            failures = self.reseal_failures,
            next_try_in_s = wait.as_secs(),
            "android peak cache secret seal failed; retry scheduled"
        );
        if self.pending_reseal.is_some() {
            self.reseal_retry_at = Some(self.retry_clock.now() + wait);
        }
    }
}
