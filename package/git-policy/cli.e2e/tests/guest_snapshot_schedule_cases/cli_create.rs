//! What:
//!  Executable caller controls for the create step's guest listing checks.
//! Why:
//!  The TypeScript listing check drives the shipped entry point and expects a
//!  failed or already listed guest to refuse without asking the recipe.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(run.status).toBe(1); expect(recipeCalls).toEqual([]);
//! ```

use crate::guest_snapshot_schedule_support as support;
/// Import JSON value and filesystem permission types.
/// What:
///     `Value` builds expected call arrays,
///     `fs` checks the created log folder mode,
///     and `PermissionsExt` reads Unix permission bits;
///     the sibling `Metadata::file_type` tells file kind only.
/// Why:
///     The create observations compare streams,
///     calls and the created log folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(statSync(logs).mode & 0o777).toBe(0o700);
/// ```
use serde_json::Value;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
/// Import the CLI caller helpers.
/// What:
///     `run_cli_binary` runs the built executable,
///     `cli_case` creates a disposable stand-in layout,
///     `answer_list` and `answers_of` script stand-in answers,
///     `logs_of` names the case log folder,
///     and `recipe_path_placeholder` names the normalized recipe driver path;
///     the sibling record readers compare calls.
/// Why:
///     The create tests drive the real binary with inert stand-ins.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // spawn the driver with the stand-in PATH
/// ```
use support::cli_runner::{
    CliOutcome,
    answer_list,
    answers_of,
    cli_case,
    logs_of,
    recipe_path_placeholder,
    run_cli_binary,
};

/// The provider refusal line a stand-in prints in the CLI rejection test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mvm: provider answered 500
/// ```
const STAND_IN_PROVIDER_LINE: &str = "mvm: provider answered 500";

/// What:
///  Check the create listing rejection cases through the real executable.
/// Why:
///  The TypeScript listing check drives the shipped entry point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(run.status).toBe(1); expect(run.stderr).toContain('GuestDriverError: could not read whether');
/// ```
#[test]
fn cli_create_refuses_unreadable_and_listed_guests_without_creating_a_guest() {
    // What: `unreadable` runs create against a listing that exits one.
    // Why: A failed listing must refuse and start no recipe.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const run = await runCreate({ answers: { list: [UNREADABLE_LISTING] } });
    // ```
    let unreadable_answers: Value = answers_of(vec![(
        "mvm",
        answer_list(
            1,
            None,
            Some(format!("{STAND_IN_PROVIDER_LINE}\n").as_str()),
        ),
    )]);
    let unreadable_case: tempfile::TempDir =
        cli_case("guest-snapshot-cli-unreadable-", unreadable_answers);
    let logs: String = logs_of(unreadable_case.path());
    let unreadable_argv: Vec<String> = vec![
        String::from("create"),
        String::from("--backend"),
        String::from("ovh"),
        String::from("--name"),
        String::from("zh-r1"),
        String::from("--log-dir"),
        logs,
    ];
    let unreadable: CliOutcome =
        run_cli_binary(unreadable_case.path(), unreadable_argv.as_slice(), None);
    assert_eq!(unreadable.status, 1);
    assert_eq!(unreadable.stdout, "");
    assert_eq!(
        unreadable.stderr,
        format!(
            "GuestDriverError: could not read whether 'zh-r1' stands, so this call created nothing: mvm --backend ovh list failed and said:\n{STAND_IN_PROVIDER_LINE}\nRun the same call again when that listing answers: it makes the machine only when the listing was read and names none of that name.\n"
        )
    );
    assert_eq!(
        support::records::read_calls(unreadable_case.path(), ""),
        Value::Array(vec![support::object_of(vec![
            ("program", Value::String(String::from("mvm"))),
            (
                "args",
                Value::Array(vec![
                    Value::String(String::from("--backend")),
                    Value::String(String::from("ovh")),
                    Value::String(String::from("list")),
                ])
            ),
        ])])
    );
    // What: `listed` runs create against a listing naming the guest.
    // Why: The driver must refuse the name and start no recipe.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const run = await runCreate({ answers: { list: [LISTING_HOLDING_THE_GUEST] } });
    // ```
    let listed_answers: Value = answers_of(vec![(
        "mvm",
        answer_list(0, Some("zh-r1   active\n"), None),
    )]);
    let listed_case: tempfile::TempDir = cli_case("guest-snapshot-cli-listed-", listed_answers);
    let listed_logs: String = logs_of(listed_case.path());
    let listed_argv: Vec<String> = vec![
        String::from("create"),
        String::from("--backend"),
        String::from("ovh"),
        String::from("--name"),
        String::from("zh-r1"),
        String::from("--log-dir"),
        listed_logs,
    ];
    let listed: CliOutcome = run_cli_binary(listed_case.path(), listed_argv.as_slice(), None);
    assert_eq!(listed.status, 1);
    assert_eq!(listed.stdout, "");
    assert_eq!(
        listed.stderr,
        "GuestDriverError: a guest named zh-r1 is already listed; name another with --name\n"
    );
    let listed_calls: Value = support::records::read_calls(listed_case.path(), "");
    assert_eq!(listed_calls.as_array().expect("calls array").len(), 1);
    assert!(
        listed_case.path().join("logs").is_dir(),
        "the driver created its log folder before the create step"
    );
}

/// What:
///  Check that a readable listing naming another guest asks the recipe through the real executable.
/// Why:
///  The TypeScript test expects the recipe `create` call after a readable listing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(run.status).toBe(0); expect(recipeCalls).toHaveLength(1);
/// ```
#[test]
fn cli_create_asks_the_recipe_after_a_readable_listing() {
    // What: `answers` lets the listing succeed and the recipe node exit zero.
    // Why: The driver should reach the recipe create step.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // { mvm: [{ status: 0, stdout: 'zh-r2   active\n' }], node: [{ status: 0 }] };
    // ```
    let answers: Value = answers_of(vec![
        ("mvm", answer_list(0, Some("zh-r2   active\n"), None)),
        ("node", answer_list(0, None, None)),
    ]);
    let scratch: tempfile::TempDir = cli_case("guest-snapshot-cli-create-", answers);
    let logs: String = logs_of(scratch.path());
    let argv: Vec<String> = vec![
        String::from("create"),
        String::from("--backend"),
        String::from("ovh"),
        String::from("--name"),
        String::from("zh-r1"),
        String::from("--log-dir"),
        logs,
    ];
    let outcome: CliOutcome = run_cli_binary(scratch.path(), argv.as_slice(), None);
    assert_eq!(outcome.status, 0);
    assert_eq!(outcome.stdout, "");
    assert_eq!(outcome.stderr, "");
    // What: `logs_path` is the created log folder.
    // Why: The driver makes it owner-only before the step runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const logsPath = join(caseDir, 'logs');
    // ```
    let logs_path: PathBuf = scratch.path().join("logs");
    let metadata = fs::metadata(logs_path.as_path()).expect("the logs folder exists");
    assert_eq!(
        metadata.permissions().mode() & 0o777,
        0o700,
        "the logs folder is owner-only"
    );
    // What: `calls` are the normalized stand-in invocations.
    // Why: The listing precedes the recipe create and its arguments are exact.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(calls).toEqual([{ program: 'mvm', args: [...] }, { program: 'node', args: [...] }]);
    // ```
    let calls: Value = support::records::read_calls(scratch.path(), "");
    let expected_calls: Value = Value::Array(vec![
        support::object_of(vec![
            ("program", Value::String(String::from("mvm"))),
            (
                "args",
                Value::Array(vec![
                    Value::String(String::from("--backend")),
                    Value::String(String::from("ovh")),
                    Value::String(String::from("list")),
                ]),
            ),
        ]),
        support::object_of(vec![
            ("program", Value::String(String::from("node"))),
            (
                "args",
                Value::Array(vec![
                    Value::String(String::from(recipe_path_placeholder())),
                    Value::String(String::from("create")),
                    Value::String(String::from("--backend")),
                    Value::String(String::from("ovh")),
                    Value::String(String::from("--name")),
                    Value::String(String::from("zh-r1")),
                    Value::String(String::from("--log-dir")),
                    Value::String(String::from("<case>/logs")),
                    Value::String(String::from("--needs-vm")),
                    Value::String(String::from("kernel-modules")),
                ]),
            ),
        ]),
    ]);
    assert_eq!(calls, expected_calls);
}

/// What:
///  Check that an unreadable listing creates its log folder but no guest.
/// Why:
///  The log folder is created before the create step runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(existsSync(logs)).toBe(true);
/// ```
#[test]
fn cli_create_logs_folder_exists_for_the_unreadable_listing_case() {
    // What: `answers` scripts a failed listing answer.
    // Why: The case reaches the create step before refusing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // { mvm: [{ status: 1, stderr: 'provider said no\n' }] };
    // ```
    let answers: Value = answers_of(vec![(
        "mvm",
        answer_list(1, None, Some("provider said no\n")),
    )]);
    let scratch: tempfile::TempDir = cli_case("guest-snapshot-cli-unreadable-folder-", answers);
    let logs: String = logs_of(scratch.path());
    let argv: Vec<String> = vec![
        String::from("create"),
        String::from("--backend"),
        String::from("libvirt"),
        String::from("--name"),
        String::from("g1"),
        String::from("--log-dir"),
        logs,
    ];
    let outcome: CliOutcome = run_cli_binary(scratch.path(), argv.as_slice(), None);
    assert_eq!(outcome.status, 1);
    let logs_path: PathBuf = scratch.path().join("logs");
    assert!(logs_path.is_dir());
    let metadata: fs::Metadata = fs::metadata(logs_path.as_path()).expect("logs metadata");
    assert_eq!(metadata.permissions().mode() & 0o777, 0o700);
}
