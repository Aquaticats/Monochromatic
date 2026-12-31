//! What:
//!  The named paths Git itself would store as other bytes than the worktree holds:
//!  a path a clean filter rewrites,
//!  and a path whose `text` or `eol` attribute lets Git change its line endings,
//!  when its bytes hold a carriage return.
//! Why:
//!  The staging beside this reads the worktree's bytes and writes them,
//!  and Git's own `git add` runs the filter first,
//!  so a path whose stored bytes differ from the worktree's is left to `git add` and keeps today's answer.
//!  One `git check-attr` start answers the whole selection,
//!  which is the same question Git asks for itself.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const rows = await git(['check-attr', '-z', '--stdin', 'filter', 'text', 'eol'], { input: spelled });
//! return new Map(rows.map(([path, attribute, value]) => [path, rewriteOf(attribute, value)]));
//! ```

/// The transaction's one way to start Git and read what it answered.
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git;
/// The context a step runs in,
/// the request it is asked with,
/// and the answer it gave.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitOutput,
    GitRequest,
};
/// `OsString` owns one word of a Git command line,
/// and `OsStr` borrows a path's bytes.
use std::ffi::{OsStr, OsString};
/// `Path` is a borrowed filesystem path.
use std::path::Path;
/// An entry of the index with its stat data.
use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::the_whole_index_in_memory::FullEntry;
/// Whether an entry's stat data still describes its file.
use crate::reading_what_a_commit_would_save::building_the_private_index_keeping_the_timing_figures_and_making_the_message::commit_index_stat_staleness_worktree_file::{
    matches_recorded,
    worktree_file,
};
/// The one read of an index's paths and its parser.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_read_with_the_reason_it_was_refused::read_regular_file;
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::index_entries::parse_index;
use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::the_whole_index_in_memory::parse_full_index;
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::object_shapes_and_zlib::name_length;
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_index_entries_at_named_paths::layout_and_base;
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::paths_as_exact_bytes::path_message_text;
use std::os::unix::ffi::OsStrExt;

/// What:
///  What Git itself would do to a named file's bytes before storing them.
/// Why:
///  A clean filter rewrites them,
///  a line-ending attribute may,
///  and a path either way is left to `git add`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Rewrite = 'asItStands' | 'filtered' | 'maybeLineEndings';
/// ```
#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) enum Rewrite {
    /// Git would store the worktree's bytes.
    AsItStands,
    /// A clean filter rewrites them,
    /// whatever they hold.
    Filtered,
    /// A line-ending attribute applies,
    /// so Git may rewrite them when they hold a carriage return.
    MaybeLineEndings,
}

/// What:
///  The paths among `spelled` that Git itself would store as other bytes than the worktree holds:
///  a path a clean filter rewrites,
///  and a path whose `text` or `eol` attribute lets Git change its line endings and
///  whose bytes hold a carriage return.
/// Why:
///  This staging writes the bytes it reads,
///  and Git's own `git add` would run the filter first,
///  so a path whose stored bytes differ from the worktree's is left to `git add` and keeps today's answer.
///  One `git check-attr` start answers the whole selection,
///  which is the same question Git asks for itself.
///  A start that fails,
///  and an attribute this reader does not understand,
///  decline the whole route:
///  the commit then takes the path it took before this staging existed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rows = await git(['check-attr', '-z', '--stdin', 'filter', 'text', 'eol'], { input: spelled });
/// return rows.filter(([path, attr, value]) => attr === 'filter' ? named(value) : (attr !== 'filter' && set(value)));
/// ```
pub(crate) fn paths_git_would_rewrite(
    context: &GitContext,
    cwd: &Path,
    real_index: &Path,
    spelled: &[Vec<u8>],
) -> Option<std::collections::BTreeMap<Vec<u8>, Rewrite>> {
    return rewrite_verdicts(context, cwd, real_index, None, spelled);
}

/// The rewrite verdicts of one `git check-attr` start over `spelled`.
fn rewrite_verdicts(
    context: &GitContext,
    cwd: &Path,
    index: &Path,
    object_directory: Option<&Path>,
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
    let mut request: GitRequest = crate::reading_what_a_commit_would_save::building_the_private_index_keeping_the_timing_figures_and_making_the_message::private_index_request::indexed_request(
        context,
        cwd,
        arguments.as_slice(),
        Some(index),
        object_directory,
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
    for field in output.stdout.split(byte_is_nul) {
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
///  Whether one byte is the NUL that ends a path in Git's name list.
/// Why:
///  `slice::split` asks a named function rather than a closure this crate cannot keep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function byteIsNul(byte: number): boolean {
///   return byte === 0;
/// }
/// ```
fn byte_is_nul(byte: &u8) -> bool {
    return *byte == 0;
}

/// What:
///  Whether any `.gitattributes` above a named path whose rules rewrite it differs from the base index's entry.
/// Why:
///  Only then is a named file read again under the rules this commit or its worktree brings;
///  an ordinary commit meets no `stat` or open of an attributes file it did not meet before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const changed = spelled.some((path) => rewrites.get(path) !== 'asItStands' && ancestors(path).some((attr) => attrChanged(attr)));
/// ```
pub(crate) fn attribute_rules_changed(
    worktree_root: &Path,
    base_entries: &[FullEntry],
    spelled: &[Vec<u8>],
    rewrites: &std::collections::BTreeMap<Vec<u8>, Rewrite>,
) -> bool {
    for path in spelled {
        match rewrites.get(path.as_slice()) {
            Some(Rewrite::AsItStands) | None => continue,
            Some(_) => {}
        }
        let mut end: usize = 0;
        loop {
            let mut attr: Vec<u8> = Vec::with_capacity(end + 14);
            if end != 0 {
                attr.extend_from_slice(&path[..end]);
                attr.push(b'/');
            }
            attr.extend_from_slice(b".gitattributes");
            let worktree_attr: std::path::PathBuf =
                worktree_root.join(OsStr::from_bytes(attr.as_slice()));
            let changed: bool = match base_entries
                .binary_search_by_key(&attr.as_slice(), |entry| return entry.path.as_slice())
            {
                Ok(at) => match worktree_file(worktree_attr.as_path()) {
                    Some(file) => !matches_recorded(&base_entries[at], &file),
                    None => true,
                },
                Err(_) => std::fs::symlink_metadata(worktree_attr.as_path()).is_ok(),
            };
            if changed {
                return true;
            }
            match path[end..].iter().position(|byte| return *byte == b'/') {
                Some(offset) => end += offset + 1,
                None => break,
            }
        }
    }
    return false;
}

/// Whether `path` is a `.gitattributes` file.
pub(crate) fn is_gitattributes_path(path: &[u8]) -> bool {
    return path == b".gitattributes" || path.ends_with(b"/.gitattributes");
}

/// What:
///  The one line naming the tracked files a changed `.gitattributes` rewrites that this commit did not name,
///  with their count and the command that takes them,
///  or nothing when none is unnamed.
/// Why:
///  Only the named files are re-read;
///  the others are counted from their attribute verdicts and left for the person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rows = await git(['check-attr', '-z', '--stdin', 'filter', 'text', 'eol'], { input: tracked });
/// const unnamed = rows.filter(([p]) => rewriteOf(p) && !named.has(p) && !changed.has(p));
/// return `${unnamed.length} affected files; git add --renormalize -- ${unnamed.join(' ')}`;
/// ```
pub(crate) fn renormalize_notice(
    context: &GitContext,
    cwd: &Path,
    index: &Path,
    object_directory: &Path,
    named_paths: &[Vec<u8>],
    changed_paths: &[Vec<u8>],
) -> Option<String> {
    let (layout, _base) = layout_and_base(context, cwd)?;
    let Ok(bytes) = read_regular_file(index, 1 << 30) else {
        return None;
    };
    let _whole = parse_index(bytes.as_slice(), layout.object_format)?;
    let whole = parse_full_index(bytes.as_slice(), name_length(layout.object_format))?;
    let mut paths: Vec<Vec<u8>> = Vec::new();
    for entry in whole.entries {
        if entry.stage() == 0 {
            paths.push(entry.path);
        }
    }
    let rewrites = rewrite_verdicts(
        context,
        cwd,
        index,
        Some(object_directory),
        paths.as_slice(),
    )?;
    let mut affected: Vec<Vec<u8>> = Vec::new();
    for path in &paths {
        if is_gitattributes_path(path.as_slice())
            || named_paths.contains(path)
            || changed_paths.contains(path)
        {
            continue;
        }
        if matches!(
            rewrites.get(path.as_slice()),
            Some(Rewrite::Filtered | Rewrite::MaybeLineEndings)
        ) {
            affected.push(path.clone());
        }
    }
    if affected.is_empty() {
        return None;
    }
    let mut shown: Vec<String> = Vec::new();
    for path in &affected {
        shown.push(path_message_text(path.as_slice()));
    }
    let noun: &str = if affected.len() == 1 { "file" } else { "files" };
    return Some(format!(
        "monochromatic-git-policy-cli: {} tracked {noun} the changed .gitattributes rules affect were not named in this commit: run git add --renormalize -- {}\n",
        affected.len(),
        shown.join(" ")
    ));
}

/// What:
///  Prints the one renormalize line when this commit brings or meets changed attributes.
/// Why:
///  The warning is only asked for when a changed attribute file is present,
///  so an ordinary commit starts no
///  `git check-attr` over the whole index.
pub(crate) fn warn_unnamed_rewritten_files(
    context: &GitContext,
    cwd: &Path,
    index: &Path,
    object_directory: &Path,
    named_paths: &[Vec<u8>],
    changed_paths: &[Vec<u8>],
    attribute_rules_changed: bool,
) {
    if !attribute_rules_changed
        && !changed_paths
            .iter()
            .any(|path| return is_gitattributes_path(path.as_slice()))
    {
        return;
    }
    if let Some(notice) = renormalize_notice(
        context,
        cwd,
        index,
        object_directory,
        named_paths,
        changed_paths,
    ) {
        let _delivered = crate::the_background_commit_helper::landing_commits::preparation_notice::deliver_notice(notice);
    }
}
