//! What:
//!  Record one gate run's container peaks while they run.
//! Why:
//!  This executable is the Rust port of `bin/native-gate-container-peaks.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! node package/git-policy/cli/bin/native-gate-container-peaks.ts --log <gate log> --out <jsonl>
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import the command-line entry point.
use git_policy_cli_container_tests::gate_measurements_peaks_cli::run_peaks_cli;
/// Import `ExitCode` for the process exit status.
use std::process::ExitCode;

/// Run the peak recorder command,
/// printing its closing line or its refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = await main();
/// ```
fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match run_peaks_cli(arguments.as_slice()) {
        Ok(line) => {
            println!("{line}");
            return ExitCode::SUCCESS;
        }
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::from(1);
        }
    }
}
