//! What:
//!  The selected additions an explicit-path commit carries into its private index,
//!  each with the stat data the real index recorded for the file whose bytes it hashed,
//!  and the one in-process write that puts them there.
//! Why:
//!  The carry's entries come from the real index,
//!  which already read and hashed every one of those files when they were staged,
//!  and `git update-index --cacheinfo` writes an entry with no stat data at all,
//!  so the `git add` that stages the selection reads and hashes every carried file again.
//!  A carried entry that holds the record the real index took makes that staging find each unchanged file current,
//!  and hashes only the files whose bytes moved after they were staged,
//!  which is the work native Git's own index does.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const entries = readIndex(commitIndex); entries.push(...carried); publish(writeIndex(entries));
//! ```

/// The whole file of an index, read into entries and written back:
/// every entry with its stat data,
/// and the extensions Git keeps.
use crate::index_full::{
    FullEntry,
    parse_full_index,
};
/// The write that reproduces what Git's own `do_write_index` writes,
/// with the trailer the format's own checksum is.
use crate::index_full_write::{
    Trailer,
    write_full_index,
};
/// The in-process update's publication:
/// a temporary file no other run can share,
/// Git's mode for an index,
/// and the rename over the private one.
use crate::index_reset_publish::publish;
/// The nine stat fields one index entry records,
/// which is what a carried entry takes from the real index.
use crate::index_stat::StatData;
/// The name this step's own work is recorded under, and the note that records it.
use crate::prepare_work_spans::{
    INDEX_CARRIED_WRITE,
    note_span,
};
/// The one read of a private file.
use crate::private_storage::read_regular_file;
/// The index reader whose refusals are this write's:
/// a split index,
/// a sparse index,
/// and an extension this crate does not read are each a file Git alone may rewrite.
use crate::repo_read_index::parse_index;
/// The repository's object format,
/// which decides that length.
use crate::repo_read_layout::ObjectFormat;
/// The object-name length the file's trailer takes.
use crate::repo_read_object::name_length;
/// The SHA-1 and SHA-256 the trailer is computed with.
use crate::subvolume_sha::{
    sha1,
    sha256,
};
/// The order two paths are compared in.
use std::cmp::Ordering;
/// `Path` is a borrowed filesystem path.
use std::path::Path;

/// The largest private index file this writes into:
/// the bound every in-process index read of this crate takes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const INDEX_LIMIT_BYTES = 1 << 30;
/// ```
const INDEX_LIMIT_BYTES: u64 = 1 << 30;

/// What:
///  One entry the real index stages as an addition,
///  read as that index holds it.
/// Why:
///   The private index needs the mode and the object to track the path,
///  and the stat data to find the file current without hashing it again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CarriedAddition = { stat: StatData; mode: number; id: Uint8Array; path: Uint8Array };
/// ```
pub(crate) struct CarriedAddition {
    /// The stat data the real index recorded for the file it hashed.
    pub(crate) stat: StatData,
    /// The file mode with its type bits,
    /// such as `0o100644`.
    pub(crate) mode: u32,
    /// The object name the real index records.
    pub(crate) id: Vec<u8>,
    /// The path as bytes,
    /// so a name that is not UTF-8 survives.
    pub(crate) path: Vec<u8>,
}

/// What:
///  The additions one selection carries,
///  and the repository's object format the index around them is read and written with.
/// Why:
///   One answer serves one write,
///  and the format decides both the entries' object-name length and the checksum the file ends with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CarriedAdditions = { format: ObjectFormat; entries: CarriedAddition[] };
/// ```
pub(crate) struct CarriedAdditions {
    /// The repository's object hash.
    pub(crate) format: ObjectFormat,
    /// The entries to carry, in the order the selection spelled them.
    pub(crate) entries: Vec<CarriedAddition>,
}

/// What:
///  Writes the carried additions into the private index with the stat data the real index recorded,
///  and answers whether the private index holds them now.
/// Why:
///   The staging that runs next finds an unchanged file current by that record,
///  which is one open, one read and one hash a file it no longer pays,
///  and a file whose bytes moved after it was staged still differs by its size or its times,
///  so the staging hashes it and the commit takes the worktree's bytes as native Git does.
///  A private index this process cannot read or write in the same shape declines,
///  and the caller then carries the entries with Git's own `update-index`,
///  which records no stat data and hashes them again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const written = writeCarriedAdditions(commitIndex, additions); // false: leave it to git update-index
/// ```
pub(crate) fn write_carried_additions(
    private_index: &Path,
    additions: &CarriedAdditions,
) -> bool {
    let began: std::time::Instant = std::time::Instant::now();
    let written: bool = write_additions(private_index, additions);
    note_span(INDEX_CARRIED_WRITE, began.elapsed());
    return written;
}

/// What:
///  `write_carried_additions` without the note of how long it took.
/// Why:
///   The note covers the write that declined as well as the one that landed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeAdditions(commitIndex, additions)
/// ```
fn write_additions(
    private_index: &Path,
    additions: &CarriedAdditions,
) -> bool {
    // A private index that cannot be read is one Git answers for, and the carry then takes its own start.
    let Ok(bytes) = read_regular_file(private_index, INDEX_LIMIT_BYTES) else {
        return false;
    };
    // The refusals of the crate's other index reader are this write's too: a split index, a sparse index and a
    // required extension this crate does not read are files whose entries this reader would leave out of its answer.
    let Some(_whole) = parse_index(bytes.as_slice(), additions.format) else {
        return false;
    };
    let hash_length: usize = name_length(additions.format);
    let Some(mut index) = parse_full_index(bytes.as_slice(), hash_length) else {
        return false;
    };
    let carried: Vec<FullEntry> = carried_entries(additions);
    // What: the cache tree and the untracked cache of the directories the carried paths sit in are no longer true.
    // Why:  a valid cache tree names the tree of a directory whose entries changed, and a tree written from it would
    //  leave the carried paths out.
    for entry in &carried {
        if let Some(tree) = index.cache_tree.as_mut() {
            tree.invalidate(entry.path.as_slice());
        }
        if let Some(cache) = index.untracked.as_mut() {
            cache.invalidate_path(entry.path.as_slice());
        }
    }
    let held: Vec<FullEntry> = std::mem::take(&mut index.entries);
    index.entries = with_carried(held, carried);
    let hash: fn(&[u8]) -> Vec<u8> = if hash_length == 20 {
        sha1_bytes
    } else {
        sha256_bytes
    };
    // Git reads a correct checksum whatever `index.skipHash` says, so the file always ends with its own.
    let Some(written) = write_full_index(&index, &hash, Trailer::Hashed) else {
        return false;
    };
    // The mode a repository's own `core.sharedRepository` widens is not this file's to keep: the private index is this
    // commit's scratch file, and Git's ordinary index mode is the one it takes.
    return publish(private_index, written.as_slice(), 0, None).is_ok();
}

/// What:
///  The index entries the carried additions are written as:
///  what the real index recorded for each,
///  and no mark and no monitor's word.
/// Why:
///   A carried path is a resolved entry the selection may restage,
///  so it holds no intent-to-add, skip-worktree or assume-unchanged mark of its own,
///  and it is hashed by the staging rather than vouched for by a monitor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// additions.entries.map((each) => ({ stat: each.stat, mode: each.mode, id: each.id, flags: 0, extended: 0, path: each.path, monitorValid: false }))
/// ```
fn carried_entries(additions: &CarriedAdditions) -> Vec<FullEntry> {
    let mut entries: Vec<FullEntry> = Vec::with_capacity(additions.entries.len());
    for addition in &additions.entries {
        entries.push(FullEntry {
            stat: addition.stat,
            mode: addition.mode,
            // The object name is copied rather than borrowed because an entry owns its bytes.
            id: addition.id.clone(),
            flags: 0,
            extended: 0,
            path: addition.path.clone(),
            monitor_valid: false,
        });
    }
    return entries;
}

/// What:
///  The index's own entries and the carried ones as one list,
///  in the path order Git writes an index in.
/// Why:
///  Git reads an index whose entries are out of order as a file it cannot use,
///  and a binary search over them answers wrongly,
///  so the two sorted lists are merged once instead of inserting one path at a time.
///  A carried path the index already holds replaces that entry,
///  as `update-index --add --cacheinfo` replaces it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const merged: FullEntry[] = []; let a = 0; let b = 0; while (a < held.length || b < carried.length) { if (b >= carried.length || (a < held.length && held[a].path < carried[b].path)) merged.push(held[a++]); else { merged.push(carried[b++]); if (held[a]?.path === carried[b - 1].path) a++; } } return merged;
/// ```
fn with_carried(
    held: Vec<FullEntry>,
    carried: Vec<FullEntry>,
) -> Vec<FullEntry> {
    let mut merged: Vec<FullEntry> = Vec::with_capacity(held.len() + carried.len());
    let mut at_held: usize = 0;
    let mut at_carried: usize = 0;
    while at_held < held.len() || at_carried < carried.len() {
        // What: whether the next entry written is the carried one.
        // Why:  the held entry comes first only while it sorts strictly before the carried one.
        let take_carried: bool = match (held.get(at_held), carried.get(at_carried)) {
            (Some(held_one), Some(carried_one)) => {
                carried_one.path.cmp(&held_one.path) != Ordering::Greater
            }
            (Some(_held_one), None) => false,
            (None, Some(_carried_one)) => true,
            (None, None) => break,
        };
        if !take_carried {
            merged.push(held[at_held].clone());
            at_held += 1;
            continue;
        }
        merged.push(carried[at_carried].clone());
        // An entry at the carried path is the one this entry replaces, and it is not written twice.
        match held.get(at_held) {
            Some(held_one) if held_one.path == carried[at_carried].path => at_held += 1,
            _ => {}
        }
        at_carried += 1;
    }
    return merged;
}

/// What:
///  The SHA-1 of the index's bytes as the trailer `write_full_index` appends.
/// Why:
///   A repository whose object format is SHA-1 ends its index with SHA-1,
///  and a reader of it trusts nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sha1Bytes = (data: Uint8Array) => sha1(data);
/// ```
fn sha1_bytes(bytes: &[u8]) -> Vec<u8> {
    return sha1(bytes).to_vec();
}

/// What:
///  The SHA-256 of the index's bytes as the trailer `write_full_index` appends,
///  the sibling `sha1_bytes` covers the other format.
/// Why:
///   A repository whose object format is SHA-256 ends its index with SHA-256.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sha256Bytes = (data: Uint8Array) => sha256(data);
/// ```
fn sha256_bytes(bytes: &[u8]) -> Vec<u8> {
    return sha256(bytes).to_vec();
}
