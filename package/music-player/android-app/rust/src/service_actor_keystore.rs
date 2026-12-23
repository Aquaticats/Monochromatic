//! Quiet keystore asks,
//! retries and answer handling for the Android cache actor.
//!
//! What:
//! These methods extend `ActorState` with the asynchronous initial ask,
//! the shared `truepeak-core` retry schedule,
//! worker spawning and answer handling.
//! Why:
//! design section 8a retries an unreachable keystore quietly before treating it as lost,
//! while lookups answer without waiting and a lock that opens the store ends the retries.

/// Import thread spawning for the workers that make quiet keystore calls.
use std::thread;
/// Import the monotone instant type a production retry deadline is returned as.
use std::time::Instant;

/// Import the four-way keystore answer shared with the cache crate.
use truepeak_core::KeystoreAnswer;
/// Import the shared pure retry schedule and its step result.
use truepeak_core::{
    KeystoreRetry,
    KeystoreRetryStep,
};

/// Import the worker answer variants the actor's answer sink carries.
use crate::service_keystore::KeystoreWorkerAnswer;

/// Import the actor state these operations extend.
use super::ActorState;

/// Quiet keystore ask and retry operations over the actor state.
impl ActorState {
    /// What:
    ///     `begin_initial_keystore_ask` makes the service's first quiet keystore call on a worker thread.
    /// Why:
    ///     every keystore call stays off the main thread and off the cache actor thread,
    ///     and a service starts with no answer until this worker reports one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// beginInitialKeystoreAsk(): void {
    ///   if (this.keystoreKnown || this.initialPending !== null) return;
    ///   const id = this.nextAsk++; this.initialPending = id;
    ///   thread.spawn(() => this.sink({ kind: "initial", id, answer: this.source.answer() }));
    /// }
    /// ```
    pub(crate) fn begin_initial_keystore_ask(&mut self) {
        if self.keystore_known || self.keystore_initial_pending.is_some() {
            return;
        }
        let ask_id: u64 = self.next_keystore_ask;
        self.next_keystore_ask += 1;
        self.keystore_initial_pending = Some(ask_id);
        let source = self.keystore_source.clone();
        let sink = std::sync::Arc::clone(&self.keystore_answer_sink);
        let _detached = thread::spawn(move || {
            let answer: KeystoreAnswer = source.answer();
            sink(KeystoreWorkerAnswer::Initial {
                id: ask_id,
                answer,
            });
        });
    }

    /// What:
    ///     `receive_keystore_initial_answer` accepts the first quiet answer when its id is still current.
    /// Why:
    ///     an answer that arrived after a lock opened the store or after the ask was replaced must not settle the answer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// receiveInitialAnswer(id: number, answer: KeystoreAnswer): void {
    ///   if (this.initialPending !== id) return;
    ///   this.initialPending = null; this.applyKeystoreAnswer(answer);
    /// }
    /// ```
    pub(crate) fn receive_keystore_initial_answer(
        &mut self,
        id: u64,
        answer: KeystoreAnswer,
    ) {
        if self.keystore_initial_pending != Some(id) {
            return;
        }
        self.keystore_initial_pending = None;
        self.apply_keystore_answer(answer);
    }

    /// What:
    ///     `apply_keystore_answer` stores one quiet answer and either starts retries or tries to unlock.
    /// Why:
    ///     the initial answer and a retry answer take the same path,
    ///     and no new generation starts while the answer is an unretried Unreachable.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// applyKeystoreAnswer(answer: KeystoreAnswer): void {
    ///   this.keystore = answer; this.keystoreKnown = true;
    ///   if (this.unlocked) { /* note reseal if needed */ this.retry = null; return; }
    ///   if (answer.kind === "unreachable") { if (!this.retry && !this.exhausted) this.startRetry(); return; }
    ///   this.retry = null; this.exhausted = false; this.unlockFromCurrentAnswer();
    /// }
    /// ```
    pub(crate) fn apply_keystore_answer(
        &mut self,
        answer: KeystoreAnswer,
    ) {
        self.keystore = answer;
        self.keystore_known = true;
        if self.unlocked {
            if matches!(answer, KeystoreAnswer::Lost | KeystoreAnswer::Unreachable) {
                self.queue_reseal_for_lock();
            }
            self.keystore_retry = None;
            return;
        }
        if matches!(answer, KeystoreAnswer::Unreachable) {
            if self.keystore_retry.is_none() && !self.keystore_unreachable_exhausted {
                self.start_keystore_retry();
            }
            return;
        }
        self.keystore_retry = None;
        self.keystore_unreachable_exhausted = false;
        // What:     Remember whether this final answer unlocked the cache.
        // Why:      A final answer that leaves the cache locked must release every waiting request.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const unlockedNow = this.unlockFromCurrentAnswer();
        // ```
        let unlocked_now: bool = self.unlock_from_current_answer();
        // What:     Release waiting requests with the locked answer when unlock did not succeed.
        // Why:      The wait ends when the keystore has given its final answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!unlockedNow) this.answerUnlockLockedFinal();
        // ```
        if !unlocked_now {
            self.answer_unlock_locked_final();
        }
    }

    /// What:
    ///     `start_keystore_retry` begins a retry window at the clock's current time.
    /// Why:
    ///     the shared schedule measures its five seconds from the first unreachable answer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// startKeystoreRetry(): void { this.retry = KeystoreRetry.start(this.clock.now()); this.exhausted = false; }
    /// ```
    pub(crate) fn start_keystore_retry(&mut self) {
        let now = self.retry_clock.now();
        self.keystore_retry = Some(KeystoreRetry::start(now));
        self.keystore_unreachable_exhausted = false;
    }

    /// What:
    ///     `next_retry_deadline` gives the actor loop the next production wake instant for retries.
    /// Why:
    ///     production wakes itself at the next due time or window end,
    ///     while a manual test clock returns no instant and drives calls directly.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// nextRetryDeadline(): Instant | null {
    ///   const wake = this.retry?.wakeAt(); return wake == null ? null : this.clock.instantAt(wake);
    /// }
    /// ```
    pub(crate) fn next_retry_deadline(&self) -> Option<Instant> {
        let retry = self.keystore_retry.as_ref()?;
        let wake = retry.wake_at()?;
        return self.retry_clock.instant_at(wake);
    }

    /// What:
    ///     `poll_keystore_retry` asks the shared schedule what to do at the clock's current time.
    /// Why:
    ///     the actor loop and host tests call it without the actor ever sleeping on a keystore call.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pollKeystoreRetry(): void {
    ///   const step = this.retry?.step(this.clock.now());
    ///   if (step?.kind === "call") this.spawnRetryCall(step.attempt);
    ///   else if (step === "exhausted") this.finishRetryUnreachable();
    /// }
    /// ```
    pub(crate) fn poll_keystore_retry(&mut self) {
        let now = self.retry_clock.now();
        let step: KeystoreRetryStep = match self.keystore_retry.as_mut() {
            Some(retry) => retry.step(now),
            None => return,
        };
        match step {
            KeystoreRetryStep::Wait => {}
            KeystoreRetryStep::Exhausted => self.finish_keystore_retry_unreachable(),
            KeystoreRetryStep::Call(attempt) => self.spawn_keystore_retry_call(attempt),
        }
    }

    /// What:
    ///     `spawn_keystore_retry_call` runs one quiet keystore call on its own worker thread.
    /// Why:
    ///     the platform keystore call must never block the cache actor or the main thread.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// spawnRetryCall(attempt: number): void {
    ///   thread.spawn(() => this.sink({ kind: "retry", attempt, answer: this.source.answer() }));
    /// }
    /// ```
    fn spawn_keystore_retry_call(
        &self,
        attempt: u64,
    ) {
        let source = self.keystore_source.clone();
        let sink = std::sync::Arc::clone(&self.keystore_answer_sink);
        let _detached = thread::spawn(move || {
            let answer: KeystoreAnswer = source.answer();
            sink(KeystoreWorkerAnswer::Retry {
                attempt,
                answer,
            });
        });
    }

    /// What:
    ///     `receive_keystore_retry_answer` accepts a worker's answer only for the attempt in flight.
    /// Why:
    ///     a late answer after a lock opened the store or after the window ended must not change the store.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// receiveRetryAnswer(attempt: number, answer: KeystoreAnswer): void {
    ///   if (!this.retry?.accepts(attempt)) return;
    ///   this.retry.finishAttempt(this.clock.now());
    ///   this.applyKeystoreAnswer(answer);
    /// }
    /// ```
    pub(crate) fn receive_keystore_retry_answer(
        &mut self,
        attempt: u64,
        answer: KeystoreAnswer,
    ) {
        let now = self.retry_clock.now();
        let Some(retry) = self.keystore_retry.as_mut() else {
            return;
        };
        if !retry.accepts(attempt) {
            return;
        }
        retry.finish_attempt(now);
        self.apply_keystore_answer(answer);
    }

    /// What:
    ///     `finish_keystore_retry_unreachable` ends the retry window and goes on as for Lost.
    /// Why:
    ///     design section 8a starts a new generation only after the retry window ends unreachable,
    ///     and only when a view exists to try its locks first.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// finishRetryUnreachable(): void {
    ///   this.retry = null; this.exhausted = true;
    ///   const unit = this.views.keys().next().value;
    ///   if (unit !== undefined && !this.unlocked) this.ensureUnlocked(unit, []);
    /// }
    /// ```
    fn finish_keystore_retry_unreachable(&mut self) {
        self.keystore_retry = None;
        self.keystore_unreachable_exhausted = true;
        // What:     Try one unlock through a registered view when the cache and a view exist.
        // Why:      The exhausted window goes on as for Lost, and a view's locks may still open the store.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!this.unlocked && this.library !== null) {
        //   const unit = this.views.keys().next().value;
        //   if (unit !== undefined) this.ensureUnlocked(unit, []);
        // }
        // ```
        if !self.unlocked && self.library.is_some() {
            let unit: Option<String> = self.views.keys().next().cloned();
            if let Some(unit_key) = unit {
                let _ = self.ensure_unlocked(Some(&unit_key), &[]);
            }
        }
        // What:     Release waiting requests with the locked answer when the retry window ended locked.
        // Why:      The wait ends when the shared retry schedule has ended.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!this.unlocked) this.answerUnlockLockedFinal();
        // ```
        if !self.unlocked {
            self.answer_unlock_locked_final();
        }
    }
}
