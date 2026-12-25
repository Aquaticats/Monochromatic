//! What:
//!  The plan for one `git worktree add` the cheap-worktree ladder may serve:
//! where the new worktree goes and where in the argument list a rung inserts `--no-checkout`,
//! or nothing when the invocation asks for something a clone cannot give.
//! Why:
//!  The ladder runs real Git once with the person's arguments,
//! so it needs the destination path and that no word stops Git from checking a commit out there.
//! Words Git refuses,
//! `--no-checkout`,
//! `--orphan`,
//! a global option that changes how Git reads configuration,
//! or a destination whose parent does not exist makes the whole invocation a plain Git run,
//! which is always correct.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const plan = parseAddPlan(['-C', 'repo', 'worktree', 'add', '-b', 'topic', '../topic'], 1, cwd); // undefined: plain Git
//! ```
/// Import the two words of that reading a control names,
/// which the release build never reads.
#[cfg(test)]
use crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_add_plan_copy_destination::creating_destination;
#[cfg(test)]
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::worktree_add_arguments::copy_add_operands;
/// Import the questions about a path that the plan's own destination asks.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::questions_about_a_path_or_a_byte::{
    is_slash,
    is_symbolic_link,
    names_parent_directory,
};
/// The plan these questions fill in,
/// which the forwarded run's facts carry.
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_command_facts::AddPlan;
/// Import the one reading of the words after `add`,
/// with what each option asks for.
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::worktree_add_arguments::{
    AddRequest,
    AddWords,
    read_add_request,
};
use std::ffi::{
    OsStr,
    OsString,
};
use std::path::{
    Path,
    PathBuf,
};

/// The global options that cannot change how the ladder's own Git runs read the repository.
const HARMLESS_GLOBALS: &[&[u8]] = &[
    b"--no-pager",
    b"-P",
    b"--paginate",
    b"-p",
    b"--no-advice",
    b"--no-lazy-fetch",
];

/// What:
///  The directory a command starts in:
/// the process directory moved by every `-C <dir>` of the global prefix,
/// or nothing
///  when the prefix holds an option the ladder does not serve.
/// Why:
///   Git changes directory at each `-C` in turn,
/// and a relative destination is relative to the result.
/// A `..` component in a `-C` value is declined,
/// because following it lexically differs from Git's directory changes through a symbolic link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startDirectory(prefix: string[], cwd: string): string | undefined;
/// ```
pub fn start_directory(
    global_prefix: &[OsString],
    current: &Path,
) -> Option<PathBuf> {
    let mut start: PathBuf = current.to_path_buf();
    let mut tokens = global_prefix.iter();
    while let Some(token) = tokens.next() {
        let bytes: &[u8] = token.as_encoded_bytes();
        if bytes == b"-C" {
            let target: &OsString = tokens.next()?;
            if names_parent_directory(Path::new(target)) {
                return None;
            }
            if !target.is_empty() {
                start = start.join(target);
            }
        } else if !HARMLESS_GLOBALS.contains(&bytes) {
            return None;
        }
    }
    return Some(start);
}

/// What:
///  The real path of a destination as Git records it:
/// the canonical parent joined with the last component.
/// Why:
///   Git stores `strbuf_add_real_path` of the new worktree after creating its parent directories;
/// the ladder serves only a parent that exists,
/// so no directory has to be guessed.
/// A last component of `.` or `..`,
/// or one that is already a symbolic link,
/// is declined.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordedDestination(start: string, operand: string): string | undefined;
/// ```
fn recorded_destination(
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
    let parent: PathBuf = std::fs::canonicalize(joined.parent()?).ok()?;
    let recorded: PathBuf = parent.join(OsStr::from_bytes(last));
    // Git records the resolved path of a destination that is a link, so the directory Git fills and the path the ladder
    // would swap differ: decline, and let Git run alone.
    if is_symbolic_link(recorded.as_path()) {
        return None;
    }
    return Some(recorded);
}

/// What:
///  The words after `add` as Git reads them,
///  or nothing when Git would refuse them or they only ask for usage.
///  `Option<AddWords<'_>>` is the record or nothing,
///  and `'_` says it borrows from `region`.
/// Why:
///   The plan and the quiet answer take the same one reading of the words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const words = (region) => { const read = readAddRequest(region); return read === 'help' ? undefined : read; };
/// ```
fn add_words(region: &[OsString]) -> Option<AddWords<'_>> {
    // What: `match` takes the two shapes of the request apart; `read_add_request(region)?` leaves with nothing when
    //  Git would refuse the words.
    // Why: a request for usage creates no worktree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return read === 'help' ? undefined : read;
    // ```
    return match read_add_request(region)? {
        AddRequest::Help => None,
        AddRequest::Create(words) => Some(words),
    };
}

/// What:
///  Plan one invocation:
/// `arguments` is the whole argument list,
/// `subcommand_index` the index of `worktree` in it,
/// and `start` the directory the command starts in.
/// Why:
///   The word directly after `worktree` must be `add` itself,
/// because Git reads the subcommand there and never abbreviates it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseAddPlan(args: string[], subcommandIndex: number, start: string): AddPlan | undefined;
/// ```
pub fn parse_add_plan(
    arguments: &[OsString],
    subcommand_index: usize,
    start: &Path,
) -> Option<AddPlan> {
    if arguments.get(subcommand_index)?.as_encoded_bytes() != b"worktree" {
        return None;
    }
    let word_index: usize = subcommand_index + 1;
    if arguments.get(word_index)?.as_encoded_bytes() != b"add" {
        return None;
    }
    let words: AddWords<'_> = add_words(&arguments[word_index + 1..])?;
    // What: the two options that leave no checkout for a rung to stand in for.
    // Why: `--no-checkout` asks Git to write no file (`add_worktree` of `builtin/worktree.c` calls `checkout_worktree` only
    //  when `opts->checkout` is set), and `--orphan` starts a branch with no commit, so there is no tree to clone.
    //  Every other option changes a ref, a message or how the link to the repository is written, and the files come from
    //  the same commit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!words.checkout || words.orphan) return undefined;
    // ```
    if !words.checkout || words.orphan {
        return None;
    }
    let destination: PathBuf = recorded_destination(start, words.operands[0])?;
    let mut target: Option<OsString> = None;
    if let Some(named) = words.operands.get(1) {
        target = Some((*named).clone());
    }
    return Some(AddPlan {
        destination,
        insert_at: word_index + 1,
        quiet: words.quiet,
        target,
        checks_out_a_branch: words.new_branch.is_none() && !words.detach,
    });
}

/// What:
///  Why a `git worktree add` the ladder does not serve runs as plain Git,
/// in the clause the notice reads.
/// Why:
///   An add the wrapper cannot serve is still an add a person waits for,
/// and the one thing the wrapper knows about it is which fact put it on the plain route:
/// the folder the worktree goes in does not exist yet,
///  which is what the ladder's own reading of the destination refuses,
/// or a form of the command the wrapper does not read at all.
/// The clause is built here so the words and the reading that refuses share one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const whyPlain = (destination) => parentMissing(destination) ? `because the folder it goes in, ${quoted}, does not exist yet` : 'because the form of the command is not one it reads';
/// ```
pub fn why_a_plain_add(destination: Option<&Path>) -> String {
    if let Some(parent) = destination.and_then(Path::parent)
        && matches!(std::fs::symlink_metadata(parent), Err(ref error) if error.kind() == std::io::ErrorKind::NotFound)
    {
        return format!(
            "because the folder it goes in, {}, does not exist yet",
            crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::compact_json_records::quote(parent.to_string_lossy().as_ref())
        );
    }
    return String::from("because the command's form is not one the wrapper clones");
}

/// What:
///  Why an add the ladder does not serve is not a clone,
///  read from the whole list of words the person typed:
///  the folder that is missing,
///  the option that leaves nothing to clone,
///  or the global option the ladder does not read.
/// Why:
///   The first line a plain add prints names the cause the person can change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whyAPlainAddByItsWords(args: string[], destination?: string): string;
/// ```
pub(crate) fn why_a_plain_add_by_its_words(
    arguments: &[OsString],
    destination: Option<&Path>,
) -> String {
    // What: `for index in 0..arguments.len()` walks every position and `break` stops at the first one at which
    //  `worktree` stands before `add`.
    // Why: the words in front of it are Git's global options, and the words behind `add` are the add's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const at = args.findIndex((word, i) => word === 'worktree' && args[i + 1] === 'add');
    // ```
    let mut found: Option<usize> = None;
    for index in 0..arguments.len() {
        if word_is(arguments, index, b"worktree") && word_is(arguments, index + 1, b"add") {
            found = Some(index);
            break;
        }
    }
    if let Some(at) = found
        && let Some(words) = add_words(&arguments[at + 2..])
    {
        if words.orphan {
            return String::from(
                "because `--orphan` starts a branch with no file, so there is no checkout to clone",
            );
        }
        if !words.checkout {
            return String::from(
                "because `--no-checkout` asks for a worktree with no file checked out",
            );
        }
    }
    let by_the_folder: String = why_a_plain_add(destination);
    if by_the_folder.contains("does not exist yet") {
        return by_the_folder;
    }
    // `Path::new("/")` stands in for the current folder: only whether the options are read matters here.
    if let Some(at) = found
        && start_directory(&arguments[..at], Path::new("/")).is_none()
    {
        return String::from(
            "because it has a global option in front of `worktree` that the wrapper does not clone under",
        );
    }
    return by_the_folder;
}

/// What:
///  Whether the person asked for `--quiet` on a `git worktree add`,
///  whatever the ladder makes of the form.
/// Why:
///   The words after `add` are read once,
/// by [`add_words`],
/// and the plan carries the answer only for a form the ladder serves:
/// an add whose destination the ladder refuses still has a person who may have asked for no lines,
/// so the answer is taken from the same reading.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const quiet = (args, subcommandIndex) => addOperands(args.slice(subcommandIndex + 2))?.[1] ?? false;
/// ```
pub fn add_is_quiet(
    arguments: &[OsString],
    subcommand_index: usize,
) -> bool {
    if !word_is(arguments, subcommand_index, b"worktree") {
        return false;
    }
    let word_index: usize = subcommand_index + 1;
    if !word_is(arguments, word_index, b"add") {
        return false;
    }
    return match add_words(&arguments[word_index + 1..]) {
        Some(words) => words.quiet,
        None => false,
    };
}

/// What:
///  Whether one argument of the command equals the wanted bytes.
/// Why:
///  `add_is_quiet` asks a named function rather than a closure this crate cannot keep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wordIs(arguments: string[], index: number, wanted: Buffer): boolean {
///   return arguments[index] === wanted;
/// }
/// ```
fn word_is(
    arguments: &[OsString],
    index: usize,
    wanted: &[u8],
) -> bool {
    return match arguments.get(index) {
        Some(word) => word.as_encoded_bytes() == wanted,
        None => false,
    };
}

/// Plan controls,
/// with a real Git control,
/// stay out of the release executable.
#[cfg(test)]
#[path = "worktree_add_plan_tests.rs"]
mod tests;
