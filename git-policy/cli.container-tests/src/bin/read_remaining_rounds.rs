//! What:
//!  The Rust entry point for the crate split's remaining-rounds command.
//! Why:
//!  A production task invokes this executable after the port,
//!  so the binary gathers the process arguments and working directory,
//!  runs the tested command core and writes its captured outcome.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! process.exitCode = await runGateMain({ main });
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import the command core and default root.
use git_policy_cli_container_tests::split_remaining_command::{
    default_repository_root,
    run_command,
};
/// Import argument and working-directory readers.
use std::env;
/// Import stream writers for the captured output.
use std::io::{
    self,
    Write,
};
/// Import path types.
use std::path::PathBuf;
/// Import the process exit status.
use std::process::ExitCode;

/// What:
///     read the process arguments and working folder,
///     run the remaining-rounds command over them,
///     and write its captured standard output and error before returning its status.
/// Why:
///     this is the executable the production task invokes,
///     so a failed stream write or an unusable status number becomes exit status one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = await main();
/// ```
fn main() -> ExitCode {
    // The process arguments without the program name.
    let arguments: Vec<String> = env::args().skip(1).collect();
    // The folder relative options resolve against.
    let working_directory: PathBuf = match env::current_dir() {
        Ok(found) => found,
        Err(_error) => PathBuf::from("/"),
    };
    // The repository the omitted repository option reads.
    let default_repository: PathBuf = default_repository_root();
    // The command's captured output and status.
    let outcome = run_command(&arguments, &default_repository, &working_directory);
    if let Err(_error) = io::stdout().write_all(outcome.stdout.as_bytes()) {
        return ExitCode::from(1);
    }
    if let Err(_error) = io::stderr().write_all(outcome.stderr.as_bytes()) {
        return ExitCode::from(1);
    }
    return match u8::try_from(outcome.status) {
        Ok(code) => ExitCode::from(code),
        Err(_error) => ExitCode::from(1),
    };
}
