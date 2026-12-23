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
use std::sync::mpsc::SyncSender;

/// Import the shared keystore answer the settled-lock check reads.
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
    ///     or keeps it pending until unlock or the keystore settles.
    /// Why:
    ///     the actor must not block its event loop while it waits for an unlock,
    ///     and the waiting request is answered as soon as the answer is known.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// openSelectedRequest(sealed, waitForUnlock, reply): void {
    ///   const state = this.selectedOpenState(sealed);
    ///   if (!waitForUnlock || state.kind !== "locked" || this.keystoreSettledLocked()) { reply.send(state); return; }
    ///   this.pendingSelectionOpens.push([sealed, reply]);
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
        // What:     Keep the sealed bytes and reply channel for the unlock or settled-lock reply.
        // Why:      The actor serves other requests in between and answers this one from those events.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.pendingSelectionOpens.push([sealed, reply]);
        // ```
        self.pending_selection_opens.push((sealed, reply));
    }

    /// What:
    ///     `fn await_unlocked_request` answers an unlock wait now when settled,
    ///     or keeps it pending until the cache unlocks or the keystore settles locked.
    /// Why:
    ///     a gain lookup during a track's file open waits for the cache to unlock without blocking the actor.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// awaitUnlockedRequest(reply): void {
    ///   if (this.unlocked) { reply.send(true); return; }
    ///   if (this.keystoreSettledLocked()) { reply.send(false); return; }
    ///   this.pendingUnlockWaiters.push(reply);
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
        // What:     Keep the reply channel for the unlock or settled-lock event.
        // Why:      The caller's worker thread blocks on it while the actor keeps serving requests.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.pendingUnlockWaiters.push(reply);
        // ```
        self.pending_unlock_waiters.push(reply);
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
        let waiters: Vec<SyncSender<bool>> = std::mem::take(&mut self.pending_unlock_waiters);
        for reply in waiters {
            let _ = reply.send(true);
        }
        // What:     Take every pending selected-open request out of the list.
        // Why:      The loop below asks the unlocked library once per request without borrowing the list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pending = this.pendingSelectionOpens; this.pendingSelectionOpens = [];
        // ```
        let pending: Vec<(Vec<u8>, SyncSender<SelectedOpenState>)> =
            std::mem::take(&mut self.pending_selection_opens);
        for (sealed, reply) in pending {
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
        // What:     `for (const reply of this.pendingUnlockWaiters) reply.send(false); this.pendingUnlockWaiters = [];`
        //           sends false to each waiter.
        // Why:      A caller waiting for an unlock must stop when the keystore settled locked.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const reply of this.pendingUnlockWaiters) reply.send(false);
        // this.pendingUnlockWaiters = [];
        // ```
        let waiters: Vec<SyncSender<bool>> = std::mem::take(&mut self.pending_unlock_waiters);
        for reply in waiters {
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
        let pending: Vec<(Vec<u8>, SyncSender<SelectedOpenState>)> =
            std::mem::take(&mut self.pending_selection_opens);
        for (_sealed, reply) in pending {
            let _ = reply.send(SelectedOpenState::Locked);
        }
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
    fn keystore_settled_locked(&self) -> bool {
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
