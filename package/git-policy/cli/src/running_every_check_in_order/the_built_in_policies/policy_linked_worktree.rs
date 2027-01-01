//! What:
//!  The linked-worktree-only policy as the engine runs it:
//!  the guarded forms,
//!  the two forms that are only recorded,
//!  and the facts their decision asks for.
//! Why:
//!  The check joins the pure rule core with the repository facts it asks for,
//!  and it is the one place that decides when a discarding command runs and what its audit line says;
//!  it sits in its own file so the shipped policies' registry stays readable
//!       (`src/policy/policy_checks.rs`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const outcome = checkLinkedWorktree({ facts, forwarded, allowedDirs, limits, notices });
//! ```

use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rule_linked_worktree_only::{DirtyQuestion, LINKED_WORKTREE_REQUIRED_CODE, LinkedWorktreeDecision, dirty_question, resolve_linked_worktree};
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::the_guarded_commands::GuardedCommand;
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rule_linked_worktree_target_tree::{TargetTree, target_tree};
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rejection_texts_of_the_linked_worktree_rule::{exemption_notice, repository_stash_message};
/// The linked-worktree rule core.
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rule_linked_worktree_dirty_refusal::{
    DirtyWorktree,
    dirty_worktree_message,
};
/// Whether a Git directory has no index file yet.
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::does_this_worktree_hold_uncommitted_state::{
    DirtyScope,
    index_file_is_absent,
};
/// The record of every decision.
use crate::saving_copies_of_what_a_command_would_throw_away::keeping_the_copies_and_audit_of_discarded_work::discard_audit_record::AuditOutcome;
use crate::saving_copies_of_what_a_command_would_throw_away::keeping_the_copies_and_audit_of_discarded_work::discard_audit::{record_audit, record_audit_with_facts};
/// The named facts a record of an exemption carries.
use crate::saving_copies_of_what_a_command_would_throw_away::keeping_the_copies_and_audit_of_discarded_work::discard_audit_facts::AuditFact;
/// Which worktree a command targets,
///  for the linked-worktree rule.
use crate::running_the_real_git_program::the_git_repository_and_worktree_one_command_works_on::effective_target::{
    AllowedWorktreeDirs,
    EffectiveTarget,
    ToolCacheDirectory,
    classify_effective_target,
    matching_allowed_worktree_dir_for_repository,
};
/// The tokens after the subcommand word.
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::global_arguments::command_tokens;
/// The guarded decision about the command Git will run,
/// alias expansion included.
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::guarded_forwarded_command::GuardedForwarded;
/// The two commands that are recorded and never refused.
use crate::running_every_check_in_order::the_built_in_policies::policy_audited::record_audited;
/// The engine's findings and outcomes.
use crate::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::running_policies_in_order::PolicyOutcome;
/// The abort and skip carve-out,
///  which answers before any status of the worktree is read.
use crate::running_every_check_in_order::the_built_in_policies::policy_linked_worktree_abort_carve_out::decide_the_abort_carve_out;
/// The refusal of a checkout or a restore that would replace a conflict's resolution,
///  asked of every command before the worktree's state is measured.
use crate::running_every_check_in_order::the_built_in_policies::policy_linked_worktree_conflicted_file_refusal::{
    ConflictedFileForm,
    refuse_a_form_that_would_replace_a_conflicted_file,
};
/// The one place a form is let through,
/// which keeps a clean's nested repositories first.
use crate::running_every_check_in_order::the_built_in_policies::policy_linked_worktree_entries_in_the_way_refusal::{
    EntriesInTheWay,
    refuse_entries_a_form_would_write_over,
};
/// What stood outside the worktree where a command writes,
///  for the notice after Git runs.
use crate::running_the_real_git_program::what_a_finished_command_hands_back_and_what_a_forward_carries::a_finished_command::StandingOutsideEntry;
use crate::running_every_check_in_order::the_built_in_policies::policy_linked_worktree_nested_repositories::{
    AllowedForm,
    allow_a_discarding_form,
};
/// The refusal of a write to the settings every worktree of one repository shares.
use crate::running_every_check_in_order::the_built_in_policies::policy_linked_worktree_shared_settings_refusal::refuse_shared_remote_settings;
/// The two places a dirty refusal names,
///  which are read from the identity the facts answered with.
use crate::running_every_check_in_order::the_built_in_policies::policy_linked_worktree_the_places_it_judged::dirty_worktree;
/// The two readings of what work a form would take from the person.
use crate::running_every_check_in_order::the_built_in_policies::policy_linked_worktree_work_a_form_would_discard::{
    clean_deletes_a_path_only_its_exclusions_ignore,
    ends_an_operation,
};
/// The refusal of a form that would write over work an index mark or a submodule hides from the status.
use crate::running_every_check_in_order::the_built_in_policies::policy_linked_worktree_work_the_status_cannot_name::{
    WorkTheStatusCannotName,
    refuse_work_the_status_cannot_name,
};
/// The three endings every check shares.
use crate::running_every_check_in_order::the_built_in_policies::the_answers_a_policy_gives::{
    clean,
    fact_unavailable,
    rejected,
};
/// The facts interface every check asks.
use crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::RepositoryFacts;
/// Where a command runs.
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::repository_location::RepositoryLocation;
/// The worktree a repository identity names,
/// for the folder chromapm is asked about.
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::worktree_root;
/// `OsString` is owned operating-system text of raw bytes (sibling `String` must be UTF-8).
use std::ffi::OsString;
/// `Path` is a borrowed filesystem path of raw bytes (siblings `PathBuf`,
///  the owned one,
///  and `&str` of text).
use std::path::Path;

/// What:
///  The linked-worktree-only check.
///  `&mut AllowedWorktreeDirs` lends the tool caches chromapm names,
///  asked lazily only when a guarded decision needs them.
/// Why:
///   A guarded form that overwrites is rejected at once in the main worktree and outside any worktree,
/// and in a linked worktree only while uncommitted state exists;
/// a `git checkout` that overwrites is the one exception in the main worktree:
///  it runs there while the tree's status lists nothing at all.
/// a form that only moves `HEAD` is rejected in the main or a linked worktree only while uncommitted state exists.
/// Only these need the worktree kind or the status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function checkLinkedWorktree(facts, args, allowedDirs): Promise<PolicyOutcome>;
/// ```
pub(crate) fn check_linked_worktree(
    facts: &mut dyn RepositoryFacts,
    forwarded: &GuardedForwarded,
    allowed_worktree_dirs: &mut AllowedWorktreeDirs,
    notices: &mut Vec<String>,
    outside_watch: &mut Option<Vec<StandingOutsideEntry>>,
    start: Option<&Path>,
) -> PolicyOutcome {
    // An alias reaches the command Git really runs, so the guard reads the expansion and every record names it.
    let seen: &[OsString] = forwarded.arguments.as_slice();
    // The settings every worktree shares are decided first: no guarded form below is about them,
    // and the guard read them from the command Git will run, a shell alias included.
    if let LinkedWorktreeDecision::SharedRemote(change) = &forwarded.decision {
        return refuse_shared_remote_settings(
            facts,
            change,
            forwarded.shell_directory.as_deref(),
            allowed_worktree_dirs,
            start,
        );
    }
    // `let Variant(x) = ... else { ... };` unwraps the guarded command or returns.
    let (command, moves_head_only): (GuardedCommand, bool) = match &forwarded.decision {
        LinkedWorktreeDecision::Pass => return clean(),
        // The two audited forms run as Git runs them and leave one line saying what they took; nothing is refused.
        LinkedWorktreeDecision::Audited(audited) => {
            // Outside a repository there is no audit file to write, and nothing to name.
            if let Ok(location) = facts.location() {
                record_audited(facts, seen, *audited, &location, start);
            }
            return clean();
        }
        LinkedWorktreeDecision::NeedsEffectiveTarget(command) => (*command, false),
        LinkedWorktreeDecision::WhenDirty(command) => (*command, true),
        // Refused above, before any guarded form was measured.
        LinkedWorktreeDecision::SharedRemote(_) => return clean(),
    };
    let location: RepositoryLocation = match facts.location() {
        Ok(found) => found,
        Err(message) => return fact_unavailable(message),
    };
    // A bare repository and a place outside a worktree ask no cache folder: both map to OutsideWorktree whatever the answer.
    let allowed: &[ToolCacheDirectory] = match worktree_root(&location.identity) {
        Some(folder) => match allowed_worktree_dirs.for_folder(folder) {
            Some(found) => found,
            None => return clean(),
        },
        None => &[],
    };
    let target: EffectiveTarget = classify_effective_target(&location.identity, allowed);
    // A checkout or a restore that would replace a conflict's resolution is refused before anything is measured;
    //  the refusal names every such file and keeps no copy (`policy_linked_worktree_conflicted_file_refusal.rs`).
    if let Some(outcome) = refuse_a_form_that_would_replace_a_conflicted_file(ConflictedFileForm {
        facts,
        identity: &location.identity,
        command,
        target,
        seen,
    }) {
        return outcome;
    }
    // The tokens after the subcommand, read once: which tree a forced form writes and which question a clean asks
    //  both come from them.
    let region: &[OsString] = match command_tokens(seen) {
        Some((_word, tokens)) => tokens,
        None => &[],
    };
    if moves_head_only {
        // A `HEAD` move outside a worktree or in an exempt cache is not this policy's concern.
        if target != EffectiveTarget::MainWorktree && target != EffectiveTarget::LinkedWorktree {
            return clean();
        }
    } else if !ends_an_operation(command) {
        // What: a `git checkout` that overwrites, in the main worktree, asks Git for the tree's status with untracked
        //  and ignored files listed, and runs when that lists nothing.
        // Why: a clone made seconds ago holds nobody's work, and a tool that prepares a working copy with a forced
        //  checkout in it stopped there: `makepkg` cloned its source and forced a commit, and the refusal spoke of
        //  edits that tree could not hold (issue 6790; the owner's answer of 2026-12-02, "Allow when empty").
        if command == GuardedCommand::CheckoutPaths && target == EffectiveTarget::MainWorktree {
            match facts.worktree_dirty(DirtyScope::TrackedUntrackedAndIgnored) {
                // Nothing listed is nothing a person made: no tracked change, no untracked file and no ignored file
                //  stands anywhere, so no entry Git did not put there waits at a path this form writes either, and the
                //  form runs as typed with the line that says what was measured.
                Ok(false) => {
                    // Nothing the status names still leaves the work it cannot name: an entry an index mark hides,
                    //  and a submodule's own tracked changes a recursive form would replace.
                    if let Some(outcome) =
                        refuse_work_the_status_cannot_name(WorkTheStatusCannotName {
                            facts,
                            command,
                            region: forwarded.decided_region.as_slice(),
                            location: &location,
                            seen,
                        })
                    {
                        return outcome;
                    }
                    return allow_a_discarding_form(AllowedForm {
                        facts,
                        command,
                        location: &location,
                        region,
                        seen,
                        dirty: Some(false),
                        notices,
                    });
                }
                // Anything listed, an ignored file included, leaves the refusal exactly as it was.
                Ok(true) => {}
                // A question Git never answered is never read as "lists nothing", so the command does not run.
                Err(message) => return fact_unavailable(message),
            }
        }
        // Every abort and every skip is decided by the carve-out below, in the main worktree as in a linked one:
        //  the same reading answers both, and only the work it finds decides the command.
        if let Some(message) = resolve_linked_worktree(command, target) {
            record_audit(
                &location.identity,
                command,
                AuditOutcome::Rejected,
                seen,
                None,
            );
            return rejected(LINKED_WORKTREE_REQUIRED_CODE, message);
        }
    }
    if target == EffectiveTarget::Allowlisted {
        // Chromapm named this exemption, so the person is told which folder did it and where it points,
        //  before Git runs and before anything could be lost.
        // The exemption is judged on the repository the command runs in, so the notice names the entry that held both
        //  its Git directory and its worktree top.
        let exemption: Option<&ToolCacheDirectory> =
            matching_allowed_worktree_dir_for_repository(&location.identity, allowed);
        let mut why: Vec<AuditFact> = Vec::<AuditFact>::new();
        if let Some(found) = exemption {
            why.push(AuditFact::Text("exemptedBy", found.named_by.to_string()));
            notices.push(exemption_notice(
                found.named_by.as_str(),
                found.path.as_path(),
            ));
        }
        record_audit_with_facts(
            &location.identity,
            command,
            AuditOutcome::Exempt,
            seen,
            None,
            why.as_slice(),
        );
        return clean();
    }
    // A merge, a rebase, a cherry-pick, a revert or an `am` that waits for its conflicts is undone by its own abort,
    //  and the state it left makes `git status` unclean by itself: the operation's own work is what the abort is for, while
    //  the person's own work is refused and never copied. Where nothing waits, Git refuses the abort itself and discards
    //  nothing, so the command is left to Git. The exemption above runs first, because an exempt repository is one no guard reads.
    if let Some(outcome) = decide_the_abort_carve_out(facts, command, &location.identity, seen) {
        return outcome;
    }
    // A checkout that only moves `HEAD` in a Git directory with no index file is Git's own initial checkout (a clone made with
    // `--no-checkout`): there is no tracked work to carry over, so the status, which lists every file as a staged deletion, is not read.
    if moves_head_only
        && index_file_is_absent(
            facts.known_git_dir().as_deref(),
            std::env::var_os("GIT_INDEX_FILE").as_deref(),
        )
    {
        record_audit(
            &location.identity,
            command,
            AuditOutcome::Allowed,
            seen,
            Some(false),
        );
        return clean();
    }
    // The tokens after the subcommand are read once above, and the form's own grammar is read from another list.
    // What: the tokens after the word the guard decided about, which is the form's own grammar.
    // Why: behind a `!` alias the caller's words stand after the alias name, so a table read of them sees global
    //  options the form has no row for; the questions about the paths a form writes read this region instead.
    let decided_region: &[OsString] = forwarded.decided_region.as_slice();
    // Which question this form asks, and the tree a forced form writes, both come from the tokens after it.
    let asked: Option<DirtyQuestion> = dirty_question(command, region);
    // A form that loses nothing this policy protects leaves its one line and runs: an ignored file is not a reason
    //  to refuse a clean in a linked worktree (the owner's answer of 2026-11-10, "Allow and log").
    let Some(question) = asked else {
        return allow_a_discarding_form(AllowedForm {
            facts,
            command,
            location: &location,
            region,
            seen,
            dirty: None,
            notices,
        });
    };
    // What: the tree a forced form writes, read from the words of the form Git actually runs.
    // Why: behind a `!` alias the caller's words after the alias name begin with the nested command's own word, and
    //  `switch` read as a revision is a word `git ls-tree` refuses, so a command Git runs was refused. The reading of
    //  the tree a forced form writes came with `874f4a832b` (2026-12-04), which is what made the three controls of
    //  `entry_shell_alias_judged_where_its_words_point` red on `main`'s tip.
    let tree: Option<TargetTree> = target_tree(command, decided_region);
    // What: the two places a dirty refusal names, read from the identity the facts answered with.
    // Why: the index a nested Git keeps and the files its own `-C` moves can be two worktrees', and only a text that
    //  names both tells a person which of them to clean (the alpha.52 read's L2).
    let places: Option<DirtyWorktree<'_>> = dirty_worktree(command, &location);
    // A stash drop deletes an entry of the one stash the repository shares, so the running worktree's status says
    //  nothing about it and the repository's own stash is asked instead.
    let (measured, rejection): (Result<bool, String>, String) = match question {
        DirtyQuestion::Worktree(scope) => {
            let Some(reading) = places else {
                return fact_unavailable(
                    "the worktree this command's state would be read in cannot be named, so the command was not run"
                        .to_string(),
                );
            };
            (facts.worktree_dirty(scope), dirty_worktree_message(reading))
        }
        // A clean that names its own exclusions is measured by what Git would delete only because of them, which is
        //  the one reading that applies those patterns.
        DirtyQuestion::CleanDryRun => {
            let Some(reading) = places else {
                return fact_unavailable(
                    "the worktree this clean's state would be read in cannot be named, so the command was not run"
                        .to_string(),
                );
            };
            (
                clean_deletes_a_path_only_its_exclusions_ignore(facts, region),
                dirty_worktree_message(reading),
            )
        }
        DirtyQuestion::RepositoryStash => (
            facts.repository_holds_a_stash(),
            repository_stash_message(command),
        ),
    };
    match measured {
        Ok(true) => {
            record_audit(
                &location.identity,
                command,
                AuditOutcome::Rejected,
                seen,
                Some(true),
            );
            return rejected(LINKED_WORKTREE_REQUIRED_CODE, rejection);
        }
        Ok(false) => {
            // The tracked state being clean says nothing about the work no status names: an entry an index mark
            //  hides, and a submodule's own tracked changes a recursive form would replace, are both lost without
            //  a copy, so each is asked before the form runs.
            if let Some(outcome) = refuse_work_the_status_cannot_name(WorkTheStatusCannotName {
                facts,
                command,
                region: decided_region,
                location: &location,
                seen,
            }) {
                return outcome;
            }
            // The tracked state being clean says nothing about the entries the form would replace: an ignored file
            //  the target tree tracks, an untracked file at one of its paths, and the path a forced `mv` or
            //  `checkout-index` writes are all lost without a copy, so each is asked before the form runs.
            if let Some(outcome) = refuse_entries_a_form_would_write_over(EntriesInTheWay {
                facts,
                command,
                tree: tree.as_ref(),
                region: decided_region,
                location: &location,
                seen,
                notices: &mut *notices,
                outside_watch: &mut *outside_watch,
            }) {
                return outcome;
            }
            return allow_a_discarding_form(AllowedForm {
                facts,
                command,
                location: &location,
                region,
                seen,
                dirty: Some(false),
                notices,
            });
        }
        Err(message) => return fact_unavailable(message),
    }
}
