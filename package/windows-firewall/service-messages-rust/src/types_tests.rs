//! Controls for which requests belong on the changing pipe.

/// Import every name of `types.rs` under test.
/// What:
///     `super::*` is the parent module,
/// `types.rs`;
///     a glob import brings its request,
/// reply and view types
///     and the `serde` traits they derive into this test file.
/// Why:
///     The checks build requests and views and parse JSON through the derives on them,
///     which only the types module declares.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as types from './types';
/// ```
use super::*;

/// What:
///     `request_channel_classification_keeps_confirmation_on_the_changing_pipe`
///     checks `Request::is_changing` on one request of each kind.
/// Why:
///     The service opens its read pipe to ordinary users and its changing pipe to administrators only,
///     so a changing request classified as a read would run without raised rights
///     and a read request classified as changing would be refused for no reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('confirmation stays on the changing pipe', () => { ... });
/// ```
#[test]
fn request_channel_classification_keeps_confirmation_on_the_changing_pipe() {
    // What: ConfirmPendingQuestion is built with the number 7 and checked as changing.
    // Why: Its reply confirms a pop-up question, which changes what Windows stores,
    // so it must travel only on the administrator pipe.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(isChanging({ kind: 'confirm_pending_question', number: 7 })).toBe(true);
    // ```
    assert!(
        Request::ConfirmPendingQuestion {
            number: 7
        }
        .is_changing()
    );
    // What: Undo with two past Unix seconds is checked as changing.
    // Why: Taking a person's last change back rewrites Windows rules,
    // so it needs the changing pipe.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(isChanging({ kind: 'undo', asked_at_unix_seconds: 100, seen_made_at_unix_seconds: 90 })).toBe(true);
    // ```
    assert!(
        Request::Undo {
            asked_at_unix_seconds: 100,
            seen_made_at_unix_seconds: 90
        }
        .is_changing()
    );
    // What: Switching recording on is checked as changing.
    // Why: It changes whether Windows records refused connections.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(isChanging({ kind: 'switch_recording_on' })).toBe(true);
    // ```
    assert!(Request::SwitchRecordingOn.is_changing());
    // What: `!` negates the classification, so a false answer passes the assertion.
    // Why: A read must never reach the administrator-only pipe;
    // these four reads cover state,
    // stopped programs,
    // stored answers and the take-over report.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const read of [ReadState, ReadStopped, ReadAnswers, ReadTakeoverKept]) {
    //   expect(isChanging(read)).toBe(false);
    // }
    // ```
    assert!(!Request::ReadState.is_changing());
    assert!(!Request::ReadStopped.is_changing());
    assert!(!Request::ReadAnswers.is_changing());
    assert!(!Request::ReadTakeoverKept.is_changing());
    // What: `!` negates the check for the waiting-program read with port 135 and TCP.
    // Why: `wfwc open` asks this as an ordinary user,
    // so it must stay on the read pipe.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(isChanging({ kind: 'read_waiting_program', port: 135, protocol: 'tcp' })).toBe(false);
    // ```
    assert!(
        !Request::ReadWaitingProgram {
            port: 135,
            protocol: wfwc_rule_core::PortProtocol::Tcp,
        }
        .is_changing()
    );
}

/// What:
///     `old_last_change_view_without_after_deserializes` removes the `after` field from a serialized
///     `LastChangeView` and parses the rest back.
/// Why:
///     A service from an older build does not send `after`,
///     and the new client must still parse its reply and treat the outcome as not recorded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('an old last-change view without after deserializes', () => { ... });
/// ```
#[test]
fn old_last_change_view_without_after_deserializes() {
    // What: Build a last-change view whose outcome says nobody decided and Windows refuses.
    // Why: That is a value this build can serialize,
    // and the `after` field is the one the next steps remove.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const view: LastChangeView = {
    //   made_at_unix_seconds: 100, can_undo: true,
    //   change: { kind: 'program_blocked', path: 'C:\\Apps\\ace.exe' },
    //   after: { kind: 'nobody_decided', windows_allows: false },
    // };
    // ```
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
    // What: Serialize the view into a JSON value tree and fail the test on an error.
    // Why: The next lines edit the tree to look like an older service's reply.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const value = JSON.parse(JSON.stringify(view));
    // ```
    let mut value = serde_json::to_value(&view).expect("view serializes");
    // What: `match` on `as_object_mut()` gets the JSON object as a mutable map.
    // Why: Removing a key changes the serialized message in place,
    // and a non-object would mean the serializer did something unexpected.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (typeof value !== 'object' || value === null) throw new Error('view is an object');
    // delete value.after;
    // ```
    match value.as_object_mut() {
        // What: `Some(object)` is the present case of `Option`,
        // holding the mutable map.
        // Why: The map is where `remove` deletes the key.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // object is the map
        // ```
        Some(object) => {
            // What: Delete the `after` field from the map.
            // Why: That matches a reply from a service that predates the field.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // delete object.after;
            // ```
            object.remove("after");
        }
        // What: `None => panic!` aborts the test when the value is not an object.
        // Why: The rest of the test is meaningless without the map to remove `after` from.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // } else { throw new Error('view is an object'); }
        // ```
        None => panic!("view is an object"),
    }
    // What: Parse the edited value back into a `LastChangeView`.
    // Why: This is the old-service reply path the test exists to prove.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const old: LastChangeView = parseLastChangeView(value);
    // ```
    let old: LastChangeView = serde_json::from_value(value).expect("old view deserializes");
    // What: Check the absent `after` defaulted to `NotRecorded`.
    // Why: Callers must not read an outcome the old service never sent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(old.after).toEqual({ kind: 'not_recorded' });
    // ```
    assert_eq!(old.after, wfwc_rule_core::screen::UndoAfter::NotRecorded);
    // What: Check the other two fields survived the round trip.
    // Why: A serde default must not disturb the fields that were present.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(old.made_at_unix_seconds).toBe(100);
    // ```
    assert_eq!(old.made_at_unix_seconds, 100);
    // What: Check `can_undo` is still true.
    // Why: The parsing must keep the whole value, not just the defaulted field.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(old.can_undo).toBe(true);
    // ```
    assert!(old.can_undo);
}
