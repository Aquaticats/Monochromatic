//! Write-side operations of the encrypted peak-cache actor.
//!
//! Writes update the library and the dirty overlay,
//! then schedule or trigger the next save.

/// Import the owned path type for batch writes.
use std::path::PathBuf;
/// Import shared ownership for the resolver path slice.
use std::sync::Arc;
/// Import the bounded reply sender used to answer a held test flush.
/// What:
///     `SyncSender<()>` is the sending half of a bounded channel that hands the flush waiter its done signal.
/// Why:
///     a flush that waits for an unlock answer keeps its test caller's done channel aside until the answer settles.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A one-shot resolve callback plays the same role.
/// ```
#[cfg(test)]
use std::sync::mpsc::SyncSender;
/// Import the monotonic clock used for dirty timestamps.
use std::time::Instant;

/// Import the content,
/// decoder,
/// and cache types shared with `truepeak-core`.
use truepeak_core::{
    ContentFormat,
    Decision,
    FileReadAt,
    PrivacyCacheListed,
    content_id,
};

/// Import the queued write request type from the service module.
use super::Upsert;
/// Import the actor state whose private fields these writes update.
use super::actor::ActorState;
/// Import the save debounce and maximum wait constants from the service module.
use super::{
    SAVE_DEBOUNCE,
    SAVE_MAX_WAIT,
};

/// Write-side actor operations over the shared cache state.
impl ActorState {
    /// What:
    ///     `fn hold_pending_writes(&mut self, paths, decisions)` keeps writes that arrived while the store was closed
    ///     and an unlock question was in flight.
    /// Why:
    ///     the first write to a fresh store now starts an off-thread keystore ask instead of opening synchronously,
    ///     and the write must still land once that answer opens the store.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// holdPendingWrites(paths: string[], decisions: Decision[]): void {
    ///   if (!this.library) return;
    ///   for (let i = 0; i < paths.length; i++) this.pendingWrites.push({ path: paths[i], decision: decisions[i] });
    /// }
    /// ```
    fn hold_pending_writes(
        &mut self,
        paths: Vec<PathBuf>,
        decisions: Vec<Decision>,
    ) {
        // What:     A degraded actor has no store to write to later, so its writes are dropped as before.
        // Why:      Holding them would grow memory forever with no unlock answer to replay them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!this.library) return;
        // ```
        if self.library.is_none() {
            return;
        }
        // What:     Build the queued write records from the paired paths and decisions.
        // Why:      the replay replays the same `Upsert` shape the write queue carries.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const held: Upsert[] = [];
        // ```
        let mut held: Vec<Upsert> = Vec::with_capacity(paths.len());
        // What:     Pair each path with its decision in order.
        // Why:      one pending write record carries both fields the replay needs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let i = 0; i < paths.length; i++) held.push({ path: paths[i], decision: decisions[i] });
        // ```
        for (path, decision) in paths.into_iter().zip(decisions) {
            held.push(Upsert {
                path,
                decision,
            });
        }
        // What:     Append the held writes after any earlier held ones.
        // Why:      replay keeps the order in which the writes arrived.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.pendingWrites.push(...held);
        // ```
        self.pending_writes.extend(held);
    }

    /// What:
    ///     `pub(super) fn replay_pending_writes(&mut self)` writes every held write into the now-open store.
    /// Why:
    ///     every unlock path ends with the same replay so a write that started the ask still lands.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// replayPendingWrites(): void {
    ///   if (!this.unlocked || this.pendingWrites.length === 0) return;
    ///   this.putBatch(this.pendingWrites.splice(0));
    /// }
    /// ```
    pub(super) fn replay_pending_writes(&mut self) {
        // What:     Skip replay unless the store is open and writes are actually held.
        // Why:      put_batch would otherwise hold them again or do nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!this.unlocked || this.pendingWrites.length === 0) return;
        // ```
        if !self.unlocked || self.pending_writes.is_empty() {
            return;
        }
        // What:     Take the held writes out of the actor state before replaying them.
        // Why:      put_batch may hold new writes if anything fails, and taking avoids borrowing the same vector twice.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const held = this.pendingWrites.splice(0);
        // ```
        let held: Vec<Upsert> = std::mem::take(&mut self.pending_writes);
        // What:     Store the held writes through the normal batch path.
        // Why:      replay uses the same clusters, save schedule and lock handling as a live write.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.putBatch(held);
        // ```
        self.put_batch(held);
    }

    /// What:
    ///     `pub(super) fn clear_pending_writes(&mut self)` drops held writes when the store stays waiting for the person.
    /// Why:
    ///     a store that needs the person must not accumulate writes in memory until the person unlocks it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// clearPendingWrites(): void { this.pendingWrites.length = 0; }
    /// ```
    pub(super) fn clear_pending_writes(&mut self) {
        // What:     Empty the held write list.
        // Why:      a waiting answer settles no writes and must leave no growing queue behind.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.pendingWrites.length = 0;
        // ```
        self.pending_writes.clear();
    }

    /// What:
    ///     `pub(super) fn flush_or_defer(&mut self, reply: SyncSender<()>)` persists the store now or answers the caller
    ///     once an in-flight unlock question settles.
    /// Why:
    ///     a test flush barrier must not report success before a pending quiet answer opened the store and replayed its
    ///     held writes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// flushOrDefer(reply: () => void): void {
    ///   const inFlight = this.pendingInitialAsk || this.retry || this.pendingListingFallback || this.listingActive;
    ///   if (!this.unlocked && this.library && inFlight) { this.pendingFlushReplies.push(reply); return; }
    ///   this.flush(); reply();
    /// }
    /// ```
    #[cfg(test)]
    pub(super) fn flush_or_defer(
        &mut self,
        reply: SyncSender<()>,
    ) {
        // What:     Tell whether an unlock attempt is still in flight rather than settled closed waiting.
        // Why:      only an in-flight attempt will settle soon enough to replay held writes and flush them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const inFlight = Boolean(this.pendingInitialAsk || this.retry || this.pendingListingFallback || this.listingActive);
        // ```
        let in_flight: bool = self.pending_initial_ask.is_some()
            || self.keystore_retry.is_some()
            || self.pending_listing_fallback.is_some()
            || self.listing_active;
        // What:     Hold the reply when the store is closed and an unlock attempt is still running.
        // Why:      the settlement path replays held writes and calls flush before sending this reply.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!this.unlocked && this.library && inFlight) { this.pendingFlushReplies.push(reply); return; }
        // ```
        if !self.unlocked && self.library.is_some() && in_flight {
            self.pending_flush_replies.push(reply);
            return;
        }
        // What:     Flush and answer at once when the store is open or no attempt can open it.
        // Why:      matches the old flush behavior for an open store, a degraded actor or a waiting store.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.flush(); reply();
        // ```
        self.flush();
        let _ = reply.send(());
    }

    /// What:
    ///     `pub(super) fn answer_barrier` saves first when `save` asks for it,
    ///     then answers whoever waits.
    /// Why:
    ///     The scheduler reaches this once every earlier write is done,
    ///     the locks being built included.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// answerBarrier(save: boolean, reply: () => void): void { if (save) this.flush(); reply(); }
    /// ```
    pub(super) fn answer_barrier(
        &mut self,
        save: bool,
        reply: std::sync::mpsc::SyncSender<()>,
    ) {
        if save {
            self.flush();
        }
        // Whoever waited may have given up.
        let _ = reply.send(());
    }

    /// Compute the next automatic save deadline,
    /// if unsaved records exist.
    pub(super) fn save_deadline(&self) -> Option<Instant> {
        let first = self.first_dirty?;
        let last = self.last_dirty.unwrap_or(first);
        let debounce_due = last + SAVE_DEBOUNCE;
        let max_due = first + SAVE_MAX_WAIT;
        return Some(debounce_due.min(max_due));
    }

    /// Store a batch of track decisions,
    /// updating locks and saving if unsaved threshold is hit.
    pub(super) fn put_batch(
        &mut self,
        batch: Vec<Upsert>,
    ) {
        if batch.is_empty() {
            return;
        }
        // What: hold one open count for the whole batch, and skip it when the drive is leaving.
        // Why: a refusal is not a vanished file; the few levels are measured again at the next start.
        let _whole_batch_open =
            match crate::files_on_the_drive::OpenOnTheDrive::unless_the_drive_is_leaving_for_whole_work() {
                Ok(guard) => guard,
                Err(_) => {
                    tracing::debug!(
                        files = batch.len(),
                        "a write while the drive is leaving keeps every gain and stores nothing"
                    );
                    return;
                }
            };
        let mut paths_vec: Vec<PathBuf> = Vec::with_capacity(batch.len());
        let mut listed: Vec<PrivacyCacheListed> = Vec::with_capacity(batch.len());
        let mut decisions: Vec<Decision> = Vec::with_capacity(batch.len());
        // What:     Collect table changes to apply once the library borrow ends.
        // Why:      A stored measurement replaces its entry and a vanished file drops its gain.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const gainUpdates: [string, number | null][] = [];
        // ```
        let mut gain_updates: Vec<(PathBuf, Option<(f32, truepeak_core::DecisionKind)>)> =
            Vec::new();
        for item in batch {
            match self.fresh_listing_and_update_changed(
                &item.path,
                crate::peakcache::listed_from_path_while_the_drive_is_counted(&item.path),
            ) {
                Some((meta, changed)) => {
                    if changed {
                        self.refreshed_listings
                            .insert(item.path.clone(), meta.clone());
                        self.relock_changed.insert(item.path.clone());
                    }
                    paths_vec.push(item.path);
                    listed.push(meta);
                    decisions.push(item.decision);
                }
                None => {
                    self.refreshed_listings.remove(&item.path);
                    self.relock_changed.insert(item.path.clone());
                    gain_updates.push((item.path, None));
                }
            }
        }
        if paths_vec.is_empty() {
            return;
        }
        let unlock_paths: Arc<[PathBuf]> = Arc::from(paths_vec.clone());
        if !self.ensure_unlocked(&unlock_paths, &listed) {
            // What:     Keep these writes until the asynchronously asked keystore answer opens the store.
            // Why:      ensure_unlocked now returns false at once while the worker asks, and dropping the write would lose it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.holdPendingWrites(pathsVec, decisions); return;
            // ```
            self.hold_pending_writes(paths_vec, decisions);
            return;
        }
        // What:     Resolve each kept row's cluster from its page listing before borrowing the library for lookups.
        // Why:      The stat record must be written under the same page cluster the next lookup derives.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const clusters: number[] = [];
        // ```
        let mut clusters: Vec<u64> = Vec::with_capacity(listed.len());
        // What:     Keep the rows that have a cluster in parallel with their paths, listings and decisions.
        // Why:      A path whose cluster cannot be derived is skipped without misaligning the kept vectors.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const keptPaths: string[] = []; const keptListed: PrivacyCacheListed[] = []; const keptDecisions: Decision[] = [];
        // ```
        let mut kept_paths: Vec<PathBuf> = Vec::with_capacity(listed.len());
        let mut kept_listed: Vec<PrivacyCacheListed> = Vec::with_capacity(listed.len());
        let mut kept_decisions: Vec<Decision> = Vec::with_capacity(listed.len());
        for idx in 0..listed.len() {
            let Some(cluster) = self.cluster_for_path(&paths_vec[idx], &listed[idx]) else {
                continue;
            };
            clusters.push(cluster);
            kept_paths.push(paths_vec[idx].clone());
            kept_listed.push(listed[idx].clone());
            kept_decisions.push(decisions[idx]);
        }
        if kept_paths.is_empty() {
            return;
        }
        let Some(lib) = self.library.as_mut() else {
            return;
        };
        let Ok(found) = lib.lookup(&kept_listed, &clusters) else {
            return;
        };
        for idx in 0..kept_paths.len() {
            let cid = match found[idx] {
                Some(track) => track.content,
                None => {
                    let Ok(reader) = FileReadAt::open(&kept_paths[idx]) else {
                        gain_updates.push((kept_paths[idx].clone(), None));
                        continue;
                    };
                    let Ok((resolved_cid, _)) =
                        content_id(&reader, ContentFormat::from_name(&kept_listed[idx].name))
                    else {
                        gain_updates.push((kept_paths[idx].clone(), None));
                        continue;
                    };
                    self.relock_changed.insert(kept_paths[idx].clone());
                    let _ = lib.resolve(&kept_listed, &clusters, idx, resolved_cid);
                    resolved_cid
                }
            };
            // Respect exact-over-probe precedence against both saved store and dirty overlay.
            let stored_decision = match &found[idx] {
                Some(track) => track.measured,
                None => None,
            };
            let existing_decision = match stored_decision {
                Some(decision) => Some(decision),
                None => match self.dirty.get(&kept_paths[idx]) {
                    Some((size, mtime_ns, decision))
                        if *size == kept_listed[idx].size
                            && *mtime_ns == kept_listed[idx].mtime_ns =>
                    {
                        Some(*decision)
                    }
                    _ => None,
                },
            };
            let skip = match existing_decision {
                Some(existing) => {
                    existing.kind != truepeak_core::DecisionKind::ProbeEstimate
                        && kept_decisions[idx].kind == truepeak_core::DecisionKind::ProbeEstimate
                }
                None => false,
            };
            if skip {
                continue;
            }
            if let Ok(Some(next_ver)) = lib.cache_mut().next_measure_version(cid) {
                lib.put_measurement(
                    &kept_listed,
                    &clusters,
                    idx,
                    cid,
                    kept_decisions[idx],
                    next_ver,
                );
                self.dirty.insert(
                    kept_paths[idx].clone(),
                    (
                        kept_listed[idx].size,
                        kept_listed[idx].mtime_ns,
                        kept_decisions[idx],
                    ),
                );
                // What:     Schedule the new gain to replace its table entry once the library borrow ends.
                // Why:      A new measurement must answer the next start immediately.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // gainUpdates.push([keptPaths[idx], keptDecisions[idx].gain]);
                // ```
                gain_updates.push((
                    kept_paths[idx].clone(),
                    Some((kept_decisions[idx].gain, kept_decisions[idx].kind)),
                ));
            }
        }
        let now = Instant::now();
        let over_threshold = lib.cache().unsaved_bytes() >= lib.cache().unsaved_threshold();
        if self.first_dirty.is_none() {
            self.first_dirty = Some(now);
        }
        self.last_dirty = Some(now);
        if over_threshold {
            self.flush();
        }
        // What:     Apply every collected table change after the library borrow ended.
        // Why:      The table writer and the library live in separate fields, and the updates must reflect
        //           the measurements and removals this batch saw.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const [path, gain] of gainUpdates) { if (gain === null) this.gains.remove(keyOfPath(path)); else this.gains.record(keyOfPath(path), gain); }
        // ```
        for (path, measured) in gain_updates {
            match measured {
                Some((measured_gain, kind)) => {
                    self.gain_ranking
                        .record(&mut self.gains, &path, measured_gain, kind, false)
                }
                None => self.forget_gain(&path),
            }
        }
    }
}
