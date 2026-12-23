//! What:
//!  The global options before a subcommand and the words after `git worktree add`,
//! read by the grammar of Git's option parser:
//! the directory a relative destination lies against,
//! whether the add asks for help,
//! and its operands.
//! Why:
//!  The wrapper needs the destination of an add for its ignored-state copy and for the worktree-place policy,
//! and both read the command line through this one reading
//! so every form Git's option parser accepts names the same destination and the same starting directory.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const start = copyStartDirectory(globalPrefix, cwd); const operands = copyAddOperands(region);
//! ```

/// Import the option table of `git worktree add`,
/// which says which long and short words take a value.
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::worktree_add_option_table::{
    AddOption,
    LongOption,
    Takes,
    option_for_short_letter,
    resolve_long,
    take_value,
};
use std::ffi::{
    OsString,
};
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Whether a global option word is a valued global in its attached form,
/// `<name>=<value>`.
/// Why:
///   Such a word carries its value,
/// so the word after it is not a value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// COPY_VALUED_GLOBALS.some((name) => word.startsWith(`${name}=`))
/// ```
fn is_valued_global_with_equals(word: &[u8]) -> bool {
    for name in COPY_VALUED_GLOBALS {
        if let Some(rest) = word.strip_prefix(*name)
            && rest.first() == Some(&b'=')
        {
            return true;
        }
    }
    return false;
}

/// What:
///  The Git release whose `handle_options` the tables `COPY_NEUTRAL_GLOBALS`,
///  `COPY_VALUED_GLOBALS` and `COPY_SEPARATE_VALUE_GLOBALS` copy:
///  its major and minor numbers,
///  one `u64` each.
///  `u64` and not `u32` or `i64`,
///  the siblings a reader might expect,
///  because `parse_git_version` answers with `u64` numbers,
///  so the control compares like with like.
/// Why:
///   A release that adds a global option makes the copy incomplete:
///  the reading then cannot tell where that option's value ends,
///  so a relative destination after it is left unread,
///  and a slot's removal is forwarded to Git.
///  The control in `worktree_add_plan_tests.rs` refuses a Git newer than this release,
///  so these tables are compared with that Git's `handle_options` before this constant moves.
///  Only the major and minor numbers are compared:
///  a later patch release is taken to add no global option,
///  and these tables stand for it.
///  It is `pub` because the release build never reads it:
///  those three tables are used by `copy_start_directory`,
///  and this release fact is read by the control and by anyone comparing the tables with a Git,
///  so it is part of this module's API and not a private constant the release holds unused.
/// Source:
///  `git.c` at tag `v2.98.0` of `git/git`,
///  `handle_options`,
///  lines 157 to 370,
///  and the same arms in that file at `v2.56.1`.
///  The arm that ends its chain decides that Git accepts nothing else:
///  `} else {` / `fprintf(stderr, _("unknown option: %s\n"), cmd);` / `usage(git_usage_string);`
///  (lines 361 to 364).
///  Five arms end the run before any command word is read,
///  so they stand in no command's global prefix and none is in those three tables:
///  `--exec-path` without `=` prints the path and exits (lines 178 to 185),
///  `--html-path`,
///  `--man-path` and `--info-path` print one and exit (lines 186 to 197),
///  and `--list-cmds=` lists commands and exits (lines 329 to 341).
///  `--help`,
///  `-h`,
///  `--version` and `-v` end the loop as the command word itself (lines 171 to 173),
///  so they name no global option either.
///  Two forms are read by `copy_start_directory` itself rather than by a table:
///  `-C`,
///  which moves the start,
///  and `--exec-path=<path>`,
///  which sets the path and lets the command run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COPIED_GLOBAL_OPTION_TABLE_GIT_RELEASE: [number, number] = [2, 98];
/// ```
#[cfg(test)]
pub(crate) const COPIED_GLOBAL_OPTION_TABLE_GIT_RELEASE: (u64, u64) = (2, 98);

/// The global options that take no value and change nothing about where a relative destination lies.
const COPY_NEUTRAL_GLOBALS: &[&[u8]] = &[
    b"--no-pager",
    b"-P",
    b"--paginate",
    b"-p",
    b"--no-replace-objects",
    b"--no-lazy-fetch",
    b"--no-optional-locks",
    b"--no-advice",
    b"--literal-pathspecs",
    b"--no-literal-pathspecs",
    b"--glob-pathspecs",
    b"--noglob-pathspecs",
    b"--icase-pathspecs",
    b"--bare",
];

/// The global options that take a value in the next token or after `=`,
/// and change nothing about where a relative destination lies (`git.c` of Git 2.98.0,
/// `handle_options`:
/// `--git-dir`,
/// `--work-tree`,
/// `--namespace`,
/// `--config-env`,
/// `--attr-source`).
/// A relative destination lies against the working directory whatever they say:
/// Git changes into the work tree and prefixes the operand when the working directory is inside it,
/// and leaves it alone when it is outside
/// (`setup.c`,
/// lines 1222 to 1231).
const COPY_VALUED_GLOBALS: &[&[u8]] = &[
    b"--git-dir",
    b"--work-tree",
    b"--namespace",
    b"--config-env",
    b"--attr-source",
];

/// The global options that take a value in the next token only.
const COPY_SEPARATE_VALUE_GLOBALS: &[&[u8]] = &[b"-c", b"--shallow-file"];

/// What:
///  The directory a command's relative destination is resolved against,
/// after the global options.
/// Why:
///   Only `-C` moves it;
/// the others change nothing about it.
/// An option this reading does not know leaves the destination unknown,
/// and the copy then says it did not run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function copyStartDirectory(globalPrefix: string[], current: string): string | undefined;
/// ```
pub fn copy_start_directory(
    global_prefix: &[OsString],
    current: &Path,
) -> Option<PathBuf> {
    let mut start: PathBuf = current.to_path_buf();
    let mut tokens = global_prefix.iter();
    while let Some(token) = tokens.next() {
        let bytes: &[u8] = token.as_encoded_bytes();
        if bytes == b"-C" {
            let target: &OsString = tokens.next()?;
            if !target.is_empty() {
                start = start.join(target);
            }
        } else if COPY_SEPARATE_VALUE_GLOBALS.contains(&bytes)
            || COPY_VALUED_GLOBALS.contains(&bytes)
        {
            tokens.next()?;
        } else if is_valued_global_with_equals(bytes) || bytes.starts_with(b"--exec-path=") {
            continue;
        } else if !COPY_NEUTRAL_GLOBALS.contains(&bytes) {
            return None;
        }
    }
    return Some(start);
}

/// What:
///  The two successful requests Git recognizes after `worktree add`.
/// Why:
///  Printing help succeeds without registering a worktree.
///  An unknown form still needs the existing warning if Git succeeds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AddRequest = 'help' | { operands: string[] };
/// ```
enum AddRequest<'a> {
    /// Print usage without creating a directory.
    Help,
    /// A path and possibly a commit to check out there.
    Create(Vec<&'a OsString>),
}

/// What:
///  Whether the resolved arguments request usage for `worktree` or `worktree add`.
/// Why:
///  Only the option parser can tell `--help` from a lock reason or a literal path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const args = words[0] === 'add' ? words.slice(1) : words;
/// const help = readAddRequest(args) === 'help';
/// ```
pub(crate) fn add_requests_help(region: &[OsString]) -> bool {
    let Some((verb, words)) = region.split_first() else {
        return false;
    };
    // A leading help switch belongs to worktree itself, even when followed by the word add.
    let options = if verb == "add" { words } else { region };
    return matches!(read_add_request(options), Some(AddRequest::Help));
}

/// What:
///  The path and optional commit of an actual creation.
/// Why:
///  Neither usage nor an unknown form names a safe copy destination.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const operands = request === 'help' ? undefined : request?.operands;
/// ```
pub(crate) fn copy_add_operands(region: &[OsString]) -> Option<Vec<&OsString>> {
    return match read_add_request(region)? {
        AddRequest::Help => None,
        AddRequest::Create(operands) => Some(operands),
    };
}

/// What:
///  Detect a help option or collect the operands of `git worktree add`,
/// the path and the optional commit-ish,
/// with every option skipped the way Git's `parse_options` skips it.
/// Why:
///   The destination of a copy must be known from the command line.
/// Long options are resolved by `resolve_long`,
/// short options bundle (`-fq`,
/// `-bfeature`,
/// `-b feature`),
/// `--` and `--end-of-options` end the options,
/// and everything Git rejects makes the reading refuse,
/// so the copy never guesses an operand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readAddRequest(region: string[]): AddRequest | undefined;
/// ```
fn read_add_request(region: &[OsString]) -> Option<AddRequest<'_>> {
    let mut operands: Vec<&OsString> = Vec::new();
    let mut tokens = region.iter();
    while let Some(token) = tokens.next() {
        let bytes: &[u8] = token.as_encoded_bytes();
        if !bytes.starts_with(b"-") || bytes == b"-" {
            operands.push(token);
        } else if bytes == b"--" || bytes == b"--end-of-options" {
            operands.extend(tokens.by_ref());
        } else if bytes == b"--help" || bytes == b"--help-all" {
            return Some(AddRequest::Help);
        } else if let Some(long) = bytes.strip_prefix(b"--") {
            let resolved: LongOption<'_> = resolve_long(std::str::from_utf8(long).ok()?)?;
            take_value(
                resolved.option,
                resolved.unset,
                resolved.attached,
                &mut tokens,
            )?;
        } else {
            // Bundled short options: flags stand alone, and `b` or `B` takes the rest of the token or the next token.
            let letters: &[u8] = &bytes[1..];
            for (position, letter) in letters.iter().enumerate() {
                if *letter == b'h' {
                    return Some(AddRequest::Help);
                }
                let option: &AddOption = option_for_short_letter(*letter)?;
                if option.takes == Takes::Required {
                    if position + 1 == letters.len() {
                        tokens.next()?;
                    }
                    break;
                }
            }
        }
    }
    return if (1..=2).contains(&operands.len()) {
        Some(AddRequest::Create(operands))
    } else {
        None
    };
}
