//! Tests for the output error and the default trait method.

/// What:
///     `use super::*;` brings `OutputError`,
///     `Flow` and the trait into the test scope.
/// Why:
///     The tests construct an error and a stand-in output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OutputError, Flow, SoundOutput } from "./output";
/// ```
use super::*;

/// A stand-in output for the default method.
struct SilentOutput;

impl SoundOutput for SilentOutput {
    fn flow(&self) -> Flow {
        return Flow::Flowing;
    }

    fn open(
        &mut self,
        _ring: &RingHome,
        _rate: u32,
        _channels: u16,
        _capacity_frames: usize,
    ) -> Result<(), OutputError> {
        return Ok(());
    }

    fn set_playing(
        &self,
        _on: bool,
    ) {
    }

    fn set_draining(
        &self,
        _on: bool,
    ) {
    }

    fn meter_snapshot(&self) -> MeterSnapshot {
        return MeterSnapshot::default();
    }

    fn is_lost(&self) -> bool {
        return false;
    }
}

/// The error displays the message it was built with.
#[test]
fn output_error_prints_the_message_it_was_given() {
    let error = OutputError::new("the device is gone".to_string());
    assert_eq!(error.to_string(), "the device is gone");
}

/// An output that does not override the default is never pulled out.
#[test]
fn take_pulled_out_defaults_to_false() {
    let mut output = SilentOutput;
    assert!(!output.take_pulled_out());
    assert!(output.old_output_gone_check().is_none());
}
