//! What:
//!  The two audited endings:
//!  which forms reach them,
//!  that neither is refused,
//!  and that a form which deletes nothing writes nothing.
//! Why:
//!  The owner decided these run as Git runs them,
//!  so a refusal here would be a defect,
//!  and a line for a
//!       form that deletes nothing would be noise a reader has to filter.

use super::record_audited;
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_test_support::{
    audit_records,
    os_arguments,
};
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rule_linked_worktree_only::{
    AuditedCommand,
    LinkedWorktreeDecision,
    decide_linked_worktree,
};
use crate::running_every_check_in_order::the_list_of_checks_every_commit_runs::the_list_of_shipped_checks::{
    ShippedChecks,
    shipped_checks,
};
use crate::running_every_check_in_order::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::running_policies_in_order::{
    PolicyChecks,
    PolicyOutcome,
};
use crate::understanding_the_git_command_you_typed::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::names_of_the_built_in_policies::PolicyId;
use crate::running_every_check_in_order::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::policy_test_support::{
    ScriptedFacts,
    scripted_facts,
};
use crate::running_every_check_in_order::waits_logs_names_and_checksums_used_everywhere::why_the_engine_failed_and_where_a_policy_runs::points_at_which_policies_run::Trigger;
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::repository_location::RepositoryLocation;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{fixture, remove};
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::WorktreeIdentity;
use std::path::PathBuf;

/// The decision for one invocation written as text.
fn decision(values: &[&str]) -> LinkedWorktreeDecision {
    return decide_linked_worktree(os_arguments(values).as_slice());
}

/// Only a removal and a deletion reach the audited ending;
///  every other form is decided as it was.
#[test]
fn only_a_removal_and_a_deletion_are_audited() {
    for (values, expected) in [
        (
            vec!["worktree", "remove", "../topic"],
            AuditedCommand::WorktreeRemove,
        ),
        (
            vec!["worktree", "remove", "--force", "../topic"],
            AuditedCommand::WorktreeRemove,
        ),
        (vec!["branch", "-D", "gone"], AuditedCommand::BranchDelete),
        (vec!["branch", "-d", "gone"], AuditedCommand::BranchDelete),
        (
            vec!["branch", "--delete", "gone"],
            AuditedCommand::BranchDelete,
        ),
    ] {
        assert_eq!(
            decision(values.as_slice()),
            LinkedWorktreeDecision::Audited(expected),
            "{values:?}"
        );
    }
    for values in [
        vec!["worktree", "add", "../topic"],
        vec!["worktree", "list"],
        vec!["worktree", "move", "a", "b"],
        vec!["worktree", "prune"],
        vec!["worktree"],
        vec!["branch"],
        vec!["branch", "topic"],
        vec!["branch", "-a"],
        vec!["branch", "-m", "old", "new"],
        vec!["status"],
    ] {
        assert_eq!(
            decision(values.as_slice()),
            LinkedWorktreeDecision::Pass,
            "{values:?}"
        );
    }
}

/// The check itself never refuses an audited form,
///  and a repository that does not exist writes nothing.
#[test]
fn an_audited_form_is_never_refused() {
    let mut checks: ShippedChecks<ScriptedFacts> = shipped_checks(
        scripted_facts(),
        os_arguments(&["worktree", "remove", "../topic"]),
        crate::running_every_check_in_order::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::content_offered_to_policies::LifecycleContent::None,
        Vec::<crate::running_the_real_git_program::the_git_repository_and_worktree_one_command_works_on::effective_target::ToolCacheDirectory>::new(),
        &crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory::at(std::path::Path::new("/")),
    );
    assert_eq!(
        checks.check(PolicyId::LinkedWorktreeOnly, Trigger::PreForward),
        PolicyOutcome::Findings(Vec::<crate::running_every_check_in_order::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::running_policies_in_order::PolicyFinding>::new())
    );
    assert!(checks.facts.asked.contains(&String::from("location")));
}

/// A branch with no local branch of that name writes no line,
///  and a branch that exists writes one with its commit.
#[test]
fn only_a_branch_that_exists_leaves_a_line() {
    let root: PathBuf = fixture("policy-audited");
    let repo: PathBuf = repository(root.as_path(), "repo");
    git(
        repo.as_path(),
        &["commit", "--quiet", "--allow-empty", "--message=base"],
    );
    git(repo.as_path(), &["branch", "gone"]);
    let location: RepositoryLocation = RepositoryLocation {
        identity: WorktreeIdentity::MainWorktree {
            common_dir: repo.join(".git"),
            git_dir: repo.join(".git"),
            worktree_root: repo.clone(),
        },
        prefix: Vec::<u8>::new(),
        common_directory_outside_a_worktree: None,
    };
    let mut facts: ScriptedFacts = scripted_facts();
    record_audited(
        &mut facts,
        os_arguments(&["branch", "-D", "no-such-branch"]).as_slice(),
        AuditedCommand::BranchDelete,
        &location,
        Some(std::path::Path::new("/")),
    );
    assert_eq!(audit_records(repo.join(".git").as_path()).len(), 0);
    record_audited(
        &mut facts,
        os_arguments(&["branch", "-D", "gone"]).as_slice(),
        AuditedCommand::BranchDelete,
        &location,
        Some(std::path::Path::new("/")),
    );
    let records: Vec<serde_json::Value> = audit_records(repo.join(".git").as_path());
    assert_eq!(records.len(), 1, "{records:?}");
    assert_eq!(records[0]["form"].as_str(), Some("BranchDelete"));
    assert_eq!(records[0]["outcome"].as_str(), Some("logged"));
    assert_eq!(records[0]["facts"]["branch"].as_str(), Some("gone"));
    assert!(
        records[0]["facts"]["commit"]
            .as_str()
            .is_some_and(|commit| return !commit.is_empty())
    );
    remove(root.as_path());
}
