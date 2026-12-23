//! What:
//!     Choosing whether a take-over run counted as a put-back when the offer knew no plan numbers.
//! Why:
//!     The service program knows in which direction it started,
//!     while an ending name alone cannot tell a failed forward try that restored the old version from a finished put-back.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function endingPuttingBack(planUnknown: boolean, planRollingBack: boolean, endingPuttingBack: boolean | undefined): boolean
//! ```

/// What:
///     `ending_putting_back` picks the direction from the plan or from the ending line.
/// Why:
///     A known plan already says whether the offer puts back,
///     and an unknown plan relies on the started direction the service sent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function endingPuttingBack(planUnknown: boolean, planRollingBack: boolean, endingPuttingBack: boolean | undefined): boolean {
///   if (planUnknown) return endingPuttingBack === true;
///   return planRollingBack;
/// }
/// ```
pub fn ending_putting_back(
    plan_unknown: bool,
    plan_rolling_back: bool,
    ending_putting_back: Option<bool>,
) -> bool {
    if plan_unknown {
        // `ending_putting_back == Some(true)` trusts only the service's own started direction.
        return ending_putting_back == Some(true);
    }
    return plan_rolling_back;
}

/// What:
///     `mod tests` declares the started-direction controls.
/// Why:
///     The direction choice is pure and tested on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `takeover_direction_tests.rs` beside `takeover_direction.rs`.
/// ```
#[cfg(test)]
#[path = "takeover_direction_tests.rs"]
mod tests;
