//! One step of a rented gate's own run:
//! its name,
//! its length in seconds and the status it ended with,
//! printed on one stage line.

/// Import the JavaScript-compatible number printer so the step length prints with `toString()`'s spelling.
use git_policy_rented_try::rented_options_javascript_text::javascript_number_to_string;
/// Re-export the step-seconds rounding helper so callers of this module reach it through one path.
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
