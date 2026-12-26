//! What:
//!     What ZFS says about the memory it keeps read data in,
//!     which it calls the ARC.
//! Why:
//!     The file is a table of names and numbers that no crate reads for us.
//!     It exists only while the ZFS module is loaded.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type ZfsCache = { size: bigint; target: bigint; limit: bigint; hits: bigint; misses: bigint };
//! export function zfsCache(folders: KernelFolders): ZfsCache | undefined;
//! ```

/// Where the kernel's files are,
/// and the reader of a small file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type KernelFolders, textIn } from './folders_of_the_kernel.ts';
/// ```
use crate::folders_of_the_kernel::{
    KernelFolders,
    text_in,
};

/// What:
///     The numbers of the cache that are drawn.
/// Why:
///     The file has more than a hundred.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ZfsCache = { size: bigint; target: bigint; limit: bigint; hits: bigint; misses: bigint };
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZfsCache {
    /// The bytes it holds now.
    pub size: u64,
    /// The bytes it wants to hold,
    /// which shrinks when programs need memory.
    pub target: u64,
    /// The bytes it may hold at most.
    pub limit: u64,
    /// Reads it answered since the module was loaded.
    pub hits: u64,
    /// Reads that had to go to a disk.
    pub misses: u64,
}

/// What:
///     The cache's numbers,
///     or `None` when ZFS is not loaded.
///     A line of the file is a name,
///     a type number and the value.
/// Why:
///     The names are those of `arc_stats` in OpenZFS:
///     `c` is the target and `c_max` the limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function zfsCache(folders: KernelFolders): ZfsCache | undefined
/// ```
pub fn zfs_cache(folders: &KernelFolders) -> Option<ZfsCache> {
    let text: String = text_in(&folders.proc.join("spl/kstat/zfs/arcstats"))?;
    let mut cache = ZfsCache::default();
    for row in text.lines() {
        let mut columns = row.split_whitespace();
        // The second column is the type; `nth(1)` skips it and takes the value.
        let (Some(name), Some(value)) = (columns.next(), columns.nth(1)) else {
            continue;
        };
        // The two heading rows have words where the numbers stand.
        let Ok(number) = value.parse::<u64>() else {
            continue;
        };
        match name {
            "size" => cache.size = number,
            "c" => cache.target = number,
            "c_max" => cache.limit = number,
            "hits" => cache.hits = number,
            "misses" => cache.misses = number,
            // `_` stands for every other name.
            _ => {}
        }
    }
    return Some(cache);
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "zfs_cache_tests.rs"]
mod tests;
