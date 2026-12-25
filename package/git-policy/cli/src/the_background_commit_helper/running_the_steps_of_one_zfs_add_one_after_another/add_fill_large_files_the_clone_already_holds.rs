//! What:
//!  Which large files (Git LFS) the clone already holds exactly as Git's own checkout would write them,
//!  so the fill's conversion write leaves them alone.
//! Why:
//!  The clone is a copy of the source's work tree,
//!  so it already holds the content of each large file the source has checked out,
//!  and writing it again runs every byte through Git and its LFS filter.
//!  A path is left only where all of these hold,
//!  and every doubt sends it to Git:
//!  - the settings let Git LFS write content
//!    (`add_fill_large_files_settings_that_leave_them_alone.rs`);
//!  - its entry in the private index names a blob that is a pointer written the plain way;
//!  - the new worktree's attributes give it `filter=lfs` and no other conversion;
//!  - the file is as long as the pointer says,
//!    with the entry's executable bit,
//!    and its stat data is exactly the entry's;
//!  - its content is proven.
//!    A file the source's index recorded at least one clock tick before that index was written,
//!    and too long to be a pointer text,
//!    is taken on that proof and not read.
//!    Any other file is read and its SHA-256 must be the pointer's.
//!
//!  One limit:
//!  a file proven by its stat data alone is not hashed,
//!  so where the index recorded a pointer that did not name the file's content
//!  (a clean filter other than git-lfs's at that moment),
//!  the content stays,
//!  and Git's own status calls it clean in the source and the new worktree alike.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const { gitWrites, leftUnread, leftAfterHashing } = leaveTheLargeFilesTheCloneHolds(context, places, gitWrites);
//! ```

/// What:
///     The reads and refusals of the settings,
///     in the file beside this one.
/// Why:
///     No path is left before the settings are settled.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as settings from './add_fill_large_files_settings_that_leave_them_alone.ts';
/// ```
use super::add_fill_large_files_settings_that_leave_them_alone::{
    only_the_large_file_filter_converts,
    refuse_a_fetch_filter_in_lfsconfig,
    refuse_skip_smudge,
    settings_of_the_new_worktree,
};
/// What:
///     `Recorded` is one index entry with its object name and stat data,
///     and `recorded_entries` reads them all.
/// Why:
///     The private index says what Git would check out and what the file looked like.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Recorded, recordedEntries } from './add_fill_post_restore_check.ts';
/// ```
use super::add_fill_post_restore_check::{
    Recorded,
    recorded_entries,
};
/// What:
///     `attributes_for` asks Git for the attributes of a list of paths.
/// Why:
///     The new worktree's attributes decide what its checkout does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { attributesFor } from '../../extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_clone_conversion_fence_attributes.ts';
/// ```
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_conversion_fence_attributes::attributes_for;
/// What:
///     `PathAttributes` is what Git says about one path;
///     `ConversionRules` is what the settings say about line endings.
/// Why:
///     Both are asked of the new worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ConversionRules, PathAttributes } from '../../extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_clone_conversion_rules.ts';
/// ```
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_conversion_rules::{
    ConversionRules,
    PathAttributes,
};
/// What:
///     The variables that point a Git run at the new worktree's Git folder,
///     work tree and private index.
/// Why:
///     The questions are asked exactly where the checkout runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { checkoutEnvironmentWithIndex } from '../../extra_working_folders_for_one_project/.../worktree_ladder_target.ts';
/// ```
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_ladder_target::checkout_environment_with_index;
/// What:
///     Open the clone's root and a file below it without following any link,
///     and the streaming SHA-256 of one file.
/// Why:
///     A file is judged where it stands,
///     never through a link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openFileAt, openRoot } from '../../linux_file_and_disk_calls/.../fs_beneath_open.ts';
/// ```
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::{
    open_file_at,
    open_root,
};
/// What:
///     `plain_components` splits a relative path into its names and refuses `..` and the like.
/// Why:
///     A file in a folder is reached one name at a time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { plainComponents } from '../../linux_file_and_disk_calls/.../fs_beneath_names.ts';
/// ```
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_names::plain_components;
/// What:
///     `open_directory_beneath` opens the folder a list of names leads to,
///     refusing a link or a mount at every name.
/// Why:
///     The file is judged inside the clone,
///     never somewhere a link points.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openDirectoryBeneath } from '../../linux_file_and_disk_calls/.../fs_beneath_walk_chain.ts';
/// ```
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_walk_chain::open_directory_beneath;
/// What:
///     The streaming SHA-256 of one file below an open folder.
/// Why:
///     A large file is hashed in pieces,
///     never held whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { digestTheFile } from '../../making_and_mounting_a_worktree_clone/.../add_capture.ts';
/// ```
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture::digest_the_file;
/// What:
///     The name of the fill's private index.
/// Why:
///     Git is pointed at it,
///     and its entries are what the checkout would write from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PENDING_INDEX_NAME } from '../../making_and_mounting_a_worktree_clone/.../add_index.ts';
/// ```
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_index::PENDING_INDEX_NAME;
/// What:
///     Whether a repository names objects with SHA-1 or SHA-256.
/// Why:
///     The object database needs it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ObjectFormat } from '../../reading_what_git_saved_on_disk/finding_the_git_folders/repo_read_object_format.ts';
/// ```
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat;
/// What:
///     Read the bytes of an index file.
/// Why:
///     The private index is read where it waits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readWorktreeIndex } from '../../reading_what_git_saved_on_disk/.../subvolume_index_file_options.ts';
/// ```
use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::subvolume_index_file_options::read_worktree_index;
/// What:
///     The stat fields of a file as an index writes them,
///     the exact comparison with an entry,
///     and the question whether an entry is too close to its index's time to prove anything.
/// Why:
///     These are the proofs that a file was not written since the index recorded it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { coarseTickNanos, fieldsOf, isRacy, matchesStoredExactly } from '../../reading_what_git_saved_on_disk/.../subvolume_index_file_stat_fields.ts';
/// ```
use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::subvolume_index_file_stat_fields::{
    coarse_tick_nanos,
    fields_of,
    is_racy,
    matches_stored_exactly,
};
/// What:
///     The object database read in this process,
///     and its answer to a read that is bounded in length.
/// Why:
///     A pointer is short,
///     and a long blob is not one,
///     so neither costs a Git process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ObjectDatabase } from '../../reading_what_git_saved_on_disk/reading_saved_commits_and_files/the_object_database.ts';
/// ```
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::the_object_database::ObjectDatabase;
/// What:
///     The answer of the bounded read:
///     the whole object,
///     or "longer than that".
/// Why:
///     Only a whole short blob can be a pointer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ShortObject } from '../../reading_what_git_saved_on_disk/reading_saved_commits_and_files/reading_no_further_than_a_short_object.ts';
/// ```
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::reading_no_further_than_a_short_object::ShortObject;
/// What:
///     The hexadecimal text of some bytes.
/// Why:
///     A pointer names its content in hexadecimal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { toHex } from '../../reading_what_git_saved_on_disk/reading_saved_commits_and_files/object_shapes_and_zlib.ts';
/// ```
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::object_shapes_and_zlib::to_hex;
/// What:
///     The parser of a pointer written exactly as git-lfs writes one,
///     and the size from which a blob is never a pointer.
/// Why:
///     Only the plain form is trusted to name the content.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BLOB_SIZE_CUTOFF, PlainPointer, plainPointer } from '../../uploading_large_files/reading_what_a_push_would_upload/is_a_blob_a_large_file_pointer.ts';
/// ```
use crate::uploading_large_files::reading_what_a_push_would_upload::is_a_blob_a_large_file_pointer::{
    BLOB_SIZE_CUTOFF,
    PlainPointer,
    plain_pointer,
};
/// What:
///     A line for the debug log.
/// Why:
///     A run says how many large files it left and why it left none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { debug } from '../../waits_logs_names_and_checksums_used_everywhere/.../debug_and_warning_lines_on_standard_error.ts';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
/// What:
///     The request shape of one Git run's context.
/// Why:
///     It names the real Git and the variables every child gets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GitContext } from '../../waits_logs_names_and_checksums_used_everywhere/.../transaction_git_request_and_reply_types.ts';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
/// What:
///     `HashMap` is this language's `Map`;
///     `HashSet` is its `Set`.
/// Why:
///     Paths are looked up once each among tens of thousands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Map and Set.
/// ```
use std::collections::{
    HashMap,
    HashSet,
};
/// What:
///     `OsStr` is a borrowed operating-system text;
///     its sibling `str` must be UTF-8.
/// Why:
///     A path may be any bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a Buffer path.
/// ```
use std::ffi::OsStr;
/// What:
///     This trait adds `from_bytes` to `OsStr` on Unix.
/// Why:
///     The index stores paths as bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: nothing to import.
/// ```
use std::os::unix::ffi::OsStrExt as _;
/// What:
///     This trait adds `mode` to a file's metadata on Unix.
/// Why:
///     The executable bit must be the entry's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: stats.mode.
/// ```
use std::os::unix::fs::MetadataExt as _;
/// What:
///     A borrowed path;
///     its sibling `PathBuf` owns one.
/// Why:
///     The places are only lent to this step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::Path;

/// Tag used for diagnostics from this module.
const TAG: &str = "addFillLargeFiles";

/// The bit of a mode that lets the owner run the file,
/// the one permission Git records.
const EXECUTE_BIT: u32 = 0o100;

/// What:
///     Where the fill works.
///     `'a` says the value borrows its paths and lives no longer than they do.
///     `usize` is a count the size of an address (not `u32` or `u64`,
///     which other code would have to convert);
///     `(i64, u32)` is a pair of seconds and nanoseconds,
///     the shape the capture records.
/// Why:
///     One value carries what the step needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhereTheFillWorks = { adminPath: string; cloneRoot: string; commonDir: string; hashLength: number; sourceIndexMtime: [bigint, number] };
/// ```
pub(super) struct WhereTheFillWorks<'a> {
    /// The new worktree's Git folder,
    /// where the private index waits.
    pub(super) admin_path: &'a Path,
    /// The mounted clone's root,
    /// which becomes the new worktree.
    pub(super) clone_root: &'a Path,
    /// The repository's common Git folder,
    /// where the objects are.
    pub(super) common_dir: &'a Path,
    /// The length of an object name in bytes.
    pub(super) hash_length: usize,
    /// When the source's index was written.
    pub(super) source_index_mtime: (i64, u32),
}

/// What:
///     What the step decided.
///     `Vec<Vec<u8>>` is a growable list of paths,
///     each a list of bytes,
///     because a path need not be UTF-8.
/// Why:
///     The caller writes the first list through Git and records the two counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Decided = { gitWrites: Buffer[]; leftUnread: number; leftAfterHashing: number };
/// ```
pub(super) struct Decided {
    /// The paths Git still writes,
    /// in the order given.
    pub(super) git_writes: Vec<Vec<u8>>,
    /// Large files left on their stat data alone.
    pub(super) left_unread: usize,
    /// Large files left after their content was hashed.
    pub(super) left_after_hashing: usize,
}

/// What:
///     How one file was proven.
///     An `enum` is one of a fixed set of values;
///     the derive lets two be compared with `==` and copied by assignment.
/// Why:
///     The counts tell reads apart from files left unread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Proof = 'unread' | 'hashed';
/// ```
#[derive(Clone, Copy, Eq, PartialEq)]
enum Proof {
    /// The stat data proves the content.
    Unread,
    /// The content was read and hashed.
    Hashed,
}

/// What:
///     The index entries of the given paths whose blob is a plain pointer.
///     `&'e [Recorded]` lends the entries;
///     the answer borrows from them.
/// Why:
///     Only these can be left.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pointerEntries(entries: Recorded[], paths: Set<string>, database): [Recorded, PlainPointer][]
/// ```
fn pointer_entries<'e>(
    entries: &'e [Recorded],
    wanted: &HashSet<&[u8]>,
    database: &ObjectDatabase,
) -> Vec<(&'e Recorded, PlainPointer)> {
    // What: `Vec::new()` is an empty list; `(&'e Recorded, PlainPointer)` is a pair.
    // Why:  the entry holds the stat data and the pointer names the content.
    let mut found: Vec<(&'e Recorded, PlainPointer)> = Vec::new();
    for entry in entries {
        // What: `.as_slice()` lends a list as a plain run of bytes.
        // Why:  only a path the conversion write was about to take is judged.
        if !wanted.contains(entry.path.as_slice()) {
            continue;
        }
        // What: `let Some(ShortObject::Whole(object)) = .. else` takes the whole object or goes on to the next entry.
        //       `BLOB_SIZE_CUTOFF - 1` is the longest blob that can be a pointer.
        // Why:  a longer blob is real content committed under the filter, which Git writes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const object = database.readNoLongerThan(entry.id, BLOB_SIZE_CUTOFF - 1);
        // if (object?.kind !== 'whole') continue;
        // ```
        let Some(ShortObject::Whole(object)) =
            database.read_no_longer_than(entry.id.as_slice(), BLOB_SIZE_CUTOFF - 1)
        else {
            continue;
        };
        // What: `if let Some(pointer)` runs only for a plain pointer; `.push` appends.
        // Why:  any other spelling goes to Git.
        if let Some(pointer) = plain_pointer(object.bytes.as_slice()) {
            found.push((entry, pointer));
        }
    }
    return found;
}

/// What:
///     Whether the file at the entry's path holds what the pointer names,
///     and how that was proven;
///     `None` when it cannot be shown.
///     `&std::fs::File` lends the open root folder.
///     `Option<u64>` is the clock's tick in nanoseconds,
///     or nothing when the system does not say,
///     which makes every file one to read.
/// Why:
///     A file left alone must be the file Git would write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function proofOfTheFile(root, entry, pointer, sourceIndexMtime, tick): 'unread' | 'hashed' | undefined
/// ```
fn proof_of_the_file(
    root: &std::fs::File,
    (entry, pointer): (&Recorded, &PlainPointer),
    (source_index_mtime, tick): ((i64, u32), Option<u64>),
) -> Option<Proof> {
    // What: `OsStr::from_bytes` views the path's bytes as a path; `.ok()?` turns a failure into "no answer" and leaves
    //       the function; `split_last()?` takes the last name apart from the folders before it.
    // Why:  the folder is opened one name at a time and the file inside it, so no link is followed on the way, and a
    //       file that cannot be opened so proves nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [...folders, name] = entry.path.split('/');
    // const folder = openDirectoryBeneath(root, folders);
    // const found = openFileAt(folder, name)?.stat(); if (!found) return undefined;
    // ```
    let relative: &Path = Path::new(OsStr::from_bytes(entry.path.as_slice()));
    let names: Vec<std::ffi::OsString> = plain_components(relative).ok()?;
    let (name, folders) = names.split_last()?;
    let folder: std::fs::File = open_directory_beneath(root, folders).ok()?;
    let found: std::fs::Metadata = open_file_at(&folder, name).ok()?.metadata().ok()?;
    let runs: bool = found.mode() & EXECUTE_BIT != 0;
    // What: `&fields_of(&found)` lends the fields just made to the comparison.
    // Why:  a different length, a different executable bit, or any stat field that moved since Git recorded the entry
    //       means the file may not be what the entry describes. This also catches a pointer text where the content
    //       belongs: it is not as long as the content it names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (found.size !== pointer.size || runs !== !!(entry.mode & 0o100) || !matchesStoredExactly(found, entry.stored)) return undefined;
    // ```
    let now: crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::subvolume_index_rewrite_contract::StatFields =
        fields_of(&found);
    let stored = &entry.stored;
    if found.len() != pointer.size
        || runs != (entry.mode & EXECUTE_BIT != 0)
        || !matches_stored_exactly(&now, stored)
    {
        debug(
            TAG,
            format!(
                "{} is not proven: size {} vs pointer {}, mode {} vs entry {}, now ctime {}.{:09} mtime {}.{:09} dev {} ino {} uid {} gid {} size {} stored ctime {}.{:09} mtime {}.{:09} ino {} uid {} gid {} size {}",
                relative.display(),
                found.len(),
                pointer.size,
                found.mode(),
                entry.mode,
                now.ctime_seconds,
                now.ctime_nanos,
                now.mtime_seconds,
                now.mtime_nanos,
                now.dev,
                now.ino,
                now.uid,
                now.gid,
                now.size,
                stored.ctime_seconds,
                stored.ctime_nanos,
                stored.mtime_seconds,
                stored.mtime_nanos,
                stored.ino,
                stored.uid,
                stored.gid,
                stored.size,
            )
            .as_str(),
        );
        return None;
    }
    // What: `as u64` widens the constant to the file length's type.
    // Why:  a pointer text is shorter than the cutoff, so a file that long is none, and a file the source's index
    //       recorded clearly before that index was written has not been written since. Everything else is read.
    if found.len() >= BLOB_SIZE_CUTOFF as u64 && !is_racy(&entry.stored, source_index_mtime, tick) {
        // What: `Some(x)` is a present value.
        // Why:  proven without a read.
        return Some(Proof::Unread);
    }
    // What: `digest_the_file` reads the file in pieces and answers 32 bytes; `relative` names it in its refusal.
    // Why:  the content must be the one the pointer names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return toHex(sha256(readFileSync(path))) === pointer.oid ? 'hashed' : undefined;
    // ```
    let digest: [u8; 32] = digest_the_file(&folder, name, relative).ok()?;
    if to_hex(&digest) != pointer.oid {
        return None;
    }
    return Some(Proof::Hashed);
}

/// What:
///     The proven large files among `paths`,
///     or the reason none may be left.
///     `&[Vec<u8>]` lends the list of paths.
///     `Result<HashMap<..>, String>` is the map,
///     or an error text.
/// Why:
///     The cheap questions come first,
///     and a source with no large file asks Git nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function provenLargeFiles(context, places, paths): Map<string, Proof> // throws the reason
/// ```
fn proven_large_files(
    context: &GitContext,
    places: &WhereTheFillWorks<'_>,
    paths: &[Vec<u8>],
) -> Result<HashMap<Vec<u8>, Proof>, String> {
    // What: `?` hands a refusal to the caller.
    // Why:  with this variable set nothing may be left.
    refuse_skip_smudge(context)?;
    // What: `.join` appends a name to a path and owns the result.
    // Why:  this index holds what the checkout would write.
    let index: std::path::PathBuf = places.admin_path.join(PENDING_INDEX_NAME);
    // What: `match` takes the answer apart: the bytes, or the failure.
    // Why:  the reason names the file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = readWorktreeIndex(index); // throws "the private index cannot be read"
    // ```
    let bytes: Vec<u8> = match read_worktree_index(index.as_path()) {
        Ok(bytes) => bytes,
        Err(error) => return Err(format!("the private index cannot be read ({error})")),
    };
    let entries: Vec<Recorded> = recorded_entries(
        bytes.as_slice(),
        places.hash_length,
        "the fill's private index",
    )?;
    let format: ObjectFormat = if places.hash_length == 32 {
        ObjectFormat::Sha256
    } else {
        ObjectFormat::Sha1
    };
    // What: `let Some(x) = .. else { .. }` unwraps a present value or runs the block, which must leave.
    // Why:  replace refs, grafts and a shallow history make names mean other things, and the reader then declines.
    let Some(database) =
        ObjectDatabase::open_of_the_repository_alone(places.common_dir, None, format)
    else {
        return Err(String::from("the objects cannot be read in this process"));
    };
    // What: `.iter().map(Vec::as_slice).collect()` lends every path into a set.
    // Why:  one lookup per index entry.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wanted = new Set(paths);
    // ```
    let wanted: HashSet<&[u8]> = paths.iter().map(Vec::as_slice).collect();
    let pointers: Vec<(&Recorded, PlainPointer)> =
        pointer_entries(entries.as_slice(), &wanted, &database);
    if pointers.is_empty() {
        // What: `Ok(..)` is the success answer.
        // Why:  no large file, so no Git is asked anything.
        return Ok(HashMap::new());
    }
    let environment: Vec<(std::ffi::OsString, std::ffi::OsString)> =
        checkout_environment_with_index(
            (places.admin_path, places.clone_root),
            Some(index.as_path()),
        );
    // What: `.clone()` copies the list, because the next call takes it away.
    // Why:  two Git runs get the same variables.
    let rules: ConversionRules =
        settings_of_the_new_worktree(context, places.clone_root, environment.clone())?;
    // What: `Option<&[u8]>` is "the bytes, lent, or nothing"; the loop keeps the object name of the one entry.
    // Why:  git-lfs reads the index's `.lfsconfig` when the work tree has none.
    let mut indexed: Option<&[u8]> = None;
    for entry in &entries {
        if entry.path == b".lfsconfig" {
            indexed = Some(entry.id.as_slice());
        }
    }
    refuse_a_fetch_filter_in_lfsconfig(places.clone_root, indexed, &database)?;
    // What: `extend_from_slice` appends bytes; `push(0)` ends each name with a zero byte.
    // Why:  `git check-attr -z --stdin` reads names so, whatever they hold.
    let mut input: Vec<u8> = Vec::new();
    for (entry, _pointer) in &pointers {
        input.extend_from_slice(entry.path.as_slice());
        input.push(0);
    }
    let attributes: HashMap<Vec<u8>, PathAttributes> =
        attributes_for(context, places.clone_root, environment, input)?;
    let folder: std::fs::File = match open_root(places.clone_root) {
        Ok(folder) => folder,
        Err(error) => return Err(format!("the clone's root cannot be opened ({error})")),
    };
    let tick: Option<u64> = coarse_tick_nanos();
    let mut proven: HashMap<Vec<u8>, Proof> = HashMap::new();
    for (entry, pointer) in &pointers {
        // What: `.get` answers the value or nothing, and `match` asks the question only of a present value.
        // Why:  a path Git gives no attributes is not a large file there.
        let only_large: bool = match attributes.get(entry.path.as_slice()) {
            Some(held) => only_the_large_file_filter_converts(held, &rules),
            None => false,
        };
        if !only_large {
            continue;
        }
        if let Some(proof) =
            proof_of_the_file(&folder, (entry, pointer), (places.source_index_mtime, tick))
        {
            // What: `.insert` is `map.set`; `.clone()` makes the map own its key.
            // Why:  the map outlives the entries.
            proven.insert(entry.path.clone(), proof);
        }
    }
    return Ok(proven);
}

/// What:
///     Take out of `paths` the large files the clone already holds.
///     `paths` is handed over,
///     not lent:
///     the answer owns what is left.
///     `Decided` is returned,
///     never an error:
///     every failure leaves all the paths to Git.
/// Why:
///     The conversion write then writes only what is not already right.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leaveTheLargeFilesTheCloneHolds(context, places, paths: Buffer[]): Decided
/// ```
pub(super) fn leave_the_large_files_the_clone_holds(
    context: &GitContext,
    places: &WhereTheFillWorks<'_>,
    paths: Vec<Vec<u8>>,
) -> Decided {
    // What: `match` takes the answer apart: the map, or the reason.
    // Why:  a reason means no file is left.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let proven; try { proven = provenLargeFiles(context, places, paths); } catch (reason) { debug(TAG, reason); proven = new Map(); }
    // ```
    let proven: HashMap<Vec<u8>, Proof> = match proven_large_files(context, places, &paths) {
        Ok(found) => found,
        Err(reason) => {
            debug(TAG, format!("every path goes to Git: {reason}").as_str());
            HashMap::new()
        }
    };
    let mut decided: Decided = Decided {
        git_writes: Vec::new(),
        left_unread: 0,
        left_after_hashing: 0,
    };
    for path in paths {
        // What: `Some(&Proof::Unread)` matches a found entry by its value.
        // Why:  each path goes to exactly one of the three.
        match proven.get(path.as_slice()) {
            Some(&Proof::Unread) => decided.left_unread += 1,
            Some(&Proof::Hashed) => decided.left_after_hashing += 1,
            None => decided.git_writes.push(path),
        }
    }
    debug(
        TAG,
        format!(
            "left {} large files unread and {} after hashing them; {} paths go to Git",
            decided.left_unread,
            decided.left_after_hashing,
            decided.git_writes.len()
        )
        .as_str(),
    );
    return decided;
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "add_fill_large_files_the_clone_already_holds_tests.rs"]
mod tests;
