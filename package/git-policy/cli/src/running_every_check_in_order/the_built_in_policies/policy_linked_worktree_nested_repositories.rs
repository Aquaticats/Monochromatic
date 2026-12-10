//! What:
//!  Keeping every nested Git repository a clean in a linked worktree would delete,
//!  and the one place a discarding form is let through or stopped.
//! Why:
//!  Git's clean with a second `-f` removes a nested repository whole,
//!  with its own history and its uncommitted files,
//!  and the outer worktree reports it as one ignored directory,
//!  so nothing else the policy reads can see the work inside it.
//!  The owner's answer for uncommitted work is "save,
//! then allow" (`conflict_side_guard.rs`),
//!  so the repository is moved beside the audit log and the clean runs as typed;
//!  a move that fails stops the command with the worktree as it was.
//!  The file also holds the two points a discarding form is let through,
//!  because both must ask this question before Git starts.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const saved = keepTheNestedRepositoriesACleanWouldDelete(facts, location, region, limits);
//! ```

/// The builder of the clean's own dry run,
///  and the parsed facts that decide whether the question applies.
use crate::running_the_real_git_program::what_clean_deletes_and_which_config_file_is_read_or_written::command_clean::{
    UNREADABLE_CLEAN_DELETION,
    clean_dry_run_arguments,
    parse_clean_region,
};
/// Which nested Git repositories that answer says the clean would delete.
use crate::running_the_real_git_program::what_clean_deletes_and_which_config_file_is_read_or_written::command_clean_nested_repositories::nested_repositories_the_clean_deletes;
/// The linked-worktree rule core.
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::the_guarded_commands::GuardedCommand;
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rule_linked_worktree_only::LINKED_WORKTREE_REQUIRED_CODE;
/// The notice that names where a saved nested repository went,
///  and the rejection when it could not be moved there.
use crate::saving_copies_of_what_a_command_would_throw_away::saying_where_a_clean_put_a_nested_repository::rule_linked_worktree_nested_repository_messages::{
    NotSaved,
    nested_repository_not_saved_message,
    saved_nested_repository_notice,
};
/// The bound on the folder of saved copies applied after a save.
use crate::saving_copies_of_what_a_command_would_throw_away::keeping_the_copies_and_audit_of_discarded_work::conflict_sides::{
    SavedCopy,
    prune_after_save,
};
/// The record of every decision.
use crate::saving_copies_of_what_a_command_would_throw_away::keeping_the_copies_and_audit_of_discarded_work::discard_audit_record::AuditOutcome;
use crate::saving_copies_of_what_a_command_would_throw_away::keeping_the_copies_and_audit_of_discarded_work::discard_audit::{record_audit, record_audit_with_copies};
/// The move of a nested repository the clean would delete.
use crate::saving_copies_of_what_a_command_would_throw_away::keeping_the_copies_and_audit_of_discarded_work::discarded_nested_repository::set_nested_repositories_aside;
/// The limits of the folder of saved copies.
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::reading_the_limits_of_the_saved_copies::discarded_prune_limits::Limits;
/// The place saved copies live.
use crate::saving_copies_of_what_a_command_would_throw_away::keeping_the_copies_and_audit_of_discarded_work::where_discarded_copies_live::SAVED_DIRECTORY;
/// The engine's findings and outcomes.
use crate::running_every_check_in_order::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::running_policies_in_order::PolicyOutcome;
/// Two of the three endings every check shares.
use crate::running_every_check_in_order::the_built_in_policies::the_answers_a_policy_gives::{
    clean,
    rejected,
};
/// The facts interface every check asks.
use crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::RepositoryFacts;
/// Where the command runs inside its worktree,
///  which is the directory Git prints a clean's names from.
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::repository_location::{
    RepositoryLocation,
    effective_directory,
};
/// The Git directories of an identity,
///  for naming the place saved copies live and the worktree the paths are below.
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::{
    common_directory,
    worktree_root,
};
/// `OsString` is owned operating-system text of raw bytes (sibling `String` must be UTF-8).
use std::ffi::OsString;
/// `Path`/`PathBuf` are borrowed/owned filesystem paths.
use std::path::PathBuf;

/// The clock reading the conflict copies are named with,
/// in milliseconds since the Unix epoch.
pub(crate) fn now_milliseconds() -> i64 {
    let elapsed: std::time::Duration = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    return i64::try_from(elapsed.as_millis()).unwrap_or(i64::MAX);
}

/// What:
///  What keeping the nested repositories of a clean left to do.
///  An `enum` is a closed set of named alternatives.
/// Why:
///   The three answers are handled differently:
///  nothing to keep lets the command run as it always did,
///  a save lets it run with a notice and an audit line naming the places,
///  and a refusal stops it with nothing changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NestedRepositories = { kind: 'nothing' } | { kind: 'saved'; copies; notice } | { kind: 'refused'; message };
/// ```
enum NestedRepositories {
    /// The clean deletes no nested repository,
    /// or Git deletes none of what it names.
    Nothing,
    /// Each repository is below the saved copies,
    /// and the notice names where.
    Saved {
        /// Where each repository went,
        /// for the audit line.
        copies: Vec<SavedCopy>,
        /// What the person reads before Git runs.
        notice: String,
    },
    /// A repository could not be kept,
    ///  the sentence says why and what to do,
    ///  and `copies` names every repository a stopped save left below the saved copies.
    Refused {
        /// What the person reads instead of the clean running.
        message: String,
        /// The repositories the stopped save moved and could not put back,
        ///  each with the place it is.
        copies: Vec<SavedCopy>,
    },
}

/// What:
///  Keep every nested Git repository the clean would delete,
/// whole,
/// before it runs.
///  `&RepositoryLocation` borrows where the command runs and which worktree it runs in.
/// Why:
///   A second `-f` removes a nested repository with its own history and its uncommitted files,
///  which no other copy of the surrounding repository holds;
///  the owner's answer for uncommitted work is to save it and let the command run
///  (`conflict_side_guard.rs`),
///  and refusing would only move the same loss to `rm -rf`.
///  Git itself says which paths the clean removes,
///  and the repository the clean deletes is the one below one of those paths,
///  found by looking inside the names Git printed and nowhere else.
///  A clean whose dry run Git refuses deletes nothing,
///  and Git then refuses the command itself in its own words.
///  A clean whose dry run never answered was read by nobody,
///  so it stops instead of running on a guess.
///  An interactive clean is not moved here at all:
///  its menu is answered after Git starts,
///  so the fixed transform keeps the repositories out of that menu by one force
///  (`rule_clean_interactive_nested_repositories.rs`),
///  and a repository moved before a menu is one the person never chose to delete.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function keepTheNestedRepositoriesACleanWouldDelete(facts, location, region, limits): NestedRepositories;
/// ```
fn keep_the_nested_repositories_a_clean_would_delete(
    facts: &mut dyn RepositoryFacts,
    location: &RepositoryLocation,
    region: &[OsString],
    discarded_limits: Limits,
) -> NestedRepositories {
    // A clean removes a nested repository only with a second `-f` (`builtin/clean.c`: `if (force > 1) rm_flags = 0`),
    //  and only when it descends into the directories it deletes ignored files from. Every other clean is Git's own
    //  business, and one force is Git's own protection of the repository.
    let Ok(parsed) = parse_clean_region(region, &[]) else {
        return NestedRepositories::Nothing;
    };
    if !parsed.deletes_ignored || !parsed.descends || parsed.forces < 2 {
        return NestedRepositories::Nothing;
    }
    // A menu is answered after Git starts, so nothing here can ask the person first; the transform that runs the clean
    //  with one force keeps the repositories where they are instead of moving them before a decision.
    if parsed.interactive {
        return NestedRepositories::Nothing;
    }
    let Some(root) = worktree_root(&location.identity) else {
        return NestedRepositories::Nothing;
    };
    // The directory the clean runs in, which is the directory Git prints the names of its deletions from.
    // `require-root` at `off`, at `warn` and the wrapper's own opt-out all leave a clean typed below the top
    //  unrefused (`SPEC.md`), and such a clean prints `./inner` rather than `sub/inner`.
    let printed_in: PathBuf = effective_directory(root, location.prefix.as_slice());
    let Some(common_dir) = common_directory(&location.identity) else {
        return NestedRepositories::Nothing;
    };
    let prefix: Vec<OsString> = facts.transaction_context().global_prefix;
    let Some(as_typed) = clean_dry_run_arguments(prefix.as_slice(), region) else {
        return NestedRepositories::Nothing;
    };
    let deleted: Vec<Vec<u8>> = match facts.clean_deleted_paths(as_typed) {
        Ok(answer) => answer,
        // Git refuses one clean region itself, `-x` written with `-X` (measured with Git 2.56.1:
        //  `fatal: options '-x' and '-X' cannot be used together`, exit 128). That clean deletes nothing, and Git's
        //  own refusal is the answer the person gets.
        Err(message)
            if parsed.both_ignored_modes && message.starts_with(UNREADABLE_CLEAN_DELETION) =>
        {
            return NestedRepositories::Nothing;
        }
        // Every other failed reading answered nothing about what the clean would delete, so a repository can
        //  stand behind it and the clean stops here rather than deleting it unseen.
        Err(message) => {
            return NestedRepositories::Refused {
                message,
                copies: Vec::<SavedCopy>::new(),
            };
        }
    };
    let repositories: Vec<Vec<u8>> =
        match nested_repositories_the_clean_deletes(deleted.as_slice(), root, printed_in.as_path())
        {
            Ok(found) => found,
            Err(message) => {
                return NestedRepositories::Refused {
                    message,
                    copies: Vec::<SavedCopy>::new(),
                };
            }
        };
    if repositories.is_empty() {
        return NestedRepositories::Nothing;
    }
    let milliseconds: i64 = now_milliseconds();
    match set_nested_repositories_aside(common_dir, root, repositories.as_slice(), milliseconds) {
        Ok(copies) => {
            let unpruned: String = prune_after_save(
                common_dir,
                copies.as_slice(),
                milliseconds,
                discarded_limits,
            );
            return NestedRepositories::Saved {
                notice: format!(
                    "{}{unpruned}",
                    saved_nested_repository_notice(copies.as_slice())
                ),
                copies,
            };
        }
        Err(stopped) => {
            let saved_root: PathBuf = common_dir.join(SAVED_DIRECTORY);
            return NestedRepositories::Refused {
                message: nested_repository_not_saved_message(NotSaved {
                    repositories: repositories.as_slice(),
                    failure: &stopped.failure,
                    saved_root: saved_root.as_path(),
                    still_moved: stopped.still_moved.as_slice(),
                }),
                copies: stopped.still_moved,
            };
        }
    }
}

/// What:
///  Every part of the decision to let one form run.
///  A `struct` is a record with named fields.
/// Why:
///   The saved nested repositories of a clean are kept at the one point a form is let through,
///  and both such points hold the same seven things;
///  one record keeps them from drifting apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AllowedForm = { facts; command; location; region; seen; dirty; discardedLimits; notices };
/// ```
pub(crate) struct AllowedForm<'a> {
    /// The facts every question is asked.
    pub(crate) facts: &'a mut dyn RepositoryFacts,
    /// The guarded form being let through.
    pub(crate) command: GuardedCommand,
    /// Where the command runs.
    pub(crate) location: &'a RepositoryLocation,
    /// The tokens after the subcommand.
    pub(crate) region: &'a [OsString],
    /// The command as Git will run it,
    /// aliases included.
    pub(crate) seen: &'a [OsString],
    /// What the policy measured,
    ///  or nothing when it asked no question.
    pub(crate) dirty: Option<bool>,
    /// The age and size limits of the folder of saved copies.
    pub(crate) discarded_limits: Limits,
    /// The notices the person reads before Git runs.
    pub(crate) notices: &'a mut Vec<String>,
}

/// What:
///  Let one form run,
/// keeping every nested repository a clean would delete first,
///  and leave the one audit line that says what happened.
/// Why:
///   The clean forms are the only ones whose second force removes another repository;
///  every other form reaches the same allowed line it always left,
///  and a refused save stops the command before Git starts,
///  with the worktree exactly as it was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function allowADiscardingForm(form: AllowedForm): PolicyOutcome;
/// ```
pub(crate) fn allow_a_discarding_form(form: AllowedForm<'_>) -> PolicyOutcome {
    if matches!(
        form.command,
        GuardedCommand::CleanIgnored | GuardedCommand::CleanIgnoredOnly
    ) {
        match keep_the_nested_repositories_a_clean_would_delete(
            form.facts,
            form.location,
            form.region,
            form.discarded_limits,
        ) {
            NestedRepositories::Nothing => {}
            NestedRepositories::Saved {
                copies,
                notice,
            } => {
                let mut places: Vec<String> = Vec::<String>::new();
                for copy in &copies {
                    let saved_to: String = match copy.saved_to.as_ref() {
                        Some(place) => place.display().to_string(),
                        None => String::from("none"),
                    };
                    places.push(format!("{} => {}", copy.path, saved_to));
                }
                form.notices.push(notice);
                record_audit_with_copies(
                    &form.location.identity,
                    form.command,
                    AuditOutcome::SavedNestedRepository,
                    form.seen,
                    form.dirty,
                    places.as_slice(),
                );
                return clean();
            }
            NestedRepositories::Refused {
                message,
                copies,
            } => {
                let mut places: Vec<String> = Vec::<String>::new();
                for copy in &copies {
                    let saved_to: String = match copy.saved_to.as_ref() {
                        Some(place) => place.display().to_string(),
                        None => String::from("none"),
                    };
                    places.push(format!("{} => {}", copy.path, saved_to));
                }
                // A rejection that left a repository under the saved copies names where it is;
                //  one that left none is a worktree nobody can tell apart from the one before the command.
                if places.is_empty() {
                    record_audit(
                        &form.location.identity,
                        form.command,
                        AuditOutcome::Rejected,
                        form.seen,
                        None,
                    );
                } else {
                    record_audit_with_copies(
                        &form.location.identity,
                        form.command,
                        AuditOutcome::Rejected,
                        form.seen,
                        None,
                        places.as_slice(),
                    );
                }
                return rejected(LINKED_WORKTREE_REQUIRED_CODE, message);
            }
        }
    }
    record_audit(
        &form.location.identity,
        form.command,
        AuditOutcome::Allowed,
        form.seen,
        form.dirty,
    );
    return clean();
}
