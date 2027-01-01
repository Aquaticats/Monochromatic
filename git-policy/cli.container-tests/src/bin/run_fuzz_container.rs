//! What:
//!  Run the fuzz container campaign:
//!  build instrumented targets with a read-only compiler,
//!  then fuzz selected targets without host mounts.
//! Why:
//!  This is the Rust command entry equivalent of `package/git-policy/cli.fuzz/bin/container.ts`,
//!  keeping its three options and exit behavior.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // node bin/container.ts [--build-only] [--seconds-per-target=30] [--targets=a,b]
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import the host base image loader.
use git_policy_cli_container_tests::fuzz_command_base_image::HostBaseImageLoader;
/// Import the campaign runner.
use git_policy_cli_container_tests::fuzz_command_campaign::run_fuzz_command;
/// Import the process environment reader.
use git_policy_cli_container_tests::fuzz_command_environment::process_environment;
/// Import the pinned nextest snapshot production seam.
use git_policy_cli_container_tests::fuzz_command_nextest::VerifiedNextestSnapshot;
/// Import the process-backed output sink.
use git_policy_cli_container_tests::fuzz_command_output::ProcessOutput;
/// Import argument and current directory reads for the command entry.
use std::env;
/// Import the process exit status type.
use std::process::ExitCode;

/// What:
///  Run the fuzz campaign command and turn its result into a process status.
/// Why:
///  Success exits zero and every refusal prints `Name: message` to stderr and exits one,
///  matching the captured TypeScript uncaught-error path after stack removal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = 0; // or 1 after throwing
/// ```
fn main() -> ExitCode {
    let arguments: Vec<String> = env::args().skip(1).collect();
    let working_directory = match env::current_dir() {
        Ok(found) => found,
        Err(error) => {
            eprintln!("Error: {error}");
            return ExitCode::from(1);
        }
    };
    let environment = process_environment();
    let loader = HostBaseImageLoader;
    let snapshot = VerifiedNextestSnapshot::production();
    let mut output = ProcessOutput;
    return match run_fuzz_command(
        arguments.as_slice(),
        working_directory.as_path(),
        &environment,
        &loader,
        &snapshot,
        &mut output,
    ) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{}", error.report());
            ExitCode::from(1)
        }
    };
}
