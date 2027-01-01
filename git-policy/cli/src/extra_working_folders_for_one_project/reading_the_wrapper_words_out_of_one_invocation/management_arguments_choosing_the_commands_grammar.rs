//! What:
//!  The grammar of `git monochromatic-git-policy-cli <command>`,
//!  which the leading command word selects:
//!  the wrapper's own management namespace.
//! Why:
//!  `check` and `fix` run policies over an explicit scope;
//!  `doctor` lists the traditional hooks a repository holds;
//!  `kept-references` lists the references the wrapper keeps commits on,
//!  with what the next pruning would take,
//!  and runs one pruning with `--prune`;
//!  `cancel-worktree-removal` and `settle-worktree-clone-record` are the ZFS route's two words,
//!  each reading its own operands;
//!  `trust`,
//!  `untrust` and `status` are retired with executable configuration and only explain that.
//!  An invocation naming two commands is refused for its stray argument rather than guessed at.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // parseManagementArgs(['check', '--all']) => { command: 'check', all: true, policies: [], pathspecs: [] }
//! ```

/// The words the grammar answers with.
use crate::extra_working_folders_for_one_project::reading_the_wrapper_words_out_of_one_invocation::management_arguments::{
    ManagementAction,
    ManagementRefusal,
    RetiredCommand,
};
/// The operands of `check` and `fix`,
/// and of the retired trust commands.
use crate::extra_working_folders_for_one_project::reading_the_wrapper_words_out_of_one_invocation::management_arguments_the_operands_of_each_command::{
    parse_direct,
    parse_retired,
};
/// The grammar of the subvolume migration command,
/// parsed apart.
use crate::converting_the_main_checkout::subvolume_arguments::parse_migrate_arguments;
/// The grammar of the worktree conversion command,
/// parsed apart.
use crate::extra_working_folders_for_one_project::converting_a_linked_worktree::worktree_convert_arguments::parse_convert_arguments;
/// The word the grammar reads for the settling command.
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::the_commands_that_cancel_a_clone_removal_and_settle_a_clone_record::the_settling_commands_word::SETTLE_COMMAND_WORD;
/// The grammar of `git monochromatic-git-policy-cli settle-worktree-clone-record`,
/// which settles a slot whose recorded clone is gone.
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::settling_the_records_of_a_zfs_clone::settling_request::parse_settling_arguments;
/// What:
///  The grammar of `git monochromatic-git-policy-cli cancel-worktree-removal <slot>`,
///  which plan step 17 builds the removal's way back with.
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::cancel_arguments::{
    CANCEL_COMMAND_WORD,
    parse_cancel_arguments,
};
/// What:
///  `OsString` is owned operating-system text of raw OS bytes (sibling `String` must be UTF-8).
/// Why:
///   The command word and every operand are the exact bytes the caller gave.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // string[] argv, but byte-preserving.
/// ```
use std::ffi::OsString;

/// What:
///  Parse the arguments after `git monochromatic-git-policy-cli` into one action or refusal.
/// Why:
///   The leading command name selects one grammar,
///  so an invocation naming two commands is refused for its stray argument rather than guessed at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseManagementArguments(args: string[]): ManagementAction;
/// ```
pub fn parse_management_arguments(
    arguments: &[OsString]
) -> Result<ManagementAction, ManagementRefusal> {
    // What: `let Some(name) = arguments.first() else { ... };` unwraps the command name.
    // Why:  A bare `git monochromatic-git-policy-cli` names no command.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [name, ...rest] = args; if (name === undefined) return MANAGEMENT_REFUSED;
    // ```
    let Some(name) = arguments.first() else {
        return Err(ManagementRefusal::Usage);
    };
    // `&arguments[1..]` borrows every argument after the first.
    let rest: &[OsString] = &arguments[1..];
    if name == "--help" || name == "-h" {
        if !rest.is_empty() {
            return Err(ManagementRefusal::Usage);
        }
        return Ok(ManagementAction::Help);
    }
    if name == "trust" {
        return parse_retired(RetiredCommand::Trust, rest);
    }
    if name == "untrust" {
        return parse_retired(RetiredCommand::Untrust, rest);
    }
    if name == "status" {
        return parse_retired(RetiredCommand::Status, rest);
    }
    // `doctor` takes one option or none, so any other argument is a usage error.
    if name == "doctor" {
        // What:     `match` on the slice of remaining words: none, exactly `--every-line`, or anything else.
        // Why:      the word asks for every line in place of the short report.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (rest.length === 0) return { everyLine: false };
        // if (rest.length === 1 && rest[0] === '--every-line') return { everyLine: true };
        // ```
        return match rest {
            [] => Ok(ManagementAction::Doctor {
                every_line: false,
            }),
            [word] if word == "--every-line" => Ok(ManagementAction::Doctor {
                every_line: true,
            }),
            _ => Err(ManagementRefusal::Usage),
        };
    }
    if name == "migrate-to-subvolume" {
        return Ok(ManagementAction::MigrateToSubvolume(
            parse_migrate_arguments(rest),
        ));
    }
    if name == "convert-worktree-to-subvolume" {
        return Ok(ManagementAction::ConvertWorktree(parse_convert_arguments(
            rest,
        )));
    }
    if name == "service" {
        return match rest {
            [word] if word == "status" => Ok(ManagementAction::ServiceStatus),
            [word] if word == "stop" => Ok(ManagementAction::ServiceStop),
            [word] if word == "settle-earlier-batches" => {
                Ok(ManagementAction::SettleEarlierBatches)
            }
            [word] if word == "stop-units-of-removed-worktrees" => {
                Ok(ManagementAction::StopUnitsOfRemovedWorktrees)
            }
            _ => Err(ManagementRefusal::Usage),
        };
    }
    if name == "kept-references" {
        return match rest {
            [] => Ok(ManagementAction::KeptReferences {
                prune: false,
            }),
            [option] if option == "--prune" => Ok(ManagementAction::KeptReferences {
                prune: true,
            }),
            _ => Err(ManagementRefusal::Usage),
        };
    }
    if name == "parked-merges" {
        return match rest {
            [] => Ok(ManagementAction::ParkedMerges {
                take_back: None,
            }),
            [option, selector] if option == "--take-back" => {
                let Some(text) = selector.to_str() else {
                    return Err(ManagementRefusal::Usage);
                };
                if text.is_empty() {
                    return Err(ManagementRefusal::Usage);
                }
                Ok(ManagementAction::ParkedMerges {
                    take_back: Some(String::from(text)),
                })
            }
            _ => Err(ManagementRefusal::Usage),
        };
    }
    // The two ZFS route words read their own operands, so a wrong word inside them answers the
    // condition's own sentence and status rather than the namespace's usage.
    if name == CANCEL_COMMAND_WORD {
        return Ok(ManagementAction::CancelWorktreeRemoval(
            parse_cancel_arguments(rest),
        ));
    }
    if name == SETTLE_COMMAND_WORD {
        return Ok(ManagementAction::SettleWorktreeCloneRecord(
            parse_settling_arguments(rest),
        ));
    }
    if name == "check" {
        return parse_direct(false, rest);
    }
    if name == "fix" {
        return parse_direct(true, rest);
    }
    return Err(ManagementRefusal::Usage);
}

/// Grammar controls stay out of the release executable.
#[cfg(test)]
#[path = "management_arguments_tests.rs"]
mod tests;
