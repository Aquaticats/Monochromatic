//! Reads objects,
//! packs,
//! trees and index entries.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `byte_and_prefix_checks_for_short_names.rs`:
//!   small byte and name checks the abbreviation uses:
//!   a NUL,
//!   a hexadecimal digit,
//!   a shared prefix length.
//! - `object_shapes_and_zlib.rs`:
//!   in-process repository reads:
//!   object kinds,
//!   names and the zlib step shared by loose objects and packs.
//! - `index_entries.rs`:
//!   in-process repository reads:
//!   the entries of an index file,
//!   versions 2 to 4.
//! - `object_abbreviation_pack_index.rs`:
//!   one pack index and one multi-pack-index of an object directory,
//!   read for the count and the sorted names they hold.
//! - `applying_a_git_delta.rs`:
//!   what a Git delta means:
//!   the two sizes it states,
//!   the copies and the inserts,
//!   and where a pack finds a base named by object.
//! - `reading_a_pack_file.rs`:
//!   in-process repository reads:
//!   one pack and its index lookup by object name.
//! - `the_entries_of_one_pack.rs`:
//!   in-process repository reads:
//!   the entry at one pack offset,
//!   its delta chain and the window it is inflated from.
//! - `whether_the_refs_or_objects_are_kept_elsewhere.rs`:
//!   whether a repository keeps its references or objects where the readers do not look,
//!   so that the caller asks Git.
//! - `the_ref_store_a_setting_moves_to_a_path.rs`:
//!   the setting that keeps the references at a path of their own,
//!   and the refusal a command draws there.
//! - `what_is_listed_of_an_object_store.rs`:
//!   the object directories and packs of one store as last listed,
//!   and listing them again for an object found nowhere.
//! - `why_the_object_reader_stands_down.rs`:
//!   which of a repository's own files changes what an object name means,
//!   in words for a person.
//! - `the_object_database.rs`:
//!   in-process repository reads:
//!   the object database of a repository,
//!   its packs and alternates.
//! - `reading_no_further_than_a_short_object.rs`:
//!   an object read whole only when it is short,
//!   and answered by its kind alone when it is longer.
//! - `short_object_names.rs`:
//!   the abbreviated object name Git prints (`core.abbrev`,
//!   the automatic length,
//!   uniqueness),
//!   computed without starting Git.
//! - `the_fields_and_subject_of_a_commit.rs`:
//!   the tree,
//!   the parents and the message a commit states,
//!   and the subject `%s` prints for it.
//! - `trees_and_commits.rs`:
//!   in-process repository reads:
//!   trees,
//!   the flat list of a tree and the entries that differ between two trees.
//! - `difference_of_two_trees.rs`:
//!   in-process repository reads:
//!   the difference between two sorted entry lists and the output spellings.
//! - `tree_against_index_difference.rs`:
//!   in-process repository reads:
//!   the part of a tree that differs from an index,
//!   found beside its cache-tree.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // reading_saved_commits_and_files/index.ts: one `export * from './file'` per module below.
//! ```
/// In-process repository reads:
/// object kinds,
/// names and the zlib step shared by loose objects and packs.
pub mod object_shapes_and_zlib;

/// What a Git delta means:
/// the two sizes it states,
/// the copies and the inserts,
/// and where a pack finds a base named by object.
#[cfg(unix)]
pub mod applying_a_git_delta;

/// In-process repository reads:
/// one pack and its index lookup by object name.
#[cfg(unix)]
pub mod reading_a_pack_file;

/// In-process repository reads:
/// the entry at one pack offset,
/// its delta chain and the window it is inflated from.
#[cfg(unix)]
pub mod the_entries_of_one_pack;

/// The setting that moves the ref store to a path,
/// and the refusal it draws.
#[cfg(unix)]
pub mod the_ref_store_a_setting_moves_to_a_path;
/// Whether a repository keeps its references or its objects where the in-process readers do not look,
/// so that the caller asks Git.
#[cfg(unix)]
pub mod whether_the_refs_or_objects_are_kept_elsewhere;

/// The object directories and packs of one store as last listed,
/// and listing them again for an object found nowhere.
#[cfg(unix)]
pub mod what_is_listed_of_an_object_store;

/// In-process repository reads:
/// the object database of a repository,
/// its packs and alternates.
#[cfg(unix)]
pub mod the_object_database;

/// Which of a repository's own files changes what an object name means,
///  in words for a person.
pub(crate) mod why_the_object_reader_stands_down;

/// An object read whole only when it is short,
/// and answered by its kind alone when it is longer.
#[cfg(unix)]
pub mod reading_no_further_than_a_short_object;

/// One pack index and one multi-pack-index of an object directory,
/// read for the count and the sorted names they hold.
#[cfg(unix)]
pub mod object_abbreviation_pack_index;

/// The abbreviated object name Git prints (`core.abbrev`,
/// the automatic length,
/// uniqueness),
/// computed without starting Git.
#[cfg(unix)]
pub mod short_object_names;

/// Small byte and name checks the abbreviation uses:
/// a NUL,
/// a hexadecimal digit,
/// a shared prefix length.
pub mod byte_and_prefix_checks_for_short_names;

/// The tree,
/// the parents and the message a commit states,
/// and the subject `%s` prints for it.
#[cfg(unix)]
pub mod the_fields_and_subject_of_a_commit;

/// In-process repository reads:
/// trees,
/// the flat list of a tree and the entries that differ between two trees.
#[cfg(unix)]
pub mod trees_and_commits;

/// In-process repository reads:
/// the part of a tree that differs from an index,
/// found beside its cache-tree.
#[cfg(unix)]
pub mod tree_against_index_difference;

/// In-process repository reads:
/// the entries of an index file,
/// versions 2 to 4.
pub mod index_entries;

/// In-process repository reads:
/// the difference between two sorted entry lists and the output spellings.
#[cfg(unix)]
pub mod difference_of_two_trees;
