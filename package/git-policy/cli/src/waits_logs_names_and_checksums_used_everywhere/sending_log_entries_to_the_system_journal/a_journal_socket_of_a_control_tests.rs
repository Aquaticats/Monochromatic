//! What:
//!  The control of the socket this file's callers bind:
//!  an entry a shipped call sends through the test-only switch reaches it,
//!  with the message and the fields that call gave.
//! Why:
//!  A control that read back nothing would prove nothing about the ending it meant to read,
//!  so this file's own socket is shown to take an entry before any caller's control rests on it.
//!  The body runs in a child of the test binary because the socket's name reaches a shipped call
//!  through this process's environment,
//!  which no control of a threaded run may set in the run's own process.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! runTheBodyWithAnEnvironmentOfItsOwn(module, control, [[SOCKET_SWITCH, named]], [], () => {
//!   const socket = theSocketOfTheEntry();
//!   recordEntry('warning', 'a line', [['CLI_GIT_FORCED_PID', '4242']]);
//!   expect(theOneEntry(socket).get('MESSAGE')).toBe('a line');
//! });
//! ```

use super::{
    THE_PROTOCOLS_OWN_FIELDS,
    a_socket_name,
    nothing_more_arrived,
    the_one_entry,
    the_socket_of_the_entry,
};
use crate::waits_logs_names_and_checksums_used_everywhere::sending_log_entries_to_the_system_journal::writing_to_the_system_journal::CLIENT_IDENTIFIER;
use crate::waits_logs_names_and_checksums_used_everywhere::sending_log_entries_to_the_system_journal::journald_native_the_sink::TEST_SOCKET_VARIABLE;
use crate::waits_logs_names_and_checksums_used_everywhere::sending_log_entries_to_the_system_journal::journald_native_the_words_of_one_entry::Priority;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_with_an_environment_of_its_own;
use std::collections::BTreeMap;
use std::ffi::OsStr;

/// What:
///  The line this control sends,
///  which stands for any line of an act a person has to find afterwards.
/// Why:
///  The control's subject is where an entry goes and what it carries,
///  never a sentence of the act,
///  so this text is made up for the control and claims nothing about a real line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_LINE_A_CONTROL_SENDS = 'a line a control sends';
/// ```
const A_LINE_A_CONTROL_SENDS: &str = "a line a control sends";

/// What:
///  The one field this control's entry carries,
///  under a name of the act's own.
/// Why:
///  A message alone leaves a reader parsing text,
///  so the control proves the field reaches the socket with the value the call gave.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_FIELD_A_CONTROL_SENDS: [string, string] = ['CLI_GIT_FORCED_PID', '4242'];
/// ```
const THE_FIELD_A_CONTROL_SENDS: (&str, &str) = ("CLI_GIT_FORCED_PID", "4242");

/// What:
///  An entry the wrapper sends reaches the socket the switch names,
///  under the wrapper's own identifier,
///  with its message and its field.
/// Why:
///  Every control that reads an ending back from a socket rests on this one:
///  the socket this file binds has to be the one a shipped call reaches.
#[test]
fn an_entry_a_shipped_call_sends_reaches_the_socket_the_switch_names() {
    let named: String = a_socket_name("its-own-entry");
    run_the_body_with_an_environment_of_its_own(
        module_path!(),
        "an_entry_a_shipped_call_sends_reaches_the_socket_the_switch_names",
        &[(TEST_SOCKET_VARIABLE, OsStr::new(named.as_str()))],
        &[],
        || {
            let socket = the_socket_of_the_entry();
            // What: the one send, through the client a shipped call uses.
            // Why:  the entry has to come from the same call the act's own filing uses,
            //       or the socket is proved to take entries no act sends to it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // recordEntry('warning', A_LINE_A_CONTROL_SENDS, [THE_FIELD_A_CONTROL_SENDS]);
            // ```
            let sent: bool = crate::waits_logs_names_and_checksums_used_everywhere::keeping_a_line_the_wrapper_printed_in_the_journal::client_journal::record_entry(
                Priority::Warning,
                A_LINE_A_CONTROL_SENDS,
                &[(
                    THE_FIELD_A_CONTROL_SENDS.0,
                    String::from(THE_FIELD_A_CONTROL_SENDS.1),
                )],
            );
            assert!(sent, "the socket this control bound took the entry");
            let entry: BTreeMap<String, String> = the_one_entry(&socket);
            assert_eq!(
                entry.get("MESSAGE").map(String::as_str),
                Some(A_LINE_A_CONTROL_SENDS),
                "the entry's message is the line the call gave: {entry:?}"
            );
            assert_eq!(
                entry.get(THE_FIELD_A_CONTROL_SENDS.0).map(String::as_str),
                Some(THE_FIELD_A_CONTROL_SENDS.1),
                "the entry carries the field the call gave: {entry:?}"
            );
            assert_eq!(
                entry.get("SYSLOG_IDENTIFIER").map(String::as_str),
                Some(CLIENT_IDENTIFIER),
                "the entry is the wrapper's own: {entry:?}"
            );
            assert_eq!(
                entry.len(),
                1 + THE_PROTOCOLS_OWN_FIELDS,
                "one field the call gave and the protocol's own three: {entry:?}"
            );
            assert!(
                nothing_more_arrived(&socket),
                "one send is one entry, and a second would be a second record: {entry:?}"
            );
        },
    );
}
