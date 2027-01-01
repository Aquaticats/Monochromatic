//! What:
//!  Decision controls for one wrapper invocation against real Git.
//! Why:
//!  Inspection commands must be forwarded without reading configuration,
//!  every other command must validate configuration and pass its policies or stop,
//!  and the management namespace must never reach Git.
//!  The invocations that stop before a Git is trusted are controlled in `entry_stop_tests.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(planInvocation(['-C', repo, 'status'], env, inputs)).toEqual({ kind: 'forward', realGit: '/usr/bin/git', ... });
//! ```
#![cfg(unix)]

/// Import the decision under test and shared fixtures.
use super::{
    MANAGEMENT_COMMAND,
    plan_invocation,
};
use crate::your_settings_for_this_wrapper::the_settings_file_cli_git_config_jsonc::checking_the_policies_section::known_policy_ids;
use crate::your_settings_for_this_wrapper::the_settings_file_cli_git_config_jsonc::finding_and_reading_the_settings_file::CONFIG_FILE_NAME;
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::an_engine_failure_exit_code::ENGINE_FAILURE_EXIT_CODE;
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::the_decision_one_command_ends_in::Action;
use crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::{
    FORWARD_TARGET_VARIABLE,
    NO_ANSWER_PROGRAM,
    never_prompt_overlay,
    ssh_no_answer_overlay,
};
use crate::extra_working_folders_for_one_project::reading_the_wrapper_words_out_of_one_invocation::management_arguments::MANAGEMENT_HELP;
use crate::asking_the_commit_service_to_save_a_commit::choosing_which_git_each_start_runs::real_git::{
    Platform,
    ResolutionInputs,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::REAL_GIT;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;

use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Inputs selecting the image's real Git,
///  with a fixture file standing in for this wrapper.
/// Why:
///  `pub(super)` lets the sibling stop controls in `entry_stop_tests.rs` reuse these helpers,
///  so every control plans from the same facts and none reads the runner's own process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function inputs(root: string): ResolutionInputs { /* ... */ }
/// ```
pub(crate) fn inputs(root: &Path) -> ResolutionInputs {
    let own: PathBuf = root.join("own-wrapper");
    executable(own.as_path(), b"\x7fELF fixture wrapper");
    return ResolutionInputs {
        platform: Platform::Unix,
        path: OsString::from("/usr/bin"),
        path_extensions: OsString::new(),
        current_directory: root.to_path_buf(),
        common_paths: Vec::<PathBuf>::new(),
        own_executable: own,
        record_folder: None,
    };
}

/// Build owned arguments from text.
pub(crate) fn text(values: &[&str]) -> Vec<OsString> {
    let mut result: Vec<OsString> = Vec::<OsString>::new();
    for value in values {
        result.push(OsString::from(value));
    }
    return result;
}

/// Build `-C <directory> <rest...>` as owned arguments.
fn in_directory(
    directory: &Path,
    rest: &[&str],
) -> Vec<OsString> {
    let mut result: Vec<OsString> =
        vec![OsString::from("-C"), directory.as_os_str().to_os_string()];
    result.extend(text(rest));
    return result;
}

/// The forward action for these fixtures:
///  real Git,
///  the lock-PID overlay and no warning.
/// Why:
///   Every routing control here,
///  in `entry_announced_tests.rs` and in `entry_stop_tests.rs`,
///  compares planning's answer against this.
///   Planning appends the no-prompt rule to every command's overlay,
/// with or without a terminal,
///  so this answer carries it too;
///  its variables and order are proven in `child_environment_tests.rs`.
pub(crate) fn forward(arguments: Vec<OsString>) -> Action {
    let mut overlay: Vec<(OsString, OsString)> = vec![
        (OsString::from("GIT_CONFIG_COUNT"), OsString::from("1")),
        (
            OsString::from("GIT_CONFIG_KEY_0"),
            OsString::from("core.lockfilePid"),
        ),
        (OsString::from("GIT_CONFIG_VALUE_0"), OsString::from("true")),
        (
            OsString::from(FORWARD_TARGET_VARIABLE),
            OsString::from(REAL_GIT),
        ),
    ];
    overlay.extend(never_prompt_overlay());
    overlay.extend(ssh_no_answer_overlay());
    return Action::Forward {
        real_git: PathBuf::from(REAL_GIT),
        arguments,
        overlay,
        stderr: String::new(),
    };
}

/// Return the stderr of a stop action with exit code 2 and empty stdout;
///  a forward fails the test.
pub(crate) fn stopped(action: Action) -> String {
    match action {
        Action::Exit {
            code,
            stdout,
            stderr,
        } => {
            assert_eq!(code, ENGINE_FAILURE_EXIT_CODE);
            assert_eq!(stdout, "", "wrapped commands report on standard error");
            return stderr;
        }
        Action::Forward {
            ..
        } => panic!("expected a stop action, got {action:?}"),
        Action::ForwardCoordinated {
            ..
        } => panic!("a coordinated forward is not expected in this control"),
        Action::ForwardSettled {
            ..
        } => panic!("a settled forward is not expected in this control"),
        Action::ForwardPush {
            ..
        } => panic!("a stacked push is not expected in this control"),
        Action::ForwardRemoval {
            ..
        } => {
            panic!("a removal is not expected in this control")
        }
        Action::ForwardAnnounced {
            ..
        } => panic!("an announced query is not expected in this control"),
        Action::ExitBytes {
            ..
        } => panic!("a report of pathnames is not expected in this control"),
    }
}

/// What:
///  Check that a planned `git add` in a repository is coordinated,
///  with the given arguments,
///  warnings,
///  real Git and lock-PID overlay,
///  and the default unproven-owner budget.
/// Why:
///   The identity and the lease are the repository's own,
///  so only the fixed fields are compared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(plan).toMatchObject({ kind: 'forward-coordinated', args, stderr, unprovenOwnerTimeoutMs: 1000 });
/// ```
fn assert_coordinated_add(
    action: Action,
    arguments: &[OsString],
    warnings: &str,
) {
    let Action::ForwardCoordinated {
        forward: planned,
        stderr,
    } = action
    else {
        panic!("an index writer is coordinated, got a different action");
    };
    assert_eq!(stderr, warnings);
    assert_eq!(planned.arguments.as_slice(), arguments);
    assert_eq!(planned.real_git, PathBuf::from(REAL_GIT));
    let Action::Forward {
        overlay: expected_overlay,
        ..
    } = forward(arguments.to_vec())
    else {
        panic!("the fixture is a plain forward");
    };
    assert_eq!(planned.overlay, expected_overlay);
}

/// The final-newline warning of `git add` about `file`.
const FILE_WARNING: &str = "{\"schemaVersion\":1,\"sequence\":0,\"type\":\"finding\",\"trigger\":\"pre-forward\",\"policyId\":\"final-newline\",\"severity\":\"warn\",\"code\":\"final-newline/noncanonical-final-newline\",\"message\":\"Non-empty text file must end with exactly one LF byte.\",\"hint\":\"Hint: to correct the ending now, run `git monochromatic-git-policy-cli fix -- <path>` and then stage the file with `git add -- <path>`, because an index that already holds these bytes keeps them until the file is staged once more; a commit that names the file, as in `git commit -- <path>`, also corrects the ending while this repository's settings keep `final-newline` on, but a commit whose selection is read-only (`-p`, `-i` or `--include`) records the bytes it takes exactly as they are.\",\"path\":\"file\",\"fix\":\"none\"}\n";

/// Native queries other than version and help (those are in `entry_announced_tests.rs`),
///  option errors and a bare `git` are forwarded exactly as written.
#[test]
fn invocations_git_answers_itself_are_forwarded_unchanged() {
    let root: PathBuf = fixture("entry-forward");
    let resolution: ResolutionInputs = inputs(root.as_path());
    for arguments in [
        vec!["--exec-path"],
        vec!["--html-path"],
        vec!["--no-such-global-option", "commit"],
        vec!["-C"],
        vec![],
        vec!["--no-pager"],
        // The namespace word after a query is an ordinary argument.
        vec!["--man-path", "monochromatic-git-policy-cli"],
    ] {
        assert_eq!(
            plan_invocation(text(arguments.as_slice()).as_slice(), &[], &resolution),
            forward(text(arguments.as_slice())),
            "{arguments:?}"
        );
    }
    remove(root.as_path());
}

/// What:
///  Every command the wrapper forwards plans its Git and `git-lfs` children with the no-prompt rule,
///  whether a person is at a terminal or not.
/// Why:
///  The owner's answer of 2026-11-19T16:58:00-05:00 is that no command the wrapper runs or forwards asks a person for a
///  username or a password,
/// terminal or not,
///  which supersedes the earlier rule that a typed command keeps Git's own prompting;
///  so all four variables are planned for every command and the controlling terminal decides nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(planInvocation(args, [], inputsAt(root, 'absent')).overlay).toContainEqual(['GIT_ASKPASS', '']);
/// expect(planInvocation(args, [], inputsAt(root, 'present')).overlay).toContainEqual(['GIT_ASKPASS', '']);
/// ```
#[test]
fn every_command_the_wrapper_forwards_never_prompts() {
    let root: PathBuf = fixture("entry-terminal");
    let Action::Forward {
        overlay: forwarded,
        ..
    } = forward(text(&["--html-path"]).as_slice().to_vec())
    else {
        panic!("the fixture is a plain forward");
    };
    for (name, wanted) in [
        ("GIT_ASKPASS", ""),
        ("GIT_TERMINAL_PROMPT", "0"),
        ("SSH_ASKPASS", NO_ANSWER_PROGRAM),
        ("SSH_ASKPASS_REQUIRE", "force"),
    ] {
        assert!(
            forwarded.iter().any(|(key, value)| {
                return key == name && value == wanted;
            }),
            "the forwarded overlay carries {name}={wanted}: {forwarded:?}"
        );
    }
    let resolution: ResolutionInputs = inputs(root.as_path());
    assert_eq!(
        plan_invocation(text(&["--html-path"]).as_slice(), &[], &resolution),
        Action::Forward {
            real_git: PathBuf::from(REAL_GIT),
            arguments: text(&["--html-path"]),
            overlay: forwarded,
            stderr: String::new(),
        }
    );
    remove(root.as_path());
}

/// Inspection commands are forwarded with their fixed transform,
///  and controls never reach Git.
#[test]
fn inspection_commands_are_forwarded_without_wrapper_controls() {
    let root: PathBuf = fixture("entry-inspection");
    let repo: PathBuf = repository(root.as_path(), "repo");
    std::fs::create_dir(repo.join("nested")).expect("nested directory");
    let resolution: ResolutionInputs = inputs(root.as_path());
    for (rest, forwarded) in [
        (
            vec!["status"],
            vec!["-c", "advice.statusHints=false", "status"],
        ),
        (vec!["log", "--oneline"], vec!["log", "--oneline"]),
        (vec!["branch", "--list"], vec!["branch", "--list"]),
        // The namespace word in any position but the subcommand is an ordinary argument.
        (
            vec!["log", "monochromatic-git-policy-cli"],
            vec!["log", "monochromatic-git-policy-cli"],
        ),
        (
            vec!["status", "--cli-git-keep-going", "--short"],
            vec!["-c", "advice.statusHints=false", "status", "--short"],
        ),
    ] {
        assert_eq!(
            plan_invocation(
                in_directory(repo.as_path(), rest.as_slice()).as_slice(),
                &[],
                &resolution
            ),
            forward(in_directory(repo.as_path(), forwarded.as_slice())),
            "{rest:?}"
        );
    }
    // A control written before the subcommand is removed there too.
    let mut leading: Vec<OsString> = text(&["--cli-git-keep-going"]);
    leading.extend(in_directory(repo.as_path(), &["log"]));
    assert_eq!(
        plan_invocation(leading.as_slice(), &[], &resolution),
        forward(in_directory(repo.as_path(), &["log"]))
    );
    // Below the top level require-root stops the same command, with or without the control.
    for prefix in [vec![], vec!["--cli-git-keep-going"]] {
        let mut arguments: Vec<OsString> = text(prefix.as_slice());
        arguments.extend(in_directory(repo.join("nested").as_path(), &["status"]));
        match plan_invocation(arguments.as_slice(), &[], &resolution) {
            Action::Exit {
                code,
                stdout,
                stderr,
            } => {
                assert_eq!(code, 1, "{prefix:?}");
                assert_eq!(stdout, "", "{prefix:?}");
                assert!(
                    stderr.starts_with(
                        "{\"schemaVersion\":1,\"sequence\":0,\"type\":\"finding\",\"trigger\":\"pre-forward\",\"policyId\":\"require-root\",\"severity\":\"error\",\"code\":\"require-root/not-at-root\","
                    ),
                    "{prefix:?}: {stderr}"
                );
                assert_eq!(stderr.matches('\n').count(), 1, "{prefix:?}: {stderr}");
            }
            Action::Forward {
                ..
            } => {
                panic!("{prefix:?}: a command below the top level is stopped")
            }
            Action::ForwardCoordinated {
                ..
            } => panic!("a coordinated forward is not expected in this control"),
            Action::ForwardSettled {
                ..
            } => panic!("a settled forward is not expected in this control"),
            Action::ForwardPush {
                ..
            } => panic!("a stacked push is not expected in this control"),
            Action::ForwardRemoval {
                ..
            } => {
                panic!("a removal is not expected in this control")
            }
            Action::ForwardAnnounced {
                ..
            } => panic!("an announced query is not expected in this control"),
            Action::ExitBytes {
                ..
            } => panic!("a report of pathnames is not expected in this control"),
        }
    }
    remove(root.as_path());
}

/// `git monochromatic-git-policy-cli ...` is answered by the wrapper,
///  also behind global options,
///  and never forwarded.
#[test]
fn management_namespace_is_answered_by_the_wrapper() {
    let root: PathBuf = fixture("entry-management");
    let mut resolution: ResolutionInputs = inputs(root.as_path());
    // No Git on PATH: help must not need it.
    resolution.path = OsString::from("nothing-here");
    assert_eq!(MANAGEMENT_COMMAND, "monochromatic-git-policy-cli");
    for arguments in [
        vec!["monochromatic-git-policy-cli", "--help"],
        vec![
            "-C",
            "/somewhere",
            "-c",
            "a.b=c",
            "monochromatic-git-policy-cli",
            "-h",
        ],
        vec!["--no-pager", "monochromatic-git-policy-cli", "--help"],
        // A wrapper control before the namespace word does not hide it.
        vec![
            "--cli-git-keep-going",
            "monochromatic-git-policy-cli",
            "--help",
        ],
        vec![
            "-C",
            "/somewhere",
            "--no-enforce-require-root",
            "monochromatic-git-policy-cli",
            "-h",
        ],
    ] {
        assert_eq!(
            plan_invocation(text(arguments.as_slice()).as_slice(), &[], &resolution),
            Action::Exit {
                code: 0,
                stdout: String::from(MANAGEMENT_HELP),
                stderr: String::new(),
            },
            "{arguments:?}"
        );
    }
    // A control after the namespace word is not part of the management grammar.
    match plan_invocation(
        text(&[
            "monochromatic-git-policy-cli",
            "--cli-git-keep-going",
            "check",
            "--all",
        ])
        .as_slice(),
        &[],
        &resolution,
    ) {
        Action::Exit {
            code,
            stdout,
            ..
        } => {
            assert_eq!(code, 2);
            assert_eq!(stdout, "");
        }
        Action::ExitBytes {
            ..
        } => panic!("a report of pathnames is not expected in this control"),
        Action::Forward {
            ..
        } => panic!("the management namespace is never forwarded"),
        Action::ForwardCoordinated {
            ..
        } => panic!("a coordinated forward is not expected in this control"),
        Action::ForwardSettled {
            ..
        } => panic!("a settled forward is not expected in this control"),
        Action::ForwardPush {
            ..
        } => panic!("a stacked push is not expected in this control"),
        Action::ForwardRemoval {
            ..
        } => {
            panic!("a removal is not expected in this control")
        }
        Action::ForwardAnnounced {
            ..
        } => panic!("an announced query is not expected in this control"),
    }
    // The global prefix reaches the direct command: it selects the repository whose file is read.
    resolution.path = OsString::from("/usr/bin");
    let repo: PathBuf = repository(root.as_path(), "repo");
    std::fs::write(repo.join(CONFIG_FILE_NAME), r#"{ "unknown": 1 }"#).expect("invalid config");
    match plan_invocation(
        in_directory(
            repo.as_path(),
            &["monochromatic-git-policy-cli", "check", "--all"],
        )
        .as_slice(),
        &[],
        &resolution,
    ) {
        Action::Exit {
            code,
            stdout,
            stderr,
        } => {
            assert_eq!(code, 2);
            assert!(stdout.contains("\"code\":\"config-invalid\""), "{stdout}");
            assert!(
                stdout.contains("Unknown configuration key: unknown."),
                "{stdout}"
            );
            assert_eq!(stderr, "");
        }
        Action::Forward {
            ..
        } => panic!("the management namespace is never forwarded"),
        Action::ForwardCoordinated {
            ..
        } => panic!("a coordinated forward is not expected in this control"),
        Action::ForwardSettled {
            ..
        } => panic!("a settled forward is not expected in this control"),
        Action::ForwardPush {
            ..
        } => panic!("a stacked push is not expected in this control"),
        Action::ForwardRemoval {
            ..
        } => {
            panic!("a removal is not expected in this control")
        }
        Action::ForwardAnnounced {
            ..
        } => panic!("an announced query is not expected in this control"),
        Action::ExitBytes {
            ..
        } => panic!("a report of pathnames is not expected in this control"),
    }
    remove(root.as_path());
}

/// An inspection command never reads repository configuration,
///  even when it is invalid.
#[test]
fn inspection_commands_do_not_load_configuration() {
    let root: PathBuf = fixture("entry-skip-config");
    let repo: PathBuf = repository(root.as_path(), "repo");
    std::fs::write(repo.join(CONFIG_FILE_NAME), "not jsonc at all").expect("invalid config");
    std::fs::write(repo.join("cli-git.config.ts"), "throw 1;").expect("legacy config");
    let resolution: ResolutionInputs = inputs(root.as_path());
    assert_eq!(
        plan_invocation(
            in_directory(repo.as_path(), &["log"]).as_slice(),
            &[],
            &resolution
        ),
        forward(in_directory(repo.as_path(), &["log"]))
    );
    // The same repository stops a configuration-requiring command on that invalid file.
    let message: String = stopped(plan_invocation(
        in_directory(repo.as_path(), &["add", "file"]).as_slice(),
        &[],
        &resolution,
    ));
    assert!(message.contains("JSONC syntax error"), "{message}");
    remove(root.as_path());
}

/// A configuration-requiring command validates configuration,
///  then runs its policies.
#[test]
fn policy_commands_validate_configuration_then_run_policies() {
    let root: PathBuf = fixture("entry-required");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let resolution: ResolutionInputs = inputs(root.as_path());
    let arguments: Vec<OsString> = in_directory(repo.as_path(), &["add", "file"]);
    let source: PathBuf = repo.join(CONFIG_FILE_NAME);
    let legacy: PathBuf = repo.join("cli-git.config.ts");
    std::fs::write(repo.join("file"), b"no final newline").expect("file");
    // No configuration file: the defaults apply, and the built-in content policy reads
    // what the add would stage and warns before Git runs.
    assert_coordinated_add(
        plan_invocation(arguments.as_slice(), &[], &resolution),
        arguments.as_slice(),
        FILE_WARNING,
    );
    // A valid file is accepted and its settings are used.
    std::fs::write(&source, r#"{ "policies": { "final-newline": "off" } }"#).expect("valid config");
    assert_coordinated_add(
        plan_invocation(arguments.as_slice(), &[], &resolution),
        arguments.as_slice(),
        "",
    );
    // A legacy file beside it is not mentioned by an ordinary command: only
    // `git monochromatic-git-policy-cli check` reports it.
    std::fs::write(&legacy, "export default {};").expect("legacy config");
    assert_coordinated_add(
        plan_invocation(arguments.as_slice(), &[], &resolution),
        arguments.as_slice(),
        "",
    );
    // An invalid key is exactly one config-invalid event and no refusal notice.
    // The names come from the function the message is made with;
    // `unknown_policy_ids_are_rejected_with_the_shipped_list` spells them out.
    let known: String = known_policy_ids();
    std::fs::write(&source, r#"{ "policies": { "unknown": "off" } }"#).expect("invalid config");
    assert_eq!(
        stopped(plan_invocation(arguments.as_slice(), &[], &resolution)),
        format!(
            "{{\"schemaVersion\":1,\"sequence\":0,\"type\":\"engine-failure\",\"code\":\"config-invalid\",\"message\":\"{}: Unknown policy ID: unknown. Shipped policies: {known}.\",\"hint\":\"Hint: if you just edited monochromatic-git-policy-cli.config.jsonc, fix the key the message names or revert the edit; an unknown key, a wrong type or an unknown policy id fails before any policy runs.\"}}\n",
            source.display()
        )
    );
    // A legacy file alone demands migration, as a config-invalid event.
    std::fs::remove_file(&source).expect("remove JSONC");
    let migration: String = stopped(plan_invocation(arguments.as_slice(), &[], &resolution));
    assert!(
        migration.starts_with(
            format!(
                "{{\"schemaVersion\":1,\"sequence\":0,\"type\":\"engine-failure\",\"code\":\"config-invalid\",\"message\":\"Legacy configuration {} is not executed or read by the native monochromatic-git-policy-cli.",
                legacy.display()
            )
            .as_str()
        ),
        "{migration}"
    );
    assert!(migration.ends_with("\"}\n"), "{migration}");
    assert_eq!(migration.matches('\n').count(), 1);
    remove(root.as_path());
}

/// Outside a worktree there is no configuration file:
///  the defaults apply and Git answers.
#[test]
fn policy_commands_outside_a_worktree_use_defaults() {
    let root: PathBuf = fixture("entry-outside");
    let resolution: ResolutionInputs = inputs(root.as_path());
    let plain: PathBuf = root.join("plain");
    std::fs::create_dir(&plain).expect("plain directory");
    // An invalid file outside any repository is never read.
    std::fs::write(plain.join(CONFIG_FILE_NAME), "invalid").expect("stray file");
    for rest in [vec!["init"], vec!["add", "file"]] {
        assert_eq!(
            plan_invocation(
                in_directory(plain.as_path(), rest.as_slice()).as_slice(),
                &[],
                &resolution,
            ),
            forward(in_directory(plain.as_path(), rest.as_slice())),
            "{rest:?}"
        );
    }
    // A commit outside a repository ends on Git's own refusal to find one, with Git's status for it, and creates nothing.
    match plan_invocation(
        in_directory(plain.as_path(), &["commit", "-m", "x"]).as_slice(),
        &[],
        &resolution,
    ) {
        Action::Exit {
            code,
            ..
        } => assert_eq!(code, 128),
        other => panic!("expected the commit to end, got {other:?}"),
    }
    assert!(!plain.join(".git").exists());
    remove(root.as_path());
}

/// A repository whose configuration names the rules file,
/// with a linked worktree `linked`.
fn repository_with_rules_file(root: &Path) -> (PathBuf, PathBuf) {
    let repo: PathBuf = repository(root, "repo");
    std::fs::write(
        repo.join(CONFIG_FILE_NAME),
        "{ \"policies\": { \"security/forbidden-strings\": [\"error\", { \"rulesFile\": \".cache/forbidden-strings.rules.txt\" }] } }\n",
    )
    .expect("configuration");
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git(
        repo.as_path(),
        &["add", "--", CONFIG_FILE_NAME],
    );
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git(
        repo.as_path(),
        &["commit", "--quiet", "--message=configure"],
    );
    let linked: PathBuf = root.join("linked");
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git(
        repo.as_path(),
        &["worktree", "add", "--quiet", "-b", "topic", "../linked"],
    );
    return (repo, linked);
}

/// The settled-forward facts of a plan,
/// or a failure naming the action that was planned instead.
fn settled_facts(action: Action) -> crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_command_facts::CopyFacts{
    match action {
        Action::ForwardSettled {
            copy: Some(copy),
            ..
        } => return *copy,
        other => panic!("expected a settled forward, got {other:?}"),
    }
}

/// From a linked worktree every forwarded command is settled by the copy:
///  a worktree creation (also through an alias) creates,
/// anything else only recovers.
#[test]
fn commands_in_a_linked_worktree_are_settled_by_the_copy() {
    let root: PathBuf = fixture("entry-settled-linked");
    let (_repo, linked): (PathBuf, PathBuf) = repository_with_rules_file(root.as_path());
    let resolution: ResolutionInputs = inputs(root.as_path());
    for (rest, creates) in [
        (
            vec!["worktree", "add", "--quiet", "-b", "second", "../second"],
            true,
        ),
        (
            vec![
                "-c",
                "alias.wta=worktree add",
                "wta",
                "-b",
                "second",
                "../second",
            ],
            true,
        ),
        (vec!["worktree", "move", "../second", "../third"], false),
        (vec!["worktree", "list"], false),
        (vec!["log", "--oneline"], false),
    ] {
        let facts = settled_facts(plan_invocation(
            in_directory(linked.as_path(), rest.as_slice()).as_slice(),
            &[],
            &resolution,
        ));
        assert_eq!(facts.creates, creates, "{rest:?}");
        // The destination is read for a creation, whatever the form of the add, and is absent for every other command.
        assert_eq!(facts.destination.is_some(), creates, "{rest:?}");
        assert!(matches!(
            facts.identity,
            crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::WorktreeIdentity::LinkedWorktree { .. }
        ));
    }
    remove(root.as_path());
}

/// The opt-out,
/// and Git's help and version forms,
/// keep the plain forward even from a linked worktree.
#[test]
fn the_opt_out_and_short_circuit_forms_are_not_settled() {
    let root: PathBuf = fixture("entry-settled-opt-out");
    let (_repo, linked): (PathBuf, PathBuf) = repository_with_rules_file(root.as_path());
    let resolution: ResolutionInputs = inputs(root.as_path());
    assert_eq!(
        plan_invocation(
            in_directory(
                linked.as_path(),
                &[
                    "worktree",
                    "add",
                    "--no-worktree-copy",
                    "--quiet",
                    "-b",
                    "second",
                    "../second"
                ]
            )
            .as_slice(),
            &[],
            &resolution
        ),
        forward(in_directory(
            linked.as_path(),
            &["worktree", "add", "--quiet", "-b", "second", "../second"]
        ))
    );
    // Commands that need no repository are never asked about their location.
    for rest in [
        vec!["version"],
        vec!["help", "worktree"],
        vec!["config", "--global", "--list"],
    ] {
        assert_eq!(
            plan_invocation(
                in_directory(linked.as_path(), rest.as_slice()).as_slice(),
                &[],
                &resolution
            ),
            forward(in_directory(linked.as_path(), rest.as_slice())),
            "{rest:?}"
        );
    }
    assert_eq!(
        plan_invocation(
            in_directory(linked.as_path(), &["--exec-path"]).as_slice(),
            &[],
            &resolution
        ),
        forward(in_directory(linked.as_path(), &["--exec-path"]))
    );
    remove(root.as_path());
}

/// From the main checkout,
/// only a worktree creation is settled,
/// whatever the configuration names;
/// a move is forwarded.
#[test]
fn the_main_checkout_is_settled_only_for_a_creation() {
    let root: PathBuf = fixture("entry-settled-main");
    let (repo, _linked): (PathBuf, PathBuf) = repository_with_rules_file(root.as_path());
    let resolution: ResolutionInputs = inputs(root.as_path());
    for rest in [
        vec!["worktree", "add", "--quiet", "-b", "second", "../second"],
        vec![
            "-c",
            "alias.wta=worktree add",
            "wta",
            "-b",
            "second",
            "../second",
        ],
    ] {
        let facts = settled_facts(plan_invocation(
            in_directory(repo.as_path(), rest.as_slice()).as_slice(),
            &[],
            &resolution,
        ));
        assert!(facts.creates, "{rest:?}");
    }
    // Commands that create nothing keep their plain forward from the main checkout.
    for rest in [
        vec!["worktree", "list"],
        vec!["worktree", "move", "../linked", "../moved"],
        vec!["status"],
        vec!["log", "--oneline"],
    ] {
        assert!(
            matches!(
                plan_invocation(
                    in_directory(repo.as_path(), rest.as_slice()).as_slice(),
                    &[],
                    &resolution
                ),
                Action::Forward { .. }
            ),
            "{rest:?}"
        );
    }
    remove(root.as_path());
}

/// What:
///  From the main checkout,
///  a `git worktree remove` that names a worktree is settled in every spelling,
///  because the refusal of a bound slot reads the command whatever its options;
///  a command that names no one worktree keeps its plain forward.
/// Why:
///  Git's own lock hint steers a person to the double force,
///  and the plain form's plan alone would leave every other spelling to Git.
#[test]
fn a_removal_that_names_a_worktree_is_settled_in_every_spelling() {
    let root: PathBuf = fixture("entry-settled-removal");
    let (repo, _linked): (PathBuf, PathBuf) = repository_with_rules_file(root.as_path());
    let resolution: ResolutionInputs = inputs(root.as_path());
    for rest in [
        vec!["worktree", "remove", "../linked"],
        vec!["worktree", "remove", "-f", "-f", "../linked"],
        vec!["worktree", "remove", "--force", "--force", "../linked"],
    ] {
        let facts = settled_facts(plan_invocation(
            in_directory(repo.as_path(), rest.as_slice()).as_slice(),
            &[],
            &resolution,
        ));
        assert!(
            facts.removal_target.is_some(),
            "the refusal reads the worktree this removal names: {rest:?}"
        );
        assert_eq!(
            facts.remove_plan.is_some(),
            rest.len() == 3,
            "only the plain form is served by a subvolume destroy: {rest:?}"
        );
    }
    for rest in [vec!["worktree", "remove"], vec!["worktree", "remove", "-f"]] {
        assert!(
            matches!(
                plan_invocation(
                    in_directory(repo.as_path(), rest.as_slice()).as_slice(),
                    &[],
                    &resolution
                ),
                Action::Forward { .. }
            ),
            "a removal that names no worktree keeps its plain forward: {rest:?}"
        );
    }
    remove(root.as_path());
}

/// A main checkout whose configuration names no rules file is settled for a creation too,
/// because its ignored state is copied whole under the main-checkout rule and needs no configuration;
/// the ladder's plan rides along for a form it serves.
#[test]
fn a_main_checkout_without_a_rules_file_is_settled_for_a_creation() {
    let root: PathBuf = fixture("entry-settled-main-unconfigured");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let resolution: ResolutionInputs = inputs(root.as_path());
    let unserved: Vec<&str> = vec![
        "worktree",
        "add",
        "--no-checkout",
        "--quiet",
        "-b",
        "second",
        "../second",
    ];
    let facts = settled_facts(plan_invocation(
        in_directory(repo.as_path(), unserved.as_slice()).as_slice(),
        &[],
        &resolution,
    ));
    assert!(facts.creates);
    assert!(
        facts.add_plan.is_none(),
        "the ladder does not serve an add that checks out no file"
    );
    let served: Vec<&str> = vec!["worktree", "add", "--quiet", "-b", "second", "../second"];
    let served_facts = settled_facts(plan_invocation(
        in_directory(repo.as_path(), served.as_slice()).as_slice(),
        &[],
        &resolution,
    ));
    assert!(served_facts.creates);
    assert!(matches!(
        served_facts.identity,
        crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::WorktreeIdentity::MainWorktree { .. }
    ));
    let plan = served_facts.add_plan.expect("the ladder serves this form");
    assert_eq!(
        plan.destination,
        std::fs::canonicalize(root.as_path())
            .expect("canonical")
            .join("second")
    );
    remove(root.as_path());
}

/// An index writer in a linked worktree is coordinated and also carries the copy,
///  while the same writer in the main checkout carries none.
#[test]
fn an_index_writer_carries_the_copy_only_from_a_linked_worktree() {
    let root: PathBuf = fixture("entry-coordinated-copy");
    let (repo, linked): (PathBuf, PathBuf) = repository_with_rules_file(root.as_path());
    let resolution: ResolutionInputs = inputs(root.as_path());
    for directory in [linked.as_path(), repo.as_path()] {
        std::fs::write(directory.join("file"), b"content\n").expect("file");
        std::fs::create_dir_all(directory.join(".cache")).expect("cache directory");
        std::fs::write(
            directory.join(".cache/forbidden-strings.rules.txt"),
            b"UNMATCHED_RULE_TEXT\n",
        )
        .expect("rules file the scanner needs");
    }
    for (directory, carries) in [(linked.as_path(), true), (repo.as_path(), false)] {
        match plan_invocation(
            in_directory(directory, &["add", "--", "file"]).as_slice(),
            &[],
            &resolution,
        ) {
            Action::ForwardCoordinated {
                forward: planned,
                ..
            } => {
                assert_eq!(planned.copy.is_some(), carries, "{directory:?}");
            }
            other => panic!("expected a coordinated forward, got {other:?}"),
        }
    }
    remove(root.as_path());
}
