//! Cache unlocking and lock-attempt operations for the Android service actor.
//!
//! What:
//! These methods extend `ActorState` with recording an unlock,
//! queuing a reseal for a lock-opened secret,
//! trying a view's time and Opus locks without starting a new generation,
//! trying an exact listing's locks at walk end,
//! and unlocking from the current keystore answer.
//! Why:
//! All methods run on the actor thread,
//! so the view map needs no lock of its own,
//! while view registration and relocking live in `service_actor_view_registration.rs`.

/// Import the standard I/O result type for the unlock helper.
use std::io;
/// Import shared ownership so the unlock closure owns its metadata copy.
use std::sync::Arc;

/// Import the descriptor-backed content read shared with view registration.
use crate::service_views::SharedFileOpener;
/// Import shared cache types used by unlock and lock attempts.
use truepeak_core::{
    KeystoreAnswer,
    PrivacyCacheLibrary,
    PrivacyCacheListed,
    PrivacyCacheOpened,
    PrivacyCacheUnlocked,
};

/// Import the actor state this module extends.
use super::ActorState;

/// Unlock through a resolver whose closure the callee keeps for the whole call.
fn unlock_with_resolver<F>(
    lib: &mut PrivacyCacheLibrary,
    listed: &[PrivacyCacheListed],
    keystore: KeystoreAnswer,
    mut opus_content: F,
) -> io::Result<PrivacyCacheUnlocked>
where
    F: FnMut(usize) -> Option<u128> + 'static,
{
    return lib.unlock(listed, keystore, &mut opus_content);
}

/// Read the Opus content ID of view entry `index` through the registered opener.
fn opus_content_at(
    listed: &[PrivacyCacheListed],
    uris: &[String],
    opener: Option<&SharedFileOpener>,
    index: usize,
) -> Option<u128> {
    let file = listed.get(index)?;
    let uri = uris.get(index)?;
    let opener_ref = opener?;
    return crate::service_views::read_opus_content(opener_ref.as_ref(), uri, file.size);
}

/// Answer that no Opus lock can be resolved for an index.
fn none_opus_content(_index: usize) -> Option<u128> {
    return None;
}

/// Unlock and lock-attempt operations performed on the actor thread.
impl ActorState {
    /// What:
    ///     `mark_opened` records a successful unlock outcome and ends any retry window.
    /// Why:
    ///     a lock or accepted keystore answer opening a generation means no retry call or fallback may run.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// markOpened(unlocked: Unlocked): boolean {
    ///   if (unlocked.opened === "waiting" || unlocked.opened === "closed") return false;
    ///   if (unlocked.reseal) this.pendingReseal = unlocked.reseal;
    ///   this.opened = unlocked.opened; this.unlocked = true; this.retry = null; return true;
    /// }
    /// ```
    fn mark_opened(
        &mut self,
        unlocked: PrivacyCacheUnlocked,
    ) -> bool {
        if matches!(
            unlocked.opened,
            PrivacyCacheOpened::Waiting | PrivacyCacheOpened::Closed
        ) {
            return false;
        }
        if let Some(secret) = unlocked.reseal {
            self.request_reseal(secret);
        }
        tracing::info!(
            opened = ?unlocked.opened,
            previous_open = unlocked.previous_open,
            "android encrypted peak cache unlocked"
        );
        self.opened = Some(unlocked.opened);
        self.unlocked = true;
        self.keystore_retry = None;
        self.keystore_unreachable_exhausted = false;
        // What:     Release every request that waited for the cache to unlock.
        // Why:      A waiting Play request and a waiting gain lookup resume as soon as an unlock succeeds.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.answerUnlockSettled();
        // ```
        self.answer_unlock_settled();
        return true;
    }

    /// What:
    ///     `queue_reseal_for_lock` asks Kotlin to seal the secret a lock recovered when the keystore did not answer.
    /// Why:
    ///     design section 8a seals a lock-recovered secret again where the keystore answered Lost or Unreachable.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// queueResealForLock(): void {
    ///   if (!isLostOrUnreachable(this.keystore) || this.pendingReseal) return;
    ///   this.pendingReseal = this.library?.cache().secret() ?? null;
    /// }
    /// ```
    pub(super) fn queue_reseal_for_lock(&mut self) {
        if !matches!(
            self.keystore,
            KeystoreAnswer::Lost | KeystoreAnswer::Unreachable
        ) {
            return;
        }
        if self.pending_reseal.is_some() {
            return;
        }
        let secret: Option<[u8; 32]> = match self.library.as_ref() {
            Some(lib) => lib.cache().secret(),
            None => None,
        };
        if let Some(recovered) = secret {
            self.request_reseal(recovered);
        }
    }

    /// What:
    ///     `unlock_from_current_answer` tries to open the library from the stored keystore answer
    ///     and any registered view's locks.
    /// Why:
    ///     the initial answer and a retry answer both need the same unlock path,
    ///     and an exhausted Unreachable answer goes on as for Lost.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// unlockFromCurrentAnswer(): boolean {
    ///   if (this.unlocked || !this.keystoreKnown) return this.unlocked;
    ///   const answer = this.keystore.kind === "unreachable" ? (this.exhausted ? "lost" : null) : this.keystore;
    ///   if (answer === null) return false;
    ///   const unit = this.views.keys().next().value;
    ///   if (unit === undefined && answer.kind !== "opened") return false;
    ///   return this.ensureUnlocked(unit, []);
    /// }
    /// ```
    pub(super) fn unlock_from_current_answer(&mut self) -> bool {
        if self.unlocked || !self.keystore_known {
            return self.unlocked;
        }
        if matches!(self.keystore, KeystoreAnswer::Unreachable)
            && !self.keystore_unreachable_exhausted
        {
            return false;
        }
        let unit_key: Option<String> = self.views.keys().next().cloned();
        if unit_key.is_none() && !matches!(self.keystore, KeystoreAnswer::Opened(_)) {
            return false;
        }
        return self.ensure_unlocked(unit_key.as_deref(), &[]);
    }

    /// What:
    ///     `try_locks_only` tries time and Opus locks for one registered view without starting a new generation.
    /// Why:
    ///     while the keystore ask is pending or retrying,
    ///     a lock that opens the store ends the retries,
    ///     while no lock leaves the store closed for the retry window to finish.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// tryLocksOnly(unit: string): boolean {
    ///   const view = this.views.get(unit);
    ///   if (!view || view.listed.length === 0) return false;
    ///   const outcome = this.library.unlock(view.listed, KeystoreAnswer.NeedsYou, opusResolver(view));
    ///   if (outcome.opened !== "timeLock" && outcome.opened !== "opusLock") return false;
    ///   const opened = this.markOpened(outcome);
    ///   if (opened) this.queueResealForLock();
    ///   return opened;
    /// }
    /// ```
    pub(super) fn try_locks_only(
        &mut self,
        unit: &str,
    ) -> bool {
        if self.unlocked {
            return true;
        }
        let Some(stored) = self.views.get(unit) else {
            return false;
        };
        if stored.listed.is_empty() {
            return false;
        }
        let unlock_listed = Arc::clone(&stored.listed);
        let unlock_uris = Arc::clone(&stored.uris);
        let opener = stored.opener.clone();
        let resolver_listed = Arc::clone(&unlock_listed);
        let resolver_uris = Arc::clone(&unlock_uris);
        let resolver_opener = opener.clone();
        let Some(lib) = self.library.as_mut() else {
            return false;
        };
        let outcome = unlock_with_resolver(
            lib,
            unlock_listed.as_ref(),
            KeystoreAnswer::NeedsYou,
            move |index| {
                return opus_content_at(
                    resolver_listed.as_ref(),
                    resolver_uris.as_ref(),
                    resolver_opener.as_ref(),
                    index,
                );
            },
        );
        match outcome {
            Ok(unlocked) => {
                if !matches!(
                    unlocked.opened,
                    PrivacyCacheOpened::TimeLock | PrivacyCacheOpened::OpusLock
                ) {
                    return false;
                }
                let opened = self.mark_opened(unlocked);
                if opened {
                    self.queue_reseal_for_lock();
                }
                return opened;
            }
            Err(error) => {
                tracing::warn!(%error, "android cache lock attempt during keystore retry failed");
                return false;
            }
        }
    }

    /// Try the time locks of one exact listing without starting a new generation.
    pub(super) fn try_whole_listing_locks(
        &mut self,
        rows: &[PrivacyCacheListed],
    ) -> bool {
        if self.unlocked {
            return true;
        }
        if !rows.is_empty() {
            return false;
        }
        let Some(lib) = self.library.as_mut() else {
            return false;
        };
        let mut opus_content = none_opus_content;
        let outcome = lib.unlock(rows, KeystoreAnswer::NeedsYou, &mut opus_content);
        match outcome {
            Ok(unlocked) => {
                if !matches!(
                    unlocked.opened,
                    PrivacyCacheOpened::TimeLock | PrivacyCacheOpened::OpusLock
                ) {
                    return false;
                }
                let opened: bool = self.mark_opened(unlocked);
                if opened {
                    self.queue_reseal_for_lock();
                }
                return opened;
            }
            Err(error) => {
                tracing::warn!(%error, "android whole-listing lock attempt at walk end failed");
                return false;
            }
        }
    }

    /// Finish an unseen walk:
    /// try its whole listing's exact locks once more,
    /// then allow the normal unlock path to start a new generation when the keystore settled.
    pub(crate) fn walk_ended(
        &mut self,
        unit: &str,
    ) {
        let exact_rows: Vec<PrivacyCacheListed> = self.take_walk_of(unit).unwrap_or_default();
        if self.unlocked {
            return;
        }
        if !exact_rows.is_empty() && self.try_whole_listing_locks(&exact_rows) {
            return;
        }
        if self.library.is_some() && self.views.contains_key(unit) {
            let _ = self.ensure_unlocked(Some(unit), &[]);
        }
        if !self.unlocked && self.keystore_settled_locked() {
            self.answer_unlock_locked_final();
        }
    }

    /// Unlock the cache library with the stored keystore answer and any registered view's locks.
    pub(super) fn ensure_unlocked(
        &mut self,
        unit: Option<&str>,
        view: &[PrivacyCacheListed],
    ) -> bool {
        if self.unlocked {
            return true;
        }
        if !self.keystore_known || self.keystore_retry.is_some() {
            return false;
        }
        let keystore: KeystoreAnswer = match self.keystore {
            KeystoreAnswer::Unreachable if self.keystore_unreachable_exhausted => {
                KeystoreAnswer::Lost
            }
            KeystoreAnswer::Unreachable => return false,
            other => other,
        };
        // What:     Keep only locks allowed while a walk is pending or the platform call still runs.
        // Why:      A Lost or unreachable answer must not roll a new generation before the exact times arrive.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if ((this.callRunning || this.hasPendingWalk()) && keystore.kind !== "opened") keystore = "needsYou";
        // ```
        let usable_keystore: KeystoreAnswer =
            if self.unlock_wait_blocked() && !matches!(keystore, KeystoreAnswer::Opened(_)) {
                KeystoreAnswer::NeedsYou
            } else {
                keystore
            };
        let unit_key: Option<String> = match unit {
            Some(text) => Some(text.to_owned()),
            None => self.views.keys().next().cloned(),
        };
        let stored = match unit_key.as_deref() {
            Some(key) => self.views.get(key),
            None => None,
        };
        let has_registered_view = match stored {
            Some(unit_view) => !unit_view.listed.is_empty(),
            None => false,
        };
        if !has_registered_view && !matches!(usable_keystore, KeystoreAnswer::Opened(_)) {
            tracing::debug!("android cache unlock deferred until a view is registered");
            return false;
        }
        let (unlock_listed, unlock_uris, opener) = match stored {
            Some(unit_view) if !unit_view.listed.is_empty() => (
                Arc::clone(&unit_view.listed),
                Arc::clone(&unit_view.uris),
                unit_view.opener.clone(),
            ),
            _ => (Arc::from(view), Arc::from(Vec::<String>::new()), None),
        };
        let resolver_listed = Arc::clone(&unlock_listed);
        let resolver_uris = Arc::clone(&unlock_uris);
        let resolver_opener = opener.clone();
        let Some(lib) = self.library.as_mut() else {
            return false;
        };
        let outcome =
            unlock_with_resolver(lib, unlock_listed.as_ref(), usable_keystore, move |index| {
                return opus_content_at(
                    resolver_listed.as_ref(),
                    resolver_uris.as_ref(),
                    resolver_opener.as_ref(),
                    index,
                );
            });
        match outcome {
            Ok(unlocked) => {
                let opened = self.mark_opened(unlocked);
                if opened
                    && matches!(
                        self.opened,
                        Some(PrivacyCacheOpened::TimeLock | PrivacyCacheOpened::OpusLock)
                    )
                {
                    self.queue_reseal_for_lock();
                }
                return opened;
            }
            Err(error) => {
                tracing::warn!(%error, "android encrypted peak cache unlock failed; running degraded");
                return false;
            }
        }
    }
}
