//! Controls for the service command's failure values and their ending names.

/// What:
///     `TakeoverEnding` names how a run ended:
///     `Done`,
///     `Declined`,
///     `RolledBack`,
///     `PlanChanged`,
///     `Failed` or `RollbackFailed`,
///     and `TakeoverFailureReason` is why something failed.
/// Why:
///     The controls compare the ending stored in each built `TakeoverFailure`
///     against the `TakeoverEnding` it must carry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverEnding, TakeoverFailureReason } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    TakeoverEnding,
    TakeoverFailureReason,
};

/// What:
///     `TakeoverFailure` is the failure value a takeover or rollback command returns,
///     carrying its ending name and a readable message.
/// Why:
///     The controls build one failure with each constructor and check the ending name it sets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverFailure } from './takeover_command_failure.ts';
/// ```
use crate::takeover_command_failure::TakeoverFailure;

/// Each failure constructor carries its own ending name.
#[test]
fn failure_constructors_set_their_ending_names() {
    assert_eq!(
        TakeoverFailure::failed("plain".to_string()).ending,
        TakeoverEnding::Failed
    );
    assert_eq!(
        TakeoverFailure::plan_changed("changed".to_string()).ending,
        TakeoverEnding::PlanChanged
    );
    assert_eq!(
        TakeoverFailure::rollback_failed("back failed".to_string()).ending,
        TakeoverEnding::RollbackFailed
    );
    let converted: TakeoverFailure = String::from("from string").into();
    assert_eq!(converted.ending, TakeoverEnding::Failed);
    assert_eq!(converted.message, "from string");
}

/// A rollback failure records that the service started toward putting the older version back.
#[test]
fn rollback_failure_keeps_its_started_direction() {
    let failure = TakeoverFailure::rollback_failed("back failed".to_string());
    assert!(!failure.putting_back);
    let back = failure.with_putting_back(true);
    assert!(back.putting_back);
    assert_eq!(back.ending, TakeoverEnding::RollbackFailed);
}

/// The ending line of a failure carries both reasons and the direction.
#[test]
fn ending_details_hold_everything_known_about_the_failure() {
    let first: TakeoverFailureReason = TakeoverFailureReason::Other {
        message: "first".to_string(),
    };
    let back: TakeoverFailureReason = TakeoverFailureReason::Other {
        message: "back".to_string(),
    };
    let details = TakeoverFailure::rollback_failed("both".to_string())
        .with_reason(first.clone())
        .with_going_back_reason(back.clone())
        .with_putting_back(true)
        .ending_details();
    assert_eq!(details.ending, TakeoverEnding::RollbackFailed);
    assert_eq!(details.reason, Some(first));
    assert_eq!(details.going_back_reason, Some(back));
    assert_eq!(details.putting_back, Some(true));
    assert_eq!(details.old_service_was_running, None);
}
