//! What:
//!  The lifecycle of a wrapped command from scripted facts:
//!  what is forwarded,
//!  what
//!       stops,
//!  in which order,
//!  and which repository facts were asked for.
//! Why:
//!  The order of refusals,
//!  configuration and policies decides which message a person
//!      sees,
//!  and a fact asked for needlessly is a Git process on every command.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(await runWrappedCommand(strip(['status']), [], checks)).toEqual({ kind: 'forward', args: ['-c', 'advice.statusHints=false', 'status'], stderr: '' });
//! ```
#![cfg(unix)]

/// The lifecycle under test,
///  its inputs and the scripted facts.
use super::{
    WrappedOutcome,
    run_wrapped_command,
};
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_test_support::os_arguments;
use crate::rules_about_what_a_command_may_do::rules_that_add_flags_to_a_command::rule_add_names_explicitly::{
    StagedSelection,
    add_explicit_question,
    decide_add_explicit,
};
use crate::your_settings_for_this_wrapper::the_settings_file_cli_git_config_jsonc::finding_and_reading_the_settings_file::CONFIG_FILE_NAME;
/// The tool-cache exemption entry these checks are built with.
use crate::running_the_real_git_program::the_git_repository_and_worktree_one_command_works_on::effective_target::ToolCacheDirectory;
use crate::extra_working_folders_for_one_project::reading_the_wrapper_words_out_of_one_invocation::wrapper_invocation::{
    StrippedInvocation,
    strip_wrapper_controls,
};
use crate::running_every_check_in_order::waits_logs_names_and_checksums_used_everywhere::why_the_engine_failed_and_where_a_policy_runs::messages_as_json_lines::EngineFailureCode;
/// The event form of a pathname.
use crate::running_every_check_in_order::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::hints_after_a_finding::CommitCorrection;
use crate::running_every_check_in_order::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::repository_path_in_an_event::EventPath;
use crate::running_every_check_in_order::the_list_of_checks_every_commit_runs::the_list_of_shipped_checks::{
    ShippedChecks,
    shipped_checks,
};
use crate::running_every_check_in_order::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::content_offered_to_policies::LifecycleContent;
use crate::running_every_check_in_order::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::policy_events_kinds::{FindingEvent, PolicyEvent};
use crate::running_every_check_in_order::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::events_of_a_policy_pass::render_policy_events;
use crate::understanding_the_git_command_you_typed::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::names_of_the_built_in_policies::{
    PolicyId,
    Severity,
};
use crate::running_every_check_in_order::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::policy_test_support::{
    ScriptedFacts,
    linked_worktree,
    main_worktree,
    outside_worktree,
    scripted_facts,
};
use crate::running_every_check_in_order::waits_logs_names_and_checksums_used_everywhere::why_the_engine_failed_and_where_a_policy_runs::points_at_which_policies_run::Trigger;
/// Whether a command's output is read by a program,
/// which is what the record's silence is about.
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_machine_output::is_machine_read;
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::repository_location::RepositoryLocation;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{fixture, remove};
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::WorktreeIdentity;
/// The check a forwarded command makes in the repository's folder of unanswered requests,
/// the count a control reads to prove it made one,
/// and the writer a control plants an entry with.
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_intent::MountOperation;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::unanswered_request_entry::{
    RequestEntry,
    RequestOutcome,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::unanswered_request_names::EntryName;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::unanswered_requests_before_a_command::checks_this_thread_made;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::unanswered_requests_folder::{
    REQUESTS_FOLDER_NAME,
    UnansweredRequests,
    this_account,
};
use std::ffi::OsString;
/// `PermissionsExt` gives a folder the mode a control closes it with.
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};

/// The transaction ID the registry fixtures use.
const TRANSACTION_ID: &str = "0b6c2c1e-6f5b-4d0e-9a55-3f5d8e2f6a10";

/// Leave a commit transaction of an earlier release in a repository's registry.
fn registered(repo: &Path) -> PathBuf {
    let registry: PathBuf = repo.join(".git/cli-git-transactions");
    std::fs::create_dir_all(registry.join(TRANSACTION_ID))
        .expect("a transaction directory an earlier release left");
    return registry;
}

/// Run the lifecycle of one command,
///  written as text,
///  and return its ending with the facts asked for.
fn run(
    values: &[&str],
    facts: ScriptedFacts,
    variables: &[(&str, &str)],
) -> (WrappedOutcome, Vec<String>) {
    let stripped: StrippedInvocation = strip_wrapper_controls(os_arguments(values).as_slice());
    let mut environment: Vec<(OsString, OsString)> = Vec::<(OsString, OsString)>::new();
    for (name, value) in variables {
        environment.push((OsString::from(name), OsString::from(value)));
    }
    let mut checks: ShippedChecks<ScriptedFacts> = shipped_checks(
        facts,
        stripped.arguments.clone(),
        LifecycleContent::None,
        Vec::<ToolCacheDirectory>::new(),
        &crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory::at(std::path::Path::new("/")),
    );
    let outcome: WrappedOutcome =
        run_wrapped_command(&stripped, environment.as_slice(), &mut checks);
    return (outcome, checks.facts.asked);
}

/// The ending "run Git with these arguments and print nothing first".
fn forwards(values: &[&str]) -> WrappedOutcome {
    return WrappedOutcome::Forward {
        arguments: os_arguments(values),
        stderr: String::new(),
    };
}

/// Facts whose location is the given one.
fn located(location: RepositoryLocation) -> ScriptedFacts {
    let mut facts: ScriptedFacts = scripted_facts();
    facts.location = Ok(location);
    return facts;
}

/// Facts that fail every question.
fn unanswerable() -> ScriptedFacts {
    let mut facts: ScriptedFacts = scripted_facts();
    facts.location = Err(String::from("no location answer"));
    facts.index = Err(String::from("no index answer"));
    facts.sequencer = Err(String::from("no sequencer answer"));
    facts.remote_guess = Err(String::from("no branch answer"));
    return facts;
}

/// The location is asked for once and nothing else.
fn location_only() -> Vec<String> {
    return vec![String::from("location")];
}

/// The pathspec measurement and the location are asked for,
///  and nothing else.
fn measured_location_only() -> Vec<String> {
    return vec![String::from("location"), String::from("selection:.")];
}

/// The pathspec measurement,
///  the location and the candidates are asked for.
fn measured_location_and_candidates() -> Vec<String> {
    let mut asked: Vec<String> = measured_location_only();
    asked.push(String::from("candidates"));
    return asked;
}

/// The require-root finding at `severity` for a command run in `sub/` below `root`.
fn not_at_root(
    root: &str,
    severity: Severity,
) -> PolicyEvent {
    return PolicyEvent::Finding(FindingEvent {
        trigger: Trigger::PreForward,
        policy: PolicyId::RequireRoot,
        severity,
        code: "not-at-root",
        message: format!(
            "monochromatic-git-policy-cli: not at the root of the git repository. Repo root is {root} but effective cwd is {root}/sub. This rule exists because agents and humans frequently forget which directory they are in. Tip: cd to {root} or pass -C {root} before the subcommand."
        ),
        path: None,
        location: None,
        fix_available: false,
        commit_correction: None,
    });
}

/// The failure of `final-newline` reading candidates the scripted facts cannot prepare.
fn unprepared_final_newline() -> PolicyEvent {
    return PolicyEvent::EngineFailure {
        code: EngineFailureCode::ContentUnavailable,
        hint: crate::running_every_check_in_order::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::policy_events_kinds::EngineFailureHint::OfCode,
        message: String::from("the scripted facts prepare no candidates"),
        trigger: Some(Trigger::PreForward),
        policy: Some(PolicyId::FinalNewline),
        path: None,
    };
}

/// The location question,
///  then the candidates of `git add`.
fn location_and_candidates() -> Vec<String> {
    return vec![String::from("location"), String::from("candidates")];
}

/// A fixture directory used as a worktree top level,
///  with this configuration text.
fn configured(
    name: &str,
    configuration: &str,
) -> PathBuf {
    let root: PathBuf = fixture(name);
    std::fs::write(root.join(CONFIG_FILE_NAME), configuration).expect("configuration");
    return root;
}

/// Facts for the top level of the main worktree at a fixture directory.
fn at_root(root: &std::path::Path) -> ScriptedFacts {
    return located(main_worktree(
        root.to_str().expect("fixture path is UTF-8"),
        "",
    ));
}

/// Without a subcommand the cleaned arguments are forwarded and nothing is asked.
#[test]
fn invocations_without_a_subcommand_are_forwarded_untouched() {
    for (values, forwarded) in [
        (vec![], vec![]),
        (vec!["--version"], vec!["--version"]),
        (vec!["-C"], vec!["-C"]),
        (vec!["-C", "dir"], vec!["-C", "dir"]),
        (
            vec!["--no-such-global", "commit", "-m", "x"],
            vec!["--no-such-global", "commit", "-m", "x"],
        ),
        (vec!["--cli-git-keep-going", "--version"], vec!["--version"]),
        (vec!["--no-enforce-require-root", "-h"], vec!["-h"]),
    ] {
        assert_eq!(
            run(
                values.as_slice(),
                unanswerable(),
                &[("CLI_GIT_LANDING_LEASE", "token")]
            ),
            (forwards(forwarded.as_slice()), Vec::<String>::new()),
            "{values:?}"
        );
    }
}

/// A read-only command reads no configuration,
///  goes on beside a transaction an earlier release left and ignores
/// leases.
#[test]
fn read_only_commands_skip_configuration_and_refusals() {
    // The configuration is invalid and a transaction of an earlier release is registered: neither stops it.
    let root: PathBuf = configured("wrapped-read-only", "this is not JSONC");
    registered(root.as_path());
    let journal: PathBuf = root.join(".git/cli-git-transaction");
    let lease: [(&str, &str); 1] = [("CLI_GIT_PREPARATION_LEASE", "token")];
    for (values, forwarded) in [
        (
            vec!["status"],
            vec!["-c", "advice.statusHints=false", "status"],
        ),
        (vec!["log", "--oneline"], vec!["log", "--oneline"]),
        (vec!["branch", "--list"], vec!["branch", "--list"]),
        (
            vec!["--cli-git-keep-going", "rev-parse", "HEAD"],
            vec!["rev-parse", "HEAD"],
        ),
    ] {
        assert_eq!(
            run(values.as_slice(), at_root(root.as_path()), &lease),
            (forwards(forwarded.as_slice()), location_only()),
            "{values:?}"
        );
    }
    // A commit journal of the previous executable's format stops a read-only command that asked for the location,
    // as the incumbent's recovery before read-only commands does.
    std::fs::create_dir(&journal).expect("legacy journal directory");
    let (stopped, stopped_asked) = run(&["log"], at_root(root.as_path()), &[]);
    assert_eq!(stopped_asked, location_only());
    match stopped {
        WrappedOutcome::Exit {
            code,
            stderr,
        } => {
            assert_eq!(code, 2);
            assert!(
                stderr.contains(
                    "holds a commit journal in a format this executable does not recover"
                ),
                "{stderr}"
            );
        }
        WrappedOutcome::Forward {
            ..
        } => panic!("a journal this executable cannot recover never forwards"),
    }
    std::fs::remove_dir(&journal).expect("remove the legacy journal directory");
    // Commands exempt from require-root ask Git nothing at all.
    for values in [vec!["version"], vec!["help", "status"]] {
        assert_eq!(
            run(values.as_slice(), unanswerable(), &lease),
            (forwards(values.as_slice()), Vec::<String>::new()),
            "{values:?}"
        );
    }
    // The settings are the defaults even where the repository's file would turn the policy off.
    std::fs::write(
        root.join(CONFIG_FILE_NAME),
        r#"{ "policies": { "require-root": "off" } }"#,
    )
    .expect("configuration");
    let root_text: &str = root.to_str().expect("fixture path is UTF-8");
    assert_eq!(
        run(&["status"], located(main_worktree(root_text, "sub/")), &[]),
        (
            WrappedOutcome::Exit {
                code: 1,
                stderr: render_policy_events(0, &[not_at_root(root_text, Severity::Error)]),
            },
            location_only()
        )
    );
    // A location that cannot be read stops the command; it is never treated as the top level.
    assert_eq!(
        run(&["status"], unanswerable(), &[]),
        (
            WrappedOutcome::Exit {
                code: 2,
                stderr: render_policy_events(
                    0,
                    &[PolicyEvent::EngineFailure {
                        code: EngineFailureCode::ContentUnavailable,
                        hint: crate::running_every_check_in_order::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::policy_events_kinds::EngineFailureHint::OfCode,
                        message: String::from("no location answer"),
                        trigger: Some(Trigger::PreForward),
                        policy: Some(PolicyId::RequireRoot),
                        path: None,
                    }]
                ),
            },
            location_only()
        )
    );
    remove(root.as_path());
}

/// Preparation order:
///  location,
///  leftover state,
///  configuration,
///  then the command itself.
#[test]
fn a_guarded_command_is_prepared_in_order() {
    let root: PathBuf = configured("wrapped-order", "this is not JSONC");
    registered(root.as_path());
    // 1. Without the location nothing else can be decided.
    assert_eq!(
        run(&["commit", "-m", "x"], unanswerable(), &[]),
        (
            WrappedOutcome::Exit {
                code: 2,
                stderr: String::from("monochromatic-git-policy-cli: no location answer\n"),
            },
            location_only()
        )
    );
    // 2. A transaction an earlier release left does not refuse a guarded command, so the configuration is read next.
    let (outcome, touched): (WrappedOutcome, Vec<String>) =
        run(&["commit", "-m", "x"], at_root(root.as_path()), &[]);
    assert_eq!(touched, location_only());
    match outcome {
        WrappedOutcome::Exit {
            code: 2,
            stderr,
        } => {
            assert!(stderr.contains("\"code\":\"config-invalid\""), "{stderr}");
        }
        other => panic!("expected the configuration to stop the command, got {other:?}"),
    }
    // 3. The invalid configuration is reported before the commit refusal.
    let (invalid, invalid_asked) = run(&["commit", "-m", "x"], at_root(root.as_path()), &[]);
    assert_eq!(invalid_asked, location_only());
    match invalid {
        WrappedOutcome::Exit {
            code,
            stderr,
        } => {
            assert_eq!(code, 2);
            assert!(
                stderr.starts_with(
                    "{\"schemaVersion\":1,\"sequence\":0,\"type\":\"engine-failure\",\"code\":\"config-invalid\","
                ),
                "{stderr}"
            );
            assert_eq!(stderr.matches('\n').count(), 1, "{stderr}");
        }
        WrappedOutcome::Forward {
            ..
        } => panic!("an invalid configuration never forwards"),
    }
    remove(root.as_path());
}

/// A dry-run commit goes through the pass:
///  commit-only applies and may reject.
#[test]
fn a_dry_run_commit_is_checked_and_forwarded() {
    assert_eq!(
        run(
            &["commit", "--dry-run", "-m", "x", "file"],
            scripted_facts(),
            &[]
        ),
        (
            forwards(&["commit", "-o", "--dry-run", "-m", "x", "file"]),
            location_only()
        )
    );
    let (rejected, asked) = run(&["commit", "--dry-run", "-m", "x"], scripted_facts(), &[]);
    assert_eq!(
        asked,
        vec![String::from("location"), String::from("sequencer")]
    );
    match rejected {
        WrappedOutcome::Exit {
            code,
            stderr,
        } => {
            assert_eq!(code, 1);
            assert!(
                stderr.starts_with(
                    "{\"schemaVersion\":1,\"sequence\":0,\"type\":\"core-finding\",\"trigger\":\"pre-forward\",\"coreId\":\"commit-only\",\"code\":\"commit-only/pathspec-required\","
                ),
                "{stderr}"
            );
        }
        WrappedOutcome::Forward {
            ..
        } => panic!("a pathless dry run is rejected"),
    }
    // The commit hatch is removed and skips the transform.
    assert_eq!(
        run(
            &["commit", "--no-enforce-only", "--dry-run", "-a"],
            scripted_facts(),
            &[]
        ),
        (forwards(&["commit", "--dry-run", "-a"]), location_only())
    );
}

/// `git add` is checked by add-explicit first,
///  then its candidates are read by the first
/// content policy that is on;
///  candidates that cannot be prepared stop it with exit 2.
#[test]
fn add_reads_its_candidates_after_add_explicit() {
    assert_eq!(
        run(&["add", "file"], scripted_facts(), &[]),
        (
            WrappedOutcome::Exit {
                code: 2,
                stderr: render_policy_events(0, &[unprepared_final_newline()]),
            },
            location_and_candidates()
        )
    );
    // A bulk add is rejected by add-explicit before any content policy reads, and the text names the paths
    // the measurement found.
    let sweeping: StagedSelection = StagedSelection {
        selected: 2,
        repository: 2,
        directory: 2,
    };
    let bulk: String = decide_add_explicit(
        &add_explicit_question(os_arguments(&["add", "."]).as_slice()).expect("a question"),
        Some(&sweeping),
    )
    .expect("a bulk add is rejected");
    let mut sweeping_facts: ScriptedFacts = scripted_facts();
    sweeping_facts.selection = Ok(sweeping);
    let bulk_event: PolicyEvent = PolicyEvent::Finding(FindingEvent {
        trigger: Trigger::PreForward,
        policy: PolicyId::AddExplicit,
        severity: Severity::Error,
        code: "bulk-add-rejected",
        message: bulk,
        path: None,
        location: None,
        fix_available: false,
        commit_correction: None,
    });
    assert_eq!(
        run(&["add", "."], sweeping_facts.clone(), &[]),
        (
            WrappedOutcome::Exit {
                code: 1,
                stderr: render_policy_events(0, std::slice::from_ref(&bulk_event)),
            },
            measured_location_only()
        )
    );
    // With keep-going the finding is reported and the content policy still reads.
    assert_eq!(
        run(&["--cli-git-keep-going", "add", "."], sweeping_facts, &[]),
        (
            WrappedOutcome::Exit {
                code: 2,
                stderr: render_policy_events(0, &[bulk_event, unprepared_final_newline()]),
            },
            measured_location_and_candidates()
        )
    );
    // A measurement that could not be made lets the add through with one line saying so.
    let mut failing: ScriptedFacts = scripted_facts();
    failing.selection = Err(String::from("the listing failed"));
    assert_eq!(
        run(&["add", "--no-enforce-final-newline", "."], failing, &[]),
        (
            WrappedOutcome::Forward {
                arguments: os_arguments(&["add", "."]),
                stderr: String::from(
                    "monochromatic-git-policy-cli: could not check whether this git add stages the whole \
                     repository, so the command runs unchanged: the listing failed\n"
                ),
            },
            measured_location_only()
        )
    );
    // Escaping the only content policy that is on prepares nothing and lets the command through.
    assert_eq!(
        run(
            &["add", "--no-enforce-final-newline", "file"],
            scripted_facts(),
            &[]
        ),
        (forwards(&["add", "file"]), location_only())
    );
    // Outside a worktree there is nothing to stage, so Git answers for itself.
    assert_eq!(
        run(&["add", "file"], located(outside_worktree()), &[]),
        (forwards(&["add", "file"]), location_only())
    );
}

/// The repository's configuration decides which content policy answers for `git add`.
#[test]
fn configuration_selects_the_policies_of_a_guarded_command() {
    let root: PathBuf = configured(
        "wrapped-configured",
        r#"{ "policies": { "final-newline": "off" } }"#,
    );
    assert_eq!(
        run(&["add", "file"], at_root(root.as_path()), &[]),
        (forwards(&["add", "file"]), location_only())
    );
    assert_eq!(
        run(&["push", "origin"], at_root(root.as_path()), &[]),
        (forwards(&["push", "--atomic", "origin"]), location_only())
    );
    std::fs::write(
        root.join(CONFIG_FILE_NAME),
        r#"{ "policies": { "final-newline": "off", "mono/dependent-version-bump": "error" } }"#,
    )
    .expect("configuration");
    assert_eq!(
        run(&["add", "file"], at_root(root.as_path()), &[]),
        (forwards(&["add", "file"]), location_only())
    );
    // That policy has no manual-push trigger, so a push is not gated by it.
    assert_eq!(
        run(&["push", "origin"], at_root(root.as_path()), &[]),
        (forwards(&["push", "--atomic", "origin"]), location_only())
    );
    // A listed Markdown policy reads what the add stages, and gates a push.
    std::fs::write(
        root.join(CONFIG_FILE_NAME),
        r#"{ "policies": { "final-newline": "off", "markdown/autofix": "error" } }"#,
    )
    .expect("configuration");
    assert_eq!(
        run(&["add", "file"], at_root(root.as_path()), &[]),
        (
            WrappedOutcome::Exit {
                code: 2,
                stderr: render_policy_events(
                    0,
                    &[PolicyEvent::EngineFailure {
                        code: EngineFailureCode::ContentUnavailable,
                        hint: crate::running_every_check_in_order::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::policy_events_kinds::EngineFailureHint::OfCode,
                        message: String::from("the scripted facts prepare no candidates"),
                        trigger: Some(Trigger::PreForward),
                        policy: Some(PolicyId::MarkdownAutofix),
                        path: None,
                    }]
                ),
            },
            location_and_candidates()
        )
    );
    // The probe finds no updates in a fixture without a repository, so the push fails closed with exit 2.
    let (refused, _location) = run(&["push", "origin"], at_root(root.as_path()), &[]);
    assert!(
        matches!(
            refused,
            WrappedOutcome::Exit {
                code: 2,
                ..
            }
        ),
        "{refused:?}"
    );
    // A policy set to `warn` lets the command through and reports on standard error first.
    std::fs::write(
        root.join(CONFIG_FILE_NAME),
        r#"{ "policies": { "require-root": "warn", "final-newline": "off" } }"#,
    )
    .expect("configuration");
    let root_text: &str = root.to_str().expect("fixture path is UTF-8");
    assert_eq!(
        run(
            &["reset", "--soft", "HEAD"],
            located(main_worktree(root_text, "sub/")),
            &[]
        ),
        (
            WrappedOutcome::Forward {
                arguments: os_arguments(&["reset", "--soft", "HEAD"]),
                stderr: render_policy_events(
                    0,
                    &[
                        not_at_root(root_text, Severity::Warn),
                        PolicyEvent::WarnUnsafe {
                            trigger: Trigger::PreForward,
                            policy: PolicyId::RequireRoot,
                        },
                    ]
                ),
            },
            location_only()
        )
    );
    remove(root.as_path());
}

/// A real push is stopped at the manual-push gate;
///  a dry run and an ungated push are forwarded.
#[test]
fn a_real_push_must_clear_the_manual_push_gate() {
    // Scripted facts have no repository, so a real push's scope fails closed with exit 2 and is never forwarded.
    // Real pushes are exercised against real repositories in the manual-push integration tests.
    for values in [
        vec!["push"],
        vec!["push", "origin", "main"],
        vec!["push", "--", "--dry-run"],
    ] {
        let (outcome, _location) = run(values.as_slice(), scripted_facts(), &[]);
        assert!(
            matches!(
                outcome,
                WrappedOutcome::Exit {
                    code: 2,
                    ..
                }
            ),
            "{values:?}: {outcome:?}"
        );
    }
    assert_eq!(
        run(&["push", "--dry-run", "origin"], scripted_facts(), &[]),
        (
            forwards(&["push", "--atomic", "--dry-run", "origin"]),
            location_only()
        )
    );
    assert_eq!(
        run(&["push", "-n"], scripted_facts(), &[]),
        (forwards(&["push", "--atomic", "-n"]), location_only())
    );
    // Escaping the only manual-push policy that is on removes the gate.
    assert_eq!(
        run(
            &["push", "--no-enforce-final-newline", "origin"],
            scripted_facts(),
            &[]
        ),
        (forwards(&["push", "--atomic", "origin"]), location_only())
    );
    // An earlier rejection is reported instead of the gate.
    let (rejected, _asked) = run(&["push"], located(main_worktree("/r", "sub/")), &[]);
    assert_eq!(
        rejected,
        WrappedOutcome::Exit {
            code: 1,
            stderr: render_policy_events(0, &[not_at_root("/r", Severity::Error)]),
        }
    );
}

/// The worktree policies are wired to the measured location.
#[test]
fn worktree_policies_read_the_location() {
    let (rejected, asked) = run(&["reset", "--hard"], scripted_facts(), &[]);
    assert_eq!(asked, location_only());
    match rejected {
        WrappedOutcome::Exit {
            code,
            stderr,
        } => {
            assert_eq!(code, 1);
            assert!(
                stderr.contains("\"policyId\":\"linked-worktree-only\""),
                "{stderr}"
            );
        }
        WrappedOutcome::Forward {
            ..
        } => panic!("a hard reset in the main worktree is rejected"),
    }
    // A hard reset writes a tree, so a clean linked worktree asks which one before it is let through,
    //  and asks whether an entry Git did not put there stands at one of that tree's paths,
    //  and whether the index holds work its status cannot name (merge `04de0369a3`, 2026-12-04).
    assert_eq!(
        run(
            &["reset", "--hard"],
            located(linked_worktree("/r", "/w")),
            &[]
        ),
        (
            forwards(&["reset", "--hard"]),
            vec![
                String::from("location"),
                String::from("dirty:Tracked"),
                String::from("no-status-names"),
                String::from("ignored-and-tracked:HEAD"),
                String::from("untracked-at-the-tree:HEAD")
            ]
        )
    );
    assert_eq!(
        run(
            &["reset", "--no-enforce-worktree", "--hard"],
            scripted_facts(),
            &[]
        ),
        (forwards(&["reset", "--hard"]), location_only())
    );
    let mut guessed: ScriptedFacts = scripted_facts();
    guessed.remote_guess = Ok(true);
    let (created, created_asked) = run(&["switch", "topic"], guessed, &[]);
    assert_eq!(
        created_asked,
        vec![
            String::from("location"),
            String::from("dirty:Tracked"),
            String::from("remote-guess:topic")
        ]
    );
    match created {
        WrappedOutcome::Exit {
            code,
            stderr,
        } => {
            assert_eq!(code, 1);
            assert!(
                stderr.contains("\"policyId\":\"branch-worktree-only\""),
                "{stderr}"
            );
        }
        WrappedOutcome::Forward {
            ..
        } => panic!("a guessed branch creation is rejected"),
    }
}

/// Worktree creation,
/// aliases and the opt-out are all forwarded from every kind of location:
///  the linked-worktree copy settles them when Git runs,
/// not here.
#[test]
fn worktree_creation_and_aliases_are_forwarded_from_every_location() {
    let linked: RepositoryLocation = linked_worktree("/r", "/w");
    let bare: RepositoryLocation = RepositoryLocation {
        identity: WorktreeIdentity::BareRepository {
            common_dir: PathBuf::from("/b.git"),
            git_dir: PathBuf::from("/b.git"),
        },
        prefix: Vec::<u8>::new(),
        common_directory_outside_a_worktree: None,
    };
    for location in [linked, bare] {
        for values in [
            vec!["worktree", "add", "../topic"],
            vec!["st"],
            vec!["worktree", "list"],
        ] {
            assert_eq!(
                run(values.as_slice(), located(location.clone()), &[]),
                (forwards(values.as_slice()), location_only()),
                "{values:?}"
            );
        }
        assert_eq!(
            run(
                &["worktree", "add", "--no-worktree-copy", "../topic"],
                located(location.clone()),
                &[]
            ),
            (forwards(&["worktree", "add", "../topic"]), location_only())
        );
    }
    // In the main worktree the same commands are forwarded.
    for values in [vec!["worktree", "add", "../topic"], vec!["st"]] {
        assert_eq!(
            run(values.as_slice(), scripted_facts(), &[]),
            (forwards(values.as_slice()), location_only()),
            "{values:?}"
        );
    }
}

/// Findings of `git add` come from what it would stage:
///  a warning lets it through,
///  an
/// error stops it,
///  and the real index is left for Git to change.
#[test]
fn add_findings_come_from_what_the_add_would_stage() {
    let root: PathBuf = fixture("wrapped-add-content");
    let repo: PathBuf = repository(root.as_path(), "repo");
    std::fs::write(
        repo.join(CONFIG_FILE_NAME),
        "{ \"policies\": { \"mono/forbidden-root-context\": \"error\" } }\n",
    )
    .expect("configuration");
    std::fs::write(repo.join("a.txt"), b"no final newline").expect("file");
    std::fs::write(repo.join("CONTEXT.md"), b"context\n").expect("context");
    std::fs::create_dir(repo.join("nested")).expect("nested");
    std::fs::write(repo.join("nested/CONTEXT.md"), b"nested\n").expect("nested context");
    let index_before: Vec<u8> = std::fs::read(repo.join(".git/index")).expect("index");
    let mut facts: ScriptedFacts = at_root(repo.as_path());
    facts.candidates_repository = Some(repo.clone());
    let warning: PolicyEvent = PolicyEvent::Finding(FindingEvent {
        trigger: Trigger::PreForward,
        policy: PolicyId::FinalNewline,
        severity: Severity::Warn,
        code: "noncanonical-final-newline",
        message: String::from("Non-empty text file must end with exactly one LF byte."),
        path: Some(EventPath::from_git_bytes("a.txt".as_bytes())),
        location: None,
        fix_available: false,
        // What: an `add` puts bytes in the index that a plain commit corrects and a read-only selection records.
        // Why:  the hint of this finding says both, so the event carries that answer.
        commit_correction: Some(
            CommitCorrection::CorrectsWhatTheIndexHoldsUnlessTheSelectionIsReadOnly,
        ),
    });
    assert_eq!(
        run(&["add", "a.txt"], facts.clone(), &[]),
        (
            WrappedOutcome::Forward {
                arguments: os_arguments(&["add", "a.txt"]),
                stderr: render_policy_events(0, &[warning]),
            },
            location_and_candidates()
        )
    );
    let forbidden: PolicyEvent = PolicyEvent::Finding(FindingEvent {
        trigger: Trigger::PreForward,
        policy: PolicyId::ForbiddenRootContext,
        severity: Severity::Error,
        code: "root-context-forbidden",
        message: String::from("Root CONTEXT.md is forbidden; read source code directly."),
        path: Some(EventPath::from_git_bytes("CONTEXT.md".as_bytes())),
        location: None,
        fix_available: false,
        commit_correction: None,
    });
    assert_eq!(
        run(&["add", "--", "CONTEXT.md"], facts.clone(), &[]),
        (
            WrappedOutcome::Exit {
                code: 1,
                stderr: render_policy_events(0, &[forbidden]),
            },
            location_and_candidates()
        )
    );
    assert_eq!(
        run(&["add", "nested/CONTEXT.md"], facts, &[]),
        (
            forwards(&["add", "nested/CONTEXT.md"]),
            location_and_candidates()
        )
    );
    assert_eq!(
        std::fs::read(repo.join(".git/index")).expect("index"),
        index_before,
        "only Git, after the lifecycle, may change the index"
    );
    remove(root.as_path());
}

/// The clone a control files its request for.
fn a_clone_guid() -> DatasetGuid {
    return DatasetGuid::parse("1234567890123456789").expect("the control GUID is canonical");
}

/// The nonce the control's request was filed under.
fn a_request_nonce() -> RequestNonce {
    return RequestNonce::parse("0123456789abcdef".repeat(2).as_str())
        .expect("the control nonce is 32 hexadecimal digits");
}

/// One entry a wait leaves when the event it waited for was lost.
fn a_waiting_entry() -> RequestEntry {
    return RequestEntry {
        guid: a_clone_guid(),
        nonce: a_request_nonce(),
        operation: MountOperation::Mount,
        written_at: String::from("2026-11-28T02:30:00.000Z"),
        outcome: RequestOutcome::Waiting,
        dataset: String::from("zpcachyos/nosnap/clones/one"),
    };
}

/// The folder the check reads,
/// in a fixture repository's common directory,
/// written the way a wait writes its own entry.
fn plant_a_waiting_entry(common: &Path) -> UnansweredRequests {
    let requests: UnansweredRequests =
        UnansweredRequests::at(common.join(REQUESTS_FOLDER_NAME), this_account());
    let _planted: EntryName = requests
        .record_the_request(&a_waiting_entry())
        .expect("the control plants the entry a lost event leaves");
    return requests;
}

/// The facts of a command whose repository the wrapper has already been asked about.
/// Why:
///  The real provider reads the common directory from the layout it read,
///  and remembers a location it was asked for;
///  the scripted one answers `known_common_dir` only for a question it was asked,
///  so the control records the question rather than plant a value the shipped code never receives.
fn asked_where_the_repository_is(location: RepositoryLocation) -> ScriptedFacts {
    let mut facts: ScriptedFacts = located(location);
    facts.asked.push(String::from("location"));
    return facts;
}

/// What:
///  A command the wrapper forwards makes the repository's one check of the folder of unanswered
///  requests,
///  and a command the wrapper answers itself,
///  or one run where it cannot place the repository,
///  makes none.
/// Why:
///   The wiring is one call on the forwarded path,
///  and the check it makes leaves no trace when the folder is not there:
///  a control that only compared a command's ending would pass with the call taken out.
///  The count is the thread's,
///  so it is this command's and no other control's,
///  and the two arms that count nothing are what show the count is the check's.
#[test]
fn a_forwarded_command_checks_the_folder_of_unanswered_requests_once() {
    let root: PathBuf = fixture("wrapped-command-checks-the-requests-folder");
    let common: PathBuf = root.join(".git");
    std::fs::create_dir_all(common.as_path()).expect("the control makes the common directory");
    let placed: RepositoryLocation =
        main_worktree(root.to_str().expect("a fixture path is UTF-8"), "");
    let forwarded: &[&str] = &["rev-parse", "--is-inside-work-tree"];
    let before: usize = checks_this_thread_made();
    assert_eq!(
        run(
            forwarded,
            asked_where_the_repository_is(placed.clone()),
            &[]
        )
        .0,
        forwards(forwarded),
        "the check changes nothing a command forwards"
    );
    assert_eq!(
        checks_this_thread_made() - before,
        1,
        "a forwarded command in a repository makes exactly one check"
    );
    let before_answered: usize = checks_this_thread_made();
    let _answered: (WrappedOutcome, Vec<String>) = run(
        &["--version"],
        asked_where_the_repository_is(placed.clone()),
        &[],
    );
    assert_eq!(
        checks_this_thread_made() - before_answered,
        0,
        "a command the wrapper answers itself never reaches the forwarded path"
    );
    let before_placed_nowhere: usize = checks_this_thread_made();
    let _outside: (WrappedOutcome, Vec<String>) = run(forwarded, located(outside_worktree()), &[]);
    assert_eq!(
        checks_this_thread_made() - before_placed_nowhere,
        0,
        "a command the wrapper cannot place in a repository has no folder to check"
    );
    remove(root.as_path());
}

/// What:
///  A command whose output a program reads gets the same ending,
///  and says nothing,
///  whether the repository's folder of unanswered requests is absent,
///  holds an entry no receipt answered,
///  or cannot be read at all.
/// Why:
///   The record says every failure on this path is silent and changes no command's status,
///  and a machine-read command is the one whose bytes must not change.
///  The entry still stands afterwards,
///  because nothing but a receipt answers it,
///  which is what keeps the trigger for a lost event.
#[test]
fn a_command_a_program_reads_says_nothing_about_the_folder() {
    let root: PathBuf = fixture("wrapped-command-reads-by-a-program");
    let common: PathBuf = root.join(".git");
    std::fs::create_dir_all(common.as_path()).expect("the control makes the common directory");
    let placed: RepositoryLocation =
        main_worktree(root.to_str().expect("a fixture path is UTF-8"), "");
    let read_by_a_program: &[&str] = &["rev-parse", "--is-inside-work-tree"];
    assert!(
        is_machine_read(b"rev-parse", &os_arguments(read_by_a_program)),
        "the control's command is one whose output a program reads"
    );
    let without_a_folder: WrappedOutcome = run(
        read_by_a_program,
        asked_where_the_repository_is(placed.clone()),
        &[],
    )
    .0;
    assert_eq!(
        without_a_folder,
        forwards(read_by_a_program),
        "the command is forwarded as it was typed, with nothing before it"
    );
    let requests: UnansweredRequests = plant_a_waiting_entry(common.as_path());
    assert!(requests.stands(), "the control's entry stands");
    let with_an_entry: WrappedOutcome = run(
        read_by_a_program,
        asked_where_the_repository_is(placed.clone()),
        &[],
    )
    .0;
    assert_eq!(
        with_an_entry, without_a_folder,
        "an entry no receipt answered changes nothing the program reads"
    );
    assert_eq!(
        requests.the_entries().len(),
        1,
        "the command removed nothing: only a receipt answers an entry"
    );
    std::fs::set_permissions(requests.path(), std::fs::Permissions::from_mode(0o000))
        .expect("the control closes the folder");
    let closed: WrappedOutcome = run(
        read_by_a_program,
        asked_where_the_repository_is(placed.clone()),
        &[],
    )
    .0;
    std::fs::set_permissions(requests.path(), std::fs::Permissions::from_mode(0o700))
        .expect("the control opens the folder again");
    assert_eq!(
        closed, without_a_folder,
        "a folder the account cannot read changes nothing the program reads"
    );
    remove(root.as_path());
}
