//! Selected-track opening and unlock waits on the cache actor.
//!
//! What:
//! These methods extend `ActorState` with the three-way selected-track answer,
//! the pending requests that wait for the cache to unlock,
//! and the replies sent when unlock succeeds or when the keystore settles locked.
//! Why:
//! a Play request that finds the saved selection locked waits off the main thread for the cache to unlock,
//! and the wait ends when the cache unlocks or the keystore gives its final answer or its retry window ends.

/// Import the bounded reply channel sender used by pending waiters.
/// What:
///     `SyncSender<T>` is one end of a channel with a bounded capacity.
/// Why:
///     Every waiting request receives exactly one answer from the actor thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SyncSender } from "node:worker_threads";
/// ```
use std::sync::mpsc::SyncSender;
/// Import the elapsed duration type each waiting request's deadline is stored in.
/// What:
///     `std::time::Duration` is a non-negative span of time in seconds and nanoseconds,
///     used here on the retry clock's monotone timeline.
/// Why:
///     Each request's deadline is compared against the actor's retry clock without sleeping.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Duration = number; // milliseconds on a monotone clock
/// ```
use std::time::Duration;

/// Import the shared retry window that bounds how long each waiting request may wait.
/// What:
///     `KEYSTORE_RETRY_WINDOW` is the shared five-second duration of the quiet keystore retry schedule.
/// Why:
///     A waiting request uses that same window from when it began to wait,
/// so no new number is introduced.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { KEYSTORE_RETRY_WINDOW } from "truepeak-core/cache_keystore.ts";
/// ```
use truepeak_core::KEYSTORE_RETRY_WINDOW;
/// Import the shared keystore answer the settled-lock check reads.
/// What:
///     `KeystoreAnswer` is the four-way quiet keystore result shared with `truepeak-core`.
/// Why:
///     A settled-lock check depends on whether the answer was `Unreachable` or final.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { KeystoreAnswer } from "truepeak-core/cache_keystore.ts";
/// ```
use truepeak_core::KeystoreAnswer;

/// Import the three-way selected-track answer the parent module defines.
use super::SelectedOpenState;

/// Import the actor state these operations extend.
use super::ActorState;

/// Selected-track opening and unlock waiting over the actor state.
impl ActorState {
    /// What:
    ///     `fn selected_open_state` answers whether the cache can open `sealed` right now:
    ///     opened with plaintext,
    ///     locked for now,
    ///     or unlocked with no retained secret that opens the bytes.
    /// Why:
    ///     the app must tell a cache that is still locked from a selection no key opens.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// selectedOpenState(sealed: Uint8Array): SelectedOpenState {
    ///   if (!this.unlocked) return { kind: "locked" };
    ///   const plain = this.library?.openSessionSelected(sealed);
    ///   return plain ? { kind: "opened", plaintext: plain } : { kind: "unusable" };
    /// }
    /// ```
    pub(crate) fn selected_open_state(
        &self,
        sealed: &[u8],
    ) -> SelectedOpenState {
        // What:     Answer `Locked` while the cache is not unlocked.
        // Why:      No generation secret is available yet, so opening cannot be decided.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!this.unlocked) return { kind: "locked" };
        // ```
        if !self.unlocked {
            return SelectedOpenState::Locked;
        }
        // What:     Ask the unlocked library to open the sealed bytes under any retained generation secret.
        // Why:      The selection may belong to an older generation that stays open beside the working one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const plain = this.library?.openSessionSelected(sealed);
        // ```
        let opened: Option<Vec<u8>> = match self.library.as_ref() {
            Some(library) => library.open_session_selected(sealed),
            None => None,
        };
        // What:     Return the plaintext when one opened, otherwise `Unusable`.
        // Why:      An unlocked cache that cannot open the bytes says so as its own answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return plain !== undefined ? { kind: "opened", plaintext: plain } : { kind: "unusable" };
        // ```
        return match opened {
            Some(plain) => SelectedOpenState::Opened(plain),
            None => SelectedOpenState::Unusable,
        };
    }

    /// What:
    ///     `fn open_selected_request` answers an open request now when possible,
    ///     or keeps it pending until unlock,
    ///     the keystore settles,
    ///     or its own retry window ends.
    /// Why:
    ///     the actor must not block its event loop while it waits for an unlock,
    ///     and the waiting request is answered as soon as the answer is known or its deadline passes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// openSelectedRequest(sealed, waitForUnlock, reply): void {
    ///   const state = this.selectedOpenState(sealed);
    ///   if (!waitForUnlock || state.kind !== "locked" || this.keystoreSettledLocked()) { reply.send(state); return; }
    ///   const deadline = this.retryClock.now() + KEYSTORE_RETRY_WINDOW;
    ///   this.pendingSelectionOpens.push([sealed, reply, deadline]);
    /// }
    /// ```
    pub(crate) fn open_selected_request(
        &mut self,
        sealed: Vec<u8>,
        wait_for_unlock: bool,
        reply: SyncSender<SelectedOpenState>,
    ) {
        // What:     Read the answer the unlocked state allows now.
        // Why:      An already unlocked cache answers without waiting for any keystore event.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const state = this.selectedOpenState(sealed);
        // ```
        let state: SelectedOpenState = self.selected_open_state(&sealed);
        // What:     Answer now unless this request waits for an unlock that is still to come.
        // Why:      A non-waiting caller or a settled locked cache must not leave a request pending forever.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!waitForUnlock || state.kind !== "locked" || this.keystoreSettledLocked()) { reply.send(state); return; }
        // ```
        if !wait_for_unlock
            || !matches!(state, SelectedOpenState::Locked)
            || self.keystore_settled_locked()
        {
            let _ = reply.send(state);
            return;
        }
        // What:     Compute this request's deadline as the retry clock's current time plus the shared window.
        // Why:      A request that begins to wait late gets its own whole window from this moment.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const deadline = this.retryClock.now() + KEYSTORE_RETRY_WINDOW;
        // ```
        let deadline: Duration = self.retry_clock.now() + KEYSTORE_RETRY_WINDOW;
        // What:     Keep the sealed bytes, reply channel, and deadline for the unlock, settled-lock, or timeout reply.
        // Why:      The actor serves other requests in between and answers this one from those events or its deadline.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.pendingSelectionOpens.push([sealed, reply, deadline]);
        // ```
        self.pending_selection_opens.push((sealed, reply, deadline));
    }

    /// What:
    ///     `fn await_unlocked_request` answers an unlock wait now when settled,
    ///     or keeps it pending until the cache unlocks,
    ///     the keystore settles locked,
    ///     or its own retry window ends.
    /// Why:
    ///     a gain lookup during a track's file open waits for the cache to unlock without blocking the actor,
    ///     and its own deadline bounds that wait even when a keystore call never returns.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// awaitUnlockedRequest(reply): void {
    ///   if (this.unlocked) { reply.send(true); return; }
    ///   if (this.keystoreSettledLocked()) { reply.send(false); return; }
    ///   const deadline = this.retryClock.now() + KEYSTORE_RETRY_WINDOW;
    ///   this.pendingUnlockWaiters.push([reply, deadline]);
    /// }
    /// ```
    pub(crate) fn await_unlocked_request(
        &mut self,
        reply: SyncSender<bool>,
    ) {
        // What:     Answer true at once when the cache is already unlocked.
        // Why:      Later starts and lookups then pay no waiting.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.unlocked) { reply.send(true); return; }
        // ```
        if self.unlocked {
            let _ = reply.send(true);
            return;
        }
        // What:     Answer false at once when the keystore already settled without an unlocked cache.
        // Why:      A later wait must end at the same settled answer instead of hanging.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.keystoreSettledLocked()) { reply.send(false); return; }
        // ```
        if self.keystore_settled_locked() {
            let _ = reply.send(false);
            return;
        }
        // What:     Compute this waiter's deadline from the current retry time and the shared window.
        // Why:      A late waiter gets its own whole window rather than another waiter's deadline.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const deadline = this.retryClock.now() + KEYSTORE_RETRY_WINDOW;
        // ```
        let deadline: Duration = self.retry_clock.now() + KEYSTORE_RETRY_WINDOW;
        // What:     Keep the reply channel and deadline for the unlock, settled-lock, or timeout event.
        // Why:      The caller's worker thread blocks on it while the actor keeps serving requests.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.pendingUnlockWaiters.push([reply, deadline]);
        // ```
        self.pending_unlock_waiters.push((reply, deadline));
    }

    /// What:
    ///     `fn answer_unlock_settled` releases every waiting request now that the cache is unlocked.
    /// Why:
    ///     a waiting Play request and a waiting gain lookup must resume as soon as an unlock succeeds.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// answerUnlockSettled(): void {
    ///   for (const reply of this.pendingUnlockWaiters.splice(0)) reply.send(true);
    ///   for (const [sealed, reply] of this.pendingSelectionOpens.splice(0)) reply.send(this.selectedOpenState(sealed));
    /// }
    /// ```
    pub(crate) fn answer_unlock_settled(&mut self) {
        // What:     `for (const reply of this.pendingUnlockWaiters) reply.send(true); this.pendingUnlockWaiters = [];`
        //           sends true to each waiter.
        // Why:      Each waiter learns the cache is unlocked once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const reply of this.pendingUnlockWaiters) reply.send(true);
        // this.pendingUnlockWaiters = [];
        // ```
        let waiters: Vec<(SyncSender<bool>, Duration)> =
            std::mem::take(&mut self.pending_unlock_waiters);
        for (reply, _deadline) in waiters {
            let _ = reply.send(true);
        }
        // What:     Take every pending selected-open request out of the list.
        // Why:      The loop below asks the unlocked library once per request without borrowing the list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pending = this.pendingSelectionOpens; this.pendingSelectionOpens = [];
        // ```
        let pending: Vec<(Vec<u8>, SyncSender<SelectedOpenState>, Duration)> =
            std::mem::take(&mut self.pending_selection_opens);
        for (sealed, reply, _deadline) in pending {
            // What:     Answer each request with the state the unlocked cache gives its bytes.
            // Why:      The opened plaintext or the unusable answer is now known.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // reply.send(this.selectedOpenState(sealed));
            // ```
            let state: SelectedOpenState = self.selected_open_state(&sealed);
            let _ = reply.send(state);
        }
    }

    /// What:
    ///     `fn answer_unlock_locked_final` releases every waiting request with the locked answer.
    /// Why:
    ///     the wait ends when the keystore has given its final answer or its retry window ended without an unlock.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// answerUnlockLockedFinal(): void {
    ///   for (const reply of this.pendingUnlockWaiters.splice(0)) reply.send(false);
    ///   for (const [, reply] of this.pendingSelectionOpens.splice(0)) reply.send({ kind: "locked" });
    /// }
    /// ```
    pub(crate) fn answer_unlock_locked_final(&mut self) {
        if self.unlock_wait_blocked() {
            return;
        }
        // What:     `for (const reply of this.pendingUnlockWaiters) reply.send(false); this.pendingUnlockWaiters = [];`
        //           sends false to each waiter.
        // Why:      A caller waiting for an unlock must stop when the keystore settled locked.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const reply of this.pendingUnlockWaiters) reply.send(false);
        // this.pendingUnlockWaiters = [];
        // ```
        let waiters: Vec<(SyncSender<bool>, Duration)> =
            std::mem::take(&mut self.pending_unlock_waiters);
        for (reply, _deadline) in waiters {
            let _ = reply.send(false);
        }
        // What:     `for (const [, reply] of this.pendingSelectionOpens) reply.send({ kind: "locked" });
        //           this.pendingSelectionOpens = [];` sends locked to each pending request.
        // Why:      Each Play request ends with the locked reason instead of waiting forever.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const [, reply] of this.pendingSelectionOpens) reply.send({ kind: "locked" });
        // this.pendingSelectionOpens = [];
        // ```
        let pending: Vec<(Vec<u8>, SyncSender<SelectedOpenState>, Duration)> =
            std::mem::take(&mut self.pending_selection_opens);
        for (_sealed, reply, _deadline) in pending {
            let _ = reply.send(SelectedOpenState::Locked);
        }
    }

    /// What:
    ///     `fn earliest_unlock_wait_deadline` returns the earliest deadline among every waiting request,
    ///     or `None` when no request waits.
    /// Why:
    ///     the actor loop wakes once at the next deadline instead of polling while requests wait.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// earliestUnlockWaitDeadline(): Duration | null {
    ///   let earliest: Duration | null = null;
    ///   for (const [, , deadline] of this.pendingSelectionOpens) earliest = earlier(earliest, deadline);
    ///   for (const [, deadline] of this.pendingUnlockWaiters) earliest = earlier(earliest, deadline);
    ///   return earliest;
    /// }
    /// ```
    pub(crate) fn earliest_unlock_wait_deadline(&self) -> Option<Duration> {
        if self.unlock_wait_blocked() {
            return None;
        }
        // What:     Hold the smallest deadline seen so far, starting with none.
        // Why:      Both waiting lists contribute to one wake instant for the actor loop.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let earliest: Duration | null = null;
        // ```
        let mut earliest: Option<Duration> = None;
        // What:     Visit every pending selected-open request and fold its deadline into the earliest one.
        // Why:      The earliest selected-open deadline must wake the actor even when no retry is scheduled.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const [, , deadline] of this.pendingSelectionOpens) earliest = earlier(earliest, deadline);
        // ```
        for (_sealed, _reply, deadline) in &self.pending_selection_opens {
            // What:     Compare the stored deadline with the current earliest using the smaller of the two.
            // Why:      The loop keeps the minimum across every waiting request.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // earliest = earliest === null ? deadline : Math.min(earliest, deadline);
            // ```
            let next: Duration = match earliest {
                Some(current) => current.min(*deadline),
                None => *deadline,
            };
            earliest = Some(next);
        }
        // What:     Visit every pending unlock waiter and fold its deadline into the same earliest one.
        // Why:      A gain lookup's wait deadline wakes the actor alongside selected-open deadlines.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const [, deadline] of this.pendingUnlockWaiters) earliest = earlier(earliest, deadline);
        // ```
        for (_reply, deadline) in &self.pending_unlock_waiters {
            let next: Duration = match earliest {
                Some(current) => current.min(*deadline),
                None => *deadline,
            };
            earliest = Some(next);
        }
        // What:     Return the earliest deadline, or `None` when both lists were empty.
        // Why:      `None` tells the actor loop there is no request wait to wake for.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return earliest;
        // ```
        return earliest;
    }

    /// What:
    ///     `fn expire_unlock_waits` answers every waiting request whose own deadline has passed at `now`
    ///     with the locked answer and keeps the rest pending.
    /// Why:
    ///     a keystore call that never returns must not leave any request waiting forever.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// expireUnlockWaits(now: Duration): void {
    ///   this.pendingSelectionOpens = this.pendingSelectionOpens.filter(([sealed, reply, deadline]) => {
    ///     if (now >= deadline) { reply.send({ kind: "locked" }); return false; }
    ///     return true;
    ///   });
    ///   this.pendingUnlockWaiters = this.pendingUnlockWaiters.filter(([reply, deadline]) => {
    ///     if (now >= deadline) { reply.send(false); return false; }
    ///     return true;
    ///   });
    /// }
    /// ```
    pub(crate) fn expire_unlock_waits(
        &mut self,
        now: Duration,
    ) {
        if self.unlock_wait_blocked() {
            return;
        }
        // What:     Take every pending selected-open request out of the state list.
        // Why:      The loop sends locked replies and rebuilds the list with only the unexpired requests.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pendingOpens = this.pendingSelectionOpens; this.pendingSelectionOpens = [];
        // ```
        let pending_opens: Vec<(Vec<u8>, SyncSender<SelectedOpenState>, Duration)> =
            std::mem::take(&mut self.pending_selection_opens);
        // What:     Build a fresh list for the selected-open requests whose deadline has not passed.
        // Why:      Expired requests are answered now and must not stay in the waiting state.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const stillOpen: Array<[Uint8Array, Reply, Duration]> = [];
        // ```
        let mut still_open: Vec<(Vec<u8>, SyncSender<SelectedOpenState>, Duration)> = Vec::new();
        // What:     Check each selected-open request against `now`.
        // Why:      A request at or past its deadline answers locked; an earlier one keeps waiting.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const [sealed, reply, deadline] of pendingOpens) { ... }
        // ```
        for (sealed, reply, deadline) in pending_opens {
            if now >= deadline {
                // What:     Send the locked answer to the expired selected-open request.
                // Why:      Its own retry window ended without an unlock, so the Play request can stop waiting.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // reply.send({ kind: "locked" });
                // ```
                let _ = reply.send(SelectedOpenState::Locked);
            } else {
                // What:     Keep a request whose deadline is still in the future.
                // Why:      A later unlock or keystore answer must still reach it.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // stillOpen.push([sealed, reply, deadline]);
                // ```
                still_open.push((sealed, reply, deadline));
            }
        }
        // What:     Store the selected-open requests that have not reached their deadline.
        // Why:      The next tick and unlock events see only the still-waiting requests.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.pendingSelectionOpens = stillOpen;
        // ```
        self.pending_selection_opens = still_open;
        // What:     Take every pending unlock waiter out of the state list.
        // Why:      The loop sends `false` to expired waiters and rebuilds the list with the rest.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pendingWaiters = this.pendingUnlockWaiters; this.pendingUnlockWaiters = [];
        // ```
        let pending_waiters: Vec<(SyncSender<bool>, Duration)> =
            std::mem::take(&mut self.pending_unlock_waiters);
        // What:     Build a fresh list for the unlock waiters whose deadline has not passed.
        // Why:      Expired waiters are answered now and must not stay in the waiting state.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const stillWaiting: Array<[Reply, Duration]> = [];
        // ```
        let mut still_waiting: Vec<(SyncSender<bool>, Duration)> = Vec::new();
        // What:     Check each unlock waiter against `now`.
        // Why:      A waiter at or past its deadline answers false; an earlier one keeps waiting.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const [reply, deadline] of pendingWaiters) { ... }
        // ```
        for (reply, deadline) in pending_waiters {
            if now >= deadline {
                // What:     Send false to the expired unlock waiter.
                // Why:      Its own retry window ended without an unlock, so the gain lookup stops waiting.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // reply.send(false);
                // ```
                let _ = reply.send(false);
            } else {
                // What:     Keep an unlock waiter whose deadline is still in the future.
                // Why:      A later unlock or keystore answer must still reach it.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // stillWaiting.push([reply, deadline]);
                // ```
                still_waiting.push((reply, deadline));
            }
        }
        // What:     Store the unlock waiters that have not reached their deadline.
        // Why:      The next tick and unlock events see only the still-waiting requests.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.pendingUnlockWaiters = stillWaiting;
        // ```
        self.pending_unlock_waiters = still_waiting;
    }

    /// What:
    ///     `fn keystore_settled_locked` reports whether the keystore has already given an answer under which no
    ///     unlock is coming any more while the cache stays locked.
    /// Why:
    ///     a request arriving after that point ends at once with the locked answer instead of waiting for an event
    ///     that will not come.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// keystoreSettledLocked(): boolean {
    ///   if (this.unlocked || !this.keystoreKnown || this.keystoreRetry !== null) return false;
    ///   if (this.keystore.kind === "unreachable") return this.keystoreUnreachableExhausted;
    ///   return true;
    /// }
    /// ```
    pub(super) fn keystore_settled_locked(&self) -> bool {
        if self.unlock_wait_blocked() {
            return false;
        }
        // What:     An unlocked cache or an unknown or retrying keystore is not settled locked.
        // Why:      Those states can still end in an unlock, so waiters keep waiting.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.unlocked || !this.keystoreKnown || this.keystoreRetry !== null) return false;
        // ```
        if self.unlocked || !self.keystore_known || self.keystore_retry.is_some() {
            return false;
        }
        // What:     Return whether an Unreachable answer already used up its retry window.
        // Why:      Only the exhausted Unreachable answer counts as settled; a fresh one starts retries.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.keystore.kind === "unreachable") return this.keystoreUnreachableExhausted;
        // ```
        if matches!(self.keystore, KeystoreAnswer::Unreachable) {
            return self.keystore_unreachable_exhausted;
        }
        // What:     Return true for the other known answers.
        // Why:      Opened, Lost and NeedsYou are final answers and no retry call follows them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return true;
        // ```
        return true;
    }
}
