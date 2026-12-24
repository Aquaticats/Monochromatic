//! Synchronous cloneable handle to the encrypted peak-cache actor.
//!
//! Listing,
//! lock,
//! refresh,
//! and page-lookup request methods live in `peakcache_handle_listing_and_lookup.rs`,
//! and asynchronous visible-row lookups and the test actor hold live in `peakcache_handle_visible_lookup.rs`.
/// Import `HashSet` returned by `known_paths`.
use std::collections::HashSet;
/// Import path types for track lookups and test directories.
use std::path::{
    Path,
    PathBuf,
};
/// Import bounded one-shot reply channels.
use std::sync::mpsc;

/// What:
/// `mod folder_queries` holds the open-state and many-decision queries of the handle.
/// Why:
/// the music-folder facts ask them before carrying levels over.
#[path = "peakcache_handle_folder_queries.rs"]
mod folder_queries;

/// Levels forgotten without waiting for the cache's thread.
#[path = "peakcache_handle_forgotten_levels.rs"]
mod forgotten_levels;
/// The record of those levels.
use forgotten_levels::ForgottenLevels;
/// Import the shared `Decision` value type.
use truepeak_core::Decision;
/// Import the lock-free gain-table reader this handle carries.
use truepeak_core::GainsOfTracksReader;
/// Import the key derivation the controller's thread uses for a table read.
use truepeak_core::track_gain_key_from_bytes;
/// Import the quiet keystore answer type that the test constructors carry.
#[cfg(test)] use truepeak_core::KeystoreAnswer;

/// Import the sibling actor module.
use super::service::{
    self,
    Read,
    ReadSender,
    Upsert,
    Write,
    WriteSender,
};
/// Import the retry clock the test constructors use.
#[cfg(test)] use super::service::keystore_retry::RetryClock;

/// Shareable handle holding only channel senders to the peak-cache actor thread.
#[derive(Clone)]
pub(crate) struct CacheHandle {
    /// Sender for read requests served ahead of the writes.
    read_tx: ReadSender,
    /// Sender for write requests queued behind the reads.
    write_tx: WriteSender,
    /// Lock-free reader of the actor's in-memory gain table.
    gains: GainsOfTracksReader,

    /// Levels forgotten whose dropping the cache's thread has not reported yet.

    forgotten: ForgottenLevels,
    /// Clock a retry test moves from another thread.
    #[cfg(test)]
    retry_clock: RetryClock,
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
        let memory_limit_mb = crate::session::Session::load_memory_limit();
        let (read_tx, write_tx, gains) = service::spawn_with_events(
            super::cache_root(),
            true,
            None,
            events,
            memory_limit_mb,
        );
        return CacheHandle {
            read_tx,
            write_tx,
            gains,
            forgotten: ForgottenLevels::default(),
            #[cfg(test)]
            retry_clock: RetryClock::production(),
        };
    }

    /// Start the actor on a throwaway test folder without touching real config files or keyring.
    /// What:
    ///     `open_at` waits for the actor's first quiet answer from the constant test secret once after spawning it.
    /// Why:
    ///     lookups no longer open the store on the actor thread,
    ///     so callers that read a freshly reopened test store must see that answer already settled.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const cache = CacheHandle.openAt(path);
    /// cache.unlockKeystore();
    /// return cache;
    /// ```
    #[cfg(test)]
    pub(crate) fn open_at(path: PathBuf) -> CacheHandle {
        let clock: RetryClock = RetryClock::production();
        let (read_tx, write_tx, gains) = service::spawn(Some(path), false, Some([0xA5_u8; 32]), None);
        // What:     Build the handle over the spawned actor's senders.
        // Why:      the handle needs both senders before it can ask the worker for the test secret.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const handle = new CacheHandle(readTx, writeTx, clock);
        // ```
        let handle = CacheHandle {
            read_tx,
            write_tx,
            gains,
            forgotten: ForgottenLevels::default(),
            #[cfg(test)]
            retry_clock: clock,
        };
        // What:     Ask the worker for the constant test answer and wait for it to settle.
        // Why:      the previous synchronous unlock made a reopened test store readable on its first lookup.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // handle.unlockKeystore();
        // ```
        let _ = handle.unlock_keystore();
        // What:     Return the handle with its test answer settled. Tail expression.
        // Why:      the caller starts with the same unlocked state the old synchronous lookup left behind.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return handle;
        // ```
        return handle;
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
        let clock: RetryClock = RetryClock::production();
        let (read_tx, write_tx, gains) = service::spawn_with_events(Some(path), false, Some(answer), events, None);
        return CacheHandle {
            read_tx,
            write_tx,
            gains,
            forgotten: ForgottenLevels::default(),
            #[cfg(test)]
            retry_clock: clock,
        };
    }

    /// Start a no-op degraded handle for tests that never exercise persistence.
    #[cfg(test)]
    pub(crate) fn open_degraded() -> CacheHandle {
        let clock: RetryClock = RetryClock::production();
        let (read_tx, write_tx, gains) = service::spawn(None, false, None, None);
        return CacheHandle {
            read_tx,
            write_tx,
            gains,
            forgotten: ForgottenLevels::default(),
            #[cfg(test)]
            retry_clock: clock,
        };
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
            wake: None,
        }) {
            return None;
        }
        return reply_rx.recv().ok().flatten();
    }

    /// What:
    ///     `pub(crate) fn request_decision_with_wake(&self, path, wake)` queues one track's cached decision lookup
    ///     and returns the receiver its answer will arrive on without waiting for the actor.
    /// Why:
    ///     A start that read its gain from memory still needs the cached peak for the deck line without blocking
    ///     the controller thread;
    ///     the actor unparks `wake` after sending the answer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// requestDecisionWithWake(path: string, wake: WorkerRef): Receiver<Decision | null> | null {
    ///   const [replyTx, replyRx] = oneShot();
    ///   if (!this.readTx.send({ kind: "getPath", path, reply: replyTx, wake })) return null;
    ///   return replyRx;
    /// }
    /// ```
    pub(crate) fn request_decision_with_wake(
        &self,
        path: &Path,
        wake: std::thread::Thread,
    ) -> Option<mpsc::Receiver<Option<Decision>>> {
        // What:     Create the one-shot reply channel and queue the lookup with the thread to wake.
        // Why:      The answer arrives on the controller loop after the actor handles the request.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [replyTx, replyRx] = oneShot();
        // if (!this.readTx.send({ kind: "getPath", path, reply: replyTx, wake })) return null;
        // return replyRx;
        // ```
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        if !self.read_tx.send(Read::GetPath {
            path: path.to_path_buf(),
            reply: reply_tx,
            wake: Some(wake),
        }) {
            return None;
        }
        return Some(reply_rx);
    }

    /// What:
    ///     `pub(crate) fn gain_of_path(&self, path) -> Option<f32>` reads one track's saved gain from the actor's
    ///     in-memory table without a lock and without a message to the actor.
    /// Why:
    ///     A track start reads its level on the controller's thread and must never wait for the cache actor.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// gainOfPath(path: Uint8Array): number | undefined { return this.gains.gain(trackGainKeyFromBytes(path)); }
    /// ```
    pub(crate) fn gain_of_path(
        &self,
        path: &Path,
    ) -> Option<f32> {
        // What:     Derive the path's eight-byte key from its encoded bytes and read that key's entry.
        // Why:      The reader answers the stored gain or absence immediately, and the key keeps invalid-byte names apart.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.gains.gain(trackGainKeyFromBytes(path.asOsStr().asEncodedBytes()));
        // ```
        // A level on its way out of the table is not one to start a track with.
        if self.forgotten.is_pending(path) {
            return None;
        }
        return self.gains.gain(track_gain_key_from_bytes(path.as_os_str().as_encoded_bytes()));
    }

    /// What:
    ///     `pub(crate) fn set_startable_tracks(&self, current, page_anchor, visible)` tells the actor which tracks can
    ///     start next without waiting for an answer.
    /// Why:
    ///     The compact message names the current track and open page anchor and carries only visible rows,
    ///     so the controller's thread cost does not grow with the page or library.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// setStartableTracks(current, pageAnchor, visible): void {
    ///   this.readTx.send({ kind: "setStartableTracks", current, pageAnchor, visible: visible.slice() });
    /// }
    /// ```
    pub(crate) fn set_startable_tracks(
        &self,
        current: Option<&Path>,
        page_anchor: Option<&Path>,
        visible: &[PathBuf],
    ) {
        // What:     Queue one fire-and-forget read-side request carrying one current path, one page anchor and visible rows.
        // Why:      The actor applies it ahead of writes and nobody waits for a reply; no page path list is copied.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.readTx.send({ kind: "setStartableTracks", current: current?.toString(), pageAnchor: pageAnchor?.toString(), visible: [...visible] });
        // ```
        let _ = self.read_tx.send(Read::SetStartableTracks {
            current: current.map(Path::to_path_buf),
            page_anchor: page_anchor.map(Path::to_path_buf),
            visible: visible.to_vec(),
        });
    }

    /// What:
    ///     `pub(crate) fn set_memory_limit(&self, chosen)` sends the chosen whole-MB limit,
    ///     or Automatic when `chosen` is `None`,
    ///     to the actor without waiting for an answer.
    /// Why:
    ///     The Settings page applies a new memory limit at once while the app runs;
    ///     the actor turns it into the shared cap and its transient budget and applies both together.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// setMemoryLimit(chosen: number | null): void {
    ///   const [cap, transient] = memoryLimit.capAndTransient(chosen);
    ///   this.readTx.send({ kind: "setMemoryCap", cap, transient });
    /// }
    /// ```
    pub(crate) fn set_memory_limit(
        &self,
        chosen: Option<usize>,
    ) {
        // What:     Convert the setting to its byte cap and transient sorting budget.
        // Why:      The actor request carries byte counts from the one budget module.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [cap, transient] = memoryLimit.capAndTransient(chosen);
        // ```
        let (cap, transient) = crate::memory_limit::cap_and_transient(chosen);
        // What:     Queue the request and ignore the sender result because nobody waits for a reply.
        // Why:      A closed actor changes nothing and the limit stays in the state for the next run.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // void this.readTx.send({ kind: "setMemoryCap", cap, transient });
        // ```
        let _ = self.read_tx.send(Read::SetMemoryCap {
            cap,
            transient,
        });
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
    ///     `pub(crate) fn pause_read_ahead(&self)` holds the actor's queued screen read ahead until the test drains it.
    /// Why:
    ///     A test must observe the screen lookup before read ahead begins and replace an unstarted read ahead without a
    ///     race with the actor thread.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pauseReadAhead(): void {}
    /// ```
    #[cfg(test)]
    pub(crate) fn pause_read_ahead(&self) {
        // What:     Create the one-shot reply channel for the hold change.
        // Why:      Waiting for it orders the hold before later queued lookups.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [replyTx, replyRx] = oneShot();
        // ```
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        // What:     Queue the hold request and wait for the actor's reply.
        // Why:      The actor may serve later reads only after this request was applied.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.readTx.send({ kind: "setReadAheadPaused", paused: true, reply: replyTx })) replyRx.receive();
        // ```
        if self.read_tx.send(Read::SetReadAheadPaused {
            paused: true,
            reply: reply_tx,
        }) {
            let _ = reply_rx.recv();
        }
    }

    /// What:
    ///     `pub(crate) fn drain_read_ahead(&self)` waits until the actor finishes every queued read ahead row.
    /// Why:
    ///     The read count after the screen lookup and its read ahead is a stable measurement only after the queued rows
    ///     were read.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// drainReadAhead(): void {}
    /// ```
    #[cfg(test)]
    pub(crate) fn drain_read_ahead(&self) {
        // What:     Create the one-shot reply channel for the drain request.
        // Why:      Waiting for it proves every pending read-ahead row was resolved.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [replyTx, replyRx] = oneShot();
        // ```
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        // What:     Queue the drain request and wait for the actor's reply.
        // Why:      The test reads store counters after this barrier.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.readTx.send({ kind: "drainReadAhead", reply: replyTx })) replyRx.receive();
        // ```
        if self.read_tx.send(Read::DrainReadAhead {
            reply: reply_tx,
        }) {
            let _ = reply_rx.recv();
        }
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

    /// What:
    ///     `pub(crate) fn wait_for_writes(&self)` blocks until the actor handled every earlier queued write.
    /// Why:
    ///     tests need a stable moment after a sweep's queued relock before reading the written locks or opened files.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// waitForWrites(): void { sendWrite({ kind: "barrier", reply }); reply.receive(); }
    /// ```
    #[cfg(test)]
    pub(crate) fn wait_for_writes(&self) {
        // What:     Create the one-shot reply channel the test barrier answers on.
        // Why:      The actor runs on another thread, so its answer crosses this bounded channel.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [replyTx, replyRx] = oneShot();
        // ```
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        // What:     Queue the barrier behind every earlier write and wait for its answer.
        // Why:      The write queue is first-in first-out, so this reply proves the relock before it finished.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.writeTx.send({ kind: "barrier", reply: replyTx })) replyRx.receive();
        // ```
        if self.write_tx.send(Write::Barrier {
            reply: reply_tx,
        }) {
            let _ = reply_rx.recv();
        }
    }

    /// Try to unlock the cache from the OS keystore alone.
    /// False leaves time and Opus locks for later;
    /// an unreachable answer keeps this reply waiting through the quiet retry window.
    pub(crate) fn unlock_keystore(&self) -> bool {
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        if !self.read_tx.send(Read::UnlockKeystore {
            reply: reply_tx,
        }) {
            return false;
        }
        return reply_rx.recv().unwrap_or(false);
    }

    /// Ask for a track's sealed name without waiting.
    /// What:
    ///     `&Path` lends the path;
    /// `Thread` is the thread to wake;
    /// the result is where the answer arrives.
    /// Why:
    ///     The controller must not wait for the cache's thread.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// askToSeal(path: string): Promise<Uint8Array | undefined> | undefined
    /// ```
    pub(crate) fn ask_to_seal(
        &self,
        path: &Path,
        wake: std::thread::Thread,
    ) -> Option<mpsc::Receiver<Option<Vec<u8>>>> {
        // `sync_channel(1)` makes a channel holding one answer.
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        // `to_string_lossy().into_owned().into_bytes()` turns the path into owned text bytes.
        let plaintext = path.to_string_lossy().into_owned().into_bytes();
        // `.then_some` gives the receiver only when the request went out.
        let sent = self.read_tx.send(Read::SealSelected {
            plaintext,
            reply: reply_tx,
            wake: Some(wake),
        });
        sent.then_some(reply_rx)
    }

    /// Ask for a sealed name to be opened without waiting.
    /// What:
    ///     `&str` lends the hexadecimal text of the session file.
    /// Why:
    ///     A restore shows its list while the name is opened.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// askToOpen(sealedHex: string): Promise<Uint8Array | undefined> | undefined
    /// ```
    pub(crate) fn ask_to_open(
        &self,
        sealed_hex: &str,
        wake: std::thread::Thread,
    ) -> Option<mpsc::Receiver<Option<Vec<u8>>>> {
        // `?` returns "nothing" for text that is not hexadecimal.
        let sealed = super::decode_hex(sealed_hex)?;
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        let sent = self.read_tx.send(Read::OpenSelected {
            sealed,
            reply: reply_tx,
            wake: Some(wake),
        });
        sent.then_some(reply_rx)
    }

    /// Seal a selected track path as lowercase hex using the unlocked working generation secret.
    #[cfg(test)]
    pub(crate) fn seal_selected(
        &self,
        path: &Path,
    ) -> Option<String> {
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        let plaintext = path.to_string_lossy().into_owned().into_bytes();
        if !self.read_tx.send(Read::SealSelected {
            plaintext,
            reply: reply_tx,
            wake: None,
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
            wake: None,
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

    /// What:
    ///     `gain_capacity_for_test` reads the in-memory gain table's entry capacity through this handle's reader.
    /// Why:
    ///     A cap-change test checks the table took the gain-table share of the new limit.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// gainCapacityForTest(): number { return this.gains.entryCapacity(); }
    /// ```
    #[cfg(test)]
    pub(crate) fn gain_capacity_for_test(&self) -> usize {
        // What:     Read the capacity from the lock-free reader. Tail expression.
        // Why:      The writer lives on the actor thread and this handle only holds a reader.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.gains.entryCapacity();
        // ```
        return self.gains.entry_capacity();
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

/// Listing,
/// lock,
/// refresh,
/// and page-lookup request methods of `CacheHandle`.
#[path = "peakcache_handle_listing_and_lookup.rs"]
mod listing_and_lookup;

/// Asynchronous visible-row lookups and the test actor hold that extends `CacheHandle`.
/// What:
///     `mod visible_lookup;` adds the non-blocking request method and the test hold to `CacheHandle`.
/// Why:
///     Keeping them in a sibling file keeps this module within the code-line budget.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import "./peakcacheHandleVisibleLookup";
/// ```
#[path = "peakcache_handle_visible_lookup.rs"]
mod visible_lookup;

/// Retry-clock movement used only by retry tests.
#[cfg(test)]
#[path = "peakcache_handle_retry_clock_tests.rs"]
mod retry_clock_tests;
