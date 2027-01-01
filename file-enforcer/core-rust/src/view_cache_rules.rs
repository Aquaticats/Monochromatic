//! What:
//!  Rule-plan reuse and validation for the watch cache.
//! Why:
//!  A cached rule is replayed only while every dependency stamp,
//!  overlay value and listing digest still holds,
//! and a changed dependency fails the round before publishing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function dependenciesHold(view, record): boolean; function changedPathsCached(view): string[]
//! ```

/// Imports `View` from `crate::view`.
use crate::view::View;
/// Imports `Planned` from `crate::view_types`.
use crate::view_types::Planned;
/// Imports cache records and helpers.
use crate::watch_cache::{
    CachedEffect,
    CachedRule,
    DependencyStamp,
    PlannedSnapshot,
    RuleRecord,
    WatchCache,
    depends_on,
    probe_path,
    snapshot_of,
};
/// Imports `BTreeMap` from `std::collections`.
use std::collections::BTreeMap;

/// What:
///  The cached rule methods of `View`.
/// Why:
///  They decide when a rule plan may be replayed and validate the round's dependencies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // method group on View
/// ```
impl View {
    /// What:
    ///  Whether a cached rule's recorded dependencies still hold.
    /// Why:
    ///  A cached plan is replayed only when every real path,
    /// directory,
    ///  overlay value and overlay listing it used still answers the same.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function dependenciesHold(view: View, record: RuleRecord): boolean
    /// ```
    pub(crate) fn dependencies_hold(
        &mut self,
        files: &BTreeMap<String, DependencyStamp>,
        dirs: &BTreeMap<String, (DependencyStamp, String)>,
        overlay_reads: &BTreeMap<String, PlannedSnapshot>,
        overlay_lists: &BTreeMap<String, String>,
    ) -> bool {
        for (path, expected) in files {
            if self.overlay.contains_key(path) {
                return false;
            }
            let present = match &self.cache {
                Some(cache) => cache.files.contains_key(path),
                None => false,
            };
            if !present {
                return false;
            }
            if !depends_on(self.probe_cached(path), *expected) {
                return false;
            }
        }
        for (path, (expected, _digest)) in dirs {
            let present = match &self.cache {
                Some(cache) => cache.dirs.contains_key(path),
                None => false,
            };
            if !present {
                return false;
            }
            if !depends_on(self.probe_cached(path), *expected) {
                return false;
            }
        }
        for (path, expected) in overlay_reads {
            let current = self.overlay.get(path).map(snapshot_of);
            if current.as_ref() != Some(expected) {
                return false;
            }
        }
        for (rel, expected) in overlay_lists {
            if &self.overlay_list_digest(rel) != expected {
                return false;
            }
        }
        return true;
    }

    /// What:
    ///  Take the cached rule at `index` when its identity and dependencies still hold.
    /// Why:
    ///  A plan is skipped only when every path it used still has the recorded metadata.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function takeValidCachedRule(view: View, index: number, id: string, kind: string): CachedRule | undefined
    /// ```
    pub(crate) fn take_valid_cached_rule(
        &mut self,
        index: usize,
        id: &str,
        kind: &str,
    ) -> Option<CachedRule> {
        let candidate = {
            let cache = self.cache.as_mut()?;
            let slot = cache.rules.get_mut(index)?;
            slot.take()?
        };
        if candidate.id != id || candidate.kind != kind {
            return None;
        }
        if !self.dependencies_hold(
            &candidate.files,
            &candidate.dirs,
            &candidate.overlay_reads,
            &candidate.overlay_lists,
        ) {
            return None;
        }
        return Some(candidate);
    }

    /// What:
    ///  Store a rule plan and its dependencies at `index`.
    /// Why:
    ///  A later round finds it at the same rule position.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function putCachedRule(view: View, index: number, rule: CachedRule): void
    /// ```
    pub(crate) fn put_cached_rule(
        &mut self,
        index: usize,
        rule: CachedRule,
    ) {
        let Some(cache) = &mut self.cache else {
            return;
        };
        while cache.rules.len() <= index {
            cache.rules.push(None);
        }
        cache.rules[index] = Some(rule);
    }

    /// What:
    ///  Replay a cached rule's access record,
    /// conflict markers and validated input states into this round.
    /// Why:
    ///  A skipped rule must leave the same ordering,
    /// unsettled and watch-path facts as a fresh plan would.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function replay_cached_rule(view: View, index: number, record: RuleRecord): void
    /// ```
    pub(crate) fn replay_cached_rule_inputs(
        &mut self,
        index: usize,
        accesses: &[String],
        unsettled: &[String],
        files: &BTreeMap<String, DependencyStamp>,
        dirs: &BTreeMap<String, (DependencyStamp, String)>,
    ) {
        for path in accesses {
            self.accesses.push((index, path.clone()));
        }
        for path in unsettled {
            self.unsettled_sources.insert(path.clone());
        }
        for (path, (stamp, digest)) in dirs {
            self.checked_dirs
                .insert(path.clone(), (*stamp, digest.clone()));
            if !self.dirs.contains_key(path)
                && let Some(cache) = &self.cache
                && let Some(entry) = cache.dirs.get(path)
            {
                self.dirs.insert(path.clone(), entry.digest.clone());
            }
        }
        for (path, stamp) in files {
            self.checked_files.insert(path.clone(), *stamp);
            if !self.files.contains_key(path)
                && let Some(cache) = &self.cache
                && let Some(entry) = cache.files.get(path)
            {
                self.files.insert(path.clone(), entry.observed.clone());
            }
        }
    }

    /// What:
    ///  Apply one cached effect to the overlay.
    /// Why:
    ///  Replaying a cached rule must leave the overlay exactly as the fresh rule would.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function applyCachedEffect(view: View, effect: CachedEffect): void
    /// ```
    pub(crate) fn apply_cached_effect(
        &mut self,
        effect: &CachedEffect,
    ) {
        match effect {
            CachedEffect::Write {
                path,
                planned,
            } => {
                self.overlay.insert(path.clone(), planned.clone());
                self.overlay_children_dirty = true;
            }
            CachedEffect::Remove {
                path,
            } => {
                self.overlay.insert(path.clone(), Planned::Removed);
                self.overlay_children_dirty = true;
            }
            CachedEffect::SetMode {
                path,
                planned,
            } => {
                if let Some(state) = planned {
                    self.overlay.insert(path.clone(), state.clone());
                    self.overlay_children_dirty = true;
                }
            }
            CachedEffect::RemoveDirectory {
                ..
            } => {}
        }
    }

    /// What:
    ///  Re-observe the paths this round depended on,
    /// comparing metadata stamps instead of re-reading every file.
    /// Why:
    ///  A watch round must never publish from a stale copy;
    /// a changed stamp fails the round before its publish.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function changedPathsCached(view: View): string[]
    /// ```
    pub(crate) fn changed_paths_cached(&mut self) -> Vec<String> {
        self.ancestors.clear();
        self.probes.clear();
        let mut changed: Vec<String> = Vec::new();
        for (path, expected) in &self.checked_files {
            let probe = probe_path(&self.root, path, &mut self.ancestors);
            if !depends_on(probe, *expected) {
                changed.push(path.clone());
            }
        }
        for (path, (expected, _digest)) in &self.checked_dirs {
            let probe = probe_path(&self.root, path, &mut self.ancestors);
            if !depends_on(probe, *expected) {
                changed.push(format!("{path}/"));
            }
        }
        return changed;
    }
}

/// What:
///  A fresh view that starts with the watch cache of the round before.
/// Why:
///  `plan_run` can build a cached view without changing what `check` and `write` do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// View.withCache(root: string, cache: WatchCache): View
/// ```
/// What:
///  Building and taking the watch cache of `View`.
/// Why:
///  Only watch attaches a cache;
/// `check` and `write` build plain views.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // cache lifecycle methods on View
/// ```
impl View {
    /// Construct a cached view.
    pub(crate) fn new_cached(
        root: &std::path::Path,
        cache: WatchCache,
    ) -> View {
        let mut view = View::new(root);
        view.cache = Some(cache);
        return view;
    }

    /// What:
    ///  Take the updated cache back out after planning and drift.
    /// Why:
    ///  The watch connection keeps it for the next round while the view ends with this run.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// takeCache(): WatchCache
    /// ```
    pub(crate) fn take_cache(&mut self) -> Option<WatchCache> {
        return self.cache.take();
    }

    /// What:
    ///  Begin a fresh rule record for a cached round.
    /// Why:
    ///  Each cached rule stores only what it itself read.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// beginCacheRule(): void
    /// ```
    pub(crate) fn begin_cache_rule(&mut self) {
        if self.cache.is_some() {
            self.rule_record = Some(RuleRecord::default());
        }
    }

    /// What:
    ///  Finish the current rule's dependency record.
    /// Why:
    ///  A newly planned rule stores this record so a later round can reuse it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// finishRuleRecord(): RuleRecord | undefined
    /// ```
    pub(crate) fn finish_rule_record(&mut self) -> Option<RuleRecord> {
        return self.rule_record.take();
    }

    /// What:
    ///  Drop a rule's unfinished dependency record.
    /// Why:
    ///  A rule that failed has no plan to cache.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// clearRuleRecord(): void
    /// ```
    pub(crate) fn clear_rule_record(&mut self) {
        self.rule_record = None;
    }
}
