//! What:
//! Unit tests of the two lines in `what_a_stopped_or_failed_run_prints.rs`:
//! the one a stopped run prints and the one a failed delivery prints.
//! Why:
//! The stopped line is the only place a person learns that the answer was cut and how to read the rest,
//! so each of its facts is pinned here:
//! the command,
//! the cap,
//! the status,
//! the real tool's path and every remedy.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // what-a-stopped-or-failed-run-prints.unit.test.ts
//! describe('stoppedLine', () => { ... });
//! ```

/// Imports the two lines under test.
use super::{
    could_not_pass_on,
    stopped_line,
};

/// Imports the owned operating-system text type,
/// which an argument of a search is carried in.
use std::ffi::OsString;

/// Imports the borrowed path type,
/// the real tool's path the lines name.
use std::path::Path;

/// What:
/// `fn words(items: &[&str]) -> Vec<OsString>` turns borrowed text slices into the owned texts a command line holds.
/// Why:
/// The line takes arguments in the shape the process API gives them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const words = (items: string[]): string[] => items;
/// ```
fn words(items: &[&str]) -> Vec<OsString> {
    // What:     `Vec::new()` is an empty growable list, and `push` adds one owned text per borrowed one.
    // Why:      The line borrows a slice of owned texts, which is how the shim holds the tool's arguments.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const owned: string[] = [];
    // ```
    let mut owned: Vec<OsString> = Vec::new();
    for item in items {
        owned.push(OsString::from(*item));
    }
    return owned;
}

/// The stopped line names the command as it was typed,
/// the cap,
/// what was dropped,
/// the status and the real tool.
#[test]
fn the_stopped_line_names_the_command_the_cap_the_status_and_the_real_tool() {
    // What:     `&words(&["-n", "needle", "src"])` is the argument list of a search, and
    // `Path::new("/real/path/rg")` is the tool the shadow found on `PATH`.
    // Why:      A reader must be able to write the healing command from the line alone, without going back to a shell
    // history.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = stoppedLine('rg', ['-n', 'needle', 'src'], '/real/path/rg');
    // ```
    let line: String = stopped_line(
        "rg",
        &words(&["-n", "needle", "src"]),
        Path::new("/real/path/rg"),
    );
    assert!(line.starts_with("search-shadow: stopped `rg -n needle src`"), "{line}");
    assert!(line.contains("after 8388608 bytes"), "the line must name the cap: {line}");
    assert!(line.contains("limit=output-cap"), "{line}");
    assert!(line.contains("exit status 124"), "the line must name the status: {line}");
    assert!(line.contains("was dropped"), "the line must say what was cut: {line}");
    assert!(line.contains("/real/path/rg"), "the line must name the real tool: {line}");
    assert!(line.contains("narrower path"), "the line must name a narrower search: {line}");
    assert!(line.contains("run the real tool itself"), "the line must name the real tool as a way to read all of it: {line}");
    assert!(line.contains("terminal"), "the line must say that a terminal is never capped: {line}");
}

/// The stopped line states the figures the code enforces,
/// and not a literal a writer typed.
#[test]
fn the_stopped_line_states_the_shipped_figures() {
    // What:     `MAX_OUTPUT_BYTES` and `CAPPED_EXIT_CODE` are the shipped constants the line is built from.
    // Why:      A line whose figures drifted from the code would tell a reader to expect an answer the shadow does not
    // give.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(line).toContain(String(MAX_OUTPUT_BYTES));
    // ```
    let line: String = stopped_line("find", &words(&[".", "-name", "x"]), Path::new("/real/path/find"));
    let cap: String = crate::constants::MAX_OUTPUT_BYTES.to_string();
    let status: String = crate::constants::CAPPED_EXIT_CODE.to_string();
    assert!(line.contains(&cap), "{line}");
    assert!(line.contains(&format!("exit status {status}")), "{line}");
}

/// The failed-delivery line names the real tool and the system's own words for what went wrong.
#[test]
fn the_failed_delivery_line_names_the_tool_and_the_system_s_cause() {
    // What:     `could_not_pass_on(..., "No space left on device")` is the line built with the system's own text, which
    // is what a full disk answers.
    // Why:      A person who reads "No space left on device" knows to free space; a sentence of the shadow's own would
    // send them looking in the wrong place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = couldNotPassOn('/real/path/rg', 'No space left on device');
    // ```
    let line: String = could_not_pass_on(Path::new("/real/path/rg"), "No space left on device");
    assert_eq!(line, "search-shadow: could not pass /real/path/rg's output on: No space left on device");
}
