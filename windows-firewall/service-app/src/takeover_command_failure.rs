//! What:
//!     The service command's failure value,
//!     carrying both the readable error message and the structured take-over ending.
//! Why:
//!     The command line prints the message and also writes the ending line the console reads.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type TakeoverFailure = { message: string; ending: TakeoverEnding };
//! ```

/// What:
///     `wfwc_rule_core::{ TakeoverEnding, TakeoverEndingDetails, TakeoverFailureReason }` are the name of an ending,
///     that name with what is known about it,
///     and why something failed.
/// Why:
///     The service writes the same names and reasons the console reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverEnding, TakeoverEndingDetails, TakeoverFailureReason } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    TakeoverEnding,
    TakeoverEndingDetails,
    TakeoverFailureReason,
};

/// What:
///     `TakeoverFailure` is one failed take-over command ending.
///     Its sibling is a bare error string,
///     which cannot tell whether the plan changed or rollback failed without reading words in the text.
/// Why:
///     The service reports how it ended by the ending value and keeps the error text for people.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TakeoverFailure = { message: string; ending: TakeoverEnding };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TakeoverFailure {
    /// The error text the command line prints.
    pub message: String,
    /// How the take-over ended.
    pub ending: TakeoverEnding,
    /// The structured why the console screen prints under `Why:`.
    pub reason: TakeoverFailureReason,
    /// Why putting the older version back failed,
    /// when that failed too.
    pub going_back_reason: Option<Box<TakeoverFailureReason>>,
    /// Whether the service program started in the put-back direction.
    pub putting_back: bool,
}

/// What:
///     `TakeoverFailure` constructors name each failed ending once.
/// Why:
///     Every failure path sets its ending without parsing message text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// static failed(message: string): TakeoverFailure { return { message, ending: 'failed' }; }
/// ```
impl TakeoverFailure {
    /// What:
    ///     `failed` builds a failure ending where rollback did not also fail.
    /// Why:
    ///     Preparation and rollback-restored failures end the same way.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static failed(message: string): TakeoverFailure
    /// ```
    pub fn failed(message: String) -> Self {
        return Self::ending_with(TakeoverEnding::Failed, message);
    }

    /// What:
    ///     `ending_with` builds a failure of which only its ending and its message are known.
    /// Why:
    ///     The three endings of a failure differ in nothing else.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// private static endingWith(ending: TakeoverEnding, message: string): TakeoverFailure
    /// ```
    fn ending_with(
        ending: TakeoverEnding,
        message: String,
    ) -> Self {
        return Self {
            reason: TakeoverFailureReason::Other {
                message: message.clone(),
            },
            going_back_reason: None,
            putting_back: false,
            message,
            ending,
        };
    }

    /// What:
    ///     `ending_details` is what the ending line says about this failure.
    /// Why:
    ///     Taking over and putting back both end with it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// endingDetails(): TakeoverEndingDetails
    /// ```
    pub fn ending_details(&self) -> TakeoverEndingDetails {
        return TakeoverEndingDetails {
            reason: Some(self.reason.clone()),
            // `as_deref()` looks into the box and `cloned()` copies what is there.
            going_back_reason: self.going_back_reason.as_deref().cloned(),
            putting_back: Some(self.putting_back),
            ..TakeoverEndingDetails::only(self.ending)
        };
    }

    /// What:
    ///     `with_reason` replaces the default reason with the structured why of the failed step.
    /// Why:
    ///     The ending line carries the kind the screen turns into an actionable sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// withReason(reason: TakeoverFailureReason): TakeoverFailure
    /// ```
    pub fn with_reason(
        mut self,
        reason: TakeoverFailureReason,
    ) -> Self {
        self.reason = reason;
        return self;
    }

    /// What:
    ///     `with_going_back_reason` records why putting the older version back failed.
    /// Why:
    ///     The failure screen shows that reason below the first one when they differ.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// withGoingBackReason(reason: TakeoverFailureReason): TakeoverFailure
    /// ```
    pub fn with_going_back_reason(
        mut self,
        reason: TakeoverFailureReason,
    ) -> Self {
        self.going_back_reason = Some(Box::new(reason));
        return self;
    }

    /// What:
    ///     `with_putting_back` records that the program started toward putting the older version back.
    /// Why:
    ///     The console uses the started direction instead of guessing it from the ending name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// withPuttingBack(puttingBack: boolean): TakeoverFailure
    /// ```
    pub fn with_putting_back(
        mut self,
        putting_back: bool,
    ) -> Self {
        self.putting_back = putting_back;
        return self;
    }

    /// What:
    ///     `plan_changed` builds the refusal ending when the plan changed after confirmation.
    /// Why:
    ///     The console shows the plan-changed screen from this ending name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static planChanged(message: string): TakeoverFailure
    /// ```
    pub fn plan_changed(message: String) -> Self {
        return Self::ending_with(TakeoverEnding::PlanChanged, message);
    }

    /// What:
    ///     `rollback_failed` builds the ending where putting the older version back failed too.
    /// Why:
    ///     The console shows the rollback-failed sentence from this ending name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static rollbackFailed(message: string): TakeoverFailure
    /// ```
    pub fn rollback_failed(message: String) -> Self {
        return Self::ending_with(TakeoverEnding::RollbackFailed, message);
    }
}

/// What:
///     `From<String>` turns a plain step error into a failed ending.
/// Why:
///     Error paths that only carry a message still end in the failed ending.
impl From<String> for TakeoverFailure {
    /// What:
    ///     `from` wraps a message as a failed ending.
    /// Why:
    ///     The `?` operator keeps existing error returns while carrying the ending.
    fn from(message: String) -> Self {
        return Self::failed(message);
    }
}

/// What:
///     `mod tests` declares the constructors' ending controls.
/// Why:
///     Each constructor sets the ending name the console expects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `takeover_command_failure_tests.rs` beside `takeover_command_failure.rs`.
/// ```
#[cfg(test)]
#[path = "takeover_command_failure_tests.rs"]
mod tests;
