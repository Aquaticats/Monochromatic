//! Which of the reports a stream gets mean that it takes no more samples.

use super::{
    AudioService,
    DEVICE_NOT_AVAILABLE,
    ROUTE_ENDED,
    default_output_changed,
    ends_stream,
    note_for,
    pulled_out,
    service_restarted,
};
use cpal::ErrorKind;

#[test]
fn a_device_that_went_ends_the_stream_and_a_glitch_does_not() {
    for kind in [
        ErrorKind::DeviceNotAvailable,
        ErrorKind::StreamInvalidated,
        ErrorKind::BackendError,
    ] {
        assert!(ends_stream(kind), "{kind:?}");
    }
    // macOS has already moved its default-output stream to the new device.
    for kind in [
        ErrorKind::Xrun,
        ErrorKind::RealtimeDenied,
        ErrorKind::DeviceChanged,
    ] {
        assert!(!ends_stream(kind), "{kind:?}");
    }
}

#[test]
fn a_device_the_system_no_longer_lists_was_pulled_out() {
    let present = ["speakers".to_string()];
    for note in [ROUTE_ENDED, DEVICE_NOT_AVAILABLE] {
        assert!(
            pulled_out(note, false, Some("headphones"), Some(&present)),
            "gone"
        );
        assert!(
            !pulled_out(note, false, Some("speakers"), Some(&present)),
            "moved, not gone"
        );
        assert!(
            !pulled_out(note, false, None, Some(&present)),
            "unknown name"
        );
        assert!(
            !pulled_out(note, false, Some("headphones"), None),
            "unreadable list is unknown"
        );
        assert!(
            !pulled_out(note, true, Some("default"), None),
            "unreadable list is unknown on Linux too"
        );
    }
}

#[test]
fn where_names_outlive_devices_only_an_unavailable_device_was_pulled_out() {
    assert!(pulled_out(
        DEVICE_NOT_AVAILABLE,
        true,
        Some("default"),
        Some(&["default".to_string()])
    ));
    assert!(!pulled_out(ROUTE_ENDED, true, Some("default"), Some(&[])));
}

#[test]
fn a_gone_device_while_the_audio_service_restarted_or_stopped_was_not_pulled_out() {
    let before = Some(AudioService::Running(100));
    let gone = pulled_out(DEVICE_NOT_AVAILABLE, false, Some("headphones"), Some(&[]));
    assert!(gone, "the device is gone from the list");
    assert!(
        service_restarted(before, Some(AudioService::Running(200))),
        "another process"
    );
    assert!(
        service_restarted(before, Some(AudioService::NotRunning)),
        "not running"
    );
    assert!(!service_restarted(before, before), "same process");
    assert!(
        !service_restarted(before, None),
        "unreadable service is unknown"
    );
    assert!(
        !service_restarted(None, Some(AudioService::Running(200))),
        "unreadable opening service is unknown"
    );
    assert!(service_restarted(None, Some(AudioService::NotRunning)));
    assert!(
        !(gone && !service_restarted(before, Some(AudioService::Running(200)))),
        "restart means not pulled out"
    );
    assert!(
        !(gone && !service_restarted(before, Some(AudioService::NotRunning))),
        "stopped means not pulled out"
    );
    assert!(
        gone && !service_restarted(before, before),
        "same service and device gone is pulled out"
    );
}

#[test]
fn only_a_console_render_default_change_moves_the_sound() {
    assert!(default_output_changed(true, true));
    assert!(!default_output_changed(true, false));
    assert!(!default_output_changed(false, true));
    assert!(!default_output_changed(false, false));
}

#[test]
fn only_errors_that_can_follow_a_pulled_plug_are_noted() {
    assert_eq!(
        note_for(ErrorKind::DeviceNotAvailable),
        Some(DEVICE_NOT_AVAILABLE)
    );
    assert_eq!(note_for(ErrorKind::StreamInvalidated), Some(ROUTE_ENDED));
    assert_eq!(note_for(ErrorKind::DeviceChanged), Some(ROUTE_ENDED));
    assert_eq!(note_for(ErrorKind::Xrun), None);
    assert_eq!(note_for(ErrorKind::RealtimeDenied), None);
}

/// A paused cpal stream rests only after enough silence has left it,
/// and an opened paused stream is already resting.
#[test]
fn a_paused_stream_rests_after_enough_silence_and_play_clears_the_count() {
    let rest = super::paused_rest::Rest::default();
    let _opened_paused = rest.begin(48_000, false);
    assert!(rest.is_resting(), "an opened paused stream rests");
    let silence = rest.begin(48_000, true);
    assert!(!rest.is_resting(), "an opened playing stream does not rest");
    assert!(!silence.note(true, 24_000), "playing counts no silence");
    assert!(!rest.quiet_enough());
    assert!(
        !silence.note(false, 12_000),
        "half the silence is not enough"
    );
    assert!(!rest.quiet_enough());
    assert!(silence.note(false, 12_000), "the crossing is noted once");
    assert!(rest.quiet_enough());
    assert!(
        !silence.note(false, 1_000),
        "later buffers do not note it again"
    );
    assert!(!silence.note(true, 1_000));
    assert!(!rest.quiet_enough(), "play clears the count");
}

/// A device that refuses to pause keeps its stream running and stops asking.
#[test]
fn a_device_that_refuses_to_pause_stops_asking_to_rest() {
    let rest = super::paused_rest::Rest::default();
    let _silence = rest.begin(48_000, true);
    assert!(!rest.is_refused());
    rest.refuse();
    assert!(rest.is_refused());
    let _next_stream = rest.begin(48_000, true);
    assert!(!rest.is_refused(), "a new stream tries again");
}
