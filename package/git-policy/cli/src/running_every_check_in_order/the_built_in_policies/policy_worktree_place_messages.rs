//! What:
//!  The sentences a worktree refused by the worktree-place policy is reported with:
//!  the command as typed,
//!  the refused destination,
//!  the place the repository keeps its worktrees under,
//!  what did not happen,
//!  and every way forward.
//! Why:
//!  Rule `DGT` asks a diagnostic to name the affected input,
//!  the uncertainty,
//!  and every valid remediation path;
//!  a destination the wrapper could not read is refused with the reason rather than a place refusal.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! outsidePlaceMessage({ question, place, destination });
//! ```

use crate::running_every_check_in_order::the_built_in_policies::worktree_place_destination::{
    WorktreePlaceQuestion,
    WorktreePlaceVerb,
};
use crate::understanding_the_git_command_you_typed::spellings_that_switch_the_wrapper_off::escape_hatch_spellings::WORKTREE_PLACE_ESCAPE_HATCH;
use crate::waits_logs_names_and_checksums_used_everywhere::answering_the_byte_questions_a_scan_of_git_output_asks::the_bytes_that_separate_lines_paths_and_words::is_slash;
use std::ffi::{
    OsStr,
    OsString,
};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

/// What:
///  One word quoted the way a shell reads it,
///  for a printed command a person can copy.
/// Why:
///  A path holding a space or a quote must reach the shell as one word,
///  and the crate already owns the quoting every shell reads alike.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const quoted = shellQuote(word);
/// ```
fn quoted(word: &[u8]) -> String {
    return monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote(word);
}

/// What:
///  A path quoted for a printed command.
/// Why:
///   Paths are raw bytes and carry no UTF-8 promise.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// quotedPath(path);
/// ```
fn quoted_path(path: &Path) -> String {
    return quoted(path.as_os_str().as_bytes());
}

/// What:
///  The words after `git` as one shell command.
/// Why:
///   The refusal quotes the command the person typed and the command it would accept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function joined(words: string[]): string;
/// ```
fn joined(words: &[OsString]) -> String {
    let mut text: String = String::from("git");
    for word in words {
        text.push(' ');
        text.push_str(quoted(word.as_bytes()).as_str());
    }
    return text;
}

/// What:
///  The name the accepted command gives the worktree:
///  the last component of the destination,
///  or `worktree` when it has none.
/// Why:
///   A person reading the accepted command sees a worktree named as they named theirs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const name = destination.endsWith('/') ? ... : basename(destination);
/// ```
fn destination_name(question: &WorktreePlaceQuestion) -> OsString {
    let Some(operand) = &question.destination_operand else {
        return OsString::from("worktree");
    };
    let mut bytes: &[u8] = operand.as_bytes();
    while let Some(rest) = bytes.strip_suffix(b"/") {
        bytes = rest;
    }
    let last: &[u8] = bytes.rsplit(is_slash).next().unwrap_or(bytes);
    if last.is_empty() || last == b"." || last == b".." {
        return OsString::from("worktree");
    }
    return OsStr::from_bytes(last).to_os_string();
}

/// What:
///  The command as it would be accepted:
///  the typed words with the destination under the place.
/// Why:
///   A person can copy it and run it,
///  and every option they wrote stays as they wrote it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function acceptedCommand(question: WorktreePlaceQuestion, place: string): string;
/// ```
fn accepted_command(
    question: &WorktreePlaceQuestion,
    place: &Path,
) -> String {
    let suggestion: OsString = place.join(destination_name(question)).into_os_string();
    let mut words: Vec<OsString> = question.arguments.clone();
    match question.destination_operand_index {
        Some(index) if index < words.len() => {
            words[index] = suggestion;
        }
        _ => {
            words = vec![
                OsString::from("worktree"),
                OsString::from(question.verb.word()),
                suggestion,
            ];
        }
    }
    return joined(words.as_slice());
}

/// What:
///  The sentence for a destination outside the place.
/// Why:
///   It names the command,
///  the refused destination,
///  the expected place and its setting,
///  what did not happen,
///  and the ways forward,
///  including the one-command escape hatch and `/usr/bin/git`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// outsidePlaceMessage({ question, place, destination });
/// ```
pub(crate) fn outside_place_message(
    question: &WorktreePlaceQuestion,
    place: &Path,
    destination: &Path,
) -> String {
    let verb: WorktreePlaceVerb = question.verb;
    match verb {
        WorktreePlaceVerb::Add => {
            return format!(
                "monochromatic-git-policy-cli: refused `{}`: this repository keeps its worktrees under {} \
             (monochromatic-git-policy-cli.config.jsonc, option policies.worktree-place.place), and {} is not under it. \
             {} Ways forward: add the worktree under the place, as in `{}`; change the place for this repository in \
             monochromatic-git-policy-cli.config.jsonc; pass {WORKTREE_PLACE_ESCAPE_HATCH} directly after `add` for \
             this one command; or run `/usr/bin/git {}` which does not go through this wrapper.",
                joined(question.arguments.as_slice()),
                quoted_path(place),
                quoted_path(destination),
                verb.did_nothing(),
                accepted_command(question, place),
                joined(question.arguments.as_slice())
                    .strip_prefix("git ")
                    .unwrap_or(""),
            );
        }
        WorktreePlaceVerb::Move => {
            return format!(
                "monochromatic-git-policy-cli: refused `{}`: this repository keeps its worktrees under {} \
             (monochromatic-git-policy-cli.config.jsonc, option policies.worktree-place.place), and {} is not under it. \
             {} Ways forward: move the worktree under the place, as in `{}`; change the place for this repository in \
             monochromatic-git-policy-cli.config.jsonc; pass {WORKTREE_PLACE_ESCAPE_HATCH} directly after `move` for \
             this one command; or run `/usr/bin/git {}` which does not go through this wrapper.",
                joined(question.arguments.as_slice()),
                quoted_path(place),
                quoted_path(destination),
                verb.did_nothing(),
                accepted_command(question, place),
                joined(question.arguments.as_slice())
                    .strip_prefix("git ")
                    .unwrap_or(""),
            );
        }
    }
}

/// What:
///  The one line for a destination inside the linked worktree the command runs in.
/// Why:
///  Worktrees belong under the place of the main checkout,
///  never nested inside another worktree;
///  the line names the place,
///  the command that would be accepted and the one-command flag.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// insideALinkedWorktreeMessage({ question, place, destination, linked });
/// ```
pub(crate) fn inside_a_linked_worktree_message(
    question: &WorktreePlaceQuestion,
    place: &Path,
    destination: &Path,
    linked: &Path,
) -> String {
    return format!(
        "monochromatic-git-policy-cli: refused `{}`: worktrees belong under {} below the main checkout, and {} lies inside the linked worktree {}, not under the place. {} Ways forward: add the worktree under the place, as in `{}`; pass {WORKTREE_PLACE_ESCAPE_HATCH} directly after `{}` to do it all the same for this one command; or run `/usr/bin/git {}` which does not go through this wrapper.",
        joined(question.arguments.as_slice()),
        quoted_path(place),
        quoted_path(destination),
        quoted_path(linked),
        question.verb.did_nothing(),
        accepted_command(question, place),
        question.verb.word(),
        joined(question.arguments.as_slice())
            .strip_prefix("git ")
            .unwrap_or(""),
    );
}

/// What:
///  The sentence for a destination the wrapper cannot read.
/// Why:
///   The message says what could not be read and why,
///  never claiming a place was broken,
///  and names the same ways forward.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// unreadableDestinationMessage({ question, place, reason });
/// ```
pub(crate) fn unreadable_destination_message(
    question: &WorktreePlaceQuestion,
    place: &Path,
    reason: &str,
) -> String {
    return format!(
        "monochromatic-git-policy-cli: refused `{}`: this repository keeps its worktrees under {} \
         (monochromatic-git-policy-cli.config.jsonc, option policies.worktree-place.place), and the destination \
         could not be read: {reason}. {} Ways forward: name a plain folder path this wrapper can read, without a link or a \
         `..` in a part that does not exist yet, and add it under the place, as in `{}`; change the place for this repository in \
         monochromatic-git-policy-cli.config.jsonc; pass {WORKTREE_PLACE_ESCAPE_HATCH} directly after `{}` for this \
         one command; or run `/usr/bin/git {}` which does not go through this wrapper.",
        joined(question.arguments.as_slice()),
        quoted_path(place),
        question.verb.did_nothing(),
        accepted_command(question, place),
        question.verb.word(),
        joined(question.arguments.as_slice())
            .strip_prefix("git ")
            .unwrap_or(""),
    );
}
