//! Quiet keystore retries, the listing's first quiet ask, and unlock settling for the cache actor.
//!
//! What:
//! These methods extend `ActorState` with the asynchronous retry state machine:
//! each quiet keystore call runs on a worker thread,
//! every answer goes through the existing report helpers,
//! and retries resolve into the same keystore-opening or end-of-listing fallback path.
//! Why:
//! design section 8a retries an unreachable keystore quietly before treating it as lost,
//! while the actor keeps serving lookups and folder locks without blocking.

/// Import shared ownership for the keystore source cloned into worker threads.
use std::sync::Arc;
/// Import the bounded reply sender used by held unlock and settle waiters.
use std::sync::mpsc::SyncSender;
/// Import thread spawning for the workers that make quiet keystore calls.
use std::thread;
/// Import the monotone instant type a production retry deadline is returned as.
use std::time::Instant;

/// Import the four-way keystore answer shared with the cache crate.
use truepeak_core::KeystoreAnswer;
/// Import the opened outcome variants the unlock helper compares against.
use truepeak_core::PrivacyCacheOpened;

/// Import the worker answer variants it sends back.
use super::Read;
/// Import the actor state these operations extend.
use super::actor::{
    ActorState,
    PendingInitialAsk,
};
/// Import the no-Opus-content resolver for keystore-only unlocks.
use super::actor_listing::no_opus_content;
/// Import the event-reporting helpers shared by every keystore answer path.
use super::keystore_events::{
    report_answer,
    report_opened,
};
/// Import the pure retry schedule and its step result.
use super::keystore_retry::{
    KeystoreRetry,
    RetryStep,
};

/// Keystore retry and answer handling over the actor state.
impl ActorState {
    /// What:
    ///     `apply_keystore_answer` records one quiet keystore answer,
    ///     reports it through the shared helper,
    ///     and either opens the store, starts retries,
    ///     or runs the fallback that the answer settles.
    /// Why:
    ///     every keystore answer, whether from the launch ask or a retry,
    ///     must reach the notice decision and the store through one path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// applyKeystoreAnswer(answer, reply) {
    ///   this.keystoreAnswer = answer; reportAnswer(this.events, answer);
    ///   if (this.unlocked) { ...; return; }
    ///   if (!this.library) { reply?.(false); return; }
    ///   if (answer.kind === "unreachable" && !this.exhausted) { this.startRetry(); this.pendingReplies.push(reply); return; }
    ///   if (answer.kind === "opened" && this.unlockWithSecret(answer.secret)) { ...; return; }
    ///   this.finishRejectedAnswer(answer, reply);
    /// }
    /// ```
    pub(super) fn apply_keystore_answer(
        &mut self,
        answer: KeystoreAnswer,
        reply: Option<SyncSender<bool>>,
    ) -> bool {
        // What:     Store the answer and report it to the notice decision through the existing helper.
        // Why:      the shared decider sees every keystore answer exactly where it sees one today.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.keystoreAnswer = answer; reportAnswer(this.events, answer);
        // ```
        self.keystore_answer = Some(answer);
        report_answer(&self.events, answer);
        // What:     Handle an answer while the store is already open.
        // Why:      a lock or earlier answer already opened it, so no retry or new generation may start.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.unlocked) { if (this.openedByLock) this.resealAfterLock(); wakeUnlockWaiters(this.openedByLock); sendAccepted(reply, answer); return; }
        // ```
        if self.unlocked {
            if self.opened_by_lock {
                self.reseal_after_lock();
            }
            let opened_by_lock: bool = self.opened_by_lock;
            let waiters: Vec<SyncSender<bool>> = std::mem::take(&mut self.unlock_waiters);
            for waiter in waiters {
                let _ = waiter.send(opened_by_lock);
            }
            let accepted_while_open: bool = match (answer, self.library.as_ref()) {
                (KeystoreAnswer::Opened(secret), Some(lib)) => lib.accepts_secret(&secret),
                _ => false,
            };
            if let Some(pending_reply) = reply {
                let _ = pending_reply.send(accepted_while_open);
            }
            self.keystore_retry = None;
            self.pending_listing_fallback = None;
            self.notify_unlock_settled();
            return accepted_while_open;
        }
        // What:     Answer a degraded actor with no library at all.
        // Why:      no store exists to open or roll, so the waiting caller gets false.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!this.library) { reply?.(false); this.notifySettled(); return; }
        // ```
        if self.library.is_none() {
            if let Some(pending_reply) = reply {
                let _ = pending_reply.send(false);
            }
            self.notify_unlock_settled();
            return false;
        }
        match answer {
            KeystoreAnswer::Unreachable => {
                // What:     Treat an exhausted Unreachable answer as the Lost fallback.
                // Why:      the retry window already passed while the listing may have been waiting.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (this.exhausted) { reply?.(false); this.runPendingFallback("lost"); return; }
                // ```
                if self.keystore_unreachable_exhausted {
                    if let Some(pending_reply) = reply {
                        let _ = pending_reply.send(false);
                    }
                    if self.pending_listing_fallback.is_some() {
                        self.run_pending_listing_fallback(KeystoreAnswer::Lost);
                    } else {
                        self.notify_unlock_settled();
                    }
                    return false;
                }
                // What:     Start the retry window or keep it running and hold this caller's reply.
                // Why:      another quiet answer may settle the store before the window ends.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (!this.retry) this.startKeystoreRetry(); if (reply) this.pendingUnlockReplies.push(reply);
                // ```
                if self.keystore_retry.is_none() {
                    self.start_keystore_retry();
                }
                if let Some(pending_reply) = reply {
                    self.pending_unlock_replies.push(pending_reply);
                }
                return false;
            }
            KeystoreAnswer::Opened(secret) => {
                let accepted: bool = match self.library.as_ref() {
                    Some(lib) => lib.accepts_secret(&secret),
                    None => false,
                };
                if accepted && self.unlock_with_keystore_secret(answer) {
                    self.keystore_retry = None;
                    self.keystore_unreachable_exhausted = false;
                    self.resolve_pending_unlock_replies(true);
                    if let Some(pending_reply) = reply {
                        let _ = pending_reply.send(true);
                    }
                    self.pending_listing_fallback = None;
                    self.notify_unlock_settled();
                    return true;
                }
                self.keystore_retry = None;
                self.keystore_unreachable_exhausted = false;
                self.finish_rejected_keystore_answer(answer, reply);
                return false;
            }
            KeystoreAnswer::NeedsYou | KeystoreAnswer::Lost => {
                self.keystore_retry = None;
                self.keystore_unreachable_exhausted = false;
                self.finish_rejected_keystore_answer(answer, reply);
                return false;
            }
        }
    }

    /// What:
    ///     `unlock_with_keystore_secret` opens the store from an accepted `Opened` answer
    ///     with the same reseal and notice reporting the launch unlock used.
    /// Why:
    ///     a retry answer that opens the store uses the existing helpers and wake behavior.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// unlockWithKeystoreSecret(answer): boolean {
    ///   const outcome = this.library.unlock([], answer, noOpus);
    ///   if (outcome.opened !== "keystore") return false;
    ///   reseal(outcome.reseal); reportOpened(this.events, outcome.opened, olderExists);
    ///   this.unlocked = true; this.openedBySecret = true; wakeUnlockWaiters(false); return true;
    /// }
    /// ```
    fn unlock_with_keystore_secret(
        &mut self,
        answer: KeystoreAnswer,
    ) -> bool {
        let Some(lib) = self.library.as_mut() else {
            return false;
        };
        let outcome = match lib.unlock(&[], answer, &mut no_opus_content) {
            Ok(outcome) => outcome,
            Err(error) => {
                tracing::warn!(%error, "peak cache keystore unlock failed");
                return false;
            }
        };
        if outcome.opened != PrivacyCacheOpened::Keystore {
            return false;
        }
        if !self.keystore_is_test
            && let Some(reseal_secret) = outcome.reseal
        {
            let sealed_ok: bool = crate::peakcache::keystore::seal(reseal_secret);
            tracing::debug!(sealed_ok, "peak cache keystore reseal attempt finished");
        }
        tracing::info!(
            opened = ?outcome.opened,
            previous_open = outcome.previous_open,
            "peak cache unlocked from the keystore"
        );
        let older_exists: bool = match self.library.as_ref() {
            Some(current_lib) => current_lib.generations() > 1,
            None => false,
        };
        report_opened(&self.events, outcome.opened, older_exists);
        self.unlocked = true;
        self.opened_by_secret = true;
        let waiters: Vec<SyncSender<bool>> = std::mem::take(&mut self.unlock_waiters);
        for waiter in waiters {
            let _ = waiter.send(false);
        }
        return true;
    }

    /// What:
    ///     `finish_rejected_keystore_answer` answers waiting callers false
    ///     and runs the listing fallback when the store did not open from this answer.
    /// Why:
    ///     a NeedsYou, Lost or rejected secret answer either waits or rolls a generation through the fallback.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// finishRejectedAnswer(answer, reply) {
    ///   this.resolvePendingUnlockReplies(false); reply?.(false);
    ///   if (this.pendingListingFallback) this.runPendingListingFallback(answer); else this.notifySettled();
    /// }
    /// ```
    fn finish_rejected_keystore_answer(
        &mut self,
        answer: KeystoreAnswer,
        reply: Option<SyncSender<bool>>,
    ) {
        self.resolve_pending_unlock_replies(false);
        if let Some(pending_reply) = reply {
            let _ = pending_reply.send(false);
        }
        if self.pending_listing_fallback.is_some() {
            self.run_pending_listing_fallback(answer);
        } else {
            self.notify_unlock_settled();
        }
    }

    /// What:
    ///     `start_keystore_retry` begins a retry window at the clock's current time.
    /// Why:
    ///     the schedule needs the moment the unreachable answer arrived to measure its five seconds.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// startKeystoreRetry(): void { this.retry = KeystoreRetry.start(this.retryClock.now()); this.exhausted = false; }
    /// ```
    pub(super) fn start_keystore_retry(&mut self) {
        let now = self.retry_clock.now();
        self.keystore_retry = Some(KeystoreRetry::start(now));
        self.keystore_unreachable_exhausted = false;
    }

    /// What:
    ///     `next_retry_deadline` gives the actor loop the next production wake instant for retries.
    /// Why:
    ///     production wakes itself at the next due time or window end,
    ///     while a manual test clock returns no instant and drives ticks instead.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// nextRetryDeadline(): Instant | null {
    ///   const wake = this.retry?.wakeAt(); return wake == null ? null : this.retryClock.instantAt(wake);
    /// }
    /// ```
    pub(super) fn next_retry_deadline(&self) -> Option<Instant> {
        let retry = self.keystore_retry.as_ref()?;
        let wake: std::time::Duration = retry.wake_at()?;
        return self.retry_clock.instant_at(wake);
    }

    /// What:
    ///     `poll_keystore_retry` asks the schedule what to do at the clock's current time
    ///     and spawns a worker or finishes the window.
    /// Why:
    ///     the actor loop and test ticks call it without the actor ever sleeping on a keystore call.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pollKeystoreRetry(): void {
    ///   const step = this.retry?.step(this.retryClock.now());
    ///   if (step?.kind === "call") this.spawnRetryCall(step.call);
    ///   else if (step === "exhausted") this.finishRetryUnreachable();
    /// }
    /// ```
    pub(super) fn poll_keystore_retry(&mut self) {
        let now = self.retry_clock.now();
        let step: RetryStep = match self.keystore_retry.as_mut() {
            Some(retry) => retry.step(now),
            None => return,
        };
        match step {
            RetryStep::Wait => {}
            RetryStep::Exhausted => self.finish_keystore_retry_unreachable(),
            RetryStep::Call(attempt) => self.spawn_keystore_retry_call(attempt),
        }
    }

    /// What:
    ///     `spawn_keystore_retry_call` runs one quiet keystore call on its own worker thread.
    /// Why:
    ///     the platform keystore call must never block the cache actor or the window.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// spawnRetryCall(attempt) { thread.spawn(() => { const answer = this.source(); this.wake.sendRead({ kind: "retryAnswer", attempt, answer }); }); }
    /// ```
    fn spawn_keystore_retry_call(
        &self,
        attempt: u64,
    ) {
        let source = Arc::clone(&self.keystore_source);
        let wake = self.wake.clone();
        let _detached = thread::spawn(move || {
            let answer: KeystoreAnswer = (source)();
            wake.send_read(Read::KeystoreRetryAnswer {
                attempt,
                answer,
            });
        });
    }

    /// What:
    ///     `receive_keystore_retry_answer` accepts a worker's retry answer only for the attempt in flight
    ///     and feeds it through the one answer path.
    /// Why:
    ///     a late answer after a lock ended the retries must not change the store or the notices.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// receiveRetryAnswer(attempt, answer) {
    ///   if (!this.retry?.accepts(attempt)) return;
    ///   this.retry.finishAttempt(this.retryClock.now());
    ///   this.applyKeystoreAnswer(answer, null);
    /// }
    /// ```
    pub(super) fn receive_keystore_retry_answer(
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
        self.apply_keystore_answer(answer, None);
    }

    /// What:
    ///     `request_keystore_unlock` answers an explicit keystore-asking caller,
    ///     sharing an in-flight first ask or waiting on the retry window.
    /// Why:
    ///     restore asks the keystore while the listing may also want that same first quiet call,
    ///     so one worker call serves both without asking the platform twice.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// requestKeystoreUnlock(reply) {
    ///   if (this.retry) { this.pendingUnlockReplies.push(reply); return; }
    ///   this.startQuietKeystoreAsk(null, reply);
    /// }
    /// ```
    pub(super) fn request_keystore_unlock(
        &mut self,
        reply: SyncSender<bool>,
    ) {
        if self.keystore_retry.is_some() {
            self.pending_unlock_replies.push(reply);
            return;
        }
        self.start_quiet_keystore_ask(None, Some(reply));
    }

    /// What:
    ///     `start_initial_keystore_ask` starts or joins one quiet keystore worker for a listing with no stored answer
    ///     and holds the listing's finish reply until it returns.
    /// Why:
    ///     even the first quiet call of a folder open must stay off the cache actor thread.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// startInitialAsk(reply) { this.startQuietKeystoreAsk(reply, null); }
    /// ```
    pub(super) fn start_initial_keystore_ask(
        &mut self,
        reply: SyncSender<()>,
    ) {
        self.start_quiet_keystore_ask(Some(reply), None);
    }

    /// What:
    ///     `start_quiet_keystore_ask` joins an in-flight first quiet ask or spawns one worker for it.
    /// Why:
    ///     a listing and a restore ask may arrive in either order and must share one platform call.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// startQuietKeystoreAsk(finish, keystore) {
    ///   if (this.pendingInitialAsk) { finish && this.pendingInitialAsk.finishReplies.push(finish); keystore && this.pendingInitialAsk.keystoreReplies.push(keystore); return; }
    ///   const id = this.nextAskId++;
    ///   this.pendingInitialAsk = { id, finishReplies: finish ? [finish] : [], keystoreReplies: keystore ? [keystore] : [] };
    ///   thread.spawn(() => { const answer = this.source(); this.wake.sendRead({ kind: "initialAnswer", id, answer }); });
    /// }
    /// ```
    fn start_quiet_keystore_ask(
        &mut self,
        finish_reply: Option<SyncSender<()>>,
        keystore_reply: Option<SyncSender<bool>>,
    ) {
        if let Some(pending) = self.pending_initial_ask.as_mut() {
            if let Some(reply) = finish_reply {
                pending.finish_replies.push(reply);
            }
            if let Some(reply) = keystore_reply {
                pending.keystore_replies.push(reply);
            }
            return;
        }
        let ask_id: u64 = self.next_ask_id;
        self.next_ask_id += 1;
        let mut finish_replies: Vec<SyncSender<()>> = Vec::new();
        if let Some(reply) = finish_reply {
            finish_replies.push(reply);
        }
        let mut keystore_replies: Vec<SyncSender<bool>> = Vec::new();
        if let Some(reply) = keystore_reply {
            keystore_replies.push(reply);
        }
        self.pending_initial_ask = Some(PendingInitialAsk {
            id: ask_id,
            finish_replies,
            keystore_replies,
        });
        let source = Arc::clone(&self.keystore_source);
        let wake = self.wake.clone();
        let _detached = thread::spawn(move || {
            let answer: KeystoreAnswer = (source)();
            wake.send_read(Read::KeystoreInitialAnswer {
                id: ask_id,
                answer,
            });
        });
    }

    /// What:
    ///     `receive_initial_keystore_answer` accepts the listing's first quiet answer,
    ///     applies it,
    ///     and releases the finish replies it held.
    /// Why:
    ///     a listing waits for the first answer before deciding whether to start retries or run the fallback.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// receiveInitialAnswer(id, answer) {
    ///   if (this.pendingInitialAsk?.id !== id) return;
    ///   const pending = this.pendingInitialAsk; this.pendingInitialAsk = null;
    ///   this.applyKeystoreAnswer(answer, null);
    ///   for (const reply of pending.finishReplies) reply();
    ///   this.notifySettled();
    /// }
    /// ```
    pub(super) fn receive_initial_keystore_answer(
        &mut self,
        id: u64,
        answer: KeystoreAnswer,
    ) {
        let matches: bool = self
            .pending_initial_ask
            .as_ref()
            .is_some_and(|pending| return pending.id == id);
        if !matches {
            return;
        }
        let Some(pending) = self.pending_initial_ask.take() else {
            return;
        };
        let opened: bool = self.apply_keystore_answer(answer, None);
        let retry_active: bool = self.keystore_retry.is_some();
        if retry_active {
            self.pending_unlock_replies
                .extend(pending.keystore_replies);
        } else {
            for reply in pending.keystore_replies {
                let _ = reply.send(opened);
            }
        }
        for reply in pending.finish_replies {
            let _ = reply.send(());
        }
        self.notify_unlock_settled();
    }

    /// What:
    ///     `finish_keystore_retry_unreachable` ends the retry window and runs the fallback as Lost.
    /// Why:
    ///     design section 8a starts a new generation only after the retry window ends unreachable.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// finishRetryUnreachable() {
    ///   this.retry = null; this.exhausted = true; this.resolvePendingUnlockReplies(false);
    ///   if (this.pendingListingFallback) this.runPendingListingFallback("lost"); else this.notifySettled();
    /// }
    /// ```
    fn finish_keystore_retry_unreachable(&mut self) {
        self.keystore_retry = None;
        self.keystore_unreachable_exhausted = true;
        self.resolve_pending_unlock_replies(false);
        if self.pending_listing_fallback.is_some() {
            self.run_pending_listing_fallback(KeystoreAnswer::Lost);
        } else {
            self.notify_unlock_settled();
        }
    }

    /// What:
    ///     `run_pending_listing_fallback` takes the listing's saved rows and runs the fallback with `answer`.
    /// Why:
    ///     the fallback must wait for the retry answer while the actor keeps serving lookups and locks.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// runPendingListingFallback(answer) {
    ///   const pending = this.pendingListingFallback; this.pendingListingFallback = null;
    ///   if (pending) this.runUnlockFallback(pending.paths, pending.view, answer);
    ///   this.notifySettled();
    /// }
    /// ```
    pub(super) fn run_pending_listing_fallback(
        &mut self,
        answer: KeystoreAnswer,
    ) {
        let Some(pending) = self.pending_listing_fallback.take() else {
            self.notify_unlock_settled();
            return;
        };
        self.run_unlock_fallback(pending.paths, pending.view, answer);
        self.notify_unlock_settled();
    }

    /// What:
    ///     `cancel_keystore_retry_for_lock` ends retries and releases every waiter once a lock opens the store.
    /// Why:
    ///     a lock that opens the store meanwhile must stop further quiet calls and skip the lost fallback.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// cancelRetryForLock() {
    ///   this.retry = null; this.pendingListingFallback = null;
    ///   const initial = this.pendingInitialAsk; this.pendingInitialAsk = null;
    ///   initial?.finishReplies.forEach((reply) => reply());
    ///   this.resolvePendingUnlockReplies(false); this.notifySettled();
    /// }
    /// ```
    pub(super) fn cancel_keystore_retry_for_lock(&mut self) {
        self.keystore_retry = None;
        self.pending_listing_fallback = None;
        if let Some(pending) = self.pending_initial_ask.take() {
            for reply in pending.finish_replies {
                let _ = reply.send(());
            }
            for reply in pending.keystore_replies {
                let _ = reply.send(false);
            }
        }
        self.resolve_pending_unlock_replies(false);
        self.notify_unlock_settled();
    }

    /// What:
    ///     `resolve_pending_unlock_replies` answers every held keystore-asking caller with `opened`.
    /// Why:
    ///     the restore's keystore worker waits for the retry decision on its own thread.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// resolvePendingUnlockReplies(opened) { for (const reply of this.pendingUnlockReplies.splice(0)) reply(opened); }
    /// ```
    pub(super) fn resolve_pending_unlock_replies(
        &mut self,
        opened: bool,
    ) {
        let replies: Vec<SyncSender<bool>> = std::mem::take(&mut self.pending_unlock_replies);
        for reply in replies {
            let _ = reply.send(opened);
        }
    }

    /// What:
    ///     `wait_unlock_settled` replies now when no retry, first ask or fallback is pending,
    ///     or holds the reply until they settle.
    /// Why:
    ///     restore's walk worker waits here before announcing its finished walk,
    ///     and tests use it as the barrier after a clock step.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// waitUnlockSettled(reply) { if (this.unlockSettled()) reply(); else this.settledWaiters.push(reply); }
    /// ```
    pub(super) fn wait_unlock_settled(
        &mut self,
        reply: SyncSender<()>,
    ) {
        if self.unlock_settled() {
            let _ = reply.send(());
            return;
        }
        self.settled_waiters.push(reply);
    }

    /// What:
    ///     `unlock_settled` tells whether the listing's unlock decision has settled.
    /// Why:
    ///     a restore must wait through retries and the fallback before it resolves a sealed selection.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// unlockSettled(): boolean {
    ///   return !this.listingActive && !this.retry && !this.pendingInitialAsk && !this.pendingListingFallback && this.pendingUnlockReplies.length === 0;
    /// }
    /// ```
    fn unlock_settled(&self) -> bool {
        return !self.listing_active
            && self.keystore_retry.is_none()
            && self.pending_initial_ask.is_none()
            && self.pending_listing_fallback.is_none()
            && self.pending_unlock_replies.is_empty();
    }

    /// What:
    ///     `notify_unlock_settled` releases every waiter once the listing's unlock decision settled.
    /// Why:
    ///     retry answers, locks and fallbacks all end at different points and all wake the same waiters.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// notifySettled() { if (!this.unlockSettled()) return; for (const waiter of this.settledWaiters.splice(0)) waiter(); }
    /// ```
    pub(super) fn notify_unlock_settled(&mut self) {
        if !self.unlock_settled() {
            return;
        }
        let waiters: Vec<SyncSender<()>> = std::mem::take(&mut self.settled_waiters);
        for waiter in waiters {
            let _ = waiter.send(());
        }
    }
}
