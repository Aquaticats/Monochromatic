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

/// A last-change view from an older service without the outcome part deserializes
/// and reads as not recorded.
#[test]
fn old_last_change_view_without_after_deserializes() {
    let view: LastChangeView = LastChangeView {
        made_at_unix_seconds: 100,
        can_undo: true,
        change: wfwc_rule_core::screen::UndoneChange::ProgramBlocked {
            path: wfwc_rule_core::WindowsPath::new(r"C:\Apps\ace.exe"),
        },
        after: wfwc_rule_core::screen::UndoAfter::NobodyDecided {
            windows_allows: false,
        },
    };
    let mut value = serde_json::to_value(&view).expect("view serializes");
    match value.as_object_mut() {
        Some(object) => {
            object.remove("after");
        }
        None => panic!("view is an object"),
    }
    let old: LastChangeView = serde_json::from_value(value).expect("old view deserializes");
    assert_eq!(old.after, wfwc_rule_core::screen::UndoAfter::NotRecorded);
    assert_eq!(old.made_at_unix_seconds, 100);
    assert!(old.can_undo);
}
