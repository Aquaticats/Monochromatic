//! What:
//!  Executable caller controls for backend and step refusals,
//!  environment backend fallback and the all-run destruction line.
//! Why:
//!  Those refusals,
//!  defaults and two-line failure order are user-facing CLI terms.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(run.stderr).toContain('Error: no backend named');
//! ```

use crate::guest_snapshot_schedule_support as support;
/// Import the CLI caller helpers.
/// What:
///     `run_cli_binary` runs the built executable,
///     `cli_case` creates a disposable stand-in layout,
///     `answer_list` and `answers_of` script answers,
///     `logs_of` names the log folder,
///     and `assert_no_logs` checks a refusal created nothing;
///     the sibling records module compares calls.
/// Why:
///     These tests drive the real binary with inert stand-ins.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // spawn the driver with the stand-in PATH
/// ```
use support::cli_runner::{
    CliOutcome,
    answer_list,
    answers_of,
    assert_no_logs,
    cli_case,
    logs_of,
    run_cli_binary,
};
/// Import JSON value for call comparisons.
/// What:
///     `Value` builds the expected argument array;
///     the sibling `Map` would need conversion at the assertion.
/// Why:
///     The fallback test checks the exact listing arguments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(calls[0].args).toEqual(['--backend', 'beam', 'list']);
/// ```
use serde_json::Value;

/// What:
///  Check missing backend,
///  unknown step,
///  environment backend fallback and two-line all failure through the real
///  executable.
/// Why:
///  Those refusals and defaults are user-facing CLI terms.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(run.stderr).toContain('Error: no backend named');
/// ```
#[test]
fn cli_reports_backend_and_step_refusals_and_environment_fallback() {
    // What: `missing_case` runs create with no backend word anywhere.
    // Why: The driver refuses before creating a log folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // spawn(driver, ['create', '--name', 'g1', '--log-dir', logs]);
    // ```
    let missing_case: tempfile::TempDir =
        cli_case("guest-snapshot-cli-missing-backend-", answers_of(vec![]));
    let missing_logs: String = logs_of(missing_case.path());
    let missing_argv: Vec<String> = vec![
        String::from("create"),
        String::from("--name"),
        String::from("g1"),
        String::from("--log-dir"),
        missing_logs,
    ];
    let missing_outcome: CliOutcome =
        run_cli_binary(missing_case.path(), missing_argv.as_slice(), None);
    assert_eq!(missing_outcome.status, 1);
    assert_eq!(
        missing_outcome.stderr,
        "Error: no backend named: a guest driver drives libvirt, beam, ovh, gcloud, local-beam-gcloud, and MVM_BACKEND or --backend must name one of those\n"
    );
    assert_no_logs(missing_case.path());
    // What: `unknown_case` runs an unknown step with a valid backend.
    // Why: Step validation also refuses before creating a log folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // spawn(driver, ['frobnicate', '--backend', 'libvirt', '--log-dir', logs]);
    // ```
    let unknown_case: tempfile::TempDir =
        cli_case("guest-snapshot-cli-unknown-step-", answers_of(vec![]));
    let unknown_logs: String = logs_of(unknown_case.path());
    let unknown_argv: Vec<String> = vec![
        String::from("frobnicate"),
        String::from("--backend"),
        String::from("libvirt"),
        String::from("--log-dir"),
        unknown_logs,
    ];
    let unknown_outcome: CliOutcome =
        run_cli_binary(unknown_case.path(), unknown_argv.as_slice(), None);
    assert_eq!(unknown_outcome.status, 1);
    assert_eq!(
        unknown_outcome.stderr,
        "GuestDriverError: unknown step 'frobnicate'; use create, prepare, build, arm, destroy, all\n"
    );
    assert_no_logs(unknown_case.path());
    // What: `fallback_case` names the backend through `MVM_BACKEND`.
    // Why: With no flag the environment word selects the backend.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // spawn(driver, ['create', '--name', 'g1', '--log-dir', logs], { env: { MVM_BACKEND: 'beam' } });
    // ```
    let fallback_answers: Value = answers_of(vec![
        ("mvm", answer_list(0, Some(""), None)),
        ("node", answer_list(0, None, None)),
    ]);
    let fallback_case: tempfile::TempDir =
        cli_case("guest-snapshot-cli-env-backend-", fallback_answers);
    let fallback_logs: String = logs_of(fallback_case.path());
    let fallback_argv: Vec<String> = vec![
        String::from("create"),
        String::from("--name"),
        String::from("g1"),
        String::from("--log-dir"),
        fallback_logs,
    ];
    let fallback_outcome: CliOutcome =
        run_cli_binary(fallback_case.path(), fallback_argv.as_slice(), Some("beam"));
    assert_eq!(fallback_outcome.status, 0);
    assert_eq!(fallback_outcome.stdout, "");
    assert_eq!(fallback_outcome.stderr, "");
    let fallback_calls: Value = support::records::read_calls(fallback_case.path(), "");
    let fallback_array: &Vec<Value> = fallback_calls.as_array().expect("calls array");
    assert_eq!(fallback_array[0]["program"], "mvm");
    assert_eq!(
        fallback_array[0]["args"],
        Value::Array(vec![
            Value::String(String::from("--backend")),
            Value::String(String::from("beam")),
            Value::String(String::from("list")),
        ])
    );
    // What: `all_case` lets `all` fail at creation because the name is listed.
    // Why: The lifecycle prints its no-destroy line before the refusal line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // spawn(driver, ['all', '--backend', 'libvirt', '--name', 'g1', '--log-dir', logs]);
    // ```
    let all_answers: Value =
        answers_of(vec![("mvm", answer_list(0, Some("g1   active\n"), None))]);
    let all_case: tempfile::TempDir = cli_case("guest-snapshot-cli-all-listed-", all_answers);
    let all_logs: String = logs_of(all_case.path());
    let all_argv: Vec<String> = vec![
        String::from("all"),
        String::from("--backend"),
        String::from("libvirt"),
        String::from("--name"),
        String::from("g1"),
        String::from("--log-dir"),
        all_logs,
    ];
    let all_outcome: CliOutcome = run_cli_binary(all_case.path(), all_argv.as_slice(), None);
    assert_eq!(all_outcome.status, 1);
    assert_eq!(all_outcome.stdout, "");
    assert_eq!(
        all_outcome.stderr,
        "git-policy sanoid-coverage guest: no guest was destroyed, because this run did not create 'g1'\nGuestDriverError: a guest named g1 is already listed; name another with --name\n"
    );
    let all_calls: Value = support::records::read_calls(all_case.path(), "");
    assert_eq!(all_calls.as_array().expect("calls array").len(), 1);
}

/// What:
///  A driver command that names an unknown step and no backend refuses the run.
/// Why:
///  The missing backend must be reported before the unknown step,
///  so a caller learns how to name a backend rather than which steps exist.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// spawnSync(node, ['e2e/sanoid-coverage-guest.ts', 'no-such-step']);
/// ```
#[test]
fn cli_refuses_unknown_step_without_a_backend_with_the_missing_backend_message() {
    let scratch: tempfile::TempDir = cli_case(
        "guest-snapshot-cli-no-backend-unknown-step-",
        answers_of(vec![]),
    );
    let logs: String = logs_of(scratch.path());
    let argv: Vec<String> = vec![
        String::from("no-such-step"),
        String::from("--log-dir"),
        logs,
    ];
    let outcome: CliOutcome = run_cli_binary(scratch.path(), argv.as_slice(), None);
    assert_eq!(outcome.status, 1, "missing backend exit status");
    assert_eq!(outcome.stdout, "", "missing backend stdout");
    assert_eq!(
        outcome.stderr,
        "Error: no backend named: a guest driver drives libvirt, beam, ovh, gcloud, local-beam-gcloud, and MVM_BACKEND or --backend must name one of those\n",
        "missing backend stderr"
    );
    assert_no_logs(scratch.path());
}
