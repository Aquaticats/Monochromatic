//! What:
//!  JSONL stream routing and exit status for completed lint findings.
//! Why:
//!  Quiet/silent output must not change failure accounting,
//!  and stdin fixing has its established source-output exception.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Count all findings before filtering display, then route fixed source and JSONL to their designated streams.
//! ```

/// Import the existing JSONL encoder and typed severity.
use crate::diagnostic::{
    Diagnostic,
    Severity,
    render,
};

/// Output controls independent of file discovery and rule execution.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct OutputOptions {
    /// Hide warnings in output without removing them from warning-limit accounting.
    pub quiet: bool,
    /// Hide all diagnostic records without changing exit status.
    pub silent: bool,
    /// Optional limit on warnings,
    ///  including ones hidden by quiet/silent.
    pub max_warnings: Option<usize>,
}

/// Exact output bytes and process status returned to the executable boundary.
#[derive(Debug, Eq, PartialEq)]
pub struct RunOutput {
    /// Ordinary JSONL,
    ///  or fixed input text for stdin-fix mode.
    pub stdout: String,
    /// JSONL findings in stdin-fix mode;
    ///  ordinary finding output leaves this empty.
    pub stderr: String,
    /// 0 for an accepted run,
    ///  1 for failed policy findings,
    ///  2 for incomplete processing,
    ///  3 for a run that left `rust/avoidable-closure` out because its driver is missing.
    pub exit_code: u8,
}

/// What:
///  The status a run ends with when it left `rust/avoidable-closure` out
///  because the Dylint driver is missing.
/// Why:
///  The owner's answer of 2026-11-29 gives that cause a status of its own,
///  so no caller reads a run that checked nothing as a pass
///  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`).
///  It is a number no meaning already in use takes:
///  the linter's own `0`,
///  `1` and `2`;
///  `cargo`'s `101` for a panic and `1` for a failed build;
///  a shell's `126` and `127` for a program that cannot start,
///  and `128` plus a signal number;
///  and `systemd`,
///  which propagates a program's own status.
///  `3` collides with none of them,
///  and it sits below `128`,
///  so a shell reports it as the program's own and not as a signal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DRIVER_GAP_STATUS = 3;
/// ```
pub const DRIVER_GAP_STATUS: u8 = 3;

/// What:
///  The exit status a completed run earns:
///  `2` for a processing failure,
///  `3` for a rule left out because its Dylint driver is missing,
///  `1` for an error finding or more warnings than the limit,
///  otherwise `0`.
/// Why:
///  The executable and an embedding caller classify a run by this one function,
///  so they cannot disagree about whether a run succeeded.
///  The ladder keeps the precedence the processing failure already had over an ordinary finding:
///  a run that could not be trusted at all outranks one with a known gap,
///  which outranks one whose only news is a finding.
///  A caller is better served by the gap over a finding because a finding is answered by changing the code
///  and a gap only by building the driver,
///  which no amount of reading the findings reveals.
///  Output controls never reach this function.
///  It is handed every finding,
///  so `--quiet` and `--silent` change what is printed and never the status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function exitStatus(findings: Diagnostic[], maxWarnings?: number): 0 | 1 | 2 | 3;
/// ```
pub fn exit_status(
    findings: &[Diagnostic],
    max_warnings: Option<usize>,
) -> u8 {
    let mut warnings: usize = 0;
    let mut errors: bool = false;
    let mut processing_failure: bool = false;
    let mut driver_gap: bool = false;
    for finding in findings {
        if finding.severity == Severity::Warn {
            warnings += 1;
        } else {
            errors = true;
        }
        processing_failure |= finding.processing_failure;
        driver_gap |= finding.closure_driver_gap;
    }
    let mut exit_code: u8 = 0;
    if errors {
        exit_code = 1;
    }
    if let Some(limit) = max_warnings
        && warnings > limit
    {
        exit_code = 1;
    }
    if driver_gap {
        exit_code = DRIVER_GAP_STATUS;
    }
    if processing_failure {
        exit_code = 2;
    }
    return exit_code;
}

/// Route a completed run without manually escaping JSON or mixing source bytes with diagnostic records.
pub fn run_output(
    findings: &[Diagnostic],
    fixed_stdin: Option<&str>,
    options: OutputOptions,
) -> Result<RunOutput, serde_json::Error> {
    let mut visible: Vec<Diagnostic> = Vec::<Diagnostic>::new();
    for finding in findings {
        if options.silent || (options.quiet && finding.severity == Severity::Warn) {
            continue;
        }
        visible.push(finding.clone());
    }
    let exit_code: u8 = exit_status(findings, options.max_warnings);
    let diagnostics: String = render(&visible)?;
    if let Some(source) = fixed_stdin {
        return Ok(RunOutput {
            stdout: String::from(source),
            stderr: diagnostics,
            exit_code,
        });
    }
    return Ok(RunOutput {
        stdout: diagnostics,
        stderr: String::new(),
        exit_code,
    });
}

/// Stream and status controls are not release code.
#[cfg(test)]
#[path = "run_output_tests.rs"]
mod tests;
