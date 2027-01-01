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
/// `sha256_hex`,
/// `too_large` from `crate::real_fs`.
use crate::real_fs::{
    EntryKind,
    RealState,
    sha256_hex,
    too_large,
};
/// Imports `Stamp` from `crate::real_fs_stamp`.
use crate::real_fs_stamp::Stamp;
/// Imports `View` from `crate::view`.
use crate::view::View;
/// Imports `Observed`,
/// `Planned` from `crate::view_types`.
use crate::view_types::{
    Observed,
    Planned,
};
/// Imports cache records.
use crate::watch_cache::{
    CachedFile,
    DependencyStamp,
};
/// Imports `BTreeMap` from `std::collections`.
use std::collections::BTreeMap;
/// Imports `OnceLock` from `std::sync`,
/// so the empty digest is hashed once per process.
use std::sync::OnceLock;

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
        (
            Observed::File {
                ..
            },
            Some(_),
        ) => return true,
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
///  The digest of an empty overlay contribution.
/// Why:
///  Most listed directories have no overlay change;
/// hashing the empty string once avoids repeating that work for every rule and directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function emptyOverlayDigest(): string
/// ```
fn empty_overlay_digest() -> &'static str {
    /// The SHA-256 of the empty string,
    /// computed on first use.
    static EMPTY: OnceLock<String> = OnceLock::new();
    return EMPTY.get_or_init(sha256_hex_empty);
}

/// What:
///  The SHA-256 of no bytes.
/// Why:
///  `OnceLock` takes a named function path so the closure rule stays quiet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sha256HexEmpty(): string { return sha256Hex(new Uint8Array()); }
/// ```
fn sha256_hex_empty() -> String {
    return sha256_hex(b"");
}

/// What:
///  The digest of what the overlay contributes to one directory listing.
/// Why:
///  A cached listing is reused only while the planned files that change it stay the same;
/// this method serves many directories without scanning the whole overlay for each.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function overlayListDigest(view: View, rel: string): string
/// ```
impl View {
    /// Rebuild the overlay's contribution map when the overlay changed.
    fn rebuild_overlay_children(&mut self) {
        if !self.overlay_children_dirty {
            return;
        }
        let mut built: BTreeMap<String, BTreeMap<String, Option<EntryKind>>> = BTreeMap::new();
        for (path, planned) in &self.overlay {
            let segments: Vec<&str> = path.split('/').collect();
            match planned {
                Planned::File {
                    ..
                } => {
                    for index in 0..segments.len() {
                        let directory = if index == 0 {
                            String::new()
                        } else {
                            segments[..index].join("/")
                        };
                        let kind = if index + 1 == segments.len() {
                            Some(EntryKind::File)
                        } else {
                            Some(EntryKind::Directory)
                        };
                        built
                            .entry(directory)
                            .or_default()
                            .insert(segments[index].to_string(), kind);
                    }
                }
                Planned::Removed => {
                    if let Some((parent, child)) = path.rsplit_once('/') {
                        built
                            .entry(parent.to_string())
                            .or_default()
                            .insert(child.to_string(), None);
                    } else {
                        built
                            .entry(String::new())
                            .or_default()
                            .insert(path.clone(), None);
                    }
                }
            }
        }
        self.overlay_children = built;
        self.overlay_children_dirty = false;
    }

    /// The overlay contribution digest for one directory.
    pub(crate) fn overlay_list_digest(
        &mut self,
        rel: &str,
    ) -> String {
        self.rebuild_overlay_children();
        let Some(changes) = self.overlay_children.get(rel) else {
            return empty_overlay_digest().to_string();
        };
        let mut input = String::new();
        for (name, kind) in changes {
            input.push_str(name);
            input.push('\0');
            match kind {
                Some(value) => input.push_str(&format!("{value:?}")),
                None => input.push_str("removed"),
            }
            input.push('\n');
        }
        return sha256_hex(input.as_bytes());
    }
}
