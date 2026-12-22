//! What:
//!  The binary caller helper that runs the real shutdown-unmount CLI over one
//!  materialized workspace.
//! Why:
//!  The binary caller controls exercise clap parsing,
//!  stream output and exit status at the real user boundary through the
//!  shared program supervisor.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const run = await runGateCommand({ program: process.execPath, args: [driver, ...argv], environment });
//! ```

/// Import the shared program runner,
/// request record and host query helper.
/// What:
///     `SupervisorProgramRunner` starts the CLI binary with its controlled
///     environment,
///     and `answer_of_host_command` captures the outcome.
/// Why:
///     Tests use the repository's accepted supervisor rather than a bare child
///     process call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const done = await runGateCommand({ program, args, environment });
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::{
    GuestHostCommandOutcome,
    SupervisorProgramRunner,
};
use git_policy_cli_container_tests::guest_execution_step_commands::answer_of_host_command;
use git_policy_cli_container_tests::guest_script_step_ending::GuestHostCommandRequest;

/// Import the materialized case workspace.
/// What:
///     `CaseWorkspace` holds the case arguments and controlled environment.
/// Why:
///     The binary receives one case's words and fixed `PATH`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { argv, environment } = workspace;
/// ```
use super::case_workspace::CaseWorkspace;

/// What:
///  Milliseconds one fixture CLI binary call may run.
/// Why:
///  Every captured case ends without sleeping,
///  and a stuck stand-in must fail the test rather than hang the suite.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ONE_CASE_MILLISECONDS = 120_000;
/// ```
const ONE_CASE_MILLISECONDS: i64 = 120_000;

/// What:
///  Run the actual CLI binary over one materialized workspace.
/// Why:
///  The binary caller controls check clap parsing,
///  stream output and exit status at the real user boundary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const run = await runGateCommand({ program: process.execPath, args: [driver, ...argv], environment });
/// ```
pub fn run_binary(workspace: &CaseWorkspace) -> GuestHostCommandOutcome {
    let mut runner: SupervisorProgramRunner =
        SupervisorProgramRunner::with_environment(workspace.environment.clone());
    let request: GuestHostCommandRequest = GuestHostCommandRequest {
        program: String::from(env!("CARGO_BIN_EXE_check_guest_shutdown_unmount")),
        args: workspace.argv.clone(),
        timeout_milliseconds: ONE_CASE_MILLISECONDS,
    };
    return answer_of_host_command(&mut runner, &request)
        .expect("the shutdown-unmount driver binary runs");
}
