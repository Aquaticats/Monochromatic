//! What:
//!  The cached directory listing body of `View`.
//! Why:
//!  A watch round reuses an unchanged listing while a new entry still appears when the directory stamp changes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function listBody(view, rel): [string, EntryKind][]
//! ```

/// Imports `Diagnostic` from `crate::diagnostic`.
use crate::diagnostic::Diagnostic;
/// Imports `EntryKind`,
/// `list_real`,
/// `sha256_hex` from `crate::real_fs`.
use crate::real_fs::{
    EntryKind,
    list_real,
    sha256_hex,
};
/// Imports `list_real_stamped` from `crate::real_fs_stamp`.
use crate::real_fs_stamp::list_real_stamped;
/// Imports `View` from `crate::view`.
use crate::view::View;
/// Imports `Planned` from `crate::view_types`.
use crate::view_types::Planned;
/// Imports cache records and helpers.
use crate::watch_cache::{
    CachedDir,
    DependencyStamp,
    entry_stamp_matches,
};
/// Imports `BTreeMap` from `std::collections`.
use std::collections::BTreeMap;

/// What:
///  The cached list methods of `View`.
/// Why:
///  A watch round reuses an unchanged listing while a new entry still appears.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // method group on View
/// ```
impl View {
    /// What:
    ///  The body of `list`.
    /// Why:
    ///  A cached directory listing answers from its stamp;
    /// a fresh listing is cached and its digest recorded for revalidation.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function listBody(view: View, rel: string): [string, EntryKind][]
    /// ```
    pub(crate) fn list_body(
        &mut self,
        rel: &str,
    ) -> Result<Vec<(String, EntryKind)>, Diagnostic> {
        let (real, digest, depstamp) = if self.cache.is_none() {
            // What: A directory this run already listed answers from that snapshot.
            // Why: Repeating the listing would cost one readdir and an lstat per entry for every rule that lists it again.
            if let Some((entries, entry_digest)) = self.listed_real_directories.get(rel) {
                (
                    entries.clone(),
                    entry_digest.clone(),
                    DependencyStamp::Known(None),
                )
            } else {
                let real = list_real(&self.root, rel)?;
                let mut input = String::new();
                for (name, kind) in &real {
                    input.push_str(&format!("{name}\0{kind:?}\n"));
                }
                let digest = sha256_hex(input.as_bytes());
                // What: Keep the first real listing and digest this run saw for the directory.
                // Why: Later listings in this run reuse the snapshot instead of reading the directory again.
                self.listed_real_directories
                    .insert(rel.to_string(), (real.clone(), digest.clone()));
                (real, digest, DependencyStamp::Known(None))
            }
        } else {
            let probe = self.probe_cached(rel);
            let cached = match &self.cache {
                Some(cache) => cache.dirs.get(rel).cloned(),
                None => None,
            };
            if let Some(entry) = cached {
                if entry_stamp_matches(probe, entry.stamp) {
                    let depstamp = match entry.stamp {
                        Some(value) => DependencyStamp::Known(Some(value)),
                        None => DependencyStamp::Known(None),
                    };
                    (entry.entries, entry.digest, depstamp)
                } else {
                    self.fresh_list(rel)?
                }
            } else {
                self.fresh_list(rel)?
            }
        };
        if let Some(cache) = &self.cache
            && let Some(entry) = cache.dirs.get(rel)
        {
            self.checked_dirs
                .insert(rel.to_string(), (depstamp, entry.digest.clone()));
        }
        if let Some(record) = &mut self.rule_record {
            record
                .dirs
                .insert(rel.to_string(), (depstamp, digest.clone()));
        }
        if !self.dirs.contains_key(rel) {
            self.dirs.insert(rel.to_string(), digest);
        }
        let mut merged: BTreeMap<String, EntryKind> = BTreeMap::new();
        for (name, kind) in real {
            merged.insert(name, kind);
        }
        let prefix = if rel.is_empty() {
            String::new()
        } else {
            format!("{rel}/")
        };
        // What:     `self.overlay.range(prefix.clone()..)` walks the planned effects in key order,
        //           starting at the first key that is not smaller than `prefix`.
        //           `x..` is a range with a start and no end, and `.clone()` hands it its own copy of the text.
        // Why:      The keys under one folder stand next to each other in that order,
        //           so a listing looks at its own folder's effects and one more.
        //           Looking at every planned effect for every folder made the time of a run grow
        //           with folders times planned effects (`tests/time_grows_linearly.rs`).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const [path, planned] of overlay.entriesFrom(prefix)) {
        // ```
        for (path, planned) in self.overlay.range(prefix.clone()..) {
            // The first key outside the folder ends the walk.
            let Some(rest) = path.strip_prefix(&prefix) else {
                break;
            };
            let (name, deeper) = match rest.split_once('/') {
                Some((head, _)) => (head, true),
                None => (rest, false),
            };
            if deeper {
                if matches!(planned, Planned::File { .. }) {
                    merged.insert(name.to_string(), EntryKind::Directory);
                }
            } else if matches!(planned, Planned::Removed) {
                merged.remove(name);
            } else {
                merged.insert(name.to_string(), EntryKind::File);
            }
        }
        if self.rule_record.is_some() {
            let overlay_digest = self.overlay_list_digest(rel);
            if let Some(record) = &mut self.rule_record {
                record.overlay_lists.insert(rel.to_string(), overlay_digest);
            }
        }
        return Ok(merged.into_iter().collect());
    }

    /// What:
    ///  List a directory from disk and store the result in the cache when it stayed stable.
    /// Why:
    ///  The fresh branch of `list_body` keeps caching and stamping in one place.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// freshList(rel: string): [Entry[], string, DependencyStamp]
    /// ```
    fn fresh_list(
        &mut self,
        rel: &str,
    ) -> Result<(Vec<(String, EntryKind)>, String, DependencyStamp), Diagnostic> {
        let (entries, stamp, stable) = list_real_stamped(&self.root, rel)?;
        let mut input = String::new();
        for (name, kind) in &entries {
            input.push_str(&format!("{name}\0{kind:?}\n"));
        }
        let digest = sha256_hex(input.as_bytes());
        if let Some(cache) = &mut self.cache {
            if stable {
                cache.dirs.insert(
                    rel.to_string(),
                    CachedDir {
                        stamp,
                        entries: entries.clone(),
                        digest: digest.clone(),
                    },
                );
            } else {
                cache.dirs.remove(rel);
            }
        }
        let depstamp = if !stable {
            DependencyStamp::Broken
        } else {
            match stamp {
                Some(value) => DependencyStamp::Known(Some(value)),
                None => DependencyStamp::Known(None),
            }
        };
        return Ok((entries, digest, depstamp));
    }
}
