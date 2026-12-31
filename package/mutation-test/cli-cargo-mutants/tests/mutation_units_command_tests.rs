//! What:
//!  Controls for the shared captured-command integration.
//! Why:
//!  Production callers rely on capture,
//!  whole-environment replacement,
//!  signal naming and start failure classification,
//!  and the captured corpus never starts a host program.

use monochromatic_empty_home as _;

use std::collections::BTreeMap;
use std::env;
use std::path::Path;
use std::path::PathBuf;

use monochromatic_mutation_test_cli_cargo_mutants::mutation_units_command::{
    CommandCall,
    CommandRunner,
    SharedCommandRunner,
};

/// Find one system program on the test process PATH.
fn find_program(name: &str) -> PathBuf {
    // What: Walk each PATH entry looking for an executable file.
    // Why: Tests use native utilities without adding fixture scripts.
    let path_text: String = env::var("PATH").expect("PATH is set");
    for directory in path_text.split(':') {
        let candidate: PathBuf = Path::new(directory).join(name);
        if candidate.exists() {
            return candidate;
        }
    }
    panic!("program {name} exists on PATH");
}

/// Run one fixed inert command through the shared runner.
async fn run_call(
    call: CommandCall
) -> Result<
    monochromatic_mutation_test_cli_cargo_mutants::mutation_units_command::CapturedResult,
    monochromatic_mutation_test_cli_cargo_mutants::mutation_units_failure::MutationUnitsError,
> {
    // What: Build the stateless production runner.
    // Why: These controls exercise the same path production uses.
    let mut runner = SharedCommandRunner;
    return runner.run(call).await;
}

/// Captured commands report status,
///  streams and signal names.
#[tokio::test]
async fn shared_runner_captures_status_streams_and_signal() {
    // What: Run a fixed sh command that writes both streams.
    // Why: Captured output must carry exact text and status.
    let success = run_call(CommandCall {
        program: String::from("sh"),
        args: vec![
            String::from("-c"),
            String::from("printf 'out'; printf 'err' >&2"),
        ],
        capture: true,
        environment: None,
    })
    .await
    .expect("captured command succeeds");
    assert_eq!(success.status, 0);
    assert_eq!(success.signal, "");
    assert_eq!(success.stdout, "out");
    assert_eq!(success.stderr, "err");
    // What: Run a command that exits with a nonzero status.
    // Why: The runner returns the status without judging it.
    let failed = run_call(CommandCall {
        program: String::from("sh"),
        args: vec![String::from("-c"), String::from("exit 7")],
        capture: true,
        environment: None,
    })
    .await
    .expect("nonzero command returns a result");
    assert_eq!(failed.status, 7);
    // What: Run a command that kills itself with SIGKILL.
    // Why: Signal endings report status one and Node's signal name.
    let signaled = run_call(CommandCall {
        program: String::from("sh"),
        args: vec![String::from("-c"), String::from("kill -KILL $$")],
        capture: true,
        environment: None,
    })
    .await
    .expect("signaled command returns a result");
    assert_eq!(signaled.status, 1);
    assert_eq!(signaled.signal, "SIGKILL");
    // What: Run with inherited streams and no captured text.
    // Why: Passed-through calls leave stdout and stderr empty.
    let inherited = run_call(CommandCall {
        program: String::from("sh"),
        args: vec![String::from("-c"), String::from("exit 0")],
        capture: false,
        environment: None,
    })
    .await
    .expect("inherited command succeeds");
    assert_eq!(inherited.status, 0);
    assert_eq!(inherited.stdout, "");
    assert_eq!(inherited.stderr, "");
}

/// A replaced environment holds only the given entries.
#[tokio::test]
async fn shared_runner_replaces_the_whole_environment() {
    // What: Build an environment with PATH for program lookup and one marker entry.
    // Why: The shared runner clears inherited entries when an environment is given.
    let mut environment: BTreeMap<String, String> = BTreeMap::<String, String>::new();
    environment.insert(String::from("PATH"), env::var("PATH").expect("PATH is set"));
    environment.insert(String::from("MUTATION_UNITS_PROBE"), String::from("given"));
    // What: Run the native env program so it prints every environment entry.
    // Why: Stdout then shows whether inherited variables survived.
    let result = run_call(CommandCall {
        program: find_program("env").to_string_lossy().into_owned(),
        args: Vec::new(),
        capture: true,
        environment: Some(environment),
    })
    .await
    .expect("env command succeeds");
    assert_eq!(result.status, 0);
    assert!(
        result.stdout.contains("MUTATION_UNITS_PROBE=given"),
        "given environment entry is present"
    );
    assert!(
        !result.stdout.contains("HOME="),
        "inherited environment entries are cleared"
    );
}

/// A missing program becomes an unexpected failure.
#[tokio::test]
async fn shared_runner_reports_a_missing_program() {
    // What: Ask the runner to start a program that does not exist.
    // Why: A failed start is an unexpected error with the program named.
    let failure = run_call(CommandCall {
        program: String::from("definitely-not-an-installed-mutation-units-program"),
        args: Vec::new(),
        capture: true,
        environment: None,
    })
    .await
    .expect_err("missing program fails");
    assert_eq!(failure.name(), "Error");
    assert!(
        failure
            .message()
            .contains("starting definitely-not-an-installed-mutation-units-program")
    );
}
