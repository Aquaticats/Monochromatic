//! Controls for the service command's failure values and their ending names.

use wfwc_rule_core::TakeoverEnding;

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
