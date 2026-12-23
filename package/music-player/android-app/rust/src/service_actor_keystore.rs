//! Quiet keystore asks,
//! retries,
//! late retries,
//! seal workers and answer handling for the Android cache actor.
//!
//! What:
//! These methods extend `ActorState` with the asynchronous initial ask,
//! the shared `truepeak-core` retry schedule,
//! worker spawning and answer handling,
//! and the push reseal a lock-opened secret gets.
//! Why:
//! design section 8a retries an unreachable keystore quietly before treating it as lost,
//! while lookups answer without waiting and a lock that opens the store ends the retries,
//! and a secret recovered by a lock is sealed again without waiting for another caller event.

/// Import thread spawning for the workers that make quiet keystore and seal calls.
use std::thread;
/// Import the monotone instant and duration types production deadlines and retry spacing use.
use std::time::{
    Duration,
    Instant,
};

/// Import the four-way keystore answer shared with the cache crate.
use truepeak_core::KeystoreAnswer;
/// Import the shared pure retry schedule,
/// its step result and spacing.
use truepeak_core::{
    KEYSTORE_RETRY_SPACING,
    KeystoreRetry,
    KeystoreRetryStep,
};

/// Import the call outcome and worker answer variants the actor's answer sink carries.
use crate::service_keystore::{
    KeystoreCallOutcome,
    KeystoreWorkerAnswer,
};

/// Import the actor state these operations extend.
use super::ActorState;

/// How often the wait after a failed seal is doubled:
/// from one second to about seventeen minutes.
/// The owner's phone tried once a second without end when a release build could not reach the keystore.
const RESEAL_LONGEST_DOUBLINGS: u32 = 10;

/// Quiet keystore ask,
/// retry,
/// reseal operations over the actor state.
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
    ///   thread.spawn(() => this.sink({ kind: "initial", id, outcome: this.source.answer() }));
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
            let outcome: KeystoreCallOutcome = source.answer();
            sink(KeystoreWorkerAnswer::Initial {
                id: ask_id,
                outcome,
            });
        });
    }

    /// What:
    ///     `receive_keystore_initial_answer` accepts a finished answer for the first quiet ask.
    /// Why:
    ///     host tests feed a four-way answer without wrapping it in an outcome.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// receiveInitialAnswer(id, answer) { this.receiveInitialOutcome(id, finished(answer)); }
    /// ```
    #[cfg(test)]
    pub(crate) fn receive_keystore_initial_answer(
        &mut self,
        id: u64,
        answer: KeystoreAnswer,
    ) {
        self.receive_keystore_initial_outcome(id, KeystoreCallOutcome::finished(answer));
    }

    /// What:
    ///     `receive_keystore_initial_outcome` accepts the first quiet outcome when its id is still current.
    /// Why:
    ///     an outcome that arrived after a lock opened the store or after the ask was replaced must not settle the answer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// receiveInitialOutcome(id, outcome): void {
    ///   if (this.initialPending !== id) return;
    ///   this.initialPending = null; this.noteCallRunning(outcome); this.applyKeystoreAnswer(outcome.answer);
    /// }
    /// ```
    pub(crate) fn receive_keystore_initial_outcome(
        &mut self,
        id: u64,
        outcome: KeystoreCallOutcome,
    ) {
        if self.keystore_initial_pending != Some(id) {
            return;
        }
        self.keystore_initial_pending = None;
        self.note_keystore_call_running(outcome);
        self.apply_keystore_answer(outcome.answer);
    }

    /// What:
    ///     `note_keystore_call_running` records whether the platform call behind an outcome still runs.
    /// Why:
    ///     the actor keeps joining a slow call past the retry window and stops once the call finished.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// noteCallRunning(outcome) { this.callRunning = outcome.stillRunning; if (!outcome.stillRunning) this.lateNextAt = null; }
    /// ```
    fn note_keystore_call_running(
        &mut self,
        outcome: KeystoreCallOutcome,
    ) {
        self.keystore_call_running = outcome.still_running;
        if !outcome.still_running {
            self.keystore_late_next_at = None;
        }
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
    ///     `next_keystore_deadline` gives the actor loop the earliest production wake instant
    ///     for a retry call,
    ///     a retry window end,
    ///     a waiting request's own window end,
    ///     a late retry while the platform call still runs,
    ///     or a failed seal's retry.
    /// Why:
    ///     production wakes itself at the next due time,
    ///     while a manual test clock returns no instant and drives calls directly.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// nextKeystoreDeadline(): Instant | null {
    ///   const wake = minOptional(retryWake, waitWake, lateWake, resealWake);
    ///   return wake == null ? null : this.clock.instantAt(wake);
    /// }
    /// ```
    pub(crate) fn next_keystore_deadline(&self) -> Option<Instant> {
        // What:     Read the retry schedule's next required wake time when a schedule exists.
        // Why:      A retry call due time or retry window end must still wake the actor.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const retryWake: Duration | null = this.retry?.wakeAt() ?? null;
        // ```
        let retry_wake: Option<Duration> = match self.keystore_retry.as_ref() {
            Some(retry) => retry.wake_at(),
            None => None,
        };
        // What:     Read the earliest deadline among all waiting requests.
        // Why:      A waiting request must wake the actor at its own window end even with no retry schedule.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const waitWake = this.earliestUnlockWaitDeadline();
        // ```
        let wait_wake: Option<Duration> = self.earliest_unlock_wait_deadline();
        // What:     Read the deadline of the next late keystore ask while its platform call still runs.
        // Why:      A call past its bound must be joined again without an event from Kotlin.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const lateWake = this.lateAttempt !== null ? null : this.lateNextAt;
        // ```
        let late_wake: Option<Duration> = match self.keystore_late_attempt {
            Some(_) => None,
            None => self.keystore_late_next_at,
        };
        // What:     Read the deadline of a failed seal retry when a secret still needs sealing.
        // Why:      A seal that failed once must be tried again without waiting for another caller event.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const resealWake = this.resealInFlight !== null || this.pendingReseal === null ? null : this.resealRetryAt;
        // ```
        let reseal_wake: Option<Duration> = match (self.reseal_in_flight, self.pending_reseal) {
            (None, Some(_)) => self.reseal_retry_at,
            _ => None,
        };
        // What:     Choose the earliest of every pending actor deadline.
        // Why:      One wake at the nearest deadline serves all without waking more often than needed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const wake = minOptional(retryWake, waitWake, lateWake, resealWake);
        // ```
        let mut wake: Option<Duration> = None;
        for candidate in [retry_wake, wait_wake, late_wake, reseal_wake]
            .into_iter()
            .flatten()
        {
            // What:     Keep the earlier of the current choice and this deadline.
            // Why:      The actor must wake for whichever pending work is due first.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // wake = wake === null ? candidate : Math.min(wake, candidate);
            // ```
            wake = Some(match wake {
                Some(current) => current.min(candidate),
                None => candidate,
            });
        }
        let chosen: Duration = wake?;
        // What:     Convert the chosen elapsed deadline into the real wake instant for production.
        // Why:      Production waits on this instant; a manual clock returns `None` for test-driven ticks.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.clock.instantAt(chosen);
        // ```
        return self.retry_clock.instant_at(chosen);
    }

    /// What:
    ///     `poll_keystore_retry` asks the shared schedule what to do at the clock's current time,
    ///     joins a still-running slow call with late retries,
    ///     retries a failed seal,
    ///     and answers every waiting request whose own window ended.
    /// Why:
    ///     the actor loop and host tests call it without the actor ever sleeping on a keystore call,
    ///     and a keystore call that never returns still lets each request's deadline expire.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pollKeystoreRetry(): void {
    ///   const now = this.clock.now();
    ///   const step = this.retry?.step(now) ?? "wait";
    ///   if (step.kind === "call") this.spawnRetryCall(step.attempt);
    ///   else if (step === "exhausted") this.exhaustWithRunningCall(now);
    ///   this.spawnDueLateAsk(now); this.spawnDueReseal(now); this.expireUnlockWaits(now);
    /// }
    /// ```
    pub(crate) fn poll_keystore_retry(&mut self) {
        // What:     Read the shared retry clock once and ask any active retry schedule for its step.
        // Why:      The schedule step and wait expirations must judge the same clock time,
        //           and no active schedule behaves like `Wait` before expirations run.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const now = this.clock.now(); const step = this.retry?.step(now) ?? "wait";
        // ```
        let now: Duration = self.retry_clock.now();
        let step: KeystoreRetryStep = match self.keystore_retry.as_mut() {
            Some(retry) => retry.step(now),
            None => KeystoreRetryStep::Wait,
        };
        match step {
            KeystoreRetryStep::Wait => {}
            KeystoreRetryStep::Exhausted => {
                if self.keystore_call_running {
                    self.finish_keystore_retry_with_running_call(now);
                } else {
                    self.finish_keystore_retry_unreachable();
                }
            }
            KeystoreRetryStep::Call(attempt) => self.spawn_keystore_retry_call(attempt),
        }
        // What:     Join the still-running platform call again when its late retry is due.
        // Why:      The shared retry window may end before a slow cold-start keystore call answers.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.lateNextAt !== null && now >= this.lateNextAt && this.lateAttempt === null) this.spawnLateAsk();
        // ```
        if let Some(late_at) = self.keystore_late_next_at
            && now >= late_at
            && self.keystore_late_attempt.is_none()
        {
            self.spawn_keystore_late_ask();
        }
        // What:     Retry a seal that failed once when its spacing has passed.
        // Why:      A transient keystore failure must not leave the recovered secret unsealed forever.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.resealRetryAt !== null && now >= this.resealRetryAt && this.resealInFlight === null) { this.resealRetryAt = null; this.spawnReseal(); }
        // ```
        if let Some(reseal_at) = self.reseal_retry_at
            && now >= reseal_at
            && self.reseal_in_flight.is_none()
        {
            self.reseal_retry_at = None;
            self.spawn_reseal();
        }
        // What:     Answer every waiting request whose own deadline has passed at `now`.
        // Why:      Even with no retry schedule or a retry call still in flight, no request waits past its window.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.expireUnlockWaits(now);
        // ```
        self.expire_unlock_waits(now);
    }

    /// What:
    ///     `spawn_keystore_retry_call` runs one quiet keystore call on its own worker thread.
    /// Why:
    ///     the platform keystore call must never block the cache actor or the main thread.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// spawnRetryCall(attempt: number): void {
    ///   thread.spawn(() => this.sink({ kind: "retry", attempt, outcome: this.source.answer() }));
    /// }
    /// ```
    fn spawn_keystore_retry_call(
        &self,
        attempt: u64,
    ) {
        let source = self.keystore_source.clone();
        let sink = std::sync::Arc::clone(&self.keystore_answer_sink);
        let _detached = thread::spawn(move || {
            let outcome: KeystoreCallOutcome = source.answer();
            sink(KeystoreWorkerAnswer::Retry {
                attempt,
                outcome,
            });
        });
    }

    /// What:
    ///     `receive_keystore_retry_answer` accepts a finished answer only for the attempt in flight.
    /// Why:
    ///     host tests feed a four-way answer without wrapping it in an outcome.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// receiveRetryAnswer(attempt, answer) { this.receiveRetryOutcome(attempt, finished(answer)); }
    /// ```
    #[cfg(test)]
    pub(crate) fn receive_keystore_retry_answer(
        &mut self,
        attempt: u64,
        answer: KeystoreAnswer,
    ) {
        self.receive_keystore_retry_outcome(attempt, KeystoreCallOutcome::finished(answer));
    }

    /// What:
    ///     `receive_keystore_retry_outcome` accepts a worker's outcome only for the attempt in flight.
    /// Why:
    ///     a late outcome after a lock opened the store or after the window ended must not change the store.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// receiveRetryOutcome(attempt, outcome): void {
    ///   if (!this.retry?.accepts(attempt)) return;
    ///   this.retry.finishAttempt(this.clock.now()); this.noteCallRunning(outcome); this.applyKeystoreAnswer(outcome.answer);
    /// }
    /// ```
    pub(crate) fn receive_keystore_retry_outcome(
        &mut self,
        attempt: u64,
        outcome: KeystoreCallOutcome,
    ) {
        let now = self.retry_clock.now();
        let Some(retry) = self.keystore_retry.as_mut() else {
            return;
        };
        if !retry.accepts(attempt) {
            return;
        }
        retry.finish_attempt(now);
        self.note_keystore_call_running(outcome);
        self.apply_keystore_answer(outcome.answer);
    }

    /// What:
    ///     `spawn_keystore_late_ask` runs one more quiet keystore ask after the window while the call still runs.
    /// Why:
    ///     a cold-start call longer than the window must still be joined and its answer accepted.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// spawnLateAsk(): void {
    ///   const id = this.nextAsk++; this.lateAttempt = id; this.lateNextAt = null;
    ///   thread.spawn(() => this.sink({ kind: "late", attempt: id, outcome: this.source.answer() }));
    /// }
    /// ```
    fn spawn_keystore_late_ask(&mut self) {
        let attempt: u64 = self.next_keystore_ask;
        self.next_keystore_ask += 1;
        self.keystore_late_attempt = Some(attempt);
        self.keystore_late_next_at = None;
        let source = self.keystore_source.clone();
        let sink = std::sync::Arc::clone(&self.keystore_answer_sink);
        let _detached = thread::spawn(move || {
            let outcome: KeystoreCallOutcome = source.answer();
            sink(KeystoreWorkerAnswer::Late {
                attempt,
                outcome,
            });
        });
    }

    /// What:
    ///     `receive_keystore_late_answer` accepts a late ask outcome,
    ///     keeps joining a slow call,
    ///     or settles it.
    /// Why:
    ///     the slow platform call's real answer must reach the actor after the retry window ended.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// receiveLateAnswer(attempt, outcome): void {
    ///   if (this.lateAttempt !== attempt) return;
    ///   this.lateAttempt = null; this.noteCallRunning(outcome);
    ///   if (outcome.stillRunning) { this.lateNextAt = this.clock.now() + SPACING; return; }
    ///   if (outcome.answer.kind === "unreachable") this.finishRetryUnreachable();
    ///   else { this.exhausted = false; this.applyKeystoreAnswer(outcome.answer); }
    /// }
    /// ```
    pub(crate) fn receive_keystore_late_answer(
        &mut self,
        attempt: u64,
        outcome: KeystoreCallOutcome,
    ) {
        if self.keystore_late_attempt != Some(attempt) {
            return;
        }
        self.keystore_late_attempt = None;
        self.note_keystore_call_running(outcome);
        if outcome.still_running {
            self.keystore_late_next_at = Some(self.retry_clock.now() + KEYSTORE_RETRY_SPACING);
            return;
        }
        self.keystore_late_next_at = None;
        if matches!(outcome.answer, KeystoreAnswer::Unreachable) {
            self.keystore_unreachable_exhausted = true;
            self.finish_keystore_retry_unreachable();
            return;
        }
        self.keystore_unreachable_exhausted = false;
        self.keystore_retry = None;
        self.apply_keystore_answer(outcome.answer);
    }

    /// What:
    ///     `finish_keystore_retry_with_running_call` ends the retry window while the slow call still runs.
    /// Why:
    ///     waiting requests end at the window as designed,
    ///     while the slow call keeps being joined until it answers.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// finishWithRunningCall(now): void {
    ///   this.retry = null; this.exhausted = true; this.answerUnlockLockedFinal(); this.lateNextAt = now;
    /// }
    /// ```
    fn finish_keystore_retry_with_running_call(
        &mut self,
        now: Duration,
    ) {
        self.keystore_retry = None;
        self.keystore_unreachable_exhausted = true;
        self.answer_unlock_locked_final();
        self.keystore_late_next_at = Some(now);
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
        self.keystore_late_next_at = None;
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
    fn spawn_reseal(&mut self) {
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
    ///   if (this.pendingReseal) this.resealRetryAt = this.clock.now() + SPACING;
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
        let wait: Duration = KEYSTORE_RETRY_SPACING * 2_u32.pow(self.reseal_failures.min(RESEAL_LONGEST_DOUBLINGS));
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
