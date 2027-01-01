//! What:
//!  Controls for the catalog-specifier policy inside the policy stage:
//!  which severity runs it,
//! what each severity does to the command,
//! and the points where it is skipped.
//! Why:
//!  The policy is optional and ships switched off,
//! so a configuration that never names it must run nothing for it,
//!  and the severities `warn` and `error` must differ exactly in whether the command may go on.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(runPolicyStage({ trigger: 'pre-forward', config: off, ... }).events).toEqual([]);
//! ```
#![cfg(unix)]

use super::{
    commit_sample_workspace,
    facts_over,
    os,
    sample_content,
    stand_in_environment,
    write,
};
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::candidates_that_need_a_private_index::CandidateRequest;
use crate::your_settings_for_this_wrapper::the_settings_file_cli_git_config_jsonc::typed_settings::PolicyConfig;
/// The tool-cache exemption entry these checks are built with.
use crate::running_the_real_git_program::the_git_repository_and_worktree_one_command_works_on::effective_target::ToolCacheDirectory;
use crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::control_words_for_the_wrapper::{
    Controls,
    no_controls,
};
use crate::running_every_check_in_order::the_list_of_checks_every_commit_runs::the_list_of_shipped_checks::{
    ShippedChecks,
    shipped_checks,
};
use crate::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::content_offered_to_policies::LifecycleContent;
use crate::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::running_policies_in_order::{
    StageEnd,
    StageRequest,
    StageResult,
    pass_exit_code,
    run_policy_stage,
};
use crate::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::policy_events_kinds::PolicyEvent;
use crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::names_of_the_built_in_policies::{
    PolicyId,
    Severity,
};
use crate::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::policy_test_support::{
    ScriptedFacts,
    with_severity,
};
use crate::waits_logs_names_and_checksums_used_everywhere::why_the_engine_failed_and_where_a_policy_runs::points_at_which_policies_run::Trigger;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use std::path::{
    Path,
    PathBuf,
};

/// A repository whose one manifest holds a literal version,
/// and the shipped checks over the one-manifest sample exchange.
fn checks_over(repo: &Path) -> ShippedChecks<ScriptedFacts> {
    commit_sample_workspace(repo);
    write(
        repo,
        "package.json",
        sample_content("one-manifest-with-a-literal-version", b"package.json").as_slice(),
    );
    write(repo, "README.md", b"changed\n");
    let facts: ScriptedFacts = facts_over(repo);
    let mut checks: ShippedChecks<ScriptedFacts> = shipped_checks(
        facts,
        os(&["add", "package.json"]),
        LifecycleContent::Requested(CandidateRequest::Direct(os(&[
            "package.json",
            "README.md",
        ]))),
        Vec::<ToolCacheDirectory>::new(),
        &crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory::at(repo),
    );
    checks.environment = stand_in_environment(
        repo.parent().expect("fixture root"),
        "one-manifest-with-a-literal-version",
    );
    return checks;
}

/// The stage over this one policy at this trigger,
/// severity and controls.
fn stage(
    checks: &mut ShippedChecks<ScriptedFacts>,
    trigger: Trigger,
    severity: Option<Severity>,
    controls: Controls,
) -> StageResult {
    let defaults: PolicyConfig = PolicyConfig::defaults();
    let config: PolicyConfig = match severity {
        Some(chosen) => with_severity(&defaults, PolicyId::CatalogSpecifiers, chosen),
        None => defaults,
    };
    let request: StageRequest = StageRequest {
        trigger,
        config,
        controls,
        selected: Vec::new(),
    };
    return run_policy_stage(&request, &[PolicyId::CatalogSpecifiers], checks);
}

/// The policy ships off:
/// the configuration defaults run nothing for it and never read a candidate,
///  at every lifecycle point that offers content;
/// `off` listed explicitly does the same.
#[test]
fn an_unlisted_or_off_policy_runs_nothing_and_reads_nothing() {
    let root: PathBuf = fixture("catalog-stage-off");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let mut checks: ShippedChecks<ScriptedFacts> = checks_over(repo.as_path());
    for trigger in [
        Trigger::PreForward,
        Trigger::PostCommit,
        Trigger::ManualPush,
        Trigger::DirectCheck,
    ] {
        for severity in [None, Some(Severity::Off)] {
            let result: StageResult = stage(&mut checks, trigger, severity, no_controls());
            assert_eq!(
                result.events,
                Vec::<PolicyEvent>::new(),
                "{trigger:?} {severity:?}"
            );
            assert_eq!(result.end, StageEnd::Completed);
        }
    }
    assert_eq!(
        checks.facts.asked,
        Vec::<String>::new(),
        "a skipped policy must not prepare candidates"
    );
    remove(root.as_path());
}

/// `error` blocks the command at the first finding;
/// `warn` reports the same finding with the unsafe-warn notice and lets the command go on;
/// the finding keeps the file and the rule's code.
#[test]
fn warn_reports_and_error_blocks() {
    let root: PathBuf = fixture("catalog-stage-severity");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let mut checks: ShippedChecks<ScriptedFacts> = checks_over(repo.as_path());
    let blocked: StageResult = stage(
        &mut checks,
        Trigger::PreForward,
        Some(Severity::Error),
        no_controls(),
    );
    assert_eq!(blocked.end, StageEnd::Stopped);
    assert_eq!(blocked.events.len(), 1);
    assert_eq!(pass_exit_code(blocked.events.as_slice(), blocked.end), 1);
    let PolicyEvent::Finding(finding) = &blocked.events[0] else {
        panic!("a finding event, not {:?}", blocked.events[0]);
    };
    assert_eq!(
        (finding.policy, finding.severity, finding.code),
        (
            PolicyId::CatalogSpecifiers,
            Severity::Error,
            "disallowed-specifier"
        )
    );
    let warned: StageResult = stage(
        &mut checks,
        Trigger::PreForward,
        Some(Severity::Warn),
        no_controls(),
    );
    assert_eq!(warned.end, StageEnd::Completed);
    assert_eq!(
        warned.events.len(),
        2,
        "the finding and the unsafe-warn notice"
    );
    assert_eq!(pass_exit_code(warned.events.as_slice(), warned.end), 0);
    remove(root.as_path());
}

/// A direct fix has no correction to offer,
/// and the escape written before the command skips the policy,
///  with or without keep-going.
#[test]
fn a_direct_fix_and_an_escape_skip_the_policy() {
    let root: PathBuf = fixture("catalog-stage-skips");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let mut checks: ShippedChecks<ScriptedFacts> = checks_over(repo.as_path());
    let fix: StageResult = stage(
        &mut checks,
        Trigger::DirectFix,
        Some(Severity::Error),
        no_controls(),
    );
    assert_eq!(
        (fix.events, fix.end),
        (Vec::<PolicyEvent>::new(), StageEnd::Completed)
    );
    let mut escaped: Controls = no_controls();
    escaped.escaped.push(PolicyId::CatalogSpecifiers);
    let result: StageResult = stage(
        &mut checks,
        Trigger::PreForward,
        Some(Severity::Error),
        escaped,
    );
    assert_eq!(
        (result.events, result.end),
        (Vec::<PolicyEvent>::new(), StageEnd::Completed)
    );
    assert_eq!(checks.facts.asked, Vec::<String>::new());
    remove(root.as_path());
}
