//! What:
//!  The command that builds the Git wrapper's one executable from this checkout's sources.
//! Why:
//!  it is the Rust entry of `native-build-fresh.ts`:
//!  it resolves the wrapper package beside this crate's manifest,
//!  parses `--release`,
//!  runs the fresh-build step and leaves the program at the task's path.
//!  The stop and its diagnosis are in `doc/troubleshooting/cargo-fresh-build-leaves-another-checkouts-program.md`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // process.exitCode = await main();
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import `env` to read the process arguments.
///
/// What:
///     `std::env::args` yields the program name and words;
///     its sibling `args_os` keeps non-UTF-8 words.
/// Why:
///     the command line words are the only input the step parses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // process.argv.slice(2)
/// ```
use std::env;

/// Import `io` for the process standard output and standard error.
///
/// What:
///     `io::stdout()` and `io::stderr()` are the process's terminal streams;
///     their sibling buffers are what tests hand in.
/// Why:
///     the command prints its success line or refusal sentence there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // console.log(line); console.error(message);
/// ```
use std::io;

/// Import `Path` and `PathBuf` for the wrapper package directory.
///
/// What:
///     `Path` borrows the compile-time manifest directory,
///     and `PathBuf` owns the sibling wrapper directory beside it;
///     its sibling `&Path` would borrow a local join.
/// Why:
///     the wrapper crate stands beside this crate under `package/git-policy`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const packageDirectory = resolve(import.meta.dirname, '..');
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import `ExitCode` for the process status.
///
/// What:
///     `ExitCode` is Rust's typed process status;
///     its sibling `std::process::exit` skips destructors and stream flushing.
/// Why:
///     returning it lets both streams flush before the process ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // process.exitCode = status;
/// ```
use std::process::ExitCode;

/// Import the command's shared runner,
/// options and default binary name.
///
/// What:
///     `BuildFreshCommand` names the package,
///     Cargo program and binary;
///     `run_build_fresh_command` parses the words and prints the outcome;
///     `DEFAULT_BIN_NAME` is the executable the wrapper package publishes.
/// Why:
///     the binary stays a thin entry over the tested command implementation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { buildFresh, defaultBinName } from './native-build-fresh-steps.ts';
/// ```
use git_policy_cli_container_tests::fresh_build_command::{
    BuildFreshCommand,
    run_build_fresh_command,
};
/// Import the published binary name.
///
/// What:
///     `DEFAULT_BIN_NAME` is the executable name the wrapper package publishes.
/// Why:
///     `main` puts it in `BuildFreshCommand.bin_name`,
///     so the step proves the binary the package installs is the fresh build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { DEFAULT_BIN_NAME } from './native-build-fresh-steps.ts';
/// ```
use git_policy_cli_container_tests::fresh_build_steps::DEFAULT_BIN_NAME;

/// What:
///  `main` reads the command-line words and returns the build step's status.
/// Why:
///  exit status zero means the program at the task's path is this build's,
///  and one means the step refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = await main();
/// ```
fn main() -> ExitCode {
    // `manifest_directory` is this crate's compile-time package directory.
    let manifest_directory: &Path = Path::new(env!("CARGO_MANIFEST_DIR"));
    // `parent` is the `git-policy` folder holding both sibling crates.
    let parent: &Path = match manifest_directory.parent() {
        Some(found) => found,
        None => return ExitCode::from(1),
    };
    // `package_directory` is the wrapper package beside this crate, as the TS script's parent is.
    let package_directory: PathBuf = parent.join("cli");
    // `words` are the arguments after the program's own name.
    let words: Vec<String> = env::args().skip(1).collect();
    // `command` names the directory, Cargo program and published binary.
    let command: BuildFreshCommand = BuildFreshCommand {
        package_directory,
        cargo_program: String::from("cargo"),
        bin_name: String::from(DEFAULT_BIN_NAME),
        environment: None,
    };
    // `standard_output` and `standard_error` are the process streams.
    let mut standard_output = io::stdout();
    let mut standard_error = io::stderr();
    // `status` is zero for a successful build and one for a refusal.
    let status: i32 = run_build_fresh_command(
        words.as_slice(),
        &command,
        &mut standard_output,
        &mut standard_error,
    );
    if status == 0 {
        return ExitCode::SUCCESS;
    }
    return ExitCode::from(1);
}
