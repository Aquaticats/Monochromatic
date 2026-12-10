//! What:
//!  The program's half of the route a line of a lifted library asks for:
//!  an event that carries the route becomes one entry of the service's log,
//!  of priority `err`,
//!  carrying the time field `CLI_GIT_AT_MS`,
//!  and a process that states no function for the route says the plain diagnostic line instead.
//! Why:
//!  A library may name no file of this program,
//!  so its line says the route as a field and this program's output layer answers it
//!  (`waits_logs_names_and_checksums_used_everywhere/lines_printed_for_the_person/debug_and_warning_lines_on_standard_error.rs`,
//!  `state_the_service_log_entry`).
//!  The library's own control reads the event it says and names no program file
//!  (`package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_toolchain_copy_removal_tests.rs`);
//!  what the event becomes is this file's subject,
//!  because the entry point,
//!  its priority and the capture of the entries are the program's.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(entriesOf(() => routedLine())).toEqual([{ priority: 'err', fields: [['CLI_GIT_AT_MS', _]] }]);
//! ```

/// The priority an entry is written at,
///  which the control asserts.
use super::Priority;
/// The capture of the entries a body of code writes on this thread.
use super::capture::{
    Captured,
    entries_of,
};
/// The function this program states for the service log's route,
///  which is the subject of this control.
use super::say_it_as_the_service_log_says_it;
/// The program's one output layer,
///  which a line said through the tracer reaches only once it is installed.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::install_the_output_layer;
/// The place a process states the function for a routed line,
///  and the route word the layer answers.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::{
    THE_SERVICE_LOG_ROUTE,
    state_the_service_log_entry,
};

/// The tag a line of a library states on its events,
///  which this control uses as one of a library's would.
const A_LIBRARY_TAG: &str = "packageRepairToolchain";

/// The words such a line says,
///  which this control does not read for their content.
const A_LIBRARY_LINE: &str = "the record kept at /tmp/aside could not be named for the person";

/// The field every entry of this log carries,
///  which is the one a person filters the journal by time with.
const THE_TIME_FIELD: &str = "CLI_GIT_AT_MS";

/// What:
///  `the_one_entry_of(body)` is the single entry a body wrote on this thread,
///  and it fails by name when the body wrote none or more than one.
/// Why:
///  A line of a library is one line,
///  and an entry that is missing says the layer did not route it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theOneEntryOf = (body) => { const entries = entriesOf(body); expect(entries).toHaveLength(1); return entries[0]; }
/// ```
fn the_one_entry_of(body: impl FnOnce()) -> Captured {
    let entries: Vec<Captured> = entries_of(body);
    assert_eq!(
        entries.len(),
        1,
        "one line that asks for the service log's route wrote {} entries of the service's log, and it is one: {entries:?}",
        entries.len()
    );
    return entries.into_iter().next().expect("the one entry");
}

/// What:
///  `a_process_that_says_its_lines_the_program_s_way()` states the function for the route and installs the output
///  layer,
///  as this program's start does both.
/// Why:
///  A test binary's own start is no `main`,
///  and without the stated function the layer says a plain diagnostic line instead,
///  which is the other control's subject.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aProcessThatSaysItsLinesTheProgramsWay = () => { stateTheServiceLogEntry(sayItAsTheServiceLogSaysIt); installTheOutputLayer(); };
/// ```
fn a_process_that_says_its_lines_the_program_s_way() {
    state_the_service_log_entry(say_it_as_the_service_log_says_it);
    install_the_output_layer();
}

/// An event that asks for the service log's route,
///  said in a process that stated the function for it,
///  is one entry of the service's log of priority `err` carrying the time field.
#[test]
fn a_routed_line_in_a_process_that_states_the_entry_is_an_error_entry_with_the_time_field() {
    a_process_that_says_its_lines_the_program_s_way();
    let entry: Captured = the_one_entry_of(|| {
        tracing::error!(
            tag = A_LIBRARY_TAG,
            message = A_LIBRARY_LINE,
            route = THE_SERVICE_LOG_ROUTE
        );
    });
    assert_eq!(
        entry.priority,
        Priority::Error,
        "a routed line is the journal's own error, and this entry was {:?}: {}",
        entry.priority,
        entry.message
    );
    assert!(
        entry
            .fields
            .iter()
            .any(|(name, value)| return name == THE_TIME_FIELD && !value.is_empty()),
        "the entry carries no `{THE_TIME_FIELD}`, so a person cannot filter the journal by the time of the line: {:?}",
        entry.fields
    );
    assert!(
        entry.message.contains(A_LIBRARY_LINE),
        "the entry does not carry the words the line said, so it is no entry of that line: {}",
        entry.message
    );
}

/// A line that states no route is no entry of the service's log:
///  it is the plain diagnostic line,
///  which is what every line of this program that is not routed becomes.
#[test]
fn a_line_that_states_no_route_is_no_entry_of_the_service_s_log() {
    a_process_that_says_its_lines_the_program_s_way();
    let entries: Vec<Captured> = entries_of(|| {
        tracing::error!(tag = A_LIBRARY_TAG, message = A_LIBRARY_LINE);
    });
    assert!(
        entries.is_empty(),
        "a line that asks for no route wrote {} entries of the service's log, and a diagnostic line is no entry: {entries:?}",
        entries.len()
    );
}
