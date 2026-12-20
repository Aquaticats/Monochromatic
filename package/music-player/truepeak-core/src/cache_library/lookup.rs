//! Page operations delegated to the active cache generation (behind `service`).

/// Import the library root this module extends.
use super::Library;
/// Import single-generation cache helpers and the lookup result type.
use crate::cache_flow::{
    self,
    Listed,
    Track,
};
/// Import canonical decision types.
use crate::decision::{
    Decision,
    DecisionKind,
};
/// Import the standard I/O result type.
use std::io;

/// Page operations delegated to the active working generation.
impl Library {
    /// Compute clusters for `page` under the active working generation.
    pub fn clusters(
        &self,
        page: &[Listed],
    ) -> Vec<u64> {
        return self.cache().clusters(page);
    }

    /// Preload the active working generation's `Stat` records into memory when they fit.
    pub fn preload(&mut self) -> io::Result<bool> {
        return self.cache_mut().preload();
    }

    /// Set the page read size on every retained generation.
    pub fn set_read_size(
        &mut self,
        bytes: usize,
    ) {
        self.read_size = bytes;
        for (_number, cache) in &mut self.gens {
            cache.set_read_size(bytes);
        }
    }

    /// Prefetch the working generation's page and report whether it fit one read.
    pub fn prefetch_page(
        &mut self,
        clusters: &[u64],
    ) -> io::Result<bool> {
        return self.cache_mut().prefetch_page(clusters);
    }

    /// Reads done by the working generation's lock stores (for measuring).
    pub fn lock_reads(&self) -> (u64, u64, u64) {
        return self.cache().lock_reads();
    }

    /// Reads done by the working generation's size+name store (for measuring).
    pub fn ids_reads(&self) -> (u64, u64, u64) {
        return self.cache().ids_reads();
    }

    /// Reads done by the working generation's record stores (for measuring).
    pub fn store_reads(&self) -> (u64, u64, u64) {
        return self.cache().store_reads();
    }

    /// Look up one page using precomputed clusters,
    /// falling through to the other open generation.
    pub fn lookup(
        &mut self,
        view: &[Listed],
        clusters: &[u64],
    ) -> io::Result<Vec<Option<Track>>> {
        let w = self.working_index();
        let mut found = self.gens[w].1.lookup(view, clusters)?;
        if self.gens.len() < 2 {
            return Ok(found);
        }
        let other_idx = 1 - w;
        if !self.gens[other_idx].1.is_open() {
            return Ok(found);
        }
        // Want rows that are missing, unmeasured, or only probe estimates (an older gen may hold exact).
        let want: Vec<usize> = (0..view.len())
            .filter(|idx| {
                return match found[*idx] {
                    None => true,
                    Some(track) => match track.measured {
                        None => true,
                        Some(decision) => decision.kind == DecisionKind::ProbeEstimate,
                    },
                };
            })
            .collect();
        if want.is_empty() {
            return Ok(found);
        }
        let other_clusters = self.gens[other_idx].1.clusters(view);
        let other_found = self.gens[other_idx].1.lookup(view, &other_clusters)?;
        for idx in want {
            let Some(Track {
                content: other_cid,
                measured: Some(other_decision),
            }) = other_found[idx]
            else {
                continue;
            };
            let existing = found[idx];
            let is_upgrade = match existing.and_then(|track| return track.measured) {
                None => true,
                Some(local) => {
                    local.kind == DecisionKind::ProbeEstimate
                        && other_decision.kind != DecisionKind::ProbeEstimate
                }
            };
            if !is_upgrade {
                continue;
            }
            let working_cache = &mut self.gens[w].1;
            if existing.is_none() {
                working_cache.ensure_name(&view[idx], other_cid);
            }
            if let Some(next_ver) = working_cache.next_measure_version(other_cid)? {
                working_cache.put_measurement(
                    view,
                    clusters,
                    idx,
                    other_cid,
                    other_decision,
                    next_ver,
                );
            }
            found[idx] = Some(Track {
                content: other_cid,
                measured: Some(other_decision),
            });
            self.copied += 1;
        }
        return Ok(found);
    }

    /// Convenience wrapper computing clusters for `view` and running [`Library::lookup`].
    pub fn lookup_page(
        &mut self,
        view: &[Listed],
    ) -> io::Result<(Vec<Option<Track>>, Vec<u64>)> {
        let clusters = self.clusters(view);
        let found = self.lookup(view, &clusters)?;
        return Ok((found, clusters));
    }

    /// Resolve a track after reading its content ID.
    pub fn resolve(
        &mut self,
        view: &[Listed],
        clusters: &[u64],
        index: usize,
        content: u128,
    ) -> io::Result<Track> {
        return self.cache_mut().resolve(view, clusters, index, content);
    }

    /// Store a measurement in the working generation.
    pub fn put_measurement(
        &mut self,
        view: &[Listed],
        clusters: &[u64],
        index: usize,
        content: u128,
        decision: Decision,
        version: u16,
    ) {
        self.cache_mut()
            .put_measurement(view, clusters, index, content, decision, version);
    }

    /// Flush unsaved records in the working generation.
    pub fn save(&mut self) -> io::Result<()> {
        return self.cache_mut().save();
    }

    /// Update locks for an entire unit in the working generation.
    pub fn relock(
        &mut self,
        view: &[Listed],
        fresh: &[bool],
        contents: &[Option<u128>],
    ) -> io::Result<u64> {
        return self.cache_mut().relock(view, fresh, contents);
    }

    /// Seal the selected track path under the working generation's secret.
    pub fn seal_session_selected(
        &self,
        plaintext: &[u8],
    ) -> Option<Vec<u8>> {
        let secret = self.cache().secret()?;
        return cache_flow::seal_session_selected(&secret, plaintext).ok();
    }

    /// Open a sealed selected track path using whichever retained generation is open.
    pub fn open_session_selected(
        &self,
        sealed: &[u8],
    ) -> Option<Vec<u8>> {
        for (_, cache) in &self.gens {
            if let Some(secret) = cache.secret()
                && let Some(plain) = cache_flow::open_session_selected(&secret, sealed)
            {
                return Some(plain);
            }
        }
        return None;
    }

    /// Compute an opaque reference for plain state files under the working generation's secret.
    pub fn opaque_ref(
        &self,
        content: u128,
    ) -> Option<[u8; 16]> {
        let secret = self.cache().secret()?;
        return Some(cache_flow::opaque_ref(&secret, content));
    }
}
