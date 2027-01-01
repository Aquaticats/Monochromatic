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
use crate::running_the_real_git_program::what_a_finished_command_hands_back_and_what_a_forward_carries::a_finished_command::{
    EntryIdentity,
    EntryKind,
    StandingOutsideEntry,
};
use std::ffi::OsString;
use std::path::PathBuf;

/// One entry a scripted look says stood outside the worktree.
fn an_outside_entry(shown: &str) -> StandingOutsideEntry {
    return StandingOutsideEntry {
        shown: String::from(shown),
        path: PathBuf::from(shown),
        identity: EntryIdentity {
            kind: EntryKind::File,
            device: 1,
            inode: 2,
            size: 3,
            modified_seconds: 4,
            modified_nanoseconds: 5,
        },
    };
}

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
    let mut notices: Vec<String> = Vec::new();
    let mut outside_watch = None;
    return refuse_entries_a_form_would_write_over(EntriesInTheWay {
        facts,
        command,
        tree,
        region: region.as_slice(),
        location,
        seen: region.as_slice(),
        notices: &mut notices,
        outside_watch: &mut outside_watch,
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

/// What:
///  An outside place is watched,
///  not refused:
///  the command runs and the watch keeps what stood there,
///  a failed look runs with one line saying the wrapper could not tell,
///  and a quiet command asks nothing and keeps quiet.
/// Why:
///  The owner's answer of 2026-12-17 is "Only warn":
///  the command runs and the wrapper names the overwritten files afterwards.
#[test]
fn an_outside_place_is_watched_instead_of_refused() {
    let location: RepositoryLocation = linked_worktree("/r", "/w");
    let region: Vec<OsString> = ["-f", "--prefix=../outside/", "-a"]
        .iter()
        .map(OsString::from)
        .collect();
    let mut facts: ScriptedFacts = scripted_facts();
    facts.outside_entries_in_the_way = Ok(vec![an_outside_entry("/outside/a.txt")]);
    let mut notices: Vec<String> = Vec::new();
    let mut watch: Option<Vec<StandingOutsideEntry>> = None;
    let answer: Option<PolicyOutcome> = refuse_entries_a_form_would_write_over(EntriesInTheWay {
        facts: &mut facts,
        command: GuardedCommand::CheckoutIndex,
        tree: None,
        region: region.as_slice(),
        location: &location,
        seen: region.as_slice(),
        notices: &mut notices,
        outside_watch: &mut watch,
    });
    assert_eq!(answer, None);
    assert!(notices.is_empty(), "{notices:?}");
    assert_eq!(watch, Some(vec![an_outside_entry("/outside/a.txt")]));
    // A look that failed still runs the command, and one line says the wrapper could not tell.
    let mut failed_facts: ScriptedFacts = scripted_facts();
    failed_facts.outside_entries_in_the_way = Err(String::from("permission denied"));
    let mut failed_notices: Vec<String> = Vec::new();
    let mut failed_watch: Option<Vec<StandingOutsideEntry>> = None;
    let failed_answer: Option<PolicyOutcome> =
        refuse_entries_a_form_would_write_over(EntriesInTheWay {
            facts: &mut failed_facts,
            command: GuardedCommand::CheckoutIndex,
            tree: None,
            region: region.as_slice(),
            location: &location,
            seen: region.as_slice(),
            notices: &mut failed_notices,
            outside_watch: &mut failed_watch,
        });
    assert_eq!(failed_answer, None);
    assert!(failed_watch.is_none());
    assert_eq!(failed_notices.len(), 1);
    assert!(
        failed_notices[0].contains("could not tell what stood"),
        "{failed_notices:?}"
    );
    // A quiet command looks at nothing outside and prints nothing.
    let quiet_region: Vec<OsString> = ["-q", "-f", "--prefix=../outside/", "-a"]
        .iter()
        .map(OsString::from)
        .collect();
    let mut quiet_facts: ScriptedFacts = scripted_facts();
    quiet_facts.outside_entries_in_the_way = Err(String::from("permission denied"));
    let mut quiet_notices: Vec<String> = Vec::new();
    let mut quiet_watch: Option<Vec<StandingOutsideEntry>> = None;
    let quiet_answer: Option<PolicyOutcome> =
        refuse_entries_a_form_would_write_over(EntriesInTheWay {
            facts: &mut quiet_facts,
            command: GuardedCommand::CheckoutIndex,
            tree: None,
            region: quiet_region.as_slice(),
            location: &location,
            seen: quiet_region.as_slice(),
            notices: &mut quiet_notices,
            outside_watch: &mut quiet_watch,
        });
    assert_eq!(quiet_answer, None);
    assert!(quiet_watch.is_none());
    assert!(quiet_notices.is_empty(), "{quiet_notices:?}");
    assert!(
        !quiet_facts
            .asked
            .iter()
            .any(|asked| return asked.starts_with("outside-entries-in-the-way:")),
        "a quiet command asked about outside places: {:?}",
        quiet_facts.asked
    );
    // A read-tree under a prefix watches the outside places below that prefix too.
    let read_region: Vec<OsString> = ["-u", "--prefix=../outside/", "HEAD"]
        .iter()
        .map(OsString::from)
        .collect();
    let mut read_facts: ScriptedFacts = scripted_facts();
    read_facts.outside_entries_in_the_way = Ok(vec![an_outside_entry("/outside/a.txt")]);
    let mut read_notices: Vec<String> = Vec::new();
    let mut read_watch: Option<Vec<StandingOutsideEntry>> = None;
    let read_answer: Option<PolicyOutcome> =
        refuse_entries_a_form_would_write_over(EntriesInTheWay {
            facts: &mut read_facts,
            command: GuardedCommand::ReadTree,
            tree: Some(&TargetTree {
                revision: Some(OsString::from("HEAD")),
                form: TreeWordForm::AS_A_STORED_OBJECT,
            }),
            region: read_region.as_slice(),
            location: &location,
            seen: read_region.as_slice(),
            notices: &mut read_notices,
            outside_watch: &mut read_watch,
        });
    assert_eq!(read_answer, None);
    assert!(read_watch.is_some());
}
