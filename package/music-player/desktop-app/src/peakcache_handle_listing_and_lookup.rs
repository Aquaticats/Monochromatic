//! Listing,
//! lock,
//! and page-lookup requests on the peak-cache `CacheHandle`.
//!
//! What:
//! The synchronous handle methods for one folder listing's lock attempts,
//! its page listing and rescan chunks,
//! watcher refreshes,
//! and page lookups with their page-fit flag.
//! Why:
//! the scan listener and sweep send these requests through the handle without owning the actor,
//! and keeping them in a sibling file keeps `peakcache_handle.rs` within the code-line budget.

/// What:
///     `use super::*;` brings the parent handle's type,
///     reply channels,
///     request enum and actor service into this child module.
/// Why:
///     this file is another `impl CacheHandle` block and uses the parent's private sender field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as parent from "./peakcacheHandle";
/// ```
use super::*;

/// Listing,
/// lock,
/// refresh,
/// and page-lookup methods of `CacheHandle`.
impl CacheHandle {
    /// What:
    ///     `pub(crate) fn begin_listing(&self)` clears the actor's page catalog
    ///     and marks one folder listing active.
    /// Why:
    ///     Finished folders try their time locks during this listing,
    ///     and no new generation may start before the listing finishes trying them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// beginListing(): void { this.readTx.send({ kind: "beginListing" }); }
    /// ```
    pub(crate) fn begin_listing(&self) {
        #[cfg(test)]
        self.record_listing_call(super::ListingCall::Begin);
        let _ = self.read_tx.send(Read::BeginListing);
    }

    /// What:
    ///     `pub(crate) fn try_folder_locks(&self, folder: Vec<String>)` asks the actor to try one finished folder's
    ///     time locks.
    /// Why:
    ///     The walk reports each finished folder's subtree as soon as it is listed,
    ///     so the cache service can open the store before the walk ends.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// tryFolderLocks(folder: string[]): void { this.readTx.send({ kind: "tryFolderLocks", folder }); }
    /// ```
    pub(crate) fn try_folder_locks(
        &self,
        folder: Vec<String>,
    ) {
        #[cfg(test)]
        self.record_listing_call(super::ListingCall::Locks(folder.clone()));
        let _ = self.read_tx.send(Read::TryFolderLocks {
            folder,
        });
    }

    /// What:
    ///     `pub(crate) fn finish_listing(&self)` waits until the actor handled the end of the listing,
    ///     either running the unlock fallback or starting the quiet keystore retries.
    /// Why:
    ///     no new generation may start until every folder's locks were tried,
    ///     and a restore waits for retries separately with `wait_unlock_settled`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// finishListing(): void {
    ///   const [replyTx, replyRx] = oneShot();
    ///   this.readTx.send({ kind: "finishListing", reply: replyTx });
    ///   replyRx.receive();
    /// }
    /// ```
    pub(crate) fn finish_listing(&self) {
        #[cfg(test)]
        self.record_listing_call(super::ListingCall::Finish);
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        if self.read_tx.send(Read::FinishListing {
            reply: reply_tx,
        }) {
            let _ = reply_rx.recv();
        }
    }

    /// What:
    ///     `pub(crate) fn wait_unlock_settled(&self)` blocks until no keystore retry or listing fallback is pending.
    /// Why:
    ///     a restore must not announce its finished walk before an unreachable keystore finishes retrying and the
    ///     listing's fallback starts a new generation or settles as waiting.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// waitUnlockSettled(): void {
    ///   const [replyTx, replyRx] = oneShot();
    ///   if (this.readTx.send({ kind: "waitUnlockSettled", reply: replyTx })) replyRx.receive();
    /// }
    /// ```
    pub(crate) fn wait_unlock_settled(&self) {
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        if self.read_tx.send(Read::WaitUnlockSettled {
            reply: reply_tx,
        }) {
            let _ = reply_rx.recv();
        }
    }

    /// What:
    ///     `pub(crate) fn wait_unlocked(&self) -> bool` blocks until a keystore or lock secret opens the store.
    /// Why:
    ///     A restore without a keystore waits for the first listed folder's lock and then opens the sealed selection.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// waitUnlocked(): boolean {
    ///   const [replyTx, replyRx] = oneShot();
    ///   if (!this.readTx.send({ kind: "waitUnlocked", reply: replyTx })) return false;
    ///   return replyRx.receive() ?? false;
    /// }
    /// ```
    pub(crate) fn wait_unlocked(&self) -> bool {
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        if !self.read_tx.send(Read::WaitUnlocked {
            reply: reply_tx,
        }) {
            return false;
        }
        return reply_rx.recv().unwrap_or(false);
    }

    /// What:
    ///     `pub(crate) fn add_page_listing(&self, pages)` queues one completed folder's per-page listing rows.
    /// Why:
    ///     The scan listener reports each folder's own files before its subfolders;
    ///     the actor appends them to their pages.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// addPageListing(pages: PageListingChunk[]): void { this.readTx.send({ kind: "addPageListing", pages }); }
    /// ```
    pub(crate) fn add_page_listing(
        &self,
        pages: Vec<crate::peakcache::pages::PageListingChunk>,
    ) {
        #[cfg(test)]
        {
            let paths: Vec<std::path::PathBuf> = pages
                .iter()
                .flat_map(|chunk| return chunk.rows.iter().map(|row| return row.path.clone()))
                .collect();
            self.record_listing_call(super::ListingCall::Page(paths));
        }
        let _ = self.read_tx.send(Read::AddPageListing {
            pages,
        });
    }

    /// Record one listing call for tests.
    #[cfg(test)]
    fn record_listing_call(
        &self,
        call: super::ListingCall,
    ) {
        self.listing_log
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push(call);
    }

    /// What calls reached the listing side so far,
    /// for tests.
    #[cfg(test)]
    pub(crate) fn listing_calls(&self) -> Vec<super::ListingCall> {
        return self
            .listing_log
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone();
    }

    /// Forget the calls recorded so far,
    /// for tests.
    #[cfg(test)]
    pub(crate) fn clear_listing_calls(&self) {
        self.listing_log
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clear();
    }

    /// What:
    ///     `pub(crate) fn add_rescan_listing(&self, pages)` queues one folder's walk listing from a rescan,
    ///     marking new rows as changed so their locks rebuild.
    /// Why:
    ///     The rescan walk already read each file's size and time;
    ///     sending them lets the actor compare listings without a stat per track.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// addRescanListing(pages: PageListingChunk[]): void { this.readTx.send({ kind: "addRescanListing", pages }); }
    /// ```
    pub(crate) fn add_rescan_listing(
        &self,
        pages: Vec<crate::peakcache::pages::PageListingChunk>,
    ) {
        // What:     `is_asleep()` asks whether the cache takes no requests now; `free_elsewhere(pages)` gives the rows to
        //           a thread of their own, which frees them, and `return;` leaves.
        // Why:      A sleeping cache refuses the request, and a refused request is freed by whoever sent it. That is the
        //           controller, and freeing the rows of a million files takes it over a hundred milliseconds.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.readTx.isAsleep()) { return; } // the garbage collector frees them
        // ```
        if self.read_tx.is_asleep() {
            crate::prepared_track_list::free_elsewhere(pages);
            return;
        }
        let _ = self.read_tx.send(Read::AddRescanListing {
            pages,
        });
    }

    /// What:
    ///     `pub(crate) fn remove_listings(&self, paths)` queues the removal of catalog rows for paths a rescan no
    ///     longer found.
    /// Why:
    ///     Removed tracks must drop their catalog rows and gain entries without any disk stat.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// removeListings(paths: string[]): void { if (paths.length > 0) this.readTx.send({ kind: "removeListings", paths: paths.slice() }); }
    /// ```
    pub(crate) fn remove_listings(
        &self,
        paths: &[PathBuf],
    ) {
        if paths.is_empty() {
            return;
        }
        let _ = self.read_tx.send(Read::RemoveListings {
            paths: paths.to_vec(),
        });
    }

    /// What:
    ///     `pub(crate) fn refresh_listings(&self, paths: &[PathBuf])` restats watched paths on the calling thread and
    ///     hands the actor what to replace.
    /// Why:
    ///     A refresh sweep must not treat a replaced file as exact from the old scan listing or old dirty decision.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// refreshListings(paths: string[]): void { this.readTx.send({ kind: "refreshListings", paths }); }
    /// ```
    pub(crate) fn refresh_listings(
        &self,
        paths: &[PathBuf],
    ) {
        // Read here, on the caller's thread, which may wait for the drive; the actor may not.
        // A test's stand-in for a drive that does not answer.
        #[cfg(test)]
        if let Some(folder) = paths.first().and_then(|path| return path.parent()) {
            crate::folder_question::hung_drive::wait_for_listing(folder);
        }
        // A sleeping cache is told nothing, so no file is asked for its size and time either.
        if self.is_asleep() {
            return;
        }
        // What: hold one open count for the whole refresh, and skip it while the drive is leaving.
        // Why: a refused look must not tell the actor that every watched file vanished.
        let _whole_refresh_open =
            match crate::files_on_the_drive::OpenOnTheDrive::unless_the_drive_leaves_for_a_stamp() {
                Ok(guard) => guard,
                Err(_) => {
                    tracing::debug!(
                        files = paths.len(),
                        "a refresh of listings is skipped while the drive is leaving"
                    );
                    return;
                }
            };
        let mut listed = Vec::with_capacity(paths.len());
        for path in paths {
            listed.push((
                path.clone(),
                crate::peakcache::listed_from_path_while_the_drive_is_counted(path),
            ));
        }
        let _ = self.read_tx.send(Read::RefreshListings {
            listed,
        });
    }

    /// What:
    ///     `pub(crate) fn lookup_page_with_fit(&self, paths: &[PathBuf]) -> service::PageLookup` asks the actor for
    ///     the cached decisions of `paths` and whether their page came in whole.
    /// Why:
    ///     The measure peek and sweep need both the decisions and the page-fit flag in one round trip.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// lookupPageWithFit(paths: string[]): PageLookup {
    ///   const [replyTx, replyRx] = oneShot();
    ///   if (!this.readTx.send({ kind: "lookupPage", paths, reply: replyTx })) return { decisions: [], wholePage: false };
    ///   return replyRx.receive() ?? { decisions: [], wholePage: false };
    /// }
    /// ```
    pub(crate) fn lookup_page_with_fit(
        &self,
        paths: &[PathBuf],
    ) -> service::PageLookup {
        // What:     Create the one-shot reply channel for the page lookup.
        // Why:      The actor owns the library and returns the decisions on another thread.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [replyTx, replyRx] = oneShot();
        // ```
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        // What:     Queue the lookup request and return a default empty answer when the actor is gone.
        // Why:      A closed actor cannot serve the lookup, and an empty result matches a degraded cache.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!this.readTx.send({ kind: "lookupPage", paths: paths.slice(), reply: replyTx })) return { decisions: [], wholePage: false };
        // ```
        if !self.read_tx.send(Read::LookupPage {
            paths: paths.to_vec(),
            reply: reply_tx,
            wake: None,
        }) {
            return service::PageLookup::default();
        }
        // What:     Wait for the actor's reply, or return the default when the reply channel closed.
        // Why:      The reply carries the decisions in the requested order and the page-fit flag.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return replyRx.receive() ?? { decisions: [], wholePage: false };
        // ```
        return reply_rx.recv().unwrap_or_default();
    }

    /// What:
    ///     `pub(crate) fn lookup_page(&self, paths: &[PathBuf]) -> Vec<Option<Decision>>` looks up a page's rows as
    ///     one view and returns their decisions.
    /// Why:
    ///     The peek reports cached peaks and lengths for a page without the page-fit flag.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// lookupPage(paths: string[]): (Decision | null)[] { return this.lookupPageWithFit(paths).decisions; }
    /// ```
    pub(crate) fn lookup_page(
        &self,
        paths: &[PathBuf],
    ) -> Vec<Option<Decision>> {
        return self.lookup_page_with_fit(paths).decisions;
    }

    /// What:
    /// `pub(crate) fn record_gains(&self, gains: Vec<(PathBuf, f32, DecisionKind)>)` stores gains from the music folder in the table.
    /// The list is taken by value,
    /// so it moves to the cache's thread without a copy.
    /// Why:
    /// the thread may be looking at a slow drive,
    /// so nobody waits for it;
    /// a start reads the controller's known facts first and finds a new level there.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// recordGains(gains: [string, number, DecisionKind][]): void
    /// ```
    pub(crate) fn record_gains(
        &self,
        gains: Vec<(PathBuf, f32, truepeak_core::DecisionKind)>,
    ) {
        if gains.is_empty() {
            return;
        }
        // `let _ =` drops the answer "was it sent": a stopped cache has no table to fill.
        let _ = self.read_tx.send(Read::RecordGains {
            entries: gains,
        });
    }

    /// What:
    /// `pub(crate) fn forget_gains(&self, paths: Vec<PathBuf>)` drops gains of changed or removed tracks.
    /// Why:
    /// a changed file's old level must stop counting at once,
    /// without waiting for the cache's thread:
    /// the paths are noted here until that thread reports them dropped.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// forgetGains(paths: string[]): void
    /// ```
    pub(crate) fn forget_gains(
        &self,
        paths: Vec<PathBuf>,
    ) {
        if paths.is_empty() {
            return;
        }
        // Noted before sending, so no question in between sees the old level.
        let ticket: u64 = self.forgotten.note(&paths);
        let _ = self.read_tx.send(Read::ForgetGains {
            paths,
            ticket,
            // `Arc::clone` hands the cache's thread the same counter, not a copy of its value.
            done: std::sync::Arc::clone(&self.forgotten.done),
        });
    }
}
