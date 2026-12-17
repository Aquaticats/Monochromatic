//! What:
//!  Shared helpers for the cached read and list bodies of `View`.
//! Why:
//!  Entry completion,
//!  state rebuilding and overlay listing digests are used by the read,
//! list and rule-reuse modules,
//!  so they live in one small module.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function entryComplete(entry); function stateFromCached(rel, entry, maxBytes); function overlayListDigest(overlay, rel)
//! ```

/// Imports `Diagnostic` from `crate::diagnostic`.
use crate::diagnostic::Diagnostic;
/// Imports `EntryKind`,
/// `RealState`,
/// `sha256_hex` from `crate::real_fs`.
use crate::real_fs::{
    EntryKind,
    RealState,
    sha256_hex,
    too_large,
};
/// Imports `Stamp` from `crate::real_fs_stamp`.
use crate::real_fs_stamp::Stamp;
/// Imports `Observed`,
/// `Planned`,
/// `observed_of` from `crate::view_types`.
use crate::view_types::{
    Observed,
    Planned,
};
/// Imports the cache records and helpers.
use crate::watch_cache::{
    CachedFile,
    DependencyStamp,
};
/// Imports `BTreeMap` from `std::collections`.
use std::collections::BTreeMap;

/// What:
///  Whether a cached entry carries the fields its observed kind needs.
/// Why:
///  An incomplete entry is treated as missing so the path is read again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function entryComplete(entry: CachedFile): boolean
/// ```
pub(crate) fn entry_complete(entry: &CachedFile) -> bool {
    match (&entry.observed, &entry.content) {
        (Observed::File {
            ..
        }, Some(_)) => return true,
        (Observed::Absent, None) => return true,
        (Observed::NotAFile(_), None) => return true,
        _ => return false,
    }
}

/// What:
///  Rebuild the real state a cached entry describes.
/// Why:
///  Serving cached bytes still lets rules see the same `RealState` they saw on the first read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stateFromCached(rel: string, entry: CachedFile, maxBytes: number): RealState
/// ```
pub(crate) fn state_from_cached(
    rel: &str,
    entry: &CachedFile,
    max_bytes: u64,
) -> Result<RealState, Diagnostic> {
    match &entry.observed {
        Observed::Absent => return Ok(RealState::Absent),
        Observed::File {
            mode,
            ..
        } => {
            let Some(content) = &entry.content else {
                return Ok(RealState::Absent);
            };
            if content.len() as u64 > max_bytes {
                return Err(too_large(rel, content.len() as u64, max_bytes));
            }
            return Ok(RealState::File {
                content: content.clone(),
                mode: *mode,
            });
        }
        Observed::NotAFile(kind) => {
            if kind == "directory" {
                return Ok(RealState::Directory);
            }
            if kind == "symlink" {
                return Ok(RealState::Symlink);
            }
            return Ok(RealState::Other);
        }
    }
}

/// What:
///  The dependency stamp for a stable read of `state` at `stamp`.
/// Why:
///  A cache validation compares this against the path's next probe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stampDependency(stable: boolean, state: RealState, stamp?: Stamp): DependencyStamp
/// ```
pub(crate) fn stamp_dependency(
    stable: bool,
    state: &RealState,
    stamp: Option<Stamp>,
) -> DependencyStamp {
    if !stable {
        return DependencyStamp::Broken;
    }
    if matches!(state, RealState::Absent) {
        return DependencyStamp::Known(None);
    }
    match stamp {
        Some(value) => return DependencyStamp::Known(Some(value)),
        None => return DependencyStamp::Broken,
    }
}

/// What:
///  The digest of what the overlay contributes to one directory listing.
/// Why:
///  A cached listing is reused only while the planned files that change it stay the same.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function overlayListDigest(view: View, rel: string): string
/// ```
pub(crate) fn overlay_list_digest(
    overlay: &BTreeMap<String, Planned>,
    rel: &str,
) -> String {
    let prefix = if rel.is_empty() {
        String::new()
    } else {
        format!("{rel}/")
    };
    let mut changes: BTreeMap<String, Option<EntryKind>> = BTreeMap::new();
    for (path, planned) in overlay {
        let Some(rest) = path.strip_prefix(&prefix) else {
            continue;
        };
        let (name, deeper) = match rest.split_once('/') {
            Some((head, _)) => (head, true),
            None => (rest, false),
        };
        if deeper {
            if matches!(planned, Planned::File {
                ..
            }) {
                changes.insert(name.to_string(), Some(EntryKind::Directory));
            }
        } else if matches!(planned, Planned::Removed) {
            changes.insert(name.to_string(), None);
        } else {
            changes.insert(name.to_string(), Some(EntryKind::File));
        }
    }
    let mut input = String::new();
    for (name, kind) in changes {
        input.push_str(&name);
        input.push('\0');
        match kind {
            Some(value) => input.push_str(&format!("{value:?}")),
            None => input.push_str("removed"),
        }
        input.push('\n');
    }
    return sha256_hex(input.as_bytes());
}
