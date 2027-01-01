//! What:
//!  The worktree plans a forwarded command's decision reads:
//!  the plan of a `git worktree add` the cheap-worktree ladder serves,
//!  the destination any form of an add names,
//!  the plan of a plain `git worktree remove`,
//!  and the worktree and force count that a slot refusal reads from the same command.
//! Why:
//!  Every one of them reads the same resolved command and the same directory the command was started in,
//!  so they stand together in one file and the file that decides how a forwarded command runs
//!  names them rather than carrying their own reading of Git's grammar.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // planWorktreeAdd / planCopyDestination / planWorktreeRemove / planRemovalTarget,
//! // each read from a resolved command and the directory Git starts in.
//! ```

/// Import the reader that answers the directory Git starts in from the global options,
///  and whether an add's own words ask for quiet.
use crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_add_plan::{
    parse_add_plan,
    start_directory,
};
/// Import the same reading for the destination of an add in any form of Git's options.
use crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_add_plan_copy_destination::parse_copy_destination;
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::worktree_add_arguments::copy_start_directory;
/// Import the reading of a removal's target and of the removal plan the ladder serves.
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_plan::{
    count_of_the_force,
    parse_removal_target,
    parse_remove_plan,
};
/// Import the command as the wrapper's own reader resolved it.
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::forwarded_command::ResolvedCommand;
/// Import the two plan shapes these functions answer,
///  and the reading of a path.
#[cfg(target_os = "linux")]
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::WorktreeIdentity;
#[cfg(target_os = "linux")]
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_command_facts::CopyFacts;
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_command_facts::{
    AddPlan,
    RemovePlan,
};
/// What:
///  `Path` and `PathBuf` are a borrowed and an owned filesystem path of raw OS bytes
///  (the siblings `&str` and `String` carry text that must be UTF-8).
/// Why:
///  A worktree's name is a directory name,
///  which no operating system promises to be text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // string, but byte-preserving and with path rules.
/// ```
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::worktree_add_arguments::add_requests_help;
use crate::the_link_between_a_worktree_and_its_git_registration::the_pointer_a_prune_keeps::a_prune_that_removes_nothing;
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};
/// Import what the decision answers and the recording of a removal.
/// What:
///     `Action` is what a planned command ends as;
/// `record_the_removal_git_will_perform` notes the entries a removal takes.
/// Why:
///     A removal no copy run carries is refused or recorded before Git alone removes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action } from './theDecisionOneCommandEndsIn';
/// import { recordTheRemovalGitWillPerform } from './worktreeCopyForward';
/// ```
use super::the_decision_one_command_ends_in::Action;
use super::worktree_copy_forward::record_the_removal_git_will_perform;

/// What:
///  The plan of a `git worktree add` in a form the cheap-worktree ladder serves,
/// read from the resolved command and the directory this command was started in.
/// Why:
///   The destination is relative to the directory Git starts in,
/// which the global `-C` options move;
/// a directory the caller could not name or a form outside the table leaves the command to plain Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function planWorktreeAdd(command: ResolvedCommand, current?: string): AddPlan | undefined;
/// ```
pub(super) fn plan_worktree_add(
    command: &ResolvedCommand,
    current: Option<&Path>,
) -> Option<AddPlan> {
    // What: the directory Git starts in, read from the global options before the subcommand, or nothing when the
    //  caller's words name none this build can read.
    // Why: the `?` here is what leaves an add no ladder serves to plain Git, because every plan below is relative
    //  to that directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const start = startDirectory(command.arguments.slice(0, command.subcommandIndex), current);
    // if (start === undefined) return undefined;
    // ```
    let start: PathBuf = start_directory(&command.arguments[..command.subcommand_index], current?)?;
    // What: the plan the add's own words make, read from the same directory.
    // Why: the ladder serves only the forms that table knows, and everything else is Git's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return parseAddPlan(command.arguments, command.subcommandIndex, start);
    // ```
    return parse_add_plan(
        command.arguments.as_slice(),
        command.subcommand_index,
        start.as_path(),
    );
}

/// What:
///  The destination of a `git worktree add` in any form of Git's documented options,
/// read from the resolved command and the directory this command was started in.
/// Why:
///   The ignored-state copy goes to the worktree this command created,
/// which the command line names;
/// a form the reading does not know leaves the destination unknown,
/// and the copy then says it did not run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function planCopyDestination(command: ResolvedCommand, current?: string): string | undefined;
/// ```
pub(super) fn plan_copy_destination(
    command: &ResolvedCommand,
    current: Option<&Path>,
) -> Option<PathBuf> {
    // What: the directory Git starts in, read over Git's whole global table.
    // Why: the destination is relative to it, and a `-c` or a `--git-dir` before the subcommand changes nothing
    //  about where the operand lies.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const start = copyStartDirectory(command.arguments.slice(0, command.subcommandIndex), current);
    // if (start === undefined) return undefined;
    // ```
    let start: PathBuf =
        copy_start_directory(&command.arguments[..command.subcommand_index], current?)?;
    // What: the destination the add's own words name.
    // Why: the copy follows the worktree the command creates, and a form this reading does not know leaves it
    //  unnamed rather than guessed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return parseCopyDestination(command.arguments, command.subcommandIndex, start);
    // ```
    return parse_copy_destination(
        command.arguments.as_slice(),
        command.subcommand_index,
        start.as_path(),
    );
}

/// What:
///  The plan of a plain `git worktree remove <directory>`,
/// read from the resolved command and the directory this command was started in.
/// Why:
///   The directory is relative to where Git starts,
/// which the global `-C` options move,
/// and Git picks a registered worktree by the last components of its path before it reads the name as a path,
/// so the common directory that holds that list is passed beside the start directory.
/// Anything else is Git's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function planWorktreeRemove(arguments: string[], index: number, commonDir?: string, current?: string): RemovePlan | undefined;
/// ```
pub(super) fn plan_worktree_remove(
    arguments: &[OsString],
    subcommand_index: usize,
    common_dir: Option<&Path>,
    current: Option<&Path>,
) -> Option<RemovePlan> {
    // What: the directory Git starts in, or nothing when these words name none this build reads.
    // Why: a removal plan whose start directory is unknown would name a worktree nobody asked for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const start = startDirectory(command.arguments.slice(0, command.subcommandIndex), current);
    // if (start === undefined) return undefined;
    // ```
    let start: PathBuf = start_directory(&arguments[..subcommand_index], current?)?;
    // What: the removal plan, read from the words, the start directory and the common directory.
    // Why: the ladder serves only the forms that table knows, and Git takes the rest.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return parseRemovePlan(command.arguments, command.subcommandIndex, start, commonDir);
    // ```
    return parse_remove_plan(arguments, subcommand_index, start.as_path(), common_dir);
}

/// What:
/// A fresh removal plan for the command the caller gave the wrapper.
/// Why:
/// A shell alias may run a removal inside a shell.
/// The wrapper must leave that removal to the shell even when it can identify the worktree for its refusal checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (command.word() === 'worktree') return planWorktreeRemove(command.words, command.index, common, start);
/// ```
pub(super) fn plan_the_callers_removal(
    command: &ResolvedCommand,
    common: Option<&Path>,
    start: Option<&Path>,
) -> Option<RemovePlan> {
    if command.word() != b"worktree" {
        return None;
    }
    return plan_worktree_remove(
        command.arguments.as_slice(),
        command.subcommand_index,
        common,
        start,
    );
}

/// What:
/// The worktree a `git worktree remove` names and its force count in every spelling Git accepts,
///  read from the resolved command and the directory this command was started in.
/// Why:
///   The refusal of a removal of a bound slot reads the command whatever its options,
///  and the operand's relation to the directory Git starts in is the same one the plan reads.
///  The start directory is read over Git's whole global table rather than the ladder's short list,
///  because `-c`,
///  `--no-optional-locks` and a `--git-dir` change nothing about
///  where the operand lies and must not hide it from the refusal;
///  a spelling that table does not know still names a registered worktree,
///  which is what Git matches first (`parse_removal_target`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function planRemovalTargetAndForce(command?, commonDir?, current?): [string | undefined, number];
/// ```
pub(super) fn plan_removal_target_and_force(
    slot_command: Option<&ResolvedCommand>,
    common_dir: Option<&Path>,
    start_directory: Option<&Path>,
) -> (Option<PathBuf>, usize) {
    let (Some(command), Some(current)) = (slot_command, start_directory) else {
        return (None, 0);
    };
    if command.word() != b"worktree" {
        return (None, 0);
    }
    // What: the directory Git starts in, read over Git's whole global table.
    // Why: the refusal reads every spelling of a removal, so a start directory the short ladder would not read
    //  must not hide the operand from it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (command?.word() !== 'worktree' || current === undefined) return [undefined, 0];
    // const start = copyStartDirectory(command.arguments.slice(0, command.subcommandIndex), current);
    // ```
    let start: Option<PathBuf> =
        copy_start_directory(&command.arguments[..command.subcommand_index], current);
    // What: the registered worktree the removal names, or nothing when the words name none this reading follows.
    // Why: a removal the wrapper cannot place is left to Git, and one it can place reaches the slot refusals.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const target = parseRemovalTarget(command.arguments, command.subcommandIndex, start, commonDir);
    // if (target === undefined) return [undefined, 0];
    // return [target, countOfTheForce(command.arguments.slice(command.subcommandIndex + 2))];
    // ```
    let Some(target) = parse_removal_target(
        command.arguments.as_slice(),
        command.subcommand_index,
        start.as_deref(),
        common_dir,
    ) else {
        return (None, 0);
    };
    // A matched target proves that the command and its remove subcommand precede these options.
    let force = count_of_the_force(&command.arguments[command.subcommand_index + 2..]);
    return (Some(target), force);
}

/// What:
///  The selected worktree commands that may retry an owed origin after a successful run.
/// Why:
///  Only Git's resolved builtins can establish which repository operation succeeded.
///  A help page or a prune preview must leave all pending records untouched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const retry = retriesPendingOrigins(resolved);
/// ```
pub(super) fn retries_pending_origins(command: &ResolvedCommand) -> bool {
    if !cfg!(target_os = "linux") || !command.is_builtin() || command.word() != b"worktree" {
        return false;
    }
    let Some((verb, words)) = command.region().split_first() else {
        return false;
    };
    match verb.as_encoded_bytes() {
        b"add" => return !add_requests_help(command.region()),
        b"prune" if a_prune_that_removes_nothing(command.region()) => return false,
        b"remove" | b"list" | b"prune" | b"repair" => {}
        _ => return false,
    }
    for word in words {
        let bytes: &[u8] = word.as_encoded_bytes();
        if bytes == b"--" {
            break;
        }
        if bytes == b"--help"
            || bytes == b"--help-all"
            || (bytes.starts_with(b"-") && !bytes.starts_with(b"--") && bytes.contains(&b'h'))
        {
            return false;
        }
    }
    return true;
}

/// What:
///  Decide whether Git named a worktree removal.
/// Why:
///  A removal keeps its deletion record even when the copy is skipped or the command carries a force.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const removal = isRemoval(command);
/// ```
pub(super) fn is_removal(read: &ResolvedCommand) -> bool {
    return read.word() == b"worktree"
        && match read.arguments.get(read.subcommand_index + 1) {
            Some(word) => word.as_encoded_bytes() == b"remove",
            None => false,
        };
}

/// What:
///     what happens before Git alone removes a worktree:
///     an unforced removal that would destroy Git work ends here,
///     and otherwise the entries the removal takes are recorded.
///     `Option<Action>` is that ending,
///     or nothing.
///     `(&Path, &Path)` pairs the common Git directory with the worktree.
/// Why:
///     No copy run asks these two questions for such a removal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function beforeGitAloneRemoves(realGit, settings, overlay, force, [commonDir, target], stderr): Action | undefined
/// ```
pub(super) fn before_git_alone_removes(
    real_git: &Path,
    settings: &[OsString],
    overlay: &[(OsString, OsString)],
    removal_force: usize,
    removal: (&Path, &Path),
    stderr: &str,
) -> Option<Action> {
    let (common, target) = removal;
    // What:     `&& let Some(refusal) = ..` asks the question only for an unforced removal.
    // Why:      A forced removal is the person's own word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (force === 0) { const refusal = gitWorkRefused(...); if (refusal) return exit(refusal); }
    // ```
    if removal_force == 0
        && let Some(refusal) =
            crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_git_work_it_would_destroy::a_typed_removal_of_git_work_refused(
                real_git, overlay, common, target,
            )
    {
        return Some(Action::Exit {
            code: crate::converting_the_main_checkout::subvolume_command::REFUSED_EXIT_CODE,
            stdout: String::new(),
            stderr: format!("{stderr}{refusal}\n"),
        });
    }
    record_the_removal_git_will_perform(real_git, settings, overlay, common, target);
    return None;
}

/// What:
///  Carry a managed removal target when Git starts outside any worktree.
/// Why:
///  A command in the Git directory can still name a clone.
///  Only the removal itself may read the pool.
///  Without a record directory there is no clone for the wrapper to check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const copy = removalOutsideAWorktree(command, commonDirectory, settings, start);
/// ```
#[cfg(target_os = "linux")]
pub(super) fn removal_outside_a_worktree(
    command: Option<&ResolvedCommand>,
    common_dir: Option<PathBuf>,
    removal_settings: &[std::ffi::OsString],
    current: Option<&Path>,
) -> Option<CopyFacts> {
    let common = common_dir.as_deref()?;
    if !crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::home_folder(common).is_dir() {
        return None;
    }
    let (target, removal_force) = plan_removal_target_and_force(command, Some(common), current);
    return Some(CopyFacts {
        identity: WorktreeIdentity::OutsideWorktree,
        common_dir,
        creates: false,
        destination: None,
        add_plan: None,
        // The copy and removal plans for a linked worktree need a checkout to start in.
        remove_plan: None,
        removal_target: Some(target?),
        removal_force,
        removal_settings: removal_settings.to_vec(),
        quiet: false,
    });
}
