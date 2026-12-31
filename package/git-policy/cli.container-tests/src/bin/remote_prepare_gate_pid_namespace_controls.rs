//! What:
//!  Run the four PID-namespace controls on the machine and print one line per control and count.
//! Why:
//!  This is the runnable CLI of the ported `native-rented-gate-pid-namespace-controls.ts` module.
//!  Its status is zero only when all four controls passed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! if (import.meta.main) process.exitCode = (await runThePidNamespaceControls({})).status;
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// What:
/// imports clap::Parser.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use clap::Parser;
/// What:
/// imports git_policy_cli_container_tests::remote_prepare_pid_controls::run_the_pid_namespa.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use git_policy_cli_container_tests::remote_prepare_pid_controls::run_the_pid_namespace_controls;
/// What:
/// imports std::process::ExitCode.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use std::process::ExitCode;

/// What:
///  `Arguments` holds the optional crate folder inside the unpacked machine tree.
/// Why:
///  The TypeScript function takes an optional crate directory and defaults to the machine crate path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Arguments = { crateDirectory?: string };
/// ```
#[derive(Debug, Parser)]
#[command(name = "remote-prepare-gate-pid-namespace-controls")]
struct Arguments {
    /// What:
    ///  `crate_directory` names the crate folder the controls run in.
    /// Why:
    ///  A caller may point the command at another unpacked tree while the default is the machine path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// crateDirectory = RENTED_CRATE_DIR;
    /// ```
    #[arg(long, default_value = git_policy_cli_container_tests::remote_prepare_pid_controls::default_crate_directory())]
    crate_directory: String,
}

/// What:
///  `main` parses arguments and runs the four controls.
/// Why:
///  The process exit status carries the four controls' verdict.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = (await runThePidNamespaceControls({ crateDirectory })).status;
/// ```
fn main() -> ExitCode {
    let arguments: Arguments = Arguments::parse();
    let outcome = run_the_pid_namespace_controls(arguments.crate_directory.as_str());
    if outcome.status == 0 {
        return ExitCode::SUCCESS;
    }
    return ExitCode::from(1);
}
