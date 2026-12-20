//! The listing's first quiet keystore ask,
//! explicit unlock asks,
//! and the unlock-settled waiters for the cache actor.
//!
//! What:
//! These methods extend `ActorState` with one shared first quiet call,
//! worker answers for that call,
//! and the waiters that wait until retries and fallback settle.
//! Why:
//! a listing and a restore ask may arrive in either order,
//! and both must share one off-actor quiet keystore call without asking the platform twice.

/// Import the bounded reply sender used by held finish and settle waiters.
use std::sync::mpsc::SyncSender;
/// Import thread spawning for the workers that ask and reseal the quiet keystore.
use std::thread;

/// Import the four-way keystore answer shared with the cache crate.
use truepeak_core::KeystoreAnswer;
/// Import the worker answer variant the first quiet ask sends back.
use super::Read;
/// Import the actor state these operations extend.
use super::actor::{
    ActorState,
    PendingInitialAsk,
};

/// First quiet ask and settle-waiter operations over the actor state.
impl ActorState {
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
    ///     `start_initial_keystore_ask` starts or joins one quiet keystore worker for a listing with no stored answer,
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
    ///     `start_lookup_keystore_ask` starts the same quiet keystore worker for a lookup or write that found the store
    ///     closed with no ask or retry under way.
    /// Why:
    ///     the platform call runs off the cache actor thread and its answer returns through the same shared answer path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// startLookupKeystoreAsk() { this.startQuietKeystoreAsk(null, null); }
    /// ```
    pub(super) fn start_lookup_keystore_ask(&mut self) {
        // What:     Start or join one quiet keystore call with no listing reply attached.
        // Why:      the lookup already answered false, and the worker answer will open or retry the store later.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.startQuietKeystoreAsk(null, null);
        // ```
        self.start_quiet_keystore_ask(None, None);
    }

    /// What:
    ///     `spawn_keystore_reseal` sends one best-effort keystore seal to a worker thread.
    /// Why:
    ///     sealing is a platform keystore call too,
    ///     so it must stay off the cache actor thread and never delay a lookup.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// spawnKeystoreReseal(secret: Uint8Array): void {
    ///   if (this.keystoreIsTest) return;
    ///   thread.spawn(() => log.debug({ sealedOk: keystore.seal(secret) }));
    /// }
    /// ```
    pub(super) fn spawn_keystore_reseal(
        &self,
        secret: [u8; 32],
    ) {
        // What:     Skip sealing when the actor uses a test keystore source.
        // Why:      tests must never ask or write this machine's real keyring.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.keystoreIsTest) return;
        // ```
        if self.keystore_is_test {
            return;
        }
        // What:     Run the platform seal on a detached worker thread.
        // Why:      the bounded D-Bus or keychain call must not block the actor's queue.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // thread.spawn(() => keystore.seal(secret));
        // ```
        let _detached = thread::spawn(move || {
            // What:     Seal the recovered secret and keep the boolean result for the log.
            // Why:      the best-effort seal reports through the existing debug line.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const sealedOk = keystore.seal(secret);
            // ```
            let sealed_ok: bool = crate::peakcache::keystore::seal(secret);
            // What:     Log the seal outcome on the worker.
            // Why:      production diagnostics keep the same fact without blocking the actor.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // log.debug({ sealedOk }, "peak cache keystore reseal attempt finished");
            // ```
            tracing::debug!(sealed_ok, "peak cache keystore reseal attempt finished");
        });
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
        let source = self.keystore_source.clone();
        let wake = self.wake.clone();
        let _detached = thread::spawn(move || {
            let answer: KeystoreAnswer = source.answer();
            wake.send_read(Read::KeystoreInitialAnswer {
                id: ask_id,
                answer,
            });
        });
    }

    /// What:
    ///     `receive_initial_keystore_answer` accepts the listing's first quiet answer,
    ///     applies it,
    ///     and releases the replies it held.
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
        let matches: bool = match self.pending_initial_ask.as_ref() {
            Some(pending) => pending.id == id,
            None => false,
        };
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
    ///     `wait_unlock_settled` replies now when no retry,
    ///     first ask or fallback is pending,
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
    ///     retry answers,
    ///     locks and fallbacks all end at different points and all wake the same waiters.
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
        // What:     Take every test flush reply held while an unlock question was out.
        // Why:      those flushes must persist the writes replayed by the answer before the test continues.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const flushReplies = this.pendingFlushReplies.splice(0);
        // ```
        let flush_replies: Vec<SyncSender<()>> = std::mem::take(&mut self.pending_flush_replies);
        // What:     Flush the settled store and answer each held flush caller.
        // Why:      a test's flush barrier is only done once the replayed writes are on disk.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const reply of flushReplies) { this.flush(); reply(); }
        // ```
        for reply in flush_replies {
            self.flush();
            let _ = reply.send(());
        }
    }
}
