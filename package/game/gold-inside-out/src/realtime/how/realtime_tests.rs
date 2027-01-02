//! What:
//!     The unit test for the real-time D-Bus message layout,
//!     in the sidecar file `realtime_tests.rs`.
//! Why:
//!     It checks that `message` pads the header names and body the way the RealtimeKit service expects,
//!     so the game can ask for real time on Linux.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // A test file run only by the test runner.
//! ```

/// What:
///     The glob `*` brings in the private `message` builder from the Linux `how` module.
/// Why:
///     The test inspects the bytes that `message` produces for one real request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as how from './realtime.ts';
/// ```
use super::*;

/// What:
///     `a_message_is_laid_out_as_the_rules_say` builds a `MakeThreadRealtime` D-Bus message
///     and checks its byte order,
///     length fields,
///     padding and body start.
/// Why:
///     The service accepts only correctly aligned D-Bus marshalling,
///     so a wrong header length or padding would make every request fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a message is laid out as the rules say', () => { });
/// ```
#[test]
fn a_message_is_laid_out_as_the_rules_say() {
    let m = message(2, "org.freedesktop.RealtimeKit1", "/org/freedesktop/RealtimeKit1", "org.freedesktop.RealtimeKit1", "MakeThreadRealtime", "tu", &[1, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0]);
    let fields = u32::from_le_bytes(m[12..16].try_into().expect("a D-Bus length field is four bytes")) as usize;
    assert_eq!((m[0], m[1], m[3]), (b'l', 1, 1));
    assert_eq!(u32::from_le_bytes(m[4..8].try_into().expect("a D-Bus length field is four bytes")), 12);
    // The numbers begin at a multiple of eight, right after the names.
    assert_eq!(m.len(), (16 + fields).next_multiple_of(8) + 12);
    assert_eq!(m[m.len() - 12], 1);
}
