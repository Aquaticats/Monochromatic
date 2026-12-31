//! What:
//!  The runnable shutdown-unmount guest driver CLI,
//!  replacing `package/git-policy/cli/e2e/shutdown-unmount-guest.ts`.
//! Why:
//!  A person or task starts one of `create`,
//!  `prepare`,
//!  `run`,
//!  `destroy` or `all` with the shared guest flags,
//!  and the binary prints the captured refusal or whole-run lines and exits 1 on a refusal.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await mkdir(chosen.logDir, { recursive: true, mode: FOLDER_MODE });
//! await step(chosen);
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import the clap parser derive.
/// What:
///     `Parser` turns the raw-word struct into a command-line parser with generated usage and help plumbing.
/// Why:
///     The binary reads its raw words through clap while the shared legacy guest-option scan keeps the existing CLI behavior for flags,
/// defaults and refusals.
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
///     the binary prints the captured whole-run lines a person reads.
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
///     the binary prints the refusal's name and sentence before exiting 1.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestScriptRefusal } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
/// Import the driver entry point and default log folder.
/// What:
///     `default_log_directory`,
/// `run_driver` and the terminal reporter belong to the reusable driver module.
/// Why:
///     The binary stays a thin clap and stream wrapper around the tested driver body.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runDriver, defaultLogDirectory } from './driver.ts';
/// ```
use git_policy_cli_e2e::check_guest_shutdown_unmount_driver::{
    default_log_directory,
    run_driver,
};

/// Import standard I/O and exit status types.
/// What:
///     `io` and `Write` format a refusal onto standard error,
///     and `ExitCode` returns the reference status 1 on failure.
/// Why:
///     The TypeScript driver exits 1 on an uncaught refusal and prints the refusal name and message on stderr.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.error(`${error.name}: ${error.message}`);
/// process.exit(1);
/// ```
use std::io::{
    self,
    Write,
};

/// Import borrowed and owned path types.
/// What:
///     `Path` borrows the crate manifest folder and `PathBuf` owns the resolved package folder.
/// Why:
///     The snapshot push needs the package folder above the sidecar crate without depending on the process directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolve } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import process exit status.
/// What:
///     `ExitCode` carries success or the reference failure status out of `main`.
/// Why:
///     Every refusal exits 1 and every completed step exits 0.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = 0;
/// ```
use std::process::ExitCode;

/// Import the shared lexical path resolver.
/// What:
///     `resolve_path` makes a path absolute and removes `.` and `..` without touching the filesystem.
/// Why:
///     The package folder above this crate is resolved lexically the way Node's `path.resolve` does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolve } from 'node:path';
/// ```
use git_policy_cli_container_tests::release_smoke_paths::resolve_path;

/// What:
///  The raw word list clap collects for the legacy guest driver scan.
/// Why:
///  The TypeScript driver treats the first word as its step even when it begins
///  with a hyphen and uses the shared first-occurrence flag scan,
///  so clap passes every word through unchanged in order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const words = process.argv.slice(2);
/// ```
#[derive(Debug, Parser)]
#[command(
    name = "check_guest_shutdown_unmount",
    about = "Runs one shutdown-unmount guest driver step with the shared guest flags.",
    disable_help_flag = true,
    disable_version_flag = true
)]
struct RawArguments {
    /// What:
    ///  Every argument word after the program name,
    ///  including hyphen-shaped step words and flags.
    /// Why:
    ///  The shared legacy guest-option scan owns the first-step and
    ///  first-flag-occurrence rules the existing CLI keeps.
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
///  The driver resolves `MVM_BACKEND` and `CHECK_HOME` from this record and
///  hands inherited variables to the runner instead of changing process state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const inherited = { ...process.env };
/// ```
fn process_environment() -> Vec<(String, String)> {
    // Collect every environment pair whose name and value are valid Unicode text.
    let mut variables: Vec<(String, String)> = Vec::new();
    for (name, value) in std::env::vars_os() {
        if let (Ok(name_text), Ok(value_text)) = (name.into_string(), value.into_string()) {
            variables.push((name_text, value_text));
        }
    }
    return variables;
}

/// What:
///  Resolve the package folder that holds the wrapper snapshot entries.
/// Why:
///  The TypeScript driver resolves `../../..` from `cli/bin` to `package/`;
///  this binary is two folders below the same `package/` folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// resolve(import.meta.dirname, '../../..');
/// ```
fn package_root() -> Result<PathBuf, GuestScriptRefusal> {
    let manifest: &Path = Path::new(env!("CARGO_MANIFEST_DIR"));
    let package: &Path = match manifest.ancestors().nth(2) {
        Some(found) => found,
        None => {
            return Err(GuestScriptRefusal::plain(String::from(
                "the package folder above this crate could not be found",
            )));
        }
    };
    return match resolve_path(package) {
        Ok(resolved) => Ok(resolved),
        Err(error) => Err(GuestScriptRefusal::plain(error.to_string())),
    };
}

/// What:
///  Print one refusal's class name and message on standard error and answer the failure status.
/// Why:
///  The TypeScript driver's uncaught refusals print `Name: message` and end with status 1,
///  which the captured rejection cases check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.error(`${error.name}: ${error.message}`);
/// return 1;
/// ```
fn print_refusal(refusal: &GuestScriptRefusal) -> ExitCode {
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
/// const step = steps.get(chosen.step);
/// await mkdir(chosen.logDir, { recursive: true, mode: FOLDER_MODE });
/// await step(chosen);
/// ```
fn main() -> ExitCode {
    let parsed: RawArguments = RawArguments::parse();
    let inherited: Vec<(String, String)> = process_environment();
    let default_log_dir: String = match default_log_directory() {
        Ok(found) => found,
        Err(refusal) => return print_refusal(&refusal),
    };
    let package: PathBuf = match package_root() {
        Ok(found) => found,
        Err(refusal) => return print_refusal(&refusal),
    };
    let mut reporter: TerminalGuestRunReporter = TerminalGuestRunReporter;
    return match run_driver(
        parsed.words.as_slice(),
        inherited.as_slice(),
        default_log_dir.as_str(),
        package.as_path(),
        &mut reporter,
    ) {
        Ok(()) => ExitCode::SUCCESS,
        Err(refusal) => print_refusal(&refusal),
    };
}
