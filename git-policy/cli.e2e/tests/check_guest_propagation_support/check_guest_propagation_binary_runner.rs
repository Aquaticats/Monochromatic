//! What:
//!  Run the real propagation binary over one materialized workspace.
//! Why:
//!  The actual CLI user boundary checks clap,
//!  streams,
//!  exit status,
//!  stand-in PATH and child environment.

use crate::check_guest_propagation_case_comparison::assert_matches;
use crate::check_guest_propagation_case_workspace::CaseWorkspace;
use crate::check_guest_propagation_reference_records::ReferenceCase;
use git_policy_cli_container_tests::guest_execution_program_runner::{
    GuestHostCommandOutcome,
    SupervisorProgramRunner,
};
use git_policy_cli_container_tests::guest_execution_step_commands::answer_of_host_command;
use git_policy_cli_container_tests::guest_script_step_ending::GuestHostCommandRequest;

/// Milliseconds one fixture binary call may run.
const ONE_CASE_MILLISECONDS: i64 = 120_000;

/// Run the real propagation binary over one materialized workspace.
fn run_binary(workspace: &CaseWorkspace) -> GuestHostCommandOutcome {
    // Build the production runner with the case's exact environment.
    // Why: The binary must see only the disposable PATH and variables.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // new SupervisorProgramRunner({ environment });
    // ```
    let mut runner: SupervisorProgramRunner =
        SupervisorProgramRunner::with_environment(workspace.environment.clone());
    // Build the bounded host query for the compiled binary.
    // Why: The accepted supervisor owns streams, bound and status.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // runGateCommand({ program: binary, args: argv, deadlineMilliseconds: 120_000 });
    // ```
    let request: GuestHostCommandRequest = GuestHostCommandRequest {
        program: String::from(env!("CARGO_BIN_EXE_check_guest_propagation")),
        args: workspace.argv.clone(),
        timeout_milliseconds: ONE_CASE_MILLISECONDS,
    };
    // Run the binary and return its captured outcome.
    // Why: The caller compares status and both streams.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await answerOfHostCommand(request);
    // ```
    return answer_of_host_command(&mut runner, &request)
        .expect("the propagation driver binary runs");
}

/// Replay one captured case through the compiled binary.
pub fn run_binary_case(
    test_case: &ReferenceCase,
    workspace: &CaseWorkspace,
) {
    // Run the binary with the case's words and environment.
    // Why: This is the actual CLI user boundary.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const outcome = runBinary(workspace);
    // ```
    let outcome: GuestHostCommandOutcome = run_binary(workspace);
    assert!(
        outcome.problem.is_none(),
        "the propagation binary started for {}: {:?}",
        test_case.name,
        outcome.problem
    );
    assert!(
        !outcome.timed_out,
        "the propagation binary ended inside its bound for {}",
        test_case.name
    );
    // Normalize the captured streams.
    // Why: Disposable roots are stored as placeholders.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // normalize(outcome.stdout); normalize(outcome.stderr);
    // ```
    let stdout: String = workspace.normalizer.normalize(outcome.stdout.as_str());
    let stderr: String = workspace.normalizer.normalize(outcome.stderr.as_str());
    assert_matches(
        test_case,
        workspace,
        outcome.status,
        stdout.as_str(),
        stderr.as_str(),
    );
}
