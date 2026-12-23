//! Controls for which requests belong on the changing pipe.

/// Everything in the file under test,
/// its private names included.
use super::*;

/// ConfirmPendingQuestion is a changing request,
/// while the state and list reads stay on the read pipe.
#[test]
fn request_channel_classification_keeps_confirmation_on_the_changing_pipe() {
    assert!(
        Request::ConfirmPendingQuestion {
            number: 7
        }
        .is_changing()
    );
    assert!(
        Request::Undo {
            asked_at_unix_seconds: 100,
            seen_made_at_unix_seconds: 90
        }
        .is_changing()
    );
    assert!(Request::SwitchRecordingOn.is_changing());
    assert!(!Request::ReadState.is_changing());
    assert!(!Request::ReadStopped.is_changing());
    assert!(!Request::ReadAnswers.is_changing());
    assert!(!Request::ReadTakeoverKept.is_changing());
    assert!(
        !Request::ReadWaitingProgram {
            port: 135,
            protocol: wfwc_rule_core::PortProtocol::Tcp,
        }
        .is_changing()
    );
}
