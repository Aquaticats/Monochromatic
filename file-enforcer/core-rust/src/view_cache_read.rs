//! What:
//!  The cached read body of `View`:
//! file copies,
//!  conflict markers and drift observations.
//! Why:
//!  A watch round serves unchanged bytes from a stamp-checked copy and reads only what changed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function readBytesBody(view, rel, maxBytes): Uint8Array | undefined; function observeForDrift(view, rel): Observed
//! ```

/// Imports `has_conflict_markers` from `crate::conflict_markers`.
use crate::conflict_markers::has_conflict_markers;
/// Imports `Diagnostic` from `crate::diagnostic`.
use crate::diagnostic::Diagnostic;
/// Imports `RealState` from `crate::real_fs`.
use crate::real_fs::{
    RealState,
    read_real_at_most,
    too_large,
};
/// Imports the stamped reader from `crate::real_fs_stamp`.
use crate::real_fs_stamp::read_real_at_most_stamped;
/// Imports `View` from `crate::view`.
use crate::view::View;
/// Imports cache records and helpers.
use crate::view_cache::{
    entry_complete,
    stamp_dependency,
    state_from_cached,
};
/// Imports `Observed`,
/// `Planned`,
/// `observed_of` from `crate::view_types`.
use crate::view_types::{
    Planned,
    observed_of,
};
/// Imports `CachedFile`,
/// `DependencyStamp`,
/// `ProbeOutcome`,
/// `entry_stamp_matches`,
/// `probe_path` from `crate::watch_cache`.
use crate::watch_cache::{
    CachedFile,
    DependencyStamp,
    ProbeOutcome,
    entry_stamp_matches,
    probe_path,
    snapshot_of,
};

/// What:
///  Record one access in the order the run saw it.
/// Why:
///  Ordering checks and replay need each rule's access list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordAccess(view: View, rel: string): void
/// ```
impl View {
    /// Record that the current rule touched `rel`.
    pub(crate) fn record_access(
        &mut self,
        rel: &str,
    ) {
        self.accesses.push((self.current_rule, rel.to_string()));
        if let Some(record) = &mut self.rule_record {
            record.accesses.push(rel.to_string());
        }
    }

    /// What:
    ///  Probe a real path and remember its metadata answer for this round.
    /// Why:
    ///  Many paths share ancestors;
    /// probing through one map avoids repeating the same stats.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// probe(rel: string): ProbeOutcome
    /// ```
    pub(crate) fn probe_cached(
        &mut self,
        rel: &str,
    ) -> ProbeOutcome {
        if let Some(known) = self.probes.get(rel) {
            return *known;
        }
        let outcome = probe_path(&self.root, rel, &mut self.ancestors);
        self.probes.insert(rel.to_string(), outcome);
        return outcome;
    }

    /// What:
    ///  Remember a real file dependency for rule reuse and final validation.
    /// Why:
    ///  Both the rule record and the round's validation set need the same stamp.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// noteFileDependency(rel: string, stamp: DependencyStamp): void
    /// ```
    pub(crate) fn note_file_dependency(
        &mut self,
        rel: &str,
        stamp: DependencyStamp,
    ) {
        if self.cache.is_none() {
            return;
        }
        self.checked_files.insert(rel.to_string(), stamp);
        if let Some(record) = &mut self.rule_record {
            record.files.insert(rel.to_string(), stamp);
        }
    }

    /// What:
    ///  The body of `read_bytes_at_most`.
    /// Why:
    ///  The access log is pushed before this,
    ///  and cache hits answer without reading the disk.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function readBytesBody(view: View, rel: string, maxBytes: number): Uint8Array | undefined
    /// ```
    pub(crate) fn read_bytes_body(
        &mut self,
        rel: &str,
        max_bytes: u64,
    ) -> Result<Option<Vec<u8>>, Diagnostic> {
        match self.overlay.get(rel) {
            Some(
                planned @ Planned::File {
                    ..
                },
            ) => {
                if let Some(record) = &mut self.rule_record {
                    record
                        .overlay_reads
                        .insert(rel.to_string(), snapshot_of(planned));
                }
                let Planned::File {
                    content,
                    ..
                } = planned
                else {
                    return Ok(None);
                };
                if content.len() as u64 > max_bytes {
                    return Err(too_large(rel, content.len() as u64, max_bytes));
                }
                return Ok(Some(content.as_ref().clone()));
            }
            Some(planned @ Planned::Removed) => {
                if let Some(record) = &mut self.rule_record {
                    record
                        .overlay_reads
                        .insert(rel.to_string(), snapshot_of(planned));
                }
                return Ok(None);
            }
            None => {}
        }
        let state = self.observe_file_body(rel, max_bytes)?;
        match state {
            RealState::File {
                content,
                ..
            } => {
                let markers = match &self.cache {
                    Some(cache) => match cache.files.get(rel) {
                        Some(entry) => entry.has_markers,
                        None => has_conflict_markers(&content),
                    },
                    None => has_conflict_markers(&content),
                };
                if markers {
                    self.note_unsettled(rel);
                }
                return Ok(Some(content));
            }
            RealState::Absent => return Ok(None),
            RealState::Directory => {
                let message = format!("{rel} is a directory where a file was expected");
                return Err(Diagnostic::new("path-blocked", &message).with_path(rel));
            }
            RealState::Symlink | RealState::Other => {
                let message = format!(
                    "{rel} is a symbolic link or special file; it is never followed or read"
                );
                return Err(Diagnostic::new("symlink-rejected", &message).with_path(rel));
            }
        }
    }

    /// What:
    ///  The body of `mode_of`.
    /// Why:
    ///  Planned modes answer first;
    /// otherwise the real file's mode is observed and cached.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function modeOfBody(view: View, rel: string): number | undefined
    /// ```
    pub(crate) fn mode_of_body(
        &mut self,
        rel: &str,
    ) -> Result<Option<u32>, Diagnostic> {
        if let Some(planned) = self.overlay.get(rel) {
            if let Some(record) = &mut self.rule_record {
                record
                    .overlay_reads
                    .insert(rel.to_string(), snapshot_of(planned));
            }
            match planned {
                Planned::File {
                    mode: Some(mode),
                    ..
                } => return Ok(Some(*mode)),
                Planned::Removed => return Ok(None),
                _ => {}
            }
        }
        match self.observe_file_body(rel, u64::MAX)? {
            RealState::File {
                mode,
                ..
            } => return Ok(Some(mode)),
            _ => return Ok(None),
        }
    }

    /// What:
    ///  The body of `observe_file_at_most`.
    /// Why:
    ///  A fresh observation fills the cache;
    /// a matching stamp serves the copy without reading or hashing it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function observeFileBody(view: View, rel: string, maxBytes: number): RealState
    /// ```
    pub(crate) fn observe_file_body(
        &mut self,
        rel: &str,
        max_bytes: u64,
    ) -> Result<RealState, Diagnostic> {
        if self.cache.is_none() {
            // What: A path this run already read answers from that snapshot.
            // Why: Repeating the read would cost the same open and stat work without seeing a state the snapshot did not.
            if let Some(state) = self.observed_real_files.get(rel) {
                // What: Check the caller's size bound against the cached file state.
                // Why: A later reader with a smaller bound must see the same refusal a fresh read would give.
                if let RealState::File {
                    content,
                    ..
                } = state
                    && content.len() as u64 > max_bytes
                {
                    return Err(too_large(rel, content.len() as u64, max_bytes));
                }
                // What: Record the first observation if this is somehow the first record of the path.
                // Why: Revalidation compares the first observed state even when the read came from the cache.
                if !self.files.contains_key(rel) {
                    self.files.insert(rel.to_string(), observed_of(state));
                }
                return Ok(state.clone());
            }
            let state = read_real_at_most(&self.root, rel, max_bytes)?;
            if !self.files.contains_key(rel) {
                self.files.insert(rel.to_string(), observed_of(&state));
            }
            // What: Keep the first real state this run saw for the path.
            // Why: Later reads of the same path in this run reuse the snapshot instead of touching the disk again.
            self.observed_real_files
                .insert(rel.to_string(), state.clone());
            return Ok(state);
        }
        let probe = self.probe_cached(rel);
        let cached = match &self.cache {
            Some(cache) => cache.files.get(rel).cloned(),
            None => None,
        };
        // What: A cached file whose stamp matches the probe answers without reading the disk.
        // Why: This is the saving the watch round makes for unchanged inputs and outputs.
        if let Some(entry) = cached
            && entry_complete(&entry)
            && entry_stamp_matches(probe, entry.stamp)
        {
            let stamp = match entry.stamp {
                Some(value) => DependencyStamp::Known(Some(value)),
                None => DependencyStamp::Known(None),
            };
            self.note_file_dependency(rel, stamp);
            if !self.files.contains_key(rel) {
                self.files.insert(rel.to_string(), entry.observed.clone());
            }
            return state_from_cached(rel, &entry, max_bytes);
        }
        let (state, stamp, stable) = read_real_at_most_stamped(&self.root, rel, max_bytes)?;
        let observed = observed_of(&state);
        let markers = match &state {
            RealState::File {
                content,
                ..
            } => has_conflict_markers(content),
            _ => false,
        };
        if let Some(cache) = &mut self.cache {
            if stable {
                let entry_stamp = match &state {
                    RealState::Absent => None,
                    _ => stamp,
                };
                let content = match &state {
                    RealState::File {
                        content,
                        ..
                    } => Some(content.clone()),
                    _ => None,
                };
                cache.files.insert(
                    rel.to_string(),
                    CachedFile {
                        stamp: entry_stamp,
                        observed: observed.clone(),
                        content,
                        has_markers: markers,
                    },
                );
            } else {
                cache.files.remove(rel);
            }
        }
        self.note_file_dependency(rel, stamp_dependency(stable, &state, stamp));
        if !self.files.contains_key(rel) {
            self.files.insert(rel.to_string(), observed);
        }
        return Ok(state);
    }

    /// What:
    ///  Note that a rule read a source with conflict markers.
    /// Why:
    ///  Both the round and the rule record must remember the source so a cached rule still waits for it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function noteUnsettled(view: View, rel: string): void
    /// ```
    fn note_unsettled(
        &mut self,
        rel: &str,
    ) {
        self.unsettled_sources.insert(rel.to_string());
        if let Some(record) = &mut self.rule_record {
            record.unsettled.insert(rel.to_string());
        }
    }
}
