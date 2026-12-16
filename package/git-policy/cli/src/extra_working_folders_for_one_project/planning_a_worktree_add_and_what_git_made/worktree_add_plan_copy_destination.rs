//! What:
//!  The destination of a `git worktree add` whose worktree Git's own checkout fills,
//! read from the command line by the grammar of Git's option parser:
//! the operands after `add`.
//! Why:
//!  The ignored-state copy an add makes goes to the worktree that add created,
//! and it finds that worktree from the command line
//! instead of comparing the repository's registrations before and after,
//! which another add running at the same time would disturb.
//! The ladder's own plan reads a narrower grammar
//! (`worktree_add_plan.rs`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const destination = parseCopyDestination(argv, subcommandIndex, copyStartDirectory(argv, cwd)); // undefined: no copy
//! ```

/// Import the reader of the operands after `add`,
/// which every form Git's option parser accepts names the same way.
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::worktree_add_arguments::copy_add_operands;
/// Import the questions about a path that the destination asks.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::questions_about_a_path_or_a_byte::{
    is_slash,
    is_symbolic_link,
    nearest_existing_ancestor,
};
use std::ffi::{
    OsStr,
    OsString,
};
use std::path::{
    Path,
    PathBuf,
};
/// What:
///  The destination of a path operand in the form Git records it,
/// whether or not its parent directories exist yet.
/// Why:
///   Git creates the leading directories of the destination,
/// so `.claude/worktrees/topic` names a destination before `.claude/worktrees` does;
/// the nearest existing ancestor is resolved to its real path and the rest is appended as written.
///  A destination that is a link is declined,
/// as in the ladder's reading,
/// and a `..` in the part that does not exist yet is declined because it cannot be resolved without the directories.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function creatingDestination(start: string, operand: string): string | undefined;
/// ```
pub(crate) fn creating_destination(
    start: &Path,
    operand: &OsStr,
) -> Option<PathBuf> {
    use std::os::unix::ffi::OsStrExt;
    let mut trimmed: &[u8] = operand.as_bytes();
    while let Some(rest) = trimmed.strip_suffix(b"/") {
        trimmed = rest;
    }
    let last: &[u8] = trimmed.rsplit(is_slash).next()?;
    if last.is_empty() || last == b"." || last == b".." {
        return None;
    }
    let joined: PathBuf = start.join(OsStr::from_bytes(trimmed));
    if is_symbolic_link(joined.as_path()) {
        return None;
    }
    let existing: &Path = nearest_existing_ancestor(joined.as_path())?;
    let mut resolved: PathBuf = std::fs::canonicalize(existing).ok()?;
    for part in joined.strip_prefix(existing).ok()?.components() {
        match part {
            std::path::Component::Normal(name) => resolved.push(name),
            std::path::Component::CurDir => {}
            _ => return None,
        }
    }
    return Some(resolved);
}

/// What:
///  The destination a `git worktree add` names,
/// in the form Git records it,
/// for every form Git's option parser accepts.
/// Why:
///   The ignored-state copy goes to the worktree this command created,
/// found from the command line instead of by comparing the repository's registrations before and after,
/// which another add running at the same time would disturb.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseCopyDestination(args: string[], subcommandIndex: number, start: string): string | undefined;
/// ```
pub fn parse_copy_destination(
    arguments: &[OsString],
    subcommand_index: usize,
    start: &Path,
) -> Option<PathBuf> {
    if arguments.get(subcommand_index)?.as_encoded_bytes() != b"worktree" {
        return None;
    }
    let word_index: usize = subcommand_index + 1;
    if arguments.get(word_index)?.as_encoded_bytes() != b"add" {
        return None;
    }
    let operands: Vec<&OsString> = copy_add_operands(&arguments[word_index + 1..])?;
    return creating_destination(start, operands[0]);
}
