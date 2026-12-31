//! What:
//!  The sidecar lock check command:
//!  compares every sidecar crate beside a package with the package's own lock,
//!  prints each disagreement to standard error and exits one when any remains.
//! Why:
//!  This is the Rust entry for `package/git-policy/cli/bin/native-sidecar-locks.ts`,
//!  keeping its diagnostics and exit status.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const problems = await sidecarLockProblems({ packageDirectory });
//! for (const problem of problems) console.error(describeProblem({ problem, packageDirectory }));
//! if (problems.length > 0) process.exitCode = 1;
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import the clap parser derive for the command line.
/// What:
///     `Parser` generates a typed command line reader from the struct fields.
/// Why:
///     The command reads its optional package directory through clap.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseArgs } from 'node:util';
/// ```
use clap::Parser;
/// Import the shared package-directory option and resolver.
/// What:
///     `SidecarCheckArguments` holds `--package-directory`,
///     and `package_directory_or_current` falls back to the caller's working directory.
/// Why:
///     Both sidecar check commands share the same option and default.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const packageDirectory = resolve(import.meta.dirname, '..');
/// ```
use git_policy_cli_container_tests::sidecar_command_arguments::{
    SidecarCheckArguments,
    package_directory_or_current,
};
/// Import the sidecar lock report builder.
/// What:
///     `sidecar_locks_report` reads each sidecar's lock and renders its diagnostics.
/// Why:
///     The command stays thin and reuses the tested lock check path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { describeProblem, sidecarLockProblems } from './native-sidecar-lock-check.ts';
/// ```
use git_policy_cli_container_tests::sidecar_locks_problems::sidecar_locks_report;
/// Import the process exit-code type.
/// What:
///     `ExitCode` is Rust's typed process exit status;
///     its sibling `std::process::exit` skips destructors and output flushing.
/// Why:
///     Returning it lets standard error flush before the process ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = 1;
/// ```
use std::process::ExitCode;

/// What:
///  The command line of the sidecar lock check.
/// Why:
///  clap reads the shared `--package-directory` option and rejects a mistyped flag.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Cli = { packageDirectory?: string };
/// ```
#[derive(Debug, Parser)]
#[command(
    name = "check-sidecar-locks",
    about = "Check each sidecar crate lock against the package's own lock"
)]
struct CheckSidecarLocksCommand {
    /// What:
    ///  The shared package-directory option.
    /// Why:
    ///  A caller may check a disposable package or omit the option and use its working directory.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // --package-directory <path>
    /// ```
    #[command(flatten)]
    arguments: SidecarCheckArguments,
}

/// What:
///  Run the sidecar lock check and print every diagnostic to standard error.
/// Why:
///  The process contract is printed stderr and exit status,
///  which the fixture tests compare through the real binary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function main(): Promise<void> { ... }
/// ```
fn main() -> ExitCode {
    let command: CheckSidecarLocksCommand = CheckSidecarLocksCommand::parse();
    let package_directory = match package_directory_or_current(command.arguments.package_directory)
    {
        Ok(path) => path,
        Err(error) => {
            eprintln!("Error: {error}");
            return ExitCode::from(1);
        }
    };
    match sidecar_locks_report(package_directory.as_path()) {
        Ok(report) => {
            for diagnostic in &report.diagnostics {
                eprintln!("{diagnostic}");
            }
            if report.exit_code == 0 {
                return ExitCode::SUCCESS;
            }
            return ExitCode::from(1);
        }
        Err(error) => {
            eprintln!("{}: {}", error.name(), error);
            return ExitCode::from(1);
        }
    }
}
