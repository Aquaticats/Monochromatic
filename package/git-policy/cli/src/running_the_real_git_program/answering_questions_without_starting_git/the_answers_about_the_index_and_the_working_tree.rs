//! What:
//!  The answers about the index and the working tree:
//! `ls-files --stage`,
//!  `ls-files --unmerged`,
//! the listing of the tracked `Cargo.toml` files,
//! `diff-index --cached`
//!  and `diff --cached --name-only`.
//! Why:
//!  Each is one start of Git for a fact the index and the object database already hold,
//!  and each pairs the index with the tree a revision names or with the index alone.
//!  The cache-tree names the directories the index has not changed,
//!  so these answers read only the trees along the paths that did change.
//!  The entry that dispatches them is `repo_read_query.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const staged = listFiles(context, parsed); // undefined: start Git
//! const changed = diffCached(context, parsed, porcelain);
//! ```

#![cfg(unix)]

use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::cache_tree_extension::CacheTree;
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::difference_of_two_trees::{
    PathFilter,
    diff_sorted,
    name_lines,
    parse_diff_filter,
    raw_lines,
    select,
};
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::object_shapes_and_zlib::to_hex;
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::the_object_database::ObjectDatabase;
use crate::running_the_real_git_program::answering_questions_without_starting_git::query_request_answer_and_context::{
    Answer,
    Context,
    Parsed,
    flags_are,
};
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::trees_and_commits::{
    FlatEntry,
    flatten_tree_shared,
};
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::tree_against_index_difference::changes_with_cache;
use std::rc::Rc;

/// `ls-files --stage -z`,
/// `ls-files --unmerged -z`
/// and the listing of the tracked `Cargo.toml` files.
pub(crate) fn list_files(
    context: &Context,
    parsed: &Parsed<'_>,
) -> Option<Answer> {
    // What: `parsed.specs` is the list of pathspecs, each as bytes; `== [b"*Cargo.toml"]` asks that it is this one alone.
    // Why:  a package repair is given the folders of the tracked manifests, and this one wildcard pathspec is what it
    //       asks with; every other wildcard is left to Git.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (parsed.specs.length === 1 && parsed.specs[0] === '*Cargo.toml') return manifestListing(context, parsed);
    // ```
    if parsed.specs.as_slice() == [MANIFEST_PATHSPEC] {
        return manifest_listing(context, parsed);
    }
    let unmerged: bool = parsed.flags.contains(&"--unmerged");
    let required: [&str; 2] = [if unmerged { "--unmerged" } else { "--stage" }, "-z"];
    if !flags_are(&parsed.flags, &required, &["--full-name"])
        || !parsed.operands.is_empty()
        || !context.layout.prefix.is_empty()
    {
        return None;
    }
    let filter: PathFilter = PathFilter::parse(parsed.specs.as_slice(), true)?;
    let mut stdout: Vec<u8> = Vec::new();
    for entry in context.index()? {
        if (unmerged && entry.stage == 0) || !filter.matches(entry.path.as_slice()) {
            continue;
        }
        stdout.extend_from_slice(
            format!(
                "{:06o} {} {}\t",
                entry.mode,
                to_hex(entry.id.as_slice()),
                entry.stage
            )
            .as_bytes(),
        );
        stdout.extend_from_slice(entry.path.as_slice());
        stdout.push(0);
    }
    return Some(Answer {
        stdout,
        stderr: Vec::new(),
        code: 0,
    });
}

/// What:
///  The pathspec of the manifest listing,
///  as bytes.
///  `&[u8]` borrows a byte string (not `&str`,
/// because pathspecs are compared as bytes here).
/// Why:
///  `the_git_facts_a_package_repair_is_given.rs` writes the same pathspec,
///  and its control fails when the listing starts Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MANIFEST_PATHSPEC = '*Cargo.toml';
/// ```
const MANIFEST_PATHSPEC: &[u8] = b"*Cargo.toml";

/// What:
///  `ls-files -z --full-name -- *Cargo.toml`:
///  every entry of the index whose path the pathspec matches,
///  each ended by a NUL byte.
///  `Option<Answer>` is an answer or nothing.
/// Why:
///  The names stand in the index,
///  so no Git process is needed to list them.
///  Git's `*` crosses `/` in a pathspec without magic,
///  so the pattern matches every path that ends in `Cargo.toml`;
///  Git also compares a pathspec letter for letter with the start of a path,
///  so a folder whose name is `*Cargo.toml` itself lists what it holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function manifestListing(context, parsed): Answer | undefined;
/// ```
fn manifest_listing(
    context: &Context,
    parsed: &Parsed<'_>,
) -> Option<Answer> {
    if !flags_are(&parsed.flags, &["-z", "--full-name"], &[])
        || !parsed.operands.is_empty()
        || !context.layout.prefix.is_empty()
    {
        return None;
    }
    let mut stdout: Vec<u8> = Vec::new();
    // What: `context.index()?` reads and parses the index file, and returns nothing at once when this reader cannot.
    // Why:  an index of a shape the reader does not know is Git's to list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries = context.index(); if (entries === undefined) return undefined;
    // ```
    for entry in context.index()? {
        if !(entry.path.ends_with(b"Cargo.toml") || entry.path.starts_with(b"*Cargo.toml/")) {
            continue;
        }
        stdout.extend_from_slice(entry.path.as_slice());
        stdout.push(0);
    }
    // What: `Some(...)` wraps the answer as the present value of an `Option`.
    // Why:  Git says nothing on standard error here and exits 0, also when no path matches.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { stdout, stderr: Buffer.alloc(0), code: 0 };
    // ```
    return Some(Answer {
        stdout,
        stderr: Vec::new(),
        code: 0,
    });
}

/// `diff-index --cached` and `diff --cached --name-only`.
pub(crate) fn diff_cached(
    context: &Context,
    parsed: &Parsed<'_>,
    porcelain: bool,
) -> Option<Answer> {
    // The exit status alone, for the checks of the wrapper that print nothing.
    if !porcelain && parsed.flags.contains(&"--quiet") {
        return crate::running_the_real_git_program::answering_questions_without_starting_git::quiet_diff_index_answer::diff_index_quiet(context, parsed);
    }
    let raw: bool = parsed.flags.contains(&"--raw");
    let mut required: Vec<&str> = vec!["--cached", "-z"];
    required.push(if raw { "--raw" } else { "--name-only" });
    if raw {
        required.push("--no-abbrev");
    }
    let mut statuses: Option<Vec<u8>> = None;
    let mut others: Vec<&str> = Vec::new();
    for flag in &parsed.flags {
        match flag.strip_prefix("--diff-filter=") {
            // A second `--diff-filter` adds its letters in Git; the reader leaves that spelling to it.
            Some(letters) if !porcelain && statuses.is_none() => {
                statuses = Some(parse_diff_filter(letters)?)
            }
            Some(_) => return None,
            _ => others.push(flag),
        }
    }
    let allowed: &[&str] = if porcelain { &[] } else { &["--no-renames"] };
    if (porcelain && raw)
        || !flags_are(&others, &required, allowed)
        || parsed.operands.len() != 1
        || (porcelain && !parsed.specs.is_empty())
    {
        return None;
    }
    let filter: PathFilter =
        PathFilter::parse(parsed.specs.as_slice(), context.layout.prefix.is_empty())?;
    let database: ObjectDatabase = context.database()?;
    let tree: Vec<u8> = context.tree_of(&database, parsed.operands[0])?;
    let (index, cache): (Vec<FlatEntry>, Option<CacheTree>) = context.resolved_index_with_tree()?;
    // The cache-tree names the directories the index has not changed, and those are left unread; without one, or when its walk
    //  declines, the whole tree is read.
    let cached = match cache.as_ref() {
        Some(nodes) => changes_with_cache(
            &database,
            tree.as_slice(),
            context.layout.object_format,
            nodes,
            index.as_slice(),
        ),
        None => None,
    };
    let changes = match cached {
        Some(found) => found,
        None => {
            let old: Rc<Vec<FlatEntry>> =
                flatten_tree_shared(&database, tree.as_slice(), context.layout.object_format)?;
            diff_sorted(old.as_slice(), index.as_slice())?
        }
    };
    // The porcelain pairs an added and a deleted path as a rename; plain lists cannot say which pairs it would choose.
    if porcelain {
        let mut added: bool = false;
        let mut deleted: bool = false;
        for change in &changes {
            added = added || change.status == b'A';
            deleted = deleted || change.status == b'D';
        }
        if added && deleted {
            return None;
        }
    }
    let kept = select(changes, &filter, statuses.as_deref());
    let stdout: Vec<u8> = if raw {
        raw_lines(kept.as_slice(), context.zero().as_str())
    } else {
        name_lines(kept.as_slice())
    };
    return Some(Answer {
        stdout,
        stderr: Vec::new(),
        code: 0,
    });
}
