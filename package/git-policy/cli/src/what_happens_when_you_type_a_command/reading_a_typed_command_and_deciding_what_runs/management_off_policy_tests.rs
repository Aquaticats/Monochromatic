//! What:
//!  Controls for `git monochromatic-git-policy-cli check|fix --policy <id>` when the selected policy is off,
//! warns or blocks.
//! Why:
//!  A direct run limited to a policy that does not run used to exit 0 with no output,
//! which a CI step cannot tell from a clean check.
//!  It now stops with exit status 2 and names the key that turns the policy on,
//! while a policy that runs reports its findings at its own severity.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(run(['check', '--all', '--policy', 'mono/catalog-specifiers'])).toMatchObject({ code: 2 });
//! ```
#![cfg(unix)]

use super::{
    exit,
    plan,
    plan_in,
    with_git,
};
use crate::your_settings_for_this_wrapper::the_settings_file_cli_git_config_jsonc::finding_and_reading_the_settings_file::CONFIG_FILE_NAME;
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::the_decision_one_command_ends_in::Action;
use crate::asking_the_commit_service_to_save_a_commit::choosing_which_git_each_start_runs::real_git::ResolutionInputs;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::control_words_for_the_wrapper::no_controls;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable;
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};

/// A stand-in `chromapm` that wants the manifest alone and answers with the finding chromapm itself recorded for it.
/// It repeats no rule of chromapm.
const RECORDED_CHROMAPM: &str = r#"#!/bin/sh
cat > /dev/null
case " $* " in
    *" --which "*) printf 'package.json\0' ;;
    *) cat "${0%/*}/findings" ;;
esac
"#;

/// What:
///  An environment whose search path names the stand-in `chromapm` first.
/// Why:
///  The policy asks the `chromapm` it finds,
///  so a control without one of its own would pass or fail by what the machine has installed.
fn environment_with_a_recorded_chromapm(root: &Path) -> Vec<(OsString, OsString)> {
    let bin: PathBuf = root.join("chromapm-bin");
    std::fs::create_dir_all(bin.as_path()).expect("stand-in folder");
    let recorded: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../chromapm/cli/tests/what_other_programs_read")
        .join("one-manifest-with-a-literal-version/findings");
    std::fs::copy(recorded.as_path(), bin.join("findings")).expect("the recorded finding");
    executable(bin.join("chromapm").as_path(), RECORDED_CHROMAPM.as_bytes());
    let path: OsString = OsString::from(format!("{}:/usr/bin:/bin", bin.display()));
    return vec![(OsString::from("PATH"), path)];
}

/// The `config-invalid` event a refusal prints,
/// for the sentence `message` (already JSON text).
fn refusal_event(message: &str) -> String {
    return format!(
        "{{\"schemaVersion\":1,\"sequence\":0,\"type\":\"engine-failure\",\"code\":\"config-invalid\",\"message\":\"{message}\",\"hint\":\"Hint: if you just edited monochromatic-git-policy-cli.config.jsonc, fix the key the message names or revert the edit; an unknown key, a wrong type or an unknown policy id fails before any policy runs.\"}}\n"
    );
}

/// The refusal sentence for an unlisted policy,
/// as JSON text;
/// `on` is the severity that turns it on.
fn unlisted_sentence(
    name: &str,
    on: &str,
) -> String {
    return format!(
        "Policy {name} is off, so --policy {name} would check nothing and exit clean: monochromatic-git-policy-cli.config.jsonc does not list \\\"{name}\\\", and an unlisted policy of this kind is off. To turn it on, set \\\"policies\\\": {{ \\\"{name}\\\": \\\"{on}\\\" }} in monochromatic-git-policy-cli.config.jsonc and run the command again."
    );
}

/// A repository holding one manifest with a literal version,
/// committed nowhere:
/// `check --all` selects the worktree.
fn violating_repository(
    root: &Path,
    configuration: Option<&str>,
) -> PathBuf {
    let repo: PathBuf = repository(root, "repo");
    std::fs::write(
        repo.join("package.json"),
        "{\"dependencies\": {\"zod\": \"^4.6.7\"}}\n",
    )
    .expect("manifest");
    if let Some(text) = configuration {
        std::fs::write(repo.join(CONFIG_FILE_NAME), text).expect("configuration");
    }
    return repo;
}

/// The code,
/// standard output and standard error of a management action.
fn parts(action: Action) -> (i32, String, String) {
    let Action::Exit {
        code,
        stdout,
        stderr,
    } = action
    else {
        panic!("a management command ends in an exit action");
    };
    return (code, stdout, stderr);
}

/// Every optional policy that the configuration does not list is refused,
/// with the severity that turns it on,
///  whether the policy is old or new,
/// for `check` and for `fix`,
/// and nothing else is printed.
#[test]
fn every_unlisted_optional_policy_is_refused_for_check_and_fix() {
    let root: PathBuf = fixture("off-policy-unlisted");
    let repo: PathBuf = violating_repository(root.as_path(), None);
    let inputs: ResolutionInputs = with_git(root.as_path());
    for (name, on) in [
        ("markdown/autofix", "warn"),
        ("mono/forbidden-root-context", "error"),
        ("mono/dependent-version-bump", "error"),
        ("mono/catalog-specifiers", "error"),
        ("security/forbidden-strings", "error"),
    ] {
        for command in ["check", "fix"] {
            assert_eq!(
                plan(
                    &[command, "--all", "--policy", name],
                    repo.as_path(),
                    &inputs
                ),
                exit(
                    2,
                    refusal_event(unlisted_sentence(name, on).as_str()).as_str(),
                    ""
                ),
                "{command} {name}"
            );
        }
    }
    remove(root.as_path());
}

/// A policy the file lists as `off` is refused with the listed value,
/// and a selection with one off policy among running ones is refused for the off one only.
#[test]
fn a_listed_off_policy_is_refused_and_a_running_one_is_not_named() {
    let root: PathBuf = fixture("off-policy-listed");
    let repo: PathBuf = violating_repository(
        root.as_path(),
        Some(
            r#"{ "policies": { "mono/catalog-specifiers": "off", "mono/forbidden-root-context": "error" } }"#,
        ),
    );
    let inputs: ResolutionInputs = with_git(root.as_path());
    let (code, stdout, stderr) = parts(plan(
        &[
            "check",
            "--all",
            "--policy",
            "mono/forbidden-root-context",
            "--policy",
            "mono/catalog-specifiers",
        ],
        repo.as_path(),
        &inputs,
    ));
    assert_eq!((code, stderr.as_str()), (2, ""));
    assert!(
        stdout.contains("Policy mono/catalog-specifiers is off,"),
        "{stdout}"
    );
    assert!(
        stdout.contains("sets policies.\\\"mono/catalog-specifiers\\\" to \\\"off\\\""),
        "{stdout}"
    );
    assert!(
        !stdout.contains("forbidden-root-context is off"),
        "{stdout}"
    );
    assert_eq!(stdout.matches('\n').count(), 1, "one event: {stdout}");
    remove(root.as_path());
}

/// At `warn` the policy runs:
/// its finding is reported at that severity,
/// with the unsafe-warn notice,
/// and the exit is 0.
///  At `error` the finding blocks with exit 1.
#[test]
fn a_selected_policy_that_runs_reports_at_its_own_severity() {
    let root: PathBuf = fixture("off-policy-runs");
    let repo: PathBuf = violating_repository(
        root.as_path(),
        Some(r#"{ "policies": { "mono/catalog-specifiers": "warn" } }"#),
    );
    let inputs: ResolutionInputs = with_git(root.as_path());
    let arguments: [&str; 4] = ["check", "--all", "--policy", "mono/catalog-specifiers"];
    let environment: Vec<(OsString, OsString)> =
        environment_with_a_recorded_chromapm(root.as_path());
    let (code, stdout, stderr) = parts(plan_in(
        &arguments,
        repo.as_path(),
        &no_controls(),
        environment.as_slice(),
        &inputs,
    ));
    assert_eq!((code, stderr.as_str()), (0, ""));
    let lines: Vec<&str> = stdout.lines().collect();
    assert_eq!(lines.len(), 2, "{stdout}");
    assert!(lines[0].contains("\"policyId\":\"mono/catalog-specifiers\",\"severity\":\"warn\",\"code\":\"mono/catalog-specifiers/disallowed-specifier\""), "{stdout}");
    assert!(
        lines[0].contains("\"path\":\"package.json\",\"fix\":\"none\""),
        "{stdout}"
    );
    assert!(
        lines[1].contains("\"type\":\"configuration-warning\""),
        "{stdout}"
    );
    assert!(lines[1].contains("\"code\":\"warn-unsafe\""), "{stdout}");
    std::fs::write(
        repo.join(CONFIG_FILE_NAME),
        r#"{ "policies": { "mono/catalog-specifiers": "error" } }"#,
    )
    .expect("error");
    let (blocked, error_stdout, error_stderr) = parts(plan_in(
        &arguments,
        repo.as_path(),
        &no_controls(),
        environment.as_slice(),
        &inputs,
    ));
    assert_eq!((blocked, error_stderr.as_str()), (1, ""));
    assert!(
        error_stdout.contains(
            "\"severity\":\"error\",\"code\":\"mono/catalog-specifiers/disallowed-specifier\""
        ),
        "{error_stdout}"
    );
    assert_eq!(error_stdout.matches('\n').count(), 1, "{error_stdout}");
    remove(root.as_path());
}

/// The policy is on,
/// but a direct fix does not run it (it proposes no correction),
/// so selecting it for a fix would check nothing and exit clean:
/// it is refused with the command that does run it,
/// at every severity that is on.
///  A selection mixing a running policy with a non-running one is refused for the non-running one only.
#[test]
fn a_selected_policy_that_does_not_run_for_the_command_is_refused() {
    let root: PathBuf = fixture("off-policy-not-run");
    let repo: PathBuf = violating_repository(
        root.as_path(),
        Some(r#"{ "policies": { "mono/catalog-specifiers": "error" } }"#),
    );
    let inputs: ResolutionInputs = with_git(root.as_path());
    let sentence: &str = "Policy mono/catalog-specifiers does not run for monochromatic-git-policy-cli fix, so --policy mono/catalog-specifiers would check nothing and exit clean. It runs for monochromatic-git-policy-cli check.";
    assert_eq!(
        plan(
            &["fix", "--all", "--policy", "mono/catalog-specifiers"],
            repo.as_path(),
            &inputs
        ),
        exit(2, refusal_event(sentence).as_str(), "")
    );
    let (code, stdout, stderr) = parts(plan(
        &[
            "fix",
            "--all",
            "--policy",
            "final-newline",
            "--policy",
            "mono/catalog-specifiers",
        ],
        repo.as_path(),
        &inputs,
    ));
    assert_eq!((code, stderr.as_str()), (2, ""));
    assert!(stdout.contains(sentence), "{stdout}");
    assert!(!stdout.contains("Policy final-newline"), "{stdout}");
    // A policy that runs for neither direct command is told to run the Git command it guards.
    let (guard_code, guard_stdout, _) = parts(plan(
        &["check", "--all", "--policy", "add-explicit"],
        repo.as_path(),
        &inputs,
    ));
    assert_eq!(guard_code, 2);
    assert!(
        guard_stdout.contains("only when the Git command it guards is forwarded"),
        "{guard_stdout}"
    );
    remove(root.as_path());
}

/// Without `--policy` nothing is refused:
/// a configuration that does not name the policy behaves as it did before the policy shipped,
/// even beside a manifest that would be a finding.
#[test]
fn an_unselected_off_policy_is_skipped_without_a_refusal() {
    let root: PathBuf = fixture("off-policy-skipped");
    let repo: PathBuf = violating_repository(
        root.as_path(),
        Some(r#"{ "policies": { "mono/forbidden-root-context": "error" } }"#),
    );
    let inputs: ResolutionInputs = with_git(root.as_path());
    let (code, stdout, stderr) = parts(plan(&["check", "--all"], repo.as_path(), &inputs));
    assert_eq!((code, stderr.as_str()), (0, ""));
    assert!(!stdout.contains("catalog-specifiers"), "{stdout}");
    remove(root.as_path());
}
