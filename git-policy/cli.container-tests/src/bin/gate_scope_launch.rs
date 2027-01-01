//! The Rust entry point for the `native:gate` launch command.
//!
//! What:
//!  Reads the process arguments,
//!  paths,
//!  environment and current moment and runs the launch command through the shared unit launcher.
//! Why:
//!  The port of `native-gate-launch.ts` needs a runnable executable with the captured CLI behavior.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! process.exitCode = await runGateMain({ main });
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import the shared gate exit path and line printer.
///
/// What:
///     `print_line` writes product output and `run_gate_main` prints a refusal as status one.
/// Why:
///     the launch keeps the same refusal and exit behavior as every gate command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { printLine, runGateMain } from './native-gate-main.ts';
/// ```
use git_policy_cli_container_tests::gate_scope_gate_main::{
    print_line,
    run_gate_main,
};
/// Import the launch command core.
///
/// What:
///     `run_launch` parses the options and starts one gate unit.
/// Why:
///     the binary only gathers process inputs and forwards the status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runGateMain, main } from './native-gate-launch.ts';
/// ```
use git_policy_cli_container_tests::gate_scope_launch::run_launch;
/// Import the process path environment reader.
///
/// What:
///     `gate_path_environment_from_process` reads the three gate path variables.
/// Why:
///     option values win over these environment defaults.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.env
/// ```
use git_policy_cli_container_tests::gate_scope_paths::gate_path_environment_from_process;
/// Import the production unit launcher.
///
/// What:
///     `SharedUnitLauncher` queues `systemd-run` through the shared bounded runner.
/// Why:
///     production never starts a unit by another path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runGateCommandOrThrow } from './native-gate-run.ts';
/// ```
use git_policy_cli_container_tests::gate_scope_unit_launcher::SharedUnitLauncher;
/// Import the local moment reader.
///
/// What:
///     `local_moment_now` reads the current time and zone offset.
/// Why:
///     the unit name is stamped with this command's moment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new Date()
/// ```
use git_policy_cli_container_tests::gate_scope_unit_name::local_moment_now;
/// Import `env` for arguments and environment reads.
///
/// What:
///     `env::args` and `env::var` read the command line and home.
/// Why:
///     the launch command takes its positionals,
///     options and home from the process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.argv.slice(2); process.env.HOME;
/// ```
use std::env;
/// Import `ExitCode` for the process exit status.
///
/// What:
///     `ExitCode` is the typed process status;
///     its sibling `process::exit` skips destructors and buffered output.
/// Why:
///     returning it lets output flush before the process ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = status;
/// ```
use std::process::ExitCode;

/// Run the launch command and return its process status.
///
/// What:
///     gathers the process arguments,
///     environment,
///     home,
///     working directory and moment,
///     then forwards the launch result to the shared exit path.
/// Why:
///     the executable stays a thin boundary around the tested core.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = await runGateMain({ main });
/// ```
fn main() -> ExitCode {
    let arguments: Vec<String> = env::args().skip(1).collect();
    let environment = gate_path_environment_from_process();
    let home: String = env::var("HOME").unwrap_or_default();
    let working_directory: String = match env::current_dir() {
        Ok(path) => path.to_string_lossy().into_owned(),
        Err(_error) => String::new(),
    };
    let moment = local_moment_now();
    let mut launcher: SharedUnitLauncher = SharedUnitLauncher;
    let mut print = |line: &str| {
        print_line(line);
    };
    let status: i32 = run_gate_main(|| {
        return run_launch(
            arguments.as_slice(),
            &environment,
            home.as_str(),
            working_directory.as_str(),
            moment,
            &mut launcher,
            &mut print,
        );
    });
    return match u8::try_from(status) {
        Ok(code) => ExitCode::from(code),
        Err(_error) => ExitCode::from(1),
    };
}
