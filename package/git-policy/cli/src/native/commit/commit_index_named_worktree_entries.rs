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
//!  (`commit_facts.rs`), so the pass could not know which of its named paths it corrects until `git add` had staged
//!  every one of them.
//!  An entry written here holds the bytes the worktree holds, the object name those bytes hash to,
//!  and the file's own stat data,
//!  so the path is a candidate before anything is staged,
//!  and `git add` then stages only the named paths the pass left alone.
//!  Nothing here starts a program:
//!  the bytes are read, hashed and written as an index in this process,
//!  and the index is published unsynced because it is this commit's scratch file
//!  (`publish_unsynced` in `index_reset_publish.rs`).
//!
//!  What this takes, and what it leaves to `git add`:
//!  an entry the private index already holds at the path,
//!  with the plain-file mode `100644`,
//!  no mark of its own,
//!  whose worktree file is a regular file that is not executable and no larger than a bound of its own.
//!  Every other named path is left where it was:
//!  a path no entry holds may be one an ignore rule covers, and Git's own refusal of it must stand,
//!  a path the worktree no longer holds is staged as its deletion by Git,
//!  a link, an executable file and a submodule are modes Git decides,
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

/// A validated object name, for the bytes this process hashed.
use crate::candidate::candidate_object::{
    ObjectId,
    parse_object_id,
};
/// The times of the index those records came from, which the published file takes as its own.
use crate::commit::commit_index_checks::index_file_times;
/// The selection's own elements, read as the paths one command line spells them.
use crate::commit::commit_index_entries_at_named_paths::{
    layout_and_base,
    spelled_named_paths,
};
/// The layout read a pathspec mode cannot move,
/// the directory the elements are spelled from,
/// and the patterns the selection's pathspec mode makes literal.
use crate::commit::commit_selection_staging_element_words::pattern_characters_are_literal;
/// The one read of a private file.
use crate::foundation::a_record_read_with_the_reason_it_was_refused::read_regular_file;
/// The encoder of object-name bytes as hexadecimal digits.
use crate::foundation::path_bytes_in_records::hex_of_bytes;
/// The one read of a plain file, bounded, and never of a named pipe.
use crate::foundation::plain_file::read_plain_file;
/// The whole index file this rewrites:
/// every entry with its stat data,
/// and the extensions Git keeps.
use crate::index::index_full::{
    FullEntry,
    parse_full_index,
};
/// The write that reproduces what Git's own `do_write_index` writes,
/// with the trailer the format's own checksum is.
use crate::index::index_full_write::{
    Trailer,
    checksum_of,
    write_full_index,
};
/// The in-process update's publication:
/// a file staged beside the name,
/// Git's mode for an index,
/// the rename over the private one,
/// and no flush.
use crate::index::index_reset_publish::publish_unsynced;
/// The object name of bytes read as a blob, computed here and not by Git.
use crate::index::index_reset_worktree_stat_proofs::blob_name;
/// The nine stat fields one index entry records.
use crate::index::index_stat::StatData;
/// The index reader whose refusals are this write's:
/// a split index,
/// a sparse index,
/// and an extension this crate does not read are each a file Git alone may rewrite.
use crate::repo_read::repo_read_index::parse_index;
/// The object-name length the file's trailer takes.
use crate::repo_read::repo_read_object::name_length;
/// The repository's object format,
/// which decides the object-name length.
use crate::repo_read::repo_read_object_format::ObjectFormat;
use crate::transaction::transaction_git::run_git;
/// The transaction Git wrapper:
/// the context a step runs in, the request it is asked with, and the start that answers it.
use crate::transaction::transaction_git_request_and_reply_types::{
    GitContext,
    GitOutput,
    GitRequest,
};
/// `OsString` owns one whole selection element.
use std::ffi::OsString;
/// The permissions and times of a file, read from the metadata the read used.
use std::os::unix::fs::MetadataExt as _;
/// `Path` is a borrowed filesystem path.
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

/// The largest worktree file this reads to hash:
/// a file past it is left to `git add`,
/// which streams it,
/// so nothing is lost and only the saving is.
///  The bound is the crate's own for a file it reads into memory whole
/// (`plain_file::SMALL_FILE_LIMIT`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FILE_LIMIT_BYTES = SMALL_FILE_LIMIT;
/// ```
const FILE_LIMIT_BYTES: u64 = crate::foundation::plain_file::SMALL_FILE_LIMIT;

/// The mode of a plain, non-executable file, which is the only one this stages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PLAIN_FILE_MODE = 0o100644;
/// ```
const PLAIN_FILE_MODE: u32 = 0o100644;

/// The bits of a file's permissions that make Git call it executable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EXECUTABLE_BITS = 0o111;
/// ```
const EXECUTABLE_BITS: u32 = 0o111;

/// What:
///  What one preparation staged before the policies read it:
///  the selection elements whose entries this wrote,
///  and the bytes each entry names.
/// Why:
///   `git add` stages every element the pass left alone, so the caller needs the ones this took out of that start,
///  and the policies read each candidate's bytes from the list below instead of starting `git cat-file`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StagedNamedFiles = { taken: number[]; bytes: { object: ObjectId; content: Rc<[u8]> }[] };
/// ```
pub struct StagedNamedFiles {
    /// The indices of the selection's elements whose entries this wrote, in the selection's order.
    pub(crate) taken: Vec<usize>,
    /// The repository-relative path each of the selection's elements spells, in the selection's order,
    /// and empty when this route is not taken at all.
    pub(crate) spelled: Vec<Vec<u8>>,
    /// The bytes each written entry names,
    /// by object name.
    pub(crate) bytes: Vec<(ObjectId, Rc<[u8]>)>,
    /// The commit's own pack,
    /// which holds the worktree's bytes now and takes a pass's corrected bytes as it learns them,
    /// and which no selection this route declined has at all.
    pub(crate) pack: Option<crate::commit::commit_objects_pack::Pack>,
}

impl StagedNamedFiles {
    /// What:
    ///  Nothing staged before the policies: the route today's `git add` takes.
    /// Why:
    ///   A retry, a selection of patterns and every decline answer with this,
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
            bytes: Vec::new(),
            pack: None,
        };
    }

    /// What:
    /// What:
    ///  Whether this route was taken at all: some element's entry was written here.
    /// Why:
    ///   The caller asks nothing further of an answer that took nothing, and stages the whole selection as before.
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
    ///   A link, an executable file, a path the worktree no longer holds and a path no entry holds are staged by
    ///  `git add` exactly as before,
    ///  and before the policies run, so each is a candidate too.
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
///  One named file's bytes and the stat data the index records for it,
///  or nothing when this route leaves the file to `git add`.
/// Why:
///   A link, a directory, an executable file, an absent one and a file past the bound are each a mode or a read only
///  Git answers,
///  so each answers with nothing here and costs the start that answered before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const found = symlinkMetadata(file); if (!found.isFile() || (found.mode & 0o111) !== 0) return undefined;
/// const bytes = readPlainFile(file, FILE_LIMIT_BYTES); return { bytes, stat: statDataOf(found) };
/// ```
fn plain_file_at(file: &Path) -> Option<(Vec<u8>, StatData)> {
    let found: std::fs::Metadata = std::fs::symlink_metadata(file).ok()?;
    if !found.is_file() {
        return None;
    }
    // The permission bits and the times are read from the metadata the read used rather than from a second look,
    // so a file that moves between the two cannot be recorded as it was not.
    if found.mode() & EXECUTABLE_BITS != 0 {
        return None;
    }
    let stat: StatData = stat_data_of(&found);
    let bytes: Vec<u8> = read_plain_file(file, FILE_LIMIT_BYTES).ok()?;
    return Some((bytes, stat));
}

/// What:
///  The nine stat fields an index entry records,
///  each cut to the 32 bits an entry stores.
/// Why:
///   The entry written here must describe the file Git would have hashed,
///  so the refresh of the private index finds it current and hashes nothing
///  (`commit_index_stat_staleness.rs`),
///  and the fields are the ones `StatData` names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stat = { ctimeSec, ctimeNsec, mtimeSec, mtimeNsec, dev, ino, uid, gid, size };
/// ```
fn stat_data_of(metadata: &std::fs::Metadata) -> StatData {
    return StatData {
        ctime_sec: metadata.ctime() as u32,
        ctime_nsec: metadata.ctime_nsec() as u32,
        mtime_sec: metadata.mtime() as u32,
        mtime_nsec: metadata.mtime_nsec() as u32,
        dev: metadata.dev() as u32,
        ino: metadata.ino() as u32,
        uid: metadata.uid(),
        gid: metadata.gid(),
        size: metadata.size() as u32,
    };
}

/// What:
///  The entry one index path's file is staged as,
///  or nothing when this route leaves that path to `git add`.
/// Why:
///   An entry the index does not hold may be a path an ignore rule covers,
///  and Git's refusal of it is the command line's answer;
///  an entry whose mode is not the plain-file one is a link, an executable file or a submodule,
///  which Git decides,
///  and an entry carrying a mark of its own (assume-valid, skip-worktree or a merge stage) is one a commit takes
///  another way.
///  The mode and the marks are the entry's own, so what this writes changes the object and the stat data and nothing
///  else, and a repository whose `core.fileMode` is off keeps the mode its index recorded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const held = entries.find((entry) => entry.path === path); if (!held || held.mode !== PLAIN_FILE_MODE || held.flags !== 0 || held.extended !== 0) return undefined;
/// ```
fn entry_for(
    held: &[FullEntry],
    path: &[u8],
    object: &[u8],
    stat: StatData,
) -> Option<FullEntry> {
    let at: usize = held
        .binary_search_by_key(&path, |entry| {
            return entry.path.as_slice();
        })
        .ok()?;
    let found: &FullEntry = held.get(at)?;
    if found.mode != PLAIN_FILE_MODE
        || found.flags != 0
        || found.extended != 0
        || found.stage() != 0
    {
        return None;
    }
    return Some(FullEntry {
        stat,
        mode: found.mode,
        id: object.to_vec(),
        flags: 0,
        extended: 0,
        path: found.path.clone(),
        monitor_valid: false,
    });
}

/// What:
///  What Git itself would do to a named file's bytes before storing them.
/// Why:
///  A clean filter rewrites them, a line-ending attribute may, and a path either way is left to `git add`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Rewrite = 'asItStands' | 'filtered' | 'maybeLineEndings';
/// ```
#[derive(Clone, Copy, Eq, PartialEq)]
enum Rewrite {
    /// Git would store the worktree's bytes.
    AsItStands,
    /// A clean filter rewrites them, whatever they hold.
    Filtered,
    /// A line-ending attribute applies, so Git may rewrite them when they hold a carriage return.
    MaybeLineEndings,
}

/// What:
///  The paths among `spelled` that Git itself would store as other bytes than the worktree holds:
///  a path a clean filter rewrites, and a path whose `text` or `eol` attribute lets Git change its line endings and
///  whose bytes hold a carriage return.
/// Why:
///  This staging writes the bytes it reads, and Git's own `git add` would run the filter first,
///  so a path whose stored bytes differ from the worktree's is left to `git add` and keeps today's answer.
///  One `git check-attr` start answers the whole selection,
///  which is the same question Git asks for itself.
///  A start that fails, and an attribute this reader does not understand, decline the whole route:
///  the commit then takes the path it took before this staging existed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rows = await git(['check-attr', '-z', '--stdin', 'filter', 'text', 'eol'], { input: spelled });
/// return rows.filter(([path, attr, value]) => attr === 'filter' ? named(value) : (attr !== 'filter' && set(value)));
/// ```
fn paths_git_would_rewrite(
    context: &GitContext,
    cwd: &Path,
    real_index: &Path,
    spelled: &[Vec<u8>],
) -> Option<std::collections::BTreeMap<Vec<u8>, Rewrite>> {
    if spelled.is_empty() {
        return Some(std::collections::BTreeMap::new());
    }
    // What: the attribute names stand before no `--`, because `--stdin` reads the paths and Git refuses the form that
    //  names attributes after one (`error: No attribute specified`).
    // Why:  this is the one spelling that answers for a list of paths in one start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // git(['check-attr', '-z', '--stdin', 'filter', 'text', 'eol'], { input: paths })
    // ```
    let arguments: Vec<OsString> = ["check-attr", "-z", "--stdin", "filter", "text", "eol"]
        .iter()
        .map(OsString::from)
        .collect();
    let mut request: GitRequest = crate::commit::private_index_request::indexed_request(
        context,
        cwd,
        arguments.as_slice(),
        Some(real_index),
        None,
    );
    let mut input: Vec<u8> = Vec::new();
    for path in spelled {
        input.extend_from_slice(path.as_slice());
        input.push(0);
    }
    request.input = Some(input);
    let output: GitOutput = run_git(context, &request).ok()?;
    if !output.succeeded() {
        return None;
    }
    let mut fields: Vec<&[u8]> = Vec::new();
    for field in output.stdout.split(|byte| return *byte == 0) {
        if field.is_empty() && fields.is_empty() {
            continue;
        }
        fields.push(field);
    }
    let mut verdicts: std::collections::BTreeMap<Vec<u8>, Rewrite> =
        std::collections::BTreeMap::new();
    let mut at: usize = 0;
    while at + 2 < fields.len() {
        let path: Vec<u8> = fields[at].to_vec();
        let attribute: &[u8] = fields[at + 1];
        let value: &[u8] = fields[at + 2];
        at += 3;
        let entry: &mut Rewrite = verdicts.entry(path).or_insert(Rewrite::AsItStands);
        let asked: bool = value != b"unspecified";
        if attribute == b"filter" && asked && value != b"unset" {
            *entry = Rewrite::Filtered;
            continue;
        }
        if (attribute == b"text" || attribute == b"eol") && asked && *entry == Rewrite::AsItStands {
            *entry = Rewrite::MaybeLineEndings;
        }
    }
    return Some(verdicts);
}

/// What:
///  Writes one entry per named worktree file this route takes into the private index,
///  and answers with the elements it took and the bytes each entry names.
/// Why:
///   The policies read a candidate only when the private index holds an entry for it against the recorded base,
///  so this is what lets the pass know a correction before `git add` stages anything.
/// Then `git add` stages the named paths the pass left alone, and the corrected entries are written over the ones
///  here by the pass's own two starts.
///  Every decline answers `StagedNamedFiles::none()`, and the caller then stages the whole selection as before:
///  a selection of anything but single files, a layout this reader cannot answer for, a captured index whose times
///  cannot be read (which the publication would otherwise date by its own write, and Git would then hash every file
///  it wrote),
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
    let mut replacements: Vec<FullEntry> = Vec::new();
    let mut taken: Vec<usize> = Vec::new();
    let mut seeded: Vec<(ObjectId, Rc<[u8]>)> = Vec::new();
    let mut written: Vec<Vec<u8>> = Vec::new();
    let mut contents: Vec<Vec<u8>> = Vec::new();
    for (at, element) in elements.iter().enumerate() {
        let Some(path) = spelled.get(at) else {
            continue;
        };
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
        if written
            .iter()
            .any(|seen| return seen.as_slice() == path.as_slice())
        {
            continue;
        }
        written.push(path.clone());
        replacements.push(entry);
        taken.push(at);
        seeded.push((name, Rc::from(content.as_slice())));
        contents.push(content);
    }
    if replacements.is_empty() {
        return StagedNamedFiles::none();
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
    let mut pack: crate::commit::commit_objects_pack::Pack =
        crate::commit::commit_objects_pack::Pack::new(objects, format);
    if !pack.add(contents.as_slice()) || !pack.write() {
        return StagedNamedFiles::none();
    }
    let mut held: Vec<FullEntry> = std::mem::take(&mut whole.entries);
    for entry in &replacements {
        if let Ok(at) = held.binary_search_by_key(&entry.path.as_slice(), |each| {
            return each.path.as_slice();
        }) {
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
        bytes: seeded,
        pack: Some(pack),
    };
}

/// Controls for the decisions this file makes stay out of the release executable.
#[cfg(test)]
#[path = "commit_index_named_worktree_entries_tests.rs"]
mod tests;
