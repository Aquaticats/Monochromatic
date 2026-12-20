//! Write-side operations of the encrypted peak-cache actor.
//!
//! Writes update the library and the dirty overlay,
//! then schedule or trigger the next save.

/// Import shared ownership for the resolver path slice.
use std::sync::Arc;
/// Import the owned path type for batch writes.
use std::path::PathBuf;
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
/// Import the save debounce and maximum wait constants from the service module.
use super::{
    SAVE_DEBOUNCE,
    SAVE_MAX_WAIT,
};
/// Import the actor state whose private fields these writes update.
use super::actor::ActorState;

/// Return the content ID from a `content_id` result pair.
fn content_id_from_pair(pair: (u128, u32)) -> u128 {
    return pair.0;
}

/// Write-side actor operations over the shared cache state.
impl ActorState {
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
        let mut paths_vec: Vec<PathBuf> = Vec::with_capacity(batch.len());
        let mut listed: Vec<PrivacyCacheListed> = Vec::with_capacity(batch.len());
        let mut decisions: Vec<Decision> = Vec::with_capacity(batch.len());
        for item in batch {
            if let Some(meta) = self.fresh_listing_and_update(&item.path) {
                paths_vec.push(item.path);
                listed.push(meta);
                decisions.push(item.decision);
            }
        }
        if paths_vec.is_empty() {
            return;
        }
        let unlock_paths: Arc<[PathBuf]> = Arc::from(paths_vec.clone());
        if !self.ensure_unlocked(&unlock_paths, &listed) {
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
                        continue;
                    };
                    let Ok((resolved_cid, _)) = content_id(&reader, ContentFormat::from_name(&kept_listed[idx].name)) else {
                        continue;
                    };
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
                        if *size == kept_listed[idx].size && *mtime_ns == kept_listed[idx].mtime_ns =>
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
                lib.put_measurement(&kept_listed, &clusters, idx, cid, kept_decisions[idx], next_ver);
                self.dirty.insert(
                    kept_paths[idx].clone(),
                    (kept_listed[idx].size, kept_listed[idx].mtime_ns, kept_decisions[idx]),
                );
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
    }

    /// Rebuild folder time and Opus locks across one complete scanned unit.
    pub(super) fn relock_unit(
        &mut self,
        paths: &[PathBuf],
    ) {
        if paths.is_empty() {
            return;
        }
        let mut valid_paths_vec: Vec<PathBuf> = Vec::with_capacity(paths.len());
        let mut listed: Vec<PrivacyCacheListed> = Vec::with_capacity(paths.len());
        for path in paths {
            if let Some(meta) = self.fresh_listing_and_update(path) {
                valid_paths_vec.push(path.clone());
                listed.push(meta);
            }
        }
        if valid_paths_vec.is_empty() {
            return;
        }
        let valid_paths: Arc<[PathBuf]> = Arc::from(valid_paths_vec);
        if !self.ensure_unlocked(&valid_paths, &listed) {
            return;
        }
        let Some(lib) = self.library.as_mut() else {
            return;
        };
        let mut fresh: Vec<bool> = Vec::with_capacity(listed.len());
        let mut contents: Vec<Option<u128>> = Vec::with_capacity(listed.len());
        for (idx, path) in valid_paths.iter().enumerate() {
            let format = ContentFormat::from_name(&listed[idx].name);
            let cid = match FileReadAt::open(path) {
                Ok(reader) => content_id(&reader, format).ok().map(content_id_from_pair),
                Err(_) => None,
            };
            fresh.push(format == ContentFormat::Opus && cid.is_some());
            contents.push(cid);
        }
        match lib.relock(&listed, &fresh, &contents) {
            Ok(written) => {
                tracing::debug!(tracks = listed.len(), written, "rebuilt unit locks");
            }
            Err(error) => {
                tracing::warn!(%error, tracks = listed.len(), "failed to rebuild unit locks");
            }
        }
    }
}
