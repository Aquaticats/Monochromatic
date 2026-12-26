//! Which of the reports a stream gets mean that it takes no more samples.

use super::{
    DEVICE_NOT_AVAILABLE,
    ROUTE_ENDED,
    default_moved_from,
    ends_stream,
    note_for,
    pulled_out,
};
use cpal::ErrorKind;

#[test]
fn a_device_that_went_ends_the_stream_and_a_glitch_does_not() {
    for kind in [ErrorKind::DeviceNotAvailable, ErrorKind::StreamInvalidated, ErrorKind::BackendError] {
        assert!(ends_stream(kind), "{kind:?}");
    }
    // macOS has already moved its default-output stream to the new device.
    for kind in [ErrorKind::Xrun, ErrorKind::RealtimeDenied, ErrorKind::DeviceChanged] {
        assert!(!ends_stream(kind), "{kind:?}");
    }
}

#[test]
fn a_device_the_system_no_longer_lists_was_pulled_out() {
    let present = ["speakers".to_string()];
    for note in [ROUTE_ENDED, DEVICE_NOT_AVAILABLE] {
        assert!(pulled_out(note, false, Some("headphones"), Some(&present)), "gone");
        assert!(!pulled_out(note, false, Some("speakers"), Some(&present)), "moved, not gone");
        assert!(!pulled_out(note, false, None, Some(&present)), "unknown name");
        assert!(!pulled_out(note, false, Some("headphones"), None), "unreadable list is unknown");
    }
}

#[test]
fn where_names_outlive_devices_only_an_unavailable_device_was_pulled_out() {
    assert!(pulled_out(DEVICE_NOT_AVAILABLE, true, Some("default"), Some(&["default".to_string()])));
    assert!(!pulled_out(ROUTE_ENDED, true, Some("default"), Some(&[])));
}

#[test]
fn only_errors_that_can_follow_a_pulled_plug_are_noted() {
    assert_eq!(note_for(ErrorKind::DeviceNotAvailable), Some(DEVICE_NOT_AVAILABLE));
    assert_eq!(note_for(ErrorKind::StreamInvalidated), Some(ROUTE_ENDED));
    assert_eq!(note_for(ErrorKind::DeviceChanged), Some(ROUTE_ENDED));
    assert_eq!(note_for(ErrorKind::Xrun), None);
    assert_eq!(note_for(ErrorKind::RealtimeDenied), None);
}

#[test]
fn a_default_that_moved_is_noticed_and_an_unknown_one_is_not() {
    assert!(default_moved_from(Some("old"), Some("new")));
    assert!(!default_moved_from(Some("same"), Some("same")));
    assert!(!default_moved_from(Some("old"), None));
    assert!(!default_moved_from(None, Some("new")));
}
