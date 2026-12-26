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
    DEVICE_TYPE_DEVICEINTERFACE,
    DEVICE_TYPE_HANDLE,
    DEVICE_TYPE_VOLUME,
    QUERY_REMOVE,
    QUERY_REMOVE_FAILED,
    REMOVE_COMPLETE,
    REMOVE_PENDING,
    change_of,
    change_of_message,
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

/// A drive letter changed:
/// Windows announces the volume with a volume broadcast,
/// not our registered handle,
/// and the crate must look where the volume is now.
#[test]
fn a_volume_broadcast_is_heard_as_a_look() {
    assert_eq!(
        change_of_message(ARRIVAL, DEVICE_TYPE_VOLUME, false),
        Some(Change::Look)
    );
    assert_eq!(
        change_of_message(REMOVE_COMPLETE, DEVICE_TYPE_VOLUME, false),
        Some(Change::Look)
    );
    assert_eq!(
        change_of_message(ARRIVAL, DEVICE_TYPE_DEVICEINTERFACE, false),
        Some(Change::Look)
    );
    assert_eq!(change_of_message(ARRIVAL, 3, false), None);
    assert_eq!(
        change_of_message(QUERY_REMOVE, DEVICE_TYPE_HANDLE, true),
        Some(Change::Asked)
    );
    assert_eq!(
        change_of_message(QUERY_REMOVE, DEVICE_TYPE_HANDLE, false),
        None
    );
}
