//! What:
//!  Finding every nested Git repository a clean in a linked worktree would delete,
//!  logging it and its branch tips,
//!  naming it to the person,
//!  and the one place a discarding form is let through or stopped.
//! Why:
//!  Git's clean with a second `-f` removes a nested repository whole,
//!  with its own history and its uncommitted files,
//!  and the outer worktree reports it as one ignored directory,
//!  so nothing else the policy reads can see the work inside it.
//!  The owner answered on 2026-11-15 "Delete and log (Recommended)":
//!  the clean deletes the repository as real Git does,
//!  the wrapper logs the command,
//!  the repository's path and the tips of its branches,
//!  and keeps no saved copy.
//!  The file also holds the two points a discarding form is let through,
//!  because both must ask this question before Git starts.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const named = nameAndLogTheNestedRepositoriesACleanWouldDelete(facts, location, region);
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
/// The named facts an audit record carries.
use crate::saving_copies_of_what_a_command_would_throw_away::keeping_the_copies_and_audit_of_discarded_work::discard_audit_facts::{
    AuditFact,
    NestedRepositoryAudit,
};
/// The record of every decision.
use crate::saving_copies_of_what_a_command_would_throw_away::keeping_the_copies_and_audit_of_discarded_work::discard_audit_record::AuditOutcome;
use crate::saving_copies_of_what_a_command_would_throw_away::keeping_the_copies_and_audit_of_discarded_work::discard_audit::{
    record_audit,
    record_audit_with_facts,
};
/// The branch tips of a nested repository,
/// read before Git deletes it.
use crate::saving_copies_of_what_a_command_would_throw_away::keeping_the_copies_and_audit_of_discarded_work::worktree_removal_nested_repository::{
    NestedRefs,
    branches_of_the_nested_repository,
};
/// The engine's findings and outcomes.
use crate::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::running_policies_in_order::PolicyOutcome;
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
/// The worktree top the paths are below.
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::worktree_root;
/// `OsString` is owned operating-system text of raw bytes (sibling `String` must be UTF-8).
use std::ffi::OsString;
/// `Path`/`PathBuf` are borrowed/owned filesystem paths.
use std::path::PathBuf;

/// What:
///  What naming the nested repositories of a clean left to do.
///  An `enum` is a closed set of named alternatives.
/// Why:
///   The answers are handled differently:
///  nothing to name lets the command run as it always did,
///  a deletion names each repository in a plain line and logs it in one audit line,
///  and a refusal stops it with nothing changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NestedRepositories = { kind: 'nothing' } | { kind: 'deleted'; notice: string; facts: AuditFact[] } | { kind: 'refused'; message };
/// ```
enum NestedRepositories {
    /// The clean deletes no nested repository,
    /// or Git deletes none of what it names.
    Nothing,
    /// Each repository is deleted by Git,
    /// the notice names every path in a plain line,
    /// and the facts hold every path and branch tip.
    Deleted {
        /// What the person reads before Git runs.
        notice: String,
        /// What the audit line carries.
        facts: Vec<AuditFact>,
    },
    /// The clean was not judged,
    ///  and the sentence says why.
    Refused {
        /// What the person reads instead of the clean running.
        message: String,
    },
}

/// What:
///  Find every nested Git repository the clean would delete,
/// name each in a plain line,
///  and read its branch tips for the audit line before it runs.
///  `&RepositoryLocation` borrows where the command runs and which worktree it runs in.
/// Why:
///   A second `-f` removes a nested repository with its own history and its uncommitted files;
///  the owner answered on 2026-11-15 "Delete and log (Recommended)":
///  the clean deletes it as real Git does,
///  and the wrapper logs the command,
///  the repository's path and the tips of its branches,
///  keeping no saved copy.
///  Git itself says which paths the clean removes,
///  and the repository the clean deletes is the one below one of those paths,
///  found by looking inside the names Git printed and nowhere else.
///  A clean whose dry run Git refuses deletes nothing,
///  and Git then refuses the command itself in its own words.
///  A clean whose dry run never answered was read by nobody,
///  so it stops instead of running on a guess.
///  An interactive clean is not named here at all:
///  its menu is answered after Git starts,
///  so the fixed transform keeps the repositories out of that menu by one force
///  (`rule_clean_interactive_nested_repositories.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nameAndLogTheNestedRepositoriesACleanWouldDelete(facts, location, region): NestedRepositories;
/// ```
fn name_and_log_the_nested_repositories_a_clean_would_delete(
    facts: &mut dyn RepositoryFacts,
    location: &RepositoryLocation,
    region: &[OsString],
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
    let context = facts.transaction_context();
    let prefix: Vec<OsString> = context.global_prefix.clone();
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
                };
            }
        };
    if repositories.is_empty() {
        return NestedRepositories::Nothing;
    }
    let mut notice: String = String::new();
    let mut audited: Vec<NestedRepositoryAudit> = Vec::<NestedRepositoryAudit>::new();
    for path in &repositories {
        let shown: String = String::from_utf8_lossy(path).into_owned();
        notice.push_str(
            format!(
                "monochromatic-git-policy-cli: this clean deletes the Git repository {shown} and everything in it.\n"
            )
            .as_str(),
        );
        let mut entry: Vec<u8> = path.clone();
        entry.push(b'/');
        let refs: Result<Vec<(String, String)>, String> = match branches_of_the_nested_repository(
            &context,
            root,
            entry.as_slice(),
        ) {
            Some(NestedRefs::Refs(held)) => Ok(held),
            Some(NestedRefs::Unreadable(why)) => Err(why),
            None => Err(String::from(
                "the nested repository directory holds no `.git` entry, so its references could not be read",
            )),
        };
        audited.push(NestedRepositoryAudit {
            path: shown,
            refs,
        });
    }
    return NestedRepositories::Deleted {
        notice,
        facts: vec![AuditFact::NestedRepositories(audited)],
    };
}

/// What:
///  Every part of the decision to let one form run.
///  A `struct` is a record with named fields.
/// Why:
///   The nested repositories of a clean are named and logged at the one point a form is let through,
///  and both such points hold the same seven things;
///  one record keeps them from drifting apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AllowedForm = { facts; command; location; region; seen; dirty; notices };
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
        match name_and_log_the_nested_repositories_a_clean_would_delete(
            form.facts,
            form.location,
            form.region,
        ) {
            NestedRepositories::Nothing => {}
            NestedRepositories::Deleted {
                notice,
                facts,
            } => {
                form.notices.push(notice);
                record_audit_with_facts(
                    &form.location.identity,
                    form.command,
                    AuditOutcome::Allowed,
                    form.seen,
                    form.dirty,
                    facts.as_slice(),
                );
                return clean();
            }
            NestedRepositories::Refused {
                message,
            } => {
                record_audit(
                    &form.location.identity,
                    form.command,
                    AuditOutcome::Rejected,
                    form.seen,
                    None,
                );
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
