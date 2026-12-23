//! View registration,
//! lock unlocking,
//! and view relocking for the Android service actor.
//!
//! All methods run on the actor thread,
//! so the view map needs no lock of its own.

/// Import the standard I/O result type for the unlock helper.
use std::io;
/// Import shared ownership so the unlock closure owns its metadata copy.
use std::sync::Arc;

/// Import shared cache types used by unlock and relock.
use truepeak_core::{
    KeystoreAnswer,
    PrivacyCacheLibrary,
    PrivacyCacheListed,
    PrivacyCacheOpened,
    PrivacyCacheUnlocked,
};
/// Import the view types and descriptor-backed content read.
use crate::service_views::{
    SharedFileOpener,
    UnitView,
    ViewPayload,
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

/// View and lock operations performed on the actor thread.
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
        if rows.is_empty() {
            return false;
        }
        let Some(lib) = self.library.as_mut() else {
            return false;
        };
        let outcome = lib.unlock(rows, KeystoreAnswer::NeedsYou, &mut |_| return None);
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
        let exact_rows: Vec<PrivacyCacheListed> = self.pending_walks.remove(unit).unwrap_or_default();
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
        let usable_keystore: KeystoreAnswer = if self.unlock_wait_blocked()
            && !matches!(keystore, KeystoreAnswer::Opened(_))
        {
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
            Some(unit_view) if !unit_view.listed.is_empty() => {
                (
                    Arc::clone(&unit_view.listed),
                    Arc::clone(&unit_view.uris),
                    unit_view.opener.clone(),
                )
            }
            _ => (Arc::from(view), Arc::from(Vec::<String>::new()), None),
        };
        let resolver_listed = Arc::clone(&unlock_listed);
        let resolver_uris = Arc::clone(&unlock_uris);
        let resolver_opener = opener.clone();
        let Some(lib) = self.library.as_mut() else {
            return false;
        };
        let outcome = unlock_with_resolver(lib, unlock_listed.as_ref(), usable_keystore, move |index| {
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
                if opened && matches!(self.opened, Some(PrivacyCacheOpened::TimeLock | PrivacyCacheOpened::OpusLock)) {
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

    /// Register one Android view and try to unlock the library from its locks.
    pub(crate) fn register_view(
        &mut self,
        payload: ViewPayload,
    ) -> bool {
        let unit = payload.unit.clone();
        let walk_follows: bool = payload.walk_follows;
        // What:     Build the new view and take the previous view back out of the map.
        // Why:      Comparing the two views directly avoids copying every old row's address,
        //           metadata and page at each rescan.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const nextView = new UnitView(payload);
        // const oldView = this.views.remove(unit);
        // ```
        let next_view: UnitView = UnitView::new(payload);
        let count: usize = next_view.listed.len();
        let old_view: Option<UnitView> = self.views.remove(&unit);
        self.views.insert(unit.clone(), next_view);
        // What:     Remember or clear the pending unseen walk for this unit before unlock work runs.
        // Why:      An index registration waits for the walk's exact times, while a later registration ends the hold.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const endedWalkRows = walkFollows ? (this.pendingWalks.set(unit, []), null) : this.pendingWalks.get(unit);
        // if (!walkFollows) this.pendingWalks.delete(unit);
        // ```
        let ended_walk_rows: Option<Vec<PrivacyCacheListed>> = if walk_follows {
            self.pending_walks.insert(unit.clone(), Vec::new());
            None
        } else {
            self.pending_walks.remove(&unit)
        };
        // What:     Drop stale gain-table entries and restart this unit's table fill for the new view.
        // Why:      A replaced or removed file must stop answering its old gain.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.noteGainTableViewChanged(unit, oldView);
        // ```
        self.note_gain_table_view_changed(&unit, old_view.as_ref());
        tracing::info!(unit = %unit, files = count, "android cache view registered");
        if self.unlocked {
            return true;
        }
        if let Some(exact_rows) = ended_walk_rows
            && !exact_rows.is_empty()
            && self.try_whole_listing_locks(&exact_rows)
        {
            return true;
        }
        if walk_follows {
            return self.try_locks_only(&unit);
        }
        if !self.keystore_known
            || self.keystore_retry.is_some()
            || (matches!(self.keystore, KeystoreAnswer::Unreachable)
                && !self.keystore_unreachable_exhausted)
        {
            return self.try_locks_only(&unit);
        }
        return self.ensure_unlocked(Some(&unit), &[]);
    }

    /// Append fresh locks for one view after its lookups and return how many records were written.
    pub(crate) fn finish_view(
        &mut self,
        unit: &str,
    ) -> u64 {
        if !self.unlocked && !self.ensure_unlocked(Some(unit), &[]) {
            return 0;
        }
        let ActorState {
            library,
            views,
            ..
        } = self;
        let Some(view) = views.get_mut(unit) else {
            return 0;
        };
        let Some(lib) = library.as_mut() else {
            return 0;
        };
        // What:     Pick the rows whose content ID is not known yet.
        // Why:      Known content IDs need no cache read, and a relock takes the rest from cache records.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const missing = view.listed.map((_, i) => i).filter(i => view.contents[i] === null);
        // ```
        let missing: Vec<usize> = (0..view.listed.len())
            .filter(|index| return view.contents[*index].is_none())
            .collect();
        // What:     Look up only the unknown rows in the unlocked cache's own records.
        // Why:      A record matches a file by name, size and time and carries its content ID,
        //           so no music file is opened during a listing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (missing.length > 0) {
        //   const listed = missing.map(i => view.listed[i]);
        //   const found = lib.lookup(listed, lib.clusters(listed));
        //   view.recordCachedContents(missing, found);
        // }
        // ```
        if !missing.is_empty() {
            // What:     Copy the missing rows into the slice shape the cache lookup takes.
            // Why:      `lookup` returns one answer per input row, aligned with `missing`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const listed = missing.map(i => view.listed[i]);
            // ```
            let listed_rows: Vec<PrivacyCacheListed> = missing
                .iter()
                .map(|index| return view.listed[*index].clone())
                .collect();
            // What:     Compute each missing row's cache cluster.
            // Why:      `lookup` keys each row's record by its cluster and size-and-time identity.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const clusters = lib.clusters(listedRows);
            // ```
            let clusters: Vec<u64> = lib.clusters(&listed_rows);
            // What:     Read the cache records for the missing rows and record what they say.
            // Why:      The relock gets known content IDs from the cache and never from a music file walk.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const found = lib.lookup(listedRows, clusters); view.recordCachedContents(missing, found);
            // ```
            let lookup_started = std::time::Instant::now();
            match lib.lookup(&listed_rows, &clusters) {
                Ok(found) => view.record_cached_contents(&missing, &found),
                Err(error) => {
                    tracing::warn!(
                        %error,
                        rows = missing.len(),
                        "android view content lookup from cache records failed"
                    );
                }
            }
            let elapsed_ms: u64 = u64::try_from(lookup_started.elapsed().as_millis()).unwrap_or(u64::MAX);
            tracing::info!(
                rows = missing.len(),
                elapsed_ms,
                "android view cached content lookup finished"
            );
        }
        match lib.relock(&view.listed, &view.fresh, &view.contents) {
            Ok(written) => {
                view.fresh.fill(false);
                tracing::debug!(
                    unit,
                    tracks = view.listed.len(),
                    written,
                    "android view locks updated"
                );
                return written;
            }
            Err(error) => {
                tracing::warn!(unit, %error, "android view lock update failed");
                return 0;
            }
        }
    }

    /// Record a lookup result in the matching view when one is registered.
    pub(crate) fn observe_lookup(
        &mut self,
        unit: &str,
        listed: &PrivacyCacheListed,
        found: Option<truepeak_core::cache_flow::Track>,
    ) {
        if let Some(view) = self.views.get_mut(unit) {
            view.note_lookup(listed, found);
        }
    }

    /// Record a content ID from a write in the matching view when one is registered.
    pub(crate) fn observe_content(
        &mut self,
        unit: &str,
        listed: &PrivacyCacheListed,
        content: u128,
    ) {
        if let Some(view) = self.views.get_mut(unit) {
            view.note_content(listed, content);
        }
    }
}
