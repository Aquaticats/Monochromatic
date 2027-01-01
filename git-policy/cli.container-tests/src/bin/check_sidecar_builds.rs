//! What:
//!  The sidecar compile check command:
//!  compiles every sidecar crate beside a package with its own cargo check,
//!  prints each refused sidecar to standard error and exits one when any remains.
//! Why:
//!  This is the Rust entry for `package/git-policy/cli/bin/native-sidecar-compiles.ts`,
//!  keeping its diagnostics and exit status.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const problems = await sidecarCompileProblems({ packageDirectory });
//! for (const problem of problems) console.error(describeCompileProblem({ problem }));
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
/// Import the sidecar compile report builder.
/// What:
///     `sidecar_builds_report` compiles each sidecar and renders its diagnostics.
/// Why:
///     The command stays thin and reuses the tested compile check path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { describeCompileProblem, sidecarCompileProblems } from './native-sidecar-compile-check.ts';
/// ```
use git_policy_cli_container_tests::sidecar_command_compile_report::sidecar_builds_report;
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
///  The command line of the sidecar compile check.
/// Why:
///  clap reads the shared `--package-directory` option and rejects a mistyped flag.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Cli = { packageDirectory?: string };
/// ```
#[derive(Debug, Parser)]
#[command(
    name = "check-sidecar-builds",
    about = "Check that each sidecar crate still compiles against the package"
)]
struct CheckSidecarBuildsCommand {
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
///  Run the sidecar compile check and print every diagnostic to standard error.
/// Why:
///  The process contract is printed stderr and exit status,
///  which the fixture tests compare through the real binary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function main(): Promise<void> { ... }
/// ```
fn main() -> ExitCode {
    let command: CheckSidecarBuildsCommand = CheckSidecarBuildsCommand::parse();
    let package_directory = match package_directory_or_current(command.arguments.package_directory)
    {
        Ok(path) => path,
        Err(error) => {
            eprintln!("Error: {error}");
            return ExitCode::from(1);
        }
    };
    match sidecar_builds_report(package_directory.as_path()) {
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
