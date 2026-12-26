//! Listing-time lock attempts and end-of-listing unlock fallback for the peak-cache actor.
//!
//! What:
//! the actor marks a listing active,
//! tries each finished folder's time locks from the page catalog's subtree rows,
//! and runs the fallback once the listing has finished:
//! the keystore answer,
//! Opus locks and a new generation.
//! Why:
//! a folder's locks can open the secret during listing without reading audio files,
//! and no new generation may start until the listing has tried every folder's locks.

/// Imports the path type paired with each catalog row.
use std::path::PathBuf;
/// Imports the bounded reply sender used for unlock waiters.
use std::sync::mpsc::SyncSender;

/// Imports the content and cache types shared with the peak cache crate.
use truepeak_core::{
    ContentFormat,
    FileReadAt,
    KeystoreAnswer,
    PrivacyCacheListed,
    PrivacyCacheOpened,
    content_id,
};

/// Imports the actor state these operations extend.
use super::actor::ActorState;
/// Imports the shared keystore notice event helpers.
use super::keystore_events::report_opened;

/// What:
///     `fn wake_waiters(waiters: Vec<SyncSender<bool>>, opened: bool)` hands one answer to every waiting
///     resume thread.
/// Why:
///     a resume worker waits for either the keystore or a listing lock,
///     and draining the waiters through one helper keeps every unlock path reporting the same fact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const wakeWaiters = (waiters: SyncSender<boolean>[], opened: boolean) => { for (const w of waiters) w.send(opened); };
/// ```
fn wake_waiters(
    waiters: Vec<SyncSender<bool>>,
    opened: bool,
) {
    for waiter in waiters {
        let _ = waiter.send(opened);
    }
}

/// Return no Opus content ID when the keystore alone unlocks the library.
pub(super) fn no_opus_content(_index: usize) -> Option<u128> {
    return None;
}

/// Listing-time lock attempts and fallback unlock over the actor state.
impl ActorState {
    /// What:
    ///     `pub(super) fn begin_listing(&mut self)` starts a fresh listing and clears the page catalog.
    /// Why:
    ///     each opened folder starts one listing whose rows and lock attempts must not mix with a previous root.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// beginListing(): void { this.listingActive = true; this.pages.clear(); this.folderLockAttempts = 0; }
    /// ```
    pub(super) fn begin_listing(&mut self) {
        // What:     Mark the listing active and forget rows of the previous scan.
        // Why:      Lookups during listing must not start a new generation, and old rows cannot join the new pages.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.listingActive = true; this.pages.clear();
        // ```
        self.listing_active = true;
        self.opened_by_lock = false;
        self.pages.clear();
        self.pending_listing_fallback = None;
        // A renewal gathered from the previous rows, and the listings read for them, name the previous catalog.
        self.drop_relock_jobs();
        // The new listing's locks are not written yet.
        self.relocked_rows.clear();
        self.refreshed_listings.clear();
        // What:     Clear pending wide-page read-ahead rows with the catalog rows they name.
        // Why:      Their page slots and row indices no longer name the new listing's rows.
        self.read_ahead.reset();
        // What:     Rewind the gain-table library cursor for the fresh page catalog.
        // Why:      Catalog rows belong to one listing, so an old cursor cannot walk the new rows.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.resetLibraryFillForNewListing();
        // ```
        self.reset_library_fill_for_new_listing();
        #[cfg(test)]
        {
            self.folder_lock_attempts = 0;
        }
    }

    /// Try the keystore again after a prompt,
    /// releasing any earlier unlock mark so the attempt really runs.
    pub(super) fn retry_unlock(&mut self) {
        self.unlocked = false;
        // What:     Empty the gain table while the store is locked again.
        // Why:      A locked cache leaves the table empty and never means "unmeasured".
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.clearGains();
        // ```
        self.clear_gains();
        let paths: std::sync::Arc<[PathBuf]> = std::sync::Arc::from(Vec::<PathBuf>::new());
        let _ = self.ensure_unlocked(&paths, &[]);
    }

    /// What:
    ///     `pub(super) fn try_folder_locks(&mut self, folder: &[String])` tries one finished folder's time locks
    ///     from the catalog's subtree rows.
    /// Why:
    ///     the walk reports a finished folder as soon as its subtree is listed,
    ///     and a folder holding only one subfolder is skipped because its locks equal that child's records.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// tryFolderLocks(folder: string[]): void {
    ///   const files = this.pages.subtreeRows(folder);
    ///   if (files.length === 0 || passThroughFolder(folder, files)) return;
    ///   this.folderLockAttempts += 1;
    ///   if (this.library?.tryFolderLocks(folder, files)) this.onLockOpened();
    /// }
    /// ```
    pub(super) fn try_folder_locks(
        &mut self,
        folder: &[String],
    ) {
        // What:     Copy the catalog rows that lie in this folder's subtree.
        // Why:      The core lock lookup needs a borrowed slice of every subtree file's listing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const files: PrivacyCacheListed[] = this.pages.subtreeRows(folder);
        // ```
        let files: Vec<PrivacyCacheListed> = self.pages.subtree_rows(folder);
        if files.is_empty() {
            return;
        }
        // What:     Skip a non-root folder with no own files and exactly one child folder holding files.
        // Why:      Its subtree is that child's, so its lock records would be identical.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (passThroughFolder(folder, files)) return;
        // ```
        if truepeak_core::cache_flow::pass_through_folder(folder, &files) {
            tracing::debug!(
                folder_depth = folder.len(),
                "skipping a pass-through folder's time locks"
            );
            return;
        }
        // What:     Count one lock attempt for the walk's test counter.
        // Why:      The test shows that a folder holding only one subfolder was skipped rather than tried.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.folderLockAttempts += 1;
        // ```
        #[cfg(test)]
        {
            self.folder_lock_attempts += 1;
        }
        // What:     Ask the library to try this folder's locks in every still-closed generation.
        // Why:      A lock that opens the store can then wake a waiting resume without finishing the walk.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const lib = this.library;
        // if (!lib) return;
        // try {
        //   if (lib.tryFolderLocks(folder, files)) { this.unlocked = true; this.openedBySecret = true; this.resealIfNeeded(); this.wakeWaiters(true); }
        // } catch (error) { log.warn(error); }
        // ```
        let Some(lib) = self.library.as_mut() else {
            return;
        };
        match lib.try_folder_locks(folder, &files) {
            Ok(true) => {
                tracing::info!(
                    folder_depth = folder.len(),
                    "peak cache opened from a folder time lock"
                );
                let older_exists: bool = match self.library.as_ref() {
                    Some(current) => current.generations() > 1,
                    None => false,
                };
                report_opened(&self.events, PrivacyCacheOpened::TimeLock, older_exists);
                self.mark_opened();
                // What:     Apply the preload a limit raised while locked owes now that the cache opened.
                // Why:      The unlock must run the preload and the library walk as an unlocked raise does.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // this.markUnlocked();
                // ```
                self.mark_unlocked();
                self.opened_by_secret = true;
                self.opened_by_lock = true;
                self.reseal_after_lock();
                let waiters: Vec<SyncSender<bool>> = std::mem::take(&mut self.unlock_waiters);
                wake_waiters(waiters, true);
                // What:     Replay writes held while the store was closed before ending the retry state.
                // Why:      the lock opened the store, so those writes can land now through the normal write path.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // this.replayPendingWrites();
                // ```
                self.replay_pending_writes();
                self.cancel_keystore_retry_for_lock();
            }
            Ok(false) => {}
            Err(error) => {
                tracing::warn!(%error, folder_depth = folder.len(), "peak cache folder lock attempt failed");
            }
        }
    }

    /// What:
    ///     `fn reseal_after_lock(&mut self)` seals the recovered secret again when the keystore answered Lost or
    ///     Unreachable.
    /// Why:
    ///     the design seals the secret recovered by a lock back into a keystore that had lost or could not answer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// resealAfterLock(): void {
    ///   if (this.testSecret) return;
    ///   if (!(this.keystoreAnswer?.kind === "lost" || this.keystoreAnswer?.kind === "unreachable")) return;
    ///   const secret = this.library?.cache().secret();
    ///   if (secret) keystore.seal(secret);
    /// }
    /// ```
    pub(super) fn reseal_after_lock(&mut self) {
        if self.keystore_is_test {
            return;
        }
        let should_reseal: bool = matches!(
            self.keystore_answer,
            Some(KeystoreAnswer::Lost) | Some(KeystoreAnswer::Unreachable)
        );
        if !should_reseal {
            return;
        }
        let recovered_secret: Option<[u8; 32]> = match self.library.as_ref() {
            Some(lib) => lib.cache().secret(),
            None => None,
        };
        // What:     Send the lock-recovered secret to a worker for its best-effort reseal.
        // Why:      no keystore seal may run on the cache actor thread.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (recoveredSecret) this.spawnKeystoreReseal(recoveredSecret);
        // ```
        if let Some(secret) = recovered_secret {
            self.spawn_keystore_reseal(secret);
        }
    }

    /// What:
    ///     `pub(super) fn finish_listing(&mut self, reply: SyncSender<()>)` ends a listing
    ///     and either replies at once while retries run or settles the unlock fallback.
    /// Why:
    ///     only after every folder's time locks missed may the keystore answer,
    ///     Opus locks or a new generation open the store;
    ///     an unreachable answer first runs its quiet retry window without blocking the actor.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// finishListing(reply: () => void): void {
    ///   this.listingActive = false;
    ///   if (this.unlocked || !this.library) { wakeWaiters(...); reply(); this.notifySettled(); return; }
    ///   this.pendingListingFallback = { paths, view };
    ///   const answer = this.keystoreAnswer;
    ///   if (answer == null) { this.startInitialAsk(reply); return; }
    ///   if (answer.kind === "unreachable" && !this.exhausted) { this.retry ??= KeystoreRetry.start(now); reply(); return; }
    ///   this.runPendingFallback(answer.kind === "unreachable" ? "lost" : answer); reply();
    /// }
    /// ```
    pub(super) fn finish_listing(
        &mut self,
        reply: SyncSender<()>,
    ) {
        self.listing_active = false;
        if self.unlocked {
            let waiters: Vec<SyncSender<bool>> = std::mem::take(&mut self.unlock_waiters);
            wake_waiters(waiters, self.opened_by_lock);
            let _ = reply.send(());
            self.notify_unlock_settled();
            return;
        }
        if self.library.is_none() {
            let waiters: Vec<SyncSender<bool>> = std::mem::take(&mut self.unlock_waiters);
            wake_waiters(waiters, false);
            let _ = reply.send(());
            self.notify_unlock_settled();
            return;
        }
        let rows: Vec<(PathBuf, PrivacyCacheListed)> = self.pages.all_rows();
        let mut paths: Vec<PathBuf> = Vec::with_capacity(rows.len());
        let mut view: Vec<PrivacyCacheListed> = Vec::with_capacity(rows.len());
        for (path, listed) in rows {
            paths.push(path);
            view.push(listed);
        }
        self.pending_listing_fallback = Some(super::actor::PendingListingFallback {
            paths,
            view,
        });
        let answer: Option<KeystoreAnswer> = self.keystore_answer;
        match answer {
            None => {
                self.start_initial_keystore_ask(reply);
            }
            Some(KeystoreAnswer::Unreachable) => {
                if self.keystore_retry.is_some() {
                    let _ = reply.send(());
                    return;
                }
                if !self.keystore_unreachable_exhausted {
                    self.start_keystore_retry();
                    let _ = reply.send(());
                    return;
                }
                self.run_pending_listing_fallback(KeystoreAnswer::Lost);
                let _ = reply.send(());
            }
            Some(stored_answer) => {
                self.run_pending_listing_fallback(stored_answer);
                let _ = reply.send(());
            }
        }
    }

    /// What:
    ///     `pub(super) fn run_unlock_fallback(&mut self, paths, view, answer)` runs the end-of-listing
    ///     keystore/Opus-lock/generation fallback over one finished listing view.
    /// Why:
    ///     both an answer that arrives at once and one that arrives after quiet retries use this same fallback.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// runUnlockFallback(paths: string[], view: Listed[], answer: Answer): void {
    ///   const outcome = this.library.unlockAfterListing(view, answer, opusResolver(paths));
    ///   this.applyOutcome(outcome); this.resolvePendingUnlockReplies(false);
    /// }
    /// ```
    pub(super) fn run_unlock_fallback(
        &mut self,
        paths: Vec<PathBuf>,
        view: Vec<PrivacyCacheListed>,
        answer: KeystoreAnswer,
    ) {
        #[cfg_attr(
            dylint_lib = "monochromatic_lint_closure",
            expect(
                avoidable_closure,
                reason = "the cache fallback takes a callback that reads the content ID of one catalog path, so the closure must capture the row paths it resolves"
            )
        )]
        let outcome = {
            let Some(lib) = self.library.as_mut() else {
                self.resolve_pending_unlock_replies(false);
                return;
            };
            lib.unlock_after_listing(&view, answer, &mut |idx: usize| -> Option<u128> {
                // What: count the music-file open and read, and answer nothing while the drive is leaving.
                // Why: the fallback must not hold an uncounted handle during an eject.
                let _open_while_reading =
                    crate::files_on_the_drive::OpenOnTheDrive::unless_the_drive_leaves().ok()?;
                let reader = FileReadAt::open(&paths[idx]).ok()?;
                let (cid, _) = content_id(&reader, ContentFormat::Opus).ok()?;
                return Some(cid);
            })
        };
        match outcome {
            Ok(unlocked) => {
                let opened: PrivacyCacheOpened = unlocked.opened;
                let previous_open: bool = unlocked.previous_open;
                let reseal: Option<[u8; 32]> = unlocked.reseal;
                if opened != PrivacyCacheOpened::Waiting && opened != PrivacyCacheOpened::Closed {
                    self.mark_opened();
                    // What:     Apply the preload a limit raised while locked owes now that the cache opened.
                    // Why:      The unlock must run the preload and the library walk as an unlocked raise does.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // this.markUnlocked();
                    // ```
                    self.mark_unlocked();
                }
                let opened_by_lock: bool = matches!(
                    opened,
                    PrivacyCacheOpened::TimeLock | PrivacyCacheOpened::OpusLock
                );
                if previous_open || opened_by_lock || matches!(opened, PrivacyCacheOpened::Keystore)
                {
                    self.opened_by_secret = true;
                }
                if opened_by_lock {
                    self.opened_by_lock = true;
                }
                // What:     Send any recovered fallback secret to a worker for its best-effort reseal.
                // Why:      no keystore seal may run on the cache actor thread.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (reseal) this.spawnKeystoreReseal(reseal);
                // ```
                if let Some(secret) = reseal {
                    self.spawn_keystore_reseal(secret);
                }
                tracing::info!(opened = ?opened, previous_open, "peak cache listing fallback unlock finished");
                let older_exists: bool = match self.library.as_ref() {
                    Some(current) => current.generations() > 1,
                    None => false,
                };
                report_opened(&self.events, opened, older_exists);
                let waiters: Vec<SyncSender<bool>> = std::mem::take(&mut self.unlock_waiters);
                wake_waiters(waiters, opened_by_lock);
                // What:     Replay held writes when the fallback opened the store, or drop them when it stayed closed.
                // Why:      a waiting store must not keep writes in memory, while an opened store must let them land.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (this.unlocked) this.replayPendingWrites(); else this.clearPendingWrites();
                // ```
                if self.unlocked {
                    self.replay_pending_writes();
                } else {
                    self.clear_pending_writes();
                }
            }
            Err(error) => {
                tracing::warn!(%error, "peak cache listing fallback unlock failed");
                // What:     Drop held writes because this failed fallback left the store closed.
                // Why:      no unlock will replay them and the queue must not grow.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // this.clearPendingWrites();
                // ```
                self.clear_pending_writes();
                let waiters: Vec<SyncSender<bool>> = std::mem::take(&mut self.unlock_waiters);
                wake_waiters(waiters, false);
            }
        }
        self.resolve_pending_unlock_replies(false);
    }

    /// What:
    ///     `pub(super) fn wait_unlocked(&mut self, reply: SyncSender<bool>)` answers a resume worker once a keystore
    ///     or lock secret opens the store,
    ///     or immediately when none can.
    /// Why:
    ///     the resume worker waiting for the saved track must wake as soon as a listed folder's lock opens,
    ///     and no later request from the queue may be blocked behind an absurd wait.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// waitUnlocked(reply: SyncSender<boolean>): void {
    ///   if (!this.library) { reply.send(false); return; }
    ///   if (this.unlocked) { reply.send(this.openedBySecret); return; }
    ///   this.unlockWaiters.push(reply);
    /// }
    /// ```
    pub(super) fn wait_unlocked(
        &mut self,
        reply: SyncSender<bool>,
    ) {
        // What:     A degraded actor with no library can never open a secret.
        // Why:      The resume worker must stop waiting instead of blocking forever.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!this.library) { reply.send(false); return; }
        // ```
        if self.library.is_none() {
            let _ = reply.send(false);
            return;
        }
        // What:     A store unlocked by the keystore answers false because that worker handles its secret.
        // Why:      Only a lock opening the store belongs to the lock waiter.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.openedByLock) { reply.send(true); return; }
        // if (this.unlocked || !this.listingActive) { reply.send(false); return; }
        // ```
        if self.opened_by_lock {
            let _ = reply.send(true);
            return;
        }
        if self.unlocked || !self.listing_active {
            let _ = reply.send(false);
            return;
        }
        // What:     Hold the reply sender until a listed folder's lock opens wakes it.
        // Why:      The actor owns the queue state and needs no lock to keep this list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.unlockWaiters.push(reply);
        // ```
        self.unlock_waiters.push(reply);
    }
}
