//! What:
//!  The destination of a `git worktree add` or `git worktree move` invocation,
//!  read from its words and its starting directory,
//!  and the place a repository keeps its worktrees under.
//! Why:
//!  The worktree-place policy refuses a worktree outside the repository's place,
//!  and it must read every form of an add,
//!  the destination after `-C`,
//!  and a destination reached through a symbolic link,
//!  while a destination the wrapper cannot read is refused with the reason.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const question = worktreePlaceQuestion(argv, start); // { verb, destination, operands } | undefined: unreadable
//! ```

use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::global_arguments::{
    GlobalLayout,
    GlobalOutcome,
    global_layout,
};
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::worktree_add_arguments::{
    add_requests_help,
    copy_add_operands,
    copy_start_directory,
};
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::questions_about_a_path_or_a_byte::{
    is_slash,
    is_symbolic_link,
    nearest_existing_ancestor,
};
use std::ffi::{
    OsStr,
    OsString,
};
use std::os::unix::ffi::OsStrExt;
use std::path::{
    Component,
    Path,
    PathBuf,
};

/// What:
///  Which worktree command the person typed.
/// Why:
///  The refusal names the command and says whether anything was created or moved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WorktreePlaceVerb = 'add' | 'move';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum WorktreePlaceVerb {
    /// `git worktree add`.
    Add,
    /// `git worktree move`.
    Move,
}

impl WorktreePlaceVerb {
    /// The command word the refusal quotes.
    pub(crate) fn word(self) -> &'static str {
        match self {
            Self::Add => return "add",
            Self::Move => return "move",
        }
    }

    /// What the command would have done when the refusal stopped it.
    pub(crate) fn did_nothing(self) -> &'static str {
        match self {
            Self::Add => return "Nothing was created, no branch was made, and Git did not run.",
            Self::Move => return "Nothing was moved, and Git did not run.",
        }
    }
}

/// What:
///  Whether the destination was read or could not be.
/// Why:
///  A destination the wrapper cannot read is refused with its reason,
///  never guessed to be inside or outside the place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DestinationReading = { kind: 'readable'; path: string } | { kind: 'unreadable'; reason: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum DestinationReading {
    /// The destination as Git records it,
    ///  its nearest existing ancestor resolved and the rest appended as written.
    Readable(PathBuf),
    /// Why the destination could not be read.
    Unreadable(String),
}

/// What:
///  One `git worktree add` or `git worktree move` that names a destination,
///  with the arguments the wrapper received and where that operand sits.
/// Why:
///  The policy compares the destination with the place and builds the command as it would be accepted,
///  which needs the operand's position in the words the person typed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WorktreePlaceQuestion = { verb: WorktreePlaceVerb; arguments: string[]; destinationOperandIndex: number; destinationOperand: string; destination: DestinationReading };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct WorktreePlaceQuestion {
    /// Which worktree command the person typed.
    pub(crate) verb: WorktreePlaceVerb,
    /// The command's arguments without wrapper controls,
    ///  which the refusal quotes and the accepted command is built from.
    pub(crate) arguments: Vec<OsString>,
    /// The index of the destination operand in `arguments`,
    ///  when the reading found it.
    pub(crate) destination_operand_index: Option<usize>,
    /// The destination operand as written,
    ///  when the reading found it.
    pub(crate) destination_operand: Option<OsString>,
    /// The destination read,
    ///  or why it could not be read.
    pub(crate) destination: DestinationReading,
}

/// What:
///  Read the destination of one `git worktree add` or `git worktree move` invocation.
///  `arguments` borrows the arguments without wrapper controls;
///  `current_start` is the directory the process was started in,
///  when known.
/// Why:
///   An add's option grammar is Git's own table;
///  a move takes two operands after its flags;
///  a command that is neither,
///  or a usage Git itself refuses,
///  answers nothing and is left to Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function worktreePlaceQuestion(args: string[], start?: string): WorktreePlaceQuestion | undefined;
/// ```
pub(crate) fn worktree_place_question(
    arguments: &[OsString],
    current_start: Option<&Path>,
) -> Option<WorktreePlaceQuestion> {
    let layout: GlobalLayout = global_layout(arguments);
    if layout.outcome != GlobalOutcome::Command {
        if layout.outcome != GlobalOutcome::InvalidOption {
            return None;
        }
        let (verb, verb_index): (WorktreePlaceVerb, usize) =
            worktree_verb_after_an_unknown_global(arguments, layout.prefix_len)?;
        let region: &[OsString] = &arguments[verb_index + 1..];
        let (index, operand): (Option<usize>, Option<OsString>) = match verb {
            WorktreePlaceVerb::Add => {
                if add_requests_help(region) {
                    return None;
                }
                match copy_add_operands(region) {
                    Some(operands) => match operands.first() {
                        Some(first) => (
                            region
                                .iter()
                                .position(|token| return std::ptr::eq(token, *first))
                                .map(|found| return found + verb_index + 1),
                            Some((*first).clone()),
                        ),
                        None => (None, None),
                    },
                    None => first_plain_operand(region, verb_index + 1),
                }
            }
            WorktreePlaceVerb::Move => move_destination_operand(region, verb_index + 1)?,
        };
        return Some(WorktreePlaceQuestion {
            verb,
            arguments: arguments.to_vec(),
            destination_operand_index: index,
            destination_operand: operand,
            destination: DestinationReading::Unreadable(String::from(
                "a global option before the subcommand is one this wrapper does not read, so it cannot tell which \
                 directory the destination is relative to",
            )),
        });
    }
    let word: &OsString = arguments.get(layout.prefix_len)?;
    if word.as_encoded_bytes() != b"worktree" {
        return None;
    }
    let verb_index: usize = layout.prefix_len + 1;
    let verb_token: &OsString = arguments.get(verb_index)?;
    let verb: WorktreePlaceVerb = match verb_token.as_bytes() {
        b"add" => WorktreePlaceVerb::Add,
        b"move" => WorktreePlaceVerb::Move,
        _ => return None,
    };
    let region: &[OsString] = &arguments[verb_index + 1..];
    let mut operands_read: bool = true;
    let (operand_index, operand): (Option<usize>, Option<OsString>) = match verb {
        WorktreePlaceVerb::Add => {
            if add_requests_help(region) {
                return None;
            }
            match copy_add_operands(region) {
                Some(operands) => {
                    let Some(first) = operands.first() else {
                        return Some(WorktreePlaceQuestion {
                            verb,
                            arguments: arguments.to_vec(),
                            destination_operand_index: None,
                            destination_operand: None,
                            destination: DestinationReading::Unreadable(String::from(
                                "this add names no destination operand",
                            )),
                        });
                    };
                    let index: Option<usize> = region
                        .iter()
                        .position(|token| return std::ptr::eq(token, *first))
                        .map(|found| return found + verb_index + 1);
                    (index, Some((*first).clone()))
                }
                None => {
                    operands_read = false;
                    first_plain_operand(region, verb_index + 1)
                }
            }
        }
        WorktreePlaceVerb::Move => move_destination_operand(region, verb_index + 1)?,
    };
    let destination: DestinationReading = match current_start {
        None => DestinationReading::Unreadable(String::from(
            "the directory this command started in could not be read",
        )),
        Some(current) => match copy_start_directory(&arguments[..layout.prefix_len], current) {
            None => DestinationReading::Unreadable(String::from(
                "a global option before the subcommand is one this wrapper does not read, so it cannot tell which \
                 directory the destination is relative to",
            )),
            Some(start) => match &operand {
                Some(written) if operands_read => {
                    read_destination(start.as_path(), written.as_os_str())
                }
                _ => DestinationReading::Unreadable(String::from(
                    "this add is not a form this wrapper reads, so its destination could not be read",
                )),
            },
        },
    };
    return Some(WorktreePlaceQuestion {
        verb,
        arguments: arguments.to_vec(),
        destination_operand_index: operand_index,
        destination_operand: operand,
        destination,
    });
}

/// What:
///  The worktree command word pair after a global option the wrapper does not read.
/// Why:
///   A destination written after an unknown global option cannot be read against a starting directory,
///  so a worktree add or move behind one is refused as unreadable rather than left to Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function worktreeVerbAfterAnUnknownGlobal(args: string[], from: number): [WorktreePlaceVerb, number] | undefined;
/// ```
fn worktree_verb_after_an_unknown_global(
    arguments: &[OsString],
    from: usize,
) -> Option<(WorktreePlaceVerb, usize)> {
    let mut index: usize = from;
    while index + 1 < arguments.len() {
        if arguments[index].as_bytes() == b"worktree" {
            let verb: WorktreePlaceVerb = match arguments[index + 1].as_bytes() {
                b"add" => WorktreePlaceVerb::Add,
                b"move" => WorktreePlaceVerb::Move,
                _ => {
                    index += 1;
                    continue;
                }
            };
            return Some((verb, index));
        }
        index += 1;
    }
    return None;
}

/// What:
///  The destination operand of a `git worktree move` region and its index in the whole argument list.
/// Why:
///   A move takes two operands after its flags,
///  and the second is the destination.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function moveDestinationOperand(region: string[], offset: number): [number, string];
/// ```
fn move_destination_operand(
    region: &[OsString],
    offset: usize,
) -> Option<(Option<usize>, Option<OsString>)> {
    let mut operands: Vec<(usize, &OsString)> = Vec::<(usize, &OsString)>::new();
    let mut options_ended: bool = false;
    for (position, token) in region.iter().enumerate() {
        let bytes: &[u8] = token.as_bytes();
        if !options_ended && bytes == b"--" {
            options_ended = true;
            continue;
        }
        if !options_ended && bytes.starts_with(b"-") && bytes != b"-" {
            if bytes == b"-h" || bytes == b"--help" || bytes == b"--help-all" {
                return None;
            }
            continue;
        }
        operands.push((offset + position, token));
    }
    if operands.len() != 2 {
        return None;
    }
    let (index, token): (usize, &OsString) = operands[1];
    return Some((Some(index), Some(token.clone())));
}

/// What:
///  The first plain token of a `git worktree add` region and its index in the whole argument list.
/// Why:
///   A form this reading does not know still names its first plain token,
///  so a refusal can quote a command as it would be accepted,
///  while the destination itself stays unreadable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function firstPlainOperand(region: string[], offset: number): [number | undefined, string | undefined];
/// ```
fn first_plain_operand(
    region: &[OsString],
    offset: usize,
) -> (Option<usize>, Option<OsString>) {
    let mut options_ended: bool = false;
    for (found, token) in region.iter().enumerate() {
        let bytes: &[u8] = token.as_bytes();
        if !options_ended && bytes == b"--" {
            options_ended = true;
            continue;
        }
        if !options_ended && bytes.starts_with(b"-") && bytes != b"-" {
            continue;
        }
        return (Some(found + offset), Some(token.clone()));
    }
    return (None, None);
}

/// What:
///  Read a destination operand against the directory Git starts in.
/// Why:
///   Git creates missing parent directories and records the real path of the destination's existing part;
///  a final symbolic link,
///  a `..` in a missing part,
///  or an unreadable ancestor leaves the destination unreadable,
///  while a parent reached through a link resolves to the link's target.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readDestination(start: string, operand: string): DestinationReading;
/// ```
fn read_destination(
    start: &Path,
    operand: &OsStr,
) -> DestinationReading {
    let mut trimmed: &[u8] = operand.as_bytes();
    while let Some(rest) = trimmed.strip_suffix(b"/") {
        trimmed = rest;
    }
    let last: &[u8] = trimmed.rsplit(is_slash).next().unwrap_or(trimmed);
    if last.is_empty() || last == b"." || last == b".." {
        return DestinationReading::Unreadable(String::from(
            "its last path component is empty, `.` or `..`",
        ));
    }
    let written: &OsStr = OsStr::from_bytes(trimmed);
    let joined: PathBuf = if trimmed.starts_with(b"/") {
        PathBuf::from(written)
    } else {
        start.join(written)
    };
    if is_symbolic_link(joined.as_path()) {
        return DestinationReading::Unreadable(String::from(
            "the destination is a symbolic link, so Git would record the folder it links to and the wrapper cannot \
             tell which folder that is without following it",
        ));
    }
    let Some(existing) = nearest_existing_ancestor(joined.as_path()) else {
        return DestinationReading::Unreadable(String::from("none of its directories exists"));
    };
    let Ok(mut resolved) = std::fs::canonicalize(existing) else {
        return DestinationReading::Unreadable(String::from(
            "its nearest existing directory could not be resolved",
        ));
    };
    let Ok(rest) = joined.strip_prefix(existing) else {
        return DestinationReading::Unreadable(String::from(
            "its path could not be split at its nearest existing directory",
        ));
    };
    for part in rest.components() {
        match part {
            Component::Normal(name) => resolved.push(name),
            Component::CurDir => {}
            Component::ParentDir => {
                return DestinationReading::Unreadable(String::from(
                    "it has a `..` component in a part whose directory does not exist yet",
                ));
            }
            _ => {
                return DestinationReading::Unreadable(String::from(
                    "its path holds a component the wrapper cannot resolve",
                ));
            }
        }
    }
    return DestinationReading::Readable(resolved);
}

/// What:
///  The real path of a repository's worktree place below its main checkout.
/// Why:
///   The place is written relative to the main checkout's top level;
///  an existing place that is a symbolic link resolves to the folder Git records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resolvedWorktreePlace(mainRoot: string, place: string): string | undefined;
/// ```
pub(crate) fn resolved_worktree_place(
    main_root: &Path,
    place: &str,
) -> Option<PathBuf> {
    let joined: PathBuf = main_root.join(place);
    let existing: &Path = nearest_existing_ancestor(joined.as_path())?;
    let mut resolved: PathBuf = std::fs::canonicalize(existing).ok()?;
    let rest: &Path = joined.strip_prefix(existing).ok()?;
    for part in rest.components() {
        match part {
            Component::Normal(name) => resolved.push(name),
            Component::CurDir => {}
            _ => return None,
        }
    }
    return Some(resolved);
}

/// What:
///  Whether a resolved destination lies under a resolved place.
/// Why:
///   Paths compare by whole components,
///  so a sibling folder whose name starts with the place's name is not inside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const inside = destination.startsWith(place);
/// ```
pub(crate) fn destination_is_under_place(
    destination: &Path,
    place: &Path,
) -> bool {
    return destination != place && destination.strip_prefix(place).is_ok();
}
