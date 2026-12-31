//! The runnable controls-only planted controls command.
//!
//! What:
//!  Parses the command arguments with clap,
//!  collects the process environment and working directory,
//!  and runs the shared production adapter.
//! Why:
//!  This binary is the Rust equivalent of `package/git-policy/cli/bin/native-planted-controls-only.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // node package/git-policy/cli/bin/native-planted-controls-only.ts
//! //   [--memory <size>] [--cpus <count>] [--pids-limit <count>] [--image <full image ID>]
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import clap's parser derive.
///
/// What:
///  `Parser` builds the command line collection from the struct field.
/// Why:
///  The command declares its argument collection through clap.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.argv.slice(2);
/// ```
use clap::Parser;
/// Import the command adapter and its records.
///
/// What:
///  `check_planted_controls_into`,
///  `CheckPlantedControlsInput`,
///  `PlantedControlsCommandError` and `ProductionPlantedControlsHost` implement the captured command behavior.
/// Why:
///  The binary stays a thin entry over the library operation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ensurePlantedControls } from './native-planted-controls-ensure.ts';
/// ```
use git_policy_cli_mutation::planted_controls_command::{
    CheckPlantedControlsInput,
    check_planted_controls_into,
};
/// Import the production host of the command adapter.
///
/// What:
///  `ProductionPlantedControlsHost` binds Podman,
///  the native context and the control table runner.
/// Why:
///  The binary constructs the real host once per run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const host = { runPodman: runCommand, createNativeContext, runPlantedControls };
/// ```
use git_policy_cli_mutation::planted_controls_command_host::ProductionPlantedControlsHost;
/// Import the planted-evidence refusal type for the working-directory failure line.
///
/// What:
///  `PlantedEvidenceError` maps an operating-system failure to Node's name and code.
/// Why:
///  A failed current-directory read prints the same first error line as Node.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.cwd();
/// ```
use git_policy_cli_mutation::planted_evidence_error::PlantedEvidenceError;
/// Import the ordered environment map.
///
/// What:
///  `BTreeMap` owns explicit environment values for the shared adapter.
/// Why:
///  The adapter reads named variables without touching process state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.env;
/// ```
use std::collections::BTreeMap;
/// Import the write trait for the locked standard error stream.
///
/// What:
///  `Write` supplies `writeln!` for the refusal already printed under the stderr lock.
/// Why:
///  Writing through the held lock avoids taking the same stream lock twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.error(`${error.name}: ${error.message}`);
/// ```
use std::io::Write;
/// Import the process exit status.
///
/// What:
///  `ExitCode` returns a typed status after streams flush.
/// Why:
///  The command exits zero on a skipped or passed run and one on every refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = 1;
/// ```
use std::process::ExitCode;

/// What:
///  `CheckPlantedControlsCli` collects every command word through clap.
/// Why:
///  The TypeScript command leaves limit and image grammar to shared parsers,
///  so clap collects the words without help or version flags and the adapter keeps the captured grammar.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const arguments = process.argv.slice(2);
/// ```
#[derive(Debug, Parser)]
#[command(
    name = "check_planted_controls",
    disable_help_flag = true,
    disable_version_flag = true
)]
struct CheckPlantedControlsCli {
    /// Complete arguments after the program name.
    #[arg(trailing_var_arg = true, allow_hyphen_values = true, num_args = 0..)]
    arguments: Vec<String>,
}

/// Run the command and return its process exit status.
///
/// What:
///  Parses arguments,
///  reads the environment and working directory,
///  and delegates to the production adapter with process streams.
/// Why:
///  The binary exposes the captured CLI and artifacts without owning adapter logic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // top-level await of native-planted-controls-only.ts
/// ```
fn run() -> ExitCode {
    let cli: CheckPlantedControlsCli = CheckPlantedControlsCli::parse();
    let environment: BTreeMap<String, String> = std::env::vars().collect();
    let working_directory: String = match std::env::current_dir() {
        Ok(directory) => directory.to_string_lossy().into_owned(),
        Err(error) => {
            let wrapped: PlantedEvidenceError = PlantedEvidenceError::from_io(&error);
            eprintln!("{}", wrapped.js_string());
            return ExitCode::from(1);
        }
    };
    let input: CheckPlantedControlsInput<'_> = CheckPlantedControlsInput {
        argv: cli.arguments.as_slice(),
        environment: &environment,
        working_directory: working_directory.as_str(),
    };
    let mut host: ProductionPlantedControlsHost = ProductionPlantedControlsHost::new();
    let mut stdout = std::io::stdout();
    let mut stderr = std::io::stderr();
    let outcome = check_planted_controls_into(&input, &mut host, &mut stdout, &mut stderr);
    return match outcome {
        Ok(status) => {
            if status == 0 {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            }
        }
        Err(error) => {
            let _written: std::io::Result<()> = writeln!(stderr, "{}", error.js_string());
            ExitCode::from(1)
        }
    };
}

/// Start the command from the process command line.
///
/// What:
///  Calls `run` and returns its exit status.
/// Why:
///  Standard output and error flush before the process ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = status;
/// ```
fn main() -> ExitCode {
    return run();
}
