//! One lock folder for each unit (behind `service`):
//! what the sealed unit table keeps about a unit,
//! how a unit is recognized after its files changed,
//! and which other folders go once its own is written.
//!
//! A unit's name comes from its smallest size-and-time record,
//! so one changed file can rename it.
//! It is recognized by its files' lengths and times instead,
//! of which the table keeps a sample:
//! only lengths and times go in,
//! never a name.
//! Times are part of it because two units can list the same files with different times,
//! as Android's media library and folder picker do,
//! and each then needs its own locks.

/// Import the cache type this module extends.
use super::Cache;
/// Import the row type the sample and the digest are made from.
use super::Listed;
/// Import the keyed hash and its domain for the unit table.
use crate::cache_derive::{
    self,
    Key,
};

/// Import the map type of the unit table.
use std::collections::HashMap;
/// Import filesystem removal of a folder.
use std::fs;
/// Import the standard I/O types.
use std::io;

/// Files sampled from a unit:
/// eight bytes each in the table,
/// enough to tell half a folder from a third of it.
const SKETCH_LEN: usize = 64;

/// What the sealed unit table keeps for one unit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct UnitEntry {
    /// The number naming the unit's folder under `locks/`.
    /// `u64` is an unsigned 64-bit integer (not `usize`,
    /// which differs between machines).
    pub(super) dir_id: u64,
    /// Digest of the lengths and times the folder was last written from.
    /// `[u8; 16]` is exactly sixteen bytes (not a growable `Vec<u8>`).
    pub(super) digest: [u8; 16],
    /// The smallest hashes of the unit's file lengths and times,
    /// in rising order.
    /// `Vec<u64>` is a growable array.
    pub(super) sketch: Vec<u64>,
}

/// The place a test stops a renewal at,
/// as a killed process would.
#[cfg(test)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum StopAfter {
    /// The unit's folder is written,
    /// the table is not.
    Written,
    /// The table is written,
    /// the folders it no longer names are not yet removed.
    Tabled,
}

/// The sample of a unit's files.
/// `&Key` and `&[Listed]` lend the secret and the rows:
/// they are only read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sketch = (lib, view) => [...new Set(view.map((f) => hash(lib, f.size, f.mtime)))].sort().slice(0, SKETCH_LEN);
/// ```
pub(super) fn file_sketch(
    lib: &Key,
    view: &[Listed],
) -> Vec<u64> {
    // `iter().map(..).collect()` is an array `map`; `|file|` is an arrow function's parameter.
    let mut out: Vec<u64> = view
        .iter()
        .map(|file| {
            // `h` hashes the parts in order; `b"length"` is a byte string, `to_le_bytes` a number's bytes.
            let digest = cache_derive::h(&[
                cache_derive::DOMAIN_UNITS,
                lib,
                b"file",
                &file.size.to_le_bytes(),
                &file.mtime_ns.to_le_bytes(),
            ]);
            let mut first: [u8; 8] = [0_u8; 8];
            first.copy_from_slice(&digest[..8]);
            return u64::from_le_bytes(first);
        })
        .collect();
    out.sort_unstable();
    // `dedup` drops equal neighbors, which in a sorted array is every duplicate.
    out.dedup();
    out.truncate(SKETCH_LEN);
    return out;
}

/// Whether two samples are of one unit:
/// more than half of the smallest hashes of both together are in each,
/// which holds while fewer than about a third of the files changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const smallest = union(a, b).sort().slice(0, SKETCH_LEN);
/// return smallest.filter((v) => a.has(v) && b.has(v)).length * 2 > smallest.length;
/// ```
pub(super) fn same_unit(
    left: &[u64],
    right: &[u64],
) -> bool {
    if left.is_empty() || right.is_empty() {
        return false;
    }
    // Walk both sorted samples at once, as the merge step of a merge sort does.
    let mut in_left: usize = 0;
    let mut in_right: usize = 0;
    let mut seen: usize = 0;
    let mut common: usize = 0;
    while seen < SKETCH_LEN && (in_left < left.len() || in_right < right.len()) {
        // `get` answers `Some(value)` or `None` past the end, where TS answers `undefined`.
        let low = left.get(in_left).copied();
        let high = right.get(in_right).copied();
        if low == high {
            common += 1;
            in_left += 1;
            in_right += 1;
        } else if high.is_none() || low.is_some_and(|value| return value < right[in_right]) {
            in_left += 1;
        } else {
            in_right += 1;
        }
        seen += 1;
    }
    return common * 2 > seen;
}

/// Digest of everything a unit's time locks are made from:
/// each file's depth,
/// length and times,
/// in an order that does not depend on the listing's.
/// A renewal compares it,
/// so a change no caller marked still rebuilds the folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const digest = hash(lib, view.map((f) => [f.folder.length, f.size, f.mtime, f.btime]).sort());
/// ```
pub(super) fn listing_digest(
    lib: &Key,
    view: &[Listed],
) -> [u8; 16] {
    // A tuple per file; tuples sort field by field.
    let mut rows: Vec<(usize, u64, i128, Option<i128>)> = view
        .iter()
        .map(|file| return (file.folder.len(), file.size, file.mtime_ns, file.btime_ns))
        .collect();
    rows.sort_unstable();
    let mut material: Vec<u8> = Vec::with_capacity(rows.len() * 48);
    for (depth, size, mtime_ns, btime_ns) in rows {
        material.extend_from_slice(&(depth as u64).to_le_bytes());
        material.extend_from_slice(&size.to_le_bytes());
        material.extend_from_slice(&mtime_ns.to_le_bytes());
        // `unwrap_or` is TS `??`: an unknown creation time counts as zero.
        material.extend_from_slice(&btime_ns.unwrap_or(0).to_le_bytes());
    }
    let derived = cache_derive::h(&[cache_derive::DOMAIN_UNITS, lib, b"listing", &material]);
    let mut out: [u8; 16] = [0_u8; 16];
    out.copy_from_slice(&derived[..16]);
    return out;
}

/// Looking into and removing lock folders.
impl Cache {
    /// Remove every folder under `locks/` that no entry of `units` names:
    /// those of a unit's earlier names,
    /// and those a stopped renewal left before it wrote the table.
    /// Called only once `units` is on the disk.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// removeUnnamedFolders(units: Map<Key, UnitEntry>): void
    /// ```
    pub(super) fn remove_unnamed_folders(
        &mut self,
        units: &HashMap<[u8; 16], UnitEntry>,
    ) {
        for dir_id in self.lock_dirs() {
            // `any` is TS `some`.
            if !units.values().any(|entry| return entry.dir_id == dir_id) {
                self.remove_lock_dir(dir_id);
            }
        }
    }

    /// Remove the folder `dir_id`.
    /// A failure is logged and keeps the folder for a later renewal:
    /// the unit's own locks are written already.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// removeLockDir(dirId: bigint): void
    /// ```
    fn remove_lock_dir(
        &mut self,
        dir_id: u64,
    ) {
        // The open store is forgotten first, so nothing reads a removed folder.
        self.lock_stores.remove(&dir_id);
        // `{dir_id:016x}` writes the number as sixteen hex digits.
        let path = self.root.join("locks").join(format!("{dir_id:016x}"));
        let removed: io::Result<()> = fs::remove_dir_all(&path);
        match removed {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => {
                tracing::warn!(%error, dir_id, "an old lock folder could not be removed");
            }
        }
    }
}
