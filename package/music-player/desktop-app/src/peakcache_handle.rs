//! Synchronous cloneable handle to the encrypted peak-cache actor.

/// Import `HashSet` returned by `known_paths`.
use std::collections::HashSet;
/// Import path types for track lookups and test directories.
use std::path::{
    Path,
    PathBuf,
};
/// Import bounded one-shot reply channels.
use std::sync::mpsc;

/// Import the shared `Decision` value type.
use truepeak_core::Decision;
/// Import the quiet keystore answer type that the unlock request and test constructors carry.
use truepeak_core::KeystoreAnswer;

/// Import the sibling actor module.
use super::service::{
    self,
    KeystoreSource,
    Read,
    ReadSender,
    RetryClock,
    Upsert,
    Write,
    WriteSender,
};

/// Shareable handle holding only channel senders to the peak-cache actor thread.
#[derive(Clone)]
pub(crate) struct CacheHandle {
    /// Sender for read requests served ahead of the writes.
    read_tx: ReadSender,
    /// Sender for write requests queued behind the reads.
    write_tx: WriteSender,
    /// Quiet keystore source shared with the actor, or a test source.
    keystore_source: KeystoreSource,
    /// Clock the actor's keystore retry schedule reads.
    retry_clock: RetryClock,
    /// Whether this handle runs degraded with no store to ask a platform keystore about.
    degraded: bool,
}

/// Synchronous cache operations forwarding to the actor thread.
impl CacheHandle {
    /// Start the production actor and report its keystore notice events through `events`.
    /// What:
    ///     `open_with_events` is production `open` with the callback the actor calls on keystore facts.
    /// Why:
    ///     the window needs those facts to decide its keystore notices,
    ///     and tests keep using `open` with a sink that drops them.
    ///
    pub(crate) fn open_with_events(
        events: crate::peakcache_events::KeystoreNoticeSink,
    ) -> CacheHandle {
        let source: KeystoreSource = service::production_keystore_source();
        let clock: RetryClock = RetryClock::production();
        let (read_tx, write_tx) = service::spawn_with_events(super::cache_root(), true, None, events);
        return CacheHandle {
            read_tx,
            write_tx,
            keystore_source: source,
            retry_clock: clock,
            degraded: false,
        };
    }

    /// Start the actor on a throwaway test folder without touching real config files or keyring.
    #[cfg(test)]
    pub(crate) fn open_at(path: PathBuf) -> CacheHandle {
        let answer: KeystoreAnswer = KeystoreAnswer::Opened([0xA5_u8; 32]);
        let source: KeystoreSource = service::constant_keystore_source(answer);
        let clock: RetryClock = RetryClock::production();
        let (read_tx, write_tx) = service::spawn(Some(path), false, Some([0xA5_u8; 32]));
        return CacheHandle {
            read_tx,
            write_tx,
            keystore_source: source,
            retry_clock: clock,
            degraded: false,
        };
    }

    /// Start a test actor with a chosen keystore answer and notice-event callback.
    /// What:
    ///     `open_at_with_answer` opens a throwaway cache folder with `answer` used instead of the OS keystore,
    ///     and sends every keystore notice event to `events`.
    /// Why:
    ///     restore tests need deterministic NeedsYou and Opened answers and must read the same notice events the window reads.
    ///
    #[cfg(test)]
    pub(crate) fn open_at_with_answer(
        path: PathBuf,
        answer: KeystoreAnswer,
        events: crate::peakcache_events::KeystoreNoticeSink,
    ) -> CacheHandle {
        let source: KeystoreSource = service::constant_keystore_source(answer);
        let clock: RetryClock = RetryClock::production();
        let (read_tx, write_tx) = service::spawn_with_events(Some(path), false, Some(answer), events);
        return CacheHandle {
            read_tx,
            write_tx,
            keystore_source: source,
            retry_clock: clock,
            degraded: false,
        };
    }

    /// Start a test actor with a scripted quiet keystore source and a manual retry clock.
    /// What:
    ///     `open_at_with_keystore_source` opens a throwaway cache folder,
    ///     answers every quiet keystore call from `source`, and drives retry time from `clock`.
    /// Why:
    ///     retry tests script successive answers and move the clock instead of asking the host keyring or sleeping.
    ///
    #[cfg(test)]
    pub(crate) fn open_at_with_keystore_source(
        path: PathBuf,
        source: KeystoreSource,
        clock: RetryClock,
        events: crate::peakcache_events::KeystoreNoticeSink,
    ) -> CacheHandle {
        let (read_tx, write_tx) = service::spawn_with_keystore_source(
            Some(path),
            false,
            source.clone(),
            true,
            clock.clone(),
            events,
        );
        return CacheHandle {
            read_tx,
            write_tx,
            keystore_source: source,
            retry_clock: clock,
            degraded: false,
        };
    }

    /// Start a no-op degraded handle for tests that never exercise persistence.
    #[cfg(test)]
    pub(crate) fn open_degraded() -> CacheHandle {
        let source: KeystoreSource = service::production_keystore_source();
        let clock: RetryClock = RetryClock::production();
        let (read_tx, write_tx) = service::spawn(None, false, None);
        return CacheHandle {
            read_tx,
            write_tx,
            keystore_source: source,
            retry_clock: clock,
            degraded: true,
        };
    }

    /// What:
    ///     `fn quiet_keystore_answer(&self) -> KeystoreAnswer` reads the launch keystore answer on the caller's
    ///     thread.
    /// Why:
    ///     A slow platform keystore must not block the cache actor while it serves folder lock events.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// quietKeystoreAnswer(): KeystoreAnswer {
    ///   if (this.testAnswer) return this.testAnswer;
    ///   if (this.degraded) return { kind: "unreachable" };
    ///   return loadQuiet();
    /// }
    /// ```
    fn quiet_keystore_answer(&self) -> KeystoreAnswer {
        if self.degraded {
            return KeystoreAnswer::Unreachable;
        }
        return (self.keystore_source)();
    }

    /// Look up one track's cached decision by path.
    pub(crate) fn get_path(
        &self,
        path: &Path,
    ) -> Option<Decision> {
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        if !self.read_tx.send(Read::GetPath {
            path: path.to_path_buf(),
            reply: reply_tx,
        }) {
            return None;
        }
        return reply_rx.recv().ok().flatten();
    }

    /// Queue a fire-and-forget decision write for `path`.
    pub(crate) fn upsert_path(
        &self,
        path: &Path,
        decision: Decision,
    ) {
        let _ = self.write_tx.send(Write::PutPath(Upsert {
            path: path.to_path_buf(),
            decision,
        }));
    }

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
        let _ = self.read_tx.send(Read::TryFolderLocks {
            folder,
        });
    }

    /// What:
    ///     `pub(crate) fn finish_listing(&self)` waits until the actor ran the end-of-listing unlock fallback.
    /// Why:
    ///     A restore or open needs the secret resolved before it reads the sealed selection or starts lookups.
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
        let _ = self.read_tx.send(Read::AddPageListing {
            pages,
        });
    }

    /// What:
    ///     `pub(crate) fn refresh_listings(&self, paths: &[PathBuf])` asks the actor to restat watched paths and
    ///     replace their catalog listings when changed.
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
        let _ = self.read_tx.send(Read::RefreshListings {
            paths: paths.to_vec(),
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

    /// Return the subset of `paths` that already carry an exact cached decision.
    pub(crate) fn known_paths(
        &self,
        paths: &[PathBuf],
    ) -> HashSet<PathBuf> {
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        if !self.read_tx.send(Read::KnownPaths {
            paths: paths.to_vec(),
            reply: reply_tx,
        }) {
            return HashSet::new();
        }
        return reply_rx.recv().unwrap_or_default();
    }

    /// Queue a whole-unit lock rebuild after a folder scan or sweep finishes.
    pub(crate) fn relock_unit(
        &self,
        paths: &[PathBuf],
    ) {
        if paths.is_empty() {
            return;
        }
        let _ = self.write_tx.send(Write::RelockUnit {
            paths: paths.to_vec(),
        });
    }

    /// Try to unlock the cache from the OS keystore alone.
    /// False leaves time and Opus locks for later.
    pub(crate) fn unlock_keystore(&self) -> bool {
        let answer: KeystoreAnswer = self.quiet_keystore_answer();
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        if !self.read_tx.send(Read::UnlockKeystore {
            answer,
            reply: reply_tx,
        }) {
            return false;
        }
        return reply_rx.recv().unwrap_or(false);
    }

    /// Seal a selected track path as lowercase hex using the unlocked working generation secret.
    pub(crate) fn seal_selected(
        &self,
        path: &Path,
    ) -> Option<String> {
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        let plaintext = path.to_string_lossy().into_owned().into_bytes();
        if !self.read_tx.send(Read::SealSelected {
            plaintext,
            reply: reply_tx,
        }) {
            return None;
        }
        let bytes = reply_rx.recv().ok().flatten()?;
        return Some(super::encode_hex(&bytes));
    }

    /// Open a hex-encoded sealed selected track path using any unlocked generation secret.
    pub(crate) fn open_selected(
        &self,
        sealed_hex: &str,
    ) -> Option<PathBuf> {
        let sealed = super::decode_hex(sealed_hex)?;
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        if !self.read_tx.send(Read::OpenSelected {
            sealed,
            reply: reply_tx,
        }) {
            return None;
        }
        let plain = reply_rx.recv().ok().flatten()?;
        let text = String::from_utf8(plain).ok()?;
        return Some(PathBuf::from(text));
    }

    /// Compute a keyed opaque 16-byte reference for a file's content.
    #[allow(dead_code)]
    pub(crate) fn opaque_ref(
        &self,
        path: &Path,
    ) -> Option<[u8; 16]> {
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        if !self.read_tx.send(Read::OpaqueRef {
            path: path.to_path_buf(),
            reply: reply_tx,
        }) {
            return None;
        }
        return reply_rx.recv().ok().flatten();
    }

    /// Try the keystore again after the system unlock prompt finished.
    pub(crate) fn retry_unlock(&self) {
        let _ = self.read_tx.send(Read::RetryUnlock);
    }

    /// Move a test retry clock to `elapsed` and wait until the actor polled its retry schedule.
    /// Why:
    ///     retry tests give time to the code explicitly instead of sleeping.
    #[cfg(test)]
    pub(crate) fn advance_keystore_retry_clock(
        &self,
        elapsed: std::time::Duration,
    ) {
        self.retry_clock.set_manual(elapsed);
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        if self.read_tx.send(Read::KeystoreRetryTick {
            reply: reply_tx,
        }) {
            let _ = reply_rx.recv();
        }
    }

    /// What:
    ///     `pub(crate) fn read_stats(&self) -> service::CacheReadStats` reads the actor's record-store read counters
    ///     and single-path lookup count.
    /// Why:
    ///     The page-read test prices one page lookup and proves it never takes the per-track path;
    ///     the reply also synchronizes with every read request queued before it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readStats(): CacheReadStats { return this.actor.readStats(); }
    /// ```
    #[cfg(test)]
    pub(crate) fn read_stats(&self) -> service::CacheReadStats {
        // What:     Create the one-shot channel that carries the stats back.
        // Why:      The actor runs on another thread, so its answer crosses this bounded channel.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [replyTx, replyRx] = oneShot();
        // ```
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        // What:     `if !self.read_tx.send(Read::Stats { reply: reply_tx }) { return Default::default(); }` queues the
        //           request and returns zero counters when the actor has stopped.
        // Why:      A closed actor yields a stable zero snapshot instead of blocking.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!this.readTx.send({ kind: "stats", reply: replyTx })) return defaultStats;
        // ```
        if !self.read_tx.send(Read::Stats {
            reply: reply_tx,
        }) {
            return service::CacheReadStats::default();
        }
        // What:     `return reply_rx.recv().unwrap_or_default();` waits for the actor's snapshot, or zeros when the
        //           reply channel closed.
        // Why:      The caller reads the counters after the actor handled all earlier reads.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return replyRx.receive() ?? defaultStats;
        // ```
        return reply_rx.recv().unwrap_or_default();
    }

    /// Flush all queued and unsaved writes to disk before returning.
    #[cfg(test)]
    pub(crate) fn flush(&self) {
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        if self.read_tx.send(Read::Flush {
            reply: reply_tx,
        }) {
            let _ = reply_rx.recv();
        }
    }
}
