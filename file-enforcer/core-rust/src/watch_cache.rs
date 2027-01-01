//! What:
//!  The copies and rule plans one watch keeps from the round before,
//! and the checks that say a copy still holds.
//! Why:
//!  A round after one change should cost what that change needs;
//! a copy is reused only while every real path and directory it came from still answers the same metadata identity.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type WatchCache = { configPath?: string; configDigest?: string; rules: (CachedRule | undefined)[]; files: Map<string, CachedFile>; dirs: Map<string, CachedDir> };
//! ```

/// Imports `Diagnostic` from `crate::diagnostic`.
use crate::diagnostic::Diagnostic;
/// Imports `EntryKind` from `crate::real_fs`.
use crate::real_fs::EntryKind;
/// Imports `Stamp` from `crate::real_fs_stamp`.
use crate::real_fs_stamp::Stamp;
/// Imports `Observed`,
/// `Planned` from `crate::view_types`.
use crate::view_types::{
    Observed,
    Planned,
};
/// Imports `BTreeMap`,
/// `BTreeSet` from `std::collections`.
///  `BTreeMap` is a key-sorted map (TS:
/// `Map`).
use std::collections::{
    BTreeMap,
    BTreeSet,
};
/// Imports `fs` from `std`.
use std::fs;
/// Imports `Path` from `std::path`.
use std::path::Path;
/// Imports `PathBuf` from `std::path`.
use std::path::PathBuf;

/// What:
///  The metadata answer for one path a cached copy depends on.
/// Why:
///  A missing path,
/// a present path with its stamp and a path that cannot be read are different answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProbeOutcome = { kind: 'missing' } | { kind: 'present'; stamp: Stamp } | { kind: 'broken' };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ProbeOutcome {
    /// No entry at the path or an ancestor is missing.
    Missing,
    /// The path exists with this metadata identity.
    Present(
        /// The metadata stamp observed.
        Stamp,
    ),
    /// An ancestor is a link or not a directory,
    /// or the path could not be inspected.
    Broken,
}

/// What:
///  The stamp a cached rule recorded for one dependency.
/// Why:
///  A dependency seen through a broken chain is never satisfied again until the rule replans.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DependencyStamp = { kind: 'known'; stamp?: Stamp } | { kind: 'broken' };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum DependencyStamp {
    /// Absence when the stamp is `None`,
    /// or presence with this stamp.
    Known(
        /// The recorded stamp,
        /// or `None` for absence.
        Option<Stamp>,
    ),
    /// The path was broken when the rule planned;
    /// the rule replans next time.
    Broken,
}

/// What:
///  How one ancestor directory answered the last probe of this round.
/// Why:
///  Checking each ancestor once per round keeps many file probes in one directory from repeating stats.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AncestorOutcome = 'directory' | 'missing' | 'broken';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum AncestorOutcome {
    /// A real directory.
    Directory,
    /// Missing,
    /// so every path below it is absent.
    Missing,
    /// A link or a non-directory,
    /// or unreadable.
    Broken,
}

/// What:
///  One file or directory entry a watch round keeps from the round before.
/// Why:
///  A later round serves its bytes or entries without a read when the stamp still matches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CachedFile = { stamp?: Stamp; observed: Observed; content?: Uint8Array; hasMarkers: boolean };
/// ```
#[derive(Clone, Debug)]
pub(crate) struct CachedFile {
    /// `None` for an absent path,
    /// otherwise the metadata identity the copy was read at.
    pub stamp: Option<Stamp>,
    /// The compact state revalidation and drift compare.
    pub observed: Observed,
    /// File bytes for a regular file,
    /// `None` for absent,
    /// directory,
    /// link or special file.
    pub content: Option<Vec<u8>>,
    /// Whether the bytes hold unresolved Git conflict markers.
    pub has_markers: bool,
}

/// What:
///  One directory listing a watch round keeps from the round before.
/// Why:
///  A listing is reused while the directory's stamp matches,
/// so a glob does not list the same directories each round.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CachedDir = { stamp?: Stamp; entries: [string, EntryKind][]; digest: string };
/// ```
#[derive(Clone, Debug)]
pub(crate) struct CachedDir {
    /// `None` for an absent directory,
    /// otherwise the metadata identity the listing was read at.
    pub stamp: Option<Stamp>,
    /// Entries in sorted name order.
    pub entries: Vec<(String, EntryKind)>,
    /// SHA-256 of the entries as `View::dirs` records it.
    pub digest: String,
}

/// What:
///  One planned effect a cached rule replays into the overlay.
/// Why:
///  The effect carries the planned state and the digest so replay copies no file bytes into hash work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CachedEffect = { kind: 'write'; path: string; planned: Planned } | { kind: 'remove'; path: string } | { kind: 'set-mode'; path: string; planned?: Planned } | { kind: 'remove-directory'; path: string };
/// ```
#[derive(Clone, Debug)]
pub(crate) enum CachedEffect {
    /// A file write.
    Write {
        /// Repo-relative path.
        path: String,
        /// The planned file state.
        planned: Planned,
    },
    /// A file removal.
    Remove {
        /// Repo-relative path.
        path: String,
    },
    /// A mode change that found the file.
    SetMode {
        /// Repo-relative path.
        path: String,
        /// The planned state,
        /// or `None` when the file was absent and the change did nothing.
        planned: Option<Planned>,
    },
    /// A directory removal.
    RemoveDirectory {
        /// Repo-relative path.
        path: String,
    },
}

/// What:
///  What one rule read from the overlay at its planning time.
/// Why:
///  Reading a later rule's changed output means the cached plan is stale when that output changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlannedSnapshot = { kind: 'file'; digest: string; mode?: number } | { kind: 'removed' };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum PlannedSnapshot {
    /// A planned file with its digest and mode.
    File {
        /// SHA-256 of the content.
        digest: String,
        /// Planned mode,
        /// when set.
        mode: Option<u32>,
    },
    /// A planned removal.
    Removed,
}

/// What:
///  The compact form of a `Planned` value for dependency comparison.
/// Why:
///  Comparing digests and modes avoids keeping or comparing whole file contents.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function snapshotOf(planned: Planned): PlannedSnapshot
/// ```
pub(crate) fn snapshot_of(planned: &Planned) -> PlannedSnapshot {
    match planned {
        Planned::File {
            digest,
            mode,
            ..
        } => {
            return PlannedSnapshot::File {
                digest: digest.clone(),
                mode: *mode,
            };
        }
        Planned::Removed => return PlannedSnapshot::Removed,
    }
}

/// What:
///  What one rule depended on while it planned.
/// Why:
///  A cached rule is reused only when every real path,
/// listed directory and overlay value it depended on still holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RuleRecord = { files: Map<string, DependencyStamp>; dirs: Map<string, [DependencyStamp, string]>; overlayReads: Map<string, PlannedSnapshot>; overlayLists: Map<string, string>; unsettled: Set<string>; accesses: string[] };
/// ```
#[derive(Debug, Default)]
pub(crate) struct RuleRecord {
    /// Real file paths observed while the rule planned.
    pub files: BTreeMap<String, DependencyStamp>,
    /// Real directories listed while the rule planned,
    /// with the listing digest the view recorded.
    pub dirs: BTreeMap<String, (DependencyStamp, String)>,
    /// Overlay paths read through `read_bytes` or `mode_of`.
    pub overlay_reads: BTreeMap<String, PlannedSnapshot>,
    /// Overlay contribution digest of each directory the rule listed.
    pub overlay_lists: BTreeMap<String, String>,
    /// Sources with conflict markers the rule read.
    pub unsettled: BTreeSet<String>,
    /// Access log entries of this rule,
    /// in order.
    pub accesses: Vec<String>,
}

/// What:
///  One rule's cached plan and its dependencies.
/// Why:
///  Reusing it replays effects and access records without calling the rule again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CachedRule = { id: string; kind: string; outputs: string[]; effects: CachedEffect[]; warnings: Diagnostic[]; errors: Diagnostic[]; files: Map<string, DependencyStamp>; dirs: Map<string, [DependencyStamp, string]>; overlayReads: Map<string, PlannedSnapshot>; overlayLists: Map<string, string>; unsettled: string[]; accesses: string[] };
/// ```
#[derive(Debug)]
pub(crate) struct CachedRule {
    /// Rule id.
    pub id: String,
    /// Rule kind.
    pub kind: String,
    /// Paths the rule declared it owns,
    /// kept so a replayed round still answers `outputs` for untouched paths.
    pub outputs: Vec<String>,
    /// Effects to replay into the overlay.
    pub effects: Vec<CachedEffect>,
    /// Warnings the rule returned.
    pub warnings: Vec<Diagnostic>,
    /// Findings the rule returned in its plan.
    pub errors: Vec<Diagnostic>,
    /// Real file dependencies.
    pub files: BTreeMap<String, DependencyStamp>,
    /// Real directory dependencies.
    pub dirs: BTreeMap<String, (DependencyStamp, String)>,
    /// Overlay value dependencies.
    pub overlay_reads: BTreeMap<String, PlannedSnapshot>,
    /// Overlay listing dependencies.
    pub overlay_lists: BTreeMap<String, String>,
    /// Sources with conflict markers the rule read.
    pub unsettled: Vec<String>,
    /// Access log entries of this rule,
    /// in order.
    pub accesses: Vec<String>,
}

/// What:
///  The persistent state one watch connection keeps between rounds.
/// Why:
///  A watch caches copies and rule plans between rounds;
///  a client request shares this cache only while a watch is attached,
///  and an uncached run builds a fresh view that reads each path once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class WatchCache { configPath?: string; configDigest?: string; rules: (CachedRule | undefined)[] = []; files = new Map(); dirs = new Map(); }
/// ```
#[derive(Debug, Default)]
pub(crate) struct WatchCache {
    /// Config path the cached rules were built for.
    pub config_path: Option<PathBuf>,
    /// SHA-256 of the config bytes the cached rules were built from.
    pub config_digest: Option<String>,
    /// Cached rule per rule index.
    pub rules: Vec<Option<CachedRule>>,
    /// Cached file states keyed by repo-relative path.
    pub files: BTreeMap<String, CachedFile>,
    /// Cached directory listings keyed by repo-relative path.
    pub dirs: BTreeMap<String, CachedDir>,
}

/// What:
///  Operations on the watch cache.
/// Why:
///  One place owns when copies stay and when they are dropped.
impl WatchCache {
    /// What:
    ///  Drop every cached copy and rule,
    /// so the next round reads everything as a fresh run does.
    /// Why:
    ///  A lost event or a replaced watched folder means no cached fact can be trusted.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// clearAll(): void { this.rules = []; this.files.clear(); this.dirs.clear(); this.configDigest = undefined; }
    /// ```
    pub fn clear_all(&mut self) {
        self.rules.clear();
        self.files.clear();
        self.dirs.clear();
        self.config_path = None;
        self.config_digest = None;
    }

    /// What:
    ///  Drop only the rule plans and the config identity,
    /// keeping file and directory copies.
    /// Why:
    ///  A changed config needs every rule replanned,
    /// while unchanged files can still be served from their stamps.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// clearRules(): void { this.rules = []; this.configPath = undefined; this.configDigest = undefined; }
    /// ```
    pub fn clear_rules(&mut self) {
        self.rules.clear();
        self.config_path = None;
        self.config_digest = None;
    }

    /// What:
    ///  Drop cached copies and directory listings that a changed path may have invalidated.
    /// Why:
    ///  A watch event names a path whose metadata stamp can still match a same-tick write,
    /// so the changed path and its parent listing are read fresh before a cached rule replays.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// invalidatePaths(changed: Set<string>): void {
    ///   for (const path of changed) {
    ///     this.files.delete(path);
    ///     this.dirs.delete(path);
    ///     const parent = path.includes('/') ? path.slice(0, path.lastIndexOf('/')) : '';
    ///     this.dirs.delete(parent);
    ///   }
    /// }
    /// ```
    pub fn invalidate_paths(
        &mut self,
        changed: &BTreeSet<String>,
    ) {
        for path in changed {
            self.files.remove(path);
            self.dirs.remove(path);
            let parent = match path.rsplit_once('/') {
                Some((head, _)) => head,
                None => "",
            };
            self.dirs.remove(parent);
        }
    }

    /// What:
    ///  Make room for exactly `len` rule slots.
    /// Why:
    ///  A config with fewer or more rules must line up with indices.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// prepare_rules(len: number): void { this.rules.length = len; }
    /// ```
    pub fn prepare_rules(
        &mut self,
        len: usize,
    ) {
        while self.rules.len() < len {
            self.rules.push(None);
        }
        self.rules.truncate(len);
    }
}

/// What:
///  Inspect one path's metadata without following a link in the final component or through a link ancestor.
/// Why:
///  A cached copy stays valid only while its own stamp and every ancestor directory still hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function probePath(root: string, rel: string, ancestors: Map<string, AncestorOutcome>): ProbeOutcome
/// ```
pub(crate) fn probe_path(
    root: &Path,
    rel: &str,
    ancestors: &mut BTreeMap<String, AncestorOutcome>,
) -> ProbeOutcome {
    if rel.is_empty() {
        return probe_single(root);
    }
    let segments: Vec<&str> = rel.split('/').collect();
    let mut prefix = String::new();
    for (index, segment) in segments.iter().enumerate() {
        if index > 0 {
            prefix.push('/');
        }
        prefix.push_str(segment);
        if index + 1 == segments.len() {
            break;
        }
        let outcome = match ancestors.get(&prefix) {
            Some(value) => *value,
            None => {
                let inspected = match fs::symlink_metadata(root.join(&prefix)) {
                    Ok(metadata) => {
                        if metadata.file_type().is_dir() {
                            AncestorOutcome::Directory
                        } else {
                            AncestorOutcome::Broken
                        }
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                        AncestorOutcome::Missing
                    }
                    Err(_) => AncestorOutcome::Broken,
                };
                ancestors.insert(prefix.clone(), inspected);
                inspected
            }
        };
        match outcome {
            AncestorOutcome::Directory => {}
            AncestorOutcome::Missing => return ProbeOutcome::Missing,
            AncestorOutcome::Broken => return ProbeOutcome::Broken,
        }
    }
    return probe_single(&root.join(rel));
}

/// What:
///  Inspect one path's own metadata and convert it to a probe answer.
/// Why:
///  A separate function keeps the ancestor walk and the final stat in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function probeSingle(path: string): ProbeOutcome
/// ```
fn probe_single(path: &Path) -> ProbeOutcome {
    match fs::symlink_metadata(path) {
        Ok(metadata) => {
            return ProbeOutcome::Present(crate::real_fs_stamp::stamp_of(&metadata));
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return ProbeOutcome::Missing;
        }
        Err(_) => return ProbeOutcome::Broken,
    }
}

/// What:
///  Whether a probe satisfies a recorded dependency stamp.
/// Why:
///  A missing path matches `Known(None)` and a present stamp matches exactly;
/// `Broken` never satisfies a cached dependency.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function depends_on(probe: ProbeOutcome, expected: DependencyStamp): boolean
/// ```
pub(crate) fn depends_on(
    probe: ProbeOutcome,
    expected: DependencyStamp,
) -> bool {
    match expected {
        DependencyStamp::Broken => return false,
        DependencyStamp::Known(None) => return probe == ProbeOutcome::Missing,
        DependencyStamp::Known(Some(wanted)) => {
            return probe == ProbeOutcome::Present(wanted);
        }
    }
}

/// What:
///  Whether a cached entry's stamp matches a probe.
/// Why:
///  Serving cached bytes requires the entry itself to have been read at the probed identity.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function entry_stamp_matches(probe: ProbeOutcome, stamp?: Stamp): boolean
/// ```
pub(crate) fn entry_stamp_matches(
    probe: ProbeOutcome,
    stamp: Option<Stamp>,
) -> bool {
    match (probe, stamp) {
        (ProbeOutcome::Missing, None) => return true,
        (ProbeOutcome::Present(found), Some(wanted)) => return found == wanted,
        _ => return false,
    }
}
