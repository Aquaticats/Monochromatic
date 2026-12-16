//! What:
//!  The entries two index files hold at the paths a named selection spells,
//!  read in process,
//!  and nothing at all when this reader cannot answer.
//! Why:
//!  The staged-deletion question (`commit_staged_deletions.rs`) and the staged-additions question
//!  (`commit_staged_additions.rs`) both ask about the same named paths and the same real index,
//!  and a selection of 20,000 names pays a Git start over every chunk of them for each question.
//!  Both answers are in the bytes this command already holds:
//! a path the real index holds no entry at is the only kind that can carry a staged deletion,
//!  and a path the real index holds while the base index does not is an addition.
//!  So one reading of each index answers both,
//!  and Git is asked only where this reader declines:
//!  an element that names no single file (a directory,
//!  a pattern or a pathspec mode),
//!  a layout it cannot read,
//!  an index it cannot read or parse,
//!  or an entry at a merge stage.
//!  A decline costs the Git start that answered before and never a wrong answer.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const held = entriesByPath(realIndex, format); const base = entriesByPath(baseIndex, format);
//! // const additions = names.filter((path) => held.has(path) && !base.has(path));
//! ```

/// What:
///  Whether one byte of an object name is the zero byte a null name is made of.
/// Why:
///   A named predicate keeps the scan free of a closure,
///  and a null object name is the one an index-info record cannot carry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isZeroByte = (byte: number) => byte === 0;
/// ```
fn is_zero_byte(byte: &u8) -> bool {
    return *byte == 0;
}

/// The record of one staged addition,
///  which is the answer the additions question gives,
///  with the stat data the real index recorded for it.
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_carried_additions::{
    CarriedAddition,
    CarriedAdditions,
};
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_selection_staging::pathspec_base;
/// The selection's own elements,
///  read as the paths one command line spells them.
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_selection_staging_element_words::{
    names_one_file,
    pattern_characters_are_literal,
};
/// The one read of an index file,
///  and the reasons it refuses.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_read_with_the_reason_it_was_refused::{
    ReadRefusal,
    read_regular_file,
};
/// The whole index file reader,
///  whose entries carry the stat data a carried addition takes.
use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::the_whole_index_in_memory::{
    FullEntry,
    parse_full_index,
};
/// The index parser and its entry.
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::index_entries::{
    IndexEntry,
    parse_index,
};
/// The repository layout and the object format it names.
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repository_location_without_git::RepoLayout;
/// The same layout read beside an environment that sets a pathspec mode,
///  which none of the four mode variables can move.
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_layout_beside_a_pathspec_mode::read_layout_ignoring_pathspec_modes;
/// The length of one object name in the repository's hash.
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::object_shapes_and_zlib::name_length;
/// The context a question runs in:
///  the real Git and the caller's environment additions.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
/// `BTreeMap<K, V>` keeps its keys sorted,
/// which is the path order Git writes an index in.
use std::collections::BTreeMap;
/// `OsString` owns one whole element of the selection.
use std::ffi::OsString;
/// `Path` is a borrowed filesystem path.
use std::path::Path;

/// The largest index file this reads.
///  The same bound the ignored-path question's own index read takes
/// (`INDEX_LIMIT_BYTES` in `commit_named_ignored_files.rs`),
/// and the one every in-process index read of this crate takes.
const INDEX_LIMIT_BYTES: u64 = 1 << 30;

/// What:
///  The entries one index file holds,
///  each under its own path,
/// and `None` when this reader cannot answer for that file.
/// Why:
///   A missing index is a repository nothing was ever staged in,
///  which holds no entry and is an answer;
///  an index this reader cannot open or does not read as Git writes it is a decline,
///  because a wrong entry would carry wrong content into a commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const held = entriesByPath(index, layout.objectFormat); // Map<Buffer, IndexEntry> | undefined
/// ```
fn entries_by_path(
    index: &Path,
    format: crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat,
) -> Option<BTreeMap<Vec<u8>, IndexEntry>> {
    let bytes: Vec<u8> = match read_regular_file(index, INDEX_LIMIT_BYTES) {
        Ok(bytes) => bytes,
        Err(ReadRefusal::Missing) => Vec::new(),
        Err(_) => return None,
    };
    // An index this parser does not read as Git writes one is a decline, and the `?` is that answer.
    let entries: Vec<IndexEntry> = parse_index(bytes.as_slice(), format)?;
    let mut held: BTreeMap<Vec<u8>, IndexEntry> = BTreeMap::new();
    for entry in entries {
        // The path is the key and the entry keeps its own copy, so the map answers a lookup and a caller reads the mode.
        let path: Vec<u8> = entry.path.clone();
        held.insert(path, entry);
    }
    return Some(held);
}

/// What:
///  The entries one index file holds,
///  each under its own path,
///  with its stat data,
/// and `None` when this reader cannot answer for that file.
/// Why:
///   The additions question answers with entries that a carry writes into the private index,
///  and such an entry holds the stat data the real index recorded beside the mode and the object name;
///  the same refusals as the reader beside this one apply,
///  because a file this one reads differently would carry wrong content into a commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const held = fullEntriesByPath(index, layout.objectFormat); // Map<Buffer, FullEntry> | undefined
/// ```
fn full_entries_by_path(
    index: &Path,
    format: crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat,
) -> Option<BTreeMap<Vec<u8>, FullEntry>> {
    let bytes: Vec<u8> = match read_regular_file(index, INDEX_LIMIT_BYTES) {
        Ok(bytes) => bytes,
        Err(ReadRefusal::Missing) => Vec::new(),
        Err(_) => return None,
    };
    // What: the refusals of the crate's other index reader come first: a split index, a sparse index and a required
    //  extension this crate does not read.
    // Why:  the whole-index reader keeps every extension it does not understand as one it may ignore, so a split index
    //  reads there as the few entries its own file holds; asking the other reader first makes such a file a decline,
    //  as it is today.
    let _whole = parse_index(bytes.as_slice(), format)?;
    // A file the whole-index reader does not read as Git writes one is a decline, and the `?` is that answer.
    let reading = parse_full_index(bytes.as_slice(), name_length(format))?;
    let mut held: BTreeMap<Vec<u8>, FullEntry> = BTreeMap::new();
    for entry in reading.entries {
        // The path is the key and the entry keeps its own copy, so the map answers a lookup and a caller reads its stat.
        let path: Vec<u8> = entry.path.clone();
        held.insert(path, entry);
    }
    return Some(held);
}

/// What:
///  The top-relative path each element of the selection spells,
///  or nothing when one of them is not a single file's name here.
/// Why:
///  An index holds paths relative to the top of the worktree,
///  while a command line spells them from the directory it runs in;
///  a directory,
///  a pattern or a pathspec mode names more than one path and is Git's to match,
///  so this reader answers only for a list of exact names.
///  An element whose bytes cannot be a path on this platform is a decline too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const spelled = elements.map((each) => namesOneFile(base, each, literal) ? Buffer.concat([prefix, each]) : undefined);
/// ```
pub(crate) fn spelled_named_paths(
    elements: &[&OsString],
    base: &Path,
    prefix: &[u8],
    literal: bool,
) -> Option<Vec<Vec<u8>>> {
    let mut paths: Vec<Vec<u8>> = Vec::with_capacity(elements.len());
    for element in elements {
        if !names_one_file(base, element.as_os_str(), literal) {
            return None;
        }
        let mut path: Vec<u8> = Vec::with_capacity(prefix.len() + element.as_encoded_bytes().len());
        path.extend_from_slice(prefix);
        path.extend_from_slice(element.as_encoded_bytes());
        paths.push(path);
    }
    return Some(paths);
}

/// What:
///  The layout this question can read,
///  and the directory its elements are spelled from.
/// Why:
///   The reading of the layout is the one a pathspec mode cannot move,
///  and the base the elements are spelled from is the directory Git itself reads a relative pathspec from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const layout = readLayoutIgnoringPathspecModes(cwd, overlay); if (!layout) return undefined;
/// return { layout, base: pathspecBase(cwd, layout.worktreeRoot) };
/// ```
pub(crate) fn layout_and_base(
    context: &GitContext,
    cwd: &Path,
) -> Option<(RepoLayout, std::path::PathBuf)> {
    let overlay: Vec<(OsString, OsString)> = crate::reading_what_git_saved_on_disk::asking_the_real_git_which_settings_files_it_reads::git_system_config::with_real_git(
        context.overlay.as_slice(),
        context.real_git.as_path(),
    );
    let layout: RepoLayout = read_layout_ignoring_pathspec_modes(cwd, overlay.as_slice())?;
    let base: std::path::PathBuf = pathspec_base(cwd, layout.worktree_root.as_path());
    return Some((layout, base));
}

/// What:
///  Whether the real index holds an entry at every named path of the selection,
///  and `false` whenever this reader cannot say.
/// Why:
///  A staged deletion is the base holding a path the index does not,
///  so an index entry at that path proves there is none;
///  every named path answered is the whole question and starts no Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const held = entriesByPath(realIndex, layout.objectFormat); return held && spelled.every((path) => held.get(path)?.stage === 0);
/// ```
pub(crate) fn every_named_path_is_held(
    context: &GitContext,
    cwd: &Path,
    real_index: &Path,
    elements: &[&OsString],
) -> bool {
    let Some((layout, base)) = layout_and_base(context, cwd) else {
        return false;
    };
    let literal: bool = pattern_characters_are_literal(context);
    let Some(spelled) =
        spelled_named_paths(elements, base.as_path(), layout.prefix.as_slice(), literal)
    else {
        return false;
    };
    let Some(held) = entries_by_path(real_index, layout.object_format) else {
        return false;
    };
    for path in &spelled {
        match held.get(path) {
            Some(entry) if entry.stage == 0 => {}
            _ => return false,
        }
    }
    return true;
}

/// What:
///  The named paths the real index holds as additions against the base index,
///  each with the stat data the real index recorded,
///  in the order Git writes an index in,
///  and `None` when this reader cannot answer.
/// Why:
///  An addition is a path the base index holds no entry at and the real index does,
///  and the base index is the one this commit already reset to the base;
///  each answer carries the mode,
///  the object name and the stat data the real index holds,
///  which is what the carry writes into the private index before `git add` refreshes it.
///  The order is the index's own and never the command line's:
///  a commit's tree is written in the order the private index holds its entries,
///  so a carried list in the caller's order landed a tree Git reports as sorted wrongly (issue 6931).
///  A path at a merge stage is a decline:
///  the entry that stage holds is not the one a commit takes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const base = fullEntriesByPath(baseIndex, format); const held = fullEntriesByPath(realIndex, format);
/// return spelled.filter((path) => held.get(path) && !base.has(path));
/// ```
pub(crate) fn additions_at_named_paths(
    context: &GitContext,
    cwd: &Path,
    real_index: &Path,
    base_index: &Path,
    elements: &[&OsString],
) -> Option<CarriedAdditions> {
    let (layout, base) = layout_and_base(context, cwd)?;
    let literal: bool = pattern_characters_are_literal(context);
    let mut spelled: Vec<Vec<u8>> =
        spelled_named_paths(elements, base.as_path(), layout.prefix.as_slice(), literal)?;
    // What: the same paths in the order an index keeps them, each one once.
    // Why:  the carry writes them into the private index in the order this list holds, and the tree is written from that
    //  index in the order its entries stand in: a list in the caller's order landed a tree `git fsck` reports as sorted
    //  wrongly, and a path named twice landed one holding that name twice (issue 6931). The byte order of the path is the
    //  order Git's own index keeps, so the sort needs nothing from the index itself.
    spelled.sort_unstable();
    spelled.dedup();
    let held: BTreeMap<Vec<u8>, FullEntry> =
        full_entries_by_path(real_index, layout.object_format)?;
    let based: BTreeMap<Vec<u8>, FullEntry> =
        full_entries_by_path(base_index, layout.object_format)?;
    let mut entries: Vec<CarriedAddition> = Vec::new();
    for path in &spelled {
        let Some(entry) = held.get(path) else {
            continue;
        };
        // What: an entry at a merge stage, one carrying an extended flag, and one naming no object are each a decline.
        // Why:  the first two are entries whose object a commit does not take as an addition, and Git's own listing
        //  words them differently; a null object name cannot be carried by an index-info record at all. Each falls back
        //  to the start that answered before.
        if entry.stage() != 0 || entry.extended != 0 || entry.id.iter().all(is_zero_byte) {
            return None;
        }
        if based.contains_key(path) {
            continue;
        }
        entries.push(CarriedAddition {
            stat: entry.stat,
            mode: entry.mode,
            id: entry.id.clone(),
            path: path.clone(),
        });
    }
    return Some(CarriedAdditions {
        format: layout.object_format,
        entries,
    });
}
