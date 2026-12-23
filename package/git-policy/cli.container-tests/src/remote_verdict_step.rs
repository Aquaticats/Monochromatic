//! One step of a rented gate's own run:
//! its name,
//! its length in seconds and the status it ended with,
//! printed on one stage line.

use crate::remote_verdict_console::RemoteGateConsole;
use crate::remote_verdict_error::RemoteVerdictError;
use crate::rented_options_javascript_text::javascript_number_to_string;
pub use crate::rented_options_step_seconds::seconds_rounded;

/// The bound one step of the gate program is given:
/// two hours.
pub const RENTED_GATE_STEP_DEADLINE_MILLISECONDS: i64 = 7_200_000;

/// One step's name,
/// rounded length and exit status.
#[derive(Debug, Clone, PartialEq)]
pub struct StepReport {
    /// The step's own name.
    pub name: String,
    /// The step's length in seconds,
    /// rounded to hundredths.
    pub seconds: f64,
    /// The status the step ended with.
    pub status: i32,
}

/// The line one step prints for every reader of a rented gate's log.
pub fn stage_line_of(report: &StepReport) -> String {
    return format!(
        "stage {}: {} s, status {}",
        report.name,
        javascript_number_to_string(report.seconds),
        report.status
    );
}

/// Run one step,
/// measure it on the injected clock and print its stage line.
pub fn step_of<Run>(
    name: &str,
    run: Run,
    console: &mut dyn RemoteGateConsole,
) -> Result<StepReport, RemoteVerdictError>
where
    Run: FnOnce() -> Result<i32, RemoteVerdictError>,
{
    let started: i64 = console.now_milliseconds();
    let status: i32 = run()?;
    let elapsed: f64 = (console.now_milliseconds() - started) as f64;
    let report: StepReport = StepReport {
        name: name.to_string(),
        seconds: seconds_rounded(elapsed),
        status,
    };
    console.stdout_line(stage_line_of(&report).as_str());
    return Ok(report);
}
