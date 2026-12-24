//! The meaning of each device message.

/// Import what is under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as change from './windows_change.ts';
/// ```
use crate::windows_change::{
    ARRIVAL,
    Change,
    QUERY_REMOVE,
    QUERY_REMOVE_FAILED,
    REMOVE_COMPLETE,
    REMOVE_PENDING,
    change_of,
};

/// Only the registered handle's question asks the caller;
/// a broadcast only makes the crate look.
#[test]
fn only_the_registered_handle_is_asked_about() {
    assert_eq!(change_of(QUERY_REMOVE, true), Some(Change::Asked));
    assert_eq!(change_of(QUERY_REMOVE, false), None);
    assert_eq!(
        change_of(QUERY_REMOVE_FAILED, true),
        Some(Change::CalledOff)
    );
    assert_eq!(change_of(REMOVE_PENDING, true), Some(Change::Gone));
    assert_eq!(change_of(REMOVE_COMPLETE, true), Some(Change::Gone));
    assert_eq!(change_of(REMOVE_COMPLETE, false), Some(Change::Look));
    assert_eq!(change_of(ARRIVAL, false), Some(Change::Look));
    assert_eq!(change_of(ARRIVAL, true), None);
}
