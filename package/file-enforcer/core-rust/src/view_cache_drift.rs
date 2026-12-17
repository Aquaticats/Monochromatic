//! What:
//!  Cached drift observations for `View`.
//! Why:
//!  Drift checks every planned output each round;
//! most are clean and need only their cached stamp,
//!  digest and mode.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function observeForDrift(view, rel): Observed; function driftActualBytes(view, rel): Uint8Array | undefined
//! ```

/// Imports `Diagnostic` from `crate::diagnostic`.
use crate::diagnostic::Diagnostic;
/// Imports `has_conflict_markers` from `crate::conflict_markers`.
use crate::conflict_markers::has_conflict_markers;
/// Imports `RealState`,
/// `read_real_at_most` from `crate::real_fs`.
use crate::real_fs::{
    RealState,
    read_real_at_most,
};
/// Imports `read_real_at_most_stamped` from `crate::real_fs_stamp`.
use crate::real_fs_stamp::read_real_at_most_stamped;
/// Imports `View` from `crate::view`.
use crate::view::View;
/// Imports `Observed`,
/// `observed_of` from `crate::view_types`.
use crate::view_types::{
    Observed,
    observed_of,
};
/// Imports `entry_complete` from `crate::view_cache`.
use crate::view_cache::{
    entry_complete,
    stamp_dependency,
};
/// Imports `CachedFile`,
/// `DependencyStamp`,
/// `entry_stamp_matches` from `crate::watch_cache`.
use crate::watch_cache::{
    CachedFile,
    DependencyStamp,
    entry_stamp_matches,
};

/// What:
///  The cached drift methods of `View`.
/// Why:
///  Keeping them together makes the "never publish from a stale copy" checks easy to inspect.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // method group on View
/// ```
impl View {

    /// What:
    ///  Observe a path for drift comparison without cloning a cached file's bytes.
    /// Why:
    ///  Drift checks every planned output each round;
    /// most are clean and need only their digest and mode.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function observeForDrift(view: View, rel: string): Observed
    /// ```
    pub(crate) fn observe_for_drift(
        &mut self,
        rel: &str,
    ) -> Result<Observed, Diagnostic> {
        let probe = self.probe_cached(rel);
        let cached = match &self.cache {
            Some(cache) => cache.files.get(rel).cloned(),
            None => None,
        };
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
            return Ok(entry.observed);
        }
        let (state, stamp, stable) = read_real_at_most_stamped(&self.root, rel, u64::MAX)?;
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
            self.files.insert(rel.to_string(), observed.clone());
        }
        return Ok(observed);
    }

    /// What:
    ///  The bytes a drifted output currently holds,
    /// reading the disk only when the cached copy does not cover it.
    /// Why:
    ///  Drift events name the actual bytes only for paths that differ.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function driftActualBytes(view: View, rel: string): Uint8Array | undefined
    /// ```
    pub(crate) fn drift_actual_bytes(
        &mut self,
        rel: &str,
    ) -> Result<Option<Vec<u8>>, Diagnostic> {
        if let Some(cache) = &self.cache
            && let Some(entry) = cache.files.get(rel)
        {
            return Ok(entry.content.clone());
        }
        match read_real_at_most(&self.root, rel, u64::MAX)? {
            RealState::File {
                content,
                ..
            } => return Ok(Some(content)),
            _ => return Ok(None),
        }
    }
}
