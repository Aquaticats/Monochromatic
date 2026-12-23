//! Controls for using the service's started direction when the plan is unknown.

/// What:
///     `crate::takeover_direction::ending_putting_back` chooses the direction from plan or ending.
/// Why:
///     A failed forward try that restored the old version must not count as a finished put-back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { endingPuttingBack } from './takeover_direction.ts';
/// ```
use crate::takeover_direction::ending_putting_back;

/// An unknown plan takes the started direction from the service,
/// not from the ending name.
#[test]
fn unknown_plan_takes_the_direction_the_service_started_in() {
    assert!(!ending_putting_back(true, false, Some(false)));
    assert!(ending_putting_back(true, false, Some(true)));
    assert!(!ending_putting_back(true, false, None));
}

/// A known plan keeps its own putting-back field whatever the ending line says.
#[test]
fn known_plan_keeps_its_direction() {
    assert!(ending_putting_back(false, true, Some(false)));
    assert!(!ending_putting_back(false, false, Some(true)));
}
