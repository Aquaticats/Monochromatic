//! Which of the reports a stream gets mean that it takes no more samples.

use super::ends_stream;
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
