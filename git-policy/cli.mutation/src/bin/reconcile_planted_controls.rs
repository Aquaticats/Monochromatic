//! What:
//!  The command that reports whether every deferred planted controls obligation is validated.
//! Why:
//!  People and scripts ask it after a mutation campaign whether the mutant results are proved,
//!  provisional or failed,
//!  and read the exit status for the same verdict.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/native-planted-controls-reconcile.ts
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import the command-line parser trait and derive macro.
///
/// What:
///  `Parser` is the trait behind `parse()`;
///  its derive macro builds the command description,
///  help text and argument refusals from the struct fields.
///  Its sibling is clap's builder API,
///  which declares the same command in function calls.
/// Why:
///  The command has no options today but still owns one clap declaration for its name and help.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseArgs } from 'node:util';
/// ```
use clap::Parser;

/// Import the shared campaign directory name prefix.
///
/// What:
///  `CAMPAIGN_PREFIX` is the `native-mutation-` text every campaign evidence directory starts with.
/// Why:
///  The gate proof module and the reconcile command share one prefix definition.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { campaignPrefix } from './native-gate-proof.ts';
/// ```
use git_policy_cli_container_tests::gate_proof::CAMPAIGN_PREFIX;

/// Import the shared unit state record.
///
/// What:
///  `UnitState` owns the `ActiveState` and `InvocationID` texts of one unit.
/// Why:
///  The planner and validator read the same record the shared inspector returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { UnitState } from './native-planted-controls-unit.ts';
/// ```
use git_policy_cli_container_tests::gate_verdict_unit_running::UnitState;

/// Import the reusable reconciliation operation.
///
/// What:
///  `reconcile_planted_controls_into` validates recognized campaigns and writes their description lines.
/// Why:
///  The command only supplies the working directory's evidence root,
///  process streams and the unit inspector.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { validatePlanted, describeValidation } from './native-planted-controls-obligation.ts';
/// ```
use git_policy_cli_mutation::planted_reports_command_reconcile::reconcile_planted_controls_into;

/// Import the planted-evidence refusal type for top-level diagnostics.
///
/// What:
///  `PlantedEvidenceError` carries the refusal name and message for a failed evidence-root read.
/// Why:
///  The command prints that refusal once and returns a failing status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // An uncaught Node error prints its name and message and exits nonzero.
/// ```
use git_policy_cli_mutation::planted_evidence_error::PlantedEvidenceError;

/// Import the standard stream writer and error types.
///
/// What:
///  `io::stdout` and `io::stderr` return locked handles when borrowed,
///  while `Write` supplies `writeln!`;
///  `io::Error` is the failure type of a stream write or directory query.
/// Why:
///  The command writes the operation's line descriptions and any top-level failure to the process streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import process from 'node:process';
/// ```
use std::io::{
    self,
    Write,
};

/// Import the process exit status type.
///
/// What:
///  `ExitCode` is the typed status Rust returns from `main`,
///  where `std::process::exit` would skip destructors and stream flushing.
/// Why:
///  Returning the value lets both output streams flush before the process ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = status;
/// ```
use std::process::ExitCode;

/// What:
///  `ReconcilePlantedControlsCli` declares the command line accepted by this program.
/// Why:
///  The reference command takes no options or positional arguments,
///  and clap still owns its name,
///  help and refusal text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Cli = Record<string, never>;
/// ```
#[derive(Debug, Parser)]
#[command(
    name = "reconcile_planted_controls",
    version,
    about = "Report whether every deferred planted controls obligation is validated.",
    long_about = None
)]
struct ReconcilePlantedControlsCli {}

/// Build the evidence root path under the current working directory.
///
/// What:
///  Joins the working directory with `target` and `verification` and returns it as text.
/// Why:
///  The TypeScript command reads `join(process.cwd(), 'target', 'verification')`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(process.cwd(), 'target', 'verification');
/// ```
fn evidence_root_of_current_directory() -> Result<String, io::Error> {
    let working_directory = std::env::current_dir()?;
    let evidence_root = working_directory.join("target").join("verification");
    return Ok(evidence_root.to_string_lossy().into_owned());
}

/// Run the reconciliation command and return its process exit status.
///
/// What:
///  Parses the clap command,
///  resolves the evidence root,
///  runs the reusable operation with the shared unit inspector,
///  and returns zero only when every validation is validated.
/// Why:
///  The command keeps the reference CLI's zero and nonzero outcome for scripts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const evidenceRoot = join(process.cwd(), 'target', 'verification');
/// const validations = await validatePlanted({ evidenceRoot, evidencePrefix: campaignPrefix, ... });
/// // print and set process.exitCode
/// ```
fn run() -> ExitCode {
    let _cli: ReconcilePlantedControlsCli = ReconcilePlantedControlsCli::parse();
    let evidence_root: String = match evidence_root_of_current_directory() {
        Ok(found) => found,
        Err(error) => {
            let failure: PlantedEvidenceError = PlantedEvidenceError::from_io(&error);
            let stderr_handle = io::stderr();
            let mut stderr = stderr_handle.lock();
            let _written: io::Result<()> = writeln!(stderr, "{}", failure.js_string());
            return ExitCode::FAILURE;
        }
    };
    let stdout_handle = io::stdout();
    let stderr_handle = io::stderr();
    let mut stdout = stdout_handle.lock();
    let mut stderr = stderr_handle.lock();
    let mut inspect = |unit: &str| -> Result<UnitState, PlantedEvidenceError> {
        return git_policy_cli_mutation::planted_units_control_unit::inspect_unit(unit);
    };
    let outcome = reconcile_planted_controls_into(
        evidence_root.as_str(),
        CAMPAIGN_PREFIX,
        &mut inspect,
        &mut stdout,
        &mut stderr,
    );
    match outcome {
        Ok(report) => {
            if report.exit_code() == 0 {
                return ExitCode::SUCCESS;
            }
            return ExitCode::FAILURE;
        }
        Err(error) => {
            let _written: io::Result<()> = writeln!(stderr, "{}", error.js_string());
            return ExitCode::FAILURE;
        }
    }
}

/// Start the command from the process command line.
///
/// What:
///  Calls `run` and hands its typed exit status to the operating system.
/// Why:
///  Every refusal and validation failure still ends with a status a script can read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = await main();
/// ```
fn main() -> ExitCode {
    return run();
}
