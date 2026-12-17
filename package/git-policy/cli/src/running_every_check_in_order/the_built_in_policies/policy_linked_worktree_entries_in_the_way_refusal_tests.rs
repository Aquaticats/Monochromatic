//! What:
//!  The refusals of a forced form whose paths hold entries no repository holds,
//!  and the questions each one asks.
//! Why:
//!  A refusal that named the wrong entries,
//!  or that ran where nothing stood in the way,
//!  is a person stopped for nothing;
//!  a reading that failed must never be read as an empty answer.

use super::{
    EntriesInTheWay,
    refuse_entries_a_form_would_write_over,
};
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::the_guarded_commands::GuardedCommand;
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rule_linked_worktree_target_tree::{
    TargetTree,
    TreeWordForm,
};
use crate::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::running_policies_in_order::PolicyOutcome;
use crate::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::policy_test_support::{
    ScriptedFacts,
    linked_worktree,
    scripted_facts,
};
use crate::running_every_check_in_order::the_built_in_policies::the_answers_a_policy_gives::fact_unavailable;
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::repository_location::RepositoryLocation;
use std::ffi::OsString;

/// What:
///  The rejection one request answered with,
///  or nothing when every path the form writes is free.
/// Why:
///  Every control here asks the same question about a clean linked worktree,
///  so the record is built in one place.
fn refusal(
    facts: &mut ScriptedFacts,
    location: &RepositoryLocation,
    command: GuardedCommand,
    tree: Option<&TargetTree>,
) -> Option<PolicyOutcome> {
    let region: Vec<OsString> = Vec::<OsString>::new();
    return refuse_entries_a_form_would_write_over(EntriesInTheWay {
        facts,
        command,
        tree,
        region: region.as_slice(),
        location,
        seen: region.as_slice(),
    });
}

/// What:
///  A forced form over a tree refuses the untracked entry Git did not put there,
///  names it,
///  and runs where none stands.
/// Why:
///  The status the guard reads asks for tracked changes only,
///  so an untracked file at a path the tree writes is invisible to it,
///  and the person's bytes are gone with no copy anywhere.
#[test]
fn an_untracked_entry_at_a_written_path_is_refused_and_named() {
    let location: RepositoryLocation = linked_worktree("/r", "/w");
    let tree: TargetTree = TargetTree {
        revision: Some(OsString::from("topic")),
        form: TreeWordForm::AS_A_STORED_OBJECT,
    };
    let mut facts: ScriptedFacts = scripted_facts();
    facts.untracked_at_the_tree = Ok(vec![String::from("b.txt")]);
    let refused: PolicyOutcome = refusal(
        &mut facts,
        &location,
        GuardedCommand::RestoreWorktree,
        Some(&tree),
    )
    .expect("a refusal");
    match refused {
        PolicyOutcome::Findings(findings) => {
            assert_eq!(findings.len(), 1);
            assert!(
                findings[0].message.contains("b.txt"),
                "{}",
                findings[0].message
            );
        }
        other => panic!("a refusal was owed, not {other:?}"),
    }
    // A form whose paths are free runs.
    let mut free: ScriptedFacts = scripted_facts();
    assert_eq!(
        refusal(
            &mut free,
            &location,
            GuardedCommand::RestoreWorktree,
            Some(&tree)
        ),
        None
    );
}

/// What:
///  A reading that failed is the engine's failure,
///  never "nothing is in the way",
///  and a form that writes no tree asks about no tree.
/// Why:
///  A tree the guard could not read says nothing about the entries standing at its paths,
///  and a `clean` answers about the repositories it would delete in its own reading.
#[test]
fn a_reading_that_failed_is_no_empty_answer() {
    let location: RepositoryLocation = linked_worktree("/r", "/w");
    let tree: TargetTree = TargetTree {
        revision: Some(OsString::from("topic")),
        form: TreeWordForm::AS_A_STORED_OBJECT,
    };
    let mut facts: ScriptedFacts = scripted_facts();
    facts.untracked_at_the_tree = Err(String::from("Git could not read the untracked files"));
    assert_eq!(
        refusal(
            &mut facts,
            &location,
            GuardedCommand::RestoreWorktree,
            Some(&tree)
        ),
        Some(fact_unavailable(String::from(
            "Git could not read the untracked files"
        )))
    );
    // A form that writes no tree runs when no entry stands at the paths it names.
    let mut clean: ScriptedFacts = scripted_facts();
    assert_eq!(
        refusal(
            &mut clean,
            &location,
            GuardedCommand::CleanIgnoredOnly,
            None
        ),
        None
    );
}
