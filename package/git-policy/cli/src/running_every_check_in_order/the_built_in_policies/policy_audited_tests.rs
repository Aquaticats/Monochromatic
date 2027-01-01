//! What:
//!  The two audited endings:
//!  which forms reach them,
//!  that neither is refused,
//!  and that a form which deletes nothing writes nothing.
//! Why:
//!  The owner decided these run as Git runs them,
//!  so a refusal here would be a defect,
//!  and a line for a form that deletes nothing would be noise a reader has to filter.

use super::{
    a_proof_of_its_own_reads_its_files,
    record_audited,
};
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_test_support::{
    audit_records,
    os_arguments,
};
use crate::saving_copies_of_what_a_command_would_throw_away::the_facts_one_worktree_removal_audit_line_carries::worktree_audit::removal_facts;
use crate::saving_copies_of_what_a_command_would_throw_away::keeping_the_copies_and_audit_of_discarded_work::discard_audit_facts::AuditFact;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::fixture_zfs_binding_record::{
    publish_under,
    record_naming,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::slot_of;
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::the_switch_that_turns_the_answers_off::switch_off;
use crate::waits_logs_names_and_checksums_used_everywhere::recording_the_write_the_program_is_stuck_in::current_step_record::CurrentStepRecord;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::fixture_environment_naming_a_cache_place::isolated_overlay;
use std::ffi::OsStr;
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rule_linked_worktree_only::{
    AuditedCommand,
    LinkedWorktreeDecision,
    decide_linked_worktree,
};
use crate::running_every_check_in_order::the_list_of_checks_every_commit_runs::the_list_of_shipped_checks::{
    ShippedChecks,
    shipped_checks,
};
use crate::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::running_policies_in_order::{
    PolicyChecks,
    PolicyOutcome,
};
use crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::names_of_the_built_in_policies::PolicyId;
use crate::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::policy_test_support::{
    ScriptedFacts,
    scripted_facts,
};
use crate::waits_logs_names_and_checksums_used_everywhere::why_the_engine_failed_and_where_a_policy_runs::points_at_which_policies_run::Trigger;
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::repository_location::RepositoryLocation;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::WorktreeIdentity;
use std::path::PathBuf;

/// What:
///  The text of the named fact in one audit record,
///  or nothing when the record carries none.
fn fact_text(
    facts: &[AuditFact],
    name: &'static str,
) -> Option<String> {
    for fact in facts {
        if let AuditFact::Text(fact_name, text) = fact
            && *fact_name == name
        {
            return Some(text.clone());
        }
    }
    return None;
}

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
        crate::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::content_offered_to_policies::LifecycleContent::None,
        Vec::<crate::running_the_real_git_program::the_git_repository_and_worktree_one_command_works_on::effective_target::ToolCacheDirectory>::new(),
        &crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory::at(std::path::Path::new("/")),
    );
    assert_eq!(
        checks.check(PolicyId::LinkedWorktreeOnly, Trigger::PreForward),
        PolicyOutcome::Findings(Vec::<crate::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::running_policies_in_order::PolicyFinding>::new())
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

/// What:
///  A worktree whose repository holds a filled binding record under its slot name
///  leaves the changed count out and starts no status,
///  while a worktree without such a record is counted as before.
#[test]
fn a_bound_clone_worktree_leaves_the_count_out_and_starts_no_status() {
    let root: PathBuf = fixture("policy-audited-bound-clone");
    let repo: PathBuf = repository(root.as_path(), "repo");
    std::fs::write(repo.join("tracked.txt"), b"one\n").expect("tracked file");
    git(repo.as_path(), &["add", "--", "tracked.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=base"]);
    git(
        repo.as_path(),
        &["worktree", "add", "--quiet", "-b", "topic", "../topic"],
    );
    let linked: PathBuf = root.join("topic");
    let common: PathBuf = std::fs::canonicalize(repo.join(".git")).expect("common directory");
    let registration: PathBuf = common.join("worktrees").join("topic");
    let pointer: Vec<u8> = std::fs::read(linked.join(".git")).expect("pointer reads");
    publish_under(
        common.as_path(),
        &record_naming(
            Phase::Filled,
            linked.as_path(),
            registration.as_path(),
            Some(pointer),
        ),
        slot_of(linked.as_path()).expect("the slot name").as_str(),
    );
    let proof: bool = a_proof_of_its_own_reads_its_files(common.as_path(), linked.as_path());
    assert!(
        proof,
        "a filled binding record is the worktree's own proof"
    );
    let shim: PathBuf = root.join("counting-git");
    let starts: PathBuf = root.join("starts.log");
    let script: String = format!("#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{}'\nexec {} \"$@\"\n", starts.display(), monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::REAL_GIT);
    executable(shim.as_path(), script.as_bytes());
    let reading: GitContext = GitContext {
        real_git: shim,
        overlay: isolated_overlay().into_iter().chain(switch_off()).collect(),
        global_prefix: Vec::new(),
        common_dir: Some(common.clone()),
        step_record: CurrentStepRecord::nothing(),
    };
    let bound: Vec<AuditFact> = removal_facts(
        &reading,
        linked.as_path(),
        OsStr::new("../topic"),
        false,
        proof,
    );
    assert_eq!(fact_text(&bound, "changed"), None);
    assert_eq!(fact_text(&bound, "counted"), None);
    assert_eq!(
        fact_text(&bound, "head"),
        Some(String::from("refs/heads/topic"))
    );
    let log: String = std::fs::read_to_string(starts.as_path()).unwrap_or_default();
    assert!(
        !log.split_whitespace().any(|word| return word == "status"),
        "the audit started no status for a bound clone: {log}"
    );
    // A worktree with no binding record is counted as before.
    git(
        repo.as_path(),
        &["worktree", "add", "--quiet", "-b", "plain", "../plain"],
    );
    let plain: PathBuf = root.join("plain");
    std::fs::write(plain.join("tracked.txt"), b"the person wrote this\n").expect("edit");
    let plain_proof: bool = a_proof_of_its_own_reads_its_files(common.as_path(), plain.as_path());
    assert!(
        !plain_proof,
        "a worktree with no record has no proof of its own"
    );
    let counted: Vec<AuditFact> = removal_facts(
        &reading,
        plain.as_path(),
        OsStr::new("../plain"),
        false,
        plain_proof,
    );
    assert_eq!(fact_text(&counted, "changed"), Some(String::from("1")));
    assert_eq!(
        fact_text(&counted, "counted"),
        Some(String::from("tracked changes only"))
    );
    remove(root.as_path());
}
