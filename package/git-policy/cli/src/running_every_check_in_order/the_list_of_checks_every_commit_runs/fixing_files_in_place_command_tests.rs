//! What:
//!  Controls for the direct fix over real Git:
//!  the loop's three operations,
//!  what a
//!       settled,
//!  blocked,
//!  cycling or unbounded fix reports,
//!  and when files are installed.
//! Why:
//!  Only the last pass may be reported,
//!  nothing may be installed unless it exits 0,
//!      and the index must never change;
//!  each ending is driven for real or,
//!  where the
//!      shipped policies cannot reach it,
//!  through the ending function itself.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(await runDirectFix(request, checks, root)).toEqual({ events: [fixSummary], end: 'completed' });
//! ```
#![cfg(unix)]

/// Import the module under test.
use super::{
    DIRECT_FIX_CYCLE_MESSAGE,
    DirectFixPasses,
    NO_WORKTREE_MESSAGE,
    convergence_pass,
    finish_fix,
    fix_failure,
    run_direct_fix,
    settled_fix,
};
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::object_names_and_modes::CandidateMode;
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::candidates_that_need_a_private_index::CandidateRequest;
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_test_support::os_arguments;
use crate::your_settings_for_this_wrapper::the_settings_file_cli_git_config_jsonc::typed_settings::PolicyConfig;
/// The tool-cache exemption entry these checks are built with.
use crate::running_the_real_git_program::the_git_repository_and_worktree_one_command_works_on::effective_target::ToolCacheDirectory;
use crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::control_words_for_the_wrapper::no_controls;
use crate::running_every_check_in_order::waits_logs_names_and_checksums_used_everywhere::why_the_engine_failed_and_where_a_policy_runs::messages_as_json_lines::EngineFailureCode;
/// The event form of a pathname.
use crate::running_every_check_in_order::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::repository_path_in_an_event::EventPath;
use crate::running_every_check_in_order::the_list_of_checks_every_commit_runs::the_list_of_shipped_checks::{
    ShippedChecks,
    shipped_checks,
};
use crate::running_every_check_in_order::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::content_offered_to_policies::{
    Correction,
    LifecycleContent,
};
use crate::running_every_check_in_order::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::repeating_a_pass_until_it_settles::{
    Convergence,
    FIX_PASS_LIMIT_MESSAGE,
    FixPasses,
    PassResult as ConvergencePass,
};
use crate::running_every_check_in_order::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::running_policies_in_order::{
    StageEnd,
    StageRequest,
    Unavailable,
    pass_exit_code,
};
use crate::running_every_check_in_order::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::policy_events_kinds::{FindingEvent, PolicyEvent};
use crate::running_every_check_in_order::the_list_of_checks_every_commit_runs::one_complete_policy_pass::PassResult;
use crate::understanding_the_git_command_you_typed::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::names_of_the_built_in_policies::{
    PolicyId,
    Severity,
};
use crate::running_every_check_in_order::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::policy_test_support::{
    ScriptedFacts,
    scripted_facts,
    with_severity,
};
use crate::running_every_check_in_order::waits_logs_names_and_checksums_used_everywhere::why_the_engine_failed_and_where_a_policy_runs::points_at_which_policies_run::Trigger;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{fixture, remove};
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use std::ffi::OsString;
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};
use std::rc::Rc;

/// A direct-fix request with these settings.
fn fix_request(config: PolicyConfig) -> StageRequest {
    return StageRequest {
        trigger: Trigger::DirectFix,
        config,
        controls: no_controls(),
        selected: Vec::<PolicyId>::new(),
    };
}

/// Shipped checks over the whole worktree of `repo`,
///  preparing with real Git.
fn fix_checks(repo: &Path) -> ShippedChecks<ScriptedFacts> {
    let mut facts: ScriptedFacts = scripted_facts();
    facts.candidates_repository = Some(repo.to_path_buf());
    facts.git_dir = Some(repo.join(".git"));
    return shipped_checks(
        facts,
        os_arguments(&[]),
        LifecycleContent::Requested(CandidateRequest::Direct(vec![OsString::from(":/")])),
        Vec::<ToolCacheDirectory>::new(),
        &crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory::at(std::path::Path::new("/")),
    );
}

/// The fix summary of `passes` changed passes over these paths.
fn summary(
    passes: u64,
    paths: &[&str],
) -> PolicyEvent {
    let mut changed_paths: Vec<EventPath> = Vec::new();
    for path in paths {
        changed_paths.push(EventPath::from_git_bytes(path.as_bytes()));
    }
    return PolicyEvent::FixSummary {
        trigger: Trigger::DirectFix,
        passes,
        changed_paths,
    };
}

/// A pass result with these events and ending,
///  and no arguments.
fn pass_with(
    events: Vec<PolicyEvent>,
    end: StageEnd,
) -> PassResult {
    return PassResult {
        arguments: Vec::new(),
        events,
        end,
    };
}

/// A repository whose `a.txt` lacks its final newline,
///  `b.txt` has two,
///  `run.sh` is an
/// executable without one,
///  and `ok.txt` is canonical.
fn untidy_repository(root: &Path) -> PathBuf {
    let repo: PathBuf = repository(root, "repo");
    std::fs::write(repo.join("ok.txt"), b"ok\n").expect("ok");
    std::fs::write(repo.join("b.txt"), b"b\n\n").expect("b");
    git(repo.as_path(), &["add", "ok.txt", "b.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=base"]);
    std::fs::write(repo.join("a.txt"), b"a").expect("a");
    executable(repo.join("run.sh").as_path(), b"#!/bin/sh");
    return repo;
}

/// Each stage ending is read by the loop as stable,
///  proposing or failed.
#[test]
fn stage_endings_drive_the_loop() {
    assert_eq!(
        convergence_pass(StageEnd::Completed),
        ConvergencePass::Stable
    );
    assert_eq!(convergence_pass(StageEnd::Stopped), ConvergencePass::Stable);
    assert_eq!(
        convergence_pass(StageEnd::Proposed),
        ConvergencePass::Proposed
    );
    assert_eq!(convergence_pass(StageEnd::Failed), ConvergencePass::Failed);
    assert_eq!(
        convergence_pass(StageEnd::Unavailable(Unavailable::Lifecycle(
            Trigger::PostCommit
        ))),
        ConvergencePass::Failed
    );
}

/// The loop's operations on real candidates:
///  a proposing pass,
///  its application,
///  the
/// stored states,
///  and a stable pass;
///  stale proposals never reach the next pass.
#[test]
fn passes_propose_apply_and_compare_states() {
    let root: PathBuf = fixture("direct-fix-passes");
    let repo: PathBuf = untidy_repository(root.as_path());
    let request: StageRequest = fix_request(PolicyConfig::defaults());
    let mut checks: ShippedChecks<ScriptedFacts> = fix_checks(repo.as_path());
    let stale: Correction = Correction {
        path: b"stale.txt".to_vec(),
        mode: CandidateMode::Regular,
        before: Rc::from(&b"x"[..]),
        after: Rc::from(&b"y"[..]),
    };
    checks.content.propose(stale.clone());
    let mut passes: DirectFixPasses<'_, ScriptedFacts> =
        DirectFixPasses::new(&request, &mut checks);
    assert_eq!(passes.run_pass(0), ConvergencePass::Proposed);
    assert!(passes.apply(1));
    assert!(!passes.snapshots_equal(0, 1));
    assert!(passes.snapshots_equal(1, 1));
    assert_eq!(passes.run_pass(1), ConvergencePass::Stable);
    assert_eq!(
        passes.last,
        Some(pass_with(Vec::new(), StageEnd::Completed))
    );
    // A second application of no proposals stores a state equal to the previous one.
    assert!(passes.apply(2));
    assert!(passes.snapshots_equal(1, 2));
    let changed: Vec<Vec<u8>> = checks
        .content
        .install_changes()
        .into_iter()
        .map(change_path)
        .collect();
    assert_eq!(
        changed,
        vec![b"a.txt".to_vec(), b"b.txt".to_vec(), b"run.sh".to_vec()],
        "the stale proposal was dropped before the first pass"
    );
    remove(root.as_path());
}

/// The pathname of an install change.
fn change_path(
    change: crate::reading_what_a_commit_would_save::reading_what_a_commit_would_save::the_records_a_correction_install_hands_between_its_steps::direct_fix_install_records::InstallChange
) -> Vec<u8> {
    return change.path;
}

/// A fix that settles cleanly installs every corrected file,
///  keeps modes and the index,
/// and reports only the summary;
///  a second fix finds nothing.
#[test]
fn a_clean_fix_installs_and_reports_only_its_summary() {
    let root: PathBuf = fixture("direct-fix-clean");
    let repo: PathBuf = untidy_repository(root.as_path());
    let index_before: Vec<u8> = std::fs::read(repo.join(".git/index")).expect("index");
    let request: StageRequest = fix_request(PolicyConfig::defaults());
    let mut checks: ShippedChecks<ScriptedFacts> = fix_checks(repo.as_path());
    assert_eq!(
        run_direct_fix(&request, &mut checks, Some(repo.as_path())),
        pass_with(
            vec![summary(1, &["a.txt", "b.txt", "run.sh"])],
            StageEnd::Completed
        )
    );
    assert_eq!(std::fs::read(repo.join("a.txt")).expect("a"), b"a\n");
    assert_eq!(std::fs::read(repo.join("b.txt")).expect("b"), b"b\n");
    assert_eq!(
        std::fs::read(repo.join("run.sh")).expect("run"),
        b"#!/bin/sh\n"
    );
    let mode: u32 = std::fs::metadata(repo.join("run.sh"))
        .expect("run")
        .permissions()
        .mode();
    assert_eq!(mode & 0o100, 0o100, "{mode:o}");
    assert_eq!(
        std::fs::read(repo.join(".git/index")).expect("index"),
        index_before
    );
    let mut again: ShippedChecks<ScriptedFacts> = fix_checks(repo.as_path());
    assert_eq!(
        run_direct_fix(&request, &mut again, Some(repo.as_path())),
        pass_with(Vec::new(), StageEnd::Completed)
    );
    remove(root.as_path());
}

/// A fix with the dependent-version policy listed at warn completes its last pass and installs the
///  final-newline correction,
///  because the wired policy plans nothing for a fix with no manifest to raise.
#[test]
fn a_fix_with_the_wired_policy_listed_completes_and_installs() {
    let root: PathBuf = fixture("direct-fix-listed");
    let repo: PathBuf = untidy_repository(root.as_path());
    let listed: StageRequest = fix_request(with_severity(
        &PolicyConfig::defaults(),
        PolicyId::DependentVersionBump,
        Severity::Warn,
    ));
    let mut checks: ShippedChecks<ScriptedFacts> = fix_checks(repo.as_path());
    let result: PassResult = run_direct_fix(&listed, &mut checks, Some(repo.as_path()));
    assert_eq!(result.end, StageEnd::Completed);
    assert_eq!(std::fs::read(repo.join("a.txt")).expect("a"), b"a\n");
    // Nothing of the fix stays: no file beside a corrected file and no journal in the Git directory, and nothing to
    // report.
    let mut beside: Vec<String> = Vec::new();
    for entry in std::fs::read_dir(repo.as_path()).expect("the repository") {
        let name: String = entry
            .expect("entry")
            .file_name()
            .to_string_lossy()
            .into_owned();
        if name.starts_with(".cli-git-direct-fix-") {
            beside.push(name);
        }
    }
    assert_eq!(beside, Vec::<String>::new());
    assert!(
        !result
            .events
            .iter()
            .any(|event| return matches!(event, PolicyEvent::EngineFailure { .. })),
        "{result:?}"
    );
    remove(root.as_path());
}

/// What:
///  A fix that keeps a journal for the person still installs and still succeeds,
///  and names where the
///       bytes are.
/// Why:
///   A file someone wrote to during the fix is never touched again,
///  but the corrections do go in and the
///       command exits 0:
///  the owner's "commits should never fail" is about the work,
/// and the person must
///       still be told where the bytes of the file are before the summary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // afterSwap = () => writeFileSync(repo/'a.txt', 'newer\n'); const result = runDirectFix(...); expect(result.end).toBe('completed'); expect(passExitCode(result.events, result.end)).toBe(0); expect(result.events[0].type).toBe('engine-failure')
/// ```
#[test]
fn a_fix_that_keeps_a_journal_still_installs_and_says_where_it_is() {
    let root: PathBuf = fixture("direct-fix-kept-journal");
    let repo: PathBuf = untidy_repository(root.as_path());
    let request: StageRequest = fix_request(PolicyConfig::defaults());
    let mut checks: ShippedChecks<ScriptedFacts> = fix_checks(repo.as_path());
    let destination: PathBuf = repo.join("a.txt");
    let git_dir: PathBuf = repo.join(".git");
    crate::reading_what_a_commit_would_save::running_every_check_in_order::putting_the_corrected_files_of_a_fix_into_the_worktree::putting_corrections_into_the_private_index::AFTER_SWAP.with(|hook| {
        *hook.borrow_mut() = Some(Box::new(move |swapped: &Path| {
            if !swapped.ends_with("a.txt") {
                return;
            }
            // A writer that opened the file before the swap writes through its descriptor: the bytes land in the
            // file the swap displaced, which is this journal's content.
            for entry in std::fs::read_dir(git_dir.as_path()).expect("the Git directory") {
                let path: PathBuf = entry.expect("entry").path();
                if !path
                    .file_name()
                    .expect("name")
                    .to_string_lossy()
                    .starts_with("cli-git-direct-fix-")
                {
                    continue;
                }
                std::fs::write(path.join("content"), b"# a late save\n").expect("a late write");
            }
        }));
    });
    let result: PassResult = run_direct_fix(&request, &mut checks, Some(repo.as_path()));
    crate::reading_what_a_commit_would_save::running_every_check_in_order::putting_the_corrected_files_of_a_fix_into_the_worktree::putting_corrections_into_the_private_index::AFTER_SWAP.with(|hook| *hook.borrow_mut() = None);
    assert_eq!(result.end, StageEnd::Completed);
    assert_eq!(
        std::fs::read(&destination).expect("a"),
        b"a\n".to_vec(),
        "the corrections are in place"
    );
    let notice: &PolicyEvent = result.events.first().expect("a notice before the summary");
    assert!(
        matches!(
            notice,
            PolicyEvent::EngineFailure {
                code: EngineFailureCode::WhatMakesAPolicyCheckIncomplete,
                trigger: Some(Trigger::DirectFix),
                ..
            }
        ),
        "{result:?}"
    );
    let PolicyEvent::EngineFailure {
        message,
        ..
    } = notice
    else {
        unreachable!("just matched");
    };
    assert!(message.contains("cli-git-direct-fix-"), "{message}");
    // The fix still succeeded: the summary follows and the exit code is 0.
    assert!(
        result
            .events
            .iter()
            .any(|event| return matches!(event, PolicyEvent::FixSummary { .. })),
        "{result:?}"
    );
    assert_eq!(
        pass_exit_code(result.events.as_slice(), result.end),
        0,
        "a kept journal never fails the command"
    );
    remove(root.as_path());
}

/// A settled fix without a worktree,
///  or whose installation fails,
///  reports one
/// transaction failure and changes nothing.
#[test]
fn a_settled_fix_that_cannot_install_reports_one_failure() {
    let root: PathBuf = fixture("direct-fix-install-failure");
    let repo: PathBuf = untidy_repository(root.as_path());
    let request: StageRequest = fix_request(PolicyConfig::defaults());
    let mut checks: ShippedChecks<ScriptedFacts> = fix_checks(repo.as_path());
    assert_eq!(
        run_direct_fix(&request, &mut checks, None),
        fix_failure(
            &[],
            EngineFailureCode::TransactionFailed,
            NO_WORKTREE_MESSAGE
        )
    );
    // Prepared once, then the worktree file changes before the fix installs.
    let mut changing: ShippedChecks<ScriptedFacts> = fix_checks(repo.as_path());
    changing
        .content
        .prepare(&changing.candidates, &mut changing.facts)
        .expect("prepared");
    std::fs::write(repo.join("a.txt"), b"edited meanwhile").expect("edit");
    assert_eq!(
        run_direct_fix(&request, &mut changing, Some(repo.as_path())),
        fix_failure(
            &[],
            EngineFailureCode::TransactionFailed,
            "monochromatic-git-policy-cli fix could not install its corrections: a selected file changed while monochromatic-git-policy-cli fix ran, so no file was changed. Run monochromatic-git-policy-cli fix again."
        )
    );
    assert_eq!(
        std::fs::read(repo.join("a.txt")).expect("a"),
        b"edited meanwhile"
    );
    assert_eq!(std::fs::read(repo.join("b.txt")).expect("b"), b"b\n\n");
    remove(root.as_path());
}

/// The endings the shipped policies cannot reach:
///  a cycle and a pass limit report one
/// engine failure each and drop the pass;
///  a blocked fix reports its pass;
///  a settled pass
/// with nothing corrected or a nonzero exit is reported as it is.
#[test]
fn every_ending_reports_what_the_installed_wrapper_reports() {
    let warned: PassResult = pass_with(
        vec![PolicyEvent::WarnUnsafe {
            trigger: Trigger::DirectFix,
            policy: PolicyId::FinalNewline,
        }],
        StageEnd::Completed,
    );
    let mut checks: ShippedChecks<ScriptedFacts> = shipped_checks(
        scripted_facts(),
        os_arguments(&["kept"]),
        LifecycleContent::None,
        Vec::<ToolCacheDirectory>::new(),
        &crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory::at(std::path::Path::new("/")),
    );
    let mut arguments_kept: PassResult = warned.clone();
    arguments_kept.arguments = os_arguments(&["kept"]);
    assert_eq!(
        finish_fix(
            Convergence::FixCycle,
            arguments_kept.clone(),
            &mut checks,
            None
        ),
        PassResult {
            arguments: os_arguments(&["kept"]),
            events: vec![PolicyEvent::EngineFailure {
                code: EngineFailureCode::FixCycle,
                hint: crate::running_every_check_in_order::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::policy_events_kinds::EngineFailureHint::OfCode,
                message: String::from(DIRECT_FIX_CYCLE_MESSAGE),
                trigger: Some(Trigger::DirectFix),
                policy: None,
                path: None,
            }],
            end: StageEnd::Failed,
        }
    );
    assert_eq!(
        finish_fix(Convergence::FixPassLimit, warned.clone(), &mut checks, None),
        fix_failure(&[], EngineFailureCode::FixPassLimit, FIX_PASS_LIMIT_MESSAGE)
    );
    assert_eq!(
        finish_fix(Convergence::Blocked, warned.clone(), &mut checks, None),
        warned
    );
    // Nothing corrected: the pass as it is, with no summary and no worktree needed.
    assert_eq!(
        finish_fix(
            Convergence::Settled {
                changed_passes: 0
            },
            warned.clone(),
            &mut checks,
            None
        ),
        warned
    );
    let failing: PassResult = pass_with(Vec::new(), StageEnd::Failed);
    assert_eq!(settled_fix(failing.clone(), 1, &mut checks, None), failing);
    // An error finding in the last pass: reported as it is, exit status 1, nothing
    // installed although a file was corrected.
    let mut corrected: ShippedChecks<ScriptedFacts> = shipped_checks(
        scripted_facts(),
        os_arguments(&[]),
        LifecycleContent::None,
        Vec::<ToolCacheDirectory>::new(),
        &crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory::at(std::path::Path::new("/")),
    );
    corrected.content.apply(vec![Correction {
        path: b"a.txt".to_vec(),
        mode: CandidateMode::Regular,
        before: Rc::from(&b"a"[..]),
        after: Rc::from(&b"a\n"[..]),
    }]);
    let stopped: PassResult = pass_with(
        vec![PolicyEvent::Finding(FindingEvent {
            trigger: Trigger::DirectFix,
            policy: PolicyId::FinalNewline,
            severity: Severity::Error,
            code: "noncanonical-final-newline",
            message: String::from("message"),
            path: Some(EventPath::from_git_bytes("a.txt".as_bytes())),
            location: None,
            fix_available: false,
            commit_correction: None,
        })],
        StageEnd::Stopped,
    );
    assert_eq!(
        finish_fix(
            Convergence::Settled {
                changed_passes: 1
            },
            stopped.clone(),
            &mut corrected,
            None
        ),
        stopped
    );
    // The same correction under a clean last pass needs a worktree to install into.
    assert_eq!(
        settled_fix(warned.clone(), 1, &mut corrected, None),
        fix_failure(
            &[],
            EngineFailureCode::TransactionFailed,
            NO_WORKTREE_MESSAGE
        )
    );
}

/// What:
///  A fix with nothing to correct still reports what a killed fix left behind.
/// Why:
///  An interrupted fix can leave the file looking canonical,
/// so the next fix proposes no
///       correction at all;
///  if the sweep only ran on the install path,
/// the person's only copy of an edit would
///       sit in a journal no command ever names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // leaveJournal(repo); const result = runDirectFix(cleanRequest, checks, repo); expect(result.events[0].message).toContain('cli-git-direct-fix-')
/// ```
#[test]
fn a_fix_with_nothing_to_correct_still_reports_a_journal() {
    let root: PathBuf = fixture("direct-fix-clean-journal");
    let repo: PathBuf = untidy_repository(root.as_path());
    let request: StageRequest = fix_request(PolicyConfig::defaults());
    // The first fix installs, so the worktree is tidy.
    let mut checks: ShippedChecks<ScriptedFacts> = fix_checks(repo.as_path());
    assert_eq!(
        run_direct_fix(&request, &mut checks, Some(repo.as_path())).end,
        StageEnd::Completed
    );
    let destination: PathBuf = repo.join("a.txt");
    assert_eq!(std::fs::read(&destination).expect("a"), b"a\n");
    // The state a kill leaves after the swap: the file holds the correction, and the journal holds the bytes it
    // displaced. The record's writer is then made one no platform can name.
    let git_dir: PathBuf = repo.join(".git");
    let kept: crate::running_every_check_in_order::the_built_in_policies::direct_fix_install_writes::Kept =
        crate::running_every_check_in_order::the_built_in_policies::direct_fix_install_writes::Kept::of(
            &std::fs::metadata(&destination).expect("a"),
        );
    let journal: PathBuf = crate::running_every_check_in_order::the_built_in_policies::direct_fix_install_journal::open_journal(
        git_dir.as_path(),
        destination.as_path(),
        &kept,
        b"a\n",
        None,
    )
    .expect("a journal");
    std::fs::write(
        crate::running_every_check_in_order::the_built_in_policies::direct_fix_install_journal::content_of(journal.as_path()),
        b"the person's own bytes",
    )
    .expect("the displaced bytes");
    crate::running_every_check_in_order::the_built_in_policies::direct_fix_install_journal::mark_writer_gone(journal.as_path());
    // Nothing needs correcting now, so this fix installs nothing and must still name the journal.
    let mut again: ShippedChecks<ScriptedFacts> = fix_checks(repo.as_path());
    let reported: PassResult = run_direct_fix(&request, &mut again, Some(repo.as_path()));
    assert_eq!(reported.end, StageEnd::Completed);
    assert_eq!(
        reported.events,
        [PolicyEvent::EngineFailure {
            code: EngineFailureCode::WhatMakesAPolicyCheckIncomplete,
            hint: crate::running_every_check_in_order::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::policy_events_kinds::EngineFailureHint::OfCode,
            message: crate::running_every_check_in_order::the_built_in_policies::direct_fix_install_journal_sweep::reported_leftover(
                journal.as_path()
            ),
            trigger: Some(Trigger::DirectFix),
            policy: None,
            path: None,
        }],
        "the journal is named even though nothing needed correcting"
    );
    remove(root.as_path());
}

/// What:
///  A fix whose install fails still names the journal an interrupted fix left.
/// Why:
///  The sweep found it and built the notice before the install ran;
///  the location in that notice is the
///       only way the person finds the edit the interrupted fix displaced,
///  so a later failure of this
///       command must not drop it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // deadJournal(repo); changeFileUnderTheFix(); const failed = runDirectFix(...); expect(failed.events.some(e => e.message.includes('cli-git-direct-fix-'))).toBe(true)
/// ```
#[test]
fn an_installation_failure_still_names_an_interrupted_fix() {
    let root: PathBuf = fixture("direct-fix-failure-keeps-notice");
    let repo: PathBuf = untidy_repository(root.as_path());
    let request: StageRequest = fix_request(PolicyConfig::defaults());
    // A dead fix's journal, holding bytes the record does not know.
    let git_dir: PathBuf = repo.join(".git");
    let kept: crate::running_every_check_in_order::the_built_in_policies::direct_fix_install_writes::Kept =
        crate::running_every_check_in_order::the_built_in_policies::direct_fix_install_writes::Kept::of(
            &std::fs::metadata(repo.join("ok.txt")).expect("ok"),
        );
    let journal: PathBuf = crate::running_every_check_in_order::the_built_in_policies::direct_fix_install_journal::open_journal(
        git_dir.as_path(),
        repo.join("ok.txt").as_path(),
        &kept,
        b"a correction the fix never wrote\n",
        None,
    )
    .expect("a journal");
    std::fs::write(
        crate::running_every_check_in_order::the_built_in_policies::direct_fix_install_journal::content_of(journal.as_path()),
        b"the person's own bytes",
    )
    .expect("the displaced bytes");
    crate::running_every_check_in_order::the_built_in_policies::direct_fix_install_journal::mark_writer_gone(journal.as_path());
    // A selected file changes under this fix, so its install fails.
    let mut checks: ShippedChecks<ScriptedFacts> = fix_checks(repo.as_path());
    checks
        .content
        .prepare(&checks.candidates, &mut checks.facts)
        .expect("prepared");
    std::fs::write(repo.join("a.txt"), b"edited meanwhile").expect("edit");
    let failed: PassResult = run_direct_fix(&request, &mut checks, Some(repo.as_path()));
    assert_eq!(failed.end, StageEnd::Failed);
    assert!(
        failed.events.iter().any(|event| {
            return match event {
                PolicyEvent::EngineFailure {
                    message,
                    ..
                } => {
                    return message.contains("cli-git-direct-fix-");
                }
                _other => false,
            };
        }),
        "the journal's location reaches the person: {:?}",
        failed.events
    );
    remove(root.as_path());
}
