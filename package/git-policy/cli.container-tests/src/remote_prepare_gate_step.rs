//! What:
//!  One rented gate step's report line and timing.
//! Why:
//!  Each step prints its name,
//!  rounded hundredths and exit status so a reader can compare stages across machines.
//!  Captured from `package/git-policy/cli/bin/native-rented-gate-step.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // stepOf({ name, run }), stageLineOf({ report })
//! ```

/// What:
/// imports crate::remote_prepare_verification_error::NativeVerificationError.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::remote_prepare_verification_error::NativeVerificationError;
/// What:
/// imports crate::rented_options_step_seconds::seconds_rounded.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::rented_options_step_seconds::seconds_rounded;
/// What:
/// imports std::time::SystemTime.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use std::time::SystemTime;
/// What:
/// imports std::time::UNIX_EPOCH.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use std::time::UNIX_EPOCH;

/// What:
///  `RENTED_GATE_STEP_DEADLINE_MILLISECONDS` is the two-hour bound on one gate step.
/// Why:
///  The gate's two checks each have an hour and run one after the other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rentedGateStepDeadlineMilliseconds = 7_200_000;
/// ```
pub const RENTED_GATE_STEP_DEADLINE_MILLISECONDS: u64 = 7_200_000;

/// What:
///  `StepReport` is one step's name,
///  rounded seconds and status.
/// Why:
///  The printed line and readers consume this record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StepReport = { readonly name: string; readonly seconds: number; readonly status: number };
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct StepReport {
    /// Step name as the line prints it.
    pub name: String,
    /// Length in seconds rounded to hundredths.
    pub seconds: f64,
    /// Exit status the step answered.
    pub status: i32,
}

/// What:
///  `now_milliseconds` reads the wall clock in milliseconds since the Unix epoch.
/// Why:
///  Step lengths are measured between two wall-clock readings as the TypeScript does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Date.now();
/// ```
fn now_milliseconds() -> f64 {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(duration) => return duration.as_secs_f64() * 1_000.0,
        Err(_error) => return 0.0,
    }
}

/// What:
///  `stage_line_of` formats one step's report line.
/// Why:
///  The line is the stage evidence a person reads in the gate log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stageLineOf({ report }) { return `stage ${report.name}: ${String(report.seconds)} s, status ${String(report.status)}`; }
/// ```
pub fn stage_line_of(report: &StepReport) -> String {
    return format!(
        "stage {}: {} s, status {}",
        report.name,
        git_policy_rented_try::rented_options_javascript_text::javascript_number_to_string(
            report.seconds
        ),
        report.status
    );
}

/// What:
///  `step_of` runs one step's body and prints its stage line.
/// Why:
///  A step that refuses to start propagates its refusal before any report is printed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function stepOf({ name, run }): Promise<StepReport>
/// ```
pub fn step_of(
    name: &str,
    run: impl FnOnce() -> Result<i32, NativeVerificationError>,
    mut write_line: impl FnMut(&str),
) -> Result<StepReport, NativeVerificationError> {
    let started: f64 = now_milliseconds();
    let status: i32 = run()?;
    let finished: f64 = now_milliseconds();
    let report: StepReport = StepReport {
        name: name.to_owned(),
        seconds: seconds_rounded(finished - started),
        status,
    };
    write_line(stage_line_of(&report).as_str());
    return Ok(report);
}
