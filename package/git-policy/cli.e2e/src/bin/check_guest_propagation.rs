//! What:
//!  The runnable propagation guest driver CLI,
//!  replacing `package/git-policy/cli/e2e/propagation-step-guest.ts`.
//! Why:
//!  A person or task starts one of `create`,
//!  `prepare`,
//!  `build`,
//!  `run`,
//!  `destroy` or `all` with the shared guest flags,
//!  and the binary prints the captured refusal and exits 1 on one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await mkdir(chosen.logDir, { recursive: true, mode: FOLDER_MODE });
//! await step(chosen);
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import clap's parser derive.
///
/// What:
///     `Parser` generates the command line parser from the structure's fields;
///     its sibling a hand parser would repeat the flag names.
/// Why:
///     the executable reads its step word and flags into one typed structure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseArgs } from 'node:util';
/// ```
use clap::Parser;
/// Import the reporter that prints kept guests and errors.
///
/// What:
///     `TerminalGuestRunReporter` prints kept guests on stdout and errors on stderr;
///     its sibling a silent reporter would hide a kept guest a person must remove.
/// Why:
///     the executable's report is the one a person reads after the run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TerminalGuestRunReporter } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_execution_whole_run::TerminalGuestRunReporter;
/// Import the typed refusal of the guest script helpers.
///
/// What:
///     `GuestScriptRefusal` keeps the refusal's own class name and sentence;
///     its sibling a bare `String` would lose the class name captured refusals compare.
/// Why:
///     the executable prints the refusal's name and sentence before exiting 1.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestScriptRefusal } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
/// Import the reader of the repository package root.
///
/// What:
///     `checkout_package_root` answers the repository package root two folders above this sidecar crate;
///     its sibling reading the working directory would fail when the run starts elsewhere.
/// Why:
///     the executable passes the package root to the propagation driver.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { checkoutPackageRoot } from './check-guest-adoption-fixture.ts';
/// ```
use git_policy_cli_e2e::check_guest_adoption_fixture::checkout_package_root;
/// Import the propagation driver loop.
///
/// What:
///     `run_driver` makes the log folder and runs one driver call;
///     its sibling running the steps inline would repeat the whole loop here.
/// Why:
///     the executable calls the shared driver loop with its options.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runDriver } from './check-guest-propagation-driver.ts';
/// ```
use git_policy_cli_e2e::check_guest_propagation_driver::run_driver;
/// Import the default log folder of the propagation driver.
///
/// What:
///     `default_log_dir` resolves the log folder beside the wrapper's target folder;
///     its sibling a fixed folder would put every run's logs in one place.
/// Why:
///     a command line with no `--log-dir` takes this default.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { defaultLogDir } from './check-guest-propagation-fixture.ts';
/// ```
use git_policy_cli_e2e::check_guest_propagation_fixture::default_log_dir;
/// Import the standard output and error handles and their writing trait.
///
/// What:
///     `std::io` holds the standard output and error handles,
///     and `Write` is the trait with a byte sink's writing methods;
///     their sibling `println!` would panic on a closed standard output.
/// Why:
///     the executable hands its own handles to the driver so tests can capture them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdout; process.stderr;
/// ```
use std::io::{
    self,
    Write,
};
/// Import the exit status type the main function answers with.
///
/// What:
///     `ExitCode` is the status a Rust `main` returns;
///     its sibling `std::process::exit` would end the process without unwinding.
/// Why:
///     the executable reports a refusal as a nonzero exit code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = 1;
/// ```
use std::process::ExitCode;

/// What:
///  The raw word list clap collects for the legacy guest driver scan.
/// Why:
///  The TypeScript driver treats the first word as its step even when it
///  begins with a hyphen and uses the shared first-occurrence flag scan,
///  so clap passes every word through unchanged in order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const words = process.argv.slice(2);
/// ```
#[derive(Debug, Parser)]
#[command(
    name = "check_guest_propagation",
    about = "Runs one propagation guest driver step with the shared guest flags.",
    disable_help_flag = true,
    disable_version_flag = true
)]
struct RawArguments {
    /// What:
    ///  Every argument word after the program name,
    ///  including hyphen-shaped step words and flags.
    /// Why:
    ///  The shared guest option scan owns the first-step and first-flag-occurrence rules the existing CLI keeps.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const words: string[] = process.argv.slice(2);
    /// ```
    #[arg(
        value_name = "WORD",
        allow_hyphen_values = true,
        trailing_var_arg = true,
        num_args = 0..
    )]
    words: Vec<String>,
}

/// What:
///  Read this process's environment as text pairs.
/// Why:
///  The driver resolves its backend variable and `CHECK_HOME` from this record and
///  hands inherited variables to the runner instead of changing process state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const inherited = { ...process.env };
/// ```
fn process_environment() -> Vec<(String, String)> {
    // Collect every environment pair whose name and value are valid Unicode.
    // Why: The shared option and environment helpers take text pairs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // Object.entries(process.env).filter(([, value]) => value !== undefined);
    // ```
    let mut variables: Vec<(String, String)> = Vec::new();
    for (name, value) in std::env::vars_os() {
        if let (Ok(name_text), Ok(value_text)) = (name.into_string(), value.into_string()) {
            variables.push((name_text, value_text));
        }
    }
    return variables;
}

/// What:
///  Print one refusal's class name and message on standard error and answer the failure status.
/// Why:
///  The TypeScript driver's uncaught refusals print `Name: message` and end with status 1.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.error(`${error.name}: ${error.message}`);
/// return 1;
/// ```
fn print_refusal(refusal: &GuestScriptRefusal) -> ExitCode {
    // Write the class name and sentence as one line.
    // Why: Captured rejection cases compare the full stderr text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // console.error(`${refusal.name}: ${refusal.message}`);
    // ```
    let _ = writeln!(io::stderr(), "{}: {}", refusal.name(), refusal.message());
    return ExitCode::from(1);
}

/// What:
///  Parse the raw words,
///  run the selected step and report a refusal on standard error.
/// Why:
///  This is the executable entry point that keeps the existing step words,
///  flags,
///  output and exit status for callers and checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const step = steps[chosen.step];
/// await mkdir(chosen.logDir, { recursive: true, mode: FOLDER_MODE });
/// await step(chosen);
/// ```
fn main() -> ExitCode {
    // Parse every raw word through clap.
    // Why: clap is the accepted command argument parser.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = process.argv.slice(2);
    // ```
    let parsed: RawArguments = RawArguments::parse();
    // Read the inherited environment as value pairs.
    // Why: Tests and callers control backend and CHECK_HOME without process
    // state changes inside the library.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const inherited = Object.entries(process.env);
    // ```
    let inherited: Vec<(String, String)> = process_environment();
    // Resolve the default log folder from the crate manifest.
    // Why: The TypeScript driver resolves it from its own folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const defaultLogDir = resolve(import.meta.dirname, '..', 'target', 'propagation-guest-logs');
    // ```
    let default_log_directory: String = match default_log_dir() {
        Ok(found) => found,
        Err(refusal) => return print_refusal(&refusal),
    };
    // Resolve the package folder above this crate.
    // Why: The snapshot copy reads that tree's wrapper crates.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const packageRoot = resolve(import.meta.dirname, '../../..');
    // ```
    let package_root: std::path::PathBuf = checkout_package_root();
    // Use the terminal whole-run reporter for keep and failure lines.
    // Why: The shipped binary prints those lines like the TypeScript driver.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // console.log(...); console.error(...);
    // ```
    let mut reporter: TerminalGuestRunReporter = TerminalGuestRunReporter;
    // Run the shared driver body and report its refusal.
    // Why: One reusable entry holds the captured ordering and errors.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await runTheStep(chosen);
    // ```
    return match run_driver(
        parsed.words.as_slice(),
        inherited.as_slice(),
        default_log_directory.as_str(),
        package_root.as_path(),
        &mut reporter,
    ) {
        Ok(()) => ExitCode::SUCCESS,
        Err(refusal) => print_refusal(&refusal),
    };
}
