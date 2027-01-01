//! What:
//!  The named worktree files an explicit-path commit writes into its private index in process,
//!  before any `git add` runs,
//!  and the bytes each entry it wrote names.
//! Why:
//!  A commit that corrects a file it names read and hashed that file twice inside one commit:
//!  once in the `git add` that staged it,
//!  and once in the pass that rewrote its entry.
//!  The pass can only propose anything about a path that is a candidate,
//!  and a candidate is an entry of the private index against the recorded base
//!  (`commit_facts.rs`),
//!  so the pass could not know which of its named paths it corrects until `git add` had staged every one of them.
//!  An entry written here holds the bytes the worktree holds,
//!  the object name those bytes hash to,
//!  and the file's own stat data,
//!  so the path is a candidate before anything is staged,
//!  and `git add` then stages only the named paths the pass left alone.
//!  Nothing here starts a program:
//!  the bytes are read,
//!  hashed and written as an index in this process,
//!  and the index is published unsynced because it is this commit's scratch file
//!  (`publish_unsynced` in `index_reset_publish.rs`).
//!
//!  What this takes,
//!  and what it leaves to `git add`:
//!  an entry the private index already holds at the path,
//!  with the plain-file mode `100644`,
//!  no mark of its own,
//!  whose worktree file is a regular file that is not executable and no larger than a bound of its own.
//!  Every other named path is left where it was:
//!  a path no entry holds may be one an ignore rule covers,
//!  and Git's own refusal of it must stand,
//!  a path the worktree no longer holds is staged as its deletion by Git,
//!  a link,
//!  an executable file and a submodule are modes Git decides,
//!  and an element that names a directory or a pattern is a pathspec only Git resolves.
//!  A path Git itself would store as other bytes than the worktree holds is asked of Git in one `git check-attr`
//!  start over the whole selection and left to `git add`,
//!  which runs the filter and stores what Git stores:
//!  a path whose `filter` attribute names a clean filter,
//!  and a path whose `text` or `eol` attribute lets Git change its line endings while its bytes hold a carriage return.
//!  That keeps the give-up the owner's answer of 2026-12-07 records from being taken
//!  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
//!  "The 10,000-file commit is built inside the cost rule").
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // entries = readIndex(commitIndex); for (const path of spelled) { const bytes = read(fileAt(path));
//! //  const object = blobName(bytes); replaceEntry(entries, path, { object, stat: statOf(fileAt(path)) }); }
//! // publishUnsynced(commitIndex, writeIndex(entries), capturedTimes); return { taken, bytesByObject };
//! ```

/// A validated object name,
/// for the bytes this process hashed.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::object_names_and_modes::{
    ObjectId,
    parse_object_id,
};
/// The times of the index those records came from,
/// which the published file takes as its own.
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_index_checks::index_file_times;
/// The selection's own elements,
/// read as the paths one command line spells them.
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_index_entries_at_named_paths::{
    layout_and_base,
    spelled_named_paths,
};
/// The named paths Git itself would store as other bytes than the worktree holds.
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_index_named_worktree_entries_paths_git_would_rewrite::{
    Rewrite,
    attribute_rules_changed,
    paths_git_would_rewrite,
};
/// The plain files this route takes,
/// and the index entry each is written as.
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_index_named_worktree_entries_plain_files::{
    entry_for,
    plain_file_at,
};
/// The layout read a pathspec mode cannot move,
/// the directory the elements are spelled from,
/// and the patterns the selection's pathspec mode makes literal.
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_selection_staging_element_words::pattern_characters_are_literal;
/// The one read of a private file.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_read_with_the_reason_it_was_refused::read_regular_file;
/// The encoder of object-name bytes as hexadecimal digits.
use crate::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records::hex_of_bytes;
/// The whole index file this rewrites:
/// every entry with its stat data,
/// and the extensions Git keeps.
use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::the_whole_index_in_memory::{
    FullEntry,
    parse_full_index,
};
/// The write that reproduces what Git's own `do_write_index` writes,
/// with the trailer the format's own checksum is.
use crate::reading_what_git_saved_on_disk::writing_the_whole_index_file_as_git_writes_it::index_full_write::{
    Trailer,
    checksum_of,
    write_full_index,
};
/// The in-process update's publication:
/// a file staged beside the name,
/// Git's mode for an index,
/// the rename over the private one,
/// and no flush.
use crate::the_background_commit_helper::landing_commits::index_reset_publish::publish_unsynced;
/// The object name of bytes read as a blob,
/// computed here and not by Git.
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::blob_name::blob_name;
/// The index reader whose refusals are this write's:
/// a split index,
/// a sparse index,
/// and an extension this crate does not read are each a file Git alone may rewrite.
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::index_entries::parse_index;
/// The object-name length the file's trailer takes.
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::object_shapes_and_zlib::name_length;
/// The repository's object format,
/// which decides the object-name length.
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat;
/// The transaction Git wrapper:
/// the context a step runs in.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
/// `OsString` owns one whole selection element.
use std::ffi::OsString;
/// `Path` and `PathBuf` are a borrowed and an owned filesystem path.
use std::path::{
    Path,
    PathBuf,
};
/// `Rc<[u8]>` is the shared read-only byte list the candidate store remembers.
use std::rc::Rc;

/// The largest private index file this rewrites:
/// the bound every in-process index write of this crate takes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const INDEX_LIMIT_BYTES = 1 << 30;
/// ```
const INDEX_LIMIT_BYTES: u64 = 1 << 30;

/// What:
///  What one preparation staged before the policies read it:
///  the selection elements whose entries this wrote,
///  and the bytes each entry names.
/// Why:
///   `git add` stages every element the pass left alone,
///  so the caller needs the ones this took out of that start,
///  and the policies read each candidate's bytes from the list below instead of starting `git cat-file`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StagedNamedFiles = { taken: number[]; bytes: { object: ObjectId; content: Rc<[u8]> }[] };
/// ```
pub struct StagedNamedFiles {
    /// The indices of the selection's elements whose entries this wrote,
    /// in the selection's order.
    pub(crate) taken: Vec<usize>,
    /// The repository-relative path each of the selection's elements spells,
    /// in the selection's order,
    /// and empty when this route is not taken at all.
    pub(crate) spelled: Vec<Vec<u8>>,
    /// The selection elements that must be staged with `git add --renormalize`,
    /// because a changed `.gitattributes` rewrites them and their index entry still matches their stat data.
    pub(crate) renormalize: Vec<usize>,
    /// Whether any `.gitattributes` above a named rewritten path differs from the base index's entry.
    pub(crate) attribute_rules_changed: bool,
    /// The bytes each written entry names,
    /// by object name.
    pub(crate) bytes: Vec<(ObjectId, Rc<[u8]>)>,
    /// The commit's own pack,
    /// which holds the worktree's bytes now and takes a pass's corrected bytes as it learns them,
    /// and which no selection this route declined has at all.
    pub(crate) pack: Option<crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_objects_pack::Pack>,
}

impl StagedNamedFiles {
    /// What:
    ///  Nothing staged before the policies:
    ///  the route today's `git add` takes.
    /// Why:
    ///   A retry,
    ///  a selection of patterns and every decline answer with this,
    ///  and a caller never has to ask whether there is a list.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static none() { return { taken: [], bytes: [] }; }
    /// ```
    pub(crate) fn none() -> Self {
        return StagedNamedFiles {
            taken: Vec::new(),
            spelled: Vec::new(),
            renormalize: Vec::new(),
            attribute_rules_changed: false,
            bytes: Vec::new(),
            pack: None,
        };
    }

    /// What:
    /// What:
    ///  Whether this route was taken at all:
    /// some element's entry was written here.
    /// Why:
    ///   The caller asks nothing further of an answer that took nothing,
    /// and stages the whole selection as before.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// get isTaken() { return this.spelled.length !== 0; }
    /// ```
    pub(crate) fn is_taken(&self) -> bool {
        return !self.spelled.is_empty();
    }

    /// What:
    ///  The elements this route left to `git add` because their file is a mode only Git decides.
    /// Why:
    ///   A link,
    ///  an executable file,
    ///  a path the worktree no longer holds and a path no entry holds are staged by `git add` exactly as before,
    ///  and before the policies run,
    ///  so each is a candidate too.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// get untaken() { return this.spelled.map((_, at) => at).filter((at) => !this.taken.includes(at)); }
    /// ```
    pub(crate) fn untaken(&self) -> Vec<usize> {
        let mut rest: Vec<usize> = Vec::with_capacity(self.spelled.len());
        for at in 0..self.spelled.len() {
            if self.taken.contains(&at) {
                continue;
            }
            rest.push(at);
        }
        return rest;
    }
}

/// What:
///  Writes one entry per named worktree file this route takes into the private index,
///  and answers with the elements it took and the bytes each entry names.
/// Why:
///   The policies read a candidate only when the private index holds an entry for it against the recorded base,
///  so this is what lets the pass know a correction before `git add` stages anything.
/// Then `git add` stages the named paths the pass left alone,
///  and the corrected entries are written over the ones here by the pass's own two starts.
///  Every decline answers `StagedNamedFiles::none()`,
///  and the caller then stages the whole selection as before:
///  a selection of anything but single files,
///  a layout this reader cannot answer for,
///  a captured index whose times cannot be read (which the publication would otherwise date by its own write,
///  and Git would then hash every file it wrote),
///  an index this reader cannot take,
///  and a file this process cannot read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const staged = writeNamedWorktreeEntries({...}); // { taken, bytes } or nothing
/// ```
pub(crate) fn write_named_worktree_entries(
    context: &GitContext,
    cwd: &Path,
    index: &Path,
    captured_index: &Path,
    objects: &Path,
    elements: &[&OsString],
) -> StagedNamedFiles {
    if elements.is_empty() {
        return StagedNamedFiles::none();
    }
    let Some((layout, base)) = layout_and_base(context, cwd) else {
        return StagedNamedFiles::none();
    };
    let literal: bool = pattern_characters_are_literal(context);
    let Some(spelled) =
        spelled_named_paths(elements, base.as_path(), layout.prefix.as_slice(), literal)
    else {
        return StagedNamedFiles::none();
    };
    // The private index is dated by the times of the copy its own records came from, as the additions carry dates it:
    //  an index dated by its own write is newer than every record, and Git hashes a record that is not older than the
    //  index file's own date (`is_racy_stat` in Git's `read-cache.c`).
    let Some(times) = index_file_times(captured_index) else {
        return StagedNamedFiles::none();
    };
    let format: ObjectFormat = layout.object_format;
    // What: which of these paths Git would store as other bytes than the worktree holds.
    // Why:  the staging writes the bytes it read, so a filtered path is left to `git add`, which filters them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rewrites = pathsGitWouldRewrite(cwd, realIndex, spelled); if (!rewrites) return StagedNamedFiles.none();
    // ```
    let Some(rewrites) = paths_git_would_rewrite(context, cwd, captured_index, spelled.as_slice())
    else {
        return StagedNamedFiles::none();
    };
    let Ok(bytes) = read_regular_file(index, INDEX_LIMIT_BYTES) else {
        return StagedNamedFiles::none();
    };
    // A split index, a sparse index and a required extension this crate does not read are files whose entries this
    //  reader would leave out of its answer, so each declines.
    let Some(_whole) = parse_index(bytes.as_slice(), format) else {
        return StagedNamedFiles::none();
    };
    let Some(mut whole) = parse_full_index(bytes.as_slice(), name_length(format)) else {
        return StagedNamedFiles::none();
    };
    let rules_changed: bool = attribute_rules_changed(
        layout.worktree_root.as_path(),
        whole.entries.as_slice(),
        spelled.as_slice(),
        &rewrites,
    );
    let mut renormalize: Vec<usize> = Vec::new();
    let mut replacements: Vec<FullEntry> = Vec::new();
    let mut taken: Vec<usize> = Vec::new();
    let mut seeded: Vec<(ObjectId, Rc<[u8]>)> = Vec::new();
    let mut written: Vec<Vec<u8>> = Vec::new();
    let mut contents: Vec<Vec<u8>> = Vec::new();
    for (at, element) in elements.iter().enumerate() {
        let Some(path) = spelled.get(at) else {
            continue;
        };
        let rewrite: Rewrite = rewrites
            .get(path.as_slice())
            .copied()
            .unwrap_or(Rewrite::AsItStands);
        let tracked: bool = whole
            .entries
            .binary_search_by_key(&path.as_slice(), entry_path)
            .is_ok();
        if rules_changed && tracked && rewrite != Rewrite::AsItStands {
            renormalize.push(at);
            continue;
        }
        let file: PathBuf = base.join(element.as_os_str());
        let Some((content, stat)) = plain_file_at(file.as_path()) else {
            continue;
        };
        // What: a path Git would store as other bytes keeps today's path, `git add`, which runs the filter.
        // Why:  the staging stores what it read, so taking such a path would land bytes native Git never stores.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (rewrites.get(path) === 'filtered' || (rewrites.get(path) === 'maybeLineEndings' && content.includes(0x0d))) continue;
        // ```
        match rewrites.get(path.as_slice()) {
            Some(Rewrite::Filtered) => continue,
            Some(Rewrite::MaybeLineEndings) if content.contains(&b'\r') => continue,
            _unasked_or_as_it_stands => {}
        }
        let object: Vec<u8> = blob_name(content.as_slice(), format);
        let Some(entry) = entry_for(
            whole.entries.as_slice(),
            path.as_slice(),
            object.as_slice(),
            stat,
        ) else {
            continue;
        };
        let Some(name) = parse_object_id(hex_of_bytes(object.as_slice()).as_bytes()) else {
            continue;
        };
        // A path the command line spells twice is one entry, and the tree holds it once.
        let mut seen = false;
        for known in &written {
            if known.as_slice() == path.as_slice() {
                seen = true;
                break;
            }
        }
        if seen {
            continue;
        }
        written.push(path.clone());
        replacements.push(entry);
        taken.push(at);
        seeded.push((name, Rc::from(content.as_slice())));
        contents.push(content);
    }
    if replacements.is_empty() {
        if renormalize.is_empty() && !rules_changed {
            return StagedNamedFiles::none();
        }
        return StagedNamedFiles {
            taken,
            spelled,
            renormalize,
            attribute_rules_changed: rules_changed,
            bytes: seeded,
            pack: None,
        };
    }
    // What: the cache tree and the untracked cache of the directories these paths sit in are no longer true.
    // Why:  a cache tree names the tree of a directory whose entries changed, and a tree written from it would leave
    //  the paths out.
    for entry in &replacements {
        if let Some(tree) = whole.cache_tree.as_mut() {
            tree.invalidate(entry.path.as_slice());
        }
        if let Some(cache) = whole.untracked.as_mut() {
            cache.invalidate_path(entry.path.as_slice());
        }
    }
    // What: the blobs these entries name, written into this commit's pack before the index that names them is
    //  published, and the pack kept so that a pass's corrected bytes join the same one.
    // Why:  `git write-tree` refuses an index that names an object no store holds, and this is the one write that
    //  makes them exist; a pack that cannot be written leaves the whole selection to `git add`, which writes the same
    //  blobs as loose objects and costs the start this step was meant to remove.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pack = new Pack(objects, format); if (!pack.add(contents) || !pack.write()) return StagedNamedFiles.none();
    // ```
    let mut pack: crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_objects_pack::Pack =
        crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_objects_pack::Pack::new(objects, format);
    if !pack.add(contents.as_slice()) || !pack.write() {
        return StagedNamedFiles::none();
    }
    let mut held: Vec<FullEntry> = std::mem::take(&mut whole.entries);
    for entry in &replacements {
        if let Ok(at) = held.binary_search_by_key(&entry.path.as_slice(), entry_path) {
            held[at] = entry.clone();
        }
    }
    whole.entries = held;
    let hash: fn(&[u8]) -> Vec<u8> = checksum_of(format);
    let Some(written_index) = write_full_index(&whole, &hash, Trailer::Hashed) else {
        return StagedNamedFiles::none();
    };
    if publish_unsynced(index, written_index.as_slice(), 0, Some(times)).is_err() {
        return StagedNamedFiles::none();
    }
    return StagedNamedFiles {
        taken,
        spelled,
        renormalize,
        attribute_rules_changed: rules_changed,
        bytes: seeded,
        pack: Some(pack),
    };
}

/// What:
///  The path bytes of one full index entry.
/// Why:
///  `binary_search_by_key` asks a named function rather than a closure this crate cannot keep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function entryPath(entry: FullEntry): Uint8Array {
///   return entry.path;
/// }
/// ```
fn entry_path(entry: &FullEntry) -> &[u8] {
    return entry.path.as_slice();
}

/// Controls for the decisions this file makes stay out of the release executable.
#[cfg(test)]
#[path = "commit_index_named_worktree_entries_tests.rs"]
mod tests;
