//! What:
//!  The tree questions an in-process path reset asks:
//! a commit's root tree,
//! the entries of that tree at or below given paths,
//! and the paths that differ between two commits' trees.
//! Why:
//!  `reset <commit> -- <paths>` reads only those paths of the commit,
//!  and the landing's follow-up lists what changed between the branch before and after;
//! walking down the named paths reads a few small trees instead of listing a whole checkout,
//!  one walk answers every name of a change list from one read of each tree those names need,
//!  and equal subtrees end the comparison of two trees at once.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const tree = rootTreeOf(db, commit); const entries = entriesAt(db, tree, names); const paths = changedPaths(db, oldTree, newTree);
//! ```

use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::object_shapes_and_zlib::{
    ObjectKind,
    from_hex,
    name_length,
};
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat;
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::the_object_database::ObjectDatabase;
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::trees_and_commits::{
    FlatEntry,
    TreeEntry,
    flatten_pair,
    flatten_tree,
    is_tree_mode,
    parse_tree,
};
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::the_fields_and_subject_of_a_commit::parse_commit;

#[cfg(test)]
thread_local! {
    /// What the walk of this thread has read,
    /// counted by the controls and never by the release executable.
    /// It is per thread,
    /// so a control that counts its own walk cannot be disturbed by another control's walk.
    static WALK_WORK: std::cell::Cell<(u64, u64)> = const { std::cell::Cell::new((0, 0)) };
}

/// What:
///   `walk_work()` answers two counts of this thread's walks so far:
///  how many trees they read and parsed,
///  and how many entries those parses held.
/// Why:
///   A control reads the pair before and after one landing and asserts both,
///  which is how "the walk reads each tree once" is shown rather than argued.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function walkWork(): [number, number] // [trees read, entries parsed]
/// ```
#[cfg(test)]
pub(crate) fn walk_work() -> (u64, u64) {
    return WALK_WORK.get();
}

/// What:
///  Counts one tree read and the entries its parse held,
///  for the controls.
/// Why:
///   The release executable pays nothing for a count no reader of a landing's answer asks for,
///  and the two numbers are what a control compares before and after the walk it measures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noteTreeRead(entries: number): void
/// ```
#[cfg(test)]
fn note_tree_read(entries: usize) {
    // What the walk of this thread had read before this tree, which this count adds to.
    let (reads, parsed): (u64, u64) = walk_work();
    // The counts with this tree's read and its entries added.
    WALK_WORK.set((reads + 1, parsed + entries as u64));
}

/// What:
///  Does nothing:
///  the release executable counts no tree a walk reads.
/// Why:
///  `entries_of` calls the counter on every tree either way,
///  so a build without the controls pays one call and no count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noteTreeRead(entries: number): void {} // release build
/// ```
#[cfg(not(test))]
fn note_tree_read(_entries: usize) {}

/// The root tree of the commit named by `hex`,
/// or of the tree it names.
pub fn root_tree(
    database: &ObjectDatabase,
    hex: &str,
    format: ObjectFormat,
) -> Option<Vec<u8>> {
    let name: Vec<u8> = from_hex(hex.as_bytes(), format)?;
    let object = database.read(name.as_slice())?;
    return match object.kind {
        ObjectKind::Tree => Some(name),
        ObjectKind::Commit => Some(parse_commit(object.bytes.as_slice(), format)?.tree),
        ObjectKind::Blob | ObjectKind::Tag => None,
    };
}

/// What:
///  The entries of the tree `tree`:
///  the object read,
///  its bytes parsed into one entry per name,
///  and the parse counted for the controls.
/// Why:
///  This is the one place a walk reads a tree,
/// so a walk that calls it once per tree it needs pays one read and one parse per tree,
///  and the controls count exactly that work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function entriesOf({ odb, tree, format }): TreeEntry[] | undefined
/// ```
fn entries_of(
    database: &ObjectDatabase,
    tree: &[u8],
    format: ObjectFormat,
) -> Option<Vec<TreeEntry>> {
    let object = database.read(tree)?;
    if object.kind != ObjectKind::Tree {
        return None;
    }
    // The tree's entries, or nothing when a byte of it is malformed.
    let entries: Vec<TreeEntry> = parse_tree(object.bytes.as_slice(), name_length(format))?;
    note_tree_read(entries.len());
    return Some(entries);
}

/// Order two entries by path,
/// as the sorted list of the index needs.
fn by_path(
    left: &FlatEntry,
    right: &FlatEntry,
) -> std::cmp::Ordering {
    return left.path.cmp(&right.path);
}

/// Whether two neighbours in a sorted list name the same path.
fn same_path(
    later: &mut FlatEntry,
    earlier: &mut FlatEntry,
) -> bool {
    return later.path == earlier.path;
}

/// What:
///  Appends to `found` the files of the tree `tree` at or below each name of `names`:
///  a name that is a file is that file's entry,
///  a name that is a directory is every file below it,
///  and a name the tree does not hold is nothing.
/// Why:
///   One descent answers every name that continues with `prefix`,
///  so each tree those names need is read and parsed once,
///  where a descent started again at the root for every name,
///  reading and parsing a directory's whole tree once per name.
///  `names` is sorted and every one of them begins with `prefix`,
///  which is what lets one binary search find the names below a tree entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function entriesBelow({ odb, tree, format, prefix, names, found }): void | undefined
/// ```
fn entries_below(
    database: &ObjectDatabase,
    tree: &[u8],
    format: ObjectFormat,
    prefix: &mut Vec<u8>,
    names: &[&[u8]],
    found: &mut Vec<FlatEntry>,
) -> Option<()> {
    // Nothing is asked below this tree, so no tree is read for it.
    if names.is_empty() {
        return Some(());
    }
    // This tree's entries, from the one read of it that answers every name below it.
    let mut entries: Vec<TreeEntry> = entries_of(database, tree, format)?;
    // Git stores a directory's entries in an order that treats a directory as if its own name ended in a slash,
    // while the names here are plain paths, so the entries are put in plain byte order first: the three looks below
    // are then binary searches over one order.
    entries.sort_unstable_by(entry_name_order);
    // The length of the path every name of this call continues, which is where each name's own part begins.
    let outer: usize = prefix.len();
    for entry in &entries {
        // The entry's own name: one component of every path below it, and the last component of the path it names.
        let component: &[u8] = entry.name.as_slice();
        // The path of anything below the entry, which is the entry's name and a slash.
        let mut below: Vec<u8> = component.to_vec();
        below.push(b'/');
        // The position of the first name that is not before anything below the entry, which is where those names begin.
        let mut first_low: usize = 0;
        let mut first_high: usize = names.len();
        while first_low < first_high {
            let middle: usize = first_low + (first_high - first_low) / 2;
            let rest: &[u8] = &names[middle][outer..];
            if rest < below.as_slice() {
                first_low = middle + 1;
            } else {
                first_high = middle;
            }
        }
        let first: usize = first_low;
        // The position of the first name after every name below the entry: those names are one stretch of the list.
        let mut after_low: usize = 0;
        let mut after_high: usize = names.len();
        while after_low < after_high {
            let middle: usize = after_low + (after_high - after_low) / 2;
            let rest: &[u8] = &names[middle][outer..];
            if rest < below.as_slice() || rest.starts_with(below.as_slice()) {
                after_low = middle + 1;
            } else {
                after_high = middle;
            }
        }
        let after: usize = after_low;
        // Whether a name of the list is exactly this entry's own path, which is what one entry answers by itself.
        let mut itself: bool = false;
        let mut itself_low: usize = 0;
        let mut itself_high: usize = names.len();
        while itself_low < itself_high {
            let middle: usize = itself_low + (itself_high - itself_low) / 2;
            let rest: &[u8] = &names[middle][outer..];
            match rest.cmp(component) {
                std::cmp::Ordering::Less => itself_low = middle + 1,
                std::cmp::Ordering::Greater => itself_high = middle,
                std::cmp::Ordering::Equal => {
                    itself = true;
                    break;
                }
            }
        }
        // The length of the path every name of this call continues, restored after this entry's own path is built.
        let length: usize = prefix.len();
        // The entry's own path: the path every name here continues, then the entry's name.
        prefix.extend_from_slice(component);
        if itself {
            if is_tree_mode(entry.mode) {
                // A name that is a directory answers every file below it, and one flatten of that tree lists them all.
                let inside: Vec<FlatEntry> = flatten_tree(database, entry.id.as_slice(), format)?;
                for file in inside {
                    // The file's path from the top of the commit: the directory's path, a slash, and its own path.
                    let mut path: Vec<u8> = prefix.clone();
                    path.push(b'/');
                    path.extend_from_slice(file.path.as_slice());
                    found.push(FlatEntry {
                        path,
                        mode: file.mode,
                        id: file.id,
                    });
                }
            } else {
                // A name that is a file is that file's own entry.
                found.push(FlatEntry {
                    path: prefix.clone(),
                    mode: entry.mode,
                    id: entry.id.clone(),
                });
            }
        }
        // The names that go on below the entry, which only a directory has entries for; a directory a name named itself
        // needs no descent, because the flatten above already listed everything below it.
        if !itself && first < after && is_tree_mode(entry.mode) {
            prefix.push(b'/');
            entries_below(
                database,
                entry.id.as_slice(),
                format,
                prefix,
                &names[first..after],
                found,
            )?;
        }
        prefix.truncate(length);
    }
    return Some(());
}

/// What:
///  The tree's files at or below each of `names`,
///  sorted by path without repeats,
///  from one read and parse of each tree those names need.
/// Why:
///   A landing's change list names thousands of paths that stand in a few directories,
///  so the walk has to grow with the trees those paths need and not with the paths:
///  one read of a directory's tree answers every name inside it,
///  where a walk per name read and parsed that directory's whole tree once for each name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function treeEntriesAt(odb, root, names, format): FlatEntry[] | undefined
/// ```
pub fn tree_entries_at(
    database: &ObjectDatabase,
    root: &[u8],
    names: &[Vec<u8>],
    format: ObjectFormat,
) -> Option<Vec<FlatEntry>> {
    // The names in one order and without repeats, so the descent below answers each of them once.
    let mut ordered: Vec<&[u8]> = Vec::new();
    for name in names {
        ordered.push(name.as_slice());
    }
    ordered.sort_unstable();
    ordered.dedup();
    // The path every name continues at the top of the commit's tree, which is empty: a name is a path from the top.
    let mut prefix: Vec<u8> = Vec::new();
    let mut found: Vec<FlatEntry> = Vec::new();
    entries_below(
        database,
        root,
        format,
        &mut prefix,
        ordered.as_slice(),
        &mut found,
    )?;
    found.sort_by(by_path);
    found.dedup_by(same_path);
    return Some(found);
}

/// The paths that differ between the trees (`diff-tree -r --name-only --no-renames`),
/// sorted without repeats;
/// `None` for the old tree stands for the empty tree.
pub fn changed_paths(
    database: &ObjectDatabase,
    old: Option<&[u8]>,
    new: &[u8],
    format: ObjectFormat,
) -> Option<Vec<Vec<u8>>> {
    let (before, after): (Vec<FlatEntry>, Vec<FlatEntry>) = match old {
        Some(tree) => flatten_pair(database, tree, new, format)?,
        None => (Vec::new(), flatten_tree(database, new, format)?),
    };
    let mut paths: Vec<Vec<u8>> = Vec::new();
    for entry in before.into_iter().chain(after) {
        paths.push(entry.path);
    }
    paths.sort();
    paths.dedup();
    return Some(paths);
}

/// What:
///  Order two tree entries by their names.
/// Why:
///  `sort_unstable_by` asks a named function rather than a closure this crate cannot keep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function entryNameOrder(left: TreeEntry, right: TreeEntry): number { return Buffer.compare(left.name, right.name); }
/// ```
fn entry_name_order(
    left: &TreeEntry,
    right: &TreeEntry,
) -> std::cmp::Ordering {
    return left.name.cmp(&right.name);
}

#[cfg(test)]
#[path = "index_reset_tree_tests.rs"]
mod tests;
